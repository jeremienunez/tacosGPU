//! The admitted file, and what every path reads in it: its directory, its
//! vocabulary and the length that it declares. The reader is lent what the
//! file asks for, so no valid file passes a capacity written here.
use super::{row, Failure};
use tacosgpu_core::{sha256, Gguf, GgufLimits, ModelConfiguration, Tokenizer};

pub const MODEL_BYTES: usize = 248_302_272;

const DIGEST: [u8; 32] = [
    0x3d, 0x7c, 0x6c, 0x90, 0xdd, 0x98, 0x71, 0x7a, 0x20, 0x3a, 0xdb, 0x22, 0xd5, 0xea, 0xcd, 0x25,
    0x81, 0x85, 0x0e, 0x40, 0xaa, 0x53, 0x27, 0xe1, 0x44, 0xb9, 0x77, 0x66, 0xca, 0xe5, 0xf7, 0xe3,
];

/// The model is immutable after admission. A request borrows the rows of the
/// context of its module, and reads nothing that an earlier one left there.
pub struct Bonsai(Vec<u8>);

impl Bonsai {
    /// The pinned file of the 1.7B model, and no other.
    pub fn load(bytes: Vec<u8>) -> Result<Self, Failure> {
        if bytes.len() != MODEL_BYTES {
            return Err(Failure::InvalidModel);
        }
        Self::admitted(bytes, &DIGEST)
    }

    /// The file that has this SHA-256.
    pub fn admitted(bytes: Vec<u8>, digest: &[u8; DIGEST.len()]) -> Result<Self, Failure> {
        if sha256(&bytes) != *digest {
            return Err(Failure::InvalidModel);
        }
        Ok(Self(bytes))
    }

    /// Give `run` the directory of the file, indexed in as many places as it asks for.
    fn directory<T>(
        &self,
        run: impl FnOnce(&Gguf<'_, '_>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let (limits, bad) = (GgufLimits::default(), Failure::InvalidModel);
        let mut index = row(Gguf::places(&self.0, &limits).map_err(|_| bad)?)?;
        run(&Gguf::parse(&self.0, &limits, &mut index).map_err(|_| bad)?)
    }

    /// The same, with the vocabulary of the file.
    pub(super) fn read<T>(
        &self,
        run: impl FnOnce(&Gguf<'_, '_>, &Tokenizer<'_, '_>) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        self.directory(|gguf| {
            let bad = Failure::InvalidModel;
            let rows = Tokenizer::rows(gguf).map_err(|_| bad)?;
            let mut index = row(rows.index)?;
            let tokenizer =
                Tokenizer::read(gguf, &mut index, &mut row(rows.building)?).map_err(|_| bad)?;
            run(gguf, &tokenizer)
        })
    }

    pub(super) fn configuration(&self) -> Result<ModelConfiguration, Failure> {
        self.directory(|gguf| ModelConfiguration::read(gguf).map_err(|_| Failure::InvalidModel))
    }

    /// The longest context that the file declares: the high bound of the
    /// setting, and the context of a module that is given none.
    pub fn declared_context(&self) -> Result<usize, Failure> {
        Ok(self.configuration()?.shape().trained_context)
    }
}
