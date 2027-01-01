//! The kernels of a batch: several known tokens read in one pass, to the bits of one at a time.
//!
//! Those that work by place are the kernels of one token: the second axis of their groups is the
//! rank of the token. Each object here takes the object of one token, on the rows of the first
//! one, and adds what the batch changes. `Follows` says how each computation follows the number
//! of tokens. A plan lists the calls of a batch: nothing submits them yet.
mod convolution;
mod follows;
mod next;
mod pack;
mod product;
mod recurrence;
#[cfg(test)]
mod tests;

pub use convolution::BatchConvolution;
pub use follows::Follows;
pub use next::BatchNext;
pub use pack::PackBytes;
pub use product::BatchProduct;
pub use recurrence::BatchRecurrence;
