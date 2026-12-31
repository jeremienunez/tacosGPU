//! Scenario l19 of features/cli.feature: the 1.7B file past the bound of the context that
//! the command wrote before it read the file.
//!
//! long_context/reference.tsv holds what llama.cpp computes on the prompt of
//! long_context/prompts.json. `scripts/reference_outputs.py --prompts` writes the record,
//! as it writes fixtures/bonsai-1.7b/reference_outputs.tsv; the file keeps its lines but
//! the rows before the last token of the prompt, and docs/REFERENCE.md gives both
//! commands. The continuation stops before the first close choice of the reference: the
//! test reads in the rows that each of its tokens leads the next candidate by more than
//! twice the tolerance, so a computation within the tolerance chooses the same, and the
//! same tokens are asked of the program.
//!
//! `TACOSGPU_BONSAI_GGUF` gives the pinned 1.7B file. The prompt is given as token
//! numbers, those of the reference. On a processor that has only the scalar path the
//! prefill computes for more than 26 minutes on one thread.
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const MODEL: &str = "TACOSGPU_BONSAI_GGUF";
const RECORD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/long_context/reference.tsv");
const CASE: &str = "long";
/// The bound of the context that the command wrote before it read the file.
const BOUND_BEFORE: usize = 2048;
const FAILED: i32 = 1;
/// Twice the tolerance of the comparison, the lead under which scripts/reference_rows.py
/// calls a choice close. A token that leads by more is chosen within the tolerance too.
const MARGIN: f64 = 1.0;

/// The fields of the only line of the record that starts with `start`.
fn fields<'a>(record: &'a str, start: &[&str]) -> Vec<&'a str> {
    let mut matching = record
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|row| row.starts_with(start));
    let found = matching.next().unwrap_or_else(|| panic!("no line {start:?}"));
    assert!(matching.next().is_none(), "two lines {start:?}");
    found
}

/// The tokens that end a line, as many as the field before them counts.
fn ids(row: &[&str]) -> Vec<u32> {
    let tokens: Vec<u32> = row.last().unwrap().split(' ').map(|id| id.parse().unwrap()).collect();
    assert_eq!(tokens.len(), row[row.len() - 2].parse::<usize>().unwrap());
    tokens
}

/// The two highest scores after the token at a position, each with its token.
fn leaders(record: &str, position: usize) -> [(u32, f64); 2] {
    let at = position.to_string();
    let row = fields(record, &["row", CASE, &at]);
    let mut tops = row[4].split(' ').map(|top| {
        let (token, score) = top.split_once(':').expect("a token and its score");
        (token.parse().unwrap(), score.parse().unwrap())
    });
    [tops.next().expect("a first score"), tops.next().expect("a second score")]
}

fn run(options: &[&str], input: &str) -> Output {
    let model: PathBuf = std::env::var_os(MODEL).unwrap_or_else(|| panic!("set {MODEL}")).into();
    let mut child = Command::new(env!("CARGO_BIN_EXE_tacosgpu"))
        .arg("--model")
        .arg(model)
        .args(options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    // A command refused before it reads may have closed its input already.
    let _ = child.stdin.take().expect("an input").write_all(input.as_bytes());
    child.wait_with_output().expect("the program ends")
}

/// A count of bytes of a plan, by the name of its field.
fn counted(plan: &Output, field: &str) -> u64 {
    assert!(plan.status.success(), "{plan:?}");
    let out = String::from_utf8(plan.stdout.clone()).expect("a plan");
    let after = out.split(&format!("\"{field}\":")).nth(1).unwrap_or_else(|| panic!("no {field}"));
    after.split([',', '}']).next().unwrap().parse().expect("a count")
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF, and more than 26 minutes of one thread"]
#[test]
fn bdd_l19_dense_long_context() {
    // Étant donné un prompt plus long que l'ancienne borne du contexte
    let record = fs::read_to_string(RECORD).expect("the reference of the long prompt");
    let prompt = ids(&fields(&record, &["tokens", CASE]));
    assert!(prompt.len() > BOUND_BEFORE, "the prompt has {} tokens", prompt.len());
    let added = fields(&record, &["added", CASE]);
    assert_eq!(added[2], "limit", "the reference stops on its quota");
    let wanted = ids(&added);
    for (step, &token) in wanted.iter().enumerate() {
        let [(first, high), (_, next)] = leaders(&record, prompt.len() - 1 + step);
        assert_eq!(first, token, "step {step}: the reference adds its highest score");
        assert!(high - next > MARGIN, "step {step}: token {token} leads by {}", high - next);
    }
    // A context that holds the prompt and what follows, with one place to spare.
    let context = (prompt.len() + wanted.len() + 1).to_string();
    let quota = wanted.len().to_string();
    let input: String = prompt.iter().map(|id| format!("{id} ")).collect();

    // Et le relevé mémoire compte ce contexte avant toute allocation
    let plan = run(&["--context", &context, "--memory-plan"], "");
    let before = run(&["--context", &BOUND_BEFORE.to_string(), "--memory-plan"], "");
    assert!(String::from_utf8_lossy(&plan.stdout).starts_with(&format!("{{\"context\":{context},")));
    assert!(counted(&plan, "kv_cache") > counted(&before, "kv_cache"));
    let required = counted(&plan, "required_bytes");
    assert!(required > counted(&before, "required_bytes"));
    let short = (required - 1).to_string();
    let generation = ["--context", &context, "--max-new-tokens", &quota, "--prompt-ids"];
    let lacking = run(&[&generation[..], &["--memory-budget-bytes", &short]].concat(), &input);
    let reason =
        format!("tacosgpu: InsufficientMemory {{ required: {required}, budget: {short} }}\n");
    assert_eq!(lacking.status.code(), Some(FAILED), "{lacking:?}");
    assert!(lacking.stdout.is_empty());
    assert_eq!(String::from_utf8(lacking.stderr).expect("a diagnostic"), reason);

    // Quand je génère avec un contexte qui le contient
    let found = run(&[&generation[..], &["--trace-ids"]].concat(), &input);
    // Alors les tokens sont ceux de llama.cpp sur le même fichier, ou l'écart est classé
    // par sa marge : la référence s'arrête avant son premier choix serré
    assert!(found.status.success(), "{found:?}");
    let mut log: String = wanted.iter().map(|token| format!("token {token}\n")).collect();
    log.push_str("stop Limit\n");
    assert_eq!(String::from_utf8(found.stderr).expect("a diagnostic"), log);
}
