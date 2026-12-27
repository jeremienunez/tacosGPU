//! One JSON object per process. Component bytes are F32 row lengths, not RSS.
use super::{measure::Times, REFERENCE, WARMUPS};
use std::io::{self, Write};
use tacosgpu_bench::memory::peak_bytes;
use tacosgpu_cli::Result;

pub fn write(
    visible: usize,
    stride: usize,
    width: usize,
    work: usize,
    samples: &[Times],
    panel: Option<&[Times]>,
) -> Result<()> {
    let rss = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| peak_bytes(&s))
        .map_or_else(|| "null".to_owned(), |v| v.to_string());
    let pin = REFERENCE
        .lines()
        .find(|line| line.starts_with("model\t"))
        .and_then(|line| line.split('\t').nth(3))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("missing model pin")?;
    let mut out = io::stdout().lock();
    write!(
        out,
        concat!(
            "{{\"block\":0,\"prompt_id\":\"even-numbers-cycled\",\"visible\":{},",
            "\"model_sha\":\"{}\",\"arch\":\"{}\",\"threads\":1,\"backend\":\"scalar-f32\",",
            "\"kv_bytes\":{},\"state_bytes\":{},\"work_bytes\":{},\"verification_bytes\":{},",
            "\"rss_peak_bytes\":{},\"bit_exact\":true,",
            "\"columns\":[\"query\",\"key\",\"value\",\"output\",\"gate\",\"up\",\"down\",\"attention\"],",
            "\"warmup_ns\":{:?},\"measured_ns\":{:?}"
        ),
        visible,
        pin,
        std::env::consts::ARCH,
        2 * stride * visible * 4,
        width * 4,
        work * 4,
        (width + 2 * stride) * 4,
        rss,
        &samples[..WARMUPS],
        &samples[WARMUPS..]
    )
    .map_err(|_| "cannot write result")?;
    if let Some(times) = panel {
        write!(out, r#","panel4":{{"order":"alternating-scalar-first","warmup_ns":{:?},"measured_ns":{:?}}}"#,
            &times[..WARMUPS], &times[WARMUPS..]).map_err(|_| "cannot write result")?;
    }
    writeln!(out, "}}").map_err(|_| "cannot write result")
}
