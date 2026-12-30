//! The signs of the rotation where the file stores them, held against the
//! widths that the rotated tables read.
use crate::{ModelRefusal, SignRow};

pub(super) const WIDTHS: &str = "prism.hadamard.sign_widths";
pub(super) const VALUES: &str = "prism.hadamard.sign_values";
/// The bytes of a stored width or sign: a whole number of 32 bits.
const WORD: usize = 4;

/// A width that rotated tables read, and the first table that reads it.
pub(super) struct Role {
    pub(super) width: usize,
    /// The key that the width comes from.
    pub(super) key: &'static str,
    pub(super) block: Option<usize>,
    pub(super) tensor: &'static str,
}

/// The signs where the file stores them: the widths, then the signs of each
/// width, in the order of the widths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Signs<'a> {
    widths: &'a [u8],
    values: &'a [u8],
}

impl<'a> Signs<'a> {
    /// The bytes of the two lists, each of whole numbers of 32 bits.
    pub(super) const fn stored(widths: &'a [u8], values: &'a [u8]) -> Self {
        Self { widths, values }
    }

    /// Every width is one that a rotated table reads and is listed once; the
    /// signs are as many as the widths say and each is +1 or -1; every width
    /// that a table reads has its signs.
    pub(super) fn check(&self, roles: &[Option<Role>]) -> Result<(), ModelRefusal> {
        let used = || roles.iter().flatten();
        let invalid = ModelRefusal::InvalidKey(WIDTHS);
        let widths = || self.widths.chunks_exact(WORD).map(width);
        // With more widths than tables of different widths, one is listed
        // twice or no table reads it.
        if self.widths.is_empty() || self.widths.len() / WORD > roles.len() {
            return Err(invalid);
        }
        let mut total = 0_usize;
        for (place, found) in widths().enumerate() {
            let read = |found: &usize| used().any(|role| role.width == *found);
            let found = found.filter(read).ok_or(invalid)?;
            if widths().take(place).any(|earlier| earlier == Some(found)) {
                return Err(invalid);
            }
            total = total.checked_add(found).ok_or(ModelRefusal::SizeOverflow)?;
        }
        if total.checked_mul(WORD) != Some(self.values.len()) {
            return Err(ModelRefusal::KeysDisagree(WIDTHS, VALUES));
        }
        if SignRow::new(self.values).is_err() {
            return Err(ModelRefusal::InvalidKey(VALUES));
        }
        match used().find(|role| !widths().any(|found| found == Some(role.width))) {
            Some(role) => Err(ModelRefusal::SignsAbsent { block: role.block, tensor: role.tensor }),
            None => Ok(()),
        }
    }

    /// The signs of the rows of `width` values, if the file lists that width.
    pub(super) fn row(&self, width: usize) -> Option<SignRow<'a>> {
        let mut start = 0_usize;
        for found in self.widths.chunks_exact(WORD).map(self::width) {
            let end = start.checked_add(found?.checked_mul(WORD)?)?;
            if found == Some(width) {
                return SignRow::new(self.values.get(start..end)?).ok();
            }
            start = end;
        }
        None
    }
}

/// A stored width: a whole number over zero.
fn width(stored: &[u8]) -> Option<usize> {
    let number = <[u8; WORD]>::try_from(stored).map(i32::from_le_bytes).ok()?;
    usize::try_from(number).ok().filter(|&width| width != 0)
}
