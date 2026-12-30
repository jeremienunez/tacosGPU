//! Scenario h30 of features/hybrid.feature: the pinned hybrid files, read and computed by
//! the code that holds the small models.
//!
//! The files are out of Git, and so is what the reference runtime gave on them. The test
//! runs only when it is asked for (`--ignored`), and reads where they are, and every
//! setting, in the environment:
//!
//! | Variable | What it gives | Without it |
//! |---|---|---|
//! | `TACOSGPU_HYBRID_MODELS` | the directory of the pinned files | the test fails |
//! | `TACOSGPU_HYBRID_REFERENCE` | the directory of the `reference-<name>.tsv` files | the test fails |
//! | `TACOSGPU_HYBRID_FILES` | the files to hold, by name: `2b,4b` | all four |
//! | `TACOSGPU_HYBRID_TOKENS` | how many tokens of the reference are compared | 8 |
//! | `TACOSGPU_HYBRID_NEAR_TIE` | the lead, in log-probability, under which two candidates are near a tie | 0.05 |
//! | `TACOSGPU_HYBRID_WITNESS` | the directory of the recorded values of the 2B file | not compared; scenario h35 fails |
//! | `TACOSGPU_HYBRID_TEXTS` | a file of texts, one per line, token numbers between commas | no long measure |
//! | `TACOSGPU_HYBRID_POSITIONS` | the fewest positions for a verdict between the two rules | 1000 |
//! | `TACOSGPU_HYBRID_THREADS` | how many texts are computed at once | what the machine offers |
//!
//! A file that is absent is printed as ignored. A choice that is not the one of the
//! reference is classed by its lead: a near tie when the two choices are each other's
//! second candidate and both leads are under the setting, else a gap to explain, which
//! fails the test once every file has been held. Every step is printed with the two best
//! candidates of each side and their lead; the failure describes only the first gap of a
//! file and of a rule. The verdict between the two rules is a measure: nothing fails on it.
//!
//! Scenario h35 holds each block of the 2B file alone. The record gives `embed.bin`, the
//! state that enters the first block, and `layer<i>.bin`, the state that leaves block i,
//! for the tokens of `ids.i32.bin`. A block receives the recorded state at its entry,
//! not the one that the blocks before it computed, so a gap belongs to that block.
#[path = "support/hybrid_gap.rs"]
mod gap;
#[path = "support/hybrid_reference.rs"]
mod reference;
#[path = "support/hybrid_run.rs"]
mod run;

use gap::Stage;
use reference::{Class, Reference};
use run::file::small::ternary::bound;
use run::{Judge, Near, Rows, Trace};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use tacosgpu_core::{greedy_token, BlockKind, BySums, GenerationStep, GreedyRequest};
use tacosgpu_core::{HybridGreedy, HybridSession, HybridWeights};

const RULES: [&str; 2] = ["float", "int8/32"];
const MODELS: &str = "TACOSGPU_HYBRID_MODELS";
const REFERENCE: &str = "TACOSGPU_HYBRID_REFERENCE";
const FILES: &str = "TACOSGPU_HYBRID_FILES";
const TOKENS: &str = "TACOSGPU_HYBRID_TOKENS";
const FEW: usize = 8;
const NEAR_TIE_SETTING: &str = "TACOSGPU_HYBRID_NEAR_TIE";
const NEAR_TIE: f64 = 0.05;
const WITNESS: &str = "TACOSGPU_HYBRID_WITNESS";
const WITNESS_MODEL: &str = "2b";
const TEXTS: &str = "TACOSGPU_HYBRID_TEXTS";
const POSITIONS_SETTING: &str = "TACOSGPU_HYBRID_POSITIONS";
const POSITIONS: usize = 1000;
const THREADS: &str = "TACOSGPU_HYBRID_THREADS";
/// The thresholds of a verdict between two paths that are not meant to give the same
/// bits: the share of positions with the same first choice, and the mean divergence.
const AGREEMENT: f64 = 0.985;
const MEAN_DIVERGENCE: f64 = 0.002;
/// The share of the positions under the divergence that is printed beside the mean.
const SHARE: f64 = 0.99;
const FIRST_BLOCK: usize = 0;

/// One pinned file that is present, with what the reference runtime gave on it.
struct Held<'t> {
    name: &'t str,
    file: &'t str,
    oracle: &'t Reference,
    /// How many tokens of the reference are compared.
    count: usize,
    near_tie: f64,
}

impl Held<'_> {
    fn said(&self, label: &str, step: &str) -> String {
        format!("file {} ({}), rule {label}, step {step}", self.file, self.name)
    }
}

fn directory(variable: &str) -> PathBuf {
    match std::env::var(variable) {
        Ok(value) if !value.is_empty() => PathBuf::from(value),
        _ => panic!(
            "{variable} is not set: the test of the real files wants {MODELS}, the directory \
             of the pinned files, and {REFERENCE}, the directory of their reference-<name>.tsv"
        ),
    }
}

/// Take the tokens of the reference through every block under one rule, class each
/// choice against the reference, then hold a session to the same choices.
fn check_rule(
    weights: &HybridWeights<'_, '_>,
    held: &Held<'_>,
    label: &str,
    forced: &[u32],
    gaps: &mut Vec<String>,
) -> Trace {
    let (configuration, oracle, count) = (weights.configuration(), held.oracle, held.count);
    let vocabulary = configuration.shape().vocabulary();
    let (activation, group) = run::rule(label);
    let context = forced.len() + 1;
    let nothing = Near::default();
    let mut sums = vec![0.0; configuration.sums_len().unwrap()];
    let started = Instant::now();
    // Quand quelques tokens traversent tous ses blocs
    let trace = {
        let mut judge = Judge::new(&nothing, weights, group, BySums::new(&mut sums));
        run::walk_in(weights, activation, forced, forced.len(), context, &mut judge)
    };
    let seconds = started.elapsed().as_secs_f64();
    assert_eq!(trace.choices.len(), forced.len(), "{}", held.said(label, "walk"));
    // Alors le premier choix est celui de la référence CUDA, ou l'écart est classé par sa marge
    let (mut same, mut ties, mut others, mut largest) = (0, 0, 0, 0.0_f64);
    for (at, step) in oracle.steps.iter().enumerate().take(count) {
        let position = oracle.prompt.len() - 1 + at;
        let row = &trace.scores[position * vocabulary..(position + 1) * vocabulary];
        let [(first, lead), (second, behind)] = reference::two_best(row);
        let class = reference::class(row, step, held.near_tie);
        let own = format!("{first} before {second} by {:e}", f64::from(lead) - f64::from(behind));
        let wanted = format!("{} before {} by {:e}", step.best, step.second, step.margin());
        let word = match class {
            Class::Same => "same",
            Class::NearTie { .. } => "near tie",
            Class::ToExplain { .. } => "to explain",
        };
        println!(
            "step\t{}\t{label}\t{at}\tthe path {own}\tthe reference {wanted}\t{word}",
            held.name
        );
        match class {
            Class::Same => same += 1,
            Class::NearTie { .. } => ties += 1,
            Class::ToExplain { .. } => {
                if others == 0 {
                    let said = held.said(label, &at.to_string());
                    gaps.push(format!("{said}: the path chooses {own}, the reference {wanted}"));
                }
                others += 1;
            }
        }
        let own = reference::log_probabilities(row);
        for (token, wanted) in [(step.best, step.best_logprob), (step.second, step.second_logprob)]
        {
            largest = largest.max((own[token as usize] - wanted).abs());
        }
    }
    println!(
        "real\t{}\t{label}\t{count} tokens\tsame {same}\tnear ties {ties}\tto explain {others}\t\
         largest log-probability gap {largest:e}\t{seconds:.1}s",
        held.name
    );

    // A session gives what the walk gives, for as long as the text is the reference's.
    let stops = weights.stops();
    let mut rows = Rows::new(weights, context);
    let session =
        HybridSession::new(configuration, activation, context, &mut rows.session).unwrap();
    let request = GreedyRequest { prompt: &oracle.prompt, stops: stops.as_slice(), limit: count };
    let (state, working, scores) = (&mut rows.state, &mut rows.working, &mut rows.scores);
    let mut product = BySums::new(&mut sums);
    let mut greedy =
        HybridGreedy::new_with(weights, session, &request, state, working, &mut product).unwrap();
    for at in 0..count {
        let choice = trace.choices[oracle.prompt.len() - 1 + at];
        let wanted = if stops.as_slice().contains(&choice) {
            GenerationStep::Eos
        } else {
            GenerationStep::Token(choice)
        };
        let step = greedy.step_with(working, scores, &mut product);
        assert_eq!(step, Ok(wanted), "{}", held.said(label, &format!("{at} of the session")));
        if choice != oracle.tokens[at] {
            return trace;
        }
    }
    let step = greedy.step_with(working, scores, &mut product);
    assert_eq!(step, Ok(GenerationStep::Limit), "{}", held.said(label, "the end of the session"));
    trace
}

/// The recorded values of a file against the walk under each rule, stage by stage. They
/// were computed without any rounding of the activations, which is the `float` rule.
fn check_witness(
    directory: &Path,
    weights: &HybridWeights<'_, '_>,
    held: &Held<'_>,
    traces: &[Trace],
) {
    let (shape, oracle) = (weights.configuration().shape(), held.oracle);
    let (width, vocabulary, tokens) = (shape.embedding(), shape.vocabulary(), oracle.prompt.len());
    if reference::numbers(&directory.join("ids.i32.bin")) != oracle.prompt {
        println!("witness\t{}\tanother prompt", held.name);
        return;
    }
    let values = |name: &str| reference::floats(&directory.join(name));
    let (embed, last) = (values("embed.bin"), values("finalnorm.bin"));
    let logits = values("logits.bin");
    // The first block is always recorded; the blocks after it when the record holds them.
    let recorded: Vec<(usize, String, &str, Vec<f32>)> = (0..shape.blocks())
        .filter(|&block| block == FIRST_BLOCK || directory.join(layer_file(block)).exists())
        .map(|block| {
            let name = format!("block.{block}");
            (block, name, operator(weights, block), values(&layer_file(block)))
        })
        .collect();
    // The scores are recorded for the last positions of the prompt only.
    let rows = logits.len() / vocabulary;
    assert!(
        logits.len() % vocabulary == 0 && (1..=tokens).contains(&rows),
        "{}: {} recorded scores",
        held.said("float", "the recorded values"),
        logits.len()
    );
    for (label, trace) in RULES.iter().zip(traces) {
        let scores = &trace.scores[(tokens - rows) * vocabulary..tokens * vocabulary];
        let stage =
            |block, operator, width, wanted, found| Stage { block, operator, width, wanted, found };
        let mut stages =
            vec![stage("lookup", "lookup", width, &embed[..], &trace.lookup[..tokens * width])];
        for (block, name, operator, wanted) in &recorded {
            let found = &trace.blocks[*block][..tokens * width];
            stages.push(stage(name, operator, width, wanted, found));
        }
        stages.push(stage("last", "rms_norm", width, &last, &trace.last[..tokens * width]));
        stages.push(stage("scores", "output", vocabulary, &logits, scores));
        for stage in &stages {
            let measure = gap::measure(stage, f64::INFINITY);
            println!("witness\t{}\t{label}\t{}\t{measure:?}", held.name, stage.block);
        }
        let limit = bound("states", "scaled");
        let gap = gap::locate(&stages, limit);
        println!("witness\t{}\t{label}\tfirst gap over {limit:e}\t{gap:?}", held.name);
        if *label == RULES[0] {
            assert!(gap.is_none(), "{}: {gap:?}", held.said(label, "the recorded values"));
        }
    }
}

/// The name of the file that records the state after a block.
fn layer_file(block: usize) -> String {
    format!("layer{block}.bin")
}

/// What computes a block, as the comparison names it.
fn operator(weights: &HybridWeights<'_, '_>, block: usize) -> &'static str {
    match weights.configuration().block_kind(block).unwrap() {
        BlockKind::Recurrent => "recurrent",
        BlockKind::Attention => "attention",
    }
}

/// The two rules over the same positions of two walks: how many give the same first
/// choice, and the divergence of the `float` row from the `int8` row at each position.
fn between(float: &Trace, int8: &Trace, vocabulary: usize) -> (usize, Vec<f64>) {
    let same = float.choices.iter().zip(&int8.choices).filter(|(left, right)| left == right);
    let rows = float.scores.chunks_exact(vocabulary).zip(int8.scores.chunks_exact(vocabulary));
    let divergences = rows.map(|(left, right)| {
        let (left, right) =
            (reference::log_probabilities(left), reference::log_probabilities(right));
        reference::divergence(&left, &right)
    });
    (same.count(), divergences.collect())
}

/// The same measure over one text, the two rules side by side, each in a session of its
/// own: nothing is kept but the count and the divergences.
fn apart(weights: &HybridWeights<'_, '_>, text: &[u32]) -> (usize, Vec<f64>) {
    let configuration = weights.configuration();
    let ((float, _), (int8, _)) = (run::rule(RULES[0]), run::rule(RULES[1]));
    let context = text.len();
    let (mut left, mut right) = (Rows::new(weights, context), Rows::new(weights, context));
    let mut sums = vec![0.0; configuration.sums_len().unwrap()];
    let mut first = HybridSession::new(configuration, float, context, &mut left.session).unwrap();
    let mut second = HybridSession::new(configuration, int8, context, &mut right.session).unwrap();
    let (mut same, mut divergences) = (0, Vec::with_capacity(text.len()));
    for &token in text {
        let mut product = BySums::new(&mut sums);
        let (state, working, scores) = (&mut left.state, &mut left.working, &mut left.scores);
        weights.advance_with(token, &mut first, state, working, &mut product).unwrap();
        weights.write_scores_with(float, state, working, scores, &mut product).unwrap();
        let (state, working, scores) = (&mut right.state, &mut right.working, &mut right.scores);
        weights.advance_with(token, &mut second, state, working, &mut product).unwrap();
        weights.write_scores_with(int8, state, working, scores, &mut product).unwrap();
        same += usize::from(greedy_token(&left.scores) == greedy_token(&right.scores));
        let (float, int8) = (
            reference::log_probabilities(&left.scores),
            reference::log_probabilities(&right.scores),
        );
        divergences.push(reference::divergence(&float, &int8));
    }
    (same, divergences)
}

/// `apart` over several texts, `threads` of them at once.
fn spread(
    weights: &HybridWeights<'_, '_>,
    texts: &[Vec<u32>],
    threads: usize,
) -> (usize, Vec<f64>) {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, texts.len().max(1)) {
            scope.spawn(|| {
                while let Some(text) = texts.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let found = apart(weights, text);
                    done.lock().unwrap().push(found);
                }
            });
        }
    });
    let done = done.into_inner().unwrap();
    let same = done.iter().map(|(same, _)| same).sum();
    (same, done.into_iter().flat_map(|(_, divergences)| divergences).collect())
}

/// Print the measure between the two rules, and its verdict.
fn verdict(name: &str, what: &str, (same, divergences): (usize, Vec<f64>), wanted: usize) {
    let positions = divergences.len();
    let mean = divergences.iter().sum::<f64>() / positions.max(1) as f64;
    let (most, largest) = (
        reference::percentile(&divergences, SHARE),
        divergences.iter().copied().fold(0.0, f64::max),
    );
    let said = if positions < wanted {
        "not conclusive"
    } else if same as f64 >= AGREEMENT * positions as f64 && mean <= MEAN_DIVERGENCE {
        "within"
    } else {
        "over"
    };
    println!(
        "rules\t{name}\t{what}\tpositions {positions}\tsame {same}\tmean {mean:e}\t\
         p99 {most:e}\tmax {largest:e}\t{said}"
    );
}

#[ignore = "needs the pinned hybrid files: TACOSGPU_HYBRID_MODELS and TACOSGPU_HYBRID_REFERENCE"]
#[test]
fn bdd_h30_real_files() {
    let (models, references) = (directory(MODELS), directory(REFERENCE));
    let kept = std::env::var(FILES).ok();
    let witness = std::env::var_os(WITNESS).map(PathBuf::from);
    let texts = std::env::var_os(TEXTS).map(|path| reference::texts(Path::new(&path)));
    let near_tie = reference::setting(NEAR_TIE_SETTING, NEAR_TIE);
    let positions = reference::setting(POSITIONS_SETTING, POSITIONS);
    let offered = std::thread::available_parallelism().map_or(1, usize::from);
    let threads = reference::setting(THREADS, offered);
    let (mut held_files, mut ignored, mut gaps) = (0, 0, Vec::new());
    for (name, record) in run::file::record::PINNED {
        if kept.as_ref().is_some_and(|kept| !kept.split(',').any(|one| one.trim() == name)) {
            continue;
        }
        // Étant donné chaque fichier hybride figé présent sur la machine
        let line = &run::file::record::fields(record, "file")[0];
        let (file, size, digest) = (line[0], line[1].parse::<usize>().unwrap(), line[2]);
        let path = models.join(file);
        if !path.exists() {
            // Et un fichier absent est compté « ignoré », et le jalon hybride reste planifié
            ignored += 1;
            println!("ignored\t{name}\tthe file is absent");
            continue;
        }
        let bytes =
            std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(bytes.len(), size, "file {file} ({name}): its size is not the pinned one");
        let found = run::file::hexadecimal(&tacosgpu_core::sha256(&bytes));
        assert_eq!(found, digest, "file {file} ({name}): its SHA-256 is not the pinned one");
        let path = references.join(format!("reference-{name}.tsv"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let oracle =
            reference::parse(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(
            (oracle.file.as_str(), oracle.size, oracle.sha256.as_str()),
            (file, size, digest),
            "{}: the reference was taken on another file",
            path.display()
        );
        held_files += 1;
        let count = reference::setting(TOKENS, FEW).clamp(1, oracle.tokens.len());
        let held = Held { name, file, oracle: &oracle, count, near_tie };
        run::weights(&bytes, |weights| {
            // The tokens that end a generation are those that the reference runtime lists.
            assert_eq!(weights.stops().as_slice(), oracle.stops, "{}", held.said("any", "stops"));
            let forced = [&oracle.prompt[..], &oracle.tokens[..count - 1]].concat();
            let traces: Vec<Trace> = RULES
                .iter()
                .map(|label| check_rule(weights, &held, label, &forced, &mut gaps))
                .collect();
            let vocabulary = weights.configuration().shape().vocabulary();
            let measure = between(&traces[0], &traces[1], vocabulary);
            verdict(name, "the tokens of the reference", measure, positions);
            if let Some(directory) = witness.as_deref().filter(|_| name == WITNESS_MODEL) {
                check_witness(directory, weights, &held, &traces);
            }
            drop(traces);
            if let Some(texts) = &texts {
                let started = Instant::now();
                let measure = spread(weights, texts, threads);
                let what =
                    format!("{} texts in {:.0}s", texts.len(), started.elapsed().as_secs_f64());
                verdict(name, &what, measure, positions);
            }
        });
    }
    println!("files\theld {held_files}\tignored {ignored}");
    assert!(held_files > 0, "no pinned file is present in {}", models.display());
    assert!(gaps.is_empty(), "gaps to explain:\n{}", gaps.join("\n"));
}

/// Scenario h35: each block of the 2B file alone, on the state recorded at its entry.
#[ignore = "needs the pinned 2B file and the record of each of its blocks"]
#[test]
fn bdd_h35_real_blocks_alone() {
    let (models, directory) = (directory(MODELS), directory(WITNESS));
    // Étant donné le fichier 2B figé et l'état relevé par un autre programme à l'entrée et à la sortie de chacun de ses blocs
    let pinned = run::file::record::PINNED.iter().find(|(name, _)| *name == WITNESS_MODEL);
    let line = &run::file::record::fields(pinned.unwrap().1, "file")[0];
    let (file, size, digest) = (line[0], line[1].parse::<usize>().unwrap(), line[2]);
    let path = models.join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(bytes.len(), size, "file {file}: its size is not the pinned one");
    let found = run::file::hexadecimal(&tacosgpu_core::sha256(&bytes));
    assert_eq!(found, digest, "file {file}: its SHA-256 is not the pinned one");
    run::weights(&bytes, |weights| {
        let configuration = weights.configuration();
        let (width, blocks) = (configuration.shape().embedding(), configuration.shape().blocks());
        let values = |name: &str| reference::floats(&directory.join(name));
        let tokens = reference::numbers(&directory.join("ids.i32.bin")).len();
        let mut entry = values("embed.bin");
        assert!(tokens > 0 && entry.len() == tokens * width, "{} values at the entry", entry.len());
        let limit = bound("states", "scaled");
        let nothing = Near::default();
        let mut sums = vec![0.0; configuration.sums_len().unwrap()];
        let (mut attention, mut recurrent) = (0, 0);
        for block in 0..blocks {
            // Et un relevé où manque un bloc fait échouer la comparaison au lieu de la réduire
            let wanted = values(&layer_file(block));
            let (name, operator) = (format!("block.{block}"), operator(weights, block));
            for label in RULES {
                let (activation, group) = run::rule(label);
                let mut judge = Judge::new(&nothing, weights, group, BySums::new(&mut sums));
                // Quand chaque bloc reçoit seul, token par token, l'état relevé à son entrée
                let found =
                    run::block_alone(weights, activation, block, &entry, tokens, &mut judge);
                let stage = Stage { block: &name, operator, width, wanted: &wanted, found: &found };
                let measure = gap::measure(&stage, f64::INFINITY);
                println!("alone\t{WITNESS_MODEL}\t{label}\t{name}\t{operator}\t{measure:?}");
                if label == RULES[0] {
                    // Alors l'état qu'il rend est celui du relevé dans la tolérance des états, bloc d'attention comme bloc récurrent
                    let gap = gap::locate(std::slice::from_ref(&stage), limit);
                    assert!(gap.is_none(), "file {file}, {name} ({operator}) alone: {gap:?}");
                }
            }
            match configuration.block_kind(block).unwrap() {
                BlockKind::Attention => attention += 1,
                BlockKind::Recurrent => recurrent += 1,
            }
            entry = wanted;
        }
        println!("alone\t{WITNESS_MODEL}\tblocks {blocks}\tattention {attention}\trecurrent {recurrent}\tbound {limit:e}");
        assert!(
            attention > 0 && recurrent > 0,
            "{attention} blocks of attention, {recurrent} recurrent"
        );
    });
}
