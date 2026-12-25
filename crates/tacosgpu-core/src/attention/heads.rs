//! What a model fixes for its attention: its heads and the scale of the scores.
use crate::elementary::sqrt_f32;
use crate::Error;

/// Heads of queries that share heads of keys and values.
///
/// The queries of one token are one row of `heads` heads. The keys of one
/// token are one row of `kv_heads` heads, and so are its values. A head is
/// `head` values. Head `h` of the queries reads head `h / (heads / kv_heads)`
/// of the keys and of the values: the heads are shared in order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupedAttention {
    heads: usize,
    kv_heads: usize,
    head: usize,
    scale: f32,
}

impl GroupedAttention {
    /// Refused: a count of zero, or heads of queries that the heads of keys
    /// do not divide (`InvalidShape`); a row of heads longer than the machine
    /// can count (`SizeOverflow`).
    pub fn new(heads: usize, kv_heads: usize, head: usize) -> Result<Self, Error> {
        if heads == 0 || kv_heads == 0 || head == 0 || heads % kv_heads != 0 {
            return Err(Error::InvalidShape);
        }
        // The heads of keys are not more than the heads of queries: their row fits too.
        if heads.checked_mul(head).is_none() {
            return Err(Error::SizeOverflow);
        }
        // As the reference runtime writes it: 1 / sqrt(head), both in 32 bits.
        let scale = 1.0 / sqrt_f32(head as f32);
        Ok(Self { heads, kv_heads, head, scale })
    }

    /// The number of heads of queries.
    pub const fn heads(&self) -> usize {
        self.heads
    }

    /// The number of heads of keys and values.
    pub const fn kv_heads(&self) -> usize {
        self.kv_heads
    }

    /// The number of values in a head.
    pub const fn head(&self) -> usize {
        self.head
    }

    /// What a score is multiplied by before the softmax.
    pub const fn scale(&self) -> f32 {
        self.scale
    }

    /// The length of the queries of one token, and of the result.
    pub const fn query_len(&self) -> usize {
        self.heads * self.head
    }

    /// The length of the keys of one token, and of its values.
    pub const fn key_len(&self) -> usize {
        self.kv_heads * self.head
    }

    /// Where the head of keys and values of a head of queries starts in a row.
    pub(super) const fn shared_start(&self, head: usize) -> usize {
        head / (self.heads / self.kv_heads) * self.head
    }
}
