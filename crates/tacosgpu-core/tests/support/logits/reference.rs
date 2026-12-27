//! S12 inputs, greedy decisions and the separate llama.cpp measurements.
use std::fmt::Write;
use std::path::PathBuf;

const RECORD: &str = include_str!("../../../../../fixtures/bonsai-1.7b/reference_outputs.tsv");
pub const VOCABULARY: usize = 151_669;

pub struct Case {
    pub name: &'static str,
    pub ids: Vec<u32>,
    pub first_choice: usize,
    pub decisions: Vec<usize>,
    pub samples: Vec<Vec<(usize, f32)>>,
    digest: &'static str,
}

fn number(word: &str) -> usize {
    word.parse().unwrap()
}

fn words(fields: &[&str], count: usize) -> Vec<u32> {
    let ids: Vec<_> = fields[4].split_whitespace().map(|s| s.parse().unwrap()).collect();
    assert_eq!((number(fields[3]), ids.len()), (count, count));
    ids
}

fn pairs(field: &str) -> Vec<(usize, f32)> {
    field
        .split_whitespace()
        .map(|pair| {
            let (id, value) = pair.split_once(':').unwrap();
            let value: f32 = value.parse().unwrap();
            assert!(number(id) < VOCABULARY && value.is_finite());
            (number(id), value)
        })
        .collect()
}

fn verify_digest(bytes: &[u8], expected: &str) {
    let mut actual = String::new();
    for byte in tacosgpu_core::sha256(bytes) {
        write!(actual, "{byte:02x}").unwrap();
    }
    assert_eq!(actual, expected, "wrong file fingerprint");
}

fn read_exact(path: PathBuf, size: usize, digest: &str) -> Vec<u8> {
    use std::io::Read;
    let mut bytes = Vec::with_capacity(size + 1);
    std::fs::File::open(path).unwrap().take((size + 1) as u64).read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes.len(), size);
    verify_digest(&bytes, digest);
    bytes
}

pub fn model() -> Vec<u8> {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("set TACOSGPU_BONSAI_GGUF");
    let line = RECORD.lines().find(|line| line.starts_with("model\t")).unwrap();
    let fields: Vec<_> = line.split('\t').collect();
    assert_eq!((number(fields[2]), number(fields[4])), (248_302_272, VOCABULARY));
    read_exact(path.into(), 248_302_272, fields[3])
}

impl Case {
    pub fn load(name: &'static str) -> Self {
        let lines: Vec<Vec<_>> = RECORD
            .lines()
            .map(|l| l.split('\t').collect())
            .filter(|fields: &Vec<_>| fields.get(1) == Some(&name))
            .collect();
        let (prompt, added, reason) = match name {
            "even-numbers" => (15, 8, "limit"),
            "chat-with-system" => (33, 1, "end token 151645"),
            _ => panic!("unknown S12 case"),
        };
        let count = prompt + added;
        assert_eq!(lines.len(), count + 3);
        assert_eq!((lines[0][0], lines[1][0], lines[1][2]), ("tokens", "added", reason));
        let mut ids = words(&lines[0], prompt);
        let continuation = words(&lines[1], added);
        ids.extend(&continuation);
        let mut decisions: Vec<_> = continuation.iter().map(|&id| id as usize).collect();
        if reason != "limit" {
            decisions.push(151645);
        }
        let mut samples = Vec::new();
        for (i, fields) in lines[2..2 + count].iter().enumerate() {
            assert_eq!(fields[0], "row");
            assert_eq!((number(fields[2]), number(fields[3])), (i, ids[i] as usize));
            let mut top = pairs(fields[4]);
            assert_eq!(top.len(), 8);
            if let Some(&next) = (i + 1).checked_sub(prompt).and_then(|j| decisions.get(j)) {
                assert_eq!(top[0].0, next);
            }
            let probes = pairs(fields[5]);
            assert!(probes.iter().map(|x| x.0).eq((0..VOCABULARY).step_by(10000)));
            top.extend(probes);
            samples.push(top);
        }
        let last = lines.last().unwrap();
        assert_eq!((last[0], number(last[2])), ("digest", count));
        Self { name, ids, first_choice: prompt - 1, decisions, samples, digest: last[3] }
    }

    /// An exact x86-64 --keep run is optional. Refuse stale or partial rows.
    pub fn full_reference(&self) -> Option<Vec<u8>> {
        let root = PathBuf::from(std::env::var_os("TACOSGPU_LLAMA_ROWS")?);
        let size = self.ids.len() * VOCABULARY * 4;
        Some(read_exact(root.join(self.name).join("out.logits"), size, self.digest))
    }
}
