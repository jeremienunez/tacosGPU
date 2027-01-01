//! The token that a card chooses among scores, beside the choice of the processor: scores that
//! are equal, scores that are all negative, then scores that are not finite.
use super::small_files::{self, DENSE};
use super::workbench::{kernel, Row, Workbench};
use super::Machine;
use tacosgpu_core::greedy_token;
use tacosgpu_gpu::{Plan, Words};

/// The sizes of the vocabularies: one score, one whole group, a part of a third one, then that
/// of the 1.7B, whose groups are more than the lanes that compare them.
const VOCABULARIES: [usize; 4] = [1, 512, 1_300, 151_669];
/// The scores that one group of the first kernel compares, and the lanes that share them.
const GROUP: usize = 512;
const LANES: usize = 256;
/// The place of the token whose scores are looked at, and the places of the text.
const PLACE: usize = 3;
const PLACES: usize = 8;
/// The rows that are drawn for each vocabulary, and the scores that they are made of.
const DRAWN: u32 = 25;
const LEVELS: [f32; 5] = [-2.0, -0.0, 0.0, 1.5, 1.5];

/// The two kernels of the choice, and their rows.
struct Choice<'m, M: Machine> {
    bench: Workbench<'m, M>,
    vocabulary: usize,
    text: Row,
    scores: Row,
    winners: Row,
}

/// The words of a text at `PLACE`, before its next token is chosen.
fn text() -> Vec<u32> {
    let known = (0..PLACES as u32).map(|token| 1_000 + token);
    let mut words = vec![0; Words::TOKENS as usize];
    words[Words::PLACE as usize] = PLACE as u32;
    words.into_iter().chain(known).collect()
}

impl<'m, M: Machine> Choice<'m, M> {
    fn new(machine: &'m M, vocabulary: usize) -> Self {
        let bytes = small_files::file(DENSE);
        let kernels = small_files::with(DENSE, &bytes, |_, model| {
            let choices = small_files::choices(model, 1);
            let plan = Plan::new(model, &choices, &small_files::offer()).expect("a plan");
            vec![
                kernel(&plan, "shortlist", &[("VOCABULARY", vocabulary)]),
                kernel(&plan, "winner", &[("GROUPS", vocabulary.div_ceil(GROUP))]),
            ]
        });
        let mut bench = Workbench::new(machine, kernels);
        let [text, scores, winners] =
            [text(), vec![0; vocabulary], vec![0; 2 * vocabulary.div_ceil(GROUP)]]
                .map(|words| bench.row(&words));
        Self { bench, vocabulary, text, scores, winners }
    }

    /// The words of the text after the choice among these scores, when the fault was `fault`.
    fn after(&mut self, scores: &[f32], fault: u32) -> Vec<u32> {
        let bits: Vec<_> = scores.iter().map(|score| score.to_bits()).collect();
        let mut text = text();
        text[Words::FAULT as usize] = fault;
        self.bench.write(self.text, &text);
        self.bench.write(self.scores, &bits);
        let groups = self.vocabulary.div_ceil(GROUP) as u32;
        self.bench.run(0, [groups, 1], &[self.text, self.scores, self.winners]);
        self.bench.run(1, [1, 1], &[self.text, self.winners]);
        self.bench.words(self.text)
    }
}

/// Scores that are all lower than one, and all different in a group.
fn low(vocabulary: usize) -> Vec<f32> {
    (0..vocabulary).map(|token| -1.0 - (token * 7 % GROUP) as f32).collect()
}

/// Rows where several tokens have the highest score, or where a sign could mislead.
fn rows(vocabulary: usize) -> Vec<(String, Vec<f32>)> {
    let last = vocabulary - 1;
    let pairs = [
        ("in one group", 7, 200),
        ("of one lane", 7, 7 + LANES),
        ("in two groups", 5, 2 * GROUP + 3),
        ("where two groups meet", GROUP - 1, GROUP),
        ("of one lane of the second kernel", 600, LANES * GROUP + 600),
        ("at both ends", 0, last),
        ("at the end", last.saturating_sub(1), last),
    ];
    let mut rows = Vec::new();
    for (what, first, second) in pairs {
        if first < second && second < vocabulary {
            for (kind, one, other) in
                [("equal", 3.5, 3.5), ("-0 then 0", -0.0, 0.0), ("0 then -0", 0.0, -0.0)]
            {
                let mut scores = low(vocabulary);
                (scores[first], scores[second]) = (one, other);
                rows.push((format!("{kind} {what}"), scores));
            }
        }
    }
    rows.push(("all negative".to_owned(), low(vocabulary)));
    rows.push(("all the same".to_owned(), vec![-7.25; vocabulary]));
    rows.push(("all the lowest".to_owned(), vec![f32::MIN; vocabulary]));
    let mut scores = vec![f32::MIN; vocabulary];
    scores[last] = f32::from_bits(f32::MIN.to_bits() - 1);
    rows.push(("the last one alone over the lowest".to_owned(), scores));
    for seed in 1..=DRAWN {
        let mut state = seed;
        let mut draw = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            LEVELS[state as usize % LEVELS.len()]
        };
        rows.push((format!("drawn {seed}"), (0..vocabulary).map(|_| draw()).collect()));
    }
    rows
}

/// Every row of scores gives the token of the processor, and nothing else changes in the text.
pub fn as_the_processor<M: Machine>(machine: &M) {
    for vocabulary in VOCABULARIES {
        let mut choice = Choice::new(machine, vocabulary);
        let (rows, mut right) = (rows(vocabulary), 0);
        for (what, scores) in &rows {
            let best = greedy_token(scores).expect("finite scores");
            let mut wanted = text();
            wanted[Words::PLACE as usize] += 1;
            wanted[Words::TOKENS as usize + PLACE + 1] = best;
            let found = choice.after(scores, 0);
            if found == wanted {
                right += 1;
            } else {
                machine.say(
                    false,
                    &format!("{vocabulary} scores, {what}: {found:?} for the token {best}"),
                );
            }
        }
        let line = format!("{vocabulary} scores: {right} choices out of {} are right", rows.len());
        machine.say(right == rows.len(), &line);
    }
}

/// A score that is infinite, or no number, raises the fault wherever it is: the place of its
/// token, plus one. The fault of an earlier place stays.
pub fn never_among_wrong_scores<M: Machine>(machine: &M) {
    let wrong = [f32::NAN, -f32::NAN, f32::from_bits(0x7f80_0001), f32::INFINITY, -f32::INFINITY];
    for vocabulary in VOCABULARIES {
        let mut choice = Choice::new(machine, vocabulary);
        let mut tokens = vec![0, LANES - 1, LANES, GROUP - 1, GROUP, vocabulary - 1];
        tokens.retain(|&token| token < vocabulary);
        let (mut right, mut looked) = (0, 0);
        for &token in &tokens {
            for (value, earlier) in wrong.into_iter().flat_map(|value| [(value, 0), (value, 2)]) {
                let mut scores = low(vocabulary);
                scores[token] = value;
                let fault = choice.after(&scores, earlier)[Words::FAULT as usize];
                let wanted = if earlier == 0 { PLACE as u32 + 1 } else { earlier };
                (right, looked) = (right + u32::from(fault == wanted), looked + 1);
                if fault != wanted {
                    let line = format!("{vocabulary} scores, {value} for token {token}: {fault}");
                    machine.say(false, &format!("{line} for {wanted}"));
                }
            }
        }
        let line = format!("{vocabulary} scores: the fault is right {right} times out of {looked}");
        machine.say(right == looked, &line);
    }
}
