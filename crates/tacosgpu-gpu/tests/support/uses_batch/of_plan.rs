//! The calls of a plan as they are followed: what its shaders see, and the card before them.
use super::{At, Bound, Kind, Run, World};
use tacosgpu_gpu::{Buffer, Call, Choices, Constant, Held, Part, Plan};

/// The places of a piece of the keys and values, and those that the text holds before a list
/// in the last piece.
const PIECE: u64 = 64;
const BEFORE: u64 = 3;

fn kind(buffer: &Buffer) -> Kind {
    match (buffer.part, buffer.name.as_str()) {
        (Part::Weights, _) => Kind::Weights,
        (Part::Memories, _) => Kind::Memory,
        (_, "shares") => Kind::Shares,
        _ => Kind::Row,
    }
}

fn whole(plan: &Plan, at: usize) -> Bound {
    let buffer = &plan.buffers()[at];
    Bound { at: At::Buffer(at), start: 0, bytes: buffer.used, kind: kind(buffer) }
}

fn zone(plan: &Plan, at: usize, zone: usize) -> Bound {
    let found = &plan.buffers()[at].zones[zone];
    Bound { start: found.start, bytes: found.bytes, ..whole(plan, at) }
}

/// The card before the lists of a plan, when `pieces` pieces hold the text.
pub fn world(plan: &Plan, choices: &Choices, pieces: u64) -> World {
    let named = |name: &str| plan.buffers().iter().position(|buffer| buffer.name == name);
    let words = plan.words().expect("the words of the text");
    let mut text = whole(plan, words.buffer);
    (text.start, text.bytes) = (words.start, text.bytes - words.start);
    let rotary =
        plan.pipelines().iter().flat_map(|kernel| &kernel.constants).find_map(|one| match one {
            ("ROTARY", Constant::Count(values)) => Some(*values),
            _ => None,
        });
    let memories = 0..plan.buffers().len();
    let batch = named("batch").map(|at| {
        let zones = &plan.buffers()[at].zones;
        let called = |name: &str| {
            let found = zones.iter().position(|one| one.name == name);
            zone(plan, at, found.unwrap_or_else(|| panic!("no zone {name} in {zones:?}")))
        };
        let places = (0..zones.len() - 1).map(|token| called(&format!("place:{token}")));
        (called("count"), places.collect())
    });
    World {
        first: (pieces - 1) * PIECE + BEFORE,
        piece: PIECE,
        pieces,
        context: choices.context,
        text,
        turns: named("turns").map(|at| (whole(plan, at), rotary.expect("the values that turn"))),
        shares: named("shares").map(|at| whole(plan, at)),
        memories: memories
            .filter(|&at| plan.buffers()[at].part == Part::Memories)
            .map(|at| whole(plan, at))
            .collect(),
        kept: (plan.places().blocks.clone(), plan.places().bytes / 4),
        batch,
    }
}

/// The calls of a list as their shaders see them.
pub fn runs(plan: &Plan, calls: &[Call], world: &World) -> Vec<Run> {
    let bound = |held| match held {
        Held::Buffer(at) => whole(plan, at),
        Held::Zone { buffer, zone: found } => zone(plan, buffer, found),
        Held::Piece { block, piece } => world.piece_of(block, piece as u64),
    };
    let run = |call: &Call| {
        let kernel = &plan.pipelines()[call.pipeline];
        assert_eq!(kernel.slots.len(), call.held.len(), "{}", kernel.name);
        let counts = kernel.constants.iter().filter_map(|&(name, value)| match value {
            Constant::Count(count) => Some((name, count)),
            Constant::Float(_) => None,
        });
        let given = kernel.slots.iter().zip(&call.held);
        Run {
            file: kernel.entry.shader.file,
            entry: kernel.entry.name,
            constants: counts.collect(),
            groups: call.groups.map(u64::from),
            bound: given.map(|(slot, &held)| (slot.binding, bound(held))).collect(),
        }
    };
    calls.iter().map(run).collect()
}
