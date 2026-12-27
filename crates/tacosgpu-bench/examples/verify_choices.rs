//! Replay an exported ID stream outside the benchmark. The independent S13
//! oracle and its GGUF tables remain test tools, never linked to the worker.
#![forbid(unsafe_code)]

#[path = "../../tacosgpu-core/tests/support/logits/oracle.rs"]
mod oracle;
#[path = "../../tacosgpu-core/tests/support/logits/weights.rs"]
mod weights;

use std::io::Read;
use tacosgpu_cli::{read_text, Result};
use tacosgpu_core::{sha256, Gguf, GgufLimits, Tokenizer};

const RECORD: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
const EOS: u32 = 151645;

fn model() -> Result<Vec<u8>> {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").ok_or("missing model path")?;
    let file = std::fs::File::open(path).map_err(|_| "cannot open model")?;
    let mut bytes = Vec::with_capacity(248_302_273);
    file.take(248_302_273).read_to_end(&mut bytes).map_err(|_| "cannot read model")?;
    let digest: String = sha256(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if bytes.len() != 248_302_272
        || !RECORD
            .lines()
            .any(|s| s.starts_with("model\t") && s.split('\t').nth(3) == Some(&digest))
    {
        return Err("unverified model");
    }
    Ok(bytes)
}

fn parse(line: &str) -> Result<Vec<u32>> {
    line.split_whitespace().map(|s| s.parse().map_err(|_| "invalid ID")).collect()
}

fn prompt(name: &str) -> Result<Vec<u32>> {
    if !matches!(name, "even-numbers" | "chat-with-system" | "code") {
        return Err("unknown input");
    }
    let prefix = format!("tokens\t{name}\t");
    let line = RECORD.lines().find(|line| line.starts_with(&prefix)).ok_or("missing fixture")?;
    parse(line.rsplit('\t').next().unwrap())
}

// Score a separate task property. A reference winner can be a wrong answer.
fn even_sequence(file: &[u8], ids: &[u32]) -> Result<bool> {
    let mut places = [0; 512];
    let gguf = Gguf::parse(file, &GgufLimits::default(), &mut places).map_err(|_| "directory")?;
    let rows = Tokenizer::rows(&gguf).map_err(|_| "vocabulary")?;
    let mut index = vec![0; rows.index];
    let tok =
        Tokenizer::read(&gguf, &mut index, &mut vec![0; rows.building]).map_err(|_| "tokenizer")?;
    let mut actual = Vec::new();
    for &id in ids {
        let mut bytes = [0; 1024];
        let n = tok.token_bytes(id, &mut bytes).map_err(|_| "token")?;
        actual.extend_from_slice(bytes.get(..n).ok_or("token too large")?);
    }
    let expected: String = (0..ids.len()).map(|i| format!(" {},", 12 + 2 * i)).collect();
    let mismatch = actual.iter().zip(expected.bytes()).position(|(&a, b)| a != b);
    if let Some(i) = mismatch {
        eprintln!(
            "first different byte {i}, expected {}, observed {}",
            expected.as_bytes()[i],
            actual[i]
        );
    }
    Ok(!actual.is_empty() && expected.as_bytes().starts_with(&actual))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [name, stop, quota] = args.as_slice() else { return Err("expected CASE STOP QUOTA") };
    let limit = quota.parse::<usize>().map_err(|_| "invalid quota")?;
    let mut input = prompt(name)?;
    let decisions = parse(&read_text(std::io::stdin().lock(), 4096)?)?;
    let n = decisions.len();
    let eos = stop == "eos";
    if !(1..=256).contains(&limit)
        || !(eos && n < limit || stop == "limit" && n == limit)
        || decisions.iter().any(|&id| id >= 151669 || id == EOS)
    {
        return Err("inconsistent stop or output IDs");
    }
    let file = model()?;
    let task = if name == "even-numbers" {
        even_sequence(&file, &decisions)?.to_string()
    } else {
        "null".to_owned()
    };
    let first = input.len() - 1;
    let mut choices = decisions;
    if eos {
        choices.push(EOS);
    }
    input.extend_from_slice(&choices[..choices.len() - 1]);
    let scores = oracle::scores(&weights::Tables::new(&file), &input);
    let differences = differences(&scores[first..], &choices)?;
    println!(
        "{{\"decisions\":{},\"different_positions\":{:?},\"even_sequence_prefix\":{}}}",
        choices.len(),
        differences,
        task
    );
    if !differences.is_empty() {
        return Err("scalar choices differ");
    }
    Ok(())
}

fn differences(rows: &[Vec<f32>], choices: &[u32]) -> Result<Vec<usize>> {
    if rows.len() != choices.len() {
        return Err("wrong number of rows");
    }
    let mut differences = Vec::new();
    for (i, &id) in choices.iter().enumerate() {
        let row = &rows[i];
        if row.is_empty() || !row.iter().all(|v| v.is_finite()) {
            return Err("nonfinite reference");
        }
        let best = (1..row.len()).fold(0, |a, b| if row[b] > row[a] { b } else { a });
        if best != id as usize {
            differences.push(i);
        }
    }
    Ok(differences)
}

#[test]
fn report_each_wrong_winner_and_reject_invalid_scores() {
    let rows = [vec![-3., 1., 1.], vec![1., 0., 0.]];
    assert_eq!(differences(&rows, &[1, 0]), Ok(vec![]));
    assert_eq!(differences(&rows, &[2, 1]), Ok(vec![0, 1]));
    assert_eq!(differences(&rows, &[1, 2]), Ok(vec![1]));
    assert!(differences(&rows, &[1]).is_err());
    assert!(differences(&[vec![1., f32::NAN]], &[0]).is_err());
}
