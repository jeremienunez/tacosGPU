//! Full score rows for S12. See docs/LOGITS.md for results and reproduction.
//! - weights reads the independent directory and unpacks a row of weights.
//! - oracle evaluates the two sequences layer by layer with std arithmetic.
//! - comparison checks every score, including scores far from the top.
//! - reference reads the pinned GGUF, S12 sequences and llama.cpp records.
//! - report checks golden scores and measures differences from llama.cpp.
#[path = "support/logits/comparison.rs"]
mod comparison;
#[path = "support/logits/oracle.rs"]
mod oracle;
#[path = "support/logits/reference.rs"]
mod reference;
#[path = "support/logits/report.rs"]
mod report;
#[path = "support/logits/weights.rs"]
mod weights;

use comparison::{compare, Errors, Problem};
use reference::{Case, VOCABULARY};
use tacosgpu_core::{Gguf, GgufLimits, KvCache, ModelWeights};

#[test]
fn bdd_s14_score_errors() {
    let check = |a: &[f32], b: &[f32]| compare(a, b, 0, &mut Errors::default());
    let row = [9., 7., 1., 0.];
    for wrong in [&[][..], &[1.], &row[..3], &[1.; 5]] {
        assert_eq!(check(&row, wrong), Err(Problem::Shape));
    }
    assert_eq!(check(&[], &[]), Err(Problem::Shape));
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let changed = [9., 7., 1., bad];
        assert_eq!(check(&changed, &row), Err(Problem::NonFinite(3)));
        assert_eq!(check(&row, &changed), Err(Problem::NonFinite(3)));
    }
    assert_eq!(check(&[7., 9., 1., 0.], &row), Err(Problem::Winner));
    // The absolute limit protects the low end, the relative limit applies
    // independently to scores of magnitude at least one.
    assert_eq!(check(&[9., 7., 1., 0.000021], &row), Err(Problem::Score(3)));
    assert_eq!(check(&[9., 7., 1.000017, 0.], &row), Err(Problem::Score(2)));
    let mut errors = Errors::default();
    let result = compare(&[9., 7., 1.00001, 0.000019], &row, 7, &mut errors).unwrap();
    assert!(!result.close);
    assert_eq!((errors.count, errors.zero_references, errors.worst), (4, 1, (7, 3)));
    let close = check(&[0., 0.000001], &[0.000001, 0.]).unwrap();
    assert!(close.close);
    assert_eq!((close.oracle, close.engine), ([0, 1], 1));
    assert_eq!(check(&[-0., 0., -1.], &[0., -0., -1.]).unwrap().engine, 0);
    // A close lead never excuses an excessive error elsewhere.
    assert_eq!(check(&[1., 1., -2.], &[1., 1., -3.]), Err(Problem::Score(2)));

    // Neither of the two largest differences from llama.cpp was sampled.
    // Moving just one losing score there must fail the full-row comparison.
    let mut baseline = vec![-3.; VOCABULARY];
    baseline[17] = 4.;
    for id in [76125, 110768, VOCABULARY - 1] {
        let mut changed = baseline.clone();
        changed[id] += 0.00003;
        assert_eq!(check(&changed, &baseline), Err(Problem::Score(id)));
    }
}

#[test]
fn pinned_inputs_and_golden_rows_are_aligned() {
    for name in ["even-numbers", "chat-with-system"] {
        let case = Case::load(name);
        let rows = report::golden_rows(&case);
        for (i, &id) in case.decisions.iter().enumerate() {
            assert_eq!(rows[case.first_choice + i][3].parse::<usize>().unwrap(), id);
        }
    }
}

fn replay(model: &ModelWeights<'_, '_>, tables: &weights::Tables<'_>, case: Case) {
    let config = model.configuration();
    let mut storage = vec![0.; config.cache_len(34).unwrap()];
    let mut cache = KvCache::new(&config, &mut storage).unwrap();
    let mut state = vec![0.; config.shape().embedding];
    let mut work = vec![0.; config.block_working_len(34).unwrap()];
    let mut scores = vec![0.; VOCABULARY];
    let mut errors = Errors::default();
    let mut llama = report::Llama::default();
    let mut closest = (f64::INFINITY, 0);
    let mut close = Vec::new();
    let mut different = Vec::new();
    let mut choices = Vec::new();
    let golden = report::golden_rows(&case);
    let full = case.full_reference();

    let rows = oracle::scores(tables, &case.ids);
    assert_eq!(rows.len(), case.ids.len());
    for (i, expected) in rows.iter().enumerate() {
        model.advance(case.ids[i], &mut cache, &mut state, &mut work).unwrap();
        assert_eq!(cache.tokens(), i + 1);
        scores.fill(f32::NAN);
        model.write_scores(&state, &mut work, &mut scores).unwrap();
        let choice = compare(&scores, expected, i, &mut errors).unwrap_or_else(|e| {
            if let Problem::Score(id) | Problem::NonFinite(id) = e {
                panic!(
                    "{} position {i} ID {id} engine {} oracle {}",
                    case.name, scores[id], expected[id]
                );
            }
            panic!("{} position {i} {e:?}", case.name)
        });
        report::check_golden(&golden[i], &choice, expected);
        if choice.lead < closest.0 {
            closest = (choice.lead, i);
        }
        if choice.close {
            close.push(i);
        }
        if choice.oracle[0] != choice.engine {
            different.push(i);
        }
        if (case.first_choice..case.first_choice + case.decisions.len()).contains(&i) {
            assert_eq!(choice.engine, choice.oracle[0]);
            choices.push(choice.engine);
        }
        llama.measure(i, &case.samples[i], full.as_deref(), &scores, expected);
    }
    assert_eq!(choices, case.decisions);
    assert_eq!(errors.count, case.ids.len() * VOCABULARY);
    println!(
        "{} choices={choices:?} closest={closest:?} near_ties={close:?} different={different:?}",
        case.name
    );
    errors.report("engine vs scalar F32");
    llama.report(case.ids.len());
}

#[ignore = "requires TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_s13_full_logits() {
    println!();
    let file = reference::model();
    let tables = weights::Tables::new(&file);
    let mut index = [0; 512];
    let directory = Gguf::parse(&file, &GgufLimits::default(), &mut index).unwrap();
    let model = ModelWeights::read(&directory).unwrap();
    assert_eq!(model.configuration().shape().vocabulary, VOCABULARY);
    for name in ["even-numbers", "chat-with-system"] {
        replay(&model, &tables, Case::load(name));
    }
}
