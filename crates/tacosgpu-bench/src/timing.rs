//! Each offset is measured from request start to availability of a new ID.
//! An EOS decision, a quota check and cleanup have no offsets.

use std::time::Duration;

pub fn ms(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

pub fn rate(count: usize, duration: Duration) -> Option<f64> {
    if duration.is_zero() || count == 0 {
        return None;
    }
    Some(count as f64 / duration.as_secs_f64())
}

pub struct Timing {
    pub ttft_ms: Option<f64>,
    pub decode_ms: Option<f64>,
    pub decode_tps: Option<f64>,
    pub ms_per_token: Option<f64>,
}

pub fn timing(offsets: &[Duration]) -> Timing {
    let ttft_ms = offsets.first().copied().map(ms);
    let elapsed = offsets.last().and_then(|last| last.checked_sub(*offsets.first()?));
    let intervals = offsets.len().saturating_sub(1);
    let decode_tps = elapsed.and_then(|time| rate(intervals, time));
    let decode_ms = elapsed.filter(|_| intervals > 0).map(ms);
    let ms_per_token = decode_tps.map(|speed| 1000.0 / speed);
    Timing { ttft_ms, decode_ms, decode_tps, ms_per_token }
}
