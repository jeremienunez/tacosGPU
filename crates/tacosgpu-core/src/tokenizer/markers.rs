//! The markers of a vocabulary: the tokens whose text is looked for in a
//! text itself.

/// The most markers that a vocabulary may have, and the most bytes that the
/// text of one may have: a text is held against each of them at each place.
pub(super) const MOST: usize = 256;

/// The markers, in the order of their tokens, and the bytes that begin one.
#[derive(Debug, Clone)]
pub(super) struct Markers {
    tokens: [u32; MOST],
    count: usize,
    begins: [bool; 256],
}

impl Markers {
    pub(super) const fn none() -> Self {
        Self { tokens: [0; MOST], count: 0, begins: [false; 256] }
    }

    /// Add a marker. False if there are already as many as can be.
    pub(super) fn add(&mut self, token: u32, text: &[u8]) -> bool {
        let (Some(place), Some(&first)) = (self.tokens.get_mut(self.count), text.first()) else {
            return false;
        };
        *place = token;
        self.count += 1;
        self.begins[usize::from(first)] = true;
        true
    }

    pub(super) fn tokens(&self) -> &[u32] {
        self.tokens.get(..self.count).unwrap_or(&[])
    }

    /// The longest marker that `rest` begins with, among those that `read`
    /// accepts, and its length.
    pub(super) fn longest<'a>(
        &self,
        rest: &[u8],
        text_of: impl Fn(u32) -> &'a [u8],
        read: impl Fn(u32) -> bool,
    ) -> Option<(u32, usize)> {
        if !rest.first().is_some_and(|&first| self.begins[usize::from(first)]) {
            return None;
        }
        self.tokens()
            .iter()
            .map(|&token| (token, text_of(token)))
            .filter(|&(token, text)| rest.starts_with(text) && read(token))
            .max_by_key(|&(_, text)| text.len())
            .map(|(token, text)| (token, text.len()))
    }

    /// The first two markers of which one ends as the other begins, without
    /// one holding the whole of the other there.
    pub(super) fn overlap<'a>(&self, text_of: impl Fn(u32) -> &'a [u8]) -> Option<(u32, u32)> {
        let texts = || self.tokens().iter().map(|&token| (token, text_of(token)));
        texts().find_map(|(first, ends)| {
            texts().filter(|&(second, _)| second != first).find_map(|(second, begins)| {
                let mut shared = 1..ends.len().min(begins.len());
                shared.find(|&length| ends.ends_with(&begins[..length])).map(|_| (first, second))
            })
        })
    }
}
