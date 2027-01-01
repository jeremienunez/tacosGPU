//! The plan of every pinned model, written as the record writes it, line by line. The record
//! comes from scripts/gpu_plan.py, which shares no code with the crate.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use pinned_models::{card, choices, with, INT8};
use plan_record::{lines, written, DENSE, HYBRIDS};
use std::collections::{BTreeMap, BTreeSet};
use tacosgpu_core::Activation;
use tacosgpu_gpu::{Attention, Call, Choices, Constant, Held, Limit, Model, Part, Plan, Step};

/// What a plan says of a model: how the text grows is not its business.
const KINDS: [&str; 7] = ["buffer", "kernel", "calls", "binds", "limits", "place", "context"];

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

    /// The name of a kernel in a list of calls: the 1.7B packs by the rule of the plan.
    fn kernel(&self, call: &Call) -> &str {
        match self.plan.pipelines()[call.pipeline].name.as_str() {
            "quantize" | "prepareF32" => "pack",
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
                Held::Buffer(buffer) | Held::Zone { buffer, .. } => {
                    &self.plan.buffers()[buffer].name
                }
                Held::Piece { .. } => "kv",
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

    fn kernels(&self) -> Vec<String> {
        let integer = u64::from(self.choices.activation == INT8);
        let constant = |&(name, value): &(&str, Constant)| match (name, value) {
            ("CONTEXT", Constant::Count(places)) if places == self.choices.context => {
                "CONTEXT=context".to_owned()
            }
            ("INTEGER", Constant::Count(rule)) if rule == integer => {
                "INTEGER=activation".to_owned()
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
                    Step::Once(call) => call,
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
        let piece = places.most.min(places.whole) * places.bytes;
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
            format!("bytes={}", places.bytes),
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
            out.extend(text.kernels());
            out.extend(text.work());
            out.extend([text.place(), text.context()]);
            if context == model.context() {
                out.insert(text.limits());
            }
        }
    }
    out
}

#[test]
fn every_line_of_the_record_is_computed_from_the_file() {
    for name in [DENSE].into_iter().chain(HYBRIDS) {
        let (wanted, found) = (written(&KINDS, name), with(name, |model| computed(name, model)));
        let missing: Vec<_> = wanted.difference(&found).collect();
        let added: Vec<_> = found.difference(&wanted).collect();
        assert!(
            missing.is_empty() && added.is_empty(),
            "{name}\n  recorded:\n{missing:#?}\n  computed:\n{added:#?}"
        );
        println!("{name}: {} lines", wanted.len());
    }
}
