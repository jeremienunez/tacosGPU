//! Scenarios of features/settings.feature: one table of the engine settings,
//! read by the command line, the Rust API and the web worker.
//!
//! Every test walks `SETTINGS`, so adding a setting needs no change here. No
//! model is opened anywhere.

use tacosgpu_core::{
    setting, Bound, Limits, Request, Resolved, Setting, SettingKind, SettingRefusal, Standing,
    Value, CONTRADICTIONS, REQUIREMENTS, SETTINGS,
};

/// The limits of a small run: the model and the machine as the caller says.
const LIMITS: Limits =
    Limits { context: 2048, threads: 4, width: 1536, machine: u64::MAX, hybrid: true };

/// The limits of another model, on another machine.
const LARGER: Limits = Limits { context: 4096, threads: 8, width: 2048, ..LIMITS };

/// The settings that the model file answers, and the one that leaves the second out.
const CONTEXT: &str = "context";
const QUOTA: &str = "max-new-tokens";
const PLAN: &str = "memory-plan";

/// How many settings the command line knew before this change.
const RECORDED: usize = 9;

/// The spellings that the web worker gives to its settings.
const WORKER: [&str; 1] = ["maxNewTokens"];

/// The text of the command line, read for the names it writes.
const CLI: &str = include_str!("../../tacosgpu-cli/src/usage.rs");

/// The text of the web worker, read for the names it writes.
const WEB: &str = include_str!("../../../web/index.mjs");

/// What held for each setting that was not given, before the hybrid files.
const RECORD: &str = include_str!("../../../fixtures/hybrid/settings_defaults.tsv");

/// The number that a bound gives under these limits.
fn bound_value(bound: &Bound, limits: &Limits) -> u64 {
    match bound {
        Bound::Fixed(n) => *n,
        Bound::Context => limits.context,
        Bound::Threads => limits.threads,
        Bound::Width => limits.width,
        Bound::Machine => limits.machine,
    }
}

/// The text of a refusal, as the command line prints it.
fn text_of(refusal: SettingRefusal) -> String {
    refusal.to_string()
}

/// What a refusal says that a setting expects, after its name.
fn expected_of(s: &Setting) -> String {
    match &s.kind {
        SettingKind::Switch => "takes no value".into(),
        SettingKind::Count => "expected an unsigned decimal integer".into(),
        SettingKind::Text => "expected a file path".into(),
        SettingKind::Choice(offered) => format!("expected {}", offered.join("|")),
    }
}

/// Whether one of the named settings forbids `name`.
fn forbidden(name: &str, named: &[&str]) -> bool {
    CONTRADICTIONS.iter().any(|&(first, second)| {
        (first == name && named.contains(&second)) || (second == name && named.contains(&first))
    })
}

/// Whether a request built for the named settings gives `s`: it is named, one
/// of them needs it, or it is required and no named setting forbids it.
fn is_given(s: &Setting, named: &[&str]) -> bool {
    let required = matches!(&s.standing, Standing::Required | Standing::RequiredByHybrid);
    let needed = REQUIREMENTS.iter().any(|&(name, needs)| needs == s.name && named.contains(&name));
    named.contains(&s.name) || needed || (required && !forbidden(s.name, named))
}

/// A value that `s` takes, and that the limits of the test allow.
fn given_value(s: &Setting) -> Value<'static> {
    match &s.kind {
        SettingKind::Switch => Value::Switch(true),
        SettingKind::Count => Value::Count(s.bounds(&LIMITS).0),
        SettingKind::Text => Value::Text(s.name),
        SettingKind::Choice(list) => {
            Value::Text(list.first().copied().expect("a choice offers at least one text"))
        }
    }
}

/// The text that an entry writes after the name of `s` to give it.
fn written_text(s: &Setting) -> Option<String> {
    match &s.kind {
        SettingKind::Switch => None,
        SettingKind::Count => Some(format!("{}", s.bounds(&LIMITS).0)),
        SettingKind::Text => Some(s.name.to_string()),
        SettingKind::Choice(list) => {
            Some(list.first().copied().expect("a choice offers at least one text").to_string())
        }
    }
}

/// Texts of another kind than the one that `s` takes.
fn wrong_texts(s: &Setting) -> &'static [&'static str] {
    match &s.kind {
        SettingKind::Switch => &["", "true", "1"],
        SettingKind::Count => &["", " ", "abc", "-1", "1.5", "12a", "99999999999999999999999999"],
        SettingKind::Text => &["", "-", "-file"],
        SettingKind::Choice(_) => &["", "bogus", "FLOAT"],
    }
}

/// Values of another kind than the one that `s` takes.
fn wrong_values(s: &Setting) -> Vec<Value<'static>> {
    match &s.kind {
        SettingKind::Switch => vec![Value::Count(0), Value::Text("on")],
        SettingKind::Count => vec![Value::Switch(true), Value::Text("1")],
        SettingKind::Text => vec![Value::Switch(true), Value::Count(0)],
        SettingKind::Choice(_) => vec![Value::Switch(true), Value::Count(0)],
    }
}

/// A request that gives the named settings and every required setting that
/// they do not forbid, each with a value of its kind.
fn request(named: &[&str]) -> Request<'static> {
    let mut request: Request<'static> = Request::new();
    for s in SETTINGS.iter() {
        if is_given(s, named) {
            request.set(s.name, given_value(s)).expect("a setting takes a value of its kind");
        }
    }
    request
}

/// A request that is complete except for `subject` and what `subject` forbids.
fn around(subject: &str) -> Request<'static> {
    let mut request: Request<'static> = Request::new();
    for s in SETTINGS.iter() {
        if s.name != subject && is_given(s, &[subject]) {
            request.set(s.name, given_value(s)).expect("a setting takes a value of its kind");
        }
    }
    request
}

/// A request that gives every setting that the table requires, but for these.
fn without(names: &[&str]) -> Request<'static> {
    let mut request: Request<'static> = Request::new();
    for s in SETTINGS.iter().filter(|s| is_given(s, &[]) && !names.contains(&s.name)) {
        request.set(s.name, given_value(s)).expect("a setting takes a value of its kind");
    }
    request
}

/// Resolve a request that must be accepted, and check that each value given
/// is resolved unchanged.
fn accepted(request: &Request<'static>, named: &[&str]) -> Resolved<'static> {
    let resolved = request.resolve(&LIMITS).expect("the request is accepted");
    for (s, value) in resolved.each() {
        if is_given(s, named) {
            assert_eq!(value, Some(given_value(s)), "{} is resolved unchanged", s.name);
        }
    }
    resolved
}

/// What a request settled on for one setting.
fn value_of(resolved: &Resolved<'static>, name: &str) -> Option<Value<'static>> {
    resolved.each().find(|(s, _)| s.name == name).expect("every setting is walked").1
}

/// The two names of a contradiction.
fn pair_of(refusal: SettingRefusal) -> (&'static str, &'static str) {
    match refusal {
        SettingRefusal::Contradiction { first, second } => (first, second),
        other => panic!("a contradiction is expected, got {other:?}"),
    }
}

/// Every `--word` written in a source text.
fn flags(source: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let bytes = source.as_bytes();
    let mut at = 0;
    while at + 2 <= bytes.len() {
        if bytes[at] == b'-' && bytes[at + 1] == b'-' {
            let start = at + 2;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_lowercase() || bytes[end] == b'-') {
                end += 1;
            }
            let word = source[start..end].trim_end_matches('-');
            if !word.is_empty() && !words.contains(&word) {
                words.push(word);
            }
            at = end.max(at + 2);
        } else {
            at += 1;
        }
    }
    words
}

/// The spelling of a setting name in the worker: `max-new-tokens` becomes
/// `maxNewTokens`.
fn camel_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut upper = false;
    for c in name.chars() {
        if c == '-' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// What held for each setting that was not given, before the hybrid files.
fn recorded() -> Vec<(&'static str, &'static str)> {
    let mut rows = Vec::new();
    for line in RECORD.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (standing, name) = line.split_once('\t').expect("a line is a standing and a name");
        rows.push((standing, name));
    }
    rows
}

#[test]
fn bdd_n01_one_table() {
    // Étant donné la table des réglages du moteur
    // Quand je la compare à la ligne de commande, à l'API et au worker
    // Alors chaque réglage y a un nom, un type, ce qui vaut quand il n'est pas donné, des
    // bornes et des valeurs proposées
    let mut seen: Vec<&str> = Vec::new();
    for s in SETTINGS.iter() {
        assert!(!s.name.is_empty(), "a setting has a name");
        assert!(
            s.name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "{} is lower-case words joined by -",
            s.name
        );
        assert!(!s.name.starts_with('-') && !s.name.ends_with('-'), "{} has an edge dash", s.name);
        assert!(!s.name.contains("--"), "{} has one dash between words", s.name);
        assert!(!seen.contains(&s.name), "{} appears once", s.name);
        seen.push(s.name);
        assert!(!s.says.is_empty() && !s.says.contains('\n'), "{} says one line", s.name);
        assert_eq!(setting(s.name).map(|f| f.name), Some(s.name), "{} is found", s.name);
        assert!(
            s.offered.is_empty() || matches!(&s.kind, SettingKind::Count),
            "{} offers counts only as a count",
            s.name
        );
        if let SettingKind::Choice(list) = &s.kind {
            assert!(!list.is_empty(), "{} offers at least one text", s.name);
        }
    }
    assert!(setting("no-such-setting").is_none(), "an unknown name is not a setting");

    // Et les trois entrées emploient ce nom
    let named = flags(CLI);
    for word in named.iter() {
        let known = *word == "help" || *word == "set" || setting(word).is_some();
        assert!(known, "--{word} is a setting, --set or --help");
    }
    for s in SETTINGS.iter() {
        assert!(named.contains(&s.name), "the command line names --{}", s.name);
    }
    for s in SETTINGS.iter() {
        let mut needed: Vec<&'static str> = vec![s.name];
        for &(name, needs) in REQUIREMENTS.iter() {
            if name == s.name {
                needed.push(needs);
            }
        }
        let resolved = request(&needed).resolve(&LIMITS).expect("a complete request is accepted");
        match given_value(s) {
            Value::Switch(on) => assert_eq!(resolved.switch(s.name), on, "{}", s.name),
            Value::Count(n) => assert_eq!(resolved.count(s.name), Some(n), "{}", s.name),
            Value::Text(text) => assert_eq!(resolved.text(s.name), Some(text), "{}", s.name),
        }
    }
    for worker in WORKER {
        assert!(WEB.contains(worker), "the worker writes {worker}");
        assert!(
            SETTINGS.iter().any(|s| camel_case(s.name) == worker),
            "{worker} is the camelCase of a setting"
        );
    }

    // Et chaque valeur proposée respecte les bornes
    let unknown = Limits::unknown();
    for limits in [&unknown, &LIMITS] {
        for s in SETTINGS.iter() {
            let SettingKind::Count = &s.kind else {
                continue;
            };
            let (low, high) = s.bounds(limits);
            let expected = (bound_value(&s.low, limits), bound_value(&s.high, limits));
            assert_eq!((low, high), expected, "{} reads its bounds from the limits", s.name);
            assert!(low <= high, "{} has low <= high", s.name);
            for value in s.offered_within(limits) {
                assert!(
                    low <= value && value <= high,
                    "{} offers {value} inside the bounds",
                    s.name
                );
            }
        }
    }
}

#[test]
fn bdd_n02_refusal_names() {
    // Étant donné chaque réglage de la table
    for s in SETTINGS.iter() {
        // Quand je le donne sans valeur, deux fois, d'un autre type, juste sous sa borne
        // basse ou juste au-dessus de sa borne haute
        // Alors il est refusé avant l'ouverture du modèle, avec son nom et ses bornes
        let mut without = around(s.name);
        if matches!(&s.kind, SettingKind::Switch) {
            // A switch takes no value: giving only its name turns it on.
            without.give(s.name, None).expect("a switch takes no value");
            let resolved = without.resolve(&LIMITS).expect("the request is accepted");
            assert!(resolved.switch(s.name), "{} is turned on", s.name);
        } else {
            let refusal = without.give(s.name, None).expect_err("a value is expected");
            assert_eq!(refusal, SettingRefusal::NoValue { name: s.name });
            assert_eq!(text_of(refusal), format!("--{}: {}", s.name, expected_of(s)));
        }

        // Deux fois: la seconde valeur est refusée par son nom.
        let written = written_text(s);
        let mut twice: Request<'_> = around(s.name);
        twice.give(s.name, written.as_deref()).expect("the first value is taken");
        let refusal = twice.give(s.name, written.as_deref()).expect_err("the second is refused");
        assert_eq!(refusal, SettingRefusal::Repeated { name: s.name });
        assert_eq!(text_of(refusal), format!("--{}: repeated argument", s.name));
        let refusal = twice.set(s.name, given_value(s)).expect_err("a second value is refused");
        assert_eq!(refusal, SettingRefusal::Repeated { name: s.name });

        // Un autre type: chaque texte fautif est refusé par son nom.
        for text in wrong_texts(s) {
            let mut wrong = around(s.name);
            let refusal = wrong.give(s.name, Some(text)).expect_err("another text is refused");
            match &s.kind {
                SettingKind::Choice(list) => {
                    let offered = *list;
                    assert_eq!(refusal, SettingRefusal::NotOffered { name: s.name, offered });
                    assert_eq!(text_of(refusal), format!("--{}: {}", s.name, expected_of(s)));
                }
                SettingKind::Count => {
                    assert_eq!(refusal, SettingRefusal::NotOfKind { name: s.name });
                    assert_eq!(text_of(refusal), format!("--{}: {}", s.name, expected_of(s)));
                }
                SettingKind::Text => {
                    assert_eq!(refusal, SettingRefusal::NotOfKind { name: s.name });
                    assert_eq!(text_of(refusal), format!("--{}: {}", s.name, expected_of(s)));
                }
                SettingKind::Switch => {
                    assert_eq!(refusal, SettingRefusal::NotOfKind { name: s.name });
                    assert_eq!(text_of(refusal), format!("--{}: {}", s.name, expected_of(s)));
                }
            }
        }
        for value in wrong_values(s) {
            let mut wrong = around(s.name);
            let refusal = wrong.set(s.name, value).expect_err("another kind is refused");
            assert_eq!(refusal, SettingRefusal::NotOfKind { name: s.name });
        }

        // Juste sous la borne basse ou juste au-dessus de la borne haute.
        if let SettingKind::Count = &s.kind {
            let (low, high) = s.bounds(&LIMITS);
            let mut outside: Vec<u64> = Vec::new();
            if low > 0 {
                outside.push(low - 1);
            }
            if high < u64::MAX {
                outside.push(high + 1);
            }
            for value in outside {
                let mut wrong = around(s.name);
                wrong.set(s.name, Value::Count(value)).expect("a count of the right kind");
                let refusal = wrong.resolve(&LIMITS).expect_err("a count outside is refused");
                assert_eq!(refusal, SettingRefusal::OutOfBounds { name: s.name, low, high });
                let text = text_of(refusal);
                assert!(text.contains(s.name), "{text} names {}", s.name);
                assert!(text.contains(&low.to_string()), "{text} holds the low bound");
                assert!(text.contains(&high.to_string()), "{text} holds the high bound");
            }

            // Et chaque borne elle-même est acceptée
            for bound in [low, high] {
                let mut right = around(s.name);
                right.set(s.name, Value::Count(bound)).expect("a count of the right kind");
                let resolved = right.resolve(&LIMITS).expect("each bound is accepted");
                assert_eq!(resolved.count(s.name), Some(bound), "{} takes {bound}", s.name);
            }
        }
    }
}

#[test]
fn bdd_n03_contradiction() {
    // Étant donné des réglages permis séparément, comme un lot plus long que le contexte
    // Quand je les donne ensemble
    // Alors la demande est refusée avec les deux noms
    // Et aucune valeur n'est corrigée en silence
    for &(first, second) in CONTRADICTIONS.iter() {
        // Chaque réglage est accepté seul.
        accepted(&request(&[first]), &[first]);
        accepted(&request(&[second]), &[second]);
        // Ensemble, la demande est refusée avec les deux noms.
        let both = request(&[first, second]);
        let refusal = both.resolve(&LIMITS).expect_err("the pair cannot be combined");
        let (one, other) = pair_of(refusal);
        assert!(
            (one == first && other == second) || (one == second && other == first),
            "the refusal names --{first} and --{second}, not --{one} and --{other}"
        );
        let text = text_of(refusal);
        assert!(text.contains(&format!("--{first}")), "{text} names --{first}");
        assert!(text.contains(&format!("--{second}")), "{text} names --{second}");
    }
    for &(name, needs) in REQUIREMENTS.iter() {
        // Le réglage qui manque est accepté seul.
        accepted(&request(&[needs]), &[needs]);
        // Celui qui le demande est refusé, avec les deux noms.
        let mut alone = without(&[name, needs]);
        alone.set(name, given_value(setting(name).unwrap())).expect("a value of its kind");
        let refusal = alone.resolve(&LIMITS).expect_err("the need is refused");
        assert_eq!(refusal, SettingRefusal::Requires { name, needs });
        let text = text_of(refusal);
        assert!(text.contains(&format!("--{name}")), "{text} names --{name}");
        assert!(text.contains(&format!("--{needs}")), "{text} names --{needs}");
        // Ensemble, les deux sont acceptés et résolus sans changement.
        accepted(&request(&[name, needs]), &[name, needs]);
    }
}

#[test]
fn bdd_n04_defaults() {
    // Étant donné les valeurs par défaut relevées avant ce run
    let rows = recorded();
    assert_eq!(rows.len(), RECORDED, "the record holds the settings known before");
    for (standing, name) in rows.iter() {
        assert!(setting(name).is_some(), "{name} is a setting");
        assert!(
            ["required", "absent", "off"].contains(standing),
            "{name} has a standing of the record, not {standing}"
        );
    }

    // Quand je résous une demande sans aucun réglage, hors ceux qui étaient exigés et ceux
    // que la table exige
    let required = |name: &str| rows.contains(&("required", name));
    let (mut quiet, mut explicit) = (Request::new(), Request::new());
    for s in SETTINGS.iter() {
        if required(s.name) || is_given(s, &[]) {
            for request in [&mut quiet, &mut explicit] {
                request.set(s.name, given_value(s)).expect("a setting takes a value of its kind");
            }
        } else if matches!(&s.standing, Standing::Off) && matches!(&s.kind, SettingKind::Switch) {
            explicit.set(s.name, Value::Switch(false)).expect("a switch takes false");
        }
    }
    let quiet = quiet.resolve(&LIMITS).expect("these settings are enough");
    let explicit = explicit.resolve(&LIMITS).expect("the same settings are accepted");

    // Alors chaque ancien réglage a sa valeur relevée
    for (standing, name) in rows.iter() {
        let s = setting(name).expect("the record names settings of the table");
        let value = value_of(&quiet, name);
        match *standing {
            "required" => assert_eq!(value, Some(given_value(s)), "{name} stays given"),
            "absent" => assert_eq!(value, None, "{name} stays absent"),
            "off" => assert_eq!(value, Some(Value::Switch(false)), "{name} stays off"),
            other => panic!("{name} has a standing of the record, not {other}"),
        }
    }
    // Et la sortie est celle d'une demande qui donne ces mêmes valeurs explicitement
    let values = |resolved: &Resolved<'static>| -> Vec<_> {
        resolved.each().map(|(_, value)| value).collect()
    };
    assert_eq!(values(&quiet), values(&explicit));
    // Only where a value comes from differs: the request gave it, or nobody did.
    for (standing, name) in rows.iter() {
        assert_eq!(quiet.given(name), *standing == "required", "{name}");
        assert_eq!(explicit.given(name), *standing != "absent", "{name}");
    }
}

#[test]
fn bdd_n11_no_default_outside_config() {
    // Étant donné la table des réglages du cœur
    for s in SETTINGS.iter() {
        for limits in [LIMITS, LARGER] {
            // Quand un appelant de l'API ne donne pas un réglage exigé
            let found = without(&[s.name]).resolve(&limits);
            assert_eq!(found.is_err(), is_given(s, &[]), "--{} is required or not", s.name);
            match found {
                // Alors il est refusé par son nom avant tout calcul
                Err(refusal) => {
                    let text = text_of(refusal);
                    assert!(text.contains(&format!("--{}", s.name)), "{text} names --{}", s.name);
                }
                // One that is not required is absent, off, or answered by the model file:
                // the table writes no value.
                Ok(resolved) => {
                    let stands = value_of(&resolved, s.name);
                    let answered = stands == Some(Value::Count(limits.context));
                    assert!(
                        answered || matches!(stands, None | Some(Value::Switch(false))),
                        "the table writes a default for --{}: {stands:?}",
                        s.name
                    );
                }
            }
        }
    }
    // Et le contrôle « rien en dur » échoue si un défaut est planté dans le cœur, le worker,
    // le module web ou une page : scripts/tests/test_literals.py

    // A model that is not hybrid is not asked for the settings of the hybrid ones, and
    // they stay absent: no value stands for them either.
    let hybrid = |s: &&Setting| matches!(&s.standing, Standing::RequiredByHybrid);
    let names: Vec<&str> = SETTINGS.iter().filter(hybrid).map(|s| s.name).collect();
    assert_eq!(names, ["activation", "activation-group"]);
    let other = Limits { hybrid: false, ..LIMITS };
    let resolved = without(&names).resolve(&other).expect("no hybrid setting is asked for");
    for name in names {
        assert_eq!(value_of(&resolved, name), None, "{name}");
    }
}

#[test]
fn the_model_file_answers_for_the_context_and_the_quota() {
    let settled = |more: &[(&str, Value<'static>)], limits: &Limits| {
        let mut request = without(&[CONTEXT, QUOTA]);
        for (name, value) in more {
            request.set(name, *value).expect("a setting takes a value of its kind");
        }
        request.resolve(limits).map(|resolved| {
            let of = |name| (resolved.count(name), resolved.given(name));
            (of(CONTEXT), of(QUOTA))
        })
    };
    // Without either, the whole length that the file declares, and to its end.
    for limits in [LIMITS, LARGER] {
        let whole = (Some(limits.context), false);
        assert_eq!(settled(&[], &limits), Ok((whole, whole)));
        // A context that is given is the one to go to the end of.
        for context in [1, limits.context] {
            let given = [(CONTEXT, Value::Count(context))];
            let wanted = ((Some(context), true), (Some(context), false));
            assert_eq!(settled(&given, &limits), Ok(wanted));
        }
        // A quota that is given changes nothing to the context, and is not cut to it.
        for quota in [0, limits.context + 1] {
            let given = [(QUOTA, Value::Count(quota))];
            assert_eq!(settled(&given, &limits), Ok((whole, (Some(quota), true))));
        }
        // A plan generates nothing.
        let plan = [(PLAN, Value::Switch(true))];
        assert_eq!(settled(&plan, &limits), Ok((whole, (None, false))));
    }
    // A file that was not read answers nothing, and no value stands in for it.
    let unread = Limits { context: u64::MAX, ..LIMITS };
    assert_eq!(settled(&[], &unread), Ok(((None, false), (None, false))));
    // A file that declares no room is refused: no other length stands in either.
    let none = Limits { context: 0, ..LIMITS };
    let refusal = SettingRefusal::OutOfBounds { name: CONTEXT, low: 1, high: 0 };
    assert_eq!(settled(&[], &none), Err(refusal));
}
