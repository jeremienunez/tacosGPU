//! Scenario w102 of features/gpu.feature, and what the command gives on a graphics card.
//!
//! The card is the simulated one of tacosgpu-gpu: it holds the rules of the standard, computes
//! nothing, and chooses tokens that follow from the whole text that it holds. They are never
//! those of the processor: a token that came from there would be seen. The real cards are held
//! by crates/tacosgpu-native/tests/judge.rs, with the same command.
#[path = "support/small.rs"]
mod small;
#[path = "../../tacosgpu-gpu/tests/support/strict_card.rs"]
mod strict_card;

use small::file::{self, record::directory::u32_value};
use small::{readable, set, small, stated, text_of, tokens, traced, written};
use small::{Gave, Small, A_FLOAT, CONTEXT, DONE, FAILED, REFUSED};
use std::ffi::OsString;
use strict_card::{Script, Seen, StrictAdapter};
use tacosgpu_cli::{command, command_on, Admitted, USAGE};
use tacosgpu_gpu::{CardFault, Limit, Offer};

const GPU: [&str; 2] = ["--backend", "gpu"];
/// The rule that the kernels have for the ternary files, as the small models are.
const INT8: [&str; 2] = ["--activation", "int8"];
const IDS: [&str; 3] = ["--prompt-ids", "--trace-ids", "--ignore-end-of-text"];
/// The tokens of an answer that ends before the context does.
const FEW: usize = 6;
/// A binding that no table of a model fits in.
const TINY: u64 = 256;

/// What the standard promises of every card.
fn offer() -> Offer {
    Offer::new(|limit: Limit| Some(limit.guaranteed()), &[])
}

/// A card that does what it is asked, for the small model `name`.
fn sound(name: &str) -> Script {
    let vocabulary = file::small::number(name, "vocabulary");
    Script { vocabulary: vocabulary as u32, ..Script::default() }
}

/// The command with these options and that rule on a card, and the card seen from outside.
fn on(
    model: &Small,
    (offer, script): (Offer, Script),
    options: &[&str],
    input: &str,
) -> (Gave, Seen) {
    let adapter = StrictAdapter::new(offer, script);
    let seen = adapter.seen.clone();
    (run(model, Some(adapter), &[&GPU[..], &INT8, options].concat(), input), seen)
}

/// The command of a program that has graphics cards, on a machine that has `card`.
fn run(model: &Small, card: Option<StrictAdapter>, options: &[&str], input: &str) -> Gave {
    let mut args: Vec<OsString> = vec!["--model".into(), (&model.path).into()];
    args.extend(options.iter().map(OsString::from));
    let (mut out, mut log) = (Vec::new(), Vec::new());
    let code = command_on(&args, &model.list, || card, input.as_bytes(), &mut out, &mut log);
    Gave { code, out: String::from_utf8(out).unwrap(), log: String::from_utf8(log).unwrap() }
}

/// The tokens that the card chooses after `prompt`, until `limit` of them or the whole context.
fn chosen(script: &Script, prompt: &[u32], limit: usize) -> Vec<u32> {
    let (mut text, context) = (prompt.to_vec(), CONTEXT.parse().unwrap());
    while text.len() < context && text.len() - prompt.len() < limit {
        text.push(script.chosen(&text));
    }
    text.split_off(prompt.len())
}

/// A number of the plan, as `--memory-plan` writes it.
fn planned(plan: &str, name: &str) -> u64 {
    let rest = plan.split(&format!("\"{name}\":")).nth(1).unwrap_or_else(|| panic!("{plan}"));
    rest.split([',', '}']).next().unwrap().parse().unwrap()
}

#[test]
fn a_command_on_a_card_gives_the_tokens_that_the_card_chose() {
    let (model, script) = (small("a"), sound("a"));
    let (prompt, ids) = (stated(A_FLOAT, "text"), tokens(A_FLOAT, "text"));
    // To the quota, then to the end of the context.
    for (quota, limit, stop) in
        [(&["--max-new-tokens", "6"][..], FEW, "Limit"), (&[], usize::MAX, "ContextFull")]
    {
        let options = [&IDS[..], quota].concat();
        let (gave, seen) = on(&model, (offer(), script.clone()), &options, prompt);
        let wanted = chosen(&script, &ids, limit);
        assert_eq!((gave.code, gave.log), (DONE, traced(&wanted, stop)));
        assert_eq!(gave.out, text_of(&wanted));
        assert!(seen.borrow().closed, "the card is given back");
    }
    // The end that the file names ends the text, and is not given.
    let right = chosen(&script, &ids, usize::MAX);
    let end = right[FEW];
    let before = right.iter().position(|token| *token == end).expect("its first place");
    let mut directory = readable("a");
    set(&mut directory, file::END, u32_value(end));
    let ending = written("a", &file::written("a", &directory));
    let (gave, _) = on(&ending, (offer(), script), &IDS[..2], prompt);
    assert_eq!((gave.code, gave.log), (DONE, traced(&right[..before], "Eos")));
}

#[test]
fn the_same_program_computes_on_the_processor_unless_a_card_is_asked_of_it() {
    let model = small("a");
    let options = [&IDS[..], &["--max-new-tokens", "6"]].concat();
    let input = stated(A_FLOAT, "text");
    let usual = {
        let mut args: Vec<OsString> = vec!["--model".into(), (&model.path).into()];
        args.extend(options.iter().map(OsString::from));
        let (mut out, mut log) = (Vec::new(), Vec::new());
        let code = command(&args, &model.list, input.as_bytes(), &mut out, &mut log);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(log).unwrap())
    };
    for more in [&[][..], &["--backend", "cpu"]] {
        // A machine without a card answers as well: it is not looked for.
        let gave = run(&model, None, &[&options[..], more].concat(), input);
        assert_eq!((gave.code, gave.out, gave.log), usual, "{more:?}");
    }
}

#[test]
fn bdd_w102_native_refuses_without_fallback() {
    let (model, script) = (small("a"), sound("a"));
    let (input, ids) = (stated(A_FLOAT, "text"), tokens(A_FLOAT, "text"));
    let refused = |gave: &Gave, reason: &str, what: &str| {
        assert_eq!((gave.code, gave.out.as_str()), (FAILED, ""), "{what}: {}", gave.log);
        // Et aucun token n'est calculé sur le CPU à la place
        assert!(!gave.log.contains("token "), "{what}: {}", gave.log);
        assert!(gave.log.starts_with(reason), "{what}: {}", gave.log);
    };
    // Étant donné le backend GPU demandé par son nom
    // Quand la carte manque
    let gave = run(&model, None, &[&GPU[..], &IDS].concat(), input);
    // Alors la commande est refusée avec la raison et le nom du réglage
    refused(&gave, "tacosgpu: --backend: no graphics card was found", "no card");

    // se perd, à chaque attente, au chargement puis pendant le texte
    let right = traced(&chosen(&script, &ids, usize::MAX), "ContextFull");
    let (mut loading, mut answering) = (0, 0);
    for rank in 0.. {
        let script = Script { fails: Some((rank, CardFault::Lost)), ..script.clone() };
        let (gave, seen) = on(&model, (offer(), script), &IDS, input);
        if gave.code == DONE {
            assert_eq!(gave.log, right);
            break;
        }
        assert_eq!(gave.code, FAILED, "{rank}: {}", gave.log);
        let (given, reason) = gave.log.rsplit_once("tacosgpu: ").expect("a reason");
        assert_eq!(reason, "--backend: the card is lost\n", "{rank}");
        assert!(right.starts_with(given), "{rank}: the tokens that it gave stay");
        // The first wait is the opening itself: no card was had, and none is to give back.
        assert_eq!(seen.borrow().closed, rank > 0, "{rank}");
        *(if given.is_empty() { &mut loading } else { &mut answering }) += 1;
    }
    assert!(loading > 0 && answering > 0, "lost {loading} then {answering} times");

    // refuse au chargement la mémoire
    let plan = on(&model, (offer(), script.clone()), &["--memory-plan"], "").0.out;
    let [opening, whole] = ["opening_bytes", "required_bytes"].map(|name| planned(&plan, name));
    assert!(opening < whole, "{plan}");
    let short = Script { room: Some(opening - 1), ..script.clone() };
    let (gave, _) = on(&model, (offer(), short), &IDS, input);
    refused(&gave, "tacosgpu: --context: there is no room for the ", "no room");

    // ou une limite du plan
    let narrow = |limit: Limit| match limit {
        Limit::BufferSize | Limit::BindingSize => Some(TINY),
        other => Some(other.guaranteed()),
    };
    let (gave, seen) = on(&model, (Offer::new(narrow, &[]), script), &IDS, input);
    refused(&gave, "tacosgpu: --", "a narrow card");
    assert!(gave.log.contains(" needs ") && gave.log.contains("the card offers 256"));
    assert!(seen.borrow().waits.is_empty(), "the card is not even opened");
}

#[test]
fn a_card_that_is_full_on_the_way_ends_the_text_and_keeps_its_tokens() {
    let (model, script) = (small("a"), sound("a"));
    let (input, ids) = (stated(A_FLOAT, "text"), tokens(A_FLOAT, "text"));
    let plan = on(&model, (offer(), script.clone()), &["--memory-plan"], "").0.out;
    let names = ["opening_bytes", "required_bytes", "kv_bytes_per_token"];
    let [opening, whole, token] = names.map(|name| planned(&plan, name));
    let right = chosen(&script, &ids, usize::MAX);
    let mut ended = Vec::new();
    for room in (opening..whole).step_by(token as usize) {
        let script = Script { room: Some(room), ..script.clone() };
        let (gave, _) = on(&model, (offer(), script), &IDS, input);
        let given = gave.log.lines().filter(|line| line.starts_with("token ")).count();
        let Some((tokens, reason)) = gave.log.split_once("--context: ") else {
            assert_eq!((gave.code, gave.log), (DONE, traced(&right, "ContextFull")), "{room}");
            continue;
        };
        if gave.code == FAILED {
            // Not even the prompt has its places.
            assert_eq!((tokens, given), ("tacosgpu: ", 0), "{room}");
            continue;
        }
        assert_eq!((gave.code, gave.out), (DONE, text_of(&right[..given])), "{room}");
        assert!(reason.starts_with("there is no room for the "), "{reason}");
        assert!(reason.ends_with("\nstop Memory\n"), "{reason}");
        ended.push(given);
    }
    assert!(ended.windows(2).all(|pair| pair[0] <= pair[1]), "{ended:?}");
    assert!(ended.iter().any(|&given| given > 0), "{ended:?}");
}

#[test]
fn a_setting_that_a_card_cannot_hold_is_refused_by_its_option() {
    let (model, script) = (small("a"), sound("a"));
    let input = stated(A_FLOAT, "text");
    let usage = |reason: &str| format!("{reason}\n{USAGE}\n");
    let on = |options: &[&str], input: &str| {
        on(&model, (offer(), script.clone()), &[&IDS[..2], options].concat(), input).0
    };
    // For its value, before the card is opened.
    for (options, reason) in [
        (["--threads", "2"], "--threads: needs --backend cpu"),
        (["--context", "33"], "expected --context 1..=32"),
    ] {
        let gave = on(&options, input);
        assert_eq!((gave.code, gave.log), (REFUSED, usage(reason)), "{options:?}");
    }
    let plain = |options: &[&str]| {
        let card = StrictAdapter::new(offer(), script.clone());
        run(&model, Some(card), &[&GPU[..], &IDS[..2], options].concat(), input)
    };
    let gave = plain(&["--activation-group", "32"]);
    let reason = usage("--activation-group requires --activation int8");
    assert_eq!((gave.code, gave.log), (REFUSED, reason));
    // The rule that the command takes by itself is not one of the kernels for this file.
    let gave = plain(&[]);
    let reason = "tacosgpu: --activation: the kernels of the card take int8 for a ternary file\n";
    assert_eq!((gave.code, gave.log.as_str()), (FAILED, reason));
    // For what the plan makes of it, in the words of this command.
    for (options, reason) in [
        (["--memory-budget-bytes", "4096"], "--memory-budget-bytes: the whole context takes "),
        (["--activation-group", "3"], "--activation-group: the kernels "),
        (["--kv-format", "f16"], "--kv-format: the kernels of the card take f32, h4 or h2"),
    ] {
        let gave = on(&options, input);
        assert_eq!((gave.code, gave.out.as_str()), (FAILED, ""), "{}", gave.log);
        assert!(gave.log.starts_with(&format!("tacosgpu: {reason}")), "{}", gave.log);
    }
    // For a prompt that the context does not hold.
    let gave = on(&["--context", "2"], "1 2 3");
    assert_eq!((gave.code, gave.log.as_str()), (FAILED, "tacosgpu: prompt exceeds context\n"));
}

#[test]
fn a_file_that_is_not_the_admitted_one_gives_no_token_on_a_card() {
    let (model, script) = (small("a"), sound("a"));
    let [entry] = model.list;
    // Its directory is the right one: only the whole file tells.
    let list = [Admitted { digest: "00", ..entry }];
    let other = Small { path: small::kept("a", &std::fs::read(&model.path).unwrap()), list };
    let (gave, seen) = on(&other, (offer(), script), &IDS, stated(A_FLOAT, "text"));
    assert_eq!((gave.code, gave.out.as_str()), (FAILED, ""));
    assert_eq!(gave.log, "tacosgpu: model does not match the SHA-256 of its admitted file\n");
    assert!(seen.borrow().submissions.iter().all(|one| one.tokens.is_empty()));
}

#[test]
fn the_trace_says_what_holds_on_a_card() {
    let (model, script) = (small("a"), sound("a"));
    let options = ["--memory-plan", "--trace-settings"];
    let (gave, seen) = on(&model, (offer(), script), &options, "");
    let line = |name: &str| {
        let start = format!("setting {name} ");
        gave.log.lines().find_map(|line| line.strip_prefix(&start)).expect("a line").to_owned()
    };
    assert_eq!((gave.code, line("backend").as_str()), (DONE, "given gpu"));
    assert_eq!(line("threads"), "absent -");
    assert_eq!(line("context"), format!("file {CONTEXT}"));
    // A plan is counted from what the card offers: the card is not opened.
    assert!(gave.out.starts_with("{\"backend\":\"gpu\",\"opening_bytes\":"), "{}", gave.out);
    assert!(seen.borrow().waits.is_empty());
    // A text says what the card holds when it ends: more as it goes on, up to the whole.
    let whole = planned(&gave.out, "required_bytes");
    let held = |quota: &str| {
        let options = [&IDS[..], &["--trace-settings", "--max-new-tokens", quota]].concat();
        let gave = on(&model, (offer(), sound("a")), &options, "7 300").0;
        let (_, line) = gave.log.split_once("card holds ").expect("the line of the card");
        let (bytes, rest) = line.split_once(" of ").expect("what it holds, of the whole");
        assert!(rest.starts_with(&format!("{whole}\nstop ")), "{rest}");
        bytes.parse::<u64>().unwrap()
    };
    let [short, long] = ["1", "30"].map(held);
    assert!(planned(&gave.out, "opening_bytes") <= short && short < long, "{short} {long}");
    assert_eq!(long, whole);
}
