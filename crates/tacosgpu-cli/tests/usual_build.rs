//! Scenario w103 of features/gpu.feature: the usual program depends on no other crate, and
//! refuses the graphics card that it does not have.
//!
//! What it compiles is read in the lock of the workspace, which names every crate of every
//! build: a crate that is not ours has a `source` there. scripts/check_dependencies.py reads
//! the manifests too.
#[path = "support/small.rs"]
mod small;

use small::{gave, small, stated, tokens, traced, Gave, A_FLOAT, CONTEXT, DONE, REFUSED};
use std::path::PathBuf;
use tacosgpu_cli::USAGE;

const LOCK: &str = include_str!("../../../Cargo.lock");
/// A file that is not there: nothing but the options can refuse the command.
const ABSENT: &str = "private.gguf";
const REASON: &str = "--backend: this program computes on the processor alone (cpu); \
                      it is built without a graphics card";

/// The values of a field, one for each crate of the lock that has it.
fn field<'a>(name: &str) -> Vec<&'a str> {
    let start = format!("{name} = ");
    LOCK.lines().filter_map(|line| line.strip_prefix(start.as_str())).collect()
}

/// A refusal for the options: nothing on the output, the reason, then the usage.
fn refused(gave: &Gave, given: &[&str]) {
    assert_eq!((gave.code, gave.out.as_str()), (REFUSED, ""), "{given:?}: {}", gave.log);
    assert_eq!(gave.log, format!("{REASON}\n{USAGE}\n"), "{given:?}");
}

#[test]
fn bdd_w103_usual_build_without_dependency() {
    // Étant donné le programme compilé sans l'option du GPU natif
    let model = small("a");
    let few = ["--context", CONTEXT, "--max-new-tokens", "3", "--prompt-ids", "--trace-ids"];
    let run = |more: &[&str]| {
        gave(&model.path, &model.list, &[&few[..], more].concat(), stated(A_FLOAT, "text"))
    };
    // Quand je liste ce qu'il compile
    let crates = field("name");
    assert!(crates.contains(&"\"tacosgpu-cli\""), "{crates:?}");
    // Alors aucune crate externe n'est compilée
    assert!(crates.iter().all(|name| name.starts_with("\"tacosgpu-")), "{crates:?}");
    assert_eq!(field("source"), [""; 0]);
    // puis je lui demande le backend GPU
    for given in [&["--backend", "gpu"][..], &["--set", "backend=gpu"]] {
        // Et la demande du backend GPU est refusée par le nom du réglage
        refused(&run(given), given);
        refused(&gave(&model.path, &model.list, &[&["--memory-plan"], given].concat(), ""), given);
        // Before any file is opened, for a file of either kind.
        refused(&gave(&PathBuf::from(ABSENT), &[], given, ""), given);
    }
    // The processor asked by its name is the one that answers a command that asks for none.
    let (named, quiet) = (run(&["--backend", "cpu"]), run(&[]));
    assert_eq!(named, quiet);
    assert_eq!((named.code, named.log), (DONE, traced(&tokens(A_FLOAT, "generated"), "Limit")));
}

#[test]
fn a_backend_that_the_table_does_not_hold_is_refused_with_the_two_that_it_holds() {
    for given in [&["--backend", "vulkan"][..], &["--set", "backend=GPU"], &["--backend", ""]] {
        let found = gave(&PathBuf::from(ABSENT), &[], given, "");
        assert_eq!((found.code, found.reason()), (REFUSED, "--backend: expected cpu|gpu"));
    }
}
