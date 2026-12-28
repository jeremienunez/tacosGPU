//! Emit final ordered CPU score rows for the pinned plain-text fixtures.
//! Each record is the original token header, LF and 151669 little-endian F32s.
#![forbid(unsafe_code)]

use std::io::{self, IsTerminal, Write};
use std::path::Path;
use tacosgpu_cli::{with_model, Result};
use tacosgpu_core::KvCache;

const RECORD: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
const VOCAB: usize = 151_669;
const CONTEXT: usize = 512;

fn parse(line: &str) -> Result<Option<Vec<u32>>> {
    if !line.starts_with("tokens\t") {
        return Ok(None);
    }
    let parts: Vec<_> = line.split('\t').collect();
    let [_, name, mode, size, list] = parts.as_slice() else { return Err("invalid header") };
    if *mode == "special" {
        return Ok(None);
    }
    let count = size.parse::<usize>().map_err(|_| "invalid count")?;
    if *mode != "plain" || name.is_empty() || !(1..CONTEXT).contains(&count) {
        return Err("invalid fixture");
    }
    let mut ids = Vec::with_capacity(count);
    for value in list.split(' ') {
        let id = value.parse::<u32>().map_err(|_| "invalid token")?;
        if id as usize >= VOCAB || ids.len() == count {
            return Err("invalid token");
        }
        ids.push(id);
    }
    if count != ids.len() {
        return Err("wrong input length");
    }
    Ok(Some(ids))
}

fn main() -> Result<()> {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").ok_or("missing model path")?;
    let output = io::stdout().lock();
    if output.is_terminal() {
        return Err("redirect binary output to an artifact");
    }
    let mut out = io::BufWriter::new(output);
    with_model(Path::new(&path), CONTEXT, |model| {
        let weights = model.weights()?;
        let config = weights.configuration();
        let mut storage = vec![0.; config.cache_len(CONTEXT).map_err(|_| "cache size")?];
        let mut state = vec![0.; config.shape().embedding];
        let mut work = vec![0.; config.block_working_len(CONTEXT).map_err(|_| "work size")?];
        let mut scores = vec![0.; VOCAB];
        for line in RECORD.lines() {
            let Some(ids) = parse(line)? else { continue };
            let mut kv = KvCache::new(&config, &mut storage).map_err(|_| "cache")?;
            for id in ids {
                weights.advance(id, &mut kv, &mut state, &mut work).map_err(|_| "advance")?;
            }
            scores.fill(f32::NAN);
            weights.write_scores(&state, &mut work, &mut scores).map_err(|_| "scores")?;
            if !scores.iter().all(|v| v.is_finite()) {
                return Err("nonfinite reference");
            }
            writeln!(out, "{line}").map_err(|_| "write header")?;
            for score in &scores {
                out.write_all(&score.to_le_bytes()).map_err(|_| "write score")?;
            }
        }
        out.flush().map_err(|_| "flush scores")
    })
}

#[test]
fn accepts_only_pinned_plain_rows_and_checks_bounds() {
    let rows: Vec<_> = RECORD.lines().filter_map(|line| parse(line).unwrap()).collect();
    assert_eq!(rows.len(), 13);
    assert_eq!(rows.iter().map(Vec::len).sum::<usize>(), 232);
    assert_eq!(parse("tokens\tx\tspecial\t1\t1"), Ok(None));
    for tail in ["0\t", "1\t1 2", "2\t1", "1\t151669", "1\t-1", "512\t1", "1"] {
        assert!(parse(&format!("tokens\tx\tplain\t{tail}")).is_err());
    }
}
