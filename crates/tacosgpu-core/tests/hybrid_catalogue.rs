//! Hybrid greedy sessions of a small model: scenarios h25, h26, h27 and h31 of
//! features/hybrid.feature.
//!
//! The tests fill a session to its context, order the reasons that end a
//! generation, cancel a session and start again in the same rows, and hold the
//! useful states, scores and memories of a text to the same bits at every
//! context. support/hybrid_run.rs says how the roundings that sit near a tie
//! are judged.
#[path = "support/hybrid_run.rs"]
mod run;

use run::file;
use run::file::record::directory::{texts, u32_value};
use run::parts::bits;
use run::{
    generate_in, generated, opened, refusal, rule, sites, tokens, Counted, Judge, Near, Rows,
    RECORDS,
};
use tacosgpu_core::{
    BlockKind, Direct, Error, GenerationStep, GreedyRequest, HybridGreedy, HybridSession,
    HybridWeights, ModelRefusal, StopTokens,
};

/// A value that is not a memory of a session, written everywhere before a
/// refused start.
const MARKER: f32 = 0.5;
/// No stop token.
const NO_STOPS: &[u32] = &[];
/// The names of the family that end a reference generation.
const NAMES: [&str; 5] =
    ["<|endoftext|>", "<|im_end|>", "<|fim_pad|>", "<|repo_name|>", "<|file_sep|>"];
/// The name that two tokens carry in the duplicate-name check.
const DUPLICATE_NAME: &str = "<|im_end|>";

/// Ask for one token of a full prompt by hand, with the record's judge.
fn raw_step(
    weights: &HybridWeights<'_, '_>,
    label: &str,
    record: &str,
    prompt: &[u32],
    stops: &[u32],
    limit: usize,
) -> (Result<GenerationStep, Error>, Vec<f32>) {
    let (activation, group) = rule(label);
    let near = Near::of(record);
    let mut judge = Judge::new(&near, weights, group, Direct).watching(usize::MAX);
    let mut rows = Rows::new(weights, prompt.len());
    let session =
        HybridSession::new(weights.configuration(), activation, prompt.len(), &mut rows.session)
            .unwrap();
    let request = GreedyRequest { prompt, stops, limit };
    let mut greedy = HybridGreedy::new_with(
        weights,
        session,
        &request,
        &mut rows.state,
        &mut rows.working,
        &mut judge,
    )
    .unwrap();
    rows.scores.fill(f32::NAN);
    let result = greedy.step_with(&mut rows.working, &mut rows.scores, &mut judge);
    (result, rows.scores.clone())
}

/// Rebuild the file of a small model with some token texts replaced by names.
fn named_file(model: &str, names: &[(u32, &str)]) -> Vec<u8> {
    let mut directory = file::directory(model);
    let vocabulary = file::small::number(model, "vocabulary");
    let mut tokens: Vec<String> = (0..vocabulary).map(|token| token.to_string()).collect();
    for &(token, name) in names {
        tokens[token as usize] = name.to_owned();
    }
    let references: Vec<&str> = tokens.iter().map(String::as_str).collect();
    directory.set(file::TOKENS, texts(&references));
    file::written(model, &directory)
}

/// The highest token ids that are neither in the text, in the generation, nor
/// the named end of text.
fn spare_tokens(model: &str, text: &[u32], wanted: &[u32], end: u32) -> Vec<u32> {
    let vocabulary = file::small::number(model, "vocabulary") as u32;
    (0..vocabulary)
        .rev()
        .filter(|&token| !text.contains(&token) && !wanted.contains(&token) && token != end)
        .take(NAMES.len())
        .collect()
}

/// The useful part of a block memory: all of a recurrent one, and only the
/// text's rows of keys and values of an attention one.
fn kept_memory(
    memory: &[f32],
    kind: BlockKind,
    context: usize,
    kept_tokens: usize,
    key_len: usize,
) -> Vec<u32> {
    match kind {
        BlockKind::Recurrent => bits(memory),
        BlockKind::Attention => {
            let span = kept_tokens * key_len;
            let values = context * key_len;
            let mut kept = Vec::with_capacity(2 * span);
            kept.extend_from_slice(&memory[..span]);
            kept.extend_from_slice(&memory[values..values + span]);
            bits(&kept)
        }
    }
}

#[test]
fn bdd_h25_exact_context() {
    for (model, label, record) in RECORDS {
        let text = tokens(record, "text");
        let choices = tokens(record, "choices");
        let what = format!("{model} {label}");
        assert_eq!(choices.len(), text.len(), "{what}");
        run::weights(&file::file(model), |weights| {
            let configuration = weights.configuration();
            let trained = configuration.shape().trained_context();
            let (activation, _) = rule(label);
            let stops = weights.stops();
            // Étant donné un prompt d'un seul token, un prompt de la longueur exacte du contexte
            // et un prompt d'un token de plus
            // Quand je lance une génération avec chacun
            // Alors le prompt d'un token donne les choix du relevé
            for n in 1..=text.len() {
                let request =
                    GreedyRequest { prompt: &text[..n], stops: stops.as_slice(), limit: 1 };
                let mut rows = Rows::new(weights, trained);
                let (found, stop) = generate_in(weights, record, &mut rows, &request, n);
                assert_eq!(found.as_slice(), &[choices[n - 1]][..], "{what} n {n}");
                assert_eq!(stop, GenerationStep::Limit, "{what} n {n}");
            }
            // Et le prompt exact est lu en entier, puis la génération finit par
            // « contexte plein » si le choix n'est pas la fin de texte
            for n in 1..=text.len() {
                let mut rows = Rows::new(weights, n);
                let request =
                    GreedyRequest { prompt: &text[..n], stops: stops.as_slice(), limit: 1 };
                let watched = if n == text.len() { usize::MAX } else { n };
                let (found, stop) = generate_in(weights, record, &mut rows, &request, watched);
                assert!(found.is_empty(), "{what} n {n}");
                assert_eq!(stop, GenerationStep::ContextFull, "{what} n {n}");
                let own = [choices[n - 1]];
                let request = GreedyRequest { prompt: &text[..n], stops: &own, limit: 1 };
                let (found, stop) = generate_in(weights, record, &mut rows, &request, watched);
                assert!(found.is_empty(), "{what} n {n}");
                assert_eq!(stop, GenerationStep::Eos, "{what} n {n}");
            }
            // Et le prompt trop long est refusé avant que le premier état change
            for n in 1..text.len() {
                let mut rows = Rows::new(weights, n);
                rows.session.fill(MARKER);
                rows.state.fill(MARKER);
                rows.working.fill(MARKER);
                // A first session puts zeros in the recurrent memories; it is let go at once.
                let _ =
                    HybridSession::new(configuration, activation, n, &mut rows.session).unwrap();
                let kept = bits(&rows.session);
                let session =
                    HybridSession::new(configuration, activation, n, &mut rows.session).unwrap();
                let request =
                    GreedyRequest { prompt: &text[..n + 1], stops: stops.as_slice(), limit: 1 };
                let result = HybridGreedy::new(
                    weights,
                    session,
                    &request,
                    &mut rows.state,
                    &mut rows.working,
                );
                assert_eq!(result.err(), Some(Error::ContextFull { context: n }), "{what} n {n}");
                assert_eq!(bits(&rows.session), kept, "{what} n {n}");
                assert!(rows.state.iter().all(|&value| value == MARKER), "{what} n {n}");
                assert!(rows.working.iter().all(|&value| value == MARKER), "{what} n {n}");
            }
        });
    }
}

#[test]
fn bdd_h26_stop_priority() {
    for (model, label, record) in RECORDS {
        let text = tokens(record, "text");
        let choices = tokens(record, "choices");
        let wanted = tokens(record, "generated");
        let what = format!("{model} {label}");
        assert_eq!(wanted[0], choices[text.len() - 1], "{what}");
        assert!(wanted.iter().all(|token| !text.contains(token)), "{what}");
        let vocabulary = file::small::number(model, "vocabulary");
        let end = file::small::number(model, "end_of_text") as u32;
        let spare = spare_tokens(model, &text, &wanted, end);
        assert_eq!(spare.len(), NAMES.len(), "{what}");
        run::weights(&file::file(model), |weights| {
            let trained = weights.configuration().shape().trained_context();
            // Étant donné une session où le quota, la fin de texte et le contexte plein
            // peuvent arriver au même pas
            // Quand je demande le token suivant
            // Alors le quota prime sur la fin de texte, qui prime sur le contexte plein
            let (limit, scores) = raw_step(weights, label, record, &text, &[wanted[0]], 0);
            assert_eq!(limit, Ok(GenerationStep::Limit), "{what}");
            assert!(scores.iter().all(|score| score.is_nan()), "{what}");
            let (eos, _) = raw_step(weights, label, record, &text, &[wanted[0]], 1);
            assert_eq!(eos, Ok(GenerationStep::Eos), "{what}");
            let (full, _) = raw_step(weights, label, record, &text, NO_STOPS, 1);
            assert_eq!(full, Ok(GenerationStep::ContextFull), "{what}");
            // Et chaque token d'arrêt retenu par la référence arrête la génération
            // sans être émis
            for (i, &name) in NAMES.iter().enumerate() {
                let stop = wanted[i % wanted.len()];
                let bytes = named_file(model, &[(stop, name)]);
                run::weights(&bytes, |weights| {
                    let stops = weights.stops();
                    let mut expected = vec![stop, end];
                    expected.sort_unstable();
                    assert_eq!(stops.as_slice(), expected.as_slice(), "{what} {name}");
                    let request = GreedyRequest {
                        prompt: &text,
                        stops: stops.as_slice(),
                        limit: wanted.len(),
                    };
                    let (found, halted) = generated(weights, record, trained, &request);
                    let first = wanted.iter().position(|&token| token == stop).unwrap();
                    assert_eq!(found.as_slice(), &wanted[..first], "{what} {name}");
                    assert_eq!(halted, GenerationStep::Eos, "{what} {name}");
                });
            }
            let names: Vec<(u32, &str)> =
                spare.iter().copied().zip(NAMES.iter().copied()).collect();
            let bytes = named_file(model, &names);
            run::weights(&bytes, |weights| {
                let stops = weights.stops();
                let mut expected: Vec<u32> = spare.iter().copied().chain([end]).collect();
                expected.sort_unstable();
                assert_eq!(stops.as_slice(), expected.as_slice(), "{what} five names");
                let request =
                    GreedyRequest { prompt: &text, stops: stops.as_slice(), limit: wanted.len() };
                let (found, halted) = generated(weights, record, trained, &request);
                assert_eq!(found.as_slice(), wanted.as_slice(), "{what} five names");
                assert_eq!(halted, GenerationStep::Limit, "{what} five names");
            });
            let bytes =
                named_file(model, &[(wanted[0], DUPLICATE_NAME), (spare[0], DUPLICATE_NAME)]);
            run::weights(&bytes, |weights| {
                let stops = weights.stops();
                let high = wanted[0].max(spare[0]);
                let mut expected = vec![high, end];
                expected.sort_unstable();
                assert_eq!(stops.as_slice(), expected.as_slice(), "{what} duplicate");
                let request =
                    GreedyRequest { prompt: &text, stops: stops.as_slice(), limit: wanted.len() };
                let (found, halted) = generated(weights, record, trained, &request);
                if wanted[0] > spare[0] {
                    assert!(found.is_empty(), "{what} duplicate");
                    assert_eq!(halted, GenerationStep::Eos, "{what} duplicate");
                } else {
                    assert_eq!(found.as_slice(), wanted.as_slice(), "{what} duplicate");
                    assert_eq!(halted, GenerationStep::Limit, "{what} duplicate");
                }
            });
            // The end of text that the file names may carry one of the names: it is
            // held once, alone or with another name.
            let bytes = named_file(model, &[(end, NAMES[0])]);
            run::weights(&bytes, |weights| {
                assert_eq!(weights.stops().as_slice(), [end], "{what} named end");
            });
            let bytes = named_file(model, &[(end, NAMES[0]), (spare[0], NAMES[1])]);
            run::weights(&bytes, |weights| {
                let mut expected = vec![spare[0], end];
                expected.sort_unstable();
                assert_eq!(weights.stops().as_slice(), expected.as_slice(), "{what} named end");
            });
            let mut directory = file::directory(model);
            directory.pairs.retain(|(key, _)| key != file::END);
            let missing = file::written(model, &directory);
            assert_eq!(refusal(&missing), Some(ModelRefusal::MissingKey(file::END)), "{what}");
            directory.set(file::END, u32_value(vocabulary as u32));
            let invalid = file::written(model, &directory);
            assert_eq!(refusal(&invalid), Some(ModelRefusal::InvalidKey(file::END)), "{what}");
            // The list of tokens is asked of the directory itself: absent, or not a
            // list of texts.
            let stops = |directory: &_| {
                opened(&file::written(model, directory), true, |gguf| StopTokens::read(gguf).err())
            };
            let mut directory = file::directory(model);
            assert_eq!(stops(&directory), None, "{what}");
            directory.set(file::TOKENS, u32_value(vocabulary as u32));
            let invalid = Some(ModelRefusal::InvalidKey(file::TOKENS));
            assert_eq!(stops(&directory), invalid, "{what}");
            directory.pairs.retain(|(key, _)| key != file::TOKENS);
            let missing = Some(ModelRefusal::MissingKey(file::TOKENS));
            assert_eq!(stops(&directory), missing, "{what}");
            // Et un token d'arrêt présent dans le prompt n'arrête rien
            let request = GreedyRequest { prompt: &text, stops: &text, limit: wanted.len() };
            let (found, stop) = generated(weights, record, trained, &request);
            assert_eq!(found.as_slice(), wanted.as_slice(), "{what}");
            assert_eq!(stop, GenerationStep::Limit, "{what}");
        });
    }
}

#[test]
fn bdd_h27_cancel() {
    for (model, label, record) in RECORDS {
        let text = tokens(record, "text");
        let wanted = tokens(record, "generated");
        let what = format!("{model} {label}");
        run::weights(&file::file(model), |weights| {
            let trained = weights.configuration().shape().trained_context();
            let stops = weights.stops();
            let request =
                GreedyRequest { prompt: &text, stops: stops.as_slice(), limit: wanted.len() };
            // Étant donné une annulation avant le premier token, au milieu du prompt
            // ou pendant le décodage
            let fresh = generated(weights, record, trained, &request);
            assert_eq!(fresh.0.as_slice(), wanted.as_slice(), "{what}");
            assert_eq!(fresh.1, GenerationStep::Limit, "{what}");
            // One set of rows serves every restart.
            let mut rows = Rows::new(weights, trained);
            let per_token = sites(weights).len() - 1;
            let (activation, group) = rule(label);
            let near = Near::of(record);
            for at in 0..text.len() {
                let mut asked = 0usize;
                let mut counted = Counted { calls: 0, inner: Direct };
                let session = HybridSession::new(
                    weights.configuration(),
                    activation,
                    trained,
                    &mut rows.session,
                )
                .unwrap();
                let result = HybridGreedy::new_interruptible(
                    weights,
                    session,
                    &request,
                    &mut rows.state,
                    &mut rows.working,
                    &mut counted,
                    || {
                        asked += 1;
                        asked - 1 == at
                    },
                );
                let error = result.err();
                // Quand je relance le même texte dans les mêmes rangées
                let again = generate_in(weights, record, &mut rows, &request, usize::MAX);
                // Alors l'arrêt est « annulé », sans token de plus
                assert_eq!(error, Some(Error::Cancelled), "{what} at {at}");
                assert_eq!(asked, at + 1, "{what} at {at}");
                assert_eq!(counted.calls, at * per_token, "{what} at {at}");
                // Et la nouvelle génération donne les mêmes mots qu'une session neuve
                assert_eq!(again, fresh, "{what} at {at}");
            }
            for at in 0..wanted.len() {
                {
                    let Rows { session, state, working, scores } = &mut rows;
                    let mut judge = Judge::new(&near, weights, group, Direct).watching(usize::MAX);
                    let session =
                        HybridSession::new(weights.configuration(), activation, trained, session)
                            .unwrap();
                    let mut greedy = HybridGreedy::new_with(
                        weights, session, &request, state, working, &mut judge,
                    )
                    .unwrap();
                    for (j, &token) in wanted.iter().enumerate().take(at) {
                        let step = greedy.step_with(working, scores, &mut judge);
                        assert_eq!(step, Ok(GenerationStep::Token(token)), "{what} at {at} j {j}");
                    }
                    let cancel = greedy.step_interruptible(working, scores, &mut judge, || true);
                    assert_eq!(cancel, Err(Error::Cancelled), "{what} at {at}");
                    assert_eq!(greedy.session().tokens(), text.len() + at, "{what} at {at}");
                    let again = greedy.step(working, scores);
                    assert_eq!(again, Err(Error::Cancelled), "{what} at {at}");
                }
                let again = generate_in(weights, record, &mut rows, &request, usize::MAX);
                assert_eq!(again, fresh, "{what} at {at}");
            }
            // A spent quota is said before the cancel is asked.
            let request0 = GreedyRequest { prompt: &text, stops: stops.as_slice(), limit: 0 };
            {
                let Rows { session, state, working, scores } = &mut rows;
                let session =
                    HybridSession::new(weights.configuration(), activation, trained, session)
                        .unwrap();
                let mut greedy =
                    HybridGreedy::new(weights, session, &request0, state, working).unwrap();
                let step =
                    greedy.step_interruptible(working, scores, &mut Direct, || panic!("not asked"));
                assert_eq!(step, Ok(GenerationStep::Limit), "{what}");
            }
        });
    }
}

#[test]
fn bdd_h31_same_words_any_context() {
    for (model, label, record) in RECORDS {
        let text = tokens(record, "text");
        let what = format!("{model} {label}");
        let (activation, _) = rule(label);
        run::weights(&file::file(model), |weights| {
            let configuration = weights.configuration();
            let trained = configuration.shape().trained_context();
            let key_len = configuration.attention().key_len();
            // Étant donné un texte qui tient dans le plus petit contexte proposé
            let contexts = [text.len(), text.len() + 1, 2 * text.len(), trained];
            assert!(contexts.windows(2).all(|pair| pair[0] < pair[1]), "{what}");
            let mut snapshots = Vec::new();
            // Quand il avance dans une session de chaque contexte proposé
            for &context in &contexts {
                let mut rows = vec![0.0; configuration.session_len(context).unwrap()];
                let mut session =
                    HybridSession::new(configuration, activation, context, &mut rows).unwrap();
                let mut state = vec![0.0; configuration.shape().embedding()];
                let mut working = vec![0.0; configuration.working_len(context).unwrap()];
                let mut scores = vec![0.0; configuration.shape().vocabulary()];
                let mut seen = Vec::with_capacity(text.len());
                for &token in &text {
                    weights.advance(token, &mut session, &mut state, &mut working).unwrap();
                    weights.write_scores(activation, &state, &mut working, &mut scores).unwrap();
                    seen.push([bits(&state), bits(&scores)].concat());
                }
                let mut memories = Vec::with_capacity(configuration.shape().blocks());
                for block in 0..configuration.shape().blocks() {
                    let kind = configuration.block_kind(block).unwrap();
                    let memory = session.memory(block).unwrap();
                    memories.push(kept_memory(memory, kind, context, text.len(), key_len));
                }
                snapshots.push((seen, memories));
            }
            // Alors les scores et les états utiles sont identiques au bit d'un contexte à
            // l'autre
            let first = &snapshots[0];
            for (index, snapshot) in snapshots.iter().enumerate().skip(1) {
                assert_eq!(snapshot, first, "{what} context {}", contexts[index]);
            }
        });
    }
}
