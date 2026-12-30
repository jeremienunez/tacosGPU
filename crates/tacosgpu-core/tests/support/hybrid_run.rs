//! A small hybrid model taken through the engine and held to its record of states.
//!
//! `walk` takes tokens through the blocks one at a time, each block with a memory of
//! its own, and keeps every state that a record names. Under `int8` the products go
//! through a `Judge`: the record lists the roundings of a session that sit near a tie,
//! with the level that the reference gave. At such a place, and nowhere else, the
//! engine may give the level beside it; the judge counts it and puts the recorded level
//! back, so that what follows is still judged by the record. docs/HYBRID.md says why.
//! With no near tie to watch, a judge changes nothing.
#![allow(dead_code)]

#[path = "hybrid_file.rs"]
pub mod file;
#[path = "hybrid_parts.rs"]
pub mod parts;

use std::collections::{HashMap, HashSet};
use tacosgpu_core::{greedy_token, Activation, BlockKind, Error, Gguf, GgufError, GgufLimits};
use tacosgpu_core::{GenerationStep, GreedyRequest, HybridGreedy, HybridSession, ModelRefusal};
use tacosgpu_core::{HybridWeights, Mixer, MixerWeights, Ptq1Matrix, TableProduct};

/// The records of states: the model, the activation rule, the record.
pub const RECORDS: [(&str, &str, &str); 4] = [
    ("a", "float", include_str!("../../../../fixtures/hybrid/a_float.tsv")),
    ("a", "int8/32", include_str!("../../../../fixtures/hybrid/a_int8.tsv")),
    ("b", "float", include_str!("../../../../fixtures/hybrid/b_float.tsv")),
    ("b", "int8/32", include_str!("../../../../fixtures/hybrid/b_int8.tsv")),
];
/// The whole steps of an 8-bit rounding, on each side of zero.
const LEVELS: f64 = 127.0;

/// The rule of a record, and the size of the groups that it rounds.
pub fn rule(label: &str) -> (Activation, usize) {
    match label.strip_prefix("int8/") {
        Some(group) => {
            let group = group.parse().unwrap();
            (Activation::Int8 { group }, group)
        }
        None => (Activation::Float, 1),
    }
}

/// The tokens of a line of a record: `text`, `choices` or `generated`.
pub fn tokens(record: &str, kind: &str) -> Vec<u32> {
    let line = parts::lines(record, kind);
    line[0][0].split(',').map(|token| token.parse().unwrap()).collect()
}

/// Open the directory of a file and give it to `with`. `whole` asks that the bytes hold
/// every payload; without it, a payload that the bytes end before is only found missing
/// when it is asked for.
pub fn opened<R>(bytes: &[u8], whole: bool, with: impl FnOnce(&Gguf<'_, '_>) -> R) -> R {
    let limits = GgufLimits::default();
    let required = match Gguf::parse_directory(bytes, &limits, &mut []) {
        Err(GgufError::IndexTooSmall { required }) => required,
        other => panic!("a file needs an index: {:?}", other.err()),
    };
    let mut index = vec![0; required];
    let gguf = if whole {
        Gguf::parse(bytes, &limits, &mut index).expect("a file")
    } else {
        Gguf::parse_directory(bytes, &limits, &mut index).expect("a directory")
    };
    with(&gguf)
}

/// Read the weights of a whole file, or why they are refused, and give that to `with`.
pub fn read<R>(
    bytes: &[u8],
    with: impl FnOnce(Result<&HybridWeights<'_, '_>, ModelRefusal>) -> R,
) -> R {
    opened(bytes, true, |gguf| with(HybridWeights::read(gguf).as_ref().map_err(|refusal| *refusal)))
}

/// Why the weights of a file are refused when the bytes may end before its last payload.
pub fn cut_refusal(bytes: &[u8]) -> Option<ModelRefusal> {
    opened(bytes, false, |gguf| HybridWeights::read(gguf).err())
}

/// Read the weights of a whole file and give them to `with`.
pub fn weights<R>(bytes: &[u8], with: impl FnOnce(&HybridWeights<'_, '_>) -> R) -> R {
    read(bytes, |weights| with(weights.expect("the weights of a small model")))
}

/// Why the weights of a file are refused, if they are.
pub fn refusal(bytes: &[u8]) -> Option<ModelRefusal> {
    read(bytes, |weights| weights.err())
}

/// The near ties of a record: for each rounded row, the level of each listed place.
#[derive(Default)]
pub struct Near(HashMap<String, HashMap<usize, i32>>);

impl Near {
    pub fn of(record: &str) -> Self {
        let mut rows = HashMap::new();
        for line in parts::lines(record, "near") {
            let listed: HashMap<usize, i32> = match line[2] {
                "-" => HashMap::new(),
                listed => listed
                    .split(',')
                    .map(|one| one.split_once(':').unwrap())
                    .map(|(place, level)| (place.parse().unwrap(), level.parse().unwrap()))
                    .collect(),
            };
            assert_eq!(listed.len(), line[1].parse::<usize>().unwrap(), "near {}", line[0]);
            rows.insert(line[0].to_string(), listed);
        }
        Self(rows)
    }

    pub fn listed(&self) -> usize {
        self.0.values().map(HashMap::len).sum()
    }
}

/// The rounded row that each table of the model receives, by the place of its bytes
/// in the file: the names of the lines `near`. The first table of the first block comes
/// first: a token starts when it is asked for.
pub fn sites(weights: &HybridWeights<'_, '_>) -> Vec<(usize, String)> {
    let at = |table: Ptq1Matrix<'_>| table.packed_bytes().as_ptr() as usize;
    let mut sites = Vec::new();
    for block in 0..weights.configuration().shape().blocks() {
        let own = weights.block(block).unwrap();
        let (entered, left) = match own.mixer {
            MixerWeights::Recurrent(mixer) => (vec![mixer.projection, mixer.gate], mixer.output),
            MixerWeights::Attention(mixer) => {
                (vec![mixer.queries, mixer.keys, mixer.values], mixer.output)
            }
        };
        sites.extend(entered.into_iter().map(|table| (at(table), format!("entered.{block}"))));
        sites.push((at(left), format!("left.{block}")));
        sites.push((at(own.after.gate), format!("fed.{block}")));
        sites.push((at(own.after.up), format!("fed.{block}")));
        sites.push((at(own.after.down), format!("widened.{block}")));
    }
    sites.push((at(weights.output()), "scored".into()));
    sites
}

/// A product under watch: see the head of this file. `inner` computes. The judge knows
/// each table by the place of its bytes, and counts the tokens as they start.
pub struct Judge<'n, P> {
    near: &'n Near,
    sites: Vec<(usize, String)>,
    group: usize,
    inner: P,
    started: usize,
    /// Past this many tokens the text is no longer the one of the record: nothing is
    /// watched any more.
    watched: usize,
    met: HashSet<(String, usize)>,
    /// The listed roundings where the engine gave the level beside the recorded one.
    pub beside: Vec<(String, usize)>,
}

impl<'n, P> Judge<'n, P> {
    pub fn new(near: &'n Near, weights: &HybridWeights<'_, '_>, group: usize, inner: P) -> Self {
        let (sites, met) = (sites(weights), HashSet::new());
        Self { near, sites, group, inner, started: 0, watched: usize::MAX, met, beside: Vec::new() }
    }

    /// Watch the first `tokens` tokens only: the text leaves the record after them.
    pub fn watching(mut self, tokens: usize) -> Self {
        self.watched = tokens;
        self
    }

    /// The listed roundings that a product has received so far.
    pub fn met(&self) -> usize {
        self.met.len()
    }
}

impl<'a, P: TableProduct<'a>> TableProduct<'a> for Judge<'_, P> {
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        let at = table.packed_bytes().as_ptr() as usize;
        let site = self.sites.iter().position(|(place, _)| *place == at).expect("a known table");
        self.started += usize::from(site == 0);
        let (token, name) = (self.started - 1, &self.sites[site].1);
        let listed = self.near.0.get(name).filter(|_| token < self.watched);
        let Some(listed) = listed else {
            return self.inner.product(table, input, output);
        };
        let (width, mut row) = (input.len(), input.to_vec());
        for (&place, &level) in listed.iter().filter(|(&place, _)| place / width == token) {
            let at = place % width;
            let part = &input[at - at % self.group..][..self.group];
            let peak = part.iter().fold(0.0_f64, |peak, value| peak.max(f64::from(value.abs())));
            let step = peak / LEVELS;
            let found = (f64::from(input[at]) / step).round() as i32;
            assert!((found - level).abs() <= 1, "{name}, place {place}: {found} for {level}");
            // A row that two tables receive is one rounding: it is counted once.
            if self.met.insert((name.clone(), place)) && found != level {
                self.beside.push((name.clone(), place));
            }
            row[at] = (f64::from(level) * step) as f32;
        }
        self.inner.product(table, &row, output)
    }
}

/// What a walk keeps, under the names of a record of states.
#[derive(Default)]
pub struct Trace {
    pub lookup: Vec<f32>,
    pub blocks: Vec<Vec<f32>>,
    pub last: Vec<f32>,
    pub scores: Vec<f32>,
    pub choices: Vec<u32>,
    /// The memory of each block after `kept` tokens.
    pub memories: Vec<Vec<f32>>,
}

/// The memory that a block keeps for a session of `context` tokens, at zero.
pub fn memory(weights: &HybridWeights<'_, '_>, block: usize, context: usize) -> Vec<f32> {
    let configuration = weights.configuration();
    let (shape, heads) = (configuration.recurrent(), configuration.attention());
    let len = match configuration.block_kind(block).unwrap() {
        BlockKind::Recurrent => {
            (shape.kernel() - 1) * shape.projected_len() + shape.state() * shape.inner_len()
        }
        BlockKind::Attention => 2 * heads.key_len() * context,
    };
    vec![0.0; len]
}

/// Take `tokens` through the blocks one at a time, each block with a memory of its own,
/// cut for the trained context.
pub fn walk<'a, P: TableProduct<'a>>(
    weights: &HybridWeights<'a, '_>,
    activation: Activation,
    tokens: &[u32],
    kept: usize,
    judge: &mut Judge<'_, P>,
) -> Trace {
    let context = weights.configuration().shape().trained_context();
    walk_in(weights, activation, tokens, kept, context, judge)
}

/// The same, with memories cut for a context of the caller's: a real file is trained for
/// more tokens than a machine holds.
pub fn walk_in<'a, P: TableProduct<'a>>(
    weights: &HybridWeights<'a, '_>,
    activation: Activation,
    tokens: &[u32],
    kept: usize,
    context: usize,
    judge: &mut Judge<'_, P>,
) -> Trace {
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let mut memories: Vec<Vec<f32>> =
        (0..shape.blocks()).map(|block| memory(weights, block, context)).collect();
    let mut trace = Trace { blocks: vec![Vec::new(); shape.blocks()], ..Trace::default() };
    let mut state = vec![0.0; shape.embedding()];
    let mut last = vec![0.0; shape.embedding()];
    let mut working = vec![0.0; configuration.working_len(context).unwrap()];
    let mut scores = vec![0.0; shape.vocabulary()];
    for (place, &token) in tokens.iter().enumerate() {
        weights.lookup(token, &mut state).unwrap();
        trace.lookup.extend(&state);
        let mut mixer = Mixer::with(configuration, activation, &mut *judge);
        for (block, memory) in memories.iter_mut().enumerate() {
            let own = weights.block(block).unwrap();
            mixer.block(&own, place, &mut state, memory, &mut working).unwrap();
            trace.blocks[block].extend(&state);
        }
        weights.write_last(&state, &mut last, &mut working).unwrap();
        trace.last.extend(&last);
        weights.write_scores_with(activation, &state, &mut working, &mut scores, judge).unwrap();
        trace.scores.extend(&scores);
        trace.choices.push(greedy_token(&scores).unwrap());
        if place + 1 == kept {
            trace.memories = memories.clone();
        }
    }
    trace
}

/// One block alone: `entries` holds the state that enters it at each token, and the
/// result the state that leaves it. Its memory starts at zero and is cut for `context`.
pub fn block_alone<'a, P: TableProduct<'a>>(
    weights: &HybridWeights<'a, '_>,
    activation: Activation,
    block: usize,
    entries: &[f32],
    context: usize,
    judge: &mut Judge<'_, P>,
) -> Vec<f32> {
    let configuration = weights.configuration();
    let width = configuration.shape().embedding();
    let mut memory = memory(weights, block, context);
    let mut working = vec![0.0; configuration.working_len(context).unwrap()];
    let own = weights.block(block).unwrap();
    let mut left = Vec::with_capacity(entries.len());
    for (place, entry) in entries.chunks_exact(width).enumerate() {
        let mut state = entry.to_vec();
        let mut mixer = Mixer::with(configuration, activation, &mut *judge);
        mixer.block(&own, place, &mut state, &mut memory, &mut working).unwrap();
        left.extend(&state);
    }
    left
}

/// The rows that a generation borrows, for one context.
pub struct Rows {
    pub session: Vec<f32>,
    pub state: Vec<f32>,
    pub working: Vec<f32>,
    pub scores: Vec<f32>,
}

impl Rows {
    pub fn new(weights: &HybridWeights<'_, '_>, context: usize) -> Self {
        let configuration = weights.configuration();
        Self {
            session: vec![0.0; configuration.session_len(context).unwrap()],
            state: vec![0.0; configuration.shape().embedding()],
            working: vec![0.0; configuration.working_len(context).unwrap()],
            scores: vec![0.0; configuration.shape().vocabulary()],
        }
    }
}

/// Ask for tokens one at a time, in lent rows, until the generation stops: the tokens,
/// and why. The products go through a judge of the near ties of the record, for the
/// first `watched` tokens of the session.
pub fn generate_in(
    weights: &HybridWeights<'_, '_>,
    record: &str,
    rows: &mut Rows,
    request: &GreedyRequest<'_>,
    watched: usize,
) -> (Vec<u32>, GenerationStep) {
    let (configuration, near) = (weights.configuration(), Near::of(record));
    let (activation, group) = rule(parts::lines(record, "activation")[0][0]);
    let mut judge = Judge::new(&near, weights, group, tacosgpu_core::Direct).watching(watched);
    let context = (0..=configuration.shape().trained_context())
        .find(|&context| configuration.session_len(context).ok() == Some(rows.session.len()))
        .expect("rows cut for a context of the model");
    let session =
        HybridSession::new(configuration, activation, context, &mut rows.session).unwrap();
    let (state, working, scores) = (&mut rows.state, &mut rows.working, &mut rows.scores);
    let mut greedy =
        HybridGreedy::new_with(weights, session, request, state, working, &mut judge).unwrap();
    let mut found = Vec::new();
    loop {
        match greedy.step_with(working, scores, &mut judge).unwrap() {
            GenerationStep::Token(token) => found.push(token),
            stop => {
                // A stop is said again as often as it is asked.
                assert_eq!(greedy.step(working, scores), Ok(stop));
                assert_eq!(greedy.session().tokens(), request.prompt.len() + found.len());
                return (found, stop);
            }
        }
    }
}

/// The same in rows of its own, the whole session under watch.
pub fn generated(
    weights: &HybridWeights<'_, '_>,
    record: &str,
    context: usize,
    request: &GreedyRequest<'_>,
) -> (Vec<u32>, GenerationStep) {
    generate_in(weights, record, &mut Rows::new(weights, context), request, usize::MAX)
}

/// A product that counts its calls.
pub struct Counted<P> {
    pub calls: usize,
    pub inner: P,
}

impl<'a, P: TableProduct<'a>> TableProduct<'a> for Counted<P> {
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        self.calls += 1;
        self.inner.product(table, input, output)
    }
}
