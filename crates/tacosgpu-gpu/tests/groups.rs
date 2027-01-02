//! How the calls cover the rows of a table, and the sizes that do not fill a group.
#[path = "support/other_files.rs"]
mod other_files;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "support/uses.rs"]
mod uses;

use other_files::{with_dense, with_hybrid, Changed};
use pinned_models::hybrid::{A, B};
use pinned_models::{card, card_with, choices, hybrids, models, with};
use plan_record::DENSE;
use tacosgpu_core::Activation;
use tacosgpu_gpu::{Call, Choices, Constant, Held, Limit, Misfit, Model, Plan, PlanRefusal, Rule};
use uses::read_from_before;

/// The value of a count of a kernel.
fn count(plan: &Plan, call: &Call, name: &str) -> u64 {
    let constants = &plan.pipelines()[call.pipeline].constants;
    let found = constants.iter().find_map(|(other, value)| match value {
        Constant::Count(count) if *other == name => Some(*count),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("no {name} in {constants:?}"))
}

/// The products of a plan, each kernel once.
fn products(plan: &Plan) -> Vec<&Call> {
    let mut found: Vec<&Call> = Vec::new();
    for call in plan.work().calls() {
        let product = plan.pipelines()[call.pipeline].entry.name == "product";
        if product && !found.iter().any(|other| other.pipeline == call.pipeline) {
            found.push(call);
        }
    }
    found
}

/// How many times each row of a table is computed. `of` says which rows a group computes, as
/// its shader counts them, and leaves those past the last one.
fn computed(call: &Call, rows: u64, of: impl Fn([u64; 2], u64) -> Vec<u64>) -> Vec<u32> {
    let mut times = vec![0; rows as usize];
    let [across, down] = call.groups.map(u64::from);
    for group in (0..down).flat_map(|y| (0..across).map(move |x| [x, y])) {
        for row in of(group, across).into_iter().filter(|&row| row < rows) {
            times[row as usize] += 1;
        }
    }
    times
}

/// Every row of every table of a hybrid is computed once, and no axis passes the limit.
fn hybrid_rows_once(plan: &Plan, limit: u64) {
    for call in products(plan) {
        let rows = count(plan, call, "ROWS");
        // product.wgsl: a group is counted along both axes, and computes as many rows as its 128
        // lanes hold teams.
        let each = 128 / count(plan, call, "SHARING");
        let of = |[x, y]: [u64; 2], across| {
            let first = (y * across + x) * each;
            (first..first + each).collect()
        };
        let times = computed(call, rows, of);
        assert!(times.iter().all(|&times| times == 1), "{rows} rows on {:?}", call.groups);
        assert!(call.groups.iter().all(|&groups| u64::from(groups) <= limit), "{:?}", call.groups);
    }
}

/// The same for the first family, whose products keep to an axis of 512 groups.
fn dense_rows_once(plan: &Plan) {
    for call in products(plan) {
        let (rows, lanes) = (count(plan, call, "ROWS"), count(plan, call, "LANES"));
        let halves = count(plan, call, "MODE") == 2;
        // binary/product.wgsl: a group is counted along both axes, and computes as many pairs of
        // rows as its 64 lanes hold teams. A pair is two rows that follow, or one of each half.
        let of = |[x, y]: [u64; 2], across| {
            let pairs = 64 / lanes;
            let first = (y * across + x) * pairs;
            let both = |pair: u64| match halves {
                true => [pair, pair + rows / 2],
                false => [2 * pair, 2 * pair + 1],
            };
            (first..first + pairs).flat_map(both).collect()
        };
        let times = computed(call, rows, of);
        assert!(times.iter().all(|&times| times == 1), "{rows} rows on {:?}", call.groups);
        assert!(call.groups.iter().all(|&groups| groups <= 512), "{:?}", call.groups);
    }
}

#[test]
fn bdd_w121_dispatch_cover() {
    // A card whose axis takes one group more than the longest table has, as many, and one less.
    for (name, lanes) in hybrids().flat_map(|name| [4, 16].map(|lanes| (name, lanes))) {
        with(name, |model| {
            let choices = Choices { lanes, ..choices(model, model.context()) };
            let plan = Plan::new(model, &choices, &card()).unwrap();
            let longest = products(&plan).into_iter().map(|call| call.groups[0]).max().unwrap();
            for limit in [longest + 1, longest, longest - 1].map(u64::from) {
                let card = card_with(&[(Limit::GroupsOnAxis, Some(limit))]);
                let plan = Plan::new(model, &choices, &card).unwrap_or_else(|no| panic!("{no}"));
                hybrid_rows_once(&plan, limit);
                let down = products(&plan).into_iter().map(|call| call.groups[1]).max();
                assert_eq!(down, Some(if limit < u64::from(longest) { 2 } else { 1 }), "{name}");
            }
        });
    }
    // The axis that every card takes, and vocabularies of 65,534, 65,535 and 65,536 groups.
    let axis = Limit::GroupsOnAxis.guaranteed();
    for (tokens, groups) in
        [(axis * 8 - 8, [axis - 1, 1]), (axis * 8, [axis, 1]), (axis * 8 + 1, [axis, 2])]
    {
        with_hybrid(B, &[("tokens", tokens as u32)], |model| {
            let plan = Plan::new(model, &choices(model, 1), &card()).unwrap();
            let scores = products(&plan).pop().unwrap();
            assert_eq!(count(&plan, scores, "ROWS"), tokens);
            assert_eq!(scores.groups.map(u64::from), groups, "{tokens}");
            hybrid_rows_once(&plan, axis);
        });
    }
    // The first family: 511, 512 and 513 groups, by both ways to share a row, then its file.
    for (lanes, rows) in [(16, 8), (4, 32)] {
        let tables = [(511 * rows, [511, 1]), (512 * rows, [512, 1]), (512 * rows + 1, [256, 3])];
        for (tokens, groups) in tables {
            with_dense(&[("attention.head_count", 4), ("tokens", tokens)], |model| {
                let choices = Choices { lanes, ..choices(model, 1) };
                let plan = Plan::new(model, &choices, &card()).unwrap();
                assert_eq!(products(&plan).pop().unwrap().groups, groups, "{tokens}");
                dense_rows_once(&plan);
            });
        }
        with(DENSE, |model| {
            let choices = Choices { lanes, ..choices(model, model.context()) };
            dense_rows_once(&Plan::new(model, &choices, &card()).unwrap());
        });
    }
}

/// The groups that cover what a kernel works on, from the constants that it receives: none is
/// left out, and there is no empty one.
fn exact_groups(plan: &Plan, name: &str) {
    let calls: Vec<&Call> = plan.work().calls().collect();
    for (at, &call) in calls.iter().enumerate() {
        let (kernel, count) =
            (&plan.pipelines()[call.pipeline], |name: &str| count(plan, call, name));
        let wanted = match kernel.entry.name {
            // `dense_rows_once` follows these, whose groups may take two axes.
            _ if kernel.entry.shader.file == "binary/product" => continue,
            // It has no length of its own: its row is what the table after it takes.
            _ if kernel.entry.shader.file == "binary/activations" => {
                self::count(plan, calls[at + 1], "WIDTH") / 2
            }
            "embedding" if kernel.entry.shader.file == "binary/embedding" => {
                count("WIDTH").div_ceil(64)
            }
            "positions" => count("HEADS") + count("KEY_HEADS"),
            "product" => count("ROWS").div_ceil(128 / count("SHARING")),
            "pack" => count("VALUES").div_ceil(16 * 32),
            "embedding" => count("WIDTH").div_ceil(128),
            "convolution" => count("CHANNELS").div_ceil(128),
            "gate" => count("VALUES").div_ceil(128),
            "shortlist" => count("VOCABULARY").div_ceil(512),
            "heads" => count("VALUE_HEADS"),
            "keys" => count("KEY_HEADS"),
            "attention" | "score" | "share" | "mix" => count("HEADS"),
            "norm" | "winner" | "next" => 1,
            // Their groups are held by what they fill: `uses` follows them.
            "fold" | "unfold" | "rates" | "recurrence" | "queries" => u64::from(call.groups[0]),
            other => panic!("{other}"),
        };
        assert!(wanted > 0, "{name}: {}", kernel.name);
        assert_eq!(call.groups.map(u64::from), [wanted, 1], "{name}: {}", kernel.name);
    }
}

/// The plan of a model on a card, followed from call to call: every kernel receives the exact
/// counts, goes past the end of nothing and reads no row that the token has not filled.
fn exact(model: &dyn Model, name: &str) -> Plan {
    exact_with(model, name, choices(model, model.context()))
}

/// The same, for these choices.
fn exact_with(model: &dyn Model, name: &str, choices: Choices) -> Plan {
    let plan = Plan::new(model, &choices, &card()).unwrap_or_else(|no| panic!("{name}: {no}"));
    exact_groups(&plan, name);
    for (pieces, chosen) in [(1, true), (1, false), (3, true)] {
        for held in read_from_before(&plan, &plan.token(|_| pieces, chosen), &choices) {
            match held {
                Held::Buffer(buffer) => {
                    let buffer = &plan.buffers()[buffer];
                    let working = buffer.part == tacosgpu_gpu::Part::Working;
                    assert!(!working, "{name}: {}", buffer.full_name());
                }
                Held::Zone { buffer, zone } => {
                    let zone = plan.buffers()[buffer].zones[zone].name.as_str();
                    assert!(["tokens", "shares"].contains(&zone), "{name}: {zone}");
                }
                Held::Piece { .. } => {}
            }
        }
    }
    plan
}

#[test]
fn bdd_w122_partial_groups() {
    for name in models() {
        with(name, |model| exact(model, name));
    }
    // Sizes that fill no group of the kernel that works on them.
    let partial: [(&str, Changed<'_>); 7] = [
        ("one row more than 64 groups", &[("tokens", 513)]),
        ("fewer scores than a group compares", &[("tokens", 3)]),
        ("channels of a convolution", &[("ssm.group_count", 1), ("ssm.time_step_rank", 9 * 8)]),
        ("heads that are no power of two", &[("attention.head_count", 12)]),
        ("one head of keys", &[("attention.head_count_kv", 1)]),
        ("a place and a few", &[("context_length", 129)]),
        ("a hidden row of three blocks", &[("feed_forward_length", 3 * 128)]),
    ];
    for (what, changed) in partial {
        for record in [A, B] {
            with_hybrid(record, changed, |model| exact(model, what));
        }
    }
    let scores = with_hybrid(A, &[("tokens", 513)], |model| exact(model, "513 tokens"));
    let groups = |plan: &Plan, kernel: &str| {
        let call = plan.work().calls().find(|one| plan.pipelines()[one.pipeline].name == kernel);
        call.unwrap_or_else(|| panic!("{kernel}")).groups
    };
    assert_eq!(groups(&scores, "product:256x513"), [65, 1]);
    assert_eq!(groups(&scores, "shortlist"), [2, 1]);

    // A size that the kernels do not take is refused by its name, with what it must be.
    let refused = |plan: Result<Plan, PlanRefusal>, dimension: &str, found: u64, rule: Rule| {
        let Err(PlanRefusal::Shape(misfit)) = plan else { panic!("{dimension}: {plan:?}") };
        assert_eq!(misfit, Misfit { dimension: misfit.dimension, found, rule }, "{dimension}");
        assert!(misfit.dimension.contains(dimension), "{misfit}");
        let (text, rule) = (misfit.to_string(), rule.to_string());
        assert!(text.contains(&found.to_string()) && text.contains(&rule), "{text}");
    };
    let planned = |model: &dyn Model| Plan::new(model, &choices(model, 1), &card());
    let sizes: [(Changed<'_>, &str, u64, Rule); 4] = [
        (&[("attention.key_length", 96)], "a head of attention", 96, Rule::PowerOfTwo),
        (
            &[("attention.key_length", 512), ("attention.head_count", 2)],
            "a head of attention",
            512,
            Rule::AtMost(256),
        ),
        (&[("ssm.state_size", 48)], "a head of a recurrent block", 48, Rule::PowerOfTwo),
        (&[("ssm.conv_kernel", 1)], "the taps of the convolution", 1, Rule::AtLeast(2)),
    ];
    for (changed, dimension, found, rule) in sizes {
        refused(with_hybrid(A, changed, planned), dimension, found, rule);
    }
    // The small model of the first family has queries of 384 values: 6 heads of 64.
    let takes = "the values that a table takes";
    refused(with_dense(&[], planned), takes, 384, Rule::MultipleOf(256));
    let wide = [("attention.head_count", 2), ("attention.key_length", 256)];
    refused(with_dense(&wide, planned), "a head of attention", 256, Rule::AtMost(128));
    let thirds = [("attention.head_count", 8), ("attention.key_length", 96)];
    refused(with_dense(&thirds, planned), "a head of attention", 96, Rule::PowerOfTwo);
    // Two rows share a group, and a group has room for more than the five tokens of the file.
    let small = with_dense(&[("attention.head_count", 4)], |model| exact(model, "five tokens"));
    let scores = products(&small).pop().unwrap();
    assert_eq!((count(&small, scores, "ROWS"), scores.groups), (5, [1, 1]));
    assert_eq!(small.pipelines()[0].constants[1], ("VOCABULARY", Constant::Count(5)));
    dense_rows_once(&small);
    // The rows of this family share a buffer, and the widest of them gives their lengths: each of
    // the three is that one in turn, in both forms of what a table takes.
    let widest: [(&str, Changed<'_>); 3] = [
        ("the feed-forward layer", &[("attention.head_count", 4)]),
        ("the queries", &[("attention.head_count", 8), ("feed_forward_length", 256)]),
        ("the row of a token", &[("attention.head_count", 4), ("embedding_length", 1_024)]),
    ];
    for (what, changed) in widest {
        for activation in [Activation::Float, Activation::Int8 { group: 32 }] {
            with_dense(changed, |model| {
                let choices = Choices { activation, ..choices(model, model.context()) };
                exact_with(model, what, choices)
            });
        }
    }
}
