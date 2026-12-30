//! Run one local prompt to completion. The command lives in the library.
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io;
use std::process::ExitCode;

use tacosgpu_cli::{command, ADMITTED};

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    ExitCode::from(command(
        &args,
        &ADMITTED,
        io::stdin().lock(),
        io::stdout().lock(),
        io::stderr().lock(),
    ))
}
