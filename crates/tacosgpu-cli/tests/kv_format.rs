//! Scenarios n14 and n15 of features/settings.feature: the format in which a request keeps its
//! keys and values.
//!
//! The command runs in the process on the small hybrid models, as tests/default_config.rs.
//! What they give in 16 bits, then in h4 and h2, is in fixtures/kv, which scripts/kv_sessions.py
//! and scripts/kv_paged.py write with no code of the engine.
#[path = "support/small.rs"]
mod small;

use small::file::record::directory::u32_value;
use small::{
    file, gave, readable, set, small, traced, written, Gave, Small, DONE, FAILED, REFUSED,
};
use tacosgpu_core::{setting, SettingKind};

const FORMAT: &str = "kv-format";
const RECORD: &str = include_str!("../../../fixtures/kv/hybrid_sixteen_bits.tsv");
const MODELS: &str = include_str!("../../../fixtures/hybrid/models.tsv");
const PAGED: &str = include_str!("../../../fixtures/kv/paged_texts.tsv");
const TRAINED: &str = "qwen35.context_length";

/// The formats that the table of the settings offers, and the bytes of one number in each for a
/// context within a page, which h4 and h2 keep in 16 bits.
fn offered() -> Vec<(&'static str, usize)> {
    let bytes = |name: &str| if name == "f32" { 4 } else { 2 };
    match setting(FORMAT).expect("the setting of the format").kind {
        SettingKind::Choice(names) => names.iter().map(|name| (*name, bytes(name))).collect(),
        other => panic!("{other:?}"),
    }
}

/// A figure of a small model, as its recipe writes it.
fn figure(model: &str, name: &str) -> usize {
    let start = format!("{model}\t{name}\t");
    let found = MODELS.lines().find_map(|line| line.strip_prefix(&start));
    found.unwrap_or_else(|| panic!("{model} {name}")).parse().unwrap()
}

/// The text of a model in the record, and the tokens that it chooses after it in 16 bits.
fn recorded(model: &str) -> (String, Vec<u32>) {
    let start = format!("text\t{model}\t");
    let line = RECORD.lines().find_map(|line| line.strip_prefix(&start)).expect("a text");
    let (text, chosen) = line.split_once('\t').expect("a text, then its tokens");
    (text.to_owned(), chosen.split(',').map(|token| token.parse().unwrap()).collect())
}

/// The text of the record that 16 bits make go on in another way: its model, its tokens, and the
/// one that comes next in each format.
fn parted() -> (&'static str, &'static str, [(&'static str, u32); 2]) {
    let line =
        RECORD.lines().find_map(|line| line.strip_prefix("parted\t")).expect("a parted text");
    let fields: Vec<&str> = line.split('\t').collect();
    let &[model, text, exact, half] = &fields[..] else { panic!("{line}") };
    (
        model,
        text,
        [("f32", exact), ("f16", half)].map(|(name, token)| (name, token.parse().unwrap())),
    )
}

/// A count of the plan that a command printed.
fn planned(plan: &Gave, name: &str) -> usize {
    assert_eq!(plan.code, DONE, "{}", plan.log);
    let after = plan.out.split(&format!("\"{name}\":")).nth(1).expect("a count of the plan");
    after.split([',', '}']).next().unwrap().parse().unwrap()
}

fn run(model: &Small, options: &[&str], more: &[&str]) -> Gave {
    gave(&model.path, &model.list, &[options, more].concat(), "")
}

#[test]
fn bdd_n14_kv_format() {
    for name in ["a", "b"] {
        // Étant donné un fichier admis et chaque format de KV que la table des réglages propose
        let model = small(name);
        let (text, chosen) = recorded(name);
        let context = text.split(',').count() + chosen.len();
        let length = context.to_string();
        let room = ["--context", length.as_str()];
        let values = 2 * figure(name, "kv_heads") * figure(name, "head_length") * context;
        let blocks = figure(name, "blocks") / figure(name, "interval");
        // A token is computed beside a cache of 16 bits: its keys and its values, in 32 bits.
        let desk = 2 * figure(name, "kv_heads") * figure(name, "head_length") * 4;
        let (mut required, mut arena) = (Vec::new(), Vec::new());
        for (format, bytes) in offered() {
            // Quand je demande ce format par son option, puis par --set
            let written = format!("{FORMAT}={format}");
            for given in [["--kv-format", format], ["--set", &written]] {
                let asked = [&given[..], &["--memory-plan", "--trace-settings"]].concat();
                let plan = run(&model, &room, &asked);
                // Alors le plan mémoire compte le KV dans ce format, et la trace le nomme
                assert_eq!(planned(&plan, "kv_cache"), blocks * values * bytes, "{name} {format}");
                let line = format!("setting {FORMAT} given {format}\n");
                assert_eq!(plan.log.matches(&line).count(), 1, "{}", plan.log);
                // h4 and h2 also borrow what closes a page: the budget holds f32 to f16.
                if format.starts_with('f') {
                    required.push((format, planned(&plan, "required_bytes")));
                    arena.push((format, planned(&plan, "arena_bytes")));
                }
            }
        }
        // Et sans format demandé, le KV reste en 32 bits, et la trace dit qui l'a choisi
        let plan = run(&model, &room, &["--memory-plan", "--trace-settings"]);
        assert_eq!(planned(&plan, "kv_cache"), blocks * values * 4, "{name}");
        let line = format!("setting {FORMAT} config f32\n");
        assert_eq!(plan.log.matches(&line).count(), 1, "{}", plan.log);
        required.dedup();
        arena.dedup();
        // Et un budget entre les deux formats admet l'un et refuse l'autre
        let [(exact, more), (half, less)] = required[..] else { panic!("{required:?}") };
        let [(_, whole), (_, smaller)] = arena[..] else { panic!("{arena:?}") };
        let saved = blocks * values * 2 - desk;
        assert_eq!((more - less, whole - smaller), (saved, saved), "{name}");
        let budget = (more - 1).to_string();
        let few = ["--memory-budget-bytes", &budget, "--prompt-ids", "--trace-ids"];
        let ask = |format| {
            let options = [&room[..], &["--kv-format", format], &few].concat();
            gave(&model.path, &model.list, &options, &text)
        };
        let refused =
            format!("tacosgpu: InsufficientMemory {{ required: {more}, budget: {budget} }}\n");
        assert_eq!(ask(exact), Gave { code: FAILED, out: String::new(), log: refused });
        // Every token of the record, then no room for the next one.
        let found = ask(half);
        assert_eq!((found.code, found.log), (DONE, traced(&chosen, "ContextFull")), "{name}");
        // Et un format que la table ne propose pas est refusé par le nom du réglage
        for word in ["f8", "F16", "m4", "16"] {
            let found = run(&model, &room, &["--kv-format", word]);
            assert_eq!((found.code, found.out.as_str()), (REFUSED, ""), "{word}");
            assert_eq!(found.reason(), "--kv-format: expected f32|f16|h4|h2", "{word}");
        }
    }
    // Et un texte que les 16 bits font continuer autrement a dans chaque format le token de sa
    // référence, et sans format demandé celui des 32 bits
    let (name, text, tokens) = parted();
    let model = small(name);
    let after = |options: &[&str]| {
        let once = ["--max-new-tokens", "1", "--prompt-ids", "--trace-ids"];
        gave(&model.path, &model.list, &[options, &once].concat(), text)
    };
    for (format, token) in tokens {
        let found = after(&["--kv-format", format]);
        assert_eq!((found.code, found.log), (DONE, traced(&[token], "Limit")), "{format}");
    }
    assert_eq!(after(&[]), after(&["--kv-format", "f32"]));
}

#[test]
fn bdd_n15_pages_without_a_file() {
    for name in ["a", "b"] {
        // Étant donné un petit modèle hybride dont le fichier déclare 512 tokens de contexte
        let mut directory = readable(name);
        set(&mut directory, TRAINED, u32_value(512));
        let model = written(name, &file::written(name, &directory));
        let field = |start: String| {
            PAGED.lines().find_map(|line| line.strip_prefix(&start)).expect("a line of the record")
        };
        let [head, heads, blocks, interval] =
            ["head_length", "kv_heads", "blocks", "interval"].map(|given| figure(name, given));
        for (format, bits) in [("h4", 4), ("h2", 2)] {
            // Quand la commande continue un texte de plus de 128 tokens dans chacun de ces formats
            let chosen = field(format!("chosen\t{name}\t{format}\t"));
            let chosen: Vec<u32> = chosen.split(',').map(|token| token.parse().unwrap()).collect();
            let asked = ["--kv-format", format, "--max-new-tokens", "3"];
            let options = [&asked[..], &["--prompt-ids", "--trace-ids"]].concat();
            let text = field(format!("text\t{name}\t"));
            let found = gave(&model.path, &model.list, &options, text);
            // Alors ses tokens sont ceux de la référence Python
            assert_eq!((found.code, found.log), (DONE, traced(&chosen, "Limit")), "{name}");
            // Et son plan mémoire compte les pages : 128 places et 4 tokens en 16 bits, puis les
            // 3 pages de 512 places, chacune ses moyennes, ses échelles et ses codes
            let side = 2 * head * (128 + 4) + 3 * (2 * (head + 128) + head * 16 * bits);
            let plan = run(&model, &asked[..2], &["--memory-plan"]);
            let kv = planned(&plan, "kv_cache");
            assert_eq!(kv, 2 * heads * blocks / interval * side, "{name} {format}");
        }
    }
}
