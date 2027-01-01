//! Keys and values in pages: 16 bits while a page fills, then 4 or 2 once it is closed.
use super::page::PAGE;

/// How many tokens stay in 16 bits at the start of a text: the attention leans on them.
const FIRST: usize = 4;
/// The mean of a page, its scales, and the first tokens are numbers of 16 bits.
const HALF_BYTES: usize = 2;
const BYTE: usize = 8;

/// The bytes that the keys, or the values, of one head of `head` numbers take for `context`
/// tokens in a code of `bits` bits. The last page of a context never closes: no token follows it.
pub(crate) fn side_bytes(bits: usize, head: usize, context: usize) -> Option<usize> {
    let row = head.checked_mul(HALF_BYTES)?;
    let filling = row.checked_mul(context.min(PAGE))?;
    let pages = context.saturating_sub(1) / PAGE;
    if pages == 0 {
        return Some(filling);
    }
    let codes = head.checked_mul(PAGE / BYTE)?.checked_mul(bits)?;
    let page = row.checked_add(PAGE * HALF_BYTES)?.checked_add(codes)?;
    filling.checked_add(row.checked_mul(FIRST)?)?.checked_add(page.checked_mul(pages)?)
}
