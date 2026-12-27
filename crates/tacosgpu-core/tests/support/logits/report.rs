//! Check compact F32 expectations. Measure the separate Q8 activation path
//! only at stored IDs unless the complete, digest-checked rows are available.
use super::comparison::{top_two, within, Choice, Errors};
use super::reference::{Case, VOCABULARY};

const GOLDEN: &str = include_str!("../../../../../fixtures/bonsai-1.7b/scalar_logits.tsv");

pub fn golden_rows(case: &Case) -> Vec<Vec<&'static str>> {
    let rows: Vec<_> = GOLDEN
        .lines()
        .filter(|line| line.starts_with(case.name))
        .map(|s| s.split('\t').collect::<Vec<_>>())
        .collect();
    assert_eq!(rows.len(), case.ids.len());
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.len(), 10);
        assert_eq!(row[0], case.name);
        assert_eq!(row[1].parse::<usize>().unwrap(), i);
        assert_eq!(row[2].parse::<u32>().unwrap(), case.ids[i]);
    }
    rows
}

pub fn check_golden(record: &[&str], choice: &Choice, row: &[f32]) {
    let [a, b] = choice.oracle;
    assert_eq!(a, record[3].parse::<usize>().unwrap());
    assert_eq!(b, record[5].parse::<usize>().unwrap());
    for (id, field) in [(a, 4), (b, 6), (0, 7), (77777, 8), (VOCABULARY - 1, 9)] {
        let expected = record[field].parse::<f32>().unwrap();
        assert!(within(row[id], expected), "oracle drift at {id} in {record:?}");
    }
    if std::env::var_os("TACOSGPU_PRINT_GOLDEN").is_some() {
        println!(
            "golden\t{}\t{}\t{}\t{a}\t{:.8e}\t{b}\t{:.8e}\t{:.8e}\t{:.8e}\t{:.8e}",
            record[0],
            record[1],
            record[2],
            row[a],
            row[b],
            row[0],
            row[77777],
            row[VOCABULARY - 1]
        );
    }
}

#[derive(Default)]
pub struct Llama {
    samples: Errors,
    oracle_samples: Errors,
    full: Errors,
    oracle_full: Errors,
    different: Vec<usize>,
}

impl Llama {
    pub fn measure(
        &mut self,
        position: usize,
        samples: &[(usize, f32)],
        full: Option<&[u8]>,
        engine: &[f32],
        oracle: &[f32],
    ) {
        for &(id, score) in samples {
            self.samples.record(position, id, engine[id], score);
            self.oracle_samples.record(position, id, oracle[id], score);
        }
        let best = samples[0].0;
        if top_two(engine)[0] != best || top_two(oracle)[0] != best {
            self.different.push(position);
        }
        if let Some(bytes) = full {
            let start = position * VOCABULARY * 4;
            let row: Vec<_> = bytes[start..start + VOCABULARY * 4]
                .chunks_exact(4)
                .map(|word| f32::from_le_bytes(word.try_into().unwrap()))
                .collect();
            for (id, &score) in row.iter().enumerate() {
                self.full.record(position, id, engine[id], score);
                self.oracle_full.record(position, id, oracle[id], score);
            }
            assert_eq!(top_two(&row)[0], best);
            for &(id, score) in samples {
                assert_eq!(row[id], score);
            }
        }
    }

    pub fn report(&self, count: usize) {
        assert_eq!(self.samples.count, count * 24);
        self.samples.report("engine vs llama.cpp samples");
        self.oracle_samples.report("oracle vs llama.cpp samples");
        println!("different winners vs llama.cpp at {:?}", self.different);
        if self.full.count != 0 {
            assert_eq!(self.full.count, count * VOCABULARY);
            self.full.report("engine vs llama.cpp full");
            self.oracle_full.report("oracle vs llama.cpp full");
        }
    }
}
