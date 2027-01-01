//! The plan of a batch of each hybrid model, against the record that scripts/gpu_batch.py writes
//! from the plan of one token and from the text of the shaders, with no code of the crate. A
//! difference names the model, the batch, the count of tokens and the call.
#[path = "support/batch_record.rs"]
mod batch_record;
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use batch_record::{all, named, number, one, settings, wanted};
use pinned_models::hybrid::fields;
use pinned_models::{card, choices, hybrids, record, with};
use std::collections::BTreeMap;
use tacosgpu_gpu::{
    Buffer, Call, Choices, Constant, Held, LanguageFeature, Limit, Model, Offer, Part, Plan,
    Setting,
};

/// A card with room for every model, whose language has the product of a batch.
fn speaking() -> Offer {
    card().with_language(&[LanguageFeature::PackedDotProduct])
}

/// The choices of the record, for the whole context of a model, with batches of `batch` tokens
/// or one token at a time.
fn chosen(model: &dyn Model, batch: Option<u64>) -> Choices {
    Choices { steps: settings().steps, batch, ..choices(model, model.context()) }
}

fn planned(model: &dyn Model, batch: Option<u64>) -> Plan {
    let plan = Plan::new(model, &chosen(model, batch), &speaking());
    plan.unwrap_or_else(|refusal| panic!("{batch:?}: {refusal}"))
}

/// Each count of tokens of the record that a batch of `batch` holds.
fn counts(batch: u64) -> impl Iterator<Item = u64> {
    settings().tokens.into_iter().filter(move |&count| count <= batch)
}

/// Gives `check` every batch of the record for every hybrid model, with the plan of one token.
fn each_batch(check: impl Fn(&str, u64, &Plan, &Plan)) {
    for name in hybrids() {
        with(name, |model| {
            let one = planned(model, None);
            for batch in settings().batches {
                let plan = planned(model, Some(batch));
                assert_eq!(plan.batch(), batch, "{name}");
                check(name, batch, &one, &plan);
            }
        });
    }
}

#[test]
fn the_buffers_of_a_batch_are_those_of_the_record() {
    each_batch(|name, batch, one_token, plan| {
        let told = format!("{name}, batch {batch}");
        let grows = named(&one(&["grows", name, &batch.to_string()]));
        // Two buffers may bear one name: the two that the host reads back do.
        let mut before: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        for buffer in one_token.buffers() {
            before.entry(buffer.full_name()).or_default().push(buffer.bytes);
        }
        let (mut grown, mut added) = (0, 0);
        for buffer in plan.buffers() {
            let full = buffer.full_name();
            let Some(bytes) = before.get_mut(&full).and_then(Vec::pop) else {
                assert_eq!((full.as_str(), buffer.part), ("batch", Part::Batch), "{told}");
                zones_of_the_host(&told, batch, buffer);
                added += 1;
                continue;
            };
            let row = grows.get(full.as_str()).filter(|_| buffer.part == Part::Working);
            let wanted = row.map_or(bytes, |size| number(size));
            assert_eq!(buffer.bytes, wanted, "{told}: {full}");
            if row.is_some() {
                assert_eq!(bytes * batch, wanted, "{told}: {full}, one row for each token");
                grown += 1;
            }
        }
        // Every row of the record is there, but for `extra`, which is their sum.
        assert_eq!((grown, added), (grows.len() - 1, 1), "{told}");
        let left: Vec<_> = before.iter().filter(|(_, bytes)| !bytes.is_empty()).collect();
        assert!(left.is_empty(), "{told}: {left:?}");
        let extra = plan.fixed().unwrap() - one_token.fixed().unwrap();
        assert_eq!(extra, number(grows["extra"]), "{told}: the bytes that the batch adds");
    });
}

/// The number of tokens first, then the words of each token, where the record puts them.
fn zones_of_the_host(told: &str, batch: u64, buffer: &Buffer) {
    let host = named(&one(&["host", &batch.to_string()]));
    let (words, start) = host["count"].split_once('@').expect("bytes@start");
    let mut wanted = vec![("count".to_owned(), number(start), number(words))];
    let (words, place) = host["place"].split_once('@').expect("bytes@first+stride x count");
    let (first, rest) = place.split_once('+').expect("a first start");
    let (stride, ranks) = rest.split_once('x').expect("a stride");
    assert_eq!(number(ranks), batch, "{told}");
    wanted.extend((0..batch).map(|rank| {
        (format!("place:{rank}"), number(first) + rank * number(stride), number(words))
    }));
    let found: Vec<_> =
        buffer.zones.iter().map(|zone| (zone.name.clone(), zone.start, zone.bytes)).collect();
    assert_eq!(found, wanted, "{told}: the zones of the host");
    assert_eq!(buffer.bytes, number(host["bytes"]), "{told}: {}", buffer.name);
}

#[test]
fn the_kernels_and_limits_of_a_batch_are_those_of_the_record() {
    each_batch(|name, batch, one_token, plan| {
        let told = format!("{name}, batch {batch}");
        // The kernels of one token keep their places: those of a batch come after them.
        let (kept, added) = plan.pipelines().split_at(one_token.pipelines().len());
        assert_eq!(kept, one_token.pipelines(), "{told}");
        let constant = |&(name, value): &(&str, Constant)| {
            let value = match value {
                Constant::Count(count) if name == "BATCH" && count == batch => "batch".to_owned(),
                Constant::Count(count) => count.to_string(),
                Constant::Float(float) => format!("{:08x}", float.to_bits()),
            };
            (name.to_owned(), value)
        };
        let mut found: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        for kernel in added {
            let mut said: BTreeMap<_, _> = kernel.constants.iter().map(constant).collect();
            let counted = [
                ("lanes", u64::from(kernel.lanes)),
                ("memory", u64::from(kernel.memory)),
                ("bindings", kernel.slots.len() as u64),
            ];
            said.extend(counted.map(|(what, count)| (what.to_owned(), count.to_string())));
            said.insert("entry".to_owned(), kernel.entry.name.to_owned());
            assert!(found.insert(kernel.name.clone(), said).is_none(), "{told}: {}", kernel.name);
        }
        let wanted: BTreeMap<String, BTreeMap<String, String>> = batch_record::kernels(name)
            .map(|line| {
                let said = line.named.into_iter().map(|(what, value)| (what.into(), value.into()));
                (line.plain[0].to_owned(), said.collect())
            })
            .collect();
        assert_eq!(found, wanted, "{told}: the kernels of a batch");
        let asked: BTreeMap<&str, u64> =
            plan.limits().iter().map(|&(limit, value)| (limit.name(), value)).collect();
        let recorded = named(&one(&["limits", name, &batch.to_string()]));
        // The record gives the largest buffer. A piece of keys and values may be larger, and the
        // card is then asked for the piece.
        let places = plan.places();
        let piece = places.most.min(places.whole) * places.bytes;
        let buffer = number(recorded["binding"]).max(piece);
        assert_eq!(asked[Limit::BufferSize.name()], buffer, "{told}: the limit of a buffer");
        let found = [
            ("groups", asked[Limit::GroupsOnAxis.name()]),
            ("lanes", asked[Limit::GroupLanes.name()]),
            ("memory", asked[Limit::GroupMemory.name()]),
            ("bindings", asked[Limit::Bindings.name()]),
        ];
        for (what, value) in found {
            assert_eq!(value, number(recorded[what]), "{told}: the limit of {what}");
        }
    });
}

#[test]
fn the_calls_of_a_batch_are_those_of_the_record() {
    each_batch(|name, batch, one_token, plan| {
        same_token(name, batch, one_token, plan, |_| 1);
        for count in counts(batch) {
            same_calls(name, batch, count, plan, |_| 1);
        }
    });
}

#[test]
fn the_calls_of_a_batch_over_several_pieces_are_those_of_the_record() {
    each_batch(|name, batch, one_token, plan| {
        same_token(name, batch, one_token, plan, |block| 1 + block % 3);
        for count in counts(batch) {
            same_calls(name, batch, count, plan, |block| 1 + block % 3);
        }
    });
}

/// A plan with batches still reads one token at the end of a prompt and in the whole answer,
/// with the calls of the plan that has no batch.
fn same_token(name: &str, batch: u64, one_token: &Plan, plan: &Plan, pieces: fn(usize) -> usize) {
    for chosen in [true, false] {
        let told = format!("{name}, batch {batch}, one token, chosen {chosen}");
        assert_eq!(plan.token(pieces, chosen), one_token.token(pieces, chosen), "{told}");
    }
}

/// The list of a batch of `count` tokens is the record's, call for call.
fn same_calls(name: &str, batch: u64, count: u64, plan: &Plan, pieces: fn(usize) -> usize) {
    let told = format!("{name}, batch {batch}, {count} tokens");
    let slices = named(&one(&["slices", name]));
    let found = plan.together(pieces, count);
    let wanted = wanted(name, fields(record(name), "kinds")[0][1], count, pieces);
    for (at, (call, wanted)) in found.iter().zip(&wanted).enumerate() {
        let told = format!("{told}, call {at} ({}): the plan, then the record", wanted.told);
        assert_eq!(call_text(plan, call), wanted.call, "{told}");
        assert_eq!(given(plan, call, &slices), wanted.given, "{told}");
        for held in &call.held {
            match *held {
                Held::Piece { block, piece } => {
                    let found = (Some(block), Some(piece));
                    assert_eq!(found, (wanted.block, wanted.piece), "{told}: a piece");
                }
                // A buffer of a block is given to the calls of that block alone.
                Held::Buffer(buffer) | Held::Zone { buffer, .. } => {
                    let block = plan.buffers()[buffer].block;
                    assert!(block.is_none() || block == wanted.block, "{told}: of {block:?}");
                }
            }
        }
    }
    assert_eq!(found.len(), wanted.len(), "{told}: how many calls");
}

fn call_text(plan: &Plan, call: &Call) -> String {
    let [across, down] = call.groups;
    let groups = if down == 1 { across.to_string() } else { format!("{across}x{down}") };
    format!("{}@{groups}", plan.pipelines()[call.pipeline].name)
}

/// What a call is given, as the record writes it: `binding:buffer`. A part of a row bears the
/// rank of its token, found by where it starts.
fn given(plan: &Plan, call: &Call, slices: &BTreeMap<&str, &str>) -> String {
    let kernel = &plan.pipelines()[call.pipeline];
    assert_eq!(kernel.slots.len(), call.held.len(), "{}: its bindings", kernel.name);
    let pairs = kernel.slots.iter().zip(&call.held).map(|(slot, held)| {
        let name = match *held {
            Held::Buffer(buffer) => plan.buffers()[buffer].name.clone(),
            Held::Piece { .. } => "kv".to_owned(),
            Held::Zone { buffer, zone } => {
                let buffer = &plan.buffers()[buffer];
                let zone = &buffer.zones[zone];
                let part = slices.get(buffer.name.as_str()).map(|size| number(size));
                if buffer.part == Part::Batch {
                    match zone.name.strip_prefix("place:") {
                        Some(rank) => format!("{}:place@{rank}", buffer.name),
                        None => format!("{}:{}", buffer.name, zone.name),
                    }
                } else if part == Some(zone.bytes) && zone.start % zone.bytes == 0 {
                    format!("{}@{}", buffer.name, zone.start / zone.bytes)
                } else if (zone.start, zone.bytes) == (0, buffer.bytes) {
                    buffer.name.clone()
                } else {
                    format!("{}[{}+{}]", buffer.name, zone.start, zone.bytes)
                }
            }
        };
        format!("{}:{name}", slot.binding)
    });
    format!("{}={}", kernel.name, pairs.collect::<Vec<_>>().join(","))
}

#[test]
fn a_batch_that_the_record_refuses_is_refused_by_its_name() {
    let refused = all(&["refused"]);
    assert!(!refused.is_empty(), "the record refuses the first family");
    for line in refused {
        let (name, batch) = (line[0], number(line[1]));
        with(name, |model| {
            let refusal = Plan::new(model, &chosen(model, Some(batch)), &speaking());
            let refusal = refusal.expect_err("a refusal");
            assert_eq!(refusal.setting(), Some(Setting::BATCH), "{name}, {batch}: {refusal}");
        });
    }
    // A card whose language lacks what the record names serves no batch, and is told its name.
    let language = named(&one(&["needs"]))["language"];
    for name in hybrids() {
        with(name, |model| {
            let refusal = Plan::new(model, &chosen(model, Some(settings().batches[0])), &card());
            let refusal = refusal.expect_err("a refusal");
            assert_eq!(refusal.setting(), Some(Setting::BATCH), "{name}: {refusal}");
            assert!(refusal.to_string().contains(language), "{name}: {refusal}");
        });
    }
}
