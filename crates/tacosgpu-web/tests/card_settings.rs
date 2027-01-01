//! The settings of a model on a card, from the lines of its page to the choices of its plan: each
//! one is taken by its name, or refused by it. The engine writes no value in their place.
use tacosgpu_core::{Activation, KvStorage, Limits};
use tacosgpu_gpu::{Choices, Home};
use tacosgpu_web::settings::{Backend, Settings};
use tacosgpu_web::{Failure, Refusal};

const BLOCKS: usize = 3;
/// What the file of a hybrid model declares.
const DECLARED: u64 = 2048;
/// All that such a model asks of its page. The first one has an answer in the file.
const ASKED: [(&str, &str); 8] = [
    ("context", "512"),
    ("activation", "int8"),
    ("activation-group", "32"),
    ("steps", "4"),
    ("lanes", "16"),
    ("kv-format", "f16"),
    ("kv-home", "card"),
    ("placement", "card"),
];

fn choices<'a>(given: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<Choices, Refusal> {
    let lines: String = given.into_iter().map(|(name, text)| format!("{name}={text}\n")).collect();
    let machine = u64::MAX;
    let limits =
        Limits { context: DECLARED, width: 4096, machine, hybrid: true, ..Limits::unknown() };
    Settings::read(lines.as_bytes(), Backend::Card)?.settle("a model", limits)?.choices(BLOCKS)
}

/// The same, with one value changed or added.
fn with(name: &str, text: &str) -> Result<Choices, Refusal> {
    let others = ASKED.into_iter().filter(|(other, _)| *other != name);
    choices(others.chain([(name, text)]))
}

/// The setting that a refusal names.
fn named(refused: Result<Choices, Refusal>) -> Option<&'static str> {
    let refusal = refused.expect_err("a refusal");
    assert_eq!(refusal.code, Failure::InvalidSetting, "{refusal}");
    assert!(!refusal.says.contains("--"), "{refusal}");
    refusal.setting
}

#[test]
fn what_the_page_gives_is_what_the_plan_takes() {
    let whole = Choices {
        context: 512,
        steps: 4,
        batch: None,
        activation: Activation::Int8 { group: 32 },
        kv_format: KvStorage::F16,
        kv_home: Home::Card,
        homes: vec![Home::Card; BLOCKS],
        budget: None,
        lanes: 16,
        separate: false,
        timed: false,
    };
    assert_eq!(choices(ASKED), Ok(whole.clone()));
    for (name, text, other) in [
        ("activation", "float", Choices { activation: Activation::Float, ..whole.clone() }),
        ("kv-format", "f32", Choices { kv_format: KvStorage::F32, ..whole.clone() }),
        ("kv-home", "processor", Choices { kv_home: Home::Processor, ..whole.clone() }),
        ("separate", "on", Choices { separate: true, ..whole.clone() }),
        ("timed", "on", Choices { timed: true, ..whole.clone() }),
        ("timed", "off", whole.clone()),
        // Without it each token goes alone, and no value stands for that.
        ("batch", "8", Choices { batch: Some(8), ..whole.clone() }),
        // A budget is counted on 64 bits.
        ("gpu-budget-bytes", "4294967296", Choices { budget: Some(1 << 32), ..whole.clone() }),
    ] {
        assert_eq!(with(name, text), Ok(other), "{name}={text}");
    }
}

#[test]
fn what_nobody_gives_is_refused_by_its_name() {
    for (missing, _) in ASKED {
        let given = choices(ASKED.into_iter().filter(|(name, _)| *name != missing));
        match missing {
            // The file answers.
            "context" => assert_eq!(given.map(|choices| choices.context), Ok(DECLARED)),
            _ => assert_eq!(named(given), Some(missing)),
        }
    }
}

#[test]
fn a_word_that_the_engine_has_not_is_refused_by_its_name() {
    for (name, text) in [
        ("activation", "int4"),
        ("activation-group", "0"),
        ("steps", "four"),
        ("batch", "many"),
        ("lanes", ""),
        ("kv-format", "F32"),
        ("kv-home", "disk"),
        ("placement", "cards"),
        ("gpu-budget-bytes", "1 GB"),
        ("separate", "true"),
        ("timed", ""),
    ] {
        assert_eq!(named(with(name, text)), Some(name), "{name}={text}");
    }
    // Twice is no answer either.
    assert_eq!(named(choices(ASKED.into_iter().chain([("lanes", "16")]))), Some("lanes"));
}

#[test]
fn each_block_has_its_home_or_all_have_the_same() {
    use Home::{Card, Processor};
    let homes = |text| with("placement", text).map(|choices| choices.homes);
    assert_eq!(homes("processor"), Ok(vec![Processor; BLOCKS]));
    assert_eq!(homes("card,processor,card"), Ok(vec![Card, Processor, Card]));
    for text in ["card,card", "card,card,card,card", "card,,card", ""] {
        assert_eq!(named(with("placement", text)), Some("placement"), "{text}");
    }
}
