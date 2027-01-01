//! Scenario m16 of features/memory.feature: the room of a context is asked for at once, and
//! the system gives its pages as the text writes them.
//!
//! Linux counts both for the process: `VmPeak` is the most room that it held, `VmHWM` the
//! most memory that it took. This scenario is alone in its program: a test that runs beside
//! it would be counted with it.
#![cfg(any(target_os = "linux", target_os = "android"))]
#[path = "support/small.rs"]
mod small;

use small::file;
use small::file::record::directory::u32_value;
use small::{gave, readable, set, stated, text_of, tokens, written, A_FLOAT, DONE};
use std::fs;

const TRAINED: &str = "qwen35.context_length";
/// The length that the file of the test declares: written whole, its cache takes 512 MiB.
const DECLARED: u32 = 1 << 20;
/// A few tokens take less than one part in so many of that cache. The system may give pages
/// of 2 MiB where the text writes 4 KiB: the margin is theirs.
const PARTS: usize = 8;
const KIB: usize = 1024;

/// A count that the system keeps for this process, in bytes.
fn counted(field: &str) -> usize {
    let status = fs::read_to_string("/proc/self/status").expect("the counts of this process");
    let line = status.lines().find_map(|line| line.strip_prefix(field)).expect("a count");
    line.trim_end_matches("kB").trim().parse::<usize>().expect("a number") * KIB
}

#[test]
fn bdd_m16_pages_as_written() {
    // Étant donné un petit modèle dont le fichier déclare un contexte très long
    let mut long = readable("a");
    set(&mut long, TRAINED, u32_value(DECLARED));
    let model = written("a-long", &file::written("a", &long));
    let (room, taken) = (counted("VmSize:"), counted("VmRSS:"));
    // Quand je génère quelques tokens sans donner de contexte
    let options = ["--prompt-ids", "--max-new-tokens", "3", "--threads", "1", "--trace-settings"];
    let found = gave(&model.path, &model.list, &options, stated(A_FLOAT, "text"));
    let (most, grown) = (counted("VmPeak:") - room, counted("VmHWM:") - taken);
    assert_eq!(found.code, DONE, "{}", found.log);
    assert_eq!(found.out, text_of(&tokens(A_FLOAT, "generated")));
    // Alors la session a la place de tout le contexte déclaré
    assert!(found.log.contains(&format!("setting context file {DECLARED}\n")), "{}", found.log);
    // The cache alone is counted: the allocator may find a smaller row in room that it holds.
    let plan = gave(&model.path, &model.list, &["--memory-plan", "--threads", "1"], "");
    let field = plan.out.split("\"kv_cache\":").nth(1).expect("the bytes of a plan");
    let cache: usize = field.split(',').next().unwrap().parse().unwrap();
    assert!(most >= cache, "{most} bytes of room for a cache of {cache}");
    // Et la mémoire prise à la machine suit le texte, pas la longueur déclarée
    assert!(grown < cache / PARTS, "{grown} bytes taken of a cache of {cache}");
    println!("m16\tcache {cache}\troom {most}\ttaken {grown}");
}
