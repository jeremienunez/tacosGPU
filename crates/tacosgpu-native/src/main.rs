//! The command `tacosgpu`, in a program that has graphics cards. Its options, its files and its
//! exit codes are those of tacosgpu-cli: this program only says how a card is found.
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io;
use std::process::ExitCode;
use tacosgpu_cli::{command_on, ADMITTED};
use tacosgpu_native::Found;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    ExitCode::from(command_on(
        &args,
        &ADMITTED,
        Found::graphics,
        io::stdin().lock(),
        io::stdout().lock(),
        io::stderr().lock(),
    ))
}
