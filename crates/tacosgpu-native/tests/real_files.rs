//! Scenario l19 of features/cli.feature: the program on the published 1.7B file and the graphics
//! card of this computer. Run by hand, never by a hosted workflow: it computes.
//!
//!     TACOSGPU_BONSAI_GGUF=/path/to/the/file cargo test --release --test real_files -- --ignored
//!
//! The requests that were recorded with another engine are played by scripts/native_requests.py.
use std::ffi::OsString;
use std::path::PathBuf;
use tacosgpu_cli::{command_on, ADMITTED};
use tacosgpu_native::Found;

const MODEL: &str = "TACOSGPU_BONSAI_GGUF";
/// What llama.cpp adds to a prompt of 2,593 tokens: docs/REFERENCE.md.
const RECORD: &str = include_str!("../../../fixtures/bonsai-1.7b/long_reference.tsv");
/// The longest context that the command line took for this file before it read the bound there.
const FORMER_BOUND: usize = 2_048;
/// How many tokens of this prompt a short text takes, and how many it adds: a card made in software
/// computes on the processor, and takes its time.
const SHORT: usize = 8;
const DONE: u8 = 0;
const FAILED: u8 = 1;

/// The last field of the line that starts with these fields.
fn recorded(fields: &str) -> &'static str {
    let mut lines = RECORD.lines().filter(|line| line.starts_with(fields));
    let line = lines.next().unwrap_or_else(|| panic!("no line {fields}"));
    line.rsplit('\t').next().expect("a field")
}

type Find = fn() -> Option<Found>;

/// The command on the graphics card: its exit code, what it wrote and what it traced.
fn gave(options: &[&str], input: &str) -> (u8, String, String) {
    gave_on(Found::graphics, &[&["--backend", "gpu"], options].concat(), input)
}

/// The same with this way to find a card, which these options may leave aside.
fn gave_on(find: Find, options: &[&str], input: &str) -> (u8, String, String) {
    let path: PathBuf = std::env::var_os(MODEL).unwrap_or_else(|| panic!("set {MODEL}")).into();
    let mut args: Vec<OsString> = vec!["--model".into(), path.into()];
    args.extend(options.iter().map(OsString::from));
    let (mut out, mut log) = (Vec::new(), Vec::new());
    let code = command_on(&args, &ADMITTED, find, input.as_bytes(), &mut out, &mut log);
    let [out, log] = [out, log].map(|bytes| String::from_utf8(bytes).expect("UTF-8"));
    (code, out, log)
}

/// Generate after the long prompt under `rule`, and hold the tokens to those of the record.
fn holds_the_long_prompt(rule: &str) {
    // Étant donné un prompt plus long que l'ancienne borne du contexte
    let (prompt, added) = (recorded("tokens\tlong\t"), recorded("added\tlong\t"));
    let [length, quota] = [prompt, added].map(|tokens| tokens.split(' ').count());
    assert!(length > FORMER_BOUND);
    let [context, quota] = [length + quota, quota].map(|count| count.to_string());

    // Et le relevé mémoire compte ce contexte avant toute allocation
    let (code, plan, log) = gave(&["--memory-plan", "--context", &context], "");
    assert_eq!(code, DONE, "{log}");
    let needed = plan.split("\"required_bytes\":").nth(1).expect("the bytes of the plan");
    let needed: u64 = needed.split(',').next().unwrap().parse().unwrap();
    let asked = |budget: u64| {
        let budget = budget.to_string();
        let length = ["--context", &context, "--max-new-tokens", &quota, "--activation", rule];
        let more = ["--prompt-ids", "--trace-ids", "--memory-budget-bytes", &budget];
        gave(&[&length[..], &more].concat(), prompt)
    };
    let (code, out, log) = asked(needed - 1);
    assert_eq!((code, out.as_str()), (FAILED, ""), "{log}");
    assert!(log.starts_with("tacosgpu: --memory-budget-bytes: "), "{log}");

    // Quand je génère avec un contexte qui le contient
    let (code, _, log) = asked(needed);
    // Alors les tokens sont ceux de llama.cpp sur le même fichier
    let tokens = added.split(' ').map(|token| format!("token {token}\n")).collect::<String>();
    let (given, stop) = log.split_once("stop ").unwrap_or_else(|| panic!("{log}"));
    assert_eq!((code, given), (DONE, tokens.as_str()), "{rule}");
    assert!(["Limit\n", "ContextFull\n"].contains(&stop), "{stop}");
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF and a graphics card"]
#[test]
fn bdd_l19_dense_long_context() {
    holds_the_long_prompt("float");
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF and a graphics card"]
#[test]
fn the_rule_of_8_bits_gives_the_same_tokens_after_the_long_prompt() {
    holds_the_long_prompt("int8");
}

/// The processor computes this file under one rule, the one of floats: the record of the long prompt
/// is what holds the other. A missing card is a failure, never a proof that passed.
fn holds_a_short_text(kind: &str, find: Find) {
    assert!(find().is_some(), "{kind}: this machine has no such card");
    let prompt = recorded("tokens\tlong\t").split(' ').take(SHORT).collect::<Vec<_>>().join(" ");
    let (quota, context) = (SHORT.to_string(), (SHORT + SHORT).to_string());
    let asked = |find: Find, backend: &[&str]| {
        let length = ["--context", &context, "--max-new-tokens", &quota];
        let words = [&length[..], &["--prompt-ids", "--trace-ids"], backend].concat();
        gave_on(find, &words, &prompt)
    };
    let of_the_processor = asked(|| None, &["--backend", "cpu"]);
    assert_eq!(of_the_processor.0, DONE, "{}", of_the_processor.2);
    let of_the_card = asked(find, &["--backend", "gpu", "--activation", "float"]);
    assert_eq!(of_the_card, of_the_processor, "{kind}");
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF and a graphics card"]
#[test]
fn a_short_text_has_the_tokens_of_the_processor_on_the_graphics_card() {
    holds_a_short_text("graphics", Found::graphics);
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF and the software card of Vulkan"]
#[test]
fn a_short_text_has_the_tokens_of_the_processor_on_the_software_card() {
    holds_a_short_text("software", Found::software);
}
