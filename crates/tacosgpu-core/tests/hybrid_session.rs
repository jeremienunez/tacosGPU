//! A session of a small hybrid model: scenarios h08, h09, h10 and h11 of
//! features/hybrid.feature.
//!
//! The file of each small model is written here byte for byte, and its SHA-256 is the
//! one of the record. Its tokens go through the engine under each activation rule, and
//! every state that the record of that rule names is held to it within the bound
//! `states` of fixtures/hybrid/tolerances.tsv. support/hybrid_run.rs says how the
//! roundings that sit near a tie are judged.
#[path = "support/hybrid_run.rs"]
mod run;

use run::file::record::directory::u32_value;
use run::file::small::ternary::bound;
use run::file::{self, hexadecimal};
use run::parts::{bits, field, hold, lines, state};
use run::{generated, tokens, Judge, Near, Trace, RECORDS};
use tacosgpu_core::TableProduct;
use tacosgpu_core::{sha256, Activation, BlockKind, BySums, Direct, Error, GenerationStep};
use tacosgpu_core::{GreedyRequest, HybridGreedy, HybridSession, HybridWeights, Ptq1Matrix};

/// The key of the count of tokens that a model was trained on.
const TRAINED: &str = "qwen35.context_length";
/// Values that no row of a session holds by itself, written before a refused call.
const MARKS: [f32; 2] = [0.5, 0.75];

/// Hold what a walk kept to the record of its rule: every state of the text, the memory
/// of each block after its last token, then the choices.
fn held(what: &str, weights: &HybridWeights<'_, '_>, trace: &Trace, record: &str, limit: f64) {
    let configuration = weights.configuration();
    let (text, generated) = (tokens(record, "text"), tokens(record, "generated"));
    let within = |name: &str, found: &[f32]| {
        let wanted = state(record, name);
        hold(&format!("{what} {name}"), &found[..wanted.len()], &wanted, limit);
    };
    within("lookup", &trace.lookup);
    // Alors après chaque bloc l'état de chaque token est celui du relevé
    for (block, states) in trace.blocks.iter().enumerate() {
        within(&format!("block.{block}"), states);
    }
    // Et à la fin la mémoire de chaque convolution, de chaque récurrence et de chaque
    // attention est celle du relevé
    for (block, memory) in trace.memories.iter().enumerate() {
        let (first, second, cut) = match configuration.block_kind(block).unwrap() {
            BlockKind::Recurrent => {
                let shape = configuration.recurrent();
                ("convolution", "recurrence", (shape.kernel() - 1) * shape.projected_len())
            }
            BlockKind::Attention => ("keys", "values", memory.len() / 2),
        };
        within(&format!("memory.{block}.{first}"), &memory[..cut]);
        within(&format!("memory.{block}.{second}"), &memory[cut..]);
    }
    // Et les scores de sortie aussi, avec le même premier choix
    within("last", &trace.last);
    within("scores", &trace.scores);
    assert_eq!(trace.choices[..text.len()], tokens(record, "choices"), "{what}");
    assert_eq!(trace.choices[text.len() - 1..][..generated.len()], generated, "{what}");
}

/// The states and the scores of a text taken alone through a session of its own.
fn alone(
    weights: &HybridWeights<'_, '_>,
    activation: Activation,
    context: usize,
    text: &[u32],
) -> Vec<Vec<u32>> {
    let configuration = weights.configuration();
    let mut rows = vec![0.0; configuration.session_len(context).unwrap()];
    let mut session = HybridSession::new(configuration, activation, context, &mut rows).unwrap();
    let mut state = vec![0.0; configuration.shape().embedding()];
    let mut working = vec![0.0; configuration.working_len(context).unwrap()];
    let mut scores = vec![0.0; configuration.shape().vocabulary()];
    let mut seen = Vec::new();
    for &token in text {
        weights.advance(token, &mut session, &mut state, &mut working).unwrap();
        weights.write_scores(activation, &state, &mut working, &mut scores).unwrap();
        seen.push([bits(&state), bits(&scores)].concat());
    }
    seen
}

#[test]
fn bdd_h08_small_model() {
    let states = bound("states", "scaled");
    for (model, label, record) in RECORDS {
        // Étant donné un petit modèle à têtes de valeurs regroupées et table de sortie
        // séparée, et un autre à têtes égales et table partagée, dont les fichiers ont
        // l'empreinte du relevé
        let bytes = file::file(model);
        let (size, print) = file::recorded(model);
        assert_eq!(hexadecimal(&sha256(&bytes)), print, "{model}");
        let own = &lines(record, "model")[0];
        assert_eq!((field(own, "bytes"), field(own, "sha256")), (&*size.to_string(), print));
        let (activation, group) = run::rule(label);
        let (text, near) = (tokens(record, "text"), Near::of(record));
        let all = [text.clone(), tokens(record, "generated")].concat();
        run::weights(&bytes, |weights| {
            let (configuration, what) = (weights.configuration(), format!("{model} {label}"));
            assert_eq!(configuration.rotation().grouped(), model == "a", "{model}");
            assert_eq!(configuration.rotation().tied_output(), model == "b", "{model}");
            // Each block is given with the kind that the configuration reads for it.
            let blocks = configuration.shape().blocks();
            for block in 0..blocks {
                let kind = weights.block(block).map(|block| block.kind());
                assert_eq!(kind, configuration.shape().kind(block), "{model} block {block}");
            }
            assert!(weights.block(blocks).is_none(), "{model}");
            // Quand les tokens d'un texte traversent tous les blocs
            let mut judge = Judge::new(&near, weights, group, Direct);
            let trace = run::walk(weights, activation, &all, text.len(), &mut judge);
            held(&what, weights, &trace, record, states);
            // Every rounding that the record lists was met, at the place where it is listed.
            assert_eq!(judge.met(), near.listed(), "{what}");
            let shown = std::env::var_os("TACOSGPU_SHOW_GAPS").is_some();
            let say = |what: &str, beside: &[(String, usize)]| {
                if shown {
                    println!("near\t{what}\t{} listed\tbeside: {beside:?}", near.listed());
                }
            };
            say(&what, &judge.beside);
            // Et le produit par sommes précalculées donne les mêmes choix, à la même tolérance
            let mut sums = vec![0.0; configuration.sums_len().unwrap()];
            let by_sums = BySums::new(&mut sums);
            let mut judge = Judge::new(&near, weights, group, by_sums);
            let summed = run::walk(weights, activation, &all, text.len(), &mut judge);
            held(&format!("{what}, by sums"), weights, &summed, record, states);
            assert_eq!(summed.choices, trace.choices, "{what}");
            assert_eq!(judge.met(), near.listed(), "{what}");
            say(&format!("{what}, by sums"), &judge.beside);
            // A row of sums one value short of what a table needs is refused, and
            // nothing is written.
            let table = weights.output();
            let mut short = vec![0.0; table.sums_len() - 1];
            let (input, mut output) = (vec![MARKS[0]; table.cols()], vec![MARKS[1]; table.rows()]);
            let refused = BySums::new(&mut short).product(table, &input, &mut output);
            assert_eq!(refused, Err(Error::InvalidLength), "{what}");
            assert!(output.iter().all(|&value| value == MARKS[1]), "{what}");
            // A session gives, bit for bit, what the blocks give one after the other
            // when nothing watches the products.
            let nothing = Near::default();
            let mut free = Judge::new(&nothing, weights, group, Direct);
            let plain = run::walk(weights, activation, &text, text.len(), &mut free);
            let context = configuration.shape().trained_context();
            let width = configuration.shape().embedding();
            let last = &plain.blocks[plain.blocks.len() - 1];
            for (place, seen) in alone(weights, activation, context, &text).iter().enumerate() {
                let state = &last[width * place..][..width];
                let scores = &plain.scores[place * (seen.len() - width)..][..seen.len() - width];
                assert_eq!(*seen, [bits(state), bits(scores)].concat(), "{what}, token {place}");
            }
            let mut rows = vec![0.0; configuration.session_len(context).unwrap()];
            let mut session =
                HybridSession::new(configuration, activation, context, &mut rows).unwrap();
            let mut state = vec![0.0; width];
            let mut working = vec![0.0; configuration.working_len(context).unwrap()];
            for &token in &text {
                weights.advance(token, &mut session, &mut state, &mut working).unwrap();
            }
            assert_eq!(session.tokens(), text.len());
            for (block, memory) in plain.memories.iter().enumerate() {
                assert_eq!(bits(session.memory(block).unwrap()), bits(memory), "{what} {block}");
            }
            assert!(session.memory(plain.memories.len()).is_none());
        });
    }
}

#[test]
fn bdd_h09_states_apart() {
    for (model, label, record) in RECORDS {
        let (activation, _) = run::rule(label);
        run::weights(&file::file(model), |weights| {
            // Étant donné deux textes menés en alternance avec les mêmes poids, chacun
            // avec sa rangée d'états
            let configuration = weights.configuration();
            let context = configuration.shape().trained_context();
            let first = tokens(record, "text");
            let second: Vec<u32> = first.iter().rev().copied().collect();
            assert_ne!(first, second);
            let len = configuration.session_len(context).unwrap();
            let (mut left, mut right) = (vec![0.0; len], vec![0.0; len]);
            let mut one =
                HybridSession::new(configuration, activation, context, &mut left).unwrap();
            let mut two =
                HybridSession::new(configuration, activation, context, &mut right).unwrap();
            let width = configuration.shape().embedding();
            let (mut state, mut other) = (vec![0.0; width], vec![0.0; width]);
            let mut working = vec![0.0; configuration.working_len(context).unwrap()];
            let mut scores = vec![0.0; configuration.shape().vocabulary()];
            let (mut seen, mut seen_other) = (Vec::new(), Vec::new());
            // Quand leurs tokens se succèdent
            for (&token, &reversed) in first.iter().zip(&second) {
                weights.advance(token, &mut one, &mut state, &mut working).unwrap();
                weights.write_scores(activation, &state, &mut working, &mut scores).unwrap();
                seen.push([bits(&state), bits(&scores)].concat());
                weights.advance(reversed, &mut two, &mut other, &mut working).unwrap();
                weights.write_scores(activation, &other, &mut working, &mut scores).unwrap();
                seen_other.push([bits(&other), bits(&scores)].concat());
            }
            // Alors chaque texte a, mot pour mot, les états et les scores qu'il a seul
            let wanted = alone(weights, activation, context, &first);
            assert_eq!(seen, wanted, "{model} {label}");
            assert_eq!(seen_other, alone(weights, activation, context, &second), "{model}");
            // Et une rangée d'états qui a servi donne, une fois remise à zéro, les mêmes
            // mots qu'une rangée neuve
            two.reset();
            assert_eq!(two.tokens(), 0);
            let mut again = Vec::new();
            for &token in &first {
                weights.advance(token, &mut two, &mut other, &mut working).unwrap();
                weights.write_scores(activation, &other, &mut working, &mut scores).unwrap();
                again.push([bits(&other), bits(&scores)].concat());
            }
            assert_eq!(again, wanted, "{model} {label}");
            // A session made over rows that served starts from nothing too.
            let served = HybridSession::new(configuration, activation, context, &mut right);
            assert_eq!(served.unwrap().tokens(), 0);
            let mut dirty = vec![f32::NAN; len];
            let mut session =
                HybridSession::new(configuration, activation, context, &mut dirty).unwrap();
            for (&token, wanted) in first.iter().zip(&wanted) {
                weights.advance(token, &mut session, &mut state, &mut working).unwrap();
                assert_eq!(bits(&state), wanted[..width], "{model} {label}");
            }
        });
    }
}

/// A product that fails at one call, or gives a result too large at one call.
struct Faulty {
    at: usize,
    call: usize,
    grown: Option<f32>,
}

impl<'a> TableProduct<'a> for Faulty {
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        self.call += 1;
        if self.call - 1 != self.at {
            return table.gemv_f32(input, output);
        }
        let Some(factor) = self.grown else {
            return Err(Error::NonFiniteOutput);
        };
        table.gemv_f32(input, output)?;
        output.iter_mut().for_each(|value| *value *= factor);
        Ok(())
    }
}

/// Why a generation does not start in a session cut for `cut_for`, with a state and a
/// working row of these lengths: `None` when it starts. After a refusal the rows of the
/// session, the state and the working row must be as they went in.
fn start_refused(
    weights: &HybridWeights<'_, '_>,
    cut_for: &HybridWeights<'_, '_>,
    (activation, context): (Activation, usize),
    request: &GreedyRequest<'_>,
    (wide, lent): (usize, usize),
) -> Option<Error> {
    let configuration = cut_for.configuration();
    let mut rows = vec![MARKS[0]; configuration.session_len(context).unwrap()];
    // A first session puts zeros in the recurrent memories; it is let go at once.
    let _ = HybridSession::new(configuration, activation, context, &mut rows).unwrap();
    let kept = bits(&rows);
    let (mut state, mut working) = (vec![MARKS[0]; wide], vec![MARKS[1]; lent]);
    let refused = {
        let session = HybridSession::new(configuration, activation, context, &mut rows).unwrap();
        HybridGreedy::new(weights, session, request, &mut state, &mut working).err()
    };
    if refused.is_some() {
        assert_eq!(bits(&rows), kept);
        assert!(state.iter().all(|&value| value == MARKS[0]));
        assert!(working.iter().all(|&value| value == MARKS[1]));
    }
    refused
}

#[test]
fn bdd_h10_session_refused() {
    for (model, label, record) in RECORDS {
        let (activation, _) = run::rule(label);
        run::weights(&file::file(model), |weights| {
            // Étant donné une session du petit modèle
            let configuration = weights.configuration();
            let shape = configuration.shape();
            let (text, context) = (tokens(record, "text"), tokens(record, "text").len());
            let len = configuration.session_len(context).unwrap();
            let need = configuration.working_len(context).unwrap();
            let (width, what) = (shape.embedding(), format!("{model} {label}"));
            // Quand je donne une longueur fautive
            for (context, len) in [
                (context, len - 1),
                (context, len + 1),
                (0, len),
                (shape.trained_context() + 1, len),
                (context + 1, len),
            ] {
                let mut rows = vec![0.0; len];
                let made = HybridSession::new(configuration, activation, context, &mut rows);
                assert_eq!(made.err(), Some(Error::InvalidLength), "{what} {context} {len}");
            }
            for group in [0, width - 1, 2 * width] {
                let (mut rows, rule) = (vec![0.0; len], Activation::Int8 { group });
                let made = HybridSession::new(configuration, rule, context, &mut rows);
                assert_eq!(made.err(), Some(Error::InvalidShape), "{what} group {group}");
                // The directory alone gives the same answer, before any session.
                assert_eq!(rule.fits(configuration), Err(Error::InvalidShape), "{what} {group}");
            }
            for rule in [activation, Activation::Float, Activation::Int8 { group: 1 }] {
                assert_eq!(rule.fits(configuration), Ok(()), "{what} {rule:?}");
            }
            let mut rows = vec![0.0; len];
            let mut session =
                HybridSession::new(configuration, activation, context, &mut rows).unwrap();
            let (mut state, mut working) = (vec![0.0; width], vec![0.0; need]);
            for &token in &text[..2] {
                weights.advance(token, &mut session, &mut state, &mut working).unwrap();
            }
            let kept = |session: &HybridSession<'_>| {
                let blocks = (0..shape.blocks()).map(|block| bits(session.memory(block).unwrap()));
                (session.tokens(), blocks.collect::<Vec<_>>())
            };
            let (before, row) = (kept(&session), bits(&state));
            let mut refused = |token: u32, state: &mut [f32], working: &mut [f32]| {
                let (was, held) = (bits(state), bits(working));
                let result = weights.advance(token, &mut session, state, working);
                // Alors l'appel est refusé … et les états sont intacts
                assert_eq!(kept(&session), before, "{what}");
                assert_eq!((bits(state), bits(working)), (was, held), "{what}");
                result
            };
            let vocabulary = u32::try_from(shape.vocabulary()).unwrap();
            let (mut short, mut long) = (vec![0.5; width - 1], vec![0.5; width + 1]);
            assert_eq!(refused(text[2], &mut short, &mut working), Err(Error::InvalidLength));
            assert_eq!(refused(text[2], &mut long, &mut working), Err(Error::InvalidLength));
            let mut brief = vec![0.5; need - 1];
            assert_eq!(refused(text[2], &mut state, &mut brief), Err(Error::InvalidLength));
            // un token hors du vocabulaire
            for token in [vocabulary, u32::MAX] {
                assert_eq!(refused(token, &mut state, &mut working), Err(Error::RowOutOfRange));
            }
            assert_eq!(bits(&state), row, "{what}");
            // The same weights still take the token that the text has there.
            for &token in &text[2..] {
                weights.advance(token, &mut session, &mut state, &mut working).unwrap();
            }
            // ou un token de trop: avec le contexte pour une session pleine
            let (full, row) = (kept(&session), bits(&state));
            let over = weights.advance(text[0], &mut session, &mut state, &mut working);
            assert_eq!(over, Err(Error::ContextFull { context }), "{what}");
            // A full session says so before it says that a token is unknown.
            let over = weights.advance(vocabulary, &mut session, &mut state, &mut working);
            assert_eq!(over, Err(Error::ContextFull { context }), "{what}");
            let unchanged = (full, row);
            assert_eq!((kept(&session), bits(&state)), unchanged, "{what}");
            // A session cut for another rule or another context is not the one of a
            // model with other figures: the rows of the other small model are refused.
            let other = if model == "a" { "b" } else { "a" };
            run::weights(&file::file(other), |others| {
                let result = others.advance(text[0], &mut session, &mut state, &mut working);
                assert_eq!(result, Err(Error::InvalidLength), "{what}");
            });
            // Rows of the right length are not enough: the same model trained on one
            // token more has other figures, and its rows are as long for this context.
            let mut directory = file::directory(model);
            let longer = u32::try_from(shape.trained_context() + 1).unwrap();
            directory.set(TRAINED, u32_value(longer));
            let longer = file::written(model, &directory);
            run::weights(&longer, |others| {
                let same = others.configuration();
                assert_ne!(same.shape(), shape, "{what}");
                assert_eq!(same.session_len(context).ok(), Some(len), "{what}");
                assert_eq!(same.working_len(context).ok(), Some(need), "{what}");
                let result = others.advance(text[0], &mut session, &mut state, &mut working);
                assert_eq!(result, Err(Error::InvalidLength), "{what}");
            });
            assert_eq!((kept(&session), bits(&state)), unchanged, "{what}");
            // Et après un résultat qui sort des 32 bits, la session refuse tout token
            // jusqu'à sa remise à zéro
            let wanted = alone(weights, activation, context, &text);
            // Every product of a token, the one of the output scores apart.
            let calls = run::sites(weights).len() - 1;
            for (at, grown) in (0..calls).map(|at| (at, None)).chain([(0, Some(f32::MAX))]) {
                session.reset();
                weights.advance(text[0], &mut session, &mut state, &mut working).unwrap();
                let mut faulty = Faulty { at, call: 0, grown };
                let failed = weights.advance_with(
                    text[1],
                    &mut session,
                    &mut state,
                    &mut working,
                    &mut faulty,
                );
                assert_eq!(failed, Err(Error::NonFiniteOutput), "{what}, call {at}");
                // A spoiled session is still not the one of a model with other figures.
                if at == 0 {
                    run::weights(&longer, |others| {
                        let next = others.advance(text[0], &mut session, &mut state, &mut working);
                        assert_eq!(next, Err(Error::InvalidLength), "{what}, call {at}");
                    });
                }
                for &token in &text {
                    let next = weights.advance(token, &mut session, &mut state, &mut working);
                    assert_eq!(next, Err(Error::NonFiniteOutput), "{what}, call {at}");
                }
                assert_eq!(session.tokens(), 1, "{what}");
                session.reset();
                for (&token, wanted) in text.iter().zip(&wanted) {
                    weights.advance(token, &mut session, &mut state, &mut working).unwrap();
                    assert_eq!(bits(&state), wanted[..width], "{what}, call {at}");
                }
            }
            // The start of a generation refuses the same, before the session changes:
            // lengths first, then a prompt too long, then a token that the model has not.
            let (cut, rows, stops) = ((activation, context), (width, need), weights.stops());
            let (outside, far) = ([text[0], vocabulary], [u32::MAX]);
            let over = [&text[..], &text[..1]].concat();
            let ask = |prompt, stops| GreedyRequest { prompt, stops, limit: 1 };
            let started = |request: &GreedyRequest<'_>, rows| {
                start_refused(weights, weights, cut, request, rows)
            };
            let plain = ask(&text[..], stops.as_slice());
            assert_eq!(started(&plain, rows), None, "{what}");
            for (wide, lent) in [(width - 1, need), (width + 1, need), (width, need - 1)] {
                let found = started(&plain, (wide, lent));
                assert_eq!(found, Some(Error::InvalidLength), "{what} {wide} {lent}");
            }
            let none = started(&ask(&[], &outside), rows);
            assert_eq!(none, Some(Error::InvalidLength), "{what}");
            let found = started(&ask(&over, &outside), (width + 1, need));
            assert_eq!(found, Some(Error::InvalidLength), "{what}");
            let found = started(&ask(&over, &outside), rows);
            assert_eq!(found, Some(Error::ContextFull { context }), "{what}");
            for (prompt, ends) in [
                (&outside[..], stops.as_slice()),
                (&far[..], stops.as_slice()),
                (&text[..], &outside[..]),
                (&text[..], &far[..]),
            ] {
                let found = started(&ask(prompt, ends), rows);
                assert_eq!(found, Some(Error::RowOutOfRange), "{what} {prompt:?} {ends:?}");
            }
            run::weights(&longer, |others| {
                let found = start_refused(others, weights, cut, &plain, rows);
                assert_eq!(found, Some(Error::InvalidLength), "{what}");
            });
        });
    }
}

#[test]
fn bdd_h11_greedy() {
    for (model, label, record) in RECORDS {
        // Étant donné un texte et le petit modèle
        let (text, wanted) = (tokens(record, "text"), tokens(record, "generated"));
        let what = format!("{model} {label}");
        run::weights(&file::file(model), |weights| {
            let trained = weights.configuration().shape().trained_context();
            let stops = weights.stops();
            let end = u32::try_from(file::small::number(model, "end_of_text")).unwrap();
            assert_eq!(stops.as_slice(), [end], "{what}");
            // Quand je demande des tokens un par un
            // Alors chaque choix est celui du relevé, et l'arrêt dit pourquoi: quota
            for limit in 0..=wanted.len() {
                let request = GreedyRequest { prompt: &text, stops: stops.as_slice(), limit };
                let (found, stop) = generated(weights, record, trained, &request);
                assert_eq!((&found[..], stop), (&wanted[..limit], GenerationStep::Limit), "{what}");
            }
            // contexte plein
            for room in 0..wanted.len() {
                let request = GreedyRequest {
                    prompt: &text,
                    stops: stops.as_slice(),
                    limit: wanted.len() + 1,
                };
                let (found, stop) = generated(weights, record, text.len() + room, &request);
                assert_eq!(found, wanted[..room], "{what}");
                assert_eq!(stop, GenerationStep::ContextFull, "{what}");
            }
        });
        // fin de texte: the file names as its end of text a token that the record chooses.
        for (place, &end) in wanted.iter().enumerate() {
            let mut directory = file::directory(model);
            directory.set(file::END, u32_value(end));
            run::weights(&file::written(model, &directory), |weights| {
                let (stops, trained) =
                    (weights.stops(), weights.configuration().shape().trained_context());
                assert_eq!(stops.as_slice(), [end], "{what}");
                let request =
                    GreedyRequest { prompt: &text, stops: stops.as_slice(), limit: wanted.len() };
                let (found, stop) = generated(weights, record, trained, &request);
                let first = wanted.iter().position(|&token| token == end).unwrap();
                assert!(first <= place);
                assert_eq!((&found[..], stop), (&wanted[..first], GenerationStep::Eos), "{what}");
            });
        }
    }
}
