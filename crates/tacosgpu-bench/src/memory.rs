//! Linux and Android expose the high-water mark in KiB. No RSS fallback.
pub fn peak_bytes(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?;
    let mut fields = line.split_whitespace();
    let value = fields.next()?.parse::<u64>().ok()?.checked_mul(1024)?;
    (fields.next()? == "kB" && fields.next().is_none() && value > 0).then_some(value)
}

/// The enforced soft limit in bytes. "unlimited" and missing data give None.
pub fn address_limit(limits: &str) -> Option<u64> {
    let line = limits.lines().find_map(|line| line.strip_prefix("Max address space "))?;
    let mut fields = line.split_whitespace();
    let soft = fields.next()?.parse().ok()?;
    fields.next()?;
    (fields.next()? == "bytes" && fields.next().is_none()).then_some(soft)
}
