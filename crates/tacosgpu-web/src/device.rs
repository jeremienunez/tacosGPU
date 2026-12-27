//! Private ABI of the separate WebGPU worker build.
#![allow(unsafe_code)] // Fixed exports and one suspending host call.

use super::resident;
use tacosgpu_core::{Error, Projection, ProjectionKind, Q1Matrix};

#[no_mangle]
pub extern "C" fn gpu_plan(binding: u32, groups: u32, budget: u32) -> u32 {
    resident::head_rows(binding, groups, budget)
}

#[no_mangle]
pub extern "C" fn gpu_bytes() -> u32 {
    resident::GPU_BYTES
}

#[no_mangle]
pub extern "C" fn gpu_input_bytes() -> u32 {
    resident::INPUT_BYTES
}

#[no_mangle]
pub extern "C" fn gpu_output_bytes() -> u32 {
    resident::OUTPUT_BYTES
}

#[link(wasm_import_module = "env")]
extern "C" {
    fn project(
        head: u32,
        packed: *const u8,
        bytes: usize,
        input: *const f32,
        cols: usize,
        output: *mut f32,
        rows: usize,
    );
}

pub(super) struct Device;

impl<'a> Projection<'a> for Device {
    fn project(
        &mut self,
        kind: ProjectionKind,
        matrix: Q1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        if input.len() != matrix.cols() || output.len() != matrix.rows() {
            return Err(Error::InvalidLength);
        }
        // Even a full row of the largest finite binary16 scales must
        // leave headroom for the F32 workgroup reduction.
        let limit = 1.7e38_f32 / (65504.0 * input.len() as f32);
        if !input.iter().all(|x| x.abs() <= limit) {
            return Err(Error::NonFiniteInput);
        }
        let bytes = matrix.packed_bytes();
        // SAFETY: the single worker suspends this call without reentering
        // WASM. The import reads only the two immutable slices, fills only
        // the live output, and keeps no host views across calls. On JSPI
        // rejection the worker and the entire WASM instance are discarded.
        unsafe {
            project(
                u32::from(kind == ProjectionKind::Head),
                bytes.as_ptr(),
                bytes.len(),
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                output.len(),
            )
        }
        if !output.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteOutput);
        }
        Ok(())
    }
}
