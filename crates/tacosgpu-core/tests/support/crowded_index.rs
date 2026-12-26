//! Vocabularies made to crowd one place of an index of the tokenizer.
//!
//! The engine finds a token by its text, and a merge by its two tokens, in
//! tables where an entry takes the first free place from the place that a
//! hash gives it. An honest vocabulary leaves these tables half empty. The
//! helpers here follow the two hashes of the engine, in `texts.rs` and
//! `merges.rs` of its folder `tokenizer`, to write tokens and merges that
//! take a chosen run of places. A hash that changes there must change here:
//! until then the tests that use these helpers fail.
use crate::support::{stored, Vocabulary};

/// Both edges of a run are looked at: the place that ends a run of 255 and
/// the one that ends a run of 256 are free before anything is added.
const EDGES: [usize; 2] = [255, 256];

fn stir(mut hash: u32) -> u32 {
    hash = (hash ^ (hash >> 16)).wrapping_mul(0x85EB_CA6B);
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xC2B2_AE35);
    hash ^ (hash >> 16)
}

/// The hash of a stored text, given as its bytes.
fn text_hash(written: &[u8]) -> u32 {
    let step = |hash: u32, &byte: &u8| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    stir(written.iter().fold(0x811C_9DC5, step))
}

fn pair_hash(left: u32, right: u32) -> u32 {
    stir(left.wrapping_mul(0x9E37_79B1).rotate_left(15) ^ right)
}

/// The places of a table, taken as the engine takes them.
struct Table {
    taken: Vec<bool>,
}

impl Table {
    fn of(places: usize, hashes: impl Iterator<Item = u32>) -> Self {
        let mut table = Self { taken: vec![false; places] };
        for hash in hashes {
            let free =
                (0..places).map(|step| table.place(hash, step)).find(|&place| !table.taken[place]);
            table.taken[free.expect("a free place")] = true;
        }
        table
    }

    /// The place that is `step` places after the one of a hash.
    fn place(&self, hash: u32, step: usize) -> usize {
        (hash as usize + step) & (self.taken.len() - 1)
    }

    /// Whether a run can start at the place of this hash.
    fn opens(&self, hash: u32) -> bool {
        EDGES.iter().all(|&edge| !self.taken[self.place(hash, edge)])
    }

    /// For each place, the first of these entries that starts there.
    fn first_at<T: Copy>(&self, entries: impl Iterator<Item = (u32, T)>) -> Vec<Option<T>> {
        let mut first = vec![None; self.taken.len()];
        for (hash, entry) in entries {
            first[self.place(hash, 0)].get_or_insert(entry);
        }
        first
    }

    /// The free places of the run of `run` places from the place of `first`.
    fn free_in_run(&self, first: u32, run: usize) -> Vec<usize> {
        let places = (0..run).map(|step| self.place(first, step));
        places.filter(|&place| !self.taken[place]).collect()
    }
}

/// Add ordinary tokens so that `run` places in a row are taken in the table
/// that finds a token by its text, then one last token whose text starts at
/// the first of these places: the engine finds a free place for it at its
/// step `run`, counted from 0. Gives the bytes of that last token.
pub fn crowd_texts(vocabulary: &mut Vocabulary, run: usize) -> Vec<u8> {
    /// Twice the tokens, as the next power of two, for 513 to 1,024 tokens.
    const PLACES: usize = 2048;
    let known = vocabulary.tokens.iter().map(|(_, text)| text_hash(text.as_bytes()));
    let table = Table::of(PLACES, known);
    // Four capital letters: a file stores them as they are, and no token of
    // the small vocabulary is written so. Among the first 40,000 such texts,
    // one is looked for at each place to take.
    assert_eq!(stored(b"AZ"), "AZ");
    let letters = || b'A'..=b'Z';
    let halves: Vec<[u8; 2]> = letters().flat_map(|a| letters().map(move |b| [a, b])).collect();
    let words = halves.iter().flat_map(|&[a, b]| halves.iter().map(move |&[c, d]| [a, b, c, d]));
    let hashed: Vec<(u32, [u8; 4])> =
        words.take(40_000).map(|word| (text_hash(&word), word)).collect();
    let &(first, last) =
        hashed.iter().find(|(hash, _)| table.opens(*hash)).expect("a place to crowd");
    let spare = table.first_at(hashed.iter().copied().filter(|&(_, word)| word != last));
    for place in table.free_in_run(first, run) {
        vocabulary.ordinary(&spare[place].expect("a text for each place"));
    }
    vocabulary.ordinary(&last);
    assert!((PLACES / 4 + 1..=PLACES / 2).contains(&vocabulary.tokens.len()));
    last.to_vec()
}

/// The same for the table that finds a merge by its two tokens: merges of
/// two bytes that print, each with the token of its joining, then one last
/// merge of two letters whose pair starts at the first place of the run.
/// Gives these two letters.
pub fn crowd_pairs(vocabulary: &mut Vocabulary, run: usize) -> [u8; 2] {
    /// Twice the merges, as the next power of two, for 257 to 512 merges.
    const PLACES: usize = 1024;
    let token = |vocabulary: &Vocabulary, written: &str| {
        vocabulary.tokens.iter().position(|(_, text)| text == written).map(|token| token as u32)
    };
    let single: Vec<u32> =
        (0..=u8::MAX).map(|byte| token(vocabulary, &stored(&[byte])).expect("a token")).collect();
    let hash = |[left, right]: [u8; 2]| pair_hash(single[left as usize], single[right as usize]);
    let sides = |merge: &String| {
        let (left, right) = merge.split_once(' ').expect("two texts");
        pair_hash(token(vocabulary, left).unwrap(), token(vocabulary, right).unwrap())
    };
    let table = Table::of(PLACES, vocabulary.merges.iter().map(sides));
    let printed = || 0x21..=0x7E_u8;
    let pairs = printed().flat_map(|a| printed().map(move |b| [a, b]));
    let listed = |[left, right]: [u8; 2]| {
        vocabulary.merges.contains(&[stored(&[left]), stored(&[right])].join(" "))
    };
    let fresh: Vec<(u32, [u8; 2])> =
        pairs.filter(|&pair| !listed(pair)).map(|pair| (hash(pair), pair)).collect();
    let letters = |pair: &[u8; 2]| pair.iter().all(u8::is_ascii_alphabetic);
    let opens = |(hash, pair): &&(u32, [u8; 2])| letters(pair) && table.opens(*hash);
    let &(first, last) = fresh.iter().find(opens).expect("a place to crowd");
    let spare = table.first_at(fresh.iter().copied().filter(|&(_, pair)| pair != last));
    let run = table.free_in_run(first, run).into_iter().map(|place| spare[place]);
    for pair in run.chain([Some(last)]).map(|pair| pair.expect("a pair for each place")) {
        if token(vocabulary, &stored(&pair)).is_none() {
            vocabulary.ordinary(&pair);
        }
        vocabulary.merge(&pair[..1], &pair[1..]);
    }
    assert!((PLACES / 4 + 1..=PLACES / 2).contains(&vocabulary.merges.len()));
    last
}
