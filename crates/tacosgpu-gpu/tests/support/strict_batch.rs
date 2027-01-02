//! What the card of these tests asks of one list of calls: the one of a token, or the one of a
//! batch, whose tokens are counted by the second axis of the groups of the embedding. A kernel
//! of a batch is one of three sorts: one line of groups for each token, one call for all of
//! them, or one call for each token on its own zone of the words.

use tacosgpu_gpu::{Order, Span, Words};

/// The kernels of a batch that take one line of groups for each of its tokens.
const BY_LINE: [&str; 8] =
    ["embedding", "unfold", "norm", "fold", "pack_bytes", "gate", "heads", "rates"];

/// The kernels of a batch that serve all its tokens at once, and the binding of each that says
/// how many there are.
const TOGETHER: [(&str, u32); 4] =
    [("batch_product", 4), ("batch_convolution", 4), ("batch_recurrence", 4), ("batch_next", 1)];

/// The kernels of one token: its queries, its keys, then what it takes from those it sees.
const QUERIES: &str = "queries";
/// The keys of a token, kept as floats or in the page that fills.
const KEYS: [&str; 2] = ["keys", "keep_half"];
/// The queries and the keys of the first family, in one call.
const POSITIONS: &str = "positions";
const ATTENTION: [&str; 4] = ["attention", "score", "share", "mix"];

/// The words of the zone of a token: those that come before the tokens of a text.
pub const ZONE: u64 = Words::TOKENS;

/// The binding that says how many tokens a batch has, for a kernel that serves them all.
pub fn counting(name: &str) -> Option<u32> {
    TOGETHER.iter().find(|(kernel, _)| *kernel == name).map(|&(_, binding)| binding)
}

/// Whether a kernel works for one token, on the words that it is given first.
pub fn for_one_token(name: &str) -> bool {
    [QUERIES, POSITIONS].contains(&name) || KEYS.contains(&name) || ATTENTION.contains(&name)
}

/// One list of calls, as the card goes through it.
pub struct List {
    /// The place of its first token.
    pub first: u32,
    /// The tokens that it reads.
    pub tokens: u32,
    /// How many times each was asked so far: the queries, the keys, then the look back.
    queries: u32,
    keys: u32,
    looks: u32,
    /// The word that says how many tokens there are, and the zone of the words that goes
    /// furthest in the order of the tokens: that of the last one, once it was seen.
    count: Option<Span>,
    last: Option<Span>,
}

impl List {
    pub fn new(first: u32, tokens: u32) -> Self {
        Self { first, tokens, queries: 0, keys: 0, looks: 0, count: None, last: None }
    }

    pub fn batch(&self) -> bool {
        self.tokens > 1
    }

    /// A list holds only the kernels of its sort, each with the groups of its sort.
    pub fn admit(&self, name: &str, order: &Order) {
        let together = counting(name).is_some();
        if !self.batch() {
            let of_a_batch = together || name == "pack_bytes";
            assert!(!of_a_batch, "{name}: a kernel of a batch in the list of one token");
            return;
        }
        let by_line = BY_LINE.contains(&name);
        let one_by_one = name == QUERIES || KEYS.contains(&name) || ATTENTION.contains(&name);
        assert!(by_line || together || one_by_one, "{name}: not a kernel of a batch");
        if by_line {
            assert_eq!(order.groups[1], self.tokens, "{name}: a line of groups for each token");
        }
    }

    /// What a kernel that serves every token reads of how many they are.
    pub fn counted(&mut self, name: &str, span: Span, count: u32) {
        assert_eq!(count, self.tokens, "{name}: the count of a batch of {}", self.tokens);
        assert_eq!(*self.count.get_or_insert(span), span, "{name}: one word for the count");
    }

    /// The place of the token that a call of one token is for, which its words must say. The
    /// tokens of a list pass in their order, block after block, each once in each: its queries,
    /// its keys, then its look back. `span` holds the words, and `submitted` gives the end of
    /// the piece and the place where the submission starts.
    pub fn token(&mut self, name: &str, span: Span, words: &[u32], submitted: [u32; 2]) -> u32 {
        let rank = match name {
            QUERIES | POSITIONS => {
                self.queries += 1;
                if name == POSITIONS {
                    self.keys += 1;
                }
                (self.queries - 1) % self.tokens
            }
            _ if KEYS.contains(&name) => {
                self.keys += 1;
                assert_eq!(self.keys, self.queries, "{name}: after the queries of its token");
                (self.keys - 1) % self.tokens
            }
            _ => {
                assert!(self.keys > 0 && self.keys == self.queries, "{name}: after its keys");
                // `attention` or `share` once for a token: `score` before it, `mix` after.
                let once = name == "attention" || name == "share";
                self.looks += u32::from(once);
                let looked = self.looks + u32::from(name == "score");
                assert_eq!(looked, self.keys, "{name}: once for each token, in their order");
                (self.keys - 1) % self.tokens
            }
        };
        let place = self.first + rank;
        let read = [Words::PLACE, Words::END, Words::START].map(|at| words[at as usize]);
        let [end, start] = submitted;
        assert_eq!(read, [place, end, start], "{name}: the words of token {rank}");
        if self.batch() {
            assert_eq!(words[Words::FAULT as usize], 0, "{name}: a fault in the zone {rank}");
            let rows = self.last.map_or(span.buffer, |zone| zone.buffer);
            assert_eq!(span.buffer, rows, "{name}: the zones of a batch in one buffer");
            if rank == self.tokens - 1 || self.last.is_none() {
                self.last = Some(span);
            }
        }
        place
    }

    /// Once every call was seen: each token passed once in each block that keeps keys, and the
    /// host wrote the rows of a batch in one write, from their start to the end of the zone of
    /// the last token. `written` is what it wrote since the submission before.
    pub fn finish(&self, blocks: Option<usize>, written: &[Span]) {
        if let Some(blocks) = blocks {
            let all = self.tokens * blocks as u32;
            let seen = [self.queries, self.keys, self.looks];
            assert_eq!(seen, [all; 3], "each of {} tokens once in each block", self.tokens);
        }
        if !self.batch() {
            return;
        }
        let count = self.count.expect("a batch says how many tokens it has");
        let end = match self.last {
            Some(zone) => {
                assert_eq!(zone.buffer, count.buffer, "the zones beside the count");
                zone.start + ZONE * 4
            }
            None => count.start + 4,
        };
        let written: Vec<_> = written.iter().filter(|span| span.buffer == count.buffer).collect();
        let once = Span { buffer: count.buffer, start: 0, bytes: end };
        assert_eq!(written, [&once], "the rows of a batch of {}, in one write", self.tokens);
    }
}
