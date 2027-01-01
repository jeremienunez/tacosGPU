//! Compare the actual executable with the pinned S12 records. Keep the
//! prompt check and child process sequential so only one GGUF is resident.
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tacosgpu_cli::{with_model, Mode};

const TOKENS: &str = include_str!("../../../fixtures/bonsai-1.7b/token_ids.tsv");
const MESSAGES: &str = include_str!("../../../fixtures/bonsai-1.7b/conversation_tokens.tsv");
const REFERENCE: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
const LIST: &str = "even-numbers";
const CHAT: &str = "chat-with-system";

// Never overwrite an existing file. Remove the fixture even on a failed assertion.
struct SystemFile(PathBuf);

impl Drop for SystemFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn model() -> PathBuf {
    std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("set TACOSGPU_BONSAI_GGUF").into()
}

fn record<'a>(source: &'a str, fields: &[&str]) -> Vec<&'a str> {
    let mut matching = source
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|row| row.starts_with(fields));
    let found = matching.next().expect("missing fixture row");
    assert!(matching.next().is_none(), "duplicate fixture row");
    found
}

fn bytes(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    (0..hex.len()).step_by(2).map(|p| u8::from_str_radix(&hex[p..p + 2], 16).unwrap()).collect()
}

fn ids(row: &[&str]) -> Vec<u32> {
    let tokens: Vec<_> = row.last().unwrap().split(' ').map(|s| s.parse().unwrap()).collect();
    assert_eq!(tokens.len(), row[row.len() - 2].parse::<usize>().unwrap());
    tokens
}

fn command(
    input: &[u8],
    system: Option<&Path>,
    context: usize,
    quota: usize,
    trace: bool,
) -> Output {
    with_options(input, system, context, quota, trace, &[])
}

fn with_options(
    input: &[u8],
    system: Option<&Path>,
    context: usize,
    quota: usize,
    trace: bool,
    options: &[&str],
) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tacosgpu"));
    cmd.arg("--model")
        .arg(model())
        .arg("--context")
        .arg(context.to_string())
        .arg("--max-new-tokens")
        .arg(quota.to_string());
    if let Some(path) = system {
        cmd.args(["--chat", "--system-file"]).arg(path);
    }
    if trace {
        cmd.arg("--trace-ids");
    }
    cmd.args(options);
    let mut child =
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn compare(output: Output, case: &str, expected: &[u8]) {
    assert!(output.status.success(), "{:?}", output);
    assert_eq!(output.stdout, expected);
    let row = record(REFERENCE, &["added", case]);
    let reason = match row[2] {
        "limit" => "Limit",
        "end token 151645" => "Eos",
        other => panic!("unexpected stop {other}"),
    };
    let mut log = Vec::new();
    for token in ids(&row) {
        writeln!(log, "token {token}").unwrap();
    }
    writeln!(log, "stop {reason}").unwrap();
    assert_eq!(output.stderr, log);
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_l03_plain() {
    let prompt = bytes(record(TOKENS, &["tokens", LIST, "plain"])[3]);
    with_model(&model(), 34, |model| {
        let expected = ids(&record(REFERENCE, &["tokens", LIST]));
        assert_eq!(expected.len(), 15);
        assert_eq!(model.prompt(&prompt[..], Mode::Plain)?, expected);
        for case in ["markers-as-text", "spaces-and-line-ends"] {
            let row = record(TOKENS, &["tokens", case, "plain"]);
            assert_eq!(model.prompt(&bytes(row[3])[..], Mode::Plain)?, ids(&row));
        }
        // User-defined markers must also remain ordinary text.
        let text = model.prompt(&b"<think>"[..], Mode::Plain)?;
        assert!(!text.contains(&151667));
        Ok(())
    })
    .unwrap();
    compare(command(&prompt, None, 34, 8, true), LIST, b" 12, 14,");
}

/// The short record, and the plan of its request, with the keys and values in 16 bits.
/// The record is the one of the exact format: eight tokens do not judge a format.
#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn plain_text_in_16_bits() {
    let prompt = bytes(record(TOKENS, &["tokens", LIST, "plain"])[3]);
    let run = |options: &[&str]| with_options(&prompt, None, 34, 8, true, options);
    compare(run(&["--kv-format", "f16"]), LIST, b" 12, 14,");
    let planned = |format, name| planned(34, format, name);
    let cache = 34 * 229_376;
    assert_eq!((planned("f32", "kv_cache"), planned("f16", "kv_cache")), (cache, cache / 2));
    // A token is computed beside its cache: a key and a value of eight heads of 128 numbers.
    let desk = 2 * 8 * 128 * 4;
    let required = planned("f32", "required_bytes") - cache / 2 + desk;
    assert_eq!(planned("f16", "required_bytes"), required);
}

/// A count of the plan of a request.
fn planned(context: usize, format: &str, name: &str) -> usize {
    let mut plan = Command::new(env!("CARGO_BIN_EXE_tacosgpu"));
    plan.arg("--model").arg(model()).args(["--context", &context.to_string(), "--memory-plan"]);
    let output = plan.args(["--kv-format", format]).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let plan = String::from_utf8(output.stdout).unwrap();
    let after = plan.split(&format!("\"{name}\":")).nth(1).expect("a count of the plan");
    after.split([',', '}']).next().unwrap().parse().unwrap()
}

/// The request takes the room that its plan counts in 16 bits: a system that grants a room
/// between the two formats lets it answer, and refuses the one of 32 bits.
#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn room_of_16_bits() {
    const CONTEXT: usize = 2048;
    let [exact, half] =
        ["f32", "f16"].map(|format| planned(CONTEXT, format, "required_bytes") / 1024);
    let granted = (half + (exact - half) / 2).to_string();
    let run = |format: &str| {
        let mut shell = Command::new("sh");
        shell.args(["-c", "ulimit -v \"$0\" && exec \"$@\"", &granted]);
        shell.arg(env!("CARGO_BIN_EXE_tacosgpu")).arg("--model").arg(model());
        shell.args(["--context", &CONTEXT.to_string(), "--max-new-tokens", "1", "--threads", "1"]);
        shell.args(["--kv-format", format, "--prompt-ids", "--trace-ids"]).stdin(Stdio::piped());
        let mut child = shell.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"9707").unwrap();
        let output = child.wait_with_output().unwrap();
        (output.status.success(), String::from_utf8(output.stderr).unwrap())
    };
    // The one-token record of fixtures/bonsai-1.7b/reference_outputs.tsv.
    assert_eq!(run("f16"), (true, "token 25\nstop Limit\n".to_owned()));
    let (answered, log) = run("f32");
    assert!(!answered && log.contains("cannot allocate the memory of this context"), "{log}");
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_l04_chat() {
    let path = model();
    let user = bytes(record(MESSAGES, &["message", CHAT, "1", "user"])[4]);
    let system = bytes(record(MESSAGES, &["message", CHAT, "0", "system"])[4]);
    let file = std::env::temp_dir().join(format!("tacosgpu-system-{}", std::process::id()));
    let mut created = File::create_new(&file).unwrap();
    let system_file = SystemFile(file);
    created.write_all(&system).unwrap();
    drop(created);
    with_model(&path, 34, |model| {
        let expected = ids(&record(REFERENCE, &["tokens", CHAT]));
        assert_eq!(expected.len(), 33);
        assert_eq!(
            model.prompt(&user[..], Mode::Chat(Some(system_file.0.clone()), None))?,
            expected
        );
        let once = bytes(record(MESSAGES, &["message", "chat", "0", "user"])[4]);
        let plain_chat = ids(&record(REFERENCE, &["tokens", "chat"]));
        assert_eq!(model.prompt(&once[..], Mode::Chat(None, None))?, plain_chat);
        Ok(())
    })
    .unwrap();
    let output = command(&user, Some(&system_file.0), 34, 128, true);
    compare(output, CHAT, b"Blue");
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_l05_context() {
    let input = bytes(record(TOKENS, &["tokens", LIST, "plain"])[3]);
    for (context, quota, exit, message) in [
        (14, 1, 1, "tacosgpu: prompt exceeds context\n"),
        (15, 1, 0, "stop ContextFull\n"),
        (15, 0, 0, "stop Limit\n"),
    ] {
        let output = command(&input, None, context, quota, false);
        assert_eq!(output.status.code(), Some(exit), "{output:?}");
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, message.as_bytes());
    }
}

/// The first bytes of the pinned file, which hold its directory.
const FIRST_READ: u64 = 1 << 24;

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_l20_thinking_refused() {
    // Étant donné un modèle dont le gabarit n'a pas ce mode
    // The pinned file, then its start alone, in a file of its length without its weights.
    let (path, mut start) = (model(), Vec::new());
    File::open(&path).unwrap().take(FIRST_READ).read_to_end(&mut start).unwrap();
    let hollow = std::env::temp_dir().join(format!("tacosgpu-hollow-{}", std::process::id()));
    let mut created = File::create_new(&hollow).unwrap();
    let hollow = SystemFile(hollow);
    created.write_all(&start).unwrap();
    created.set_len(fs::metadata(&path).unwrap().len()).unwrap();
    drop(created);
    let ask = |path: &Path, options: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tacosgpu"));
        cmd.arg("--model").arg(path).args(["--context", "64", "--max-new-tokens", "0"]);
        cmd.args(options).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().unwrap();
        // A command that refuses its options reads no input.
        let _ = child.stdin.take().unwrap().write_all(b"Hi");
        let output = child.wait_with_output().unwrap();
        assert!(output.stdout.is_empty());
        let log = String::from_utf8(output.stderr).unwrap();
        (output.status.code(), log.lines().next().unwrap().to_owned())
    };

    // Quand je le demande
    for options in [&["--chat", "--think"][..], &["--chat", "--set", "think=on"]] {
        // Alors la demande est refusée par le nom du réglage, avant la lecture des poids
        let reason = "--think: the chat template of this model has no thinking";
        assert_eq!(ask(&hollow.0, options), (Some(2), reason.to_owned()), "{options:?}");
    }
    let (code, reason) = ask(&hollow.0, &["--chat"]);
    assert_eq!(code, Some(1), "the weights are read, and are not those: {reason}");

    // Et la conversation sans réflexion reste ouverte
    assert_eq!(ask(&path, &["--chat", "--set", "think=off"]), (Some(0), "stop Limit".to_owned()));
    with_model(&path, 64, |model| {
        let ids = |think| model.prompt(&b"Hi"[..], Mode::Chat(None, think));
        assert_eq!(ids(Some(false))?, ids(None)?);
        assert_eq!(ids(Some(true)), Err("cannot encode conversation"));
        Ok(())
    })
    .unwrap();
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn invalid_stdin_with_a_verified_model() {
    for (input, message) in [
        (&b""[..], "empty input"),
        (b"private\xff", "input is not UTF-8"),
        (&[b'a'; 1024], "input exceeds byte limit"),
    ] {
        let output = command(input, None, 1, 1, true);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, format!("tacosgpu: {message}\n").as_bytes());
    }
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_m11_admission() {
    use std::io::Read;
    use tacosgpu_cli::{NativePlan, PlanError};
    use tacosgpu_core::Error;

    let source = model();
    // A copy of just the verified directory. Extend the file sparsely to
    // the expected size so an early full-file read would fail the hash.
    let path = std::env::temp_dir().join(format!("tg009-directory-{}", std::process::id()));
    let mut file = File::create_new(&path).unwrap();
    let tmp = SystemFile(path);
    let mut prefix = File::open(&source).unwrap().take(5_945_120);
    assert_eq!(std::io::copy(&mut prefix, &mut file).unwrap(), 5_945_120);
    file.set_len(248_302_272).unwrap();
    drop(file);
    for n in [512usize, 2048] {
        let arena = 4 * (n * 57_344 + 2_048 + 22_784 + n + 151_669);
        // Longest decoded token 128, seven u32 work words per input byte.
        let text = (2 * (128 * n + 1)) + 7 * 4 * 128 * n + 4 * n + 128 + (128 + 3) * 3;
        let scalar = 248_302_273 + 4_520_472 + 2_097_152 + text + arena;
        for threads in 1..=4 {
            let helpers = (threads - 1) * 4 * (6144 + 151_669usize.div_ceil(threads));
            let exact = scalar + helpers;
            let plan = NativePlan::read(&tmp.0, n, Some(threads), Some(exact)).unwrap();
            assert_eq!(plan.ledger.kv_cache, 229_376 * n);
            assert_eq!(plan.arena_bytes, arena);
            assert_eq!(plan.text_bytes, text);
            assert_eq!(plan.helper_bytes, helpers);
            assert_eq!(plan.threads, threads);
            assert_eq!(plan.required_bytes, exact);
            assert_eq!(plan.ledger.total_bytes(), Ok(exact));
            let err = NativePlan::read(&source, n, Some(threads), Some(exact - 1)).unwrap_err();
            assert!(
                matches!(err,PlanError::Memory(Error::InsufficientMemory{required,budget}) if required==exact && budget==exact-1)
            );
        }

        let command = |path: &Path, budget: usize, dry: bool| {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_tacosgpu"));
            cmd.arg("--model")
                .arg(path)
                .arg("--context")
                .arg(n.to_string())
                .args(["--threads", "1", "--memory-budget-bytes"])
                .arg(budget.to_string());
            if dry {
                cmd.arg("--memory-plan");
            } else {
                cmd.args(["--max-new-tokens", "1", "--trace-ids"]);
            }
            let mut p = cmd
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            if !dry && path == source {
                p.stdin.take().unwrap().write_all(b"Hello").unwrap();
            }
            p.wait_with_output().unwrap()
        };
        let report = command(&tmp.0, scalar, true);
        assert!(report.status.success());
        let json = String::from_utf8(report.stdout).unwrap();
        assert!(json.contains(&format!("\"required_bytes\":{scalar},")));
        let refused = command(&tmp.0, scalar - 1, false);
        assert_eq!(refused.status.code(), Some(1));
        assert!(refused.stdout.is_empty());
        assert_eq!(
            String::from_utf8(refused.stderr).unwrap(),
            format!(
                "tacosgpu: InsufficientMemory {{ required: {scalar}, budget: {} }}\n",
                scalar - 1
            )
        );
        let corrupt = command(&tmp.0, scalar, false);
        assert_eq!(corrupt.status.code(), Some(1));
        assert!(String::from_utf8(corrupt.stderr).unwrap().contains("SHA-256"));
        let valid = command(&source, scalar, false);
        assert!(valid.status.success(), "{valid:?}");
        assert_eq!(valid.stdout, b":");
        assert_eq!(valid.stderr, b"token 25\nstop Limit\n");
    }
}
