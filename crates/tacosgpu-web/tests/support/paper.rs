//! The file of a page, held in memory: read by pieces of any length, and cut where a test wants.
#![allow(dead_code)]

use std::cell::RefCell;
use tacosgpu_core::sha256;
use tacosgpu_web::file::{Admitted, File};

pub struct Paper {
    bytes: Vec<u8>,
    /// The length that it announces, whatever it holds.
    size: u64,
    /// The most bytes that one reading gives.
    most: usize,
    /// Each reading: where it starts, and the bytes that it asks for.
    pub asked: RefCell<Vec<(u64, usize)>>,
}

impl Paper {
    /// The whole file, read by pieces of `most` bytes.
    pub fn by(most: usize, bytes: &[u8]) -> Self {
        let asked = RefCell::default();
        Self { bytes: bytes.to_vec(), size: bytes.len() as u64, most, asked }
    }

    /// The same, which ends after `kept` bytes: it changed once its length was read.
    pub fn cut(mut self, kept: usize) -> Self {
        self.bytes.truncate(kept);
        self
    }
}

impl File for Paper {
    fn size(&self) -> u64 {
        self.size
    }

    fn read(&self, start: u64, row: &mut [u8]) -> usize {
        self.asked.borrow_mut().push((start, row.len()));
        let held = self.bytes.get(start as usize..).unwrap_or_default();
        let count = row.len().min(self.most).min(held.len());
        row[..count].copy_from_slice(&held[..count]);
        count
    }
}

/// These bytes, as a published file. Nothing here asks for the length of its directory.
pub fn published(bytes: &[u8]) -> Admitted {
    let (size, digest) = (bytes.len() as u64, sha256(bytes));
    Admitted { name: "small.gguf", size, directory: 0, digest }
}
