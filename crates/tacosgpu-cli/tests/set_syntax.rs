//! Scenarios n06 and n07 of features/settings.feature: a setting given by `--set name=value`.
//!
//! The command runs in the process, by the function that the program calls. A small
//! hybrid model of fixtures/hybrid takes every setting of the table: `support/small.rs`
//! writes it and admits it. A refusal is asked of a file that does not exist: nothing
//! but the options can refuse the command.
//!
//! A switch is written `name=on`, as its option turns it on, or `name=off`. A refusal
//! never quotes what was written: an unknown name is refused under `--set` itself.
#[path = "support/small.rs"]
mod small;

use small::{small, stated, Gave, A_FLOAT, CONTEXT, DONE, REFUSED};
use std::ffi::OsString;
use tacosgpu_cli::{command, Admitted, USAGE};
use tacosgpu_core::{SettingKind, SETTINGS};

/// A file that is not there, and the name that no diagnostic may quote.
const ABSENT: &str = "private.gguf";
const SET: &str = "--set";
const TRACE: &str = "--trace-settings";
const ON: &str = "on";
const OFF: &str = "off";
const QUOTA: &str = "3";
/// A group of the rule int8 that divides the widths of the small model.
const GROUP: &str = "32";
const BUDGET: &str = "4000000000";
/// The settings of a conversation.
const OF_CHAT: [&str; 4] = ["chat", "system-file", "think", "turns"];

/// One setting given two ways: its value, and the rest of a command that takes it.
struct Case {
    value: String,
    rest: Vec<String>,
    input: String,
}

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn run(list: &[Admitted], args: &[String], input: &str) -> Gave {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let (mut out, mut log) = (Vec::new(), Vec::new());
    let code = command(&args, list, input.as_bytes(), &mut out, &mut log);
    Gave { code, out: String::from_utf8(out).unwrap(), log: String::from_utf8(log).unwrap() }
}

/// The value of each setting of the table, and a command around it that is complete
/// without it. A setting that the table gains has no case here, and fails the test.
fn case(name: &str, model: &str) -> Case {
    let ids = stated(A_FLOAT, "text").to_owned();
    let generation = ["--model", model, "--context", CONTEXT, "--max-new-tokens", QUOTA];
    let traced = [&generation[..], &["--prompt-ids", TRACE]].concat();
    let without = |name: &str| -> Vec<String> {
        let flag = format!("--{name}");
        let at = traced.iter().position(|word| *word == flag).expect("an option of the base");
        let takes = if name == "prompt-ids" { 1 } else { 2 };
        [&traced[..at], &traced[at + takes..]].concat().iter().map(|w| (*w).to_owned()).collect()
    };
    let (value, rest, input) = match name {
        "model" => (model, without(name), ids),
        "context" => (CONTEXT, without(name), ids),
        "max-new-tokens" => (QUOTA, without(name), ids),
        "prompt-ids" => (ON, without(name), ids),
        "trace-settings" => (ON, words(&[&generation[..], &["--prompt-ids"]].concat()), ids),
        "backend" => ("cpu", words(&traced), ids),
        "threads" => ("1", words(&traced), ids),
        "memory-budget-bytes" => (BUDGET, words(&traced), ids),
        "trace-ids" | "ignore-end-of-text" => (ON, words(&traced), ids),
        "activation" => ("int8", words(&traced), ids),
        "activation-group" => {
            (GROUP, words(&[&traced[..], &["--activation", "int8"]].concat()), ids)
        }
        "kv-format" => ("f16", words(&traced), ids),
        // A plan takes neither a quota nor a prompt.
        "memory-plan" => (ON, words(&[&generation[..4], &[TRACE]].concat()), String::new()),
        // A message takes text, not token numbers.
        "chat" => (ON, words(&[&generation[..], &[TRACE]].concat()), "Hello".to_owned()),
        "system-file" => {
            (model, words(&[&generation[..], &[TRACE, "--chat"]].concat()), "Hello".to_owned())
        }
        "think" => (ON, words(&[&generation[..], &[TRACE, "--chat"]].concat()), "Hello".to_owned()),
        "turns" => {
            (ON, words(&[&generation[..], &[TRACE, "--chat"]].concat()), "user\tHello".to_owned())
        }
        other => panic!("no case for the setting {other}: give it one"),
    };
    Case { value: value.to_owned(), rest, input }
}

fn with(rest: &[String], more: &[&str]) -> Vec<String> {
    rest.iter().cloned().chain(more.iter().map(|word| (*word).to_owned())).collect()
}

#[test]
fn bdd_n06_set_syntax() {
    let model = small("a");
    let path = model.path.display().to_string();
    let mut traced = 0;
    // Étant donné chaque réglage de la table
    for setting in &SETTINGS {
        let name = setting.name;
        let Case { value, rest, input } = case(name, &path);
        let flag = format!("--{name}");
        let option = match setting.kind {
            SettingKind::Switch => with(&rest, &[flag.as_str()]),
            _ => with(&rest, &[flag.as_str(), value.as_str()]),
        };
        // Quand je le donne par `--set nom=valeur`
        let set = format!("{name}={value}");
        let by_option = run(&model.list, &option, &input);
        let by_set = run(&model.list, &with(&rest, &[SET, set.as_str()]), &input);
        // Alors l'effet est celui de son option
        assert_eq!(by_set, by_option, "{name}");
        // Et la trace des réglages écrit la même valeur et la même origine
        let line = |gave: &Gave| {
            let start = format!("setting {name} ");
            gave.log.lines().find(|line| line.starts_with(&start)).map(str::to_owned)
        };
        match line(&by_option) {
            Some(written) => {
                assert_eq!(written, format!("setting {name} given {value}"));
                assert_eq!(line(&by_set), Some(written), "{name}");
                traced += 1;
            }
            // Only a command refused for its options writes no trace.
            None => assert_eq!(by_option.code, REFUSED, "{name}: {}", by_option.log),
        }
    }
    // A chat template that is not proven refuses its settings, the same way by
    // both writings, before any trace. Every other setting is traced.
    let chat = SETTINGS.iter().filter(|s| OF_CHAT.contains(&s.name)).count();
    assert!(traced >= SETTINGS.len() - chat, "{traced} settings traced");

    // A switch written off stays off, and the trace says that it was given.
    let Case { rest, input, .. } = case("trace-ids", &path);
    let quiet = run(&model.list, &rest, &input);
    let off = run(&model.list, &with(&rest, &[SET, format!("trace-ids={OFF}").as_str()]), &input);
    assert_eq!((off.code, &off.out), (DONE, &quiet.out));
    let (absent, given) = ("setting trace-ids absent off", "setting trace-ids given off");
    assert_eq!(off.log, quiet.log.replace(absent, given));
    assert_ne!(off.log, quiet.log);
}

/// A command refused for its options: its code, nothing on the output, its reason on
/// the first line, then the usage; and no word of the file that it was given.
fn refused(args: &[String], reason: &str) {
    let gave = run(&[], args, "");
    assert_eq!(gave.code, REFUSED, "{args:?}: {}", gave.log);
    assert_eq!(gave.out, "", "{args:?}");
    assert_eq!(gave.log, format!("{reason}\n{USAGE}\n"), "{args:?}");
    assert!(!gave.log.contains("private"), "{args:?}");
}

#[test]
fn bdd_n07_set_faults() {
    let base = words(&["--model", ABSENT, "--context", CONTEXT, "--max-new-tokens", QUOTA]);
    // Étant donné un `--set` au nom inconnu
    // Quand je lance la commande
    // Alors elle est refusée avant l'ouverture du modèle, par le nom du réglage
    for unknown in ["frobnicate=1", "=4", "Context=64", "--context=64", "set=1"] {
        refused(&with(&base, &[SET, unknown]), "--set: unknown setting");
    }
    // sans valeur
    refused(&with(&base, &[SET]), "--set: expected NAME=VALUE");
    refused(&with(&base[..2], &[SET, "context"]), "--set context: expected context=VALUE");
    refused(&with(&base, &[SET, "chat"]), "--set chat: expected chat=VALUE");
    refused(
        &with(&base[..2], &[SET, "context="]),
        "--context: expected an unsigned decimal integer",
    );
    refused(&with(&base, &[SET, "threads=two"]), "--threads: expected an unsigned decimal integer");
    refused(&with(&base[2..], &[SET, "model="]), "--model: expected a file path");
    refused(&with(&base[2..], &[SET, "model=-x"]), "--model: expected a file path");
    refused(&with(&base, &[SET, "activation="]), "--activation: expected float|int8");
    for written in ["chat=", "chat=yes", "chat=ON", "chat=1"] {
        refused(&with(&base, &[SET, written]), "--set chat: expected on|off");
    }
    for setting in &SETTINGS {
        let name = setting.name;
        let Case { value, .. } = case(name, ABSENT);
        let (flag, set) = (format!("--{name}"), format!("{name}={value}"));
        let option: Vec<&str> = match setting.kind {
            SettingKind::Switch => vec![flag.as_str()],
            _ => vec![flag.as_str(), value.as_str()],
        };
        let (twice, repeated) = ([SET, set.as_str()], format!("--{name}: repeated argument"));
        // écrit deux fois
        refused(&with(&with(&[], &twice), &twice), &repeated);
        // ou donné en même temps que son option, dans un ordre ou dans l'autre
        refused(&with(&with(&[], &option), &twice), &repeated);
        refused(&with(&with(&[], &twice), &option), &repeated);
    }
    // A switch written off, then given by its option, is given twice too.
    refused(&with(&base, &[SET, "chat=off", "--chat"]), "--chat: repeated argument");
}
