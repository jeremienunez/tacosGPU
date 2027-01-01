//! The whole command on a card, beside the same command on the processor: the same tokens, the
//! same text, the same end. The small models and their files are those of the tests of the
//! command.
//!
//! The tokens of the records have a lead that no rounding of a card moves. Further in a text, a
//! value may fall almost half way between two levels of 8 bits: a card and the processor may then
//! leave on either side, neither is wrong, and the texts part. So a text that goes to the end of
//! the context is held to what the executor writes on this card, whose every row the proofs
//! `states-of-a` and `states-of-b` hold to the processor.
use crate::bench::Bench;
use crate::proofs::{hybrids::to_the_end, Machine, Proof};
use std::ffi::OsString;
use tacosgpu_cli::{command, command_on};
#[path = "../../../tacosgpu-cli/tests/support/small.rs"]
mod small;

use small::{stated, text_of, tokens, traced, Gave, Small, A_INT8, B_INT8, DONE};

pub fn proofs() -> Vec<Proof<Bench>> {
    vec![("program-same-tokens", same_tokens), ("program-to-the-end", whole_context)]
}

/// What the command gives on `backend`, under the one rule that both have for a ternary file.
fn gave(bench: &Bench, model: &Small, backend: &str, options: &[&str], input: &str) -> Gave {
    let mut args: Vec<OsString> = vec!["--model".into(), (&model.path).into()];
    let always = ["--backend", backend, "--activation", "int8", "--prompt-ids", "--trace-ids"];
    args.extend(always.iter().chain(options).map(OsString::from));
    let (mut out, mut log) = (Vec::new(), Vec::new());
    let (list, input) = (&model.list, input.as_bytes());
    let code = match backend {
        "gpu" => command_on(&args, list, || Some(bench.found()), input, &mut out, &mut log),
        _ => command(&args, list, input, &mut out, &mut log),
    };
    let [out, log] = [out, log].map(|bytes| String::from_utf8(bytes).expect("UTF-8"));
    Gave { code, out, log }
}

/// The command that gives these tokens, and ends there.
fn right(tokens: &[u32], stop: &str) -> Gave {
    Gave { code: DONE, out: text_of(tokens), log: traced(tokens, stop) }
}

fn same_tokens(bench: &Bench) {
    for (name, record) in [("a", A_INT8), ("b", B_INT8)] {
        let (model, prompt) = (small::small(name), stated(record, "text"));
        let (text, recorded) = (tokens(record, "text"), tokens(record, "generated"));
        let [quota, short] = [recorded.len(), text.len() + 2].map(|count| count.to_string());
        for (options, wanted) in [
            (["--max-new-tokens", &quota], right(&recorded, "Limit")),
            (["--context", &short], right(&recorded[..2], "ContextFull")),
        ] {
            for backend in ["cpu", "gpu"] {
                let found = gave(bench, &model, backend, &options, prompt);
                let line = format!("{name} {backend} {}: {found:?}", options.join(" "));
                bench.say(found == wanted, &line);
            }
        }
    }
}

fn whole_context(bench: &Bench) {
    for (name, record) in [("a", A_INT8), ("b", B_INT8)] {
        let (model, prompt) = (small::small(name), stated(record, "text"));
        let [card, processor] = ["gpu", "cpu"]
            .map(|backend| gave(bench, &model, backend, &["--ignore-end-of-text"], prompt));
        let written = to_the_end(bench, name);
        let pairs = card.log.lines().zip(processor.log.lines());
        let same = pairs.take_while(|(mine, theirs)| mine == theirs).count();
        let line = format!("{name}: {} tokens, {same} lines as the processor", written.len());
        bench.say(card == right(&written, "ContextFull") && processor.code == DONE, &line);
    }
}
