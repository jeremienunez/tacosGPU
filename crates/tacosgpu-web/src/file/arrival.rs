//! A model file on its way: where its next bytes are, and whether the whole of it came as it was
//! published. Every position is counted on 64 bits, whatever the machine addresses.
use super::{Admitted, Digest};
use crate::Failure;

/// The bytes that are read at a time.
pub const PIECE: usize = 1 << 20;

/// The file that the page gave, as the engine reads it.
pub trait File {
    /// Its length.
    fn size(&self) -> u64;

    /// Read its bytes from `start` on in `row`, and say how many came. None at its end, and none
    /// once it cannot be read any more.
    fn read(&self, start: u64, row: &mut [u8]) -> usize;
}

/// A file that is read in order. Its bytes are handed on as they come, before anything proves
/// them: whoever takes them computes no token until `check` said that they are the right ones.
pub struct Arrival<'f> {
    file: &'f dyn File,
    admitted: Admitted,
    came: u64,
    digest: Digest,
}

impl<'f> Arrival<'f> {
    /// The file of `list` that has the length of `file`. Nothing is read of any other.
    pub fn new(file: &'f dyn File, list: &[Admitted]) -> Result<Self, Failure> {
        let size = file.size();
        let admitted = list.iter().find(|one| one.size == size).ok_or(Failure::InvalidModel)?;
        Ok(Self { file, admitted: *admitted, came: 0, digest: Digest::new() })
    }

    /// What the file must be.
    pub fn admitted(&self) -> &Admitted {
        &self.admitted
    }

    /// The position of the next byte.
    pub fn came(&self) -> u64 {
        self.came
    }

    /// The bytes that did not come yet.
    pub fn left(&self) -> u64 {
        self.admitted.size - self.came
    }

    /// Read the next bytes in `row`, as many as it holds and as are left. Gives those that came:
    /// one at least, unless nothing is left.
    pub fn read<'r>(&mut self, row: &'r mut [u8]) -> Result<&'r [u8], Failure> {
        let wanted = usize::try_from(self.left()).map_or(row.len(), |left| left.min(row.len()));
        let row = &mut row[..wanted];
        if row.is_empty() {
            return Ok(row);
        }
        let count = self.file.read(self.came, row);
        let bytes = row.get(..count).filter(|bytes| !bytes.is_empty()).ok_or(Failure::ModelCut)?;
        self.digest.take(bytes);
        self.came += count as u64;
        Ok(bytes)
    }

    /// Read the next bytes, by pieces, until `row` is full. A file that has fewer is cut.
    pub fn fill(&mut self, row: &mut [u8]) -> Result<(), Failure> {
        let mut came = 0;
        while came < row.len() {
            let end = row.len().min(came + PIECE);
            let count = self.read(&mut row[came..end])?.len();
            if count == 0 {
                return Err(Failure::ModelCut);
            }
            came += count;
        }
        Ok(())
    }

    /// The SHA-256 of what came.
    pub fn digest(&self) -> [u8; Digest::BYTES] {
        self.digest.so_far()
    }

    /// Whether the whole file came, and is the one that was published.
    pub fn check(&self) -> Result<(), Failure> {
        if self.left() > 0 {
            return Err(Failure::ModelCut);
        }
        if self.digest() != self.admitted.digest {
            return Err(Failure::InvalidModel);
        }
        Ok(())
    }
}
