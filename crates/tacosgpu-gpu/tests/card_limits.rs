//! What a card grants, and what a plan asks of it: no more than it needs, refused by its name.
#[path = "support/other_files.rs"]
#[allow(dead_code)]
mod other_files;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use other_files::{with_dense, with_hybrid};
use pinned_models::hybrid::{A, B};
use pinned_models::{card, card_with, choices, models, with};
use plan_record::DENSE;
use tacosgpu_core::setting;
use tacosgpu_gpu::{
    Call, Choices, Constant, Feature, Held, Limit, Model, Offer, Plan, PlanRefusal, Setting,
};

/// The plan of a model for the whole context of its file.
fn whole(model: &dyn Model, offer: &Offer) -> Result<Plan, PlanRefusal> {
    Plan::new(model, &choices(model, model.context()), offer)
}

/// What a plan asks for this limit, when it asks for it.
fn asked(plan: &Plan, limit: Limit) -> Option<u64> {
    plan.limits().iter().find(|(other, _)| *other == limit).map(|one| one.1)
}

/// The names of the standard, and what it promises on every card: its table of limits, where a
/// shader is not compiled for the compatibility mode.
#[test]
fn a_card_is_asked_by_the_names_of_the_standard() {
    let limits = [
        (Limit::BufferSize, "maxBufferSize", 268_435_456),
        (Limit::BindingSize, "maxStorageBufferBindingSize", 134_217_728),
        (Limit::Bindings, "maxStorageBuffersPerShaderStage", 8),
        (Limit::GroupMemory, "maxComputeWorkgroupStorageSize", 16_384),
        (Limit::GroupLanes, "maxComputeInvocationsPerWorkgroup", 256),
        (Limit::LanesOnAxis, "maxComputeWorkgroupSizeX", 256),
        (Limit::GroupsOnAxis, "maxComputeWorkgroupsPerDimension", 65_535),
        (Limit::OffsetAlignment, "minStorageBufferOffsetAlignment", 256),
    ];
    assert_eq!(Limit::ALL.map(|limit| (limit, limit.name(), limit.guaranteed())), limits);
    let features = [Feature::Timestamps, Feature::Subgroups, Feature::ShortFloats];
    assert_eq!(features.map(Feature::name), ["timestamp-query", "subgroups", "shader-f16"]);
}

#[test]
fn bdd_w118_binding_limits() {
    // One token more makes the table of the tokens, the largest one, longer by its smallest
    // step: the signs of a row of 256 values.
    const TABLE: u64 = 512 * 64;
    for (lower, higher) in
        [(Limit::BufferSize, Limit::BindingSize), (Limit::BindingSize, Limit::BufferSize)]
    {
        let offer = card_with(&[(lower, Some(TABLE)), (higher, Some(2 * TABLE))]);
        let accepted = with_hybrid(A, &[("tokens", 512)], |model| whole(model, &offer));
        let accepted = accepted.unwrap_or_else(|refusal| panic!("{lower:?}: {refusal}"));
        assert_eq!(asked(&accepted, lower), Some(TABLE));
        let refused = with_hybrid(A, &[("tokens", 513)], |model| whole(model, &offer));
        let by = "token_embd.weight:signs".to_owned();
        let (needed, offered) = (TABLE + 64, Some(TABLE));
        let wanted = PlanRefusal::Limit { limit: lower, by, setting: None, needed, offered };
        assert_eq!(refused, Err(wanted.clone()));
        let text = wanted.to_string();
        assert!(text.contains("token_embd.weight") && text.contains(lower.name()), "{text}");
    }
    // The same on the pinned files, whatever the other limit is.
    for name in models() {
        with(name, |model| {
            let largest =
                whole(model, &card()).unwrap().buffers().iter().map(|one| one.bytes).max();
            let largest = largest.unwrap();
            let offer = |lower, bytes| {
                // At this context no piece of the keys and values is larger than that table.
                let choices = choices(model, model.context().min(512));
                Plan::new(model, &choices, &card_with(&[(lower, Some(bytes))]))
            };
            for lower in [Limit::BufferSize, Limit::BindingSize] {
                let accepted = offer(lower, largest).unwrap_or_else(|no| panic!("{name}: {no}"));
                let places = accepted.places();
                let piece = places.bytes_of(places.most);
                assert!(piece <= largest, "{name}: a piece fits both limits");
                let refused = offer(lower, largest - 1).unwrap_err();
                let PlanRefusal::Limit { limit, needed, offered, .. } = refused else {
                    panic!("{name}: {refused}")
                };
                assert_eq!((limit, needed, offered), (lower, largest, Some(largest - 1)), "{name}");
            }
        });
    }
    // The binary tables are longer than what they hold: the card must take their padding too.
    let (used, bytes) = (72_036, 72_048);
    with_dense(&[("attention.head_count", 4), ("tokens", 2_001)], |model| {
        let offer = |bytes| card_with(&[(Limit::BufferSize, Some(bytes))]);
        let plan = |offered| Plan::new(model, &choices(model, 1), &offer(offered));
        let accepted = plan(bytes).unwrap_or_else(|refusal| panic!("{refusal}"));
        let table = accepted.buffers().iter().find(|one| one.name == "head").unwrap();
        assert_eq!((table.used, table.bytes), (used, bytes));
        let (limit, by) = (Limit::BufferSize, "token_embd.weight".to_owned());
        let (needed, offered) = (bytes, Some(bytes - 1));
        let wanted = PlanRefusal::Limit { limit, by, setting: None, needed, offered };
        assert_eq!(plan(bytes - 1), Err(wanted));
    });
    // A buffer that follows a setting is refused by the name of this setting, whichever limit
    // it passes, and a smaller value is accepted on the same card.
    let named = |model: &dyn Model, choices: &Choices, limit, setting: Setting, buffer: &str| {
        let offer = card_with(&[(limit, Some(1 << 20))]);
        let refused = Plan::new(model, choices, &offer).unwrap_err();
        assert!(matches!(refused, PlanRefusal::Limit { limit: low, .. } if low == limit));
        assert_eq!(refused.setting(), Some(setting), "{refused}");
        let start = format!("{}: {buffer} needs ", setting.name);
        assert!(refused.to_string().starts_with(&start), "{refused}");
        Plan::new(model, &pinned_models::choices(model, 1 << 10), &offer).expect("smaller values");
    };
    let (sizes, long) = ([Limit::BufferSize, Limit::BindingSize], [("context_length", 1 << 18)]);
    with_hybrid(B, &long, |model| {
        for limit in sizes {
            let whole = choices(model, model.context());
            named(model, &whole, limit, Setting::CONTEXT, "shares");
            let many = Choices { steps: 1 << 17, ..choices(model, 1) };
            named(model, &many, limit, Setting::STEPS, "turns");
        }
    });
    with_dense(&[long[0], ("attention.head_count", 4)], |model| {
        for limit in sizes {
            named(model, &choices(model, model.context()), limit, Setting::CONTEXT, "turns");
        }
        // No kernel is given what the host reads back: it passes no binding.
        let many = Choices { steps: 1 << 18, ..choices(model, 1) };
        named(model, &many, Limit::BufferSize, Setting::STEPS, "reader");
    });
    // More heads than one of them has values: the arena is the largest buffer, and a kernel is
    // given one of its rows, never the whole.
    let heads = [("attention.head_count", 64), ("attention.key_length", 4)];
    with_dense(&[long[0], heads[0], heads[1]], |model| {
        let whole = choices(model, model.context());
        named(model, &whole, Limit::BufferSize, Setting::CONTEXT, "arena");
        named(model, &whole, Limit::BindingSize, Setting::CONTEXT, "shares");
    });
}

#[test]
fn bdd_w119_group_memory() {
    const GRANTED: u64 = Limit::GroupMemory.guaranteed();
    for name in models() {
        with(name, |model| {
            let offered = setting("context").unwrap().offered.iter().copied();
            let contexts: Vec<u64> = offered.chain([model.context()]).collect();
            let fits = |&&context: &&u64| context <= model.context();
            let memories = |&context: &u64| {
                let plan = Plan::new(model, &choices(model, context), &card()).unwrap();
                let kernels = plan.pipelines().iter();
                kernels.map(|one| (one.name.clone(), one.memory)).collect::<Vec<_>>()
            };
            let every: Vec<_> = contexts.iter().filter(fits).map(memories).collect();
            // No kernel keeps a row of the text in the memory of its group.
            assert!(every.iter().all(|other| *other == every[0]), "{name}");
            let of = |kernel: &str| every[0].iter().find(|(name, _)| name == kernel).unwrap().1;
            assert!(of("attention") > 0, "{name}: the attention says its memory");
            if name != DENSE {
                let plan = whole(model, &card()).unwrap();
                let fold = plan.pipelines().iter().find(|one| one.name == "fold").unwrap();
                let (_, turned) = fold.constants.iter().find(|(name, _)| *name == "FOLD").unwrap();
                let Constant::Count(turned) = turned else { panic!("{turned:?}") };
                assert_eq!((of("fold"), of("unfold")), (turned * 4, turned * 4), "{name}");
            }
            // The kernel that needs the most is accepted at the limit, and named past it.
            let (kernel, most) = every[0].iter().fold(("", 0), |most, (name, memory)| {
                if *memory > most.1 {
                    (name, *memory)
                } else {
                    most
                }
            });
            assert!(most <= GRANTED, "{name}: every card grants {GRANTED}, {kernel} needs {most}");
            let granted = |bytes| card_with(&[(Limit::GroupMemory, Some(bytes))]);
            whole(model, &granted(most)).unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
            let wanted = PlanRefusal::Limit {
                limit: Limit::GroupMemory,
                by: kernel.to_owned(),
                setting: None,
                needed: most,
                offered: Some(most - 1),
            };
            assert_eq!(whole(model, &granted(most - 1)), Err(wanted), "{name}");
            // The rotation of the 9B takes all that every card grants.
            assert_eq!(name == "9b", most == GRANTED, "{name}");
        });
    }
}

#[test]
fn bdd_w120_required_limits() {
    for name in models() {
        with(name, |model| {
            let plan = whole(model, &card()).unwrap();
            let (kernels, calls) = (plan.pipelines(), || plan.work().calls());
            let most = |values: &mut dyn Iterator<Item = u64>| values.max().unwrap();
            let places = plan.places();
            let piece = places.bytes_of(places.most.min(places.whole));
            let held = |held: &Held| match *held {
                Held::Buffer(buffer) => plan.buffers()[buffer].bytes,
                Held::Zone { buffer, zone } => plan.buffers()[buffer].zones[zone].bytes,
                Held::Piece { .. } => piece,
            };
            let lanes = most(&mut kernels.iter().map(|one| one.lanes));
            // What its buffers, its kernels and its calls need, counted again here.
            let needed = [
                (
                    Limit::BufferSize,
                    most(&mut plan.buffers().iter().map(|one| one.bytes)).max(piece),
                ),
                (Limit::BindingSize, most(&mut calls().flat_map(|call| &call.held).map(held))),
                (Limit::Bindings, most(&mut kernels.iter().map(|one| one.slots.len() as u64))),
                (Limit::GroupMemory, most(&mut kernels.iter().map(|one| one.memory))),
                (Limit::GroupLanes, lanes),
                (Limit::LanesOnAxis, lanes),
                (Limit::GroupsOnAxis, most(&mut calls().flat_map(|one| one.groups).map(u64::from))),
            ];
            // And nothing more: no zone needs a card to say where it may start (W123).
            assert_eq!(plan.limits(), needed, "{name}");
            for &(limit, value) in plan.limits() {
                assert!(card().limit(limit).is_some_and(|offered| value <= offered), "{limit:?}");
            }
            // A card that offers just that gives the same buffers, kernels and calls.
            let exact = Offer::new(|limit| asked(&plan, limit), &[]);
            let same = whole(model, &exact).unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
            assert_eq!((same.buffers(), same.pipelines()), (plan.buffers(), plan.pipelines()));
            assert_eq!((same.work(), same.limits()), (plan.work(), plan.limits()), "{name}");
            for (limit, value) in needed {
                let less = match limit {
                    // The keys and values are cut in smaller pieces: the tables cannot be.
                    Limit::BufferSize | Limit::BindingSize => {
                        most(&mut plan.buffers().iter().map(|one| one.bytes)) - 1
                    }
                    // A long table is spread over two axes: the other kernels say what is too
                    // little.
                    Limit::GroupsOnAxis => {
                        let spread = |call: &&Call| {
                            name != DENSE && kernels[call.pipeline].entry.name == "product"
                        };
                        let fixed = calls().filter(|call| !spread(call));
                        most(&mut fixed.flat_map(|call| call.groups).map(u64::from)) - 1
                    }
                    _ => value - 1,
                };
                for offered in [Some(less), None] {
                    let refused = whole(model, &card_with(&[(limit, offered)])).unwrap_err();
                    let PlanRefusal::Limit { limit: named, offered: told, .. } = &refused else {
                        panic!("{name}, {limit:?}: {refused}")
                    };
                    assert_eq!((*named, *told), (limit, offered), "{name}: {refused}");
                    assert!(refused.to_string().contains(limit.name()), "{refused}");
                }
            }
        });
    }
}

#[test]
fn bdd_w128_optional_features() {
    let every = [Feature::Timestamps, Feature::Subgroups, Feature::ShortFloats];
    let bare = card();
    assert!(every.iter().all(|&feature| !bare.has(feature)));
    let full = Offer::new(|limit| bare.limit(limit), &every);
    for name in models() {
        with(name, |model| {
            let timed = Choices { timed: true, ..choices(model, model.context()) };
            for card in [&bare, &full] {
                let plan = whole(model, card).unwrap_or_else(|refusal| panic!("{name}: {refusal}"));
                assert_eq!(plan.features(), [], "{name}: nothing is asked without a setting");
            }
            let refused = Plan::new(model, &timed, &bare).unwrap_err();
            let (setting, feature) = (Setting::TIMED, Feature::Timestamps);
            assert_eq!(refused, PlanRefusal::Feature { setting, feature }, "{name}");
            let text = refused.to_string();
            assert!(text.contains(setting.name) && text.contains("timestamp-query"), "{text}");
            let plan = Plan::new(model, &timed, &full).expect("a card that takes the time");
            assert_eq!(plan.features(), [Feature::Timestamps], "{name}");
        });
    }
}
