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
use pinned_models::hybrid::B;
use pinned_models::{card, card_with, choices, models, with};
use plan_record::{lines, DENSE};
use tacosgpu_gpu::{Buffer, Choices, Constant, Limit, Model, Part, Plan, PlanRefusal};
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
    // The gains of the 1.7B: each block has 17,408 bytes, and nothing is lost between two.
    with(DENSE, |model| {
        let plan = whole(model, None).unwrap();
        let gains = named(&plan, "gains");
        let wanted = (0..28).map(|block| (block * 17_408, 17_408)).chain([(28 * 17_408, 8_192)]);
        assert_eq!(zones(gains), wanted.collect::<Vec<_>>());
        assert_eq!((gains.used, gains.bytes), (495_616, 495_616));
    });
    // With heads of 16 values a block has 2,176 bytes, half an alignment too many: the next
    // one starts 128 bytes further, and these are in no zone.
    let heads = [
        ("attention.key_length", 16),
        ("attention.head_count", 16),
        ("attention.head_count_kv", 8),
    ];
    with_dense(&heads, |model| {
        let plan = whole(model, None).unwrap_or_else(|refusal| panic!("{refusal}"));
        let gains = named(&plan, "gains");
        assert_eq!(zones(gains), [(0, 2_176), (2_304, 2_176), (4_608, 1_024)]);
        assert_eq!((gains.used, gains.bytes), (5_632, 5_632));
        // A finer card changes nothing, and one that wants more than any card may is refused.
        let offer = |alignment| card_with(&[(Limit::OffsetAlignment, Some(alignment))]);
        let choices = choices(model, model.context());
        let finer = Plan::new(model, &choices, &offer(32)).expect("a finer card");
        assert_eq!(finer.buffers(), plan.buffers());
        let refused = Plan::new(model, &choices, &offer(512)).unwrap_err().to_string();
        assert!(
            refused.contains("gains needs 256 of minStorageBufferOffsetAlignment"),
            "{refused}"
        );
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
        let product = plan.pipelines().iter().find(|one| one.name == "head").unwrap();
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
    let needed: u64 = plan.buffers().iter().map(|one| one.bytes).sum::<u64>()
        + plan.places().whole * plan.places().bytes * plan.places().blocks.len() as u64;
    assert_eq!(whole(model, Some(needed)).as_ref(), Ok(plan));
    let given = needed - 1;
    let refused = whole(model, Some(given)).unwrap_err();
    assert_eq!(refused, PlanRefusal::Budget { needed, given });
    let text = refused.to_string();
    let told = ["gpu-budget-bytes".to_owned(), needed.to_string(), given.to_string()];
    assert!(told.iter().all(|word| text.contains(word)), "{text}");
    needed
}

/// Two heads over 2^31 places take one value more than 32 bits count: a shader counts them so.
#[test]
fn a_size_that_cannot_be_counted_is_refused_and_never_cut() {
    with_hybrid(B, &[("context_length", 1 << 31)], |model| {
        let room = [Limit::BufferSize, Limit::BindingSize].map(|limit| (limit, Some(1 << 40)));
        let plan = |context| Plan::new(model, &choices(model, context), &card_with(&room));
        let most = (1 << 31) - 3;
        let shares = named(&plan(most).expect("its plan"), "shares").bytes;
        assert_eq!(shares, 4 * 2 * (most + 2));
        for context in [most + 1, model.context()] {
            assert_eq!(plan(context), Err(PlanRefusal::SizeOverflow), "{context}");
        }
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
