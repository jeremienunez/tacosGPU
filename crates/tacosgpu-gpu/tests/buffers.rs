//! What a plan counts, to the byte: zones, padding, and the budget that holds them all.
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

use other_files::{with_dense, with_hybrid};
use pinned_models::hybrid::{A, B};
use pinned_models::{card, card_with, choices, models, with};
use plan_record::{lines, DENSE};
use tacosgpu_gpu::{
    Buffer, Choices, Constant, Limit, Model, Offer, Part, Plan, PlanRefusal, Setting,
};
use uses::read_from_before;

/// The bytes of one write of the host: a multiple of this.
const WRITE: u64 = 4;

fn whole(model: &dyn Model, budget: Option<u64>) -> Result<Plan, PlanRefusal> {
    Plan::new(model, &Choices { budget, ..choices(model, model.context()) }, &card())
}

fn named<'a>(plan: &'a Plan, name: &str) -> &'a Buffer {
    let found = plan.buffers().iter().find(|one| one.full_name() == name);
    found.unwrap_or_else(|| panic!("no buffer {name}"))
}

/// The zones of a buffer: where each one starts, and its bytes. None covers another one, and
/// all start where any card lets a zone start.
fn zones(buffer: &Buffer) -> Vec<(u64, u64)> {
    let mut end = 0;
    for zone in &buffer.zones {
        assert!(zone.start >= end, "{} covers the zone before it", zone.name);
        assert_eq!(zone.start % Limit::OffsetAlignment.guaranteed(), 0, "{}", zone.name);
        end = zone.start + zone.bytes;
    }
    assert_eq!(buffer.used, end, "{}", buffer.name);
    buffer.zones.iter().map(|zone| (zone.start, zone.bytes)).collect()
}

#[test]
fn bdd_w123_alignment() {
    // The gains of the 1.7B, tensor by tensor: each block has 17,408 bytes, and nothing is lost.
    with(DENSE, |model| {
        let plan = whole(model, None).unwrap();
        let gains = named(&plan, "gains");
        let own = [(0, 8_192), (8_192, 512), (8_704, 512), (9_216, 8_192)];
        let all = (0..28).flat_map(|block| own.map(|(at, bytes)| (block * 17_408 + at, bytes)));
        assert_eq!(zones(gains), all.chain([(28 * 17_408, 8_192)]).collect::<Vec<_>>());
        assert_eq!((gains.used, gains.bytes), (495_616, 495_616));
        // The rows of a text: what is left before each one is in no zone.
        let arena = named(&plan, "arena");
        assert_eq!(zones(arena).len(), 8);
        assert_eq!(arena.bytes % 65_536, 0);
    });
    // With heads of 16 values a gain takes 64 bytes: the next one starts 192 bytes further, and
    // these are in no zone.
    let heads = [
        ("attention.key_length", 16),
        ("attention.head_count", 16),
        ("attention.head_count_kv", 8),
    ];
    with_dense(&heads, |model| {
        let plan = whole(model, None).unwrap_or_else(|refusal| panic!("{refusal}"));
        let gains = named(&plan, "gains");
        let own = [(0, 1_024), (1_024, 64), (1_280, 64), (1_536, 1_024)];
        let all = [0, 2_560].into_iter().flat_map(|first| own.map(|(at, all)| (first + at, all)));
        assert_eq!(zones(gains), all.chain([(5_120, 1_024)]).collect::<Vec<_>>());
        assert_eq!((gains.used, gains.bytes), (6_144, 6_144));
        // Nothing is asked of a card for it. One that takes finer starts, or does not say which
        // ones it takes, is given the same plan.
        for own in [Some(32), None] {
            let offer = card_with(&[(Limit::OffsetAlignment, own)]);
            let same = Plan::new(model, &choices(model, model.context()), &offer);
            assert_eq!(same.as_ref(), Ok(&plan), "{own:?}");
        }
    });
    // 257 blocks of a ternary table: their scales take 514 bytes, and a write takes 516.
    with_hybrid(B, &[("tokens", 257)], |model| {
        let plan = whole(model, None).unwrap();
        let scales = named(&plan, "token_embd.weight:scales");
        assert_eq!((scales.used, scales.bytes), (514, 516));
        // The kernels go to the last scale and no further: `uses` refuses any other end.
        let choices = choices(model, model.context());
        read_from_before(&plan, &plan.token(|_| 1, true), &choices);
        held_to_the_byte(model, &plan);
    });
    // Five tokens of two blocks in a binary table: 180 bytes, and the kernels read by 16.
    with_dense(&[("attention.head_count", 4)], |model| {
        let plan = whole(model, None).unwrap();
        let head = named(&plan, "head");
        assert_eq!((head.used, head.bytes), (180, 192));
        let product = plan.pipelines().iter().find(|one| one.name == "product:256x5").unwrap();
        let count = |name| match product.constants.iter().find(|(other, _)| *other == name) {
            Some((_, Constant::Count(count))) => *count,
            other => panic!("{other:?}"),
        };
        assert_eq!(count("ROWS") * count("WIDTH") * 18, head.used, "its last scale");
        held_to_the_byte(model, &plan);
    });
    for name in models() {
        let plan = with(name, |model| whole(model, None).unwrap());
        for buffer in plan.buffers() {
            assert_eq!(buffer.bytes % WRITE, 0, "{name}: {}", buffer.full_name());
            assert!(buffer.used <= buffer.bytes, "{name}: {}", buffer.full_name());
        }
    }
}

/// The budget that is the whole of `plan`, padding included, is accepted and gives the same
/// plan. One byte less is refused with both amounts. Gives the whole.
fn held_to_the_byte(model: &dyn Model, plan: &Plan) -> u64 {
    let places = plan.places();
    let text = places.bytes_of(places.whole) * places.blocks.len() as u64;
    let needed: u64 = plan.buffers().iter().map(|one| one.bytes).sum::<u64>() + text;
    let held = whole(model, Some(needed)).unwrap_or_else(|refusal| panic!("{refusal}"));
    assert_eq!(held.choices().budget, Some(needed));
    assert_eq!((held.buffers(), held.pipelines()), (plan.buffers(), plan.pipelines()));
    assert_eq!((held.work(), held.limits()), (plan.work(), plan.limits()));
    let given = needed - 1;
    let refused = whole(model, Some(given)).unwrap_err();
    assert_eq!(refused, PlanRefusal::Budget { needed, given });
    let text = refused.to_string();
    let told = ["gpu-budget-bytes".to_owned(), needed.to_string(), given.to_string()];
    assert!(told.iter().all(|word| text.contains(word)), "{text}");
    needed
}

/// A size past the 32 bits of a shader, or past 64 bits, is refused with the name of its buffer
/// and the setting that it follows. It is never cut, whatever the card offers.
#[test]
fn a_size_that_cannot_be_counted_is_refused_by_its_name() {
    let card = Offer::new(|_| Some(u64::MAX), &[]);
    let refused = |model: &dyn Model, choices: Choices, by: &str, setting: Option<Setting>| {
        let wanted = PlanRefusal::SizeOverflow { by: by.to_owned(), setting };
        assert_eq!(Plan::new(model, &choices, &card), Err(wanted));
    };
    let counted = |model: &dyn Model, choices: Choices, name: &str, values: u64| {
        let plan = Plan::new(model, &choices, &card).unwrap_or_else(|refusal| panic!("{refusal}"));
        assert_eq!(named(&plan, name).used, 4 * values);
    };
    // The shares of four heads, and the angles of heads of 64 values: the last context that a
    // shader counts, then the next one.
    with_hybrid(A, &[("context_length", 1 << 30)], |model| {
        counted(model, choices(model, (1 << 30) - 3), "shares", (1 << 32) - 4);
        for context in [(1 << 30) - 2, 1 << 30] {
            refused(model, choices(model, context), "shares", Some(Setting::CONTEXT));
        }
    });
    let dense = [("attention.head_count", 4), ("context_length", 1 << 26)];
    with_dense(&dense, |model| {
        counted(model, choices(model, (1 << 26) - 1), "turns", (1 << 32) - 64);
        refused(model, choices(model, 1 << 26), "turns", Some(Setting::CONTEXT));
        // What is read back takes one value more than the tokens of a submission.
        let with = |steps| Choices { steps, ..choices(model, 1) };
        counted(model, with((1 << 32) - 2), "reader", (1 << 32) - 1);
        for steps in [(1 << 32) - 1, 1 << 32, 1 << 62, u64::MAX] {
            refused(model, with(steps), "reader", Some(Setting::STEPS));
        }
    });
    // More heads than one of them has values: a row of the arena is the first to pass.
    let heads = [("attention.head_count", 64), ("attention.key_length", 4)];
    with_dense(&[heads[0], heads[1], ("context_length", 1 << 26)], |model| {
        assert!(Plan::new(model, &choices(model, (1 << 26) - 3), &card).is_ok());
        refused(model, choices(model, (1 << 26) - 2), "shares", Some(Setting::CONTEXT));
    });
    with_hybrid(A, &[], |model| {
        for steps in [1 << 32, 1 << 62, u64::MAX] {
            let choices = Choices { steps, ..choices(model, 1) };
            refused(model, choices, "turns", Some(Setting::STEPS));
        }
    });
    // A table of the file follows no setting. 32 bits cannot address this one.
    #[cfg(target_pointer_width = "64")]
    with_hybrid(A, &[("embedding_length", 1 << 24), ("tokens", 1 << 12)], |model| {
        refused(model, choices(model, 1), "token_embd.weight:signs", None);
    });
}

#[test]
fn bdd_w124_gpu_budget() {
    let mut largest = 0;
    for name in models() {
        with(name, |model| {
            let plan = whole(model, None).unwrap();
            let bytes = |part: Part| {
                let all = plan.buffers().iter().filter(|buffer| buffer.part == part);
                all.map(|buffer| buffer.bytes).sum::<u64>()
            };
            // The weights, the memories, the working rows, and what goes to the host and back.
            assert!([Part::Weights, Part::Text, Part::Readers]
                .map(bytes)
                .iter()
                .all(|&all| all > 0));
            let own = [Part::Memories, Part::Working, Part::Sent].map(bytes);
            assert!(own.iter().all(|&all| (all > 0) == (name != DENSE)), "{name}: {own:?}");
            let needed = held_to_the_byte(model, &plan);
            let context = model.context().to_string();
            let recorded = lines("context", name);
            let line = recorded.iter().find(|line| line.plain == [context.as_str()]).unwrap();
            assert_eq!(needed, line.count("whole"), "{name}");
            largest = largest.max(needed);
        });
    }
    // 32 bits would have kept the rest of these.
    assert!(largest > u64::from(u32::MAX), "{largest}");
    // The kernels of the first family lay 32 places together: a context of 33 takes 64.
    with(DENSE, |model| {
        let choices = choices(model, 33);
        let plan = Plan::new(model, &choices, &card()).unwrap();
        let needed = plan.fixed().unwrap() + 64 * 28 * 8_192;
        assert_eq!(plan.whole(), Ok(needed));
        let given = needed - 1;
        let refused = Plan::new(model, &Choices { budget: Some(given), ..choices }, &card());
        assert_eq!(refused, Err(PlanRefusal::Budget { needed, given }));
    });
}
