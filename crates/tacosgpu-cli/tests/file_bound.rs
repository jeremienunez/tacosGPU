//! Scenario n05 of features/settings.feature: the bound of the context is the length
//! that the file of the model declares. Two tests beside it hold the same files to n13: the
//! context that a command does not give is that length, and a machine that cannot hold it
//! refuses it by the name of the setting.
//!
//! | Variable | What it gives | Without it |
//! |---|---|---|
//! | `TACOSGPU_BONSAI_GGUF` | the pinned 1.7B file | the test fails |
//! | `TACOSGPU_HYBRID_MODELS` | the directory of the pinned hybrid files | only the 1.7B file is held |
//!
//! The tests read the length themselves, by the reader of the core, under the key that the
//! architecture of the file names: it is written nowhere here. A plan counts the memory of
//! the longest context without taking it. Only the 1.7B file generates, one short answer.
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tacosgpu_cli::{index_len, read_directory, ADMITTED};
use tacosgpu_core::{Gguf, GgufLimits};

const DENSE: &str = "TACOSGPU_BONSAI_GGUF";
const HYBRID: &str = "TACOSGPU_HYBRID_MODELS";
const PROGRAM: &str = env!("CARGO_BIN_EXE_tacosgpu");
/// The case chat-with-system of fixtures/bonsai-1.7b/conversations.json, and its answer.
const SYSTEM: &str = "You answer in one word.";
const QUESTION: &str = "What colour is the sky on a clear day?";
const ANSWER: (&str, &str) = ("Blue", "token 10331\nstop Eos\n");
const DONE: i32 = 0;
const FAILED: i32 = 1;
const REFUSED: i32 = 2;

struct Gave {
    code: Option<i32>,
    out: String,
    log: String,
}

fn run(model: &Path, options: &[&str], input: &str) -> Gave {
    gave(Command::new(PROGRAM).arg("--model").arg(model).args(options), input)
}

fn gave(command: &mut Command, input: &str) -> Gave {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    // A command refused before it reads may have closed its input already.
    let _ = child.stdin.take().expect("an input").write_all(input.as_bytes());
    let output = child.wait_with_output().expect("the program ends");
    Gave {
        code: output.status.code(),
        out: String::from_utf8(output.stdout).expect("a text"),
        log: String::from_utf8(output.stderr).expect("a diagnostic"),
    }
}

/// The length of context that a file declares: `start` holds its directory.
fn declared(start: &[u8]) -> u64 {
    let mut index = vec![0; index_len(start).expect("the start of a directory")];
    let gguf =
        Gguf::parse_directory(start, &GgufLimits::default(), &mut index).expect("a directory");
    let architecture = gguf.metadata("general.architecture").and_then(|value| value.as_str());
    let key = format!("{}.context_length", architecture.expect("an architecture"));
    gguf.metadata(&key).and_then(|value| value.as_u64()).expect("a length of context")
}

fn dense() -> PathBuf {
    std::env::var_os(DENSE).unwrap_or_else(|| panic!("set {DENSE}")).into()
}

/// Each admitted file that is there, and the length of context that it declares.
fn files() -> Vec<(PathBuf, u64)> {
    let dense = dense();
    let length = declared(&fs::read(&dense).expect("the 1.7B file"));
    let mut files = vec![(dense, length)];
    for entry in &ADMITTED {
        let Some(models) = std::env::var_os(HYBRID) else { break };
        let path = PathBuf::from(models).join(entry.name);
        match File::open(&path) {
            Ok(file) => {
                let directory = read_directory(file, entry).expect("the directory of the file");
                files.push((path, declared(&directory)));
            }
            Err(_) => println!("bound\t{}\tignored: the file is absent", entry.name),
        }
    }
    files
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF; TACOSGPU_HYBRID_MODELS adds the hybrid files"]
#[test]
fn bdd_n05_file_bound() {
    // Étant donné chaque fichier admis et la longueur de contexte qu'il déclare
    for (path, length) in files() {
        let name = path.display().to_string();
        let (at, above) = (length.to_string(), (length + 1).to_string());
        // Quand je demande cette longueur
        let plan = run(&path, &["--context", &at, "--memory-plan"], "");
        // Alors la première n'est refusée que si la mémoire manque, avec la raison
        assert_eq!((plan.code, plan.log.as_str()), (Some(DONE), ""), "{name}");
        assert!(plan.out.starts_with(&format!("{{\"context\":{at},")), "{name}: {}", plan.out);
        let field = plan.out.split("\"required_bytes\":").nth(1).expect("the bytes of a plan");
        let required: u64 = field.split(',').next().unwrap().parse().unwrap();
        let short = (required - 1).to_string();
        let options = ["--context", &at, "--memory-plan", "--memory-budget-bytes", &short];
        let lacking = run(&path, &options, "");
        let reason =
            format!("tacosgpu: InsufficientMemory {{ required: {required}, budget: {short} }}\n");
        assert_eq!((lacking.code, lacking.out.as_str()), (Some(FAILED), ""), "{name}");
        assert_eq!(lacking.log, reason, "{name}");
        // puis une de plus
        // Et la seconde est refusée avant tout calcul, par le nom du réglage et la valeur du fichier
        let bound = format!("expected --context 1..={at}\n");
        let plan = ["--context", &above, "--memory-plan"];
        let generation = ["--context", &above, "--max-new-tokens", "1"];
        for options in [&plan[..], &generation[..]] {
            let found = run(&path, options, "Hello");
            assert_eq!((found.code, found.out.as_str()), (Some(REFUSED), ""), "{name}");
            assert!(found.log.starts_with(&bound), "{name}: {}", found.log);
        }
        println!("bound\t{name}\t{at}");
    }
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF; TACOSGPU_HYBRID_MODELS adds the hybrid files"]
#[test]
fn a_context_that_is_not_given_is_the_one_of_the_file() {
    for (path, length) in files() {
        let (name, at) = (path.display().to_string(), length.to_string());
        let asked = run(&path, &["--context", &at, "--memory-plan"], "");
        let found = run(&path, &["--memory-plan", "--trace-settings"], "");
        assert_eq!((found.code, &found.out), (Some(DONE), &asked.out), "{name}");
        let line = format!("setting context file {at}\n");
        assert!(found.log.contains(&line), "{name}: {}", found.log);
    }
    // The 1.7B file answers, and stops at the end of its text.
    let system = std::env::temp_dir().join(format!("tacosgpu-bound-{}.txt", std::process::id()));
    fs::write(&system, SYSTEM).expect("a system file");
    let options = ["--chat", "--trace-ids", "--system-file", system.to_str().expect("a path")];
    let found = run(&dense(), &options, QUESTION);
    fs::remove_file(&system).unwrap();
    assert_eq!((found.out.as_str(), found.log.as_str()), ANSWER);
    assert_eq!(found.code, Some(DONE));
}

/// The room that the system grants to the program in the next test, in KiB: it holds the
/// 1.7B file and a short context, not the cache of the length that the file declares.
#[cfg(any(target_os = "linux", target_os = "android"))]
const GRANTED: &str = "2000000";

#[cfg(any(target_os = "linux", target_os = "android"))]
#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn a_context_that_the_machine_cannot_hold_is_refused_by_its_name() {
    let few = ["--threads", "1", "--max-new-tokens", "1"];
    let limited = |options: &[&str]| {
        let mut shell = Command::new("sh");
        shell.args(["-c", "ulimit -v \"$0\" && exec \"$@\"", GRANTED, PROGRAM, "--model"]);
        gave(shell.arg(dense()).args(few).args(options), "Hello")
    };
    let refused = limited(&[]);
    assert_eq!((refused.code, refused.out.as_str()), (Some(FAILED), ""), "{}", refused.log);
    let named = refused.log.starts_with("tacosgpu: ") && refused.log.contains("--context");
    assert!(named && refused.log.lines().count() == 1, "{}", refused.log);
    // The same room holds a shorter context, once it is asked for by name.
    let held = limited(&["--context", "512"]);
    assert_eq!((held.code, held.log.as_str()), (Some(DONE), "stop Limit\n"));
}
