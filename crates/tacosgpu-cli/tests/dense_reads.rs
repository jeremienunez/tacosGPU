//! Scenarios m14 and m15 of features/memory.feature: what the command reads of the 1.7B
//! file before its weights. Nothing, when nothing in the file can change the answer;
//! otherwise its directory, once.
//!
//! The outputs cannot show it. Two witnesses do:
//! - a named pipe that nobody writes to. Asking its length is free, opening it waits for
//!   ever: a command that answers has not opened it;
//! - the count of bytes that Linux keeps for each thread: the command runs on this one.
//!
//! `TACOSGPU_BONSAI_GGUF` gives the pinned file to m15, which fails without it. The others
//! take a file of its length that holds only zeros. No weight is read.
#![cfg(any(target_os = "linux", target_os = "android"))]
use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tacosgpu_cli::command;

const MODEL: &str = "TACOSGPU_BONSAI_GGUF";
/// The directory of the pinned file, as docs/MEMORY.md gives it.
const DIRECTORY: u64 = 5_945_120;
const METER: &str = "/proc/thread-self/io";
/// What the allocator and the standard library may read of the system for themselves.
const SYSTEM: u64 = 4096;
/// How long a command may take to refuse. Only a command that opens the pipe reaches it.
const PATIENCE: Duration = Duration::from_secs(20);
const DONE: u8 = 0;
const FAILED: u8 = 1;
const REFUSED: u8 = 2;
const PLAN: &[&str] = &["--context", "512", "--threads", "1", "--memory-plan"];
const FEW: &[&str] = &["--context", "512", "--threads", "1", "--max-new-tokens", "1"];
/// The same two without a context or a quota: the file answers, once it is read.
const WHOLE_PLAN: &[&str] = &["--threads", "1", "--memory-plan"];
const WHOLE: &[&str] = &["--threads", "1"];
const BUDGET: &str = "--memory-budget-bytes";

/// A path of the temporary directory, removed when the test ends.
struct Kept(PathBuf);

impl Kept {
    fn new(name: &str) -> Self {
        Self(std::env::temp_dir().join(format!("tacosgpu-reads-{name}-{}", std::process::id())))
    }

    /// A named pipe that nobody writes to.
    fn pipe(name: &str) -> Self {
        let kept = Self::new(&format!("{name}-pipe"));
        let made = Command::new("mkfifo").arg(&kept.0).status().expect("the command mkfifo");
        assert!(made.success(), "a named pipe");
        kept
    }

    /// A file of the length of the 1.7B file that holds only zeros.
    fn blank(name: &str) -> Self {
        let kept = Self::new(&format!("{name}-blank"));
        File::create_new(&kept.0).unwrap().set_len(required() - 1).unwrap();
        kept
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[derive(Debug, PartialEq)]
struct Gave {
    code: u8,
    out: String,
    log: String,
}

impl Gave {
    fn reason(&self) -> &str {
        self.log.lines().next().unwrap_or_default()
    }
}

fn run(model: &Path, options: &[&str]) -> Gave {
    let mut args: Vec<OsString> = vec!["--model".into(), model.into()];
    args.extend(options.iter().map(OsString::from));
    let (mut out, mut log) = (Vec::new(), Vec::new());
    let code = command(&args, &[], &b"Hello"[..], &mut out, &mut log);
    Gave { code, out: String::from_utf8(out).unwrap(), log: String::from_utf8(log).unwrap() }
}

/// What a command gave on a pipe, which it must not open.
fn unopened(pipe: &Kept, options: &[&str]) -> Gave {
    let (tell, told) = mpsc::channel();
    let (path, owned) = (pipe.0.clone(), options.join(" "));
    thread::spawn(move || tell.send(run(&path, &owned.split(' ').collect::<Vec<_>>())));
    told.recv_timeout(PATIENCE).unwrap_or_else(|_| panic!("{options:?}: the file is opened"))
}

/// The bytes that this thread has read.
fn meter() -> u64 {
    let text = fs::read_to_string(METER).expect("the bytes that this thread has read");
    let read = text.lines().find_map(|line| line.strip_prefix("rchar: ")).expect("a count");
    read.parse().unwrap()
}

/// What a command gave, and how many times it read a whole directory. It reads nothing else.
fn counted(model: &Path, options: &[&str]) -> (Gave, u64) {
    let before = meter();
    let gave = run(model, options);
    let read = meter() - before;
    assert!(read % DIRECTORY < SYSTEM, "{options:?}: {read} bytes are no whole directory");
    (gave, read / DIRECTORY)
}

fn number(text: &str, after: &str) -> u64 {
    let rest = text.split(after).nth(1).expect("a number after these words");
    rest.split(',').next().unwrap().parse().unwrap()
}

/// The smallest budget that can hold the file and its probe byte, as the command says it.
fn required() -> u64 {
    number(&run(&Kept::new("absent").0, &[PLAN, &[BUDGET, "0"]].concat()).log, "required: ")
}

#[test]
fn bdd_m14_budget_before_opening() {
    // Étant donné un fichier admis et un budget plus petit que ce fichier et son octet de sonde
    let (required, pipe, blank) = (required(), Kept::pipe("budget"), Kept::blank("budget"));
    for budget in [0, 1, required - 1] {
        let written = budget.to_string();
        // Quand je demande le plan mémoire, ou une génération
        for request in [PLAN, FEW, WHOLE_PLAN, WHOLE] {
            let options = [request, &[BUDGET, &written]].concat();
            let gave = unopened(&pipe, &options);
            // Alors la demande est refusée avec le minimum exigé
            let reason = format!(
                "tacosgpu: InsufficientMemory {{ required: {required}, budget: {budget} }}\n"
            );
            assert_eq!(gave, Gave { code: FAILED, out: String::new(), log: reason });
            // Et le fichier n'a jamais été ouvert : le tube a répondu, et rien n'est lu
            assert_eq!(counted(&blank.0, &options), (gave, 0), "{options:?}");
        }
    }
}

#[test]
fn a_fault_that_the_file_does_not_bound_is_refused_unopened() {
    let (pipe, blank) = (Kept::pipe("fault"), Kept::blank("fault"));
    for (options, reason) in [
        ([&FEW[..3], &["5"], &FEW[4..]].concat(), "expected --threads 1..=4"),
        (vec!["--threads", "5"], "expected --threads 1..=4"),
        ([PLAN, &["--chat"]].concat(), "--memory-plan cannot be combined with --chat"),
        ([FEW, &["--activation", "int8"]].concat(), "--activation: needs a hybrid model file"),
    ] {
        for budget in [&[][..], &[BUDGET, "1"]] {
            let options = [&options[..], budget].concat();
            let gave = unopened(&pipe, &options);
            assert_eq!((gave.code, gave.reason()), (REFUSED, reason), "{options:?}");
            assert_eq!(counted(&blank.0, &options), (gave, 0), "{options:?}");
        }
    }
}

#[test]
fn one_read_serves_the_bound_of_the_context_and_the_plan() {
    let (held, blank) = (required().to_string(), Kept::blank("plan"));
    for options in [PLAN, WHOLE_PLAN].map(|plan| [plan, &[BUDGET, &held]].concat()) {
        let (gave, times) = counted(&blank.0, &options);
        let reason = "tacosgpu: unrecognized Bonsai directory";
        assert_eq!((gave.code, gave.reason(), times), (FAILED, reason, 1), "{options:?}");
        let (free, times) = counted(&blank.0, &options[..options.len() - 2]);
        assert_eq!((free, times), (gave, 1), "{options:?} without its budget");
    }
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_m15_directory_read_once() {
    // Étant donné un fichier admis et un budget qui tient son plan
    let model: PathBuf = std::env::var_os(MODEL).unwrap_or_else(|| panic!("set {MODEL}")).into();
    let plan = run(&model, PLAN);
    let whole = number(&plan.out, "\"required_bytes\":");
    // Quand je demande le plan mémoire
    // Alors le répertoire du fichier est lu une seule fois
    let (admitted, times) = counted(&model, &[PLAN, &[BUDGET, &whole.to_string()]].concat());
    assert_eq!((admitted.code, admitted.log.as_str(), times), (DONE, "", 1));
    // Without a budget too, and with one byte less.
    assert_eq!(counted(&model, PLAN), (admitted, 1));
    let short = (whole - 1).to_string();
    let (lacking, times) = counted(&model, &[PLAN, &[BUDGET, &short]].concat());
    let reason = format!("tacosgpu: InsufficientMemory {{ required: {whole}, budget: {short} }}");
    assert_eq!((lacking.code, lacking.reason(), times), (FAILED, reason.as_str(), 1));
    // The refusal of a context quotes the length that the file declares: one read.
    let (zero, times) = counted(&model, &["--context", "0", "--memory-plan"]);
    assert_eq!((zero.code, times), (REFUSED, 1));
    let declared = zero.reason().strip_prefix("expected --context 1..=").expect("a bound");
    // Not given, the context is that length: the same read says it and counts the plan.
    let (whole, times) = counted(&model, WHOLE_PLAN);
    let asked = [&["--context", declared], WHOLE_PLAN].concat();
    assert_eq!((whole.code, times), (DONE, 1), "{}", whole.log);
    assert_eq!(whole, run(&model, &asked));
    let above = declared.parse::<u64>().unwrap() + 1;
    let (longer, times) = counted(&model, &["--context", &above.to_string(), "--memory-plan"]);
    assert_eq!((longer.code, longer.reason(), times), (REFUSED, zero.reason(), 1));
    // The minimum that a refusal states is this file and one byte: under it, no read.
    let length = fs::metadata(&model).unwrap().len();
    assert_eq!(required(), length + 1);
    let (lacking, times) = counted(&model, &[PLAN, &[BUDGET, &length.to_string()]].concat());
    assert_eq!((lacking.code, times), (FAILED, 0));
}
