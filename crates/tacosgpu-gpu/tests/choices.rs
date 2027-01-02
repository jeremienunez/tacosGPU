//! The same choices give the same plan, and another one changes only what it says.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use pinned_models::{card, choices, with, INT8};
use plan_record::DENSE;
use std::collections::BTreeMap;
use tacosgpu_core::{Activation, KvStorage};
use tacosgpu_gpu::{
    Buffer, Call, Choices, Entry, Feature, Home, LanguageFeature, Limit, Offer, Part, Plan,
    Setting, Touched,
};

/// The other values that a test gives to a setting.
fn others(setting: Setting, base: &Choices, declared: u64) -> Vec<Choices> {
    let but = |change: &dyn Fn(&mut Choices)| {
        let mut other = base.clone();
        change(&mut other);
        other
    };
    match setting.name {
        "context" => [1, base.context / 2 + 1, declared]
            .map(|context| but(&|other| other.context = context))
            .into(),
        // With the last one the turns are the largest buffer of a hybrid.
        "steps" => {
            [1, base.steps + 1, 1 << 22].map(|steps| but(&|other| other.steps = steps)).into()
        }
        // One token, two, and a whole submission.
        "batch" => [1, 2, base.steps].map(|batch| but(&|other| other.batch = Some(batch))).into(),
        "activation" => vec![but(&|other| other.activation = Activation::Float)],
        "activation-group" => {
            [16, 64].map(|group| but(&|other| other.activation = Activation::Int8 { group })).into()
        }
        "kv-format" => [KvStorage::F16, KvStorage::H4]
            .map(|format| but(&|other| other.kv_format = format))
            .into(),
        "kv-home" => vec![but(&|other| other.kv_home = Home::Processor)],
        "placement" => vec![but(&|other| other.homes.fill(Home::Processor))],
        "gpu-budget-bytes" => vec![but(&|other| other.budget = Some(u64::MAX))],
        "lanes" => [4, 8].map(|lanes| but(&|other| other.lanes = lanes)).into(),
        "separate" => vec![but(&|other| other.separate = !base.separate)],
        "timed" => vec![but(&|other| other.timed = !base.timed)],
        name => panic!("{name} has no other value here"),
    }
}

/// The parts that two plans do not share.
fn differences(one: &Plan, other: &Plan) -> Vec<Touched> {
    let serving = |plan: &Plan, part: Part| -> Vec<Buffer> {
        plan.buffers().iter().filter(|buffer| buffer.part == part).cloned().collect()
    };
    let differs = |touched: &Touched| match *touched {
        Touched::Buffers(part) => serving(one, part) != serving(other, part),
        Touched::Pipelines => one.pipelines() != other.pipelines(),
        Touched::Work => one.work() != other.work(),
        Touched::Places => one.places() != other.places(),
        Touched::Limits => one.limits() != other.limits(),
        Touched::Features => one.features() != other.features(),
    };
    Setting::EVERYTHING.into_iter().filter(differs).collect()
}

/// Each choice of a caller has its setting, under the name that the caller writes. A field
/// that is added does not compile here until this list says its name.
#[test]
fn every_choice_is_named_by_a_setting() {
    let Choices {
        context: _,
        steps: _,
        batch: _,
        activation: _,
        kv_format: _,
        kv_home: _,
        homes: _,
        budget: _,
        lanes: _,
        separate: _,
        timed: _,
    } = with("a", |model| choices(model, 1));
    let names = [
        "context",
        "steps",
        "batch",
        "activation",
        "activation-group",
        "kv-format",
        "kv-home",
        "placement",
        "gpu-budget-bytes",
        "lanes",
        "separate",
        "timed",
    ];
    assert_eq!(Setting::ALL.map(|setting| setting.name), names);
}

/// A binary table reads the form that the row before it was brought to: planes of bits, or sums.
#[test]
fn a_binary_table_takes_its_row_in_its_form() {
    let forms = [(INT8, "pack", "product"), (Activation::Float, "sums", "product_of_sums")];
    for (activation, form, table) in forms {
        with("1.7b", |model| {
            let choices = Choices { activation, ..choices(model, 1) };
            let plan = Plan::new(model, &choices, &card()).unwrap();
            let entry = |call: &Call| plan.pipelines()[call.pipeline].entry;
            let calls: Vec<_> = plan.token(|_| 1, true).iter().map(entry).collect();
            let binary =
                |entry: &Entry, name| (entry.shader.file, entry.name) == ("binary/product", name);
            let tables = calls.iter().filter(|entry| entry.shader.file == "binary/product").count();
            let taken = |pair: &&[Entry]| pair[0].name == form && binary(&pair[1], table);
            assert_eq!(calls.windows(2).filter(taken).count(), tables, "{form}");
            assert_eq!(tables, 4 * model.blocks() + 1, "{form}");
        });
    }
}

#[test]
fn bdd_w129_plan_stable() {
    let bare = card();
    // A batch needs the product of packed bytes in the language of the shaders.
    let offer = Offer::new(|limit: Limit| bare.limit(limit), &[Feature::Timestamps])
        .with_language(&[LanguageFeature::PackedDotProduct]);
    // For each setting, the parts that one of its other values was seen to change.
    let mut seen: BTreeMap<&str, Vec<Touched>> = BTreeMap::new();
    for (name, context) in [("1.7b", 512), ("a", 32), ("9b", 512)] {
        for timed in [false, true] {
            with(name, |model| {
                let alone = Choices { timed, ..choices(model, context) };
                assert_eq!(alone.activation, INT8);
                // A batch longer than a submission is brought to it, so that the steps then move
                // it. The first family reads one token at a time.
                let longer = Choices { batch: Some(2 * alone.steps), ..alone.clone() };
                let longer = (name != DENSE).then_some(longer);
                for base in [Some(alone), longer].into_iter().flatten() {
                    let plan = Plan::new(model, &base, &offer).unwrap();
                    let again = Plan::new(model, &base.clone(), &offer.clone());
                    assert_eq!(again.as_ref(), Ok(&plan), "{name}");
                    for setting in Setting::ALL {
                        let found = seen.entry(setting.name).or_default();
                        for other in others(setting, &base, model.context()) {
                            let changed = other != base || setting == Setting::CONTEXT;
                            assert!(changed, "{}", setting.name);
                            match Plan::new(model, &other, &offer) {
                                Ok(other) => found.extend(differences(&plan, &other)),
                                // A value that no kernel takes is refused by the name of its
                                // setting.
                                Err(refusal) => {
                                    assert_eq!(
                                        refusal.setting(),
                                        Some(setting),
                                        "{name}: {refusal}"
                                    );
                                    let told = refusal.to_string();
                                    assert!(told.starts_with(setting.name), "{refusal}");
                                }
                            }
                        }
                    }
                }
            });
        }
    }
    // What a setting declares is what was seen to change: nothing else, and nothing too many.
    for setting in Setting::ALL {
        let found = &seen[setting.name];
        let declared = |touched: &Touched| setting.touches.contains(touched);
        let missing: Vec<_> = found.iter().filter(|touched| !declared(touched)).collect();
        assert!(missing.is_empty(), "{} also changes {missing:?}", setting.name);
        let idle: Vec<_> = setting.touches.iter().filter(|one| !found.contains(one)).collect();
        assert!(idle.is_empty(), "{} never changes {idle:?}", setting.name);
        // A buffer names the setting that its size follows: this one, when its part was seen to
        // change. Where the blocks are computed changes everything, and sizes nothing. What a
        // batch holds names the batch, though a shorter submission moves it too.
        for touched in Setting::EVERYTHING {
            let Touched::Buffers(part) = touched else { continue };
            let brought = setting == Setting::STEPS && part.setting() == Some(Setting::BATCH);
            // A format adds rows of its own: each names what its size follows.
            let added = setting == Setting::KV_FORMAT;
            let sized = setting != Setting::PLACEMENT && !brought && !added;
            let follows = sized && found.contains(&touched);
            assert_eq!(part.setting() == Some(setting), follows, "{}, {part:?}", setting.name);
        }
    }
}
