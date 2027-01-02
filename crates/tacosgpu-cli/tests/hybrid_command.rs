//! Scenarios l07 to l14, l16 and l17 of features/cli.feature: the command on a hybrid file.
//!
//! The command runs in the process, by the function that the program calls, on the small
//! hybrid models of fixtures/hybrid: `support/small.rs` writes them and admits them. The
//! pinned files weigh too much for a test that always runs; tests/hybrid_pinned.rs
//! holds them when it is asked for.
#[path = "support/small.rs"]
mod small;

use small::file::record::directory::{text, u32_value};
use small::file::record::{directory, fields, PINNED};
use small::file::{self, END};
use small::{
    gave, kept, readable, set, small, stated, text_of, tokens, traced, worded, written, Gave,
};
use small::{A_FLOAT, A_INT8, B_FLOAT, B_INT8, CONTEXT, DONE, FAILED, REFUSED};
use std::fs;
use std::io::{Read, Seek};
use tacosgpu_cli::{index_len, read_directory, with_admitted, Admitted};
use tacosgpu_cli::{HybridPrepared, Mode, ADMITTED, USAGE};
use tacosgpu_core::{setting, Activation, GenerationStep, Gguf, GgufError, GgufLimits};
use tacosgpu_core::{GreedyRequest, Limits, Standing, SETTINGS};

const DENSE: &str = "Bonsai-1.7B-Q1_0.gguf";
/// The defaults of the command line, for what a model file does not say.
const CONFIG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/default.settings");
/// The index that the program lent the reader before it asked for its length, and the bytes
/// that the web module lent to a token.
const FORMER_INDEX: usize = 512;
const TRAINED: &str = "qwen35.context_length";
const TEMPLATE: &str = "tokenizer.chat_template";
const NOT_SHA: &str = "tacosgpu: model does not match the SHA-256 of its admitted file";
const NOT_DIRECTORY: &str = "tacosgpu: invalid GGUF directory";
const ELSEWHERE: &str =
    "tacosgpu: the directory of the model does not end where its admitted file says";
const NOT_ADMITTED: &str =
    "tacosgpu: unexpected model size (expected one of the admitted files, see --help)";
const CLOSED: &str = "--chat: the chat template of this file is not proven against the \
                      reference; plain text stays available";
/// The options of a generation of a few tokens, traced, from tokens given as numbers.
const FEW: [&str; 6] =
    ["--context", CONTEXT, "--max-new-tokens", "3", "--prompt-ids", "--trace-ids"];

/// The threads that the machine offers: the bound of the setting on a hybrid file.
fn machine() -> Limits {
    let threads = std::thread::available_parallelism().map_or(1, usize::from) as u64;
    Limits { threads, ..Limits::unknown() }
}

fn prompt(record: &str) -> String {
    stated(record, "text").to_owned()
}

fn with(options: &[&'static str], more: &[&'static str]) -> Vec<&'static str> {
    [options, more].concat()
}

#[test]
fn bdd_l07_hybrid_admission() {
    let model = small("a");
    let bytes = fs::read(&model.path).unwrap();
    // Étant donné un fichier d'une taille connue dont un octet diffère, au début, au
    // milieu ou à la fin
    for (at, reason) in [(0, NOT_DIRECTORY), (bytes.len() / 2, NOT_SHA), (bytes.len() - 1, NOT_SHA)]
    {
        let mut changed = bytes.clone();
        changed[at] ^= 1;
        let path = kept("changed", &changed);
        // Quand je demande une génération
        let found = gave(&path, &model.list, &FEW, &prompt(A_FLOAT));
        fs::remove_file(&path).unwrap();
        // Alors chacun est refusé avant le premier token, avec la raison
        let wanted = Gave { code: FAILED, out: String::new(), log: format!("{reason}\n") };
        assert_eq!(found, wanted, "a byte changed at {at}");
    }
    // Et un fichier de la bonne famille, absent de la liste
    let other = small("b");
    let found = gave(&other.path, &model.list, &FEW, &prompt(B_FLOAT));
    let wanted = Gave { code: FAILED, out: String::new(), log: format!("{NOT_ADMITTED}\n") };
    assert_eq!(found, wanted);
    // The file as it is published is taken.
    assert_eq!(gave(&model.path, &model.list, &FEW, &prompt(A_FLOAT)).code, DONE);

    // Et la liste des modèles admis donne chaque fichier figé une seule fois
    assert_eq!(ADMITTED.len(), PINNED.len());
    for (name, record) in PINNED {
        let line = &fields(record, "file")[0];
        let same = |entry: &&tacosgpu_cli::Admitted| {
            entry.name == line[0] && entry.size.to_string() == line[1] && entry.digest == line[2]
        };
        assert_eq!(ADMITTED.iter().filter(same).count(), 1, "{name}");
        assert_eq!(USAGE.matches(line[0]).count(), 1, "the usage names {name} once");
    }
    assert_eq!(USAGE.matches(DENSE).count(), 1);
}

#[test]
fn bdd_l08_large_directory() {
    let limits = GgufLimits::default();
    let mut longest = 0;
    // Étant donné le répertoire de chaque fichier hybride figé
    for (name, record) in PINNED {
        let bytes = directory(record).bytes();
        let Err(GgufError::IndexTooSmall { required }) =
            Gguf::parse_directory(&bytes, &limits, &mut [])
        else {
            panic!("{name}: a directory needs an index")
        };
        // Quand le programme prépare l'index de lecture
        // Alors il lui donne la longueur que le lecteur demande
        assert_eq!(index_len(&bytes), Ok(required), "{name}");
        // Et aucun fichier admis n'est refusé pour un index trop court
        let mut index = vec![0; required];
        assert!(Gguf::parse_directory(&bytes, &limits, &mut index).is_ok(), "{name}");
        let short = Gguf::parse_directory(&bytes, &limits, &mut index[1..]);
        assert_eq!(short.err(), Some(GgufError::IndexTooSmall { required }), "{name}");
        longest = longest.max(required);
    }
    // The index of before was too short for one of them.
    assert!(longest > FORMER_INDEX, "the longest index takes {longest} places");
    // What does not start a directory has no index.
    assert!(index_len(b"not a directory").is_err());
}

/// The command line of N12: the web module has the scenario.
#[test]
fn a_directory_and_a_token_past_the_former_capacities_are_read() {
    let answer = tokens(A_FLOAT, "generated");
    let long = "x".repeat(FORMER_INDEX + 1);
    let mut directory = worded("a", &[(answer[0], &long)]);
    for more in 0..FORMER_INDEX {
        directory.pairs.insert(1, (format!("test.more.{more}"), u32_value(more as u32)));
    }
    assert!(directory.pairs.len() + directory.tensors.len() > FORMER_INDEX);
    let model = written("a", &file::written("a", &directory));
    let found = gave(&model.path, &model.list, &FEW, &prompt(A_FLOAT));
    let out = text_of(&answer).replacen(&answer[0].to_string(), &long, 1);
    assert_eq!(found, Gave { code: DONE, out, log: traced(&answer, "Limit") });
}

#[test]
fn bdd_l09_context_choice() {
    // Étant donné chaque contexte proposé
    let offered = setting("context").expect("the setting of the context").offered;
    let largest = *offered.iter().max().expect("a context is offered");
    // A small model trained for the largest of them: its weights serve any context.
    let mut wide = readable("a");
    set(&mut wide, TRAINED, u32_value(u32::try_from(largest).unwrap()));
    let model = written("a-wide", &file::written("a", &wide));
    let run = |options: &[&str]| gave(&model.path, &model.list, options, &prompt(A_FLOAT));
    for context in offered.iter().map(u64::to_string) {
        // Quand je le demande pour un fichier hybride
        let plan = run(&["--context", &context, "--memory-plan"]);
        assert_eq!((plan.code, plan.log.as_str()), (DONE, ""), "{context}");
        let field = plan.out.split("\"required_bytes\":").nth(1).expect("the bytes of a plan");
        let required: usize = field.split(',').next().unwrap().parse().unwrap();
        // Alors il est accepté si le budget le permet, le plus grand compris
        let quota = ["--max-new-tokens", "1", "--prompt-ids", "--trace-ids"];
        let budget = |bytes: usize| {
            let bytes = bytes.to_string();
            let options = ["--context", &context, "--memory-budget-bytes", &bytes];
            run(&[&options[..], &quota[..]].concat())
        };
        let exact = budget(required);
        let first = tokens(A_FLOAT, "generated")[0];
        assert_eq!((exact.code, exact.log), (DONE, traced(&[first], "Limit")), "{context}");
        let short = budget(required - 1);
        let reason = format!(
            "tacosgpu: InsufficientMemory {{ required: {required}, budget: {} }}\n",
            required - 1
        );
        let wanted = Gave { code: FAILED, out: String::new(), log: reason };
        assert_eq!(short, wanted, "{context}");
    }
    // Et un contexte nul ou plus long que la borne est refusé avant tout calcul
    for context in [0, largest + 1] {
        let found = run(&["--context", &context.to_string(), "--max-new-tokens", "1"]);
        assert_eq!((found.code, found.out.as_str()), (REFUSED, ""));
        assert_eq!(found.reason(), format!("expected --context 1..={largest}"));
        assert!(found.log.ends_with(&format!("{USAGE}\n")));
    }
    // Et le 1.7B garde ses messages et ses codes de sortie, et prend sa borne dans son fichier
    let dense = kept("absent", b"");
    fs::remove_file(&dense).unwrap();
    // A file that is not there declares no bound: zero is under the low one,
    let found = gave(&dense, &model.list, &["--context", "0", "--max-new-tokens", "1"], "");
    assert_eq!((found.code, found.reason()), (REFUSED, "expected --context 1 or more"));
    // and any other context fails when the file is opened. tests/file_bound.rs holds the
    // bound of the file itself.
    for context in ["2048", "2049"] {
        let found = gave(&dense, &model.list, &["--context", context, "--max-new-tokens", "1"], "");
        assert_eq!((found.code, found.reason()), (FAILED, "tacosgpu: cannot open model"));
    }
}

/// The rule that a record states: `float`, or `int8/<group>`.
fn rule(record: &str) -> (Activation, Vec<&'static str>) {
    match stated(record, "activation") {
        "float" => (Activation::Float, vec!["--activation", "float"]),
        "int8/32" => {
            let options = vec!["--activation", "int8", "--activation-group", "32"];
            (Activation::Int8 { group: 32 }, options)
        }
        other => panic!("no rule {other}"),
    }
}

#[test]
fn bdd_l10_threads_same_words() {
    // Étant donné un petit modèle hybride et chaque nombre de threads proposé
    let mut threads: Vec<u64> =
        setting("threads").expect("the setting").offered_within(&machine()).collect();
    assert_eq!(threads.first(), Some(&1), "one thread is offered, and comes first");
    // All those of the machine too: what a command that gives no count runs on.
    threads.push(machine().threads);
    let context: usize = CONTEXT.parse().unwrap();
    for (name, record) in [("a", A_FLOAT), ("a", A_INT8), ("b", B_FLOAT), ("b", B_INT8)] {
        let (model, (activation, options)) = (small(name), rule(record));
        let (text, wanted) = (tokens(record, "text"), tokens(record, "generated"));
        let mut alone = None;
        for &count in &threads {
            // Quand je génère le même texte
            let found = with_admitted(&model.path, context, &model.list, |model| {
                let weights = model.hybrid_weights()?;
                let request = GreedyRequest { prompt: &text, stops: &[], limit: wanted.len() };
                let (mut chosen, mut scores) = (Vec::new(), Vec::new());
                let count = usize::try_from(count).unwrap();
                HybridPrepared::new(&weights, activation, context, count)?.run(
                    &request,
                    |row| scores.extend(row.iter().map(|score| score.to_bits())),
                    |step| loop {
                        match step() {
                            Ok(GenerationStep::Token(token)) => chosen.push(token),
                            Ok(_) => return Ok(()),
                            Err(_) => return Err("generation failed"),
                        }
                    },
                )?;
                Ok((chosen, scores))
            })
            .unwrap();
            let count = count.to_string();
            let said = gave(
                &model.path,
                &model.list,
                &[&FEW[..], &options[..], &["--threads", &count][..]].concat(),
                &prompt(record),
            );
            assert_eq!(said.code, DONE, "{name} {count}: {}", said.log);
            // Alors les scores et les tokens sont identiques au bit à ceux d'un seul thread
            let (first, first_said) = alone.get_or_insert((found.clone(), said.out.clone()));
            assert_eq!(found.0, first.0, "{name}: tokens on {count} threads");
            assert!(found.1 == first.1, "{name}: scores on {count} threads");
            assert_eq!(found.1.len(), wanted.len() * model_vocabulary(name));
            assert_eq!(said.out, *first_said, "{name}: text on {count} threads");
            assert_eq!(said.log, traced(&found.0, "Limit"), "{name} on {count} threads");
            // Under the rule of floats, they are also those of the record.
            if activation == Activation::Float {
                assert_eq!(found.0, wanted, "{name}");
            }
        }
    }
}

fn model_vocabulary(model: &str) -> usize {
    file::small::number(model, "vocabulary")
}

#[test]
fn bdd_l11_settings_trace() {
    // Étant donné une génération avec des réglages donnés et d'autres par défaut
    let model = small("a");
    let path = model.path.display().to_string();
    let given = [
        ("model", path.as_str()),
        ("context", CONTEXT),
        ("max-new-tokens", "3"),
        ("prompt-ids", "on"),
        ("trace-ids", "on"),
        ("threads", "2"),
        ("trace-settings", "on"),
    ];
    let quiet = with(&FEW, &["--threads", "2"]);
    // Quand je demande la trace
    let found =
        gave(&model.path, &model.list, &with(&quiet, &["--trace-settings"]), &prompt(A_FLOAT));
    assert_eq!(found.code, DONE, "{}", found.log);
    // Alors le diagnostic donne chaque réglage, sa valeur et son origine
    let (settings, rest): (Vec<&str>, Vec<&str>) =
        found.log.lines().partition(|line| line.starts_with("setting "));
    assert_eq!(settings.len(), SETTINGS.len());
    let config = fs::read_to_string(CONFIG).expect("the default configuration");
    let configured =
        |name: &str| config.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix('='));
    for (line, setting) in settings.iter().zip(&SETTINGS) {
        let name = setting.name;
        let wanted = match (given.iter().find(|(given, _)| *given == name), configured(name)) {
            (Some((_, value)), _) => format!("given {value}"),
            (None, Some(value)) => format!("config {value}"),
            (None, None) if setting.standing == Standing::Off => "absent off".into(),
            (None, None) => "absent -".into(),
        };
        assert_eq!(*line, format!("setting {name} {wanted}"));
    }
    // Et la sortie standard ne contient que le texte généré, à l'octet
    let plain = gave(&model.path, &model.list, &quiet, &prompt(A_FLOAT));
    assert_eq!(found.out, text_of(&tokens(A_FLOAT, "generated")));
    assert_eq!(found.out, plain.out);
    assert_eq!(rest.join("\n") + "\n", plain.log, "the trace only adds its lines");
    assert!(!plain.log.contains("setting "));

    // Not given, the threads are all those that the machine offers: no number of ours stands
    // in for them. A machine of four threads or fewer cannot tell this from a limit of four.
    let chosen =
        gave(&model.path, &model.list, &with(&FEW, &["--trace-settings"]), &prompt(A_FLOAT));
    let offered = machine().threads;
    let line = chosen.log.lines().find(|line| line.starts_with("setting threads "));
    assert_eq!(line, Some(format!("setting threads default {offered}").as_str()));
    println!("l11\t{offered} threads offered");
    // The plan is traced as a generation is, and stays alone on the output.
    let plan = gave(
        &model.path,
        &model.list,
        &["--context", CONTEXT, "--memory-plan", "--trace-settings"],
        "",
    );
    assert_eq!(plan.code, DONE);
    assert_eq!(plan.log.lines().count(), SETTINGS.len());
    assert!(plan.out.starts_with("{\"context\":32,") && plan.out.ends_with("}\n"));
    // It counts the rows of every one of these threads.
    let counted = |threads: &str| {
        let options = ["--context", CONTEXT, "--memory-plan", "--threads", threads];
        gave(&model.path, &model.list, &options, "").out
    };
    assert_eq!(plan.out, counted(&offered.to_string()));
    assert_eq!(plan.out == counted("1"), offered == 1);
}

#[test]
fn bdd_l12_end_setting() {
    // Étant donné un petit modèle qui choisit la fin de texte avant le quota
    let wanted = tokens(A_FLOAT, "generated");
    let mut ending = readable("a");
    set(&mut ending, END, u32_value(wanted[1]));
    let model = written("a-ending", &file::written("a", &ending));
    let run = |options: &[&str]| gave(&model.path, &model.list, options, &prompt(A_FLOAT));
    // Et sans ce réglage elle s'arrête comme avant
    let stopped = run(&FEW);
    let before = Gave { code: DONE, out: text_of(&wanted[..1]), log: traced(&wanted[..1], "Eos") };
    assert_eq!(stopped, before);
    // Quand je désactive l'arrêt sur la fin de texte
    let going = run(&with(&FEW, &["--ignore-end-of-text"]));
    // Alors la génération continue jusqu'au quota ou au contexte plein, et le token de fin
    // est compté
    let whole = Gave { code: DONE, out: text_of(&wanted), log: traced(&wanted, "Limit") };
    assert_eq!(going, whole);
    let room = (tokens(A_FLOAT, "text").len() + 2).to_string();
    let full = run(&[
        "--context",
        &room,
        "--max-new-tokens",
        "3",
        "--prompt-ids",
        "--trace-ids",
        "--ignore-end-of-text",
    ]);
    let cut =
        Gave { code: DONE, out: text_of(&wanted[..2]), log: traced(&wanted[..2], "ContextFull") };
    assert_eq!(full, cut);
}

#[test]
fn bdd_l13_token_input() {
    // Étant donné les identifiants d'un texte
    let model = small("a");
    let text = "7307451";
    let context: usize = CONTEXT.parse().unwrap();
    let ids = with_admitted(&model.path, context, &model.list, |model| {
        model.prompt(text.as_bytes(), Mode::Plain)
    })
    .unwrap();
    let bytes: Vec<u32> = text.bytes().map(u32::from).collect();
    assert_eq!(ids, bytes, "with no merge, a text is cut into its bytes");
    let run = |options: &[&str], input: &str| gave(&model.path, &model.list, options, input);
    let by_text = run(&["--context", CONTEXT, "--max-new-tokens", "3", "--trace-ids"], text);
    assert_eq!(by_text.code, DONE, "{}", by_text.log);
    assert!(by_text.log.ends_with("stop Limit\n") && !by_text.out.is_empty());
    // Quand je les donne à la place du texte
    let numbers: Vec<String> = ids.iter().map(u32::to_string).collect();
    for written in
        [numbers.join(","), numbers.join(" ") + "\n", format!(" {},\n", numbers.join(" ,\t"))]
    {
        // Alors la sortie est celle du texte
        assert_eq!(run(&FEW, &written), by_text, "{written:?}");
    }
    // Et une liste vide, un identifiant hors du vocabulaire, mal écrit ou trop grand est
    // refusé avant tout calcul
    let crowded = vec!["7"; context + 1].join(",");
    for (written, reason) in [
        ("", "empty input"),
        (" ,\n", "no token id given"),
        ("7,512", "a token id is outside the vocabulary"),
        ("7,4294967296", "a token id is outside the vocabulary"),
        ("99999999999999999999", "a token id is outside the vocabulary"),
        ("7,x3", "a token id is not an unsigned decimal integer"),
        ("7,-3", "a token id is not an unsigned decimal integer"),
        ("7,3.0", "a token id is not an unsigned decimal integer"),
        ("7,+3", "a token id is not an unsigned decimal integer"),
        (crowded.as_str(), "prompt exceeds context"),
    ] {
        let wanted =
            Gave { code: FAILED, out: String::new(), log: format!("tacosgpu: {reason}\n") };
        assert_eq!(run(&FEW, written), wanted, "{written:?}");
    }
    // The largest token of the vocabulary is taken.
    assert_eq!(run(&FEW, "7,511").code, DONE);
    // A text and its numbers cannot be asked for as a conversation.
    let both = run(&with(&FEW, &["--chat"]), "7");
    assert_eq!(
        (both.code, both.reason()),
        (REFUSED, "--prompt-ids cannot be combined with --chat")
    );
}

#[test]
fn bdd_l14_chat_closed() {
    // Étant donné un fichier hybride dont le gabarit n'est pas reconnu
    let mut unknown = readable("a");
    unknown.pairs.push((TEMPLATE.into(), text("{{ messages }}")));
    let bytes = file::written("a", &unknown);
    let models = [small("a"), written("a-template", &bytes)];
    let chat = ["--context", CONTEXT, "--max-new-tokens", "1", "--chat"];
    for model in &models {
        // Quand je demande le mode conversation
        let found = gave(&model.path, &model.list, &chat, "7");
        // Alors la demande est refusée avec la raison, avant la lecture des poids
        let wanted =
            Gave { code: REFUSED, out: String::new(), log: format!("{CLOSED}\n{USAGE}\n") };
        assert_eq!(found, wanted);
        // Et le texte brut reste disponible
        let plain = gave(&model.path, &model.list, &chat[..chat.len() - 1], "7");
        assert_eq!(plain.code, DONE, "{}", plain.log);
    }
    // A file whose weights are not those of its list is refused for its weights once
    // they are read: the conversation is refused before.
    let mut changed = bytes.clone();
    let middle = changed.len() / 2;
    changed[middle] ^= 1;
    let path = kept("a-changed", &changed);
    let found = gave(&path, &models[1].list, &chat, "7");
    let plain = gave(&path, &models[1].list, &chat[..chat.len() - 1], "7");
    fs::remove_file(&path).unwrap();
    assert_eq!((found.code, found.reason()), (REFUSED, CLOSED));
    assert_eq!((plain.code, plain.reason()), (FAILED, NOT_SHA));
}

/// A text that lasts as long as the tests: an option written from a number.
fn lasting(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// A file that counts the bytes that are asked of it and given.
struct Counted {
    file: fs::File,
    read: u64,
}

impl Read for Counted {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        let given = self.file.read(bytes)?;
        self.read += given as u64;
        Ok(given)
    }
}

#[test]
fn bdd_l16_plan_reads_directory() {
    // Étant donné un fichier hybride admis, dont la liste donne la longueur du répertoire
    let model = small("a");
    let size = fs::read(&model.path).unwrap().len();
    let plan = ["--context", CONTEXT, "--memory-plan"];
    // Quand je demande le plan mémoire
    let planned = gave(&model.path, &model.list, &plan, "");
    assert_eq!((planned.code, planned.log.as_str()), (DONE, ""));
    // Alors le programme lit le répertoire jusqu'à son dernier octet, et aucun octet
    // d'un tenseur : la lecture que le plan fait, comptée sur le fichier.
    let entry = model.list[0];
    let mut counted = Counted { file: fs::File::open(&model.path).unwrap(), read: 0 };
    let prefix = read_directory(&mut counted, &entry).unwrap();
    let mut index = vec![0; index_len(&prefix).unwrap()];
    let limits = GgufLimits::default();
    let first_tensor = Gguf::parse_directory(&prefix, &limits, &mut index).unwrap().data_offset();
    assert_eq!(counted.read, entry.directory);
    assert_eq!(counted.file.stream_position().unwrap(), entry.directory);
    assert_eq!((prefix.len() as u64, first_tensor), (first_tensor, entry.directory));
    assert!(entry.directory < entry.size, "the file has tensors after its directory");
    // The bytes read hold no tensor: the whole file is refused for its missing data.
    assert_eq!(Gguf::parse(&prefix, &limits, &mut index).err(), Some(GgufError::DataOutOfBounds));

    // Et un budget plus petit que le fichier et sa sentinelle est refusé avant toute
    // lecture du fichier, avec cette borne. Un fichier de la bonne longueur, sans
    // répertoire, le montre : il n'est refusé pour ses octets que si le budget le tient.
    let blank = kept("blank", &vec![0; size]);
    let budget = |options: &[&'static str], bytes: usize, input: &str| {
        let asked = with(options, &["--memory-budget-bytes", lasting(bytes.to_string())]);
        gave(&blank, &model.list, &asked, input)
    };
    let bound =
        format!("tacosgpu: InsufficientMemory {{ required: {}, budget: {size} }}\n", size + 1);
    let refused = Gave { code: FAILED, out: String::new(), log: bound };
    assert_eq!(budget(&plan, size, ""), refused);
    assert_eq!(budget(&FEW, size, &prompt(A_FLOAT)), refused);
    let read = budget(&plan, size + 1, "");
    assert_eq!((read.code, read.reason(), read.out.as_str()), (FAILED, NOT_DIRECTORY, ""));
    fs::remove_file(&blank).unwrap();

    // Et un répertoire qui ne finit pas où la liste le dit est refusé, sans autre lecture :
    // une liste qui le coupe avant sa fin, ou qui le prolonge dans le premier tenseur.
    for (directory, reason) in
        [(entry.directory / 2, NOT_DIRECTORY), (entry.directory + 1, ELSEWHERE)]
    {
        let list = [Admitted { directory, ..entry }];
        for options in [&plan[..], &FEW[..]] {
            let found = gave(&model.path, &list, options, &prompt(A_FLOAT));
            assert_eq!((found.code, found.reason(), found.out.as_str()), (FAILED, reason, ""));
        }
    }
}

#[test]
fn bdd_l17_activation_group_fits() {
    // Étant donné un fichier hybride et un groupe de la règle int8 qui ne divise pas
    // ses largeurs
    let model = small("a");
    let odd = ["--activation", "int8", "--activation-group", "3"];
    let reason = "tacosgpu: the activation group does not divide the model\n";
    let failed = Gave { code: FAILED, out: String::new(), log: reason.to_owned() };
    let plan = ["--context", CONTEXT, "--memory-plan"];
    // Quand je demande le plan mémoire, ou une génération
    // Alors la demande échoue avec la raison, dès les réglages résolus
    assert_eq!(gave(&model.path, &model.list, &with(&plan, &odd), ""), failed);
    assert_eq!(gave(&model.path, &model.list, &with(&FEW, &odd), &prompt(A_FLOAT)), failed);
    // Et ni les poids ni l'entrée standard ne sont lus : un poids qui n'est pas celui
    // du fichier admis et une entrée vide ne changent pas la raison.
    let mut bytes = fs::read(&model.path).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    let altered = kept("altered", &bytes);
    assert_eq!(gave(&altered, &model.list, &with(&FEW, &odd), &prompt(A_FLOAT)), failed);
    fs::remove_file(&altered).unwrap();
    assert_eq!(gave(&model.path, &model.list, &with(&FEW, &odd), ""), failed);
    // Et un groupe qui divise chaque largeur est pris par le plan comme par la génération
    let (_, even) = rule(A_INT8);
    assert_eq!(gave(&model.path, &model.list, &with(&plan, &even), "").code, DONE);
    assert_eq!(gave(&model.path, &model.list, &with(&FEW, &even), &prompt(A_INT8)).code, DONE);
}

#[test]
fn settings_fit_the_file() {
    let model = small("a");
    let run = |options: &[&str]| gave(&model.path, &model.list, options, &prompt(A_FLOAT));
    // A group is asked of the rule that rounds by groups, and divides the model.
    let alone = run(&with(&FEW, &["--activation-group", "32"]));
    assert_eq!(
        (alone.code, alone.reason()),
        (REFUSED, "--activation-group requires --activation int8")
    );
    let odd = run(&with(&FEW, &["--activation", "int8", "--activation-group", "3"]));
    let reason = "tacosgpu: the activation group does not divide the model";
    assert_eq!((odd.code, odd.reason(), odd.out.as_str()), (FAILED, reason, ""));
    let other = run(&with(&FEW, &["--activation", "half"]));
    assert_eq!((other.code, other.reason()), (REFUSED, "--activation: expected float|int8"));
    let wide = run(&with(&FEW, &["--activation", "int8", "--activation-group", "257"]));
    assert_eq!((wide.code, wide.reason()), (REFUSED, "expected --activation-group 1..=256"));
    // More threads than the machine has are refused with its bound.
    let threads = machine().threads;
    let many = run(&with(
        &FEW,
        &["--threads", &(threads + 1).to_string()]
            .map(|s| &*Box::leak(s.to_owned().into_boxed_str())),
    ));
    assert_eq!(
        (many.code, many.reason()),
        (REFUSED, format!("expected --threads 1..={threads}").as_str())
    );
    // What the machine bounds is judged before the budget of the file, as for the 1.7B
    // file: an invalid command stays an invalid command when its budget is too small.
    let short = run(&with(
        &FEW,
        &["--threads", lasting((threads + 1).to_string()), "--memory-budget-bytes", "1"],
    ));
    assert_eq!(
        (short.code, short.reason()),
        (REFUSED, format!("expected --threads 1..={threads}").as_str())
    );
    // The settings of a hybrid file are refused on any other file, by their name.
    let dense = kept("absent", b"");
    fs::remove_file(&dense).unwrap();
    for (options, name) in [
        (&["--ignore-end-of-text"][..], "ignore-end-of-text"),
        (&["--activation", "int8"][..], "activation"),
        (&["--activation-group", "32"][..], "activation-group"),
    ] {
        let found = gave(&dense, &model.list, &with(&FEW, options), "7");
        let reason = format!("--{name}: needs a hybrid model file");
        assert_eq!((found.code, found.reason()), (REFUSED, reason.as_str()));
    }
}
