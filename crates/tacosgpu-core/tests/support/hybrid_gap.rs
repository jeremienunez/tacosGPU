//! Compare recorded states with the states computed by a path, stage by stage.
//!
//! The tool walks both in the order of the graph and names the first place where the
//! path leaves the record: a different length, a value that is not finite, or a gap
//! over the bound.
#![allow(dead_code)]

/// One state, as a record gives it and as a path computed it.
pub struct Stage<'s> {
    /// The name of the state in the record: "lookup", "block.0", ..., "last", "scores".
    pub block: &'s str,
    /// What computes the state: "lookup", "recurrent", "attention", "rms_norm", "output".
    pub operator: &'s str,
    /// The number of values per token.
    pub width: usize,
    /// The values that the record gives.
    pub wanted: &'s [f32],
    /// The values that the path computed.
    pub found: &'s [f32],
}

/// The first way in which a stage leaves the record.
#[derive(Debug, Clone, PartialEq)]
pub enum Fault {
    /// The two rows differ in length, or the width is zero or does not divide them.
    Length {
        /// The number of values in the record's row.
        wanted: usize,
        /// The number of values in the path's row.
        found: usize,
    },
    /// A value of the path or of the record is not finite.
    NotFinite {
        /// The token where the value sits.
        position: usize,
        /// The index of the first such value inside the token.
        index: usize,
    },
    /// A value lies further from the record than the bound allows.
    Apart {
        /// The token where the value sits.
        position: usize,
        /// The index of the largest gap inside the token.
        index: usize,
        /// The gap divided by the scale of the record's row.
        gap: f64,
    },
}

/// A stage where the path leaves the record.
#[derive(Debug, Clone, PartialEq)]
pub struct Gap {
    /// The index of the stage in the order given.
    pub stage: usize,
    /// The name of the state in the record.
    pub block: String,
    /// What computes the state.
    pub operator: String,
    /// The first fault of the stage.
    pub fault: Fault,
}

/// The scale of a recorded row: its largest magnitude, or 1 when that is zero or not
/// finite. This is the scale of `parts::gap`, so both agree on what is within a bound.
fn scale(wanted: &[f32]) -> f64 {
    let largest = wanted.iter().fold(0.0_f64, |all, value| all.max(f64::from(value.abs())));
    if largest > 0.0 && largest.is_finite() {
        largest
    } else {
        1.0
    }
}

/// Measure one stage: gives its largest gap when it is within the bound, or its first
/// fault otherwise.
pub fn measure(stage: &Stage<'_>, limit: f64) -> Result<f64, Fault> {
    let (wanted, found) = (stage.wanted, stage.found);
    let (wanted_len, found_len) = (wanted.len(), found.len());
    if stage.width == 0 || wanted_len != found_len || wanted_len % stage.width != 0 {
        return Err(Fault::Length { wanted: wanted_len, found: found_len });
    }
    let divisor = scale(wanted);
    let tokens = wanted_len / stage.width;
    let mut largest = 0.0_f64;
    for position in 0..tokens {
        let start = position * stage.width;
        for index in 0..stage.width {
            let at = start + index;
            if !wanted[at].is_finite() || !found[at].is_finite() {
                return Err(Fault::NotFinite { position, index });
            }
        }
        let mut token_largest = 0.0_f64;
        let mut token_index = 0;
        for index in 0..stage.width {
            let at = start + index;
            let gap = (f64::from(found[at]) - f64::from(wanted[at])).abs() / divisor;
            if gap > token_largest {
                token_largest = gap;
                token_index = index;
            }
            largest = largest.max(gap);
        }
        if token_largest > limit {
            return Err(Fault::Apart { position, index: token_index, gap: token_largest });
        }
    }
    Ok(largest)
}

/// Locate the first stage, in the order given, whose measure is a fault.
pub fn locate(stages: &[Stage<'_>], limit: f64) -> Option<Gap> {
    for (index, stage) in stages.iter().enumerate() {
        if let Err(fault) = measure(stage, limit) {
            return Some(Gap {
                stage: index,
                block: stage.block.to_string(),
                operator: stage.operator.to_string(),
                fault,
            });
        }
    }
    None
}
