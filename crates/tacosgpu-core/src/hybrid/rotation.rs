//! The keys of the rotation that is folded into the ternary tables, and the
//! signs that the file gives for each width.
use super::signs::{Role, Signs, VALUES, WIDTHS};
use crate::{Gguf, GgufType, GgufValue, ModelRefusal, SignRow};

/// A key of this family that is not in the list is not read: the engine
/// cannot tell what it changes.
pub(super) const FAMILY: &str = "prism.";
pub(super) const VERSION: &str = "prism.hadamard.version";
pub(super) const TIED: &str = "prism.hadamard.tied_output";
pub(super) const BLOCK: &str = "prism.hadamard.block_size";
const TRANSFORM: &str = "prism.hadamard.transform";
const AXIS: &str = "prism.hadamard.axis";
const MODE: &str = "prism.hadamard.sign_mode";
pub(super) const NAMES: &str = "prism.hadamard.weight_names";
pub(super) const INVERSE: &str = "prism.hadamard.inverse_weight_names";
const GROUPED: &str = "prism.hadamard.gdn_v_grouped";
pub(super) const READ: [&str; 11] =
    [VERSION, TIED, BLOCK, TRANSFORM, AXIS, MODE, NAMES, INVERSE, WIDTHS, VALUES, GROUPED];
/// The only matrix and the only side of a table that are read.
const SYLVESTER: &str = "normalized-sylvester-walsh-hadamard";
const LAST_DIMENSION: &str = "input-last-dimension";
const EXPLICIT: &str = "explicit";
const IDENTITY: &str = "identity";
/// The version whose table of tokens is also the output table.
const TIED_VERSION: u32 = 2;
/// The rotation that a hybrid file folds into its ternary tables.
///
/// Before a product by a rotated table, the row is multiplied by the signs of
/// its width, then turned by groups of `block` values: `fold_f32` does both.
/// A row of the table of tokens is unfolded after it is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rotation<'a> {
    version: u32,
    block: usize,
    grouped: bool,
    pub(super) folded: usize,
    signs: Option<Signs<'a>>,
}

impl<'a> Rotation<'a> {
    /// The keys, each with its type. The lists of names and the widths are
    /// held against the tensors afterwards.
    pub(super) fn read(gguf: &Gguf<'a, '_>) -> Result<Self, ModelRefusal> {
        let version = match gguf.metadata(VERSION) {
            None => return Err(ModelRefusal::MissingKey(VERSION)),
            Some(GgufValue::U32(version @ 1..=TIED_VERSION)) => version,
            Some(_) => return Err(ModelRefusal::InvalidKey(VERSION)),
        };
        if truth(gguf, TIED)? != (version == TIED_VERSION) {
            return Err(ModelRefusal::KeysDisagree(VERSION, TIED));
        }
        let block = match gguf.metadata(BLOCK) {
            None => return Err(ModelRefusal::MissingKey(BLOCK)),
            Some(GgufValue::U32(block)) if block.is_power_of_two() => {
                usize::try_from(block).map_err(|_| ModelRefusal::SizeOverflow)?
            }
            Some(_) => return Err(ModelRefusal::InvalidKey(BLOCK)),
        };
        let explicit = [(TRANSFORM, SYLVESTER, true), (AXIS, LAST_DIMENSION, true)];
        for (key, first, second) in explicit.into_iter().chain([(MODE, EXPLICIT, false)]) {
            match gguf.metadata(key) {
                None => return Err(ModelRefusal::MissingKey(key)),
                Some(GgufValue::String(found)) if found == first => {}
                Some(GgufValue::String(IDENTITY)) if !second => {}
                Some(_) => return Err(ModelRefusal::InvalidKey(key)),
            }
        }
        let signs = if gguf.metadata(MODE) == Some(GgufValue::String(EXPLICIT)) {
            Some(Signs::stored(numbers(gguf, WIDTHS)?, numbers(gguf, VALUES)?))
        } else {
            // A file that says it has no signs and holds some says two things.
            match [WIDTHS, VALUES].into_iter().find(|key| gguf.metadata(key).is_some()) {
                Some(key) => return Err(ModelRefusal::KeysDisagree(MODE, key)),
                None => None,
            }
        };
        Ok(Self { version, block, grouped: truth(gguf, GROUPED)?, folded: 0, signs })
    }

    /// Hold the rotation against the widths that the rotated tables read. Each
    /// width is whole groups; a file with signs has one row of signs for
    /// each, and no other.
    pub(super) fn check_widths(&self, roles: &[Option<Role>]) -> Result<(), ModelRefusal> {
        if let Some(role) = roles.iter().flatten().find(|role| role.width % self.block != 0) {
            return Err(ModelRefusal::KeysDisagree(BLOCK, role.key));
        }
        self.signs.map_or(Ok(()), |signs| signs.check(roles))
    }

    /// 1 for a model with its own output table, 2 for one whose table of
    /// tokens is also its output table.
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// Whether the table of tokens is also the output table.
    pub const fn tied_output(&self) -> bool {
        self.version == TIED_VERSION
    }

    /// The values of a group that is turned: a power of two.
    pub const fn block(&self) -> usize {
        self.block
    }

    /// Whether the output table of a recurrent block reads its value heads
    /// grouped by key head, and not in the order that the block computes them.
    pub const fn grouped(&self) -> bool {
        self.grouped
    }

    /// How many tables are rotated, the table of tokens apart.
    pub const fn folded(&self) -> usize {
        self.folded
    }

    /// Whether the file holds signs. Without them a row is turned as it is.
    pub const fn explicit(&self) -> bool {
        self.signs.is_some()
    }

    /// The signs of the rows of `width` values. `None` for a file without
    /// signs, and for a width that no rotated table reads.
    pub fn signs(&self, width: usize) -> Option<SignRow<'a>> {
        self.signs?.row(width)
    }
}

/// A truth value that a file may leave out: it is then false.
fn truth(gguf: &Gguf<'_, '_>, key: &'static str) -> Result<bool, ModelRefusal> {
    match gguf.metadata(key) {
        None => Ok(false),
        Some(GgufValue::Bool(value)) => Ok(value),
        Some(_) => Err(ModelRefusal::InvalidKey(key)),
    }
}

/// The bytes of a list of whole numbers of 32 bits.
fn numbers<'a>(gguf: &Gguf<'a, '_>, key: &'static str) -> Result<&'a [u8], ModelRefusal> {
    match gguf.metadata(key) {
        None => Err(ModelRefusal::MissingKey(key)),
        Some(GgufValue::Array(list)) if list.element_type() == GgufType::I32 => Ok(list.payload()),
        Some(_) => Err(ModelRefusal::InvalidKey(key)),
    }
}
