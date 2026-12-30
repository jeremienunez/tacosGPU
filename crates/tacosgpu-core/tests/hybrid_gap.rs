//! Scenario h29 of features/hybrid.feature: locating the first gap between a record of
//! states and a path.
//!
//! The tool is tests/support/hybrid_gap.rs. This file holds it on the small models; the
//! test of the real model files, tests/hybrid_real.rs, reads its gaps with it.
#[path = "support/hybrid_gap.rs"]
mod gap;
#[path = "support/hybrid_run.rs"]
mod run;

use gap::{Fault, Gap, Stage};
use run::file::small::ternary::bound;
use run::parts::state;
use run::{tokens, Judge, Near, Trace, RECORDS};
use tacosgpu_core::{BlockKind, Direct, HybridWeights};

const FAR: f64 = 100.0;
const HALF: f64 = 0.5;
const TWICE: f64 = 2.0;
const RULE: &str = "h29";
const SYNTHETIC: &str = "synthetic";
const SYNTHETIC_WANTED: [f32; 2] = [1.0, 0.0];
const SYNTHETIC_ODD: [f32; 3] = [1.0, 0.0, 0.0];

#[derive(Clone)]
struct OwnedStage {
    block: String,
    operator: &'static str,
    width: usize,
    wanted: Vec<f32>,
    found: Vec<f32>,
}

fn scale_of(wanted: &[f32]) -> f64 {
    let largest = wanted.iter().fold(0.0_f64, |all, value| all.max(f64::from(value.abs())));
    if largest > 0.0 && largest.is_finite() {
        largest
    } else {
        1.0
    }
}

fn owned_stage(
    record: &str,
    block: String,
    operator: &'static str,
    width: usize,
    found: &[f32],
) -> OwnedStage {
    let wanted = state(record, &block);
    let found = found[..wanted.len()].to_vec();
    OwnedStage { block, operator, width, wanted, found }
}

fn owned_rows(weights: &HybridWeights<'_, '_>, trace: &Trace, record: &str) -> Vec<OwnedStage> {
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let mut rows = Vec::new();
    rows.push(owned_stage(record, "lookup".into(), "lookup", shape.embedding(), &trace.lookup));
    for (block, states) in trace.blocks.iter().enumerate() {
        let operator = match configuration.block_kind(block).unwrap() {
            BlockKind::Recurrent => "recurrent",
            BlockKind::Attention => "attention",
        };
        rows.push(owned_stage(
            record,
            format!("block.{block}"),
            operator,
            shape.embedding(),
            states,
        ));
    }
    rows.push(owned_stage(record, "last".into(), "rms_norm", shape.embedding(), &trace.last));
    rows.push(owned_stage(record, "scores".into(), "output", shape.vocabulary(), &trace.scores));
    rows
}

fn borrowed<'a>(rows: &'a [OwnedStage]) -> Vec<Stage<'a>> {
    rows.iter()
        .map(|row| Stage {
            block: &row.block,
            operator: row.operator,
            width: row.width,
            wanted: &row.wanted,
            found: &row.found,
        })
        .collect()
}

fn expect_apart(
    what: &str,
    case: &str,
    stages: &[Stage<'_>],
    limit: f64,
    (stage, block, operator): (usize, &str, &str),
    (position, index): (usize, usize),
) {
    match gap::locate(stages, limit) {
        Some(Gap { stage: at, block: got_block, operator: got_operator, fault }) => {
            assert_eq!(
                (at, got_block.as_str(), got_operator.as_str()),
                (stage, block, operator),
                "model {what} rule {RULE} {case}: stage, block and operator"
            );
            match fault {
                Fault::Apart { position: got_position, index: got_index, gap } => {
                    assert_eq!(
                        (got_position, got_index),
                        (position, index),
                        "model {what} rule {RULE} {case}: position and index"
                    );
                    assert!(
                        gap > limit,
                        "model {what} rule {RULE} {case}: gap {gap:e} over {limit:e}"
                    );
                }
                other => panic!("model {what} rule {RULE} {case}: not Apart: {other:?}"),
            }
        }
        other => panic!("model {what} rule {RULE} {case}: no gap: {other:?}"),
    }
}

fn expect_not_finite(
    what: &str,
    case: &str,
    stages: &[Stage<'_>],
    limit: f64,
    (stage, block, operator): (usize, &str, &str),
    (position, index): (usize, usize),
) {
    match gap::locate(stages, limit) {
        Some(Gap { stage: at, block: got_block, operator: got_operator, fault }) => {
            assert_eq!(
                (at, got_block.as_str(), got_operator.as_str()),
                (stage, block, operator),
                "model {what} rule {RULE} {case}: stage, block and operator"
            );
            match fault {
                Fault::NotFinite { position: got_position, index: got_index } => {
                    assert_eq!(
                        (got_position, got_index),
                        (position, index),
                        "model {what} rule {RULE} {case}: position and index"
                    );
                }
                other => panic!("model {what} rule {RULE} {case}: not NotFinite: {other:?}"),
            }
        }
        other => panic!("model {what} rule {RULE} {case}: no gap: {other:?}"),
    }
}

fn expect_length(
    what: &str,
    case: &str,
    stages: &[Stage<'_>],
    limit: f64,
    (stage, block, operator): (usize, &str, &str),
    (wanted, found): (usize, usize),
) {
    match gap::locate(stages, limit) {
        Some(Gap { stage: at, block: got_block, operator: got_operator, fault }) => {
            assert_eq!(
                (at, got_block.as_str(), got_operator.as_str()),
                (stage, block, operator),
                "model {what} rule {RULE} {case}: stage, block and operator"
            );
            match fault {
                Fault::Length { wanted: got_wanted, found: got_found } => {
                    assert_eq!(
                        (got_wanted, got_found),
                        (wanted, found),
                        "model {what} rule {RULE} {case}: lengths"
                    );
                }
                other => panic!("model {what} rule {RULE} {case}: not Length: {other:?}"),
            }
        }
        other => panic!("model {what} rule {RULE} {case}: no gap: {other:?}"),
    }
}

#[test]
fn bdd_h29_gap_located() {
    let limit = bound("states", "scaled");
    for (model, label, record) in RECORDS {
        let bytes = run::file::file(model);
        let (activation, group) = run::rule(label);
        let (text, near) = (tokens(record, "text"), Near::of(record));
        let all = [text.clone(), tokens(record, "generated")].concat();
        run::weights(&bytes, |weights| {
            let configuration = weights.configuration();
            let mut judge = Judge::new(&near, weights, group, Direct);
            let trace = run::walk(weights, activation, &all, text.len(), &mut judge);
            let what = format!("{model} {label}");
            let blocks = configuration.shape().blocks();
            // Étant donné des relevés par bloc et une suite d'états faussée à un seul endroit
            let owned = owned_rows(weights, &trace, record);
            let clean = borrowed(&owned);
            let choices = [0, 1 + blocks / 2, owned.len() - 1];
            let block_stage = choices[1];
            let block_width = owned[block_stage].width;
            let block_tokens = owned[block_stage].wanted.len() / block_width;
            let block_name = owned[block_stage].block.clone();
            let block_operator = owned[block_stage].operator;
            // Quand l'outil de comparaison les parcourt
            assert_eq!(gap::locate(&clean, limit), None, "model {what} rule {RULE} clean: no gap");
            for (stage, row) in clean.iter().zip(&owned) {
                let expected = run::parts::gap(&row.found, &row.wanted);
                assert_eq!(
                    gap::measure(stage, limit),
                    Ok(expected),
                    "model {what} rule {RULE} clean {}: measure matches the gap",
                    row.block
                );
            }
            // Alors il nomme le premier bloc, l'opérateur et la position hors tolérance
            for &stage in &choices {
                let width = owned[stage].width;
                let token_count = owned[stage].wanted.len() / width;
                let positions = [0, token_count - 1];
                let indices = [0, width - 1];
                for &position in &positions {
                    for &index in &indices {
                        let mut changed = owned.clone();
                        let at = position * width + index;
                        let scale = scale_of(&changed[stage].wanted);
                        let shift = (FAR * limit * scale) as f32;
                        changed[stage].found[at] += shift;
                        let block = changed[stage].block.clone();
                        let operator = changed[stage].operator;
                        let seen = borrowed(&changed);
                        let case = format!("apart stage {stage} at ({position}, {index})");
                        expect_apart(
                            &what,
                            &case,
                            &seen,
                            limit,
                            (stage, &block, operator),
                            (position, index),
                        );
                    }
                }
            }

            // A real divergence reaches every later stage; the first faulty stage is named.
            let first_position = block_tokens - 1;
            let first_index = block_width - 1;
            let mut changed = owned.clone();
            let scale = scale_of(&changed[block_stage].wanted);
            let shift = (FAR * limit * scale) as f32;
            let first_at = first_position * block_width + first_index;
            changed[block_stage].found[first_at] += shift;
            for later in changed.iter_mut().skip(block_stage + 1) {
                let later_shift = (FAR * limit * scale_of(&later.wanted)) as f32;
                later.found[0] += later_shift;
            }
            let seen = borrowed(&changed);
            expect_apart(
                &what,
                "first fault wins over later stages",
                &seen,
                limit,
                (block_stage, &block_name, block_operator),
                (first_position, first_index),
            );

            // Two faults in one stage: the earlier token is named.
            assert!(
                block_tokens > 1,
                "model {what} rule {RULE} two positions: record has a second token"
            );
            let later_position = block_tokens - 1;
            let early_index = block_width - 1;
            let mut changed = owned.clone();
            let scale = scale_of(&changed[block_stage].wanted);
            let shift = (FAR * limit * scale) as f32;
            changed[block_stage].found[early_index] += shift;
            changed[block_stage].found[later_position * block_width] += shift;
            let seen = borrowed(&changed);
            expect_apart(
                &what,
                "two positions: earlier token wins",
                &seen,
                limit,
                (block_stage, &block_name, block_operator),
                (0, early_index),
            );

            // Two faults in one token: the larger gap is named.
            assert!(
                block_width > 1,
                "model {what} rule {RULE} two indices: record has two values per token"
            );
            let token_position = block_tokens - 1;
            let small_index = 0;
            let large_index = block_width - 1;
            let mut changed = owned.clone();
            let scale = scale_of(&changed[block_stage].wanted);
            let small_shift = (FAR * limit * scale) as f32;
            let large_shift = (TWICE * FAR * limit * scale) as f32;
            let base = token_position * block_width;
            changed[block_stage].found[base + small_index] += small_shift;
            changed[block_stage].found[base + large_index] += large_shift;
            let seen = borrowed(&changed);
            expect_apart(
                &what,
                "two indices: larger gap wins",
                &seen,
                limit,
                (block_stage, &block_name, block_operator),
                (token_position, large_index),
            );

            // Et une longueur différente ou une valeur non finie est un écart
            let length_stage = 0;
            let wanted_len = owned[length_stage].wanted.len();
            let mut changed = owned.clone();
            let removed = changed[length_stage].found.pop();
            assert!(removed.is_some(), "model {what} rule {RULE} shorter row: a value to remove");
            let block = changed[length_stage].block.clone();
            let operator = changed[length_stage].operator;
            let seen = borrowed(&changed);
            expect_length(
                &what,
                "found one value shorter",
                &seen,
                limit,
                (length_stage, &block, operator),
                (wanted_len, wanted_len - 1),
            );

            let mut changed = owned.clone();
            let extra = changed[length_stage].found[0];
            changed[length_stage].found.push(extra);
            let block = changed[length_stage].block.clone();
            let operator = changed[length_stage].operator;
            let seen = borrowed(&changed);
            expect_length(
                &what,
                "found one value longer",
                &seen,
                limit,
                (length_stage, &block, operator),
                (wanted_len, wanted_len + 1),
            );

            let last_position = block_tokens - 1;
            let last_index = block_width - 1;
            let at = last_position * block_width + last_index;
            let mut changed = owned.clone();
            changed[block_stage].found[at] = f32::NAN;
            let seen = borrowed(&changed);
            expect_not_finite(
                &what,
                "NaN in found",
                &seen,
                limit,
                (block_stage, &block_name, block_operator),
                (last_position, last_index),
            );

            let mut changed = owned.clone();
            changed[block_stage].found[at] = f32::INFINITY;
            let seen = borrowed(&changed);
            expect_not_finite(
                &what,
                "infinity in found",
                &seen,
                limit,
                (block_stage, &block_name, block_operator),
                (last_position, last_index),
            );

            let mut changed = owned.clone();
            changed[block_stage].wanted[at] = f32::NAN;
            let seen = borrowed(&changed);
            expect_not_finite(
                &what,
                "NaN in wanted",
                &seen,
                limit,
                (block_stage, &block_name, block_operator),
                (last_position, last_index),
            );

            // Within one token, a non-finite value wins over a large gap.
            let mut changed = owned.clone();
            let scale = scale_of(&changed[block_stage].wanted);
            let shift = (FAR * limit * scale) as f32;
            let base = last_position * block_width;
            changed[block_stage].found[base] += shift;
            changed[block_stage].found[base + block_width - 1] = f32::NAN;
            let seen = borrowed(&changed);
            expect_not_finite(
                &what,
                "NaN later and a large gap earlier in one token",
                &seen,
                limit,
                (block_stage, &block_name, block_operator),
                (last_position, block_width - 1),
            );
        });
    }

    // The bound itself, on a small synthetic stage.
    let wanted = SYNTHETIC_WANTED;
    let odd = SYNTHETIC_ODD;
    let scale = scale_of(&wanted);
    let half_found = [wanted[0] + (HALF * limit * scale) as f32, wanted[1]];
    let half = Stage {
        block: SYNTHETIC,
        operator: "output",
        width: wanted.len(),
        wanted: &wanted,
        found: &half_found,
    };
    match gap::measure(&half, limit) {
        Ok(measured) => assert!(
            measured <= limit,
            "model {SYNTHETIC} rule {RULE} bound: gap {measured:e} over {limit:e}"
        ),
        Err(fault) => panic!("model {SYNTHETIC} rule {RULE} bound: half is a fault: {fault:?}"),
    }

    let twice_found = [wanted[0] + (TWICE * limit * scale) as f32, wanted[1]];
    let twice = Stage {
        block: SYNTHETIC,
        operator: "output",
        width: wanted.len(),
        wanted: &wanted,
        found: &twice_found,
    };
    match gap::measure(&twice, limit) {
        Err(Fault::Apart { position, index, gap }) => {
            assert_eq!(
                (position, index),
                (0, 0),
                "model {SYNTHETIC} rule {RULE} bound: twice the limit position"
            );
            assert!(gap > limit, "model {SYNTHETIC} rule {RULE} bound: gap {gap:e} over {limit:e}");
        }
        other => panic!("model {SYNTHETIC} rule {RULE} bound: twice is not Apart: {other:?}"),
    }

    let zero_width =
        Stage { block: SYNTHETIC, operator: "output", width: 0, wanted: &wanted, found: &wanted };
    assert_eq!(
        gap::measure(&zero_width, limit),
        Err(Fault::Length { wanted: wanted.len(), found: wanted.len() }),
        "model {SYNTHETIC} rule {RULE} bound: zero width is a length fault"
    );

    let nonmultiple = Stage {
        block: SYNTHETIC,
        operator: "output",
        width: wanted.len(),
        wanted: &odd,
        found: &odd,
    };
    assert_eq!(
        gap::measure(&nonmultiple, limit),
        Err(Fault::Length { wanted: odd.len(), found: odd.len() }),
        "model {SYNTHETIC} rule {RULE} bound: length not a multiple of width"
    );

    let empty: &[Stage<'_>] = &[];
    assert_eq!(
        gap::locate(empty, limit),
        None,
        "model {SYNTHETIC} rule {RULE} bound: empty list has no gap"
    );
}
