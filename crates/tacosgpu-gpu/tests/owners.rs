//! Who owns what: where each block is computed, whose each memory is, and what each call reads
//! and writes.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "support/uses.rs"]
mod uses;

use pinned_models::{card, choices, hybrid, models, record, with};
use plan_record::DENSE;
use tacosgpu_gpu::{
    Access, Call, Choices, Held, Home, Model, Offer, Part, Plan, PlanRefusal, Setting,
};
use uses::read_from_before;

/// The plan of a model for the whole context of its file, with its choices.
fn whole(model: &dyn Model) -> (Plan, Choices) {
    let choices = choices(model, model.context());
    (Plan::new(model, &choices, &card()).unwrap(), choices)
}

#[test]
fn bdd_w125_placement() {
    for name in models() {
        with(name, |model| {
            let (blocks, (plan, choices)) = (model.blocks(), whole(model));
            let placed = |homes: Vec<Home>, offer: &Offer| {
                Plan::new(model, &Choices { homes, ..choices.clone() }, offer)
            };
            assert_eq!(plan.homes(), vec![Home::Card; blocks], "{name}");
            assert_eq!(plan.work().blocks.len(), blocks, "{name}");
            assert!(plan.work().blocks.iter().all(|calls| !calls.is_empty()), "{name}");

            // All on the processor: nothing is asked of a card, not even to be there.
            let none = Offer::new(|_| None, &[]);
            let processor = placed(vec![Home::Processor; blocks], &none).unwrap();
            assert_eq!(processor.homes(), vec![Home::Processor; blocks], "{name}");
            assert_eq!((processor.buffers(), processor.pipelines()), (&[][..], &[][..]));
            assert_eq!((processor.limits(), processor.features()), (&[][..], &[][..]));
            assert_eq!(processor.work().calls().count(), 0, "{name}");
            assert_eq!(processor.token(|_| 1, true), [], "{name}");
            assert_eq!((processor.fixed(), processor.whole()), (Ok(0), Ok(0)), "{name}");

            // Some on each side: refused with the first block that is on the processor.
            for apart in [vec![0], vec![1, 2], vec![blocks - 1], (1..blocks).collect()] {
                let home =
                    |block| if apart.contains(&block) { Home::Processor } else { Home::Card };
                let refused = placed((0..blocks).map(home).collect(), &card()).unwrap_err();
                assert_eq!(refused, PlanRefusal::Mixed { block: apart[0] }, "{name}");
                assert_eq!(refused.setting(), Some(Setting::PLACEMENT));
                assert!(refused.to_string().contains(&format!("block {} ", apart[0])), "{refused}");
            }
            // Every block says where it is.
            for given in [0, blocks - 1, blocks + 1] {
                let refused = placed(vec![Home::Card; given], &card()).unwrap_err();
                assert_eq!(refused, PlanRefusal::Homes { given, blocks }, "{name}");
            }
        });
    }
}

/// The block that a thing belongs to: its name bears it.
fn owner(plan: &Plan, held: Held) -> Option<usize> {
    match held {
        Held::Buffer(buffer) => plan.buffers()[buffer].block,
        Held::Zone { buffer, zone } => {
            let name = plan.buffers()[buffer].zones[zone].name.strip_prefix("blk.")?;
            Some(name.split('.').next().unwrap().parse().unwrap())
        }
        Held::Piece { block, .. } => Some(block),
    }
}

/// The blocks whose calls are given this, each once.
fn given_to(plan: &Plan, held: Held) -> Vec<usize> {
    let blocks = plan.work().blocks.iter().enumerate();
    let uses = |calls: &[_]| {
        let calls = calls.iter().flat_map(tacosgpu_gpu::Step::each);
        calls.into_iter().any(|call: &Call| call.held.contains(&held))
    };
    blocks.filter(|(_, calls)| uses(calls)).map(|(block, _)| block).collect()
}

#[test]
fn bdd_w127_state_owners() {
    for name in models() {
        with(name, |model| {
            let (plan, choices) = whole(model);
            let places = plan.places();
            // What belongs to a block is given to it alone: to no other, and to neither end.
            for (block, calls) in plan.work().blocks.iter().enumerate() {
                let calls = calls.iter().flat_map(tacosgpu_gpu::Step::each);
                for held in calls.flat_map(|call| &call.held) {
                    let owner = owner(&plan, *held);
                    assert_eq!(owner.unwrap_or(block), block, "{name}: {held:?}");
                    // A zone of the weights is a tensor of the file, which names its block.
                    if let Held::Zone { buffer, .. } = *held {
                        let weights = plan.buffers()[buffer].part == Part::Weights;
                        assert!(!weights || owner.is_some(), "{name}: {held:?}");
                    }
                }
            }
            let ends = [&plan.work().start, &plan.work().choice, &plan.work().no_choice];
            let ends = ends.into_iter().flatten().flat_map(tacosgpu_gpu::Step::each);
            for held in ends.flat_map(|call| &call.held) {
                assert_eq!(owner(&plan, *held), None, "{name}: {held:?}");
            }
            for &block in &places.blocks {
                let piece = Held::Piece { block, piece: 0 };
                assert_eq!(given_to(&plan, piece), [block], "{name}");
            }
            let memories: Vec<_> = (0..plan.buffers().len())
                .filter(|&buffer| plan.buffers()[buffer].part == Part::Memories)
                .collect();
            for &buffer in &memories {
                let owner = plan.buffers()[buffer].block.expect("a memory has an owner");
                assert_eq!(given_to(&plan, Held::Buffer(buffer)), [owner], "{name}");
            }

            // What a token reads that it has not written: the host sends it, or it is cleared
            // before another text. With several pieces the shares also keep where each head is.
            let mut left = Vec::new();
            for (pieces, chosen) in [(1, true), (1, false), (2, true)] {
                let calls = plan.token(|_| pieces, chosen);
                left.extend(read_from_before(&plan, &calls, &choices));
            }
            for (buffer, one) in plan.buffers().iter().enumerate() {
                let read = left.contains(&Held::Buffer(buffer));
                let given = matches!(one.part, Part::Sent | Part::Angles);
                let wanted = given || one.part.remembers() && one.zones.is_empty();
                assert_eq!(read, wanted, "{name}: {}", one.full_name());
                // Only these rows of a text outlive a token: it writes the others first.
                for (zone, row) in one.zones.iter().enumerate() {
                    let read = left.contains(&Held::Zone { buffer, zone });
                    let wanted = ["tokens", "shares"].contains(&row.name.as_str());
                    assert_eq!(read, wanted, "{name}: {}", row.name);
                }
            }
            for &block in &places.blocks {
                assert!(left.contains(&Held::Piece { block, piece: 0 }), "{name}: block {block}");
            }
            if name == DENSE {
                assert_eq!(places.blocks, (0..model.blocks()).collect::<Vec<_>>());
                assert!(memories.is_empty());
                return;
            }
            // The kind of each block, as its record writes it: two memories, or keys and values.
            let kinds = hybrid::fields(record(name), "kinds")[0][1];
            for (block, kind) in kinds.chars().enumerate() {
                let own = memories.iter().map(|&buffer| &plan.buffers()[buffer]);
                let own = own.filter(|buffer| buffer.block == Some(block));
                let own: Vec<_> = own.map(|buffer| buffer.name.as_str()).collect();
                let times = places.blocks.iter().filter(|&&other| other == block).count();
                match kind {
                    'R' => assert_eq!((own, times), (vec!["convolution", "recurrent"], 0)),
                    _ => assert_eq!((own, times), (vec![], 1), "{name}: block {block}"),
                }
            }
            // All of it is what a session of the processor keeps, by another count: the record
            // of the configuration gives it in 32-bit values.
            let context = format!("context={}", model.context());
            let recorded = hybrid::fields(record(name), "lengths");
            let line = recorded.iter().find(|line| line[0] == context).expect("its lengths");
            let session: u64 = line[1].strip_prefix("session=").unwrap().parse().unwrap();
            let bytes: u64 = memories.iter().map(|&buffer| plan.buffers()[buffer].bytes).sum();
            assert_eq!(bytes + places.whole * places.token(), 4 * session, "{name}");
        });
    }
}

/// What a call is given, and how it uses it.
fn given(plan: &Plan, call: &Call) -> Vec<(Held, Access)> {
    let slots = &plan.pipelines()[call.pipeline].slots;
    assert_eq!(slots.len(), call.held.len());
    call.held.iter().zip(slots).map(|(&held, slot)| (held, slot.access)).collect()
}

/// What a pass only reads, then writes: each write whose last use before it is a read, with
/// both calls. Counted backwards, call by call.
fn rewritten(plan: &Plan, calls: &[Call]) -> Vec<(Held, usize, usize)> {
    let all: Vec<_> = calls.iter().map(|call| given(plan, call)).collect();
    let mut found = Vec::new();
    for (written, uses) in all.iter().enumerate() {
        for &(held, _) in uses.iter().filter(|(_, access)| *access == Access::Write) {
            let last = |call: &Vec<_>| call.iter().any(|&(other, _)| other == held);
            let Some(read) = all[..written].iter().rposition(last) else { continue };
            if all[read].contains(&(held, Access::Read)) {
                found.push((held, read, written));
            }
        }
    }
    found
}

#[test]
fn bdd_w126_no_alias() {
    for name in models() {
        with(name, |model| {
            let (plan, choices) = whole(model);
            let apart = Choices { separate: true, ..choices };
            let apart = Plan::new(model, &apart, &card()).unwrap();
            // A pass runs the calls of several tokens: one whose next is known, then one whose
            // next is chosen, on a text of one piece and of three.
            for pieces in [1, 3] {
                let pass = |plan: &Plan| {
                    [false, true].map(|chosen| plan.token(|_| pieces, chosen)).concat()
                };
                let calls = pass(&plan);
                for call in &calls {
                    let uses = given(&plan, call);
                    for (at, (held, access)) in uses.iter().enumerate() {
                        for (other, used) in &uses[..at] {
                            let written = [access, used].contains(&&Access::Write);
                            assert!(!written || !alias(*held, *other), "{name}: {call:?}");
                            // A card counts the use of a whole buffer: two rows of one buffer
                            // are both bound to be written, or both to be read.
                            let one = buffer(*held).is_some() && buffer(*held) == buffer(*other);
                            assert!(!one || access == used, "{name}: {call:?}");
                        }
                    }
                }
                let list: Vec<_> = plan
                    .rewrites(&calls)
                    .into_iter()
                    .map(|one| (one.held, one.read, one.written))
                    .collect();
                assert_eq!(list, rewritten(&plan, &calls), "{name}");
                // The rows of the first family share a buffer: all that changes there is
                // bound as written, whatever the caller chose.
                assert_eq!(list.is_empty(), name == DENSE, "{name}: {list:?}");
                assert_eq!(apart.rewrites(&pass(&apart)), [], "{name}");
                assert_eq!(rewritten(&apart, &pass(&apart)), [], "{name}");
            }
            // What is written once, from the file or from the table of angles, stays read only.
            // Nothing else does: the host writes what it sends again before each submission.
            for (held, access) in apart.work().calls().flat_map(|call| given(&apart, call)) {
                let changes = match held {
                    Held::Buffer(buffer) | Held::Zone { buffer, .. } => {
                        !matches!(apart.buffers()[buffer].part, Part::Weights | Part::Angles)
                    }
                    Held::Piece { .. } => true,
                };
                assert_eq!(access == Access::Write, changes, "{name}: {held:?}");
            }
        });
    }
}

/// The buffer that holds a thing, when the plan counts it.
fn buffer(held: Held) -> Option<usize> {
    match held {
        Held::Buffer(buffer) | Held::Zone { buffer, .. } => Some(buffer),
        Held::Piece { .. } => None,
    }
}

/// Whether two things that a call is given share a byte.
fn alias(one: Held, other: Held) -> bool {
    match (one, other) {
        (Held::Buffer(one), Held::Zone { buffer, .. })
        | (Held::Zone { buffer, .. }, Held::Buffer(one)) => one == buffer,
        (one, other) => one == other,
    }
}
