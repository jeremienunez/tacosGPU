//! Scenarios n09, n10 and n13 of features/settings.feature: what answers for a setting that
//! the command does not give. The default configuration of the command line for what a model
//! file does not say, and the model file for the context and the generation.
//!
//! The command runs in the process, by the function that the program calls, on the small
//! hybrid models of fixtures/hybrid: `support/small.rs` writes them and admits them. The
//! configuration is read here as the file that it is: no value of it is repeated.
//! tests/file_bound.rs holds the pinned files when it is asked for.
#[path = "support/small.rs"]
mod small;

use small::file::record::directory::u32_value;
use small::file::{self, END};
use small::{gave, kept, readable, set, small, stated, text_of, tokens, traced, written};
use small::{Gave, Small, A_FLOAT, A_INT8, CONTEXT, DONE, FAILED, REFUSED};
use std::fs;
use tacosgpu_core::{setting, Limits, Request, SettingKind, SETTINGS};

const CONFIG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/default.settings");
const TRACE: &str = "--trace-settings";
const TRAINED: &str = "qwen35.context_length";
const ACTIVATION: &str = "activation";
const GROUP: &str = "activation-group";
/// Another length than the one that the small model declares.
const SHORTER: u32 = 20;
/// A group of the rule int8 that divides the small model, and one that does not.
const OTHER_GROUP: &str = "64";
const ODD_GROUP: &str = "3";

/// The lines of the default configuration: a name, then its value.
fn config() -> Vec<(String, String)> {
    let text = fs::read_to_string(CONFIG).expect("the default configuration");
    let pair = |line: &str| {
        let (name, value) = line.split_once('=').expect("a line NAME=VALUE");
        (name.to_owned(), value.to_owned())
    };
    text.lines().map(pair).collect()
}

/// The value that the default configuration gives to a setting.
fn configured(name: &str) -> String {
    let found = config().into_iter().find(|(given, _)| given == name);
    found.unwrap_or_else(|| panic!("the default configuration gives --{name}")).1
}

/// The command on tokens given as numbers, which it traces, with its settings.
fn run(model: &Small, options: &[&str]) -> Gave {
    let asked = [&["--prompt-ids", "--trace-ids", TRACE], options].concat();
    gave(&model.path, &model.list, &asked, stated(A_FLOAT, "text"))
}

/// Where a setting comes from and its value, as the trace writes them.
fn line(gave: &Gave, name: &str) -> String {
    let start = format!("setting {name} ");
    let mut lines = gave.log.lines().filter_map(|line| line.strip_prefix(&start));
    let line = lines.next().unwrap_or_else(|| panic!("no line for {name}: {}", gave.log));
    assert!(lines.next().is_none(), "one line for {name}");
    line.to_owned()
}

/// What a command gave, without the lines of its settings.
fn words(gave: &Gave) -> (u8, String, String) {
    let quiet = gave.log.lines().filter(|line| !line.starts_with("setting "));
    (gave.code, gave.out.clone(), quiet.map(|line| format!("{line}\n")).collect())
}

/// A small model whose file declares another length of context.
fn declaring(name: &'static str, context: u32) -> Small {
    let mut directory = readable("a");
    set(&mut directory, TRAINED, u32_value(context));
    written(name, &file::written("a", &directory))
}

#[test]
fn the_config_answers_for_what_no_model_file_says() {
    let config = config();
    let mut request = Request::new();
    for (name, value) in &config {
        // A line that the table does not take fails here, not where the program runs.
        let found = setting(name).unwrap_or_else(|| panic!("{name} is a setting"));
        let written = match found.kind {
            SettingKind::Switch => panic!("--{name} is off when nobody gives it"),
            _ => Some(value.as_str()),
        };
        request.give(name, written).unwrap_or_else(|refusal| panic!("{refusal}"));
        if let SettingKind::Count = found.kind {
            let (low, high) = found.bounds(&Limits::unknown());
            assert!((low..=high).contains(&value.parse().unwrap()), "{name}={value}");
        }
        // The context and the generation are those of the model file, or of the command.
        let answered = ["model", "context", "max-new-tokens"].contains(&name.as_str());
        assert!(!answered, "--{name} has no default");
    }
    // Every setting that stands on no other answer has its line.
    let model = small("a");
    let trace = run(&model, &[]);
    assert_eq!(trace.code, DONE, "{}", trace.log);
    for setting in &SETTINGS {
        let given = config.iter().any(|(name, _)| name == setting.name);
        let origin = line(&trace, setting.name);
        assert_eq!(origin.starts_with("config "), given, "{}: {origin}", setting.name);
    }
}

#[test]
fn bdd_n09_defaults_from_cli_config() {
    // Étant donné la config par défaut de la ligne de commande
    let (model, config) = (small("a"), config());
    assert!(!config.is_empty());
    let few = ["--context", CONTEXT, "--max-new-tokens", "3"];
    // Quand je lance une commande sans donner un réglage qu'elle porte
    let quiet = run(&model, &few);
    assert_eq!(words(&quiet).2, traced(&tokens(A_FLOAT, "generated"), "Limit"));
    for (name, value) in &config {
        // Et la trace des réglages dit que la valeur vient de la config par défaut
        assert_eq!(line(&quiet, name), format!("config {value}"));
    }
    // Alors la commande prend la valeur de la config : celle qui la donne fait de même
    let rule = configured(ACTIVATION);
    let given = run(&model, &[&few[..], &["--activation", &rule]].concat());
    assert_eq!(words(&given), words(&quiet));
    assert_eq!(line(&given, ACTIVATION), format!("given {rule}"));
    // The group is the one of the rule int8: it is asked of it alone.
    let (int8, group) = (["--activation", "int8"], configured(GROUP));
    let alone = run(&model, &[&few[..], &int8].concat());
    let both = run(&model, &[&few[..], &int8, &["--activation-group", &group]].concat());
    assert_eq!(alone.code, DONE, "{}", alone.log);
    assert_eq!(words(&alone), words(&both));
    assert_eq!(line(&alone, GROUP), format!("config {group}"));
    assert_eq!(line(&both, GROUP), format!("given {group}"));
}

#[test]
fn bdd_n10_option_before_config() {
    // Étant donné un réglage que la config par défaut porte
    let model = small("a");
    let few = ["--context", CONTEXT, "--max-new-tokens", "3"];
    let (rule, group) = ("int8", OTHER_GROUP);
    assert!(configured(ACTIVATION) != rule && configured(GROUP) != group);
    // Quand je le donne par son option, puis par --set
    let (named, sized) = (format!("activation={rule}"), format!("activation-group={group}"));
    let by_option = ["--activation", rule, "--activation-group", group];
    let by_set = ["--set", named.as_str(), "--set", sized.as_str()];
    let found = [&by_option[..], &by_set].map(|given| run(&model, &[&few[..], given].concat()));
    for gave in &found {
        // Alors la valeur donnée est prise dans les deux cas
        assert_eq!(gave.code, DONE, "{}", gave.log);
        // Et la trace dit d'où elle vient
        assert_eq!(line(gave, ACTIVATION), format!("given {rule}"));
        assert_eq!(line(gave, GROUP), format!("given {group}"));
    }
    assert_eq!(found[0], found[1]);
    // The value reaches the engine, not only the trace: a group that the model does not take
    // is refused, and the group of the configuration is not put in its place.
    let odd = format!("activation-group={ODD_GROUP}");
    for given in [["--activation-group", ODD_GROUP], ["--set", &odd]] {
        let gave = run(&model, &[&few[..], &["--activation", rule], &given].concat());
        let reason = "tacosgpu: the activation group does not divide the model";
        assert_eq!((gave.code, gave.reason()), (FAILED, reason), "{given:?}");
    }
    // A group stays the one of the rule int8, which the configuration does not ask for.
    for given in [["--activation-group", group], ["--set", &sized]] {
        let gave = run(&model, &[&few[..], &given].concat());
        let reason = "--activation-group requires --activation int8";
        assert_eq!((gave.code, gave.reason()), (REFUSED, reason), "{given:?}");
    }
}

/// The bytes that a plan asks for.
fn required(plan: &Gave) -> usize {
    let field = plan.out.split("\"required_bytes\":").nth(1).expect("the bytes of a plan");
    field.split(',').next().unwrap().parse().unwrap()
}

#[test]
fn bdd_n13_file_gives_context() {
    let prompt = tokens(A_FLOAT, "text").len();
    // Étant donné un fichier admis et la longueur de contexte qu'il déclare
    let models = [(small("a"), CONTEXT.parse().unwrap()), (declaring("a-short", SHORTER), SHORTER)];
    for (model, declared) in &models {
        let at = declared.to_string();
        // Quand je lance une commande sans donner ni contexte ni quota
        let found = run(model, &[]);
        // Alors le contexte est la longueur que le fichier déclare, et la génération va
        // jusqu'à la fin du texte ou de ce contexte
        assert_eq!(found.code, DONE, "{}", found.log);
        assert!(found.log.ends_with("stop ContextFull\n"), "{}", found.log);
        let given = found.log.lines().filter(|line| line.starts_with("token ")).count();
        assert_eq!(given, *declared as usize - prompt, "{at}: to the end of the context");
        let asked = run(model, &["--context", &at, "--max-new-tokens", &at]);
        assert_eq!(words(&found), words(&asked));
        // Et la trace des réglages dit d'où vient chacun des deux
        assert_eq!(line(&found, "context"), format!("file {at}"));
        assert_eq!(line(&found, "max-new-tokens"), format!("context {at}"));
        // Each of the two answers alone.
        let less = (declared - 1).to_string();
        let shorter = run(model, &["--context", &less]);
        assert_eq!(line(&shorter, "context"), format!("given {less}"));
        assert_eq!(line(&shorter, "max-new-tokens"), format!("context {less}"));
        assert!(shorter.log.ends_with("stop ContextFull\n"), "{}", shorter.log);
        let few = run(model, &["--max-new-tokens", "3"]);
        assert_eq!(line(&few, "context"), format!("file {at}"));
        assert_eq!(line(&few, "max-new-tokens"), "given 3");
        assert_eq!(words(&few).2, traced(&tokens(A_FLOAT, "generated"), "Limit"));

        // Et un contexte que le budget ne tient pas est refusé avec la raison, sans qu'un
        // plus petit soit pris
        let plan = gave(&model.path, &model.list, &["--memory-plan", TRACE], "");
        assert_eq!(plan.code, DONE, "{}", plan.log);
        assert!(plan.out.starts_with(&format!("{{\"context\":{at},")), "{}", plan.out);
        assert_eq!(line(&plan, "context"), format!("file {at}"));
        assert_eq!(line(&plan, "max-new-tokens"), "absent -");
        let (whole, short) = (required(&plan).to_string(), (required(&plan) - 1).to_string());
        let held = run(model, &["--memory-budget-bytes", &whole]);
        assert_eq!(words(&held), words(&found));
        let lacking = run(model, &["--memory-budget-bytes", &short]);
        let reason =
            format!("tacosgpu: InsufficientMemory {{ required: {whole}, budget: {short} }}\n");
        assert_eq!(words(&lacking), (FAILED, String::new(), reason));
        assert_eq!(line(&lacking, "context"), format!("file {at}"));
    }
    // The end of the text comes first when the model chooses it.
    let wanted = tokens(A_FLOAT, "generated");
    let mut ending = readable("a");
    set(&mut ending, END, u32_value(wanted[1]));
    let found = run(&written("a-ending", &file::written("a", &ending)), &[]);
    assert_eq!(words(&found), (DONE, text_of(&wanted[..1]), traced(&wanted[..1], "Eos")));
    // The rule holds for both activations.
    let (ids, model) = (stated(A_INT8, "text"), &models[0].0);
    let options = ["--prompt-ids", "--activation", "int8"];
    let whole = ["--context", CONTEXT, "--max-new-tokens", CONTEXT];
    let found = gave(&model.path, &model.list, &options, ids);
    assert_eq!(found, gave(&model.path, &model.list, &[&options[..], &whole].concat(), ids));
    assert_eq!((found.code, found.log.as_str()), (DONE, "stop ContextFull\n"));
}

#[test]
fn a_file_that_is_not_read_answers_nothing() {
    // A file that is not there declares no context: nothing is put in its place.
    let absent = kept("absent", b"");
    fs::remove_file(&absent).unwrap();
    for options in [&[][..], &["--max-new-tokens", "3"], &["--memory-plan"]] {
        let found = gave(&absent, &[], &[options, &[TRACE]].concat(), "7");
        assert_eq!(words(&found), (FAILED, String::new(), "tacosgpu: cannot open model\n".into()));
        assert_eq!(line(&found, "context"), "absent -");
        // The settings of a hybrid file are not those of another.
        for (name, _) in config() {
            assert_eq!(line(&found, &name), "absent -");
        }
    }
}

/// What says to the next test that it runs in the process of little room.
#[cfg(any(target_os = "linux", target_os = "android"))]
const HELD: &str = "TACOSGPU_TEST_HELD";
/// The room that the system grants to that process, in KiB: it holds a small request, and
/// nothing near the context that the file of the test declares.
#[cfg(any(target_os = "linux", target_os = "android"))]
const GRANTED: &str = "4000000";

#[cfg(any(target_os = "linux", target_os = "android"))]
#[test]
fn a_context_that_the_machine_refuses_is_named() {
    // A system may grant any room, and a program that writes the whole of it would then take
    // the memory of the machine. The test runs again alone, in a process that is granted
    // little: the refusal is the same everywhere, and a fault costs nothing.
    if std::env::var_os(HELD).is_none() {
        let mut shell = std::process::Command::new("sh");
        shell.args(["-c", "ulimit -v \"$0\" && exec \"$@\"", GRANTED]);
        shell.arg(std::env::current_exe().expect("this program"));
        shell.args(["--exact", "a_context_that_the_machine_refuses_is_named"]);
        let held = shell.env(HELD, "1").output().expect("a shell");
        let said = String::from_utf8_lossy(&held.stdout);
        assert!(held.status.success() && said.contains(" 1 passed"), "{said}");
        return;
    }
    // The longest context that a file can declare: terabytes of cache, for a small model.
    let model = declaring("a-endless", u32::MAX);
    let found = run(&model, &["--max-new-tokens", "1"]);
    assert_eq!(line(&found, "context"), format!("file {}", u32::MAX));
    // The reason names the setting to give, nothing is generated, and the process goes on.
    assert_eq!((found.code, found.out.as_str()), (FAILED, ""), "{}", found.log);
    let reason = words(&found).2;
    assert!(reason.starts_with("tacosgpu: ") && reason.contains("--context"), "{reason}");
    assert_eq!(reason.lines().count(), 1, "{reason}");
    let held = run(&model, &["--context", CONTEXT, "--max-new-tokens", "3"]);
    assert_eq!(words(&held).2, traced(&tokens(A_FLOAT, "generated"), "Limit"));
}
