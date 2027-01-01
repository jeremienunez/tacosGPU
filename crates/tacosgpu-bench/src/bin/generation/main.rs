//! One isolated run. scripts/benchmark_generation.py handles repeated runs,
//! environmental sensors, fixture verification and JSON/CSV files.
//! The private worker takes [--threads N] MODEL CONTEXT LIMIT [SYSTEM_FILE] and UTF-8 stdin.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;
use tacosgpu_bench::memory::{address_limit, peak_bytes};
use tacosgpu_bench::timing::{ms, rate, timing};
use tacosgpu_cli::{with_model, Mode, Result};
use tacosgpu_core::GenerationStep;

/// A count of one or more. Nothing here bounds a context: the model file does.
fn number(arg: Option<std::ffi::OsString>) -> Result<usize> {
    arg.as_deref()
        .and_then(|v| v.to_str())
        .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
        .and_then(|v| v.parse().ok())
        .filter(|n| *n > 0)
        .ok_or("invalid context or token quota")
}

/// The whole text given on stdin. Nothing here bounds it: the context refuses what it cannot hold.
fn given() -> Result<String> {
    let mut bytes = Vec::new();
    io::stdin().lock().read_to_end(&mut bytes).map_err(|_| "cannot read input")?;
    if bytes.is_empty() {
        return Err("empty input");
    }
    String::from_utf8(bytes).map_err(|_| "input is not UTF-8")
}

fn nullable(value: Option<impl ToString>) -> String {
    value.map_or_else(|| "null".into(), |v| v.to_string())
}

fn run() -> Result<()> {
    let mut args = env::args_os().skip(1).peekable();
    let threads = if args.peek().is_some_and(|s| s == "--threads") {
        args.next();
        let n = number(args.next()).ok().filter(|n| *n <= 4).ok_or("expected --threads 1..=4")?;
        if args.peek().is_some_and(|s| s == "--threads") {
            return Err("duplicate --threads");
        }
        Some(n)
    } else {
        None
    };
    let path = PathBuf::from(args.next().ok_or("missing model")?);
    let context = number(args.next())?;
    let limit = number(args.next())?;
    let mode = args.next().map_or(Mode::Plain, |p| Mode::Chat(Some(p.into()), None));
    if args.next().is_some() || limit >= context {
        return Err("expected MODEL CONTEXT LIMIT [SYSTEM_FILE] with room for input");
    }
    let cap = fs::read_to_string("/proc/self/limits").ok().and_then(|s| address_limit(&s));
    if env::var_os("TACOSGPU_CAP_4GB").is_some() && cap != Some(4_000_000_000) {
        return Err("4 GB process limit is not active");
    }
    let text = given()?;
    let (mut ids, mut offsets) = (Vec::new(), Vec::new());
    let room = ids.try_reserve_exact(limit).and_then(|()| offsets.try_reserve_exact(limit));
    room.map_err(|_| "cannot hold the tokens of this quota")?;
    let mut trace = io::stderr().lock();
    let start = Instant::now();
    with_model(&path, context, |model| {
        let prepared = model.prepare_with_threads(threads)?;
        let request = Instant::now();
        let prompt = model.prompt(text.as_bytes(), mode)?;
        if prompt.len() + limit > context {
            return Err("context cannot hold prompt and quota");
        }
        let setup = Instant::now();
        let begin = Cell::new(setup);
        let ((prefill, stop), stats) = prepared.run_with_stats(
            &prompt,
            limit,
            || begin.set(Instant::now()),
            |step| {
                let prefill = begin.get().elapsed();
                let stop = loop {
                    match step().map_err(|_| "generation failed")? {
                        GenerationStep::Token(id) => {
                            offsets.push(request.elapsed());
                            ids.push(id);
                            writeln!(trace, "token {id}").map_err(|_| "cannot stream ID")?;
                        }
                        GenerationStep::Eos => break "eos",
                        GenerationStep::Limit => break "limit",
                        GenerationStep::ContextFull => return Err("unexpected full context"),
                    }
                };
                Ok((prefill, stop))
            },
        )?;
        // Shutdown and joins belong to the request, never to steady decode.
        let total = request.elapsed();
        let peak = fs::read_to_string("/proc/self/status").ok().and_then(|s| peak_bytes(&s));
        let times = timing(&offsets);
        // Only numeric fields, integer arrays and controlled kernel/stop names.
        writeln!(
            io::stdout().lock(),
            concat!(
                "{{\"prompt_ids\":{:?},\"output_ids\":{:?},\"stop_reason\":\"{}\",",
                "\"load_ms\":{},\"tokenize_ms\":{},\"setup_ms\":{},\"prefill_ms\":{},\"prefill_tps\":{},",
                "\"ttft_ms\":{},\"decode_ms\":{},\"decode_tps\":{},\"ms_per_token\":{},",
                "\"request_ms\":{},\"rss_peak_bytes\":{},\"address_limit_bytes\":{},",
                "\"kernel_variant\":\"{}\",\"threads\":{},\"block_projections\":{},",
                "\"head_projections\":{},\"helpers_created\":{},\"helpers_joined\":{}}}"
            ),
            prompt, ids, stop, ms(request.duration_since(start)), ms(setup.duration_since(request)),
            ms(begin.get().duration_since(setup)), ms(prefill), nullable(rate(prompt.len(), prefill)),
            nullable(times.ttft_ms), nullable(times.decode_ms), nullable(times.decode_tps),
            nullable(times.ms_per_token), ms(total), nullable(peak), nullable(cap),
            stats.kernel, stats.threads, stats.block_projections, stats.head_projections,
            stats.helpers_created, stats.helpers_joined,
        )
        .map_err(|_| "cannot write measurement")
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = writeln!(io::stderr(), "generation: {message}");
            ExitCode::FAILURE
        }
    }
}
