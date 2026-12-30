//! The hybrid files that the command admits, each held to its size and to its
//! SHA-256. fixtures/hybrid/configuration_<name>.tsv gives the same figures on
//! its line `file`; docs/HYBRID.md says where each file comes from.
//!
//! The length of a directory is where the first tensor of the file starts. A
//! plan reads that many bytes and no more, and refuses a file whose directory
//! ends anywhere else: tests/hybrid_pinned.rs holds each figure to its file.
use tacosgpu_core::sha256;

/// A file that the command admits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admitted {
    /// The name under which the file is published.
    pub name: &'static str,
    /// Its length in bytes.
    pub size: u64,
    /// The length of its directory: every byte before its first tensor.
    pub directory: u64,
    /// Its SHA-256, in lower-case hexadecimal digits.
    pub digest: &'static str,
}

/// The pinned hybrid files. The pinned 1.7B file is admitted beside them, by
/// the loader that it always had.
pub const ADMITTED: [Admitted; 4] = [
    Admitted {
        name: "Ternary-Bonsai-2-2B-PTQ1_0.gguf",
        size: 429_183_456,
        directory: 10_999_008,
        digest: "36061ad406df8a4903a6db005be350c50fabfaf717f9ef0acf4b76adcd9929fa",
    },
    Admitted {
        name: "Ternary-Bonsai-2-4B-PTQ1_0.gguf",
        size: 949_549_920,
        directory: 11_037_536,
        digest: "56711263ec9a9ffeaa74a3a0e58dece8127cf9268404746c721113ca76994d60",
    },
    Admitted {
        name: "Ternary-Bonsai-2-9B-PTQ1_0.gguf",
        size: 1_997_486_976,
        directory: 11_039_616,
        digest: "3561df7ac7d26a71ffa991ac2db740b10841c3a350aa2676ccd3ff5d428b4e8b",
    },
    Admitted {
        name: "Ternary-Bonsai-2.5-27B-PTQ1_0.gguf",
        size: 5_993_834_848,
        directory: 11_120_992,
        digest: "929560ec9d37cf3cadd4b00cc87b51c570082a628dd830b4692dc0b2ed18dbbe",
    },
];

/// The base in which a SHA-256 is written.
const HEXADECIMAL: u32 = 16;

impl Admitted {
    /// The file of a list that has this length, if there is one.
    pub fn of_size(list: &[Admitted], size: u64) -> Option<&Admitted> {
        list.iter().find(|entry| entry.size == size)
    }

    /// Whether these bytes are the file: its length, then its SHA-256.
    pub fn holds(&self, bytes: &[u8]) -> bool {
        let written = self.digest.as_bytes().chunks(2).map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|pair| u8::from_str_radix(pair, HEXADECIMAL).ok())
        });
        bytes.len() as u64 == self.size
            && self.digest.len() == 2 * sha256(&[]).len()
            && written.eq(sha256(bytes).into_iter().map(Some))
    }
}
