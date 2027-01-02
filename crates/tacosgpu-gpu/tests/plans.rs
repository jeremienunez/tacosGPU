//! The plan of every pinned model, written as the record writes it, line by line. The record
//! comes from scripts/gpu_plan.py, which shares no code with the crate.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use pinned_models::hybrid::fields;
use pinned_models::{card, choices, models, record, with, INT8};
use plan_record::{lines, written, DENSE};
use std::collections::{BTreeMap, BTreeSet};
use tacosgpu_core::{Activation, KvStorage};
use tacosgpu_gpu::{Attention, Call, Choices, Constant, Held, Limit, Model, Part, Plan, Step};

/// A plan, and the name that its model bears in the record.
struct Written<'a> {
    name: &'a str,
    plan: &'a Plan,
    choices: &'a Choices,
}

impl Written<'_> {
    fn line(&self, kind: &str, fields: &[String]) -> String {
        [&[kind.to_owned(), self.name.to_owned()], fields].concat().join("\t")
    }

    /// The name of a kernel in a list of calls: a row takes the form that the rule of the plan
    /// gives it.
    fn kernel(&self, call: &Call) -> &str {
        match self.plan.pipelines()[call.pipeline].name.as_str() {
            "sums" => "pack",
            name => name,
        }
    }

    fn call(&self, call: &Call) -> String {
        let [across, down] = call.groups;
        let groups = if down == 1 { across.to_string() } else { format!("{across}x{down}") };
        format!("{}@{groups}", self.kernel(call))
    }

    fn bound(&self, call: &Call) -> String {
        let slots = &self.plan.pipelines()[call.pipeline].slots;
        assert_eq!(slots.len(), call.held.len(), "{}: its bindings", self.kernel(call));
        let pairs = slots.iter().zip(&call.held).map(|(slot, held)| {
            let name = match *held {
                Held::Buffer(buffer) => self.plan.buffers()[buffer].name.clone(),
                Held::Zone { buffer, zone } => {
                    let buffer = &self.plan.buffers()[buffer];
                    format!("{}:{}", buffer.name, in_block(&buffer.zones[zone].name))
                }
                Held::Piece { .. } => "kv".to_owned(),
            };
            format!("{}:{name}", slot.binding)
        });
        format!("{}={}", self.kernel(call), pairs.collect::<Vec<_>>().join(","))
    }

    /// The buffers by their names, without their blocks: those that follow the context apart.
    fn buffers(&self) -> Vec<String> {
        let mut sorts: BTreeMap<&str, (&str, usize, u64)> = BTreeMap::new();
        for buffer in self.plan.buffers() {
            let part = match buffer.part {
                Part::Weights => "weights",
                Part::Memories => "memories",
                Part::Working => "working",
                Part::Sent => "sent",
                Part::Batch => unreachable!("a plan without a batch has none"),
                Part::Readers => "readers",
                Part::Angles | Part::Text => continue,
            };
            let sort = sorts.entry(&buffer.name).or_insert((part, 0, buffer.bytes));
            sort.1 += 1;
            assert_eq!((sort.0, sort.2), (part, buffer.bytes), "{}", buffer.full_name());
        }
        let line = |(name, (part, count, bytes)): (&str, (&str, usize, u64))| {
            let fields =
                [format!("part={part}"), format!("count={count}"), format!("bytes={bytes}")];
            self.line("buffer", &[&[name.to_owned()], &fields[..]].concat())
        };
        sorts.into_iter().map(line).collect()
    }

    /// The buffers that hold several rows: each of these once, by its name in a block, in the
    /// order where they stand. The line of one that follows the context says which.
    fn zones(&self) -> Vec<String> {
        let shared = self.plan.buffers().iter().filter(|buffer| !buffer.zones.is_empty());
        let line = |buffer: &tacosgpu_gpu::Buffer| {
            let mut fields = vec![buffer.name.clone()];
            fields.extend((buffer.part == Part::Text).then(|| self.choices.context.to_string()));
            for zone in &buffer.zones {
                let field = format!("{}={}", in_block(&zone.name), zone.bytes);
                if !fields.contains(&field) {
                    fields.push(field);
                }
            }
            self.line("zones", &fields)
        };
        shared.map(line).collect()
    }

    fn kernels(&self) -> Vec<String> {
        let constant = |&(name, value): &(&str, Constant)| match (name, value) {
            ("CONTEXT", Constant::Count(places)) if places == self.choices.context => {
                "CONTEXT=context".to_owned()
            }
            (_, Constant::Count(count)) => format!("{name}={count}"),
            (_, Constant::Float(float)) => format!("{name}={:08x}", float.to_bits()),
        };
        let line = |kernel: &tacosgpu_gpu::Pipeline| {
            let mut fields = vec![
                kernel.name.clone(),
                format!("lanes={}", kernel.lanes),
                format!("memory={}", kernel.memory),
                format!("bindings={}", kernel.slots.len()),
            ];
            fields.extend(kernel.constants.iter().map(constant));
            self.line("kernel", &fields)
        };
        self.plan.pipelines().iter().map(line).collect()
    }

    /// The calls of a token and what they are given, part by part.
    fn work(&self) -> Vec<String> {
        let (work, mut out) = (self.plan.work(), Vec::new());
        let mut part = |name: &str, steps: &[Step<Call>]| {
            let (mut calls, mut bound) = (Vec::new(), Vec::new());
            for step in steps {
                let call = match step {
                    Step::Once(call) | Step::Pieces(call) => call,
                    Step::Attention(Attention { whole, score, share, mix }) => {
                        let pieces = [score, share, mix].map(|call| self.bound(call)).join(" ");
                        out.push(self.line("binds", &["pieces".to_owned(), pieces]));
                        whole
                    }
                };
                calls.push(self.call(call));
                bound.push(self.bound(call));
            }
            out.push(self.line("calls", &[name.to_owned(), calls.join(" ")]));
            out.push(self.line("binds", &[name.to_owned(), bound.join(" ")]));
        };
        part("start", &work.start);
        for (block, steps) in work.blocks.iter().enumerate() {
            if self.name == DENSE {
                part("block", steps);
                continue;
            }
            // The second norm of a block opens its feed-forward layer.
            let norms = steps.iter().enumerate().filter(
                |(_, step)| matches!(step, Step::Once(call) if self.kernel(call) == "norm"),
            );
            let (mixer, feed_forward) = steps.split_at(norms.map(|(at, _)| at).nth(1).unwrap());
            let keeps = self.plan.places().blocks.contains(&block);
            part(if keeps { "attention" } else { "recurrent" }, mixer);
            part("feed_forward", feed_forward);
        }
        part("choice", &work.choice);
        part("no_choice", &work.no_choice);
        out
    }

    /// The limits but those of sizes, which the keys and values have a part in.
    fn limits(&self) -> String {
        let asked: BTreeMap<&str, u64> =
            self.plan.limits().iter().map(|&(limit, value)| (limit.name(), value)).collect();
        let asked = |limit: Limit| asked[limit.name()];
        let largest = self.plan.buffers().iter().map(|buffer| buffer.bytes).max().unwrap();
        assert_eq!(asked(Limit::GroupLanes), asked(Limit::LanesOnAxis));
        let places = self.plan.places();
        let piece = places.bytes_of(places.most.min(places.whole));
        assert_eq!(asked(Limit::BufferSize), largest.max(piece), "{}", self.name);
        self.line(
            "limits",
            &[
                format!("binding={largest}"),
                format!("groups={}", asked(Limit::GroupsOnAxis)),
                format!("lanes={}", asked(Limit::GroupLanes)),
                format!("memory={}", asked(Limit::GroupMemory)),
                format!("bindings={}", asked(Limit::Bindings)),
            ],
        )
    }

    fn place(&self) -> String {
        let places = self.plan.places();
        let fields = [
            // The record has the bytes of one place.
            format!("bytes={}", places.bytes / places.step),
            format!("blocks={}", places.blocks.len()),
            format!("step={}", places.step),
            format!("piece={}", places.most),
        ];
        self.line("place", &fields)
    }

    fn context(&self) -> String {
        let mut fields = vec![self.choices.context.to_string()];
        let follows = |part: Part| matches!(part, Part::Angles | Part::Text);
        let own = self.plan.buffers().iter().filter(|buffer| follows(buffer.part));
        fields.extend(own.map(|buffer| format!("{}={}", buffer.name, buffer.bytes)));
        fields.push(format!("fixed={}", self.plan.fixed().unwrap()));
        fields.push(format!("whole={}", self.plan.whole().unwrap()));
        self.line("context", &fields)
    }
}

/// The name of a row in its block.
fn in_block(name: &str) -> &str {
    name.strip_prefix("blk.").and_then(|name| name.split_once('.')).map_or(name, |(_, own)| own)
}

/// Every line of one model, over the contexts of the record and the rules of its kernels.
fn computed(name: &str, model: &dyn Model) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let rules = [INT8, Activation::Float];
    let rules = if name == DENSE { &rules[..] } else { &rules[..1] };
    for line in lines("context", name) {
        for &activation in rules {
            let context = line.plain[0].parse().unwrap();
            let choices = Choices { activation, ..choices(model, context) };
            let plan = Plan::new(model, &choices, &card());
            let plan = plan.unwrap_or_else(|refusal| panic!("{name}, {context}: {refusal}"));
            let text = Written { name, plan: &plan, choices: &choices };
            out.extend(text.buffers());
            out.extend(text.zones());
            out.extend(text.kernels());
            out.extend(text.work());
            out.extend([text.place(), text.context()]);
            if context == model.context() {
                out.insert(text.limits());
            }
            whole_is_counted(name, &plan);
            pieces_in_order(name, &plan);
            token_in_order(&text);
            if name != DENSE {
                weights_are_tensors(name, &plan);
            }
        }
    }
    if name != DENSE {
        out.extend(pages(name, model));
    }
    out
}

/// What the formats in pages take, at the context that the file declares.
fn pages(name: &str, model: &dyn Model) -> Vec<String> {
    let kept = |kv_format: KvStorage| {
        let choices = Choices { kv_format, ..choices(model, model.context()) };
        let plan = Plan::new(model, &choices, &card());
        let plan = plan.unwrap_or_else(|refusal| panic!("{name}, {kv_format:?}: {refusal}"));
        whole_is_counted(name, &plan);
        let fields = [
            kv_format.name().to_owned(),
            format!("step={}", plan.places().step),
            format!("bytes={}", plan.places().bytes),
            format!("fixed={}", plan.fixed().unwrap()),
            format!("whole={}", plan.whole().unwrap()),
        ];
        Written { name, plan: &plan, choices: &choices }.line("pages", &fields)
    };
    [KvStorage::H4, KvStorage::H2].map(kept).into()
}

/// The total is the sum of the buffers and of the keys and values, and no call is given a
/// buffer that the plan does not count, nor is a buffer or a zone counted that no call is given.
fn whole_is_counted(name: &str, plan: &Plan) {
    let buffers: u64 = plan.buffers().iter().map(|buffer| buffer.bytes).sum();
    let places = plan.places();
    let texts = places.bytes_of(places.whole) * places.blocks.len() as u64;
    assert_eq!(plan.whole(), Ok(buffers + texts), "{name}");
    let mut given = vec![false; plan.buffers().len()];
    let mut zones: Vec<_> =
        plan.buffers().iter().map(|buffer| vec![false; buffer.zones.len()]).collect();
    for held in plan.work().calls().flat_map(|call| &call.held) {
        match *held {
            Held::Buffer(buffer) => given[buffer] = true,
            Held::Zone { buffer, zone } => (given[buffer], zones[buffer][zone]) = (true, true),
            Held::Piece { block, .. } => assert!(places.blocks.contains(&block), "{name}"),
        }
    }
    assert!(zones.iter().flatten().all(|&given| given), "{name}: {zones:?}");
    for (buffer, given) in plan.buffers().iter().zip(given) {
        // The host reads these back: no kernel is given them.
        assert_eq!(given, buffer.part != Part::Readers, "{name}: {}", buffer.full_name());
    }
}

/// A token over a text that each block holds in its own count of pieces. The last piece
/// receives it. In the place of one call of attention, every piece is scored, the scores are
/// shared once, then every piece is mixed.
fn pieces_in_order(name: &str, plan: &Plan) {
    let pieces = |block: usize| 1 + block % 3;
    let calls = plan.token(pieces, true);
    let found = calls.iter().filter_map(|call| {
        let kernel = plan.pipelines()[call.pipeline].entry.name;
        let piece = call.held.iter().find_map(|held| match *held {
            Held::Piece { block, piece } => Some((block, piece)),
            _ => None,
        });
        (piece.is_some() || kernel == "share").then_some((kernel, piece))
    });
    let mut wanted = Vec::new();
    for &block in &plan.places().blocks {
        let last = pieces(block) - 1;
        let every = |kernel| (0..=last).map(move |piece| (kernel, Some((block, piece))));
        wanted.push((if name == DENSE { "positions" } else { "keys" }, Some((block, last))));
        if last == 0 {
            wanted.extend(every("attention"));
        } else {
            wanted.extend(every("score").chain([("share", None)]).chain(every("mix")));
        }
    }
    assert_eq!(found.collect::<Vec<_>>(), wanted, "{name}");
}

/// A token runs the start, the parts of each block by its kind, then one of the two ends: when
/// the scores choose the next token, or when it is known. The blocks come in their order, each
/// with its own buffers.
fn token_in_order(text: &Written<'_>) {
    let (name, plan) = (text.name, text.plan);
    let of = |kind| match kind {
        'R' => &["recurrent", "feed_forward"][..],
        'A' => &["attention", "feed_forward"],
        other => panic!("{name}: a block of kind {other}"),
    };
    let blocks: Vec<&[&str]> = match name {
        DENSE => vec![&["block"]; lines("place", name)[0].count("blocks") as usize],
        _ => fields(record(name), "kinds")[0][1].chars().map(of).collect(),
    };
    let recorded: BTreeMap<&str, &str> =
        lines("calls", name).iter().map(|line| (line.plain[0], line.plain[1])).collect();
    for (chosen, end) in [(true, "choice"), (false, "no_choice")] {
        let mut parts = vec!["start"];
        parts.extend(blocks.iter().copied().flatten());
        parts.push(end);
        let wanted: Vec<&str> = parts.iter().flat_map(|part| recorded[part].split(' ')).collect();
        let calls = plan.token(|_| 1, chosen);
        assert_eq!(calls.iter().map(|call| text.call(call)).collect::<Vec<_>>(), wanted, "{name}");
        let given = calls.iter().flat_map(|call| &call.held).filter_map(|held| match *held {
            Held::Buffer(buffer) => plan.buffers()[buffer].block,
            Held::Zone { .. } | Held::Piece { .. } => None,
        });
        let mut given: Vec<usize> = given.collect();
        given.dedup();
        assert_eq!(given, (0..blocks.len()).collect::<Vec<_>>(), "{name}: {end}");
    }
}

/// The weights of a hybrid bear the names of the tensors of its file, each with its block. The
/// signs of a rotation are no tensor.
fn weights_are_tensors(name: &str, plan: &Plan) {
    let weights = plan.buffers().iter().filter(|buffer| buffer.part == Part::Weights);
    let names = weights.map(tacosgpu_gpu::Buffer::full_name);
    let named: BTreeSet<String> = names
        .filter(|name| !name.starts_with("rotation:"))
        .map(|name| name.split(':').next().unwrap().to_owned())
        .collect();
    let tensors = fields(record(name), "tensor").into_iter().map(|line| line[0].to_owned());
    assert_eq!(named, tensors.collect(), "{name}");
}

/// The record and the plans hold the same lines: none is missing on either side.
#[test]
fn bdd_w117_plan_sizes() {
    for name in models() {
        let (wanted, found) = (written(name), with(name, |model| computed(name, model)));
        let missing: Vec<_> = wanted.difference(&found).collect();
        let added: Vec<_> = found.difference(&wanted).collect();
        assert!(
            missing.is_empty() && added.is_empty(),
            "{name}\n  recorded:\n{missing:#?}\n  computed:\n{added:#?}"
        );
        println!("{name}: {} lines", wanted.len());
    }
}
