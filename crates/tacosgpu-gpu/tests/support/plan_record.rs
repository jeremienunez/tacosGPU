//! Reads the record of the execution plans, as scripts/gpu_plan.py writes it, with no code of
//! the crate. fixtures/hybrid/GPU_PLAN.md describes the lines.
use std::collections::BTreeMap;

const RECORD: &str = include_str!("../../../../fixtures/hybrid/gpu_plan.tsv");
/// The models of the record, by the name that their lines carry.
pub const DENSE: &str = "1.7b";
pub const HYBRIDS: [&str; 6] = ["a", "b", "2b", "4b", "9b", "27b"];

/// One line, without its kind and its model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The fields that stand alone, in order.
    pub plain: Vec<&'static str>,
    /// Those that are written `name=value`.
    pub named: BTreeMap<&'static str, &'static str>,
}

impl Line {
    fn of(fields: &[&'static str]) -> Self {
        // A kernel, a call or a pair of blocks may hold a `=` of its own after a space.
        let named = |field: &&'static str| {
            field.split_once('=').filter(|(name, _)| !name.contains([' ', ':', '@']))
        };
        let plain = fields.iter().filter(|field| named(field).is_none()).copied();
        Self { plain: plain.collect(), named: fields.iter().filter_map(named).collect() }
    }

    /// The whole number of a field that has a name.
    pub fn count(&self, name: &str) -> u64 {
        let text = self.named.get(name).unwrap_or_else(|| panic!("no field {name}: {self:?}"));
        text.parse().unwrap_or_else(|_| panic!("{name} is no whole number: {text}"))
    }
}

/// The lines of one kind for one model, in the order of the record.
pub fn lines(kind: &str, model: &str) -> Vec<Line> {
    let fields = RECORD.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    let wanted = fields.filter(|fields| fields[0] == kind && fields[1] == model);
    let found: Vec<Line> = wanted.map(|fields| Line::of(&fields[2..])).collect();
    assert!(!found.is_empty(), "the record holds no line {kind} for {model}");
    found
}

/// What the record was written with.
pub fn settings() -> Line {
    let line = RECORD.lines().find(|line| line.starts_with("settings\t")).expect("its settings");
    Line::of(&line.split('\t').collect::<Vec<_>>()[1..])
}

/// The lines of these kinds for one model, as they are written.
pub fn written(kinds: &[&str], model: &str) -> std::collections::BTreeSet<String> {
    let wanted = RECORD.lines().filter(|line| {
        let mut fields = line.split('\t');
        kinds.contains(&fields.next().unwrap_or("")) && fields.next() == Some(model)
    });
    wanted.map(str::to_owned).collect()
}
