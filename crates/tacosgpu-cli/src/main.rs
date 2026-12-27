//! Run one local prompt to completion. The option parser lives in arguments.
#![forbid(unsafe_code)]

mod arguments;

use std::io::{self, Write};
use std::process::ExitCode;

use arguments::{parse, USAGE};
use tacosgpu_cli::{with_model, NativePlan};

fn main() -> ExitCode {
    let mut options = match parse(std::env::args_os().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            return match writeln!(io::stdout().lock(), "{USAGE}") {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::FAILURE,
            };
        }
        Err(message) => {
            let _ = writeln!(io::stderr().lock(), "{message}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if options.plan || options.budget.is_some() {
        let plan = match NativePlan::read(
            &options.model,
            options.context,
            options.threads,
            options.budget,
        ) {
            Ok(plan) => plan,
            Err(error) => {
                let _ = writeln!(io::stderr().lock(), "tacosgpu: {error}");
                return ExitCode::FAILURE;
            }
        };
        if options.plan {
            let m = plan.ledger;
            let written = writeln!(
                io::stdout().lock(),
                concat!(
                    "{{\"context\":{},\"threads\":{},\"required_bytes\":{},",
                    "\"arena_bytes\":{},\"helper_bytes\":{},\"text_bytes\":{},",
                    "\"ledger\":{{\"weights\":{},\"scales\":{},\"tokenizer\":{},",
                    "\"scratch\":{},\"logits\":{},\"kv_cache\":{},",
                    "\"recurrent_state\":{},\"staging\":{},\"margin\":{}}}}}"
                ),
                options.context,
                plan.threads,
                plan.required_bytes,
                plan.arena_bytes,
                plan.helper_bytes,
                plan.text_bytes,
                m.weights,
                m.scales,
                m.tokenizer,
                m.scratch,
                m.logits,
                m.kv_cache,
                m.recurrent_state,
                m.staging,
                m.margin
            );
            return if written.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
        }
        // Keep the admitted thread count even if the CPU set changes.
        options.threads = Some(plan.threads);
    }
    let result = with_model(&options.model, options.context, |model| {
        let prompt = model.prompt(io::stdin().lock(), options.mode)?;
        model.generate_with_threads(
            &prompt,
            options.limit,
            options.trace,
            io::stdout().lock(),
            io::stderr().lock(),
            options.threads,
        )
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = writeln!(io::stderr().lock(), "tacosgpu: {message}");
            ExitCode::FAILURE
        }
    }
}
