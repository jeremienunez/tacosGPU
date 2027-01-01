//! The files that the module takes, each held to its length, then to its SHA-256.
//! docs/MODEL.md says where they come from.
use super::Digest;

/// A file that the module takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admitted {
    /// The name under which it is published.
    pub name: &'static str,
    /// Its length in bytes.
    pub size: u64,
    /// Its SHA-256.
    pub digest: [u8; Digest::BYTES],
}

/// The 1.7B file.
pub const DENSE: Admitted = Admitted {
    name: "Bonsai-1.7B-Q1_0.gguf",
    size: 248_302_272,
    digest: [
        0x3d, 0x7c, 0x6c, 0x90, 0xdd, 0x98, 0x71, 0x7a, 0x20, 0x3a, 0xdb, 0x22, 0xd5, 0xea, 0xcd,
        0x25, 0x81, 0x85, 0x0e, 0x40, 0xaa, 0x53, 0x27, 0xe1, 0x44, 0xb9, 0x77, 0x66, 0xca, 0xe5,
        0xf7, 0xe3,
    ],
};
