//! Scenario h28 of features/hybrid.feature: a text goes through every kind of
//! block of a hybrid model, then one token is chosen and another refused,
//! without asking the system for memory.
//!
//! The crate cannot ask for any: it is built without the standard library
//! and without an allocator. This file shows it at work. For this test
//! program alone, it puts a counter in front of the allocator of the
//! system, as tests/session_allocation.rs does. The counter is the only
//! `unsafe` code of this file: it passes each request on unchanged, and
//! counts those of the thread that asks.
#[path = "support/hybrid_run.rs"]
#[allow(unused_imports)]
mod run;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

use tacosgpu_core::{
    greedy_token, Activation, BySums, Error, GenerationStep, Gguf, GgufError, GgufLimits,
    GreedyRequest, HybridGreedy, HybridSession, HybridWeights,
};

thread_local! {
    /// How many times this thread asked for memory, or for more of it.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

fn count() {
    // A thread that ends has no counter left: its requests are not counted.
    let _ = ASKED.try_with(|asked| asked.set(asked.get() + 1));
}

// SAFETY: each request goes to the allocator of the system as it came, and
// its answer comes back as it is; the counter touches no memory of theirs.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        unsafe { System.realloc(pointer, layout, size) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// What some work gives, and how many times this thread asked for memory
/// while it ran.
fn asked_during<T>(work: impl FnOnce() -> T) -> (usize, T) {
    let before = ASKED.with(Cell::get);
    let found = work();
    (ASKED.with(Cell::get) - before, found)
}

/// The rows that the sessions and the products borrow, with no allocation.
struct Lent {
    first: Vec<f32>,
    second: Vec<f32>,
    state: Vec<f32>,
    greedy_state: Vec<f32>,
    working: Vec<f32>,
    scores: Vec<f32>,
    sums: Vec<f32>,
}

impl Lent {
    fn reset(&mut self) {
        self.first.fill(f32::NAN);
        self.second.fill(f32::NAN);
        self.state.fill(f32::NAN);
        self.greedy_state.fill(f32::NAN);
        self.working.fill(f32::NAN);
        self.scores.fill(f32::NAN);
        self.sums.fill(f32::NAN);
    }
}

/// What the counted work gives, by value so that no borrowed row escapes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Outcome {
    first_tokens: usize,
    chosen: u32,
    refused: Result<(), Error>,
    first_step: GenerationStep,
    second_step: GenerationStep,
    second_tokens: usize,
}

fn work(
    bytes: &[u8],
    index: &mut [usize],
    lent: &mut Lent,
    activation: Activation,
    text: &[u32],
) -> Option<Outcome> {
    let gguf = Gguf::parse(black_box(bytes), &GgufLimits::default(), index).ok()?;
    let weights = HybridWeights::read(&gguf).ok()?;
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let width = shape.embedding();
    let vocabulary = shape.vocabulary();
    let context = text.len() + 1;

    let session_len = configuration.session_len(context).ok()?;
    let working_len = configuration.working_len(context).ok()?;
    let sums_len = configuration.sums_len().ok()?;
    if lent.first.len() != session_len
        || lent.second.len() != session_len
        || lent.state.len() != width
        || lent.greedy_state.len() != width
        || lent.working.len() != working_len
        || lent.scores.len() != vocabulary
        || lent.sums.len() != sums_len
    {
        return None;
    }

    let mut session =
        HybridSession::new(configuration, activation, context, &mut lent.first).ok()?;
    for &token in text {
        let mut by_sums = BySums::new(&mut lent.sums);
        weights
            .advance_with(
                black_box(token),
                &mut session,
                &mut lent.state,
                &mut lent.working,
                &mut by_sums,
            )
            .ok()?;
        weights
            .write_scores_with(
                activation,
                &lent.state,
                &mut lent.working,
                &mut lent.scores,
                &mut by_sums,
            )
            .ok()?;
    }
    let first_tokens = session.tokens();
    let chosen = greedy_token(&lent.scores).ok()?;
    let refused =
        weights.advance(vocabulary as u32, &mut session, &mut lent.state, &mut lent.working);

    let greedy_session =
        HybridSession::new(configuration, activation, context, &mut lent.second).ok()?;
    let stops = weights.stops();
    let request = GreedyRequest { prompt: text, stops: stops.as_slice(), limit: 1 };
    let mut greedy = HybridGreedy::new(
        &weights,
        greedy_session,
        &request,
        &mut lent.greedy_state,
        &mut lent.working,
    )
    .ok()?;
    let first_step = greedy.step(&mut lent.working, &mut lent.scores).ok()?;
    let second_step = greedy.step(&mut lent.working, &mut lent.scores).ok()?;
    let second_tokens = greedy.session().tokens();

    Some(Outcome { first_tokens, chosen, refused, first_step, second_step, second_tokens })
}

#[test]
fn bdd_h28_no_allocation() {
    const WITNESS_LEN: usize = 64;

    for (model, label, record) in run::RECORDS {
        let what = format!("{model} {label}");

        // Étant donné les rangées prêtées et un compteur qui détecte un vecteur
        let bytes = run::file::file(model);
        let text = run::tokens(record, "text");
        let generated = run::tokens(record, "generated");
        let (activation, _) = run::rule(label);

        let required = match Gguf::parse(&bytes, &GgufLimits::default(), &mut []) {
            Err(GgufError::IndexTooSmall { required }) => required,
            other => panic!("{what}: a file needs an index: {:?}", other.err()),
        };
        let mut index = vec![0_usize; required];

        let (width, vocabulary, session_len, working_len, sums_len) = {
            let gguf = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).unwrap();
            let weights = HybridWeights::read(&gguf).unwrap();
            let configuration = weights.configuration();
            let shape = configuration.shape();
            let context = text.len() + 1;
            (
                shape.embedding(),
                shape.vocabulary(),
                configuration.session_len(context).unwrap(),
                configuration.working_len(context).unwrap(),
                configuration.sums_len().unwrap(),
            )
        };

        let mut lent = Lent {
            first: vec![f32::NAN; session_len],
            second: vec![f32::NAN; session_len],
            state: vec![f32::NAN; width],
            greedy_state: vec![f32::NAN; width],
            working: vec![f32::NAN; working_len],
            scores: vec![f32::NAN; vocabulary],
            sums: vec![f32::NAN; sums_len],
        };

        // Uncounted run: the reference outcome, before the counter watches.
        let wanted = work(&bytes, &mut index, &mut lent, activation, &text);
        lent.reset();

        // The witness allocation shows that the counter sees one vector.
        let (seen, vector) = asked_during(|| black_box(vec![0_u8; WITNESS_LEN]));
        assert_eq!((seen, vector.len()), (1, WITNESS_LEN), "{what}: the counter sees one vector");

        // Quand un texte traverse chaque type de bloc, puis qu'un token est choisi
        // et qu'un autre est refusé
        let (asked, done) = asked_during(|| work(&bytes, &mut index, &mut lent, activation, &text));

        // Alors le compteur ne voit aucune demande de mémoire
        assert_eq!(asked, 0, "{what}: no allocation while the text runs");
        assert!(done.is_some(), "{what}: the counted run has an outcome");
        assert_eq!(done, wanted, "{what}: the counted run matches the uncounted one");
        let outcome = match done {
            Some(outcome) => outcome,
            None => unreachable!("{what}: the outcome was checked"),
        };

        assert_eq!(
            outcome.first_tokens,
            text.len(),
            "{what}: the first session holds the whole text"
        );
        assert_eq!(
            outcome.refused,
            Err(Error::RowOutOfRange),
            "{what}: the out-of-vocabulary token is refused"
        );
        assert_eq!(
            outcome.first_step,
            GenerationStep::Token(outcome.chosen),
            "{what}: the first step chooses what the scores chose"
        );
        assert_eq!(
            outcome.second_step,
            GenerationStep::Limit,
            "{what}: the second step spends the quota"
        );
        assert_eq!(
            outcome.second_tokens,
            text.len() + 1,
            "{what}: the second session holds the text and the chosen token"
        );
        if label == "float" {
            assert_eq!(
                outcome.chosen, generated[0],
                "{what}: the chosen token is the recorded one"
            );
        } else {
            // Under `int8` the record is judged through its near ties, which
            // this test cannot do without allocating.
        }
    }
}
