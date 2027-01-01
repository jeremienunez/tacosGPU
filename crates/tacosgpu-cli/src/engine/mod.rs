//! One scheduler per request. No worker survives the generation call.
//! - jobs exchanges model views and preallocated rows with each worker.
//! - pinned verifies all score words from one recorded request.
//! - ternary shares the tables of a hybrid model between the same helpers.
//! - tests checks selection, row parity, startup fallback and teardown, and
//!   the tables of a hybrid model when helpers do not all start.
mod jobs;
#[cfg(test)]
mod pinned;
mod ternary;
#[cfg(test)]
mod tests;

use crate::Result;
use jobs::Port;
pub(super) use jobs::Rows;
use std::thread;
use tacosgpu_core::{Error, Projection, ProjectionKind, Q1Matrix};
pub(super) use ternary::with_ternary;
pub use ternary::Ternary;

/// The most threads on the 1.7B file. A hybrid file takes those of the machine.
pub(crate) const MAX_THREADS: usize = 4;
const HELPERS: usize = MAX_THREADS - 1;
/// The stack of a helper, in bytes: its rows are not on it.
const HELPER_STACK: usize = 1 << 18;

/// Counts describe the executed request. A startup fallback may have launched
/// and joined some helpers before beginning a scalar request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineStats {
    pub kernel: &'static str,
    pub threads: usize,
    pub block_projections: usize,
    pub head_projections: usize,
    pub helpers_created: usize,
    pub helpers_joined: usize,
}

fn select(request: Option<usize>, arm_neon: bool, available: usize) -> Result<usize> {
    match request {
        Some(1..=MAX_THREADS) if cfg!(target_family = "wasm") => Ok(1),
        Some(n @ 1..=MAX_THREADS) => Ok(n),
        Some(_) => Err("expected 1 to 4 threads"),
        None if arm_neon => Ok(available.clamp(1, MAX_THREADS)),
        None => Ok(1),
    }
}

/// Auto dispatch is native AArch64 only. Explicit counts also allow the
/// portable panel kernel on other native CPUs. One always means scalar.
pub(super) fn threads(request: Option<usize>) -> Result<usize> {
    #[cfg(target_arch = "aarch64")]
    let neon = std::arch::is_aarch64_feature_detected!("neon");
    #[cfg(not(target_arch = "aarch64"))]
    let neon = false;
    let available = if neon && request.is_none() {
        thread::available_parallelism().map_or(1, usize::from)
    } else {
        1
    };
    select(request, neon, available)
}

pub(super) struct Engine<'a> {
    stats: EngineStats,
    ports: [Option<Port<Q1Matrix<'a>>>; HELPERS],
}

impl<'a> Projection<'a> for Engine<'a> {
    fn project(
        &mut self,
        kind: ProjectionKind,
        matrix: Q1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> std::result::Result<(), Error> {
        match kind {
            ProjectionKind::Block => self.stats.block_projections += 1,
            ProjectionKind::Head => self.stats.head_projections += 1,
        }
        let count = self.stats.threads;
        if count == 1 {
            return matrix.gemv_f32(input, output);
        }
        if input.len() != matrix.cols() || output.len() != matrix.rows() {
            return Err(Error::InvalidLength);
        }
        if matrix.rows() < count {
            return matrix.gemv_f32_panel4(input, output);
        }
        let mut offset = 0;
        for (i, port) in self.ports.iter_mut().flatten().enumerate() {
            let rows = (output.len() - offset) / (count - i);
            port.send(matrix.stripe(offset, rows)?, input)?;
            offset += rows;
        }
        let (prefix, local) = output.split_at_mut(offset);
        let mut result = matrix.stripe(offset, local.len())?.gemv_f32_panel4(input, local);
        let mut cursor = 0;
        // Drain completed jobs even after an arithmetic error.
        for port in self.ports.iter_mut().flatten() {
            result = result.and(port.receive(prefix, &mut cursor));
        }
        result
    }
}

/// Allocate all scratch and start all helpers before entering prefill.
/// No prefill can be repeated or partially committed on a startup failure.
pub(super) fn with_engine<'a, T>(
    threads: usize,
    allocate: impl FnMut() -> Result<Rows>,
    run: impl FnOnce(&mut Engine<'a>) -> Result<T>,
) -> Result<(T, EngineStats)> {
    let mut engine = Engine {
        ports: [None, None, None],
        stats: EngineStats {
            kernel: "scalar",
            threads: 1,
            block_projections: 0,
            head_projections: 0,
            helpers_created: 0,
            helpers_joined: 0,
        },
    };
    if threads == 1 {
        return run(&mut engine).map(|t| (t, engine.stats));
    }
    let mut allocate = allocate;
    thread::scope(|scope| {
        let mut handles = [None, None, None];
        // Move the engine inside the scope so unwinding also closes every
        // port before the scope waits for outstanding threads.
        let mut engine = engine;
        for (port, handle) in engine.ports.iter_mut().zip(&mut handles).take(threads - 1) {
            let Ok(rows) = allocate() else { break };
            let (endpoint, worker) = Port::new(rows);
            let Ok(helper) =
                thread::Builder::new().stack_size(HELPER_STACK).spawn_scoped(scope, worker)
            else {
                break;
            };
            *port = Some(endpoint);
            *handle = Some(helper);
            engine.stats.helpers_created += 1;
        }
        let mut close = |engine: &mut Engine<'a>| {
            engine.ports = [None, None, None];
            let mut ok = true;
            for helper in handles.iter_mut().filter_map(Option::take) {
                ok &= helper.join().is_ok();
                engine.stats.helpers_joined += 1;
            }
            if ok {
                Ok(())
            } else {
                Err("projection helper failed")
            }
        };
        if engine.stats.helpers_created + 1 == threads {
            engine.stats.kernel = "panel4";
            engine.stats.threads = threads;
        } else {
            close(&mut engine)?;
        }
        let result = run(&mut engine);
        close(&mut engine)?;
        result.map(|t| (t, engine.stats))
    })
}
