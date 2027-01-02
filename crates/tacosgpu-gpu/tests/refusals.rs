//! What a plan refuses, value by value and word for word.
#[path = "support/other_files.rs"]
mod other_files;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use other_files::{with_dense, with_hybrid, Changed};
use pinned_models::hybrid::{A, B};
use pinned_models::{card, card_with, choices, with};
use plan_record::DENSE;
use tacosgpu_core::{Activation, KvStorage};
use tacosgpu_gpu::{Choices, Home, Limit, Model, Offer, Plan, PlanRefusal, Setting};

/// The refusals of the test below, in its order: the setting to change when one is the cause,
/// what is wrong, and what would be taken. Bytes are named, a count is not.
/// A build of 32 bits leaves out the line of `PAST_32_BITS`.
const TOLD: &str = "\
context: 0 is not from 1 to the 32768 that the file declares
context: 32769 is not from 1 to the 32768 that the file declares
steps: the kernels of the card take one token or more
kv-format: the kernels of the card take f32
kv-home: the kernels of the card take keys and values that live on the card
activation-group: the kernels of the card take 32 values to a scale
lanes: the kernels of the card take 4 or 16 lanes to a row
placement: it must say where each of the 28 blocks is computed, and says it for 27
placement: block 3 is on the processor and others are on the card
timed: the card has no timestamp-query
gpu-budget-bytes: the whole context takes 360846312 bytes, and the budget is 360846311 bytes
activation: the kernels of the card take int8 for a ternary file
lanes: the kernels of the card take 16 lanes to a row
the values of a head of attention: 96, and the kernels of the card need a power of two
the values of a head of attention: 512, and the kernels of the card need 256 or less
the taps of the convolution: 1, and the kernels of the card need 2 or more
the values that a table takes: 384, and the kernels of the card need a multiple of 256
token_embd.weight:signs needs 32832 bytes of maxBufferSize, and the card offers 32768 bytes
shortlist needs 2048 bytes of maxComputeWorkgroupStorageSize, and the card offers 2047 bytes
unfold needs 256 of maxComputeInvocationsPerWorkgroup, and the card offers 128
unfold needs 256 of maxComputeInvocationsPerWorkgroup, and the card does not tell what it offers
context: shares needs 2097168 bytes of maxBufferSize, and the card offers 1048576 bytes
context: shares needs 2097168 bytes of maxStorageBufferBindingSize, and the card offers 1048576 bytes
context: the size of shares cannot be counted
blk.0.ffn_gate.weight:signs needs 65536 bytes of maxBufferSize, and the card offers 65535 bytes
the size of blk.0.ffn_gate.weight:signs cannot be counted
a piece of the keys and values needs 131072 bytes of maxBufferSize, and the card offers 131071 bytes
";

/// The refusal of a table that 32 bits cannot address: there, the reader of the file refuses first.
#[cfg(not(target_pointer_width = "64"))]
const PAST_32_BITS: &str = "the size of blk.0.ffn_gate.weight:signs cannot be counted";

/// The refusal of a model on this card, once its choices are changed.
fn told(model: &dyn Model, card: &Offer, change: fn(&mut Choices)) -> String {
    let mut choices = choices(model, 1);
    change(&mut choices);
    Plan::new(model, &choices, card).expect_err("a refusal").to_string()
}

#[test]
fn a_refusal_says_what_is_wrong_and_what_would_be_taken() {
    let changes: [fn(&mut Choices); 11] = [
        |one| one.context = 0,
        |one| one.context = 32_769,
        |one| one.steps = 0,
        |one| one.kv_format = KvStorage::F16,
        |one| one.kv_home = Home::Processor,
        |one| one.activation = Activation::Int8 { group: 64 },
        |one| one.lanes = 8,
        |one| one.homes.truncate(27),
        |one| one.homes[3] = Home::Processor,
        |one| one.timed = true,
        // The plan that the 1.7B had first, and one byte less.
        |one| (one.context, one.budget) = (512, Some(360_846_311)),
    ];
    let mut all = with(DENSE, |model| changes.map(|change| told(model, &card(), change)).to_vec());
    let ternary: [fn(&mut Choices); 2] =
        [|one| one.activation = Activation::Float, |one| one.lanes = 4];
    all.extend(with("a", |model| ternary.map(|change| told(model, &card(), change))));
    // A size of the file that no kernel takes.
    let sizes: [Changed<'_>; 3] = [
        &[("attention.key_length", 96)],
        &[("attention.key_length", 512), ("attention.head_count", 2)],
        &[("ssm.conv_kernel", 1)],
    ];
    all.extend(sizes.map(|size| with_hybrid(A, size, |model| told(model, &card(), |_| ()))));
    all.push(with_dense(&[], |model| told(model, &card(), |_| ())));
    // What a card does not offer: bytes, a count, then a limit that it does not tell.
    let limits = [
        (Limit::BufferSize, Some(32_768)),
        (Limit::GroupMemory, Some(2_047)),
        (Limit::GroupLanes, Some(128)),
        (Limit::GroupLanes, None),
    ];
    let limited = |model: &dyn Model| limits.map(|one| told(model, &card_with(&[one]), |_| ()));
    all.extend(with_hybrid(A, &[("tokens", 513)], limited));
    // What follows a setting: too much for one buffer of the card, for one of its bindings,
    // then past the bits of a shader.
    let low = |limit| card_with(&[(limit, Some(1 << 20))]);
    all.extend(with_hybrid(B, &[("context_length", 1 << 31)], |model| {
        [
            told(model, &low(Limit::BufferSize), |one| one.context = 1 << 18),
            told(model, &low(Limit::BindingSize), |one| one.context = 1 << 18),
            told(model, &card(), |one| one.context = 1 << 31),
        ]
    }));
    // The table of a block, by its name in the file: the same two refusals.
    let block = |length, card: &Offer| {
        with_hybrid(A, &[("feed_forward_length", length)], |model| told(model, card, |_| ()))
    };
    all.push(block(1 << 10, &card_with(&[(Limit::BufferSize, Some(65_535))])));
    #[cfg(target_pointer_width = "64")]
    all.push(block(1 << 30, &card()));
    // A card too small for one step of places, where they take more than any table.
    let offer = card_with(&[(Limit::BufferSize, Some(131_071))]);
    let heads = [("attention.head_count", 8), ("attention.head_count_kv", 8)];
    all.push(with_dense(&heads, |model| told(model, &offer, |_| ())));

    let wanted = TOLD.lines();
    #[cfg(not(target_pointer_width = "64"))]
    let wanted = wanted.filter(|&line| line != PAST_32_BITS);
    assert_eq!(all, wanted.collect::<Vec<_>>());
}

/// A change of the choices that no kernel takes, its setting, and what they take.
type Untaken = (fn(&mut Choices), Setting, &'static str);

/// Every value that has no kernel is refused under the name of its setting, with what the
/// kernels take. It never stands for a value that has one.
#[test]
fn a_value_without_a_kernel_is_refused_by_its_setting() {
    const GROUP: &str = "32 values to a scale";
    const LANES: &str = "4 or 16 lanes to a row";
    let all: [Untaken; 4] = [
        (|one| one.steps = 0, Setting::STEPS, "one token or more"),
        (
            |one| one.kv_home = Home::Processor,
            Setting::KV_HOME,
            "keys and values that live on the card",
        ),
        (|one| one.activation = Activation::Int8 { group: 16 }, Setting::ACTIVATION_GROUP, GROUP),
        (|one| one.activation = Activation::Int8 { group: 64 }, Setting::ACTIVATION_GROUP, GROUP),
    ];
    let half: fn(&mut Choices) = |one| one.kv_format = KvStorage::F16;
    let dense: [Untaken; 5] = [
        (half, Setting::KV_FORMAT, "f32"),
        (|one| one.lanes = 0, Setting::LANES, LANES),
        (|one| one.lanes = 2, Setting::LANES, LANES),
        (|one| one.lanes = 8, Setting::LANES, LANES),
        (|one| one.lanes = 32, Setting::LANES, LANES),
    ];
    let float: fn(&mut Choices) = |one| one.activation = Activation::Float;
    let hybrid: [Untaken; 4] = [
        (half, Setting::KV_FORMAT, "f32, h4 or h2"),
        (float, Setting::ACTIVATION, "int8 for a ternary file"),
        (|one| one.lanes = 4, Setting::LANES, "16 lanes to a row"),
        (|one| one.lanes = 32, Setting::LANES, "16 lanes to a row"),
    ];
    for (name, own) in [(DENSE, &dense[..]), ("a", &hybrid[..]), ("b", &hybrid[..])] {
        with(name, |model| {
            for &(change, setting, takes) in all.iter().chain(own) {
                let mut other = choices(model, 1);
                change(&mut other);
                let wanted = PlanRefusal::Value { setting, takes: takes.to_owned() };
                assert_eq!(Plan::new(model, &other, &card()), Err(wanted), "{name}");
            }
        });
    }
}

/// Small files of the first family where one table is the largest buffer: what changes, the
/// tensors that it holds, its bytes.
const TENSORS: [(Changed<'_>, &str, u64); 3] = [
    (&[("tokens", 4_096), FOUR], "token_embd.weight", 147_456),
    (&[("feed_forward_length", 2_048), FOUR], "blk.0.ffn_gate.weight and 1 more", 147_456),
    (
        &[("attention.head_count", 32), ("attention.head_count_kv", 1), ("context_length", 64)],
        "blk.0.attn_q.weight and 2 more",
        78_336,
    ),
];

/// The heads of a file whose tables are larger than its rows.
const FOUR: (&str, u32) = ("attention.head_count", 4);

/// A buffer that holds several tensors is told by their names in the file: nobody outside the
/// plan knows its own.
#[test]
fn a_refusal_names_the_tensors_of_the_file() {
    for (file, by, needed) in TENSORS {
        let offered = needed - 1;
        let card = card_with(&[(Limit::BufferSize, Some(offered))]);
        let refusal = with_dense(file, |model| told(model, &card, |_| ()));
        let limit = format!("{needed} bytes of maxBufferSize, and the card offers {offered} bytes");
        assert_eq!(refusal, format!("{by} needs {limit}"));
    }
}
