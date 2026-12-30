//! Scenario l15 of features/cli.feature: the commands of the pinned 1.7B file give what
//! they gave before the hybrid files were admitted.
//!
//! fixtures/hybrid/dense_commands.tsv holds, for each command of `CASES`, the exit code,
//! the standard output and the diagnostic of the program of before: the one built from
//! the last commit before the command line changed, which `BEFORE_COMMIT` names by its
//! subject, since a rebase changes its hash. `record_before` wrote the record from that
//! program; `bdd_l15_dense_unchanged` plays the same commands on the program under test.
//!
//! | Variable | What it gives | Without it |
//! |---|---|---|
//! | `TACOSGPU_BONSAI_GGUF` | the pinned 1.7B file | both tests fail |
//! | `TACOSGPU_DENSE_BEFORE` | the program to record from | `record_before` fails |
//! | `TACOSGPU_DENSE_RECORD` | the record: where `record_before` writes it, what the scenario reads | `record_before` fails; the scenario reads the fixture |
//! | `TACOSGPU_DENSE_PROGRAM` | the program that the scenario judges | the one built with this test |
//!
//! The last two take the scenario to another machine: a phone records what the program
//! of before gives there, then holds the program under test to that record.
//!
//! What is compared. A command that the program accepts, or that fails on its file or on
//! its text: the three, byte for byte. A command refused for its arguments: the exit
//! code, the empty output and the first line of the diagnostic; the lines after it are
//! the usage, which now lists more options. `RENAMED` lists the first lines that changed
//! on purpose, each with the line that replaces it.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MODEL: &str = "TACOSGPU_BONSAI_GGUF";
const BEFORE: &str = "TACOSGPU_DENSE_BEFORE";
const WRITE_TO: &str = "TACOSGPU_DENSE_RECORD";
const PROGRAM: &str = "TACOSGPU_DENSE_PROGRAM";
/// The subject of the commit that the program of before is built from.
const BEFORE_COMMIT: &str = "feat(hybrid): refuse a file whose vocabulary and tables count \
                             other tokens, with both counts";
const RECORD: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/hybrid/dense_commands.tsv");
/// The exit code of a command refused for its arguments.
const REFUSED: i32 = 2;
const SYSTEM: &str = "Answer in one short sentence.";
const BASE: [&str; 6] = ["--model", "{model}", "--context", "64", "--max-new-tokens", "4"];

/// A command: its name in the record, what follows `BASE` (or the whole command when
/// `alone`), and what it reads.
struct Case {
    name: &'static str,
    alone: bool,
    args: &'static [&'static str],
    input: &'static str,
}

const fn after(name: &'static str, args: &'static [&'static str], input: &'static str) -> Case {
    Case { name, alone: false, args, input }
}

const fn alone(name: &'static str, args: &'static [&'static str], input: &'static str) -> Case {
    Case { name, alone: true, args, input }
}

const TEXT: &str = "The capital of France is";
const PLAN: [&str; 4] = ["--model", "{model}", "--context", "64"];
const CASES: &[Case] = &[
    after("plain", &[], TEXT),
    after("trace", &["--trace-ids"], TEXT),
    after("chat", &["--chat", "--trace-ids"], "Name one colour."),
    after("system", &["--chat", "--system-file", "{system}", "--trace-ids"], "Name one colour."),
    after("threads-1", &["--threads", "1", "--trace-ids"], TEXT),
    after("threads-2", &["--threads", "2", "--trace-ids"], TEXT),
    after("threads-4", &["--threads", "4", "--trace-ids"], TEXT),
    after("budget", &["--memory-budget-bytes", "4000000000", "--trace-ids"], TEXT),
    after("budget-none", &["--memory-budget-bytes", "0"], TEXT),
    after("budget-short", &["--memory-budget-bytes", "248302273"], TEXT),
    after("empty", &[], ""),
    after("not-text", &[], "\u{0}"),
    alone("no-token", &["--model", "{model}", "--context", "64", "--max-new-tokens", "0"], TEXT),
    alone("full", &["--model", "{model}", "--context", "6", "--max-new-tokens", "4"], TEXT),
    alone("too-long", &["--model", "{model}", "--context", "2", "--max-new-tokens", "4"], TEXT),
    alone("plan", &[PLAN[0], PLAN[1], PLAN[2], PLAN[3], "--memory-plan"], ""),
    alone(
        "plan-threads",
        &[PLAN[0], PLAN[1], PLAN[2], PLAN[3], "--memory-plan", "--threads", "2"],
        "",
    ),
    alone(
        "plan-budget",
        &[PLAN[0], PLAN[1], PLAN[2], PLAN[3], "--memory-plan", "--memory-budget-bytes", "1"],
        "",
    ),
    alone("absent", &["--model", "{absent}", "--context", "64", "--max-new-tokens", "4"], TEXT),
    alone("other", &["--model", "{other}", "--context", "64", "--max-new-tokens", "4"], TEXT),
    alone("help", &["--help"], ""),
    alone("nothing", &[], ""),
    alone("no-model", &["--context", "64", "--max-new-tokens", "4"], ""),
    alone("no-context", &["--model", "{model}", "--max-new-tokens", "4"], ""),
    alone("no-quota", &["--model", "{model}", "--context", "64"], ""),
    alone("context-0", &["--model", "{model}", "--context", "0", "--max-new-tokens", "4"], ""),
    alone(
        "context-2049",
        &["--model", "{model}", "--context", "2049", "--max-new-tokens", "4"],
        "",
    ),
    after("threads-0", &["--threads", "0"], ""),
    after("threads-5", &["--threads", "5"], ""),
    after("twice", &["--trace-ids", "--trace-ids"], ""),
    after("context-twice", &["--context", "32"], ""),
    after("unknown", &["--unknown"], ""),
    after("stray", &["stray"], ""),
    after("not-a-number", &["--threads", "two"], ""),
    after("no-value", &["--threads"], ""),
    after("no-path", &["--chat", "--system-file"], ""),
    after("system-alone", &["--system-file", "{system}"], ""),
    after("plan-and-chat", &["--memory-plan", "--chat"], ""),
    after("plan-and-quota", &["--memory-plan"], ""),
];

/// The first lines of a refusal that changed on purpose: the line of before, then the
/// line of now. A refusal names its setting; the list of files is no longer one file.
const RENAMED: &[(&str, &str)] = &[
    ("unknown, misplaced or repeated argument", "--trace-ids: repeated argument"),
    ("unknown, misplaced or repeated argument", "--context: repeated argument"),
    ("unknown, misplaced or repeated argument", "unknown or misplaced argument"),
    ("expected an unsigned decimal integer", "--threads: expected an unsigned decimal integer"),
    ("expected a file path", "--system-file: expected a file path"),
    (
        "--memory-plan cannot be combined with generation options",
        "--memory-plan cannot be combined with --chat",
    ),
    (
        "--memory-plan cannot be combined with generation options",
        "--memory-plan cannot be combined with --max-new-tokens",
    ),
    (
        "tacosgpu: unexpected model size (expected the pinned Bonsai 1.7B Q1_0 GGUF)",
        "tacosgpu: unexpected model size (expected one of the admitted files, see --help)",
    ),
];

struct Gave {
    code: i32,
    out: Vec<u8>,
    log: Vec<u8>,
}

/// A file that a command reads, removed when the test ends.
struct Kept(PathBuf);

impl Drop for Kept {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn setting(name: &str) -> PathBuf {
    std::env::var_os(name).unwrap_or_else(|| panic!("set {name}")).into()
}

fn run(program: &Path, case: &Case, system: &Path) -> Gave {
    let place = |word: &&str| match *word {
        "{model}" => setting(MODEL).into_os_string(),
        "{system}" => system.as_os_str().to_owned(),
        "{absent}" => system.with_extension("absent").into_os_string(),
        // A file that is no model: the one of the system message.
        "{other}" => system.as_os_str().to_owned(),
        other => other.into(),
    };
    let base: &[&str] = if case.alone { &[] } else { &BASE };
    let mut child = Command::new(program)
        .args(base.iter().chain(case.args).map(place))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    // A command refused before it reads may have closed its input already.
    let _ = child.stdin.take().expect("an input").write_all(case.input.as_bytes());
    let output = child.wait_with_output().expect("the program ends");
    Gave {
        code: output.status.code().expect("an exit code"),
        out: output.stdout,
        log: output.stderr,
    }
}

fn hexadecimal(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn bytes(hexadecimal: &str) -> Vec<u8> {
    if hexadecimal == "-" {
        return Vec::new();
    }
    assert_eq!(hexadecimal.len() % 2, 0);
    (0..hexadecimal.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hexadecimal[at..at + 2], 16).expect("two digits"))
        .collect()
}

fn system_file() -> Kept {
    let path = std::env::temp_dir().join(format!("tacosgpu-l15-{}.txt", std::process::id()));
    fs::write(&path, SYSTEM).expect("a system file");
    Kept(path)
}

fn first_line(bytes: &[u8]) -> &[u8] {
    bytes.split(|&byte| byte == b'\n').next().unwrap_or_default()
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF, TACOSGPU_DENSE_BEFORE and TACOSGPU_DENSE_RECORD"]
#[test]
fn record_before() {
    let (program, system) = (setting(BEFORE), system_file());
    let mut record = format!(
        "# What each command of crates/tacosgpu-cli/tests/dense_unchanged.rs gave with the\n\
         # pinned 1.7B file, by the program of before, built from the commit\n\
         # `{BEFORE_COMMIT}`.\n\
         # Written by the test `record_before` of that file; never edited by hand.\n\
         # Fields: the command, its exit code, then its output and its diagnostic in\n\
         # hexadecimal digits (`-`: nothing).\n"
    );
    for case in CASES {
        let gave = run(&program, case, &system.0);
        let (out, log) = (hexadecimal(&gave.out), hexadecimal(&gave.log));
        record.push_str(&format!("gave\t{}\t{}\t{out}\t{log}\n", case.name, gave.code));
    }
    fs::write(setting(WRITE_TO), record).expect("the record is written");
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_l15_dense_unchanged() {
    // Étant donné les sorties relevées avant ce run pour chaque option du 1.7B
    let record = std::env::var_os(WRITE_TO).map_or(RECORD.into(), PathBuf::from);
    let record = fs::read_to_string(record).expect("the record of the commands");
    let rows: Vec<Vec<&str>> = record
        .lines()
        .filter(|line| line.starts_with("gave\t"))
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(rows.len(), CASES.len(), "one line for each command");
    let built = PathBuf::from(env!("CARGO_BIN_EXE_tacosgpu"));
    let (program, system) = (std::env::var_os(PROGRAM).map_or(built, PathBuf::from), system_file());
    let usage = run(&program, CASES.iter().find(|case| case.name == "help").unwrap(), &system.0);
    let mut renamed = vec![false; RENAMED.len()];
    for (case, row) in CASES.iter().zip(&rows) {
        assert_eq!(row[1], case.name, "the record follows the commands");
        let before = Gave { code: row[2].parse().unwrap(), out: bytes(row[3]), log: bytes(row[4]) };
        // Quand je rejoue les mêmes commandes
        let now = run(&program, case, &system.0);
        // Alors la sortie standard, le diagnostic et le code de sortie sont identiques à l'octet
        assert_eq!(now.code, before.code, "{}: exit code", case.name);
        if case.name == "help" {
            // Et chaque option d'avant existe encore sous le même nom
            let (old, new) = (String::from_utf8(before.out).unwrap(), usage_text(&now.out));
            for option in old.split_whitespace().filter(|word| word.starts_with("--")) {
                let option = option.trim_end_matches(|last: char| !last.is_ascii_alphanumeric());
                assert!(new.split_whitespace().any(|word| word.starts_with(option)), "{option}");
            }
            continue;
        }
        assert_eq!(now.out, before.out, "{}: standard output", case.name);
        let (old, new) = (first_line(&before.log), first_line(&now.log));
        let place = RENAMED
            .iter()
            .position(|(was, is)| was.as_bytes() == old && is.as_bytes() == new && old != new);
        match place {
            Some(place) => renamed[place] = true,
            None => assert_eq!(text(new), text(old), "{}: diagnostic", case.name),
        }
        if before.code == REFUSED {
            let rest = &now.log[new.len()..];
            assert_eq!(text(rest.trim_ascii_start()), text(&usage.out), "{}: usage", case.name);
        } else if place.is_none() {
            assert_eq!(now.log, before.log, "{}: diagnostic", case.name);
        }
    }
    for ((was, is), met) in RENAMED.iter().zip(renamed) {
        assert!(met, "no command gives {is:?} for {was:?} any more: drop the line");
    }
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("a diagnostic is text")
}

fn usage_text(bytes: &[u8]) -> String {
    text(bytes).to_owned()
}
