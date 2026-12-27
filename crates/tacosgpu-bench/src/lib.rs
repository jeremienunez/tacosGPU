//! Measurements for one process. The processor's clock never crosses ADB.
//!
//! - timing derives token rates from monotonic offsets.
//! - memory reads the process high-water mark and address-space limit.
#![forbid(unsafe_code)]

pub mod memory;
pub mod timing;
