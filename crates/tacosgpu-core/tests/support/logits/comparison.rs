//! Independent ranking, numerical limits and measurements. See docs/LOGITS.md.
pub const ABSOLUTE: f64 = 2e-5;
pub const RELATIVE: f64 = 1.5e-5;

#[derive(Default, Debug)]
pub struct Errors {
    pub count: usize,
    pub max_absolute: f64,
    pub worst: (usize, usize),
    pub max_relative: f64,
    pub relative_above_one: f64,
    pub zero_references: usize,
    absolute_sum: f64,
}

impl Errors {
    pub fn record(&mut self, position: usize, id: usize, actual: f32, reference: f32) {
        assert!(actual.is_finite() && reference.is_finite());
        let delta = (f64::from(actual) - f64::from(reference)).abs();
        self.absolute_sum += delta;
        self.count += 1;
        if delta > self.max_absolute {
            self.max_absolute = delta;
            self.worst = (position, id);
        }
        let size = f64::from(reference).abs();
        if size == 0. {
            self.zero_references += 1;
        } else {
            let ratio = delta / size;
            self.max_relative = self.max_relative.max(ratio);
            if size >= 1. {
                self.relative_above_one = self.relative_above_one.max(ratio);
            }
        }
    }

    pub fn report(&self, label: &str) {
        assert!(self.count > 0);
        println!("{label} mean_absolute={:.9e} {self:?}", self.absolute_sum / self.count as f64);
    }
}

pub fn within(actual: f32, reference: f32) -> bool {
    let delta = (f64::from(actual) - f64::from(reference)).abs();
    let size = f64::from(reference).abs();
    delta <= ABSOLUTE && (size < 1. || delta <= RELATIVE * size)
}

// Scan in ascending ID order, preserving the earlier ID on exact ties.
pub fn top_two(row: &[f32]) -> [usize; 2] {
    assert!(row.len() >= 2);
    let mut ids = if row[1] > row[0] { [1, 0] } else { [0, 1] };
    for (id, &value) in row.iter().enumerate().skip(2) {
        if value > row[ids[0]] {
            ids = [id, ids[0]];
        } else if value > row[ids[1]] {
            ids[1] = id;
        }
    }
    ids
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    Shape,
    NonFinite(usize),
    Winner,
    Score(usize),
}

#[derive(Debug, PartialEq)]
pub struct Choice {
    pub engine: usize,
    pub oracle: [usize; 2],
    pub lead: f64,
    pub close: bool,
}

pub fn compare(
    actual: &[f32],
    reference: &[f32],
    position: usize,
    errors: &mut Errors,
) -> Result<Choice, Problem> {
    if actual.len() != reference.len() || reference.len() < 2 {
        return Err(Problem::Shape);
    }
    for (id, (&a, &b)) in actual.iter().zip(reference).enumerate() {
        if !a.is_finite() || !b.is_finite() {
            return Err(Problem::NonFinite(id));
        }
    }
    let engine = top_two(actual)[0];
    let oracle = top_two(reference);
    let lead = f64::from(reference[oracle[0]]) - f64::from(reference[oracle[1]]);
    let close = lead <= 2. * ABSOLUTE;
    if !close && engine != oracle[0] {
        return Err(Problem::Winner);
    }
    for (id, (&a, &b)) in actual.iter().zip(reference).enumerate() {
        if !within(a, b) {
            return Err(Problem::Score(id));
        }
        errors.record(position, id, a, b);
    }
    Ok(Choice { engine, oracle, lead, close })
}
