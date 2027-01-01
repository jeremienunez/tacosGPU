//! The text of a shader, which every kernel that runs it carries.
use super::Entry;
use core::fmt;

/// A shader of the crate: a file of `kernels/`. The build puts its text in the program, so that a
/// page and a machine run the same one.
#[derive(Clone, Copy)]
pub struct Shader {
    /// The file, without its ending.
    pub file: &'static str,
    /// What it holds.
    pub text: &'static str,
}

impl Shader {
    /// One of its entries.
    pub const fn entry(self, name: &'static str) -> Entry {
        Entry { shader: self, name }
    }
}

/// A file holds one text.
impl PartialEq for Shader {
    fn eq(&self, other: &Self) -> bool {
        self.file == other.file
    }
}

impl Eq for Shader {}

impl fmt::Debug for Shader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.file)
    }
}

/// The shader of a file of `kernels/`, by its name without its ending.
macro_rules! shader {
    ($file:literal) => {
        $crate::kernel::Shader {
            file: $file,
            text: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/kernels/", $file, ".wgsl")),
        }
    };
}
