//! `Tokenizer`, read once from the directory of a file.
use super::alphabet::Decoded;
use super::keys;
use super::kinds::{kind_at, TokenKind};
use super::markers::{Markers, MOST};
use super::merges::{self, Merges, Tokens};
use super::refusal::TokenizerRefusal;
use super::split::TextCut;
use super::text_index::TextIndex;
use super::texts::{table_len, Texts};
use crate::Gguf;

/// No token: a number that no vocabulary reaches.
pub(super) const NONE: u32 = u32::MAX;

/// The lengths of the two rows of 32-bit numbers that a file asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenizerRows {
    /// The row that the tokenizer keeps to search.
    pub index: usize,
    /// The row that only the reading of the file uses.
    pub building: usize,
}

/// The tokenizer that a file stores: its texts stay in the file, and what it
/// keeps to search is in a row of the caller.
///
/// It can only come from `read`: its vocabulary was checked, token by token
/// and merge by merge. The refusals are listed in docs/TOKENIZER.md.
#[derive(Debug, Clone)]
pub struct Tokenizer<'a, 'i> {
    pub(super) texts: Texts<'a>,
    pub(super) types: &'a [u8],
    pub(super) starts: &'i [u32],
    pub(super) merges: Merges<'i>,
    /// The token of each byte.
    pub(super) singles: [u32; 256],
    pub(super) markers: Markers,
    pub(super) cut: TextCut,
    end: u32,
}

/// How many tokens and merges, and the two rows.
struct Lengths {
    tokens: usize,
    merges: usize,
    rows: TokenizerRows,
}

fn lengths(stored: &keys::Stored<'_>) -> Result<Lengths, TokenizerRefusal> {
    let (tokens, merges) = (stored.tokens.len(), stored.merges.len());
    // A token and a rank are kept plus one, and a place in the list of texts as it is.
    let held = |count: usize| u32::try_from(count).is_ok_and(|count| count < NONE);
    if !(held(tokens) && held(merges) && held(stored.tokens.payload().len())) {
        return Err(TokenizerRefusal::SizeOverflow);
    }
    let sized = || {
        let pairs = table_len(merges)?;
        let index = tokens.checked_add(merges.checked_mul(3)?)?.checked_add(pairs)?;
        Some(Lengths {
            tokens,
            merges,
            rows: TokenizerRows { index, building: table_len(tokens)? },
        })
    };
    sized().ok_or(TokenizerRefusal::SizeOverflow)
}

impl<'a, 'i> Tokenizer<'a, 'i> {
    /// The lengths of the two rows that `read` wants for this file. The keys
    /// are read; no text of a list is.
    pub fn rows(gguf: &Gguf<'a, '_>) -> Result<TokenizerRows, TokenizerRefusal> {
        Ok(lengths(&keys::read(gguf)?)?.rows)
    }

    /// Read the vocabulary of a file. `index` is kept, `building` is not;
    /// what a row holds past the length that `rows` gives is left as it is.
    pub fn read(
        gguf: &Gguf<'a, '_>,
        index: &'i mut [u32],
        building: &mut [u32],
    ) -> Result<Self, TokenizerRefusal> {
        let stored = keys::read(gguf)?;
        let Lengths { tokens, merges, rows } = lengths(&stored)?;
        let Some(index) = index.get_mut(..rows.index) else {
            return Err(TokenizerRefusal::IndexTooShort { numbers: rows.index });
        };
        let Some(building) = building.get_mut(..rows.building) else {
            return Err(TokenizerRefusal::BuildingTooShort { numbers: rows.building });
        };
        let (starts, rest) = index.split_at_mut(tokens);
        let (by_rank, pairs) = rest.split_at_mut(merges * 3);
        let texts = Texts::new(stored.tokens.payload());
        let mut found = TextIndex::empty(building);
        let mut singles = [NONE; 256];
        let mut markers = Markers::none();
        let mut place = 0;
        for token in 0..tokens {
            let (text, next) = texts.at(place);
            // Checked above: a place and a token fit in 32 bits.
            let (start, number) = (place as u32, token as u32);
            starts[token] = start;
            // Only a hybrid file sets tokens aside.
            let kind = kind_at(stored.types, token)
                .filter(|&kind| kind != TokenKind::Unused || stored.cut == TextCut::Qwen35)
                .ok_or(TokenizerRefusal::TokenType { token })?;
            if text.is_empty() {
                return Err(TokenizerRefusal::EmptyToken { token });
            }
            if kind == TokenKind::Ordinary {
                let mut bytes = Decoded::of(text);
                let first =
                    bytes.next().flatten().ok_or(TokenizerRefusal::TokenNotBytes { token })?;
                match bytes.try_fold(1_usize, |count, byte| byte.map(|_| count + 1)) {
                    None => return Err(TokenizerRefusal::TokenNotBytes { token }),
                    Some(1) => singles[usize::from(first)] = number,
                    Some(_) => {}
                }
            } else if kind == TokenKind::Unused {
                // No text is searched for it, and no merge makes it.
            } else if text.len() > MOST {
                return Err(TokenizerRefusal::MarkerTooLong { token });
            } else if !markers.add(number, text) {
                return Err(TokenizerRefusal::TooManyMarkers { token });
            }
            if !found.note(number, text, texts, &starts[..=token])? {
                return Err(TokenizerRefusal::TokenTwice { token });
            }
            place = next;
        }
        if let Some(byte) = (0..=u8::MAX).find(|&byte| singles[usize::from(byte)] == NONE) {
            return Err(TokenizerRefusal::ByteWithoutToken { byte });
        }
        let text_of = |token: u32| texts.at(starts[token as usize] as usize).0;
        if let Some((first, second)) = markers.overlap(text_of) {
            let (first, second) = (first as usize, second as usize);
            return Err(TokenizerRefusal::MarkersOverlap { first, second });
        }
        let noted = Tokens { texts, starts, types: stored.types, index: &found };
        merges::read(stored.merges, &noted, by_rank, pairs)?;
        let (starts, merges): (&'i [u32], _) = (starts, Merges::kept(by_rank, pairs));
        let (types, cut, end) = (stored.types, stored.cut, stored.end);
        Ok(Self { texts, types, starts, merges, singles, markers, cut, end })
    }

    pub const fn token_count(&self) -> usize {
        self.starts.len()
    }

    pub const fn merge_count(&self) -> usize {
        self.merges.count()
    }

    pub fn marker_count(&self) -> usize {
        self.markers.tokens().len()
    }

    /// How this vocabulary cuts a text into pieces.
    pub const fn cut(&self) -> TextCut {
        self.cut
    }

    /// The token that ends an answer.
    pub const fn end_token(&self) -> u32 {
        self.end
    }

    /// What this token is; `None` if the vocabulary holds no such token.
    pub fn kind(&self, token: u32) -> Option<TokenKind> {
        kind_at(self.types, usize::try_from(token).ok()?)
    }

    /// The text that the file stores for a token; empty outside the vocabulary.
    pub(super) fn stored(&self, token: u32) -> &'a [u8] {
        let start = self.starts.get(token as usize).map_or(usize::MAX, |&start| start as usize);
        self.texts.at(start).0
    }
}
