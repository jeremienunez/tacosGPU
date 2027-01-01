//! Where a text stops: the rule of the sessions of the core, over an executor that gives its
//! tokens by handfuls and decides nothing.
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use small_files::file;
use small_files::hybrid::{generate_in, tokens, weights, Rows, RECORDS};
use std::collections::BTreeSet;
use tacosgpu_core::{Error, GenerationStep, GreedyRequest, HybridWeights};
use tacosgpu_gpu::{Answer, Executor, Trouble};

/// An executor that gives these tokens, by handfuls of these sizes in turn.
struct Scripted {
    context: u64,
    vocabulary: u64,
    choices: Vec<u32>,
    handfuls: Vec<usize>,
    /// The prompts that it received, and the tokens that it may be asked for after each.
    started: Vec<(Vec<u32>, usize)>,
    /// The tokens that it gave after the last prompt, and how many times it was asked.
    given: usize,
    asked: usize,
    /// Whether it may give more tokens than are left to choose.
    greedy: bool,
}

impl Scripted {
    fn new(context: u64, vocabulary: u64, choices: &[u32], handfuls: &[usize]) -> Self {
        let (choices, handfuls) = (choices.to_vec(), handfuls.to_vec());
        let (started, given, asked, greedy) = (Vec::new(), 0, 0, false);
        Self { context, vocabulary, choices, handfuls, started, given, asked, greedy }
    }
}

impl Executor for Scripted {
    fn context(&self) -> u64 {
        self.context
    }

    fn vocabulary(&self) -> u64 {
        self.vocabulary
    }

    fn start(&mut self, prompt: &[u32], most: usize, _: &dyn Fn() -> bool) -> Result<(), Trouble> {
        self.started.push((prompt.to_vec(), most));
        (self.given, self.asked) = (0, 0);
        Ok(())
    }

    fn next(&mut self, tokens: &mut Vec<u32>) -> Result<(), Trouble> {
        let left = self.started.last().expect("a prompt first").1 - self.given;
        let handful = self.handfuls[self.asked % self.handfuls.len()];
        let count = if self.greedy { handful } else { handful.min(left) };
        tokens.extend(&self.choices[self.given..self.given + count]);
        self.given += count;
        self.asked += 1;
        Ok(())
    }
}

/// Every token of an answer, and how it ended.
fn answered(
    executor: &mut Scripted,
    request: &GreedyRequest<'_>,
) -> (Vec<u32>, Result<GenerationStep, Trouble>) {
    let mut tokens = Vec::new();
    let mut answer = match Answer::new(executor, request, &|| false) {
        Ok(answer) => answer,
        Err(trouble) => return (tokens, Err(trouble)),
    };
    loop {
        match answer.step() {
            Ok(GenerationStep::Token(token)) => tokens.push(token),
            end => {
                assert_eq!(answer.step(), end, "an end is said again");
                return (tokens, end);
            }
        }
    }
}

/// The same request in a session of the core, on the processor.
fn in_the_core(
    weights: &HybridWeights<'_, '_>,
    record: &str,
    context: usize,
    request: &GreedyRequest<'_>,
) -> (Vec<u32>, GenerationStep) {
    generate_in(weights, record, &mut Rows::new(weights, context), request, 0)
}

#[test]
fn a_text_of_model_a_stops_where_the_core_stops_it() {
    stops_as_the_core("a");
}

#[test]
fn a_text_of_model_b_stops_where_the_core_stops_it() {
    stops_as_the_core("b");
}

/// The same answers as a session of the core, for a model and every way to stop.
fn stops_as_the_core(name: &str) {
    let records = RECORDS.iter().find(|(model, rule, _)| (*model, *rule) == (name, "int8/32"));
    let record = records.expect("the record of this model").2;
    let (limit, eos, full) =
        (GenerationStep::Limit, GenerationStep::Eos, GenerationStep::ContextFull);
    weights(&file(name), |weights| {
        let shape = weights.configuration().shape();
        let (declared, vocabulary) = (shape.trained_context(), shape.vocabulary() as u64);
        // Five tokens of a text whose nine choices are all different: each may end it.
        let text = tokens(record, "text");
        let chosen = |prompt: &[u32]| {
            let all = GreedyRequest { prompt, stops: &[], limit: 9 };
            in_the_core(weights, record, declared, &all).0
        };
        let apart = |choices: &[u32]| BTreeSet::from_iter(choices).len() == choices.len();
        let found = text.windows(5).map(|prompt| (prompt, chosen(prompt)));
        let (prompt, choices) =
            found.into_iter().find(|(_, choices)| apart(choices)).expect("such a text");
        let (seventh, ninth) = (choices[6], choices[8]);
        // The places of the text, the tokens asked for, those that end it, and how it ends.
        let cases: [(usize, usize, &[u32], GenerationStep); 13] = [
            (5, 0, &[], limit),
            (5, 1, &[], full),
            (5, 9, &[choices[0]], eos),
            (6, 1, &[], limit),
            (6, 2, &[], full),
            (6, 9, &[choices[1]], eos),
            (13, 6, &[seventh], limit),
            (13, 7, &[seventh], eos),
            (13, 8, &[], limit),
            (13, 9, &[], full),
            (13, 9, &[ninth], eos),
            (13, 9, &[ninth, seventh], eos),
            (13, usize::MAX, &[], full),
        ];
        for (context, limit, stops, end) in cases {
            let request = GreedyRequest { prompt, stops, limit };
            let about = format!("{name}: {context} places, {limit} tokens, {stops:?}");
            let (wanted, found) = in_the_core(weights, record, context, &request);
            assert_eq!(found, end, "{about}");
            for handfuls in [&[1][..], &[3, 1, 2], &[1, 8]] {
                let mut executor = Scripted::new(context as u64, vocabulary, &choices, handfuls);
                let found = answered(&mut executor, &request);
                assert_eq!(found, (wanted.clone(), Ok(end)), "{about}");
                // It is asked for what may serve, and for nothing past the context.
                let most = limit.min(context - prompt.len() + 1);
                assert_eq!(executor.started, [(prompt.to_vec(), most)], "{about}");
            }
        }
    });
}

#[test]
fn an_answer_that_was_not_asked_for_ends_the_text() {
    let request = GreedyRequest { prompt: &[1, 2, 3], stops: &[], limit: 5 };
    let fresh = |choices: &[u32], handfuls: &[usize]| Scripted::new(20, 50, choices, handfuls);
    // None, one past the vocabulary, and more than are left: the third handful has a sixth.
    let mut empty = fresh(&[4, 5, 6, 7, 8, 9], &[2, 0]);
    assert_eq!(answered(&mut empty, &request), (vec![4, 5], Err(Trouble::Answer)));
    let mut outside = fresh(&[4, 5, 49, 50, 8, 9], &[1, 2]);
    assert_eq!(answered(&mut outside, &request), (vec![4, 5, 49], Err(Trouble::Answer)));
    let mut long = Scripted { greedy: true, ..fresh(&[4, 5, 6, 7, 8, 9], &[2]) };
    assert_eq!(answered(&mut long, &request), (vec![4, 5, 6, 7], Err(Trouble::Answer)));
}

#[test]
fn a_request_is_refused_before_the_executor_hears_of_it() {
    let mut executor = Scripted::new(4, 50, &[7, 8, 9], &[1]);
    let of = |prompt, stops| GreedyRequest { prompt, stops, limit: 2 };
    let refusals = [
        (of(&[], &[]), Error::InvalidLength),
        (of(&[1, 2, 3, 4, 5], &[]), Error::ContextFull { context: 4 }),
        (of(&[1, 50], &[]), Error::RowOutOfRange),
        (of(&[1], &[49, 50]), Error::RowOutOfRange),
    ];
    for (request, error) in refusals {
        let found = answered(&mut executor, &request);
        assert_eq!(found, (Vec::new(), Err(Trouble::Request(error))));
    }
    assert!(executor.started.is_empty());
    // Exactly as long as the context, and the last token of the vocabulary.
    let found = answered(&mut executor, &of(&[1, 2, 3, 49], &[49]));
    assert_eq!(found, (Vec::new(), Ok(GenerationStep::ContextFull)));
    assert_eq!(executor.started, [(vec![1, 2, 3, 49], 1)]);
}
