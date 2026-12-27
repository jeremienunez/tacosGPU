//! Compare the actual executable with the pinned S12 records. Keep the
//! prompt check and child process sequential so only one GGUF is resident.
use std::fs::{self, File};
use std::io::Write;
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
        assert_eq!(model.prompt(&user[..], Mode::Chat(Some(system_file.0.clone())))?, expected);
        let once = bytes(record(MESSAGES, &["message", "chat", "0", "user"])[4]);
        let plain_chat = ids(&record(REFERENCE, &["tokens", "chat"]));
        assert_eq!(model.prompt(&once[..], Mode::Chat(None))?, plain_chat);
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
