#![allow(dead_code)]
//! What the test of the real files reads out of Git: the `reference-<name>.tsv` files of
//! the reference runtime, rows of recorded values, texts of token numbers and settings;
//! and how a choice is classed against a step of the reference.

use std::path::Path;
use std::str::FromStr;

/// The size of a 32-bit word in the reference files.
const WORD_BYTES: usize = 4;

/// One greedy step of the reference runtime.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// The token with the highest log-probability.
    pub best: u32,
    /// The log-probability of `best`.
    pub best_logprob: f64,
    /// The token with the second highest log-probability.
    pub second: u32,
    /// The log-probability of `second`.
    pub second_logprob: f64,
}

impl Step {
    /// The difference between the best and the second log-probability.
    pub fn margin(&self) -> f64 {
        self.best_logprob - self.second_logprob
    }
}

/// One reference file parsed from a `reference-<name>.tsv`.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    /// The name of the model file.
    pub file: String,
    /// The size of the model file in bytes.
    pub size: usize,
    /// The SHA-256 of the model file, in lowercase hexadecimal.
    pub sha256: String,
    /// The runtime description recorded with the reference.
    pub runtime: String,
    /// The stop token numbers of the model.
    pub stops: Vec<u32>,
    /// The prompt token numbers.
    pub prompt: Vec<u32>,
    /// The greedy continuation token numbers.
    pub tokens: Vec<u32>,
    /// The best two choices of each continuation step.
    pub steps: Vec<Step>,
}

fn expect_count(line: usize, kind: &str, fields: &[&str], count: usize) -> Result<(), String> {
    if fields.len() == count {
        Ok(())
    } else {
        Err(format!("line {line}: {kind} has {} fields, expected {count}", fields.len()))
    }
}

fn number<T: FromStr>(line: usize, what: &str, text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("line {line}: {what} is not a number: {text:?}"))
}

fn token_list(line: usize, what: &str, text: &str) -> Result<Vec<u32>, String> {
    text.split(',').map(|one| number::<u32>(line, what, one)).collect()
}

fn put<T>(slot: &mut Option<T>, value: T, line: usize, kind: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("line {line}: second {kind} line"));
    }
    *slot = Some(value);
    Ok(())
}

fn mark_once(seen: &mut bool, line: usize, kind: &str) -> Result<(), String> {
    if *seen {
        return Err(format!("line {line}: second {kind} line"));
    }
    *seen = true;
    Ok(())
}

/// Parse one `reference-<name>.tsv` file.
pub fn parse(text: &str) -> Result<Reference, String> {
    let mut file: Option<(String, usize, String)> = None;
    let mut runtime: Option<String> = None;
    let mut stops: Option<Vec<u32>> = None;
    let mut has_stop_names = false;
    let mut prompt: Option<Vec<u32>> = None;
    let mut tokens: Option<(Vec<u32>, usize)> = None;
    let mut has_ended = false;
    let mut steps: Vec<Step> = Vec::new();
    let mut step_lines: Vec<usize> = Vec::new();

    for (index, text_line) in text.lines().enumerate() {
        let line = index + 1;
        if text_line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = text_line.split('\t').collect();
        let kind = parts[0];
        let body = &parts[1..];
        match kind {
            "file" => {
                expect_count(line, kind, body, 3)?;
                let name = body[0].to_string();
                let size = number::<usize>(line, "file size", body[1])?;
                let sha256 = body[2].to_string();
                put(&mut file, (name, size, sha256), line, kind)?;
            }
            "runtime" => {
                if body.is_empty() || body[0].is_empty() {
                    return Err(format!("line {line}: runtime has no value"));
                }
                put(&mut runtime, body.join("\t"), line, kind)?;
            }
            "stops" => {
                expect_count(line, kind, body, 1)?;
                let values = token_list(line, "stops", body[0])?;
                put(&mut stops, values, line, kind)?;
            }
            "stop_names" => mark_once(&mut has_stop_names, line, kind)?,
            "prompt" => {
                expect_count(line, kind, body, 1)?;
                let values = token_list(line, "prompt", body[0])?;
                put(&mut prompt, values, line, kind)?;
            }
            "tokens" => {
                expect_count(line, kind, body, 1)?;
                let values = token_list(line, "tokens", body[0])?;
                put(&mut tokens, (values, line), line, kind)?;
            }
            "ended" => {
                expect_count(line, kind, body, 1)?;
                if body[0].is_empty() {
                    return Err(format!("line {line}: ended has no value"));
                }
                mark_once(&mut has_ended, line, kind)?;
            }
            "step" => {
                expect_count(line, kind, body, 6)?;
                let address = number::<usize>(line, "step index", body[0])?;
                if address != steps.len() {
                    return Err(format!(
                        "line {line}: step index {address}, expected {}",
                        steps.len()
                    ));
                }
                let best = number::<u32>(line, "best token", body[1])?;
                let best_logprob = number::<f64>(line, "best log-probability", body[2])?;
                let second = number::<u32>(line, "second token", body[3])?;
                let second_logprob = number::<f64>(line, "second log-probability", body[4])?;
                let _margin = number::<f64>(line, "margin", body[5])?;
                steps.push(Step { best, best_logprob, second, second_logprob });
                step_lines.push(line);
            }
            other => return Err(format!("line {line}: unknown kind {other:?}")),
        }
    }

    let (file, size, sha256) = file.ok_or_else(|| "no file line".to_string())?;
    let runtime = runtime.ok_or_else(|| "no runtime line".to_string())?;
    let stops = stops.ok_or_else(|| "no stops line".to_string())?;
    if !has_stop_names {
        return Err("no stop_names line".to_string());
    }
    let prompt = prompt.ok_or_else(|| "no prompt line".to_string())?;
    let (tokens, tokens_line) = tokens.ok_or_else(|| "no tokens line".to_string())?;
    if !has_ended {
        return Err("no ended line".to_string());
    }
    if tokens.len() != steps.len() {
        return Err(format!(
            "line {tokens_line}: {} tokens for {} steps",
            tokens.len(),
            steps.len()
        ));
    }
    for (index, step) in steps.iter().enumerate() {
        if step.best != tokens[index] {
            return Err(format!(
                "line {} (token line {tokens_line}): step {index} chooses {}, token is {}",
                step_lines[index], step.best, tokens[index]
            ));
        }
    }
    Ok(Reference { file, size, sha256, runtime, stops, prompt, tokens, steps })
}

/// Read a setting from the environment, or its default when it is not set.
pub fn setting<T: FromStr>(name: &str, default: T) -> T {
    match std::env::var(name) {
        Err(std::env::VarError::NotPresent) => default,
        Err(std::env::VarError::NotUnicode(_)) => {
            panic!("{name}: the environment variable is not Unicode")
        }
        Ok(text) => text.parse().unwrap_or_else(|_| panic!("{name}: {text:?} does not parse")),
    }
}

/// Read a file of little-endian 32-bit floats.
pub fn floats(path: &Path) -> Vec<f32> {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(
        bytes.len() % WORD_BYTES,
        0,
        "{}: {} bytes is not a whole number of 32-bit floats",
        path.display(),
        bytes.len()
    );
    let mut values = Vec::with_capacity(bytes.len() / WORD_BYTES);
    for chunk in bytes.chunks_exact(WORD_BYTES) {
        let word: [u8; WORD_BYTES] = chunk
            .try_into()
            .unwrap_or_else(|_| panic!("{}: a float is not {WORD_BYTES} bytes", path.display()));
        values.push(f32::from_le_bytes(word));
    }
    values
}

/// Read a file of little-endian non-negative `i32` values.
pub fn numbers(path: &Path) -> Vec<u32> {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(
        bytes.len() % WORD_BYTES,
        0,
        "{}: {} bytes is not a whole number of 32-bit integers",
        path.display(),
        bytes.len()
    );
    let mut values = Vec::with_capacity(bytes.len() / WORD_BYTES);
    for chunk in bytes.chunks_exact(WORD_BYTES) {
        let word: [u8; WORD_BYTES] = chunk
            .try_into()
            .unwrap_or_else(|_| panic!("{}: an integer is not {WORD_BYTES} bytes", path.display()));
        let value = i32::from_le_bytes(word);
        assert!(value >= 0, "{}: negative number {value}", path.display());
        values.push(value as u32);
    }
    values
}

/// Read a file of texts: one text per line, its token numbers between commas. An empty
/// line and a line that starts with `#` hold no text.
pub fn texts(path: &Path) -> Vec<Vec<u32>> {
    let all =
        std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let lines =
        all.lines().enumerate().filter(|(_, line)| !line.is_empty() && !line.starts_with('#'));
    lines
        .map(|(index, line)| {
            token_list(index + 1, "a token", line)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        })
        .collect()
}

fn better(left: (u32, f32), right: (u32, f32)) -> bool {
    left.1 > right.1 || (left.1 == right.1 && left.0 < right.0)
}

/// The two best scores, the lower token winning a tie.
pub fn two_best(scores: &[f32]) -> [(u32, f32); 2] {
    assert!(scores.len() >= 2, "two_best: {} scores, at least two are needed", scores.len());
    let mut best: Option<(u32, f32)> = None;
    let mut second: Option<(u32, f32)> = None;
    for (index, &score) in scores.iter().enumerate() {
        assert!(!score.is_nan(), "two_best: score {index} is NaN");
        let token = u32::try_from(index).expect("two_best: token index fits in u32");
        let candidate = (token, score);
        if best.map_or(true, |current| better(candidate, current)) {
            second = best;
            best = Some(candidate);
        } else if second.map_or(true, |current| better(candidate, current)) {
            second = Some(candidate);
        }
    }
    [best.expect("two_best: a best score"), second.expect("two_best: a second score")]
}

/// Log-softmax in `f64`, subtracting the largest score first.
pub fn log_probabilities(scores: &[f32]) -> Vec<f64> {
    if scores.is_empty() {
        return Vec::new();
    }
    let values: Vec<f64> = scores.iter().map(|&score| f64::from(score)).collect();
    let largest = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum = values.iter().map(|&value| (value - largest).exp()).sum::<f64>();
    let log_sum = sum.ln();
    values.iter().map(|&value| value - largest - log_sum).collect()
}

/// The Kullback-Leibler divergence of two rows of log-probabilities.
pub fn divergence(left: &[f64], right: &[f64]) -> f64 {
    assert_eq!(
        left.len(),
        right.len(),
        "divergence: left row has {} values, right row has {}",
        left.len(),
        right.len()
    );
    left.iter().zip(right).map(|(&own, &other)| own.exp() * (own - other)).sum()
}

/// The classification of a deviation from one reference step.
#[derive(Debug, Clone, PartialEq)]
pub enum Class {
    /// The best token is the one of the reference step.
    Same,
    /// The two best tokens are swapped and both margins lie under the bound.
    NearTie {
        /// The margin between the two best scores of the path.
        own_margin: f64,
        /// The margin between the two best log-probabilities of the reference.
        reference_margin: f64,
    },
    /// The difference is neither the same token nor an explained near tie.
    ToExplain {
        /// The best token of the path.
        own: u32,
        /// The second token of the path.
        own_second: u32,
        /// The margin between the two best scores of the path.
        own_margin: f64,
    },
}

/// Classify the choices of `scores` against one reference step.
pub fn class(scores: &[f32], step: &Step, near_tie: f64) -> Class {
    let [(best, best_score), (second, second_score)] = two_best(scores);
    if best == step.best {
        return Class::Same;
    }
    let own_margin = f64::from(best_score) - f64::from(second_score);
    let reference_margin = step.margin();
    if second == step.best
        && best == step.second
        && own_margin < near_tie
        && reference_margin < near_tie
    {
        return Class::NearTie { own_margin, reference_margin };
    }
    Class::ToExplain { own: best, own_second: second, own_margin }
}

/// The value at rank `ceil(share * n)` of the sorted values, one-based.
pub fn percentile(values: &[f64], share: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = (share * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}
