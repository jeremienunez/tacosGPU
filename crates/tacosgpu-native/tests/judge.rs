//! The proofs of a card, on the cards of this machine: those that web/tests/card-browser.mjs runs
//! in a page, kernel by kernel beside the processor, then what goes wrong at every step. Then the
//! whole command, beside the one of the processor.
//!
//!     cargo test --test judge -- [WORD...]
//!
//! With words, only the proofs whose name has one of them run. Each proof runs on the graphics
//! card, then on the one that Vulkan makes in software: a kind of card that the machine has not is
//! said to be ignored, and never passes. That is why this file has its own `main`.
#[path = "judge/bench.rs"]
mod bench;
#[path = "judge/card_alone.rs"]
mod card_alone;
#[path = "judge/program.rs"]
mod program;
#[path = "../../tacosgpu-gpu/tests/support/judge/mod.rs"]
mod proofs;
#[path = "judge/unlucky.rs"]
mod unlucky;

use bench::Bench;
use proofs::Proof;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::ExitCode;
use std::time::Instant;
use tacosgpu_native::Found;

/// What a kind of card is called, and how it is found. Only the first one proves a scenario.
const GRAPHICS: &str = "graphics";
type Find = fn() -> Option<Found>;
const KINDS: [(&str, Find); 2] = [(GRAPHICS, Found::graphics), ("software", Found::software)];

fn all() -> Vec<Proof<Bench>> {
    [card_alone::proofs(), proofs::proofs(), program::proofs()].concat()
}

/// Run one proof. A panic is a wrong line.
fn run(name: &str, proof: fn(&Bench), found: &Found) -> bool {
    let (bench, started) = (Bench::new(found.clone()), Instant::now());
    let whole = catch_unwind(AssertUnwindSafe(|| proof(&bench))).is_ok();
    let (lines, wrong) = bench.verdict();
    let right = whole && lines > 0 && wrong == 0;
    let (word, seconds) = (if right { "ok" } else { "FAILED" }, started.elapsed().as_secs_f32());
    println!("test {name} ... {word}, {lines} lines, {wrong} wrong, in {seconds:.1} s");
    right
}

/// Say the scenarios that these proofs show together, once they were all right on a graphics card.
fn scenarios(right: &[&str]) {
    let all = |names: &[&str]| names.iter().all(|name| right.contains(name));
    let passed = |scenario| println!("passed {scenario}");
    if all(&["program-same-tokens", "program-to-the-end", "states-of-a", "states-of-b"]) {
        passed("bdd_w101_native_same_tokens");
    }
    // The plan of each small model, call by call beside the processor that follows it too. The
    // page says the same of a browser, with the same proofs: bdd_w58_small_models_states.
    if all(&["small-hybrid-a", "small-hybrid-b", "states-of-a", "states-of-b"])
        && all(&["small-dense-float", "small-dense-int8"])
    {
        passed("bdd_w104_one_plan_every_executor");
    }
    if all(&["paged-kernels-of-a", "paged-kernels-of-b"])
        && all(&["paged-pieces-of-a", "paged-pieces-of-b"])
    {
        passed("bdd_n16_paged_keys_and_values_on_the_card");
    }
}

fn main() -> ExitCode {
    let words: Vec<_> = std::env::args().skip(1).filter(|word| !word.starts_with('-')).collect();
    let (mut failed, mut ignored, mut right) = (0, 0, Vec::new());
    for (kind, find) in KINDS {
        let found = find();
        println!("{kind}: {}", found.as_ref().map_or("none".to_owned(), Found::name));
        for (name, proof) in all() {
            let whole = format!("{kind}::{name}");
            if !words.is_empty() && !words.iter().any(|word| whole.contains(word.as_str())) {
                continue;
            }
            let Some(found) = &found else {
                ignored += 1;
                println!("test {whole} ... ignored, this machine has no such card");
                continue;
            };
            match run(&whole, proof, found) {
                true if kind == GRAPHICS => right.push(name),
                true => (),
                false => failed += 1,
            }
        }
    }
    scenarios(&right);
    println!("{failed} failed, {ignored} ignored");
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
