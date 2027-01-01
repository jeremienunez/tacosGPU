//! L01 and L02 exercise the command and its I/O without downloading a model.
use std::cell::Cell;
use std::io::{self, Write};
use std::process::Command;
use std::rc::Rc;

use tacosgpu_cli::{read_text, stream};
use tacosgpu_core::GenerationStep::{Eos, Token};
use tacosgpu_core::ReplyOut;

fn refused(args: &[&str], code: i32, reason: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_tacosgpu")).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(code), "{args:?}");
    assert!(output.stdout.is_empty());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains(reason), "{args:?}: {message:?}");
    assert!(!message.contains("private"));
    assert!(!message.lines().any(|line| line.starts_with("stop ")));
}

#[test]
fn bdd_l01_arguments() {
    // Invalid commands must fail before attempting to open the missing model.
    let base = ["--model", "private.gguf", "--context", "512", "--max-new-tokens", "8"];
    refused(&base[2..], 2, "Usage:");
    // The model alone must be named. Without a context or a quota its file answers, and it
    // is the file that fails here.
    for args in [&base[..2], &base[..4], &[&base[..2], &base[4..]].concat()] {
        refused(args, 1, "open model");
    }
    for extra in [
        &["--chat", "--chat"][..],
        &["--trace-ids", "--trace-ids"],
        &["--model", "again"],
        &["--max-new-tokens", "4"],
        &["--context", "128"],
        &["--chat", "--system-file", "a", "--system-file", "b"],
        &["--system-file", "private"],
        &["--chat", "--system-file"],
        &["--chat", "--system-file", "--trace-ids"],
        &["--unknown"],
        &["private"],
    ] {
        refused(&[base.as_slice(), extra].concat(), 2, "Usage:");
    }
    for value in ["", "+1", "-1", " 1", "1.5", "18446744073709551616"] {
        for position in [3, 5] {
            let mut args = base;
            args[position] = value;
            refused(&args, 2, "Usage:");
        }
    }
    // The file bounds the context from above: without it, only a context of zero is
    // refused, and any other fails when the file is opened.
    let mut args = base;
    args[3] = "0";
    refused(&args, 2, "expected --context 1 or more\nUsage:");
    for (context, limit) in [("1", "0"), ("2048", "3000"), ("2049", "8")] {
        let mut args = base;
        args[3] = context;
        args[5] = limit;
        refused(&args, 1, "open model");
    }
    let mut args = base;
    args[1] = "Cargo.toml";
    refused(&args, 1, "model size");

    // Exercise the same reader with a small limit, independently of model loading.
    assert_eq!(read_text(&b" x\n"[..], 3).unwrap(), " x\n");
    for bytes in [&b""[..], b"\xff", b"private", b"\xc3"] {
        let error = read_text(bytes, 3).unwrap_err();
        assert!(!error.contains("private"));
    }
    let mut oversized = &b"private"[..];
    assert!(read_text(&mut oversized, 3).is_err());
    assert_eq!(oversized, b"ate"); // read one byte beyond the limit
    assert!(read_text(&b"x"[..], usize::MAX).is_err());
    // A multibyte character need not arrive in one read.
    let split = std::io::Read::chain(&b"a\xc3"[..], &b"\xa9"[..]);
    assert_eq!(read_text(split, 3).unwrap(), "aé");
}

#[derive(Default)]
struct Recorder {
    bytes: Vec<u8>,
    flushes: Rc<Cell<usize>>,
    fail: Option<&'static str>,
}

impl Write for Recorder {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.fail == Some("write") {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.fail == Some("flush") {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.flushes.set(self.flushes.get() + 1);
        Ok(())
    }
}

#[test]
fn bdd_l02_stream() {
    let pieces = [&b"A\xf0"[..], b"\x9f\x98", b"\x80", b"\xe2\x82"];
    let mut out = Recorder::default();
    let flushes = Rc::clone(&out.flushes);
    let mut log = Vec::new();
    let mut index = 0;
    let decode = |id: u32, buf: &mut [u8]| {
        let piece = pieces[id as usize];
        buf[..piece.len()].copy_from_slice(piece);
        Ok(piece.len())
    };
    stream(
        2,
        true,
        ReplyOut::plain(),
        &mut out,
        &mut log,
        || {
            assert_eq!(flushes.get(), [0, 1, 1, 2, 2][index]);
            let step = [Token(0), Token(1), Token(2), Token(3), Eos][index];
            index += 1;
            Ok(step)
        },
        decode,
    )
    .unwrap();
    assert_eq!(out.bytes, "A😀�".as_bytes());
    assert_eq!(out.flushes.get(), 3);
    assert_eq!(log, b"token 0\ntoken 1\ntoken 2\ntoken 3\nstop Eos\n");

    // Without tracing we still report the stop, and only the stop.
    let mut steps = [Token(0), Token(1), Token(2), Eos].into_iter();
    let (mut output, mut log) = (Vec::new(), Vec::new());
    stream(
        2,
        false,
        ReplyOut::plain(),
        &mut output,
        &mut log,
        || Ok(steps.next().unwrap()),
        decode,
    )
    .unwrap();
    assert_eq!(output, "A😀".as_bytes());
    assert_eq!(log, b"stop Eos\n");

    // A buffered implementation that requested another step before writing
    // or flushing the first fragment would trip the single-step assertion.
    for fail in ["write", "flush"] {
        let mut out = Recorder { fail: Some(fail), ..Recorder::default() };
        let mut log = Vec::new();
        let mut calls = 0;
        let result = stream(
            2,
            false,
            ReplyOut::plain(),
            &mut out,
            &mut log,
            || {
                calls += 1;
                assert_eq!(calls, 1);
                Ok(Token(0))
            },
            decode,
        );
        assert!(result.is_err());
        assert_eq!(calls, 1);
        assert!(log.is_empty());
    }

    // Failure while draining an unfinished character must also suppress the stop.
    let mut steps = [Token(3), Eos].into_iter();
    let out = Recorder { fail: Some("flush"), ..Recorder::default() };
    let mut log = Vec::new();
    assert!(stream(
        2,
        false,
        ReplyOut::plain(),
        out,
        &mut log,
        || Ok(steps.next().unwrap()),
        decode
    )
    .is_err());
    assert!(log.is_empty());
}

#[test]
fn bdd_l06_threads() {
    let base = ["--model", "private.gguf", "--context", "512", "--max-new-tokens", "8"];
    for value in ["1", "2", "3", "4"] {
        refused(&[base.as_slice(), &["--threads", value]].concat(), 1, "open model");
    }
    for value in ["", "+1", " 2", "0", "5", "-1", "2.5", "18446744073709551616"] {
        refused(&[base.as_slice(), &["--threads", value]].concat(), 2, "Usage:");
    }
    refused(&[base.as_slice(), &["--threads"]].concat(), 2, "Usage:");
    refused(&[base.as_slice(), &["--threads", "4", "--threads", "1"]].concat(), 2, "Usage:");
}

#[test]
fn memory_options_are_strict() {
    let base = ["--model", "private.gguf", "--context", "512", "--max-new-tokens", "1"];
    for invalid in ["", "-1", "+1", "1.5", "18446744073709551616"] {
        refused(&[&base[..], &["--memory-budget-bytes", invalid]].concat(), 2, "decimal");
    }
    for flags in [
        &["--memory-plan", "--memory-plan"][..],
        &["--memory-budget-bytes", "1", "--memory-budget-bytes", "2"],
    ] {
        refused(&[&base[..], flags].concat(), 2, "repeated");
    }
    // Even the pinned file cannot fit. Never open it or wait for stdin.
    refused(&[&base[..], &["--memory-budget-bytes", "0"]].concat(), 1, "InsufficientMemory");
}
