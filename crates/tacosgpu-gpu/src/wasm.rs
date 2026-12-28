//! Private exports for web/gpu/index.mjs. Only one owner per instance.
//! The caller writes into live, initialized rows and never supplies a pointer.
#![allow(unsafe_code)] // Fixed exports only. No raw pointer dereferencing.

use super::tile_rows;
use std::cell::RefCell;
use tacosgpu_core::Q1Matrix;

#[derive(Default)]
struct Tile {
    packed: Vec<u8>,
    x: Vec<f32>,
    y: Vec<f32>,
}

thread_local! {
    static TILE: RefCell<Tile> = RefCell::new(Tile::default());
}

fn row<T: Default + Copy>(count: usize) -> Option<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(count).ok()?;
    v.resize(count, T::default());
    Some(v)
}

#[no_mangle]
pub extern "C" fn plan(rows: u32, cols: u32, binding: u32, budget: u32, groups: u32) -> u32 {
    tile_rows(rows, cols, binding, budget, groups)
}

#[no_mangle]
pub extern "C" fn reserve(rows: usize, cols: usize) -> usize {
    TILE.with(|slot| {
        let mut tile = slot.borrow_mut();
        if !tile.packed.is_empty() {
            return 0;
        }
        let Ok(bytes) = Q1Matrix::byte_len(rows, cols) else { return 0 };
        let Some(padded) = bytes.checked_next_multiple_of(4) else { return 0 };
        let Some(packed) = row(padded) else { return 0 };
        let Some(x) = row(cols) else { return 0 };
        let Some(y) = row(rows) else { return 0 };
        *tile = Tile { packed, x, y };
        tile.packed.as_mut_ptr() as usize
    })
}

#[no_mangle]
pub extern "C" fn input() -> usize {
    TILE.with(|slot| {
        let mut tile = slot.borrow_mut();
        if tile.x.is_empty() {
            0
        } else {
            tile.x.as_mut_ptr() as usize
        }
    })
}

/// Check each tile before upload, or compute the scalar reference in place.
/// Return a live result address on success, zero on invalid data.
#[no_mangle]
pub extern "C" fn process(rows: usize, scalar: u32) -> usize {
    TILE.with(|slot| {
        let Tile { packed, x, y } = &mut *slot.borrow_mut();
        if scalar > 1 || rows > y.len() || !x.iter().all(|v| v.is_finite()) {
            return 0;
        }
        let Ok(n) = Q1Matrix::byte_len(rows, x.len()) else { return 0 };
        let Ok(weights) = Q1Matrix::new(rows, x.len(), &packed[..n]) else { return 0 };
        if scalar == 1 && weights.gemv_f32(x, &mut y[..rows]).is_err() {
            return 0;
        }
        y.as_ptr() as usize
    })
}
