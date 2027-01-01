use std::io::Write;
use std::process::{Command, Output, Stdio};
use std::time::Duration;
use tacosgpu_bench::memory::{address_limit, peak_bytes};
use tacosgpu_bench::timing::{rate, timing};

#[test]
fn bdd_gb01_timing() {
    let offsets = [725, 800, 975].map(Duration::from_millis);
    let measured = timing(&offsets);
    assert_eq!(measured.ttft_ms, Some(725.0));
    assert_eq!(measured.decode_ms, Some(250.0));
    assert_eq!(measured.decode_tps, Some(8.0));
    assert_eq!(measured.ms_per_token, Some(125.0));
    assert_eq!(rate(15, Duration::from_millis(500)), Some(30.0));
    assert_eq!(rate(0, offsets[0]), None);
    assert_eq!(rate(15, Duration::ZERO), None);
    assert_eq!(timing(&[]).ttft_ms, None);
    assert_eq!(timing(&offsets[..1]).ttft_ms, Some(725.0));
    for slice in [&offsets[..0], &offsets[..1], &[offsets[0]; 2], &[offsets[2], offsets[0]]] {
        let measured = timing(slice);
        assert_eq!(measured.decode_tps, None);
        assert_eq!(measured.ms_per_token, None);
    }
}

#[test]
fn bdd_gb02_memory() {
    assert_eq!(peak_bytes("VmPeak: 99 kB\nVmHWM:\t 13 kB\nVmRSS: 4 kB"), Some(13312));
    for bad in [
        "VmRSS: 1 kB",
        "VmHWM: 0 kB",
        "VmHWM: 1 MB",
        "VmHWM: 1 kB junk",
        "VmHWM: 18446744073709551615 kB",
        "",
    ] {
        assert_eq!(peak_bytes(bad), None);
    }
    assert_eq!(
        address_limit("Max address space   4000000000  4500000000  bytes"),
        Some(4_000_000_000)
    );
    for bad in ["Max address space  8 9 kB", "Max address space  unlimited unlimited bytes", ""] {
        assert_eq!(address_limit(bad), None);
    }
}

fn trial(path: &std::ffi::OsStr, context: &str, limit: &str, text: &[u8]) -> Output {
    threaded(path, context, limit, text, &[])
}

fn threaded(
    path: &std::ffi::OsStr,
    context: &str,
    limit: &str,
    text: &[u8],
    options: &[&str],
) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_generation"))
        .args(options)
        .arg(path)
        .args([context, limit])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // An invalid command may exit before reading the pipe.
    let _ = child.stdin.take().unwrap().write_all(text);
    child.wait_with_output().unwrap()
}

#[test]
fn bdd_gb03_refusals() {
    // A file that is no model. A request that is valid goes as far as opening it.
    let file = std::ffi::OsStr::new("Cargo.toml");
    let past = "18446744073709551616"; // one more than the largest count of a 64-bit machine
    for (context, limit, valid) in [
        ("0", "1", false),
        ("512", "0", false),
        ("2", "2", false),
        ("-1", "3", false),
        (past, "1", false),
        ("512", "3", true),
        // No length of ours bounds a measure: the model file does, once it is open.
        ("2049", "1", true),
        ("512", "257", true),
        ("262144", "4096", true),
        ("18446744073709551615", "9223372036854775808", false), // no room for these tokens
    ] {
        let output = trial(file, context, limit, b"private");
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!error.contains("private"));
        assert_eq!(error.contains("unexpected model size"), valid, "{context} {limit}: {error}");
        assert!(!error.contains("panicked"), "{error}");
    }
    // Nothing of ours bounds the text either. An empty one, and bytes that are no text, are refused.
    for (text, told) in [
        (vec![b'a'; 1 << 20], "unexpected model size"),
        (Vec::new(), "empty input"),
        (vec![0xff; 8], "input is not UTF-8"),
    ] {
        let output = trial(file, "512", "3", &text);
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(!output.status.success() && error.contains(told), "{} bytes: {error}", text.len());
    }
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_gb04_pinned() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("set TACOSGPU_BONSAI_GGUF");
    let text = code_input();
    let output = trial(&path, "512", "3", &text);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stderr, b"token 264\ntoken 488\ntoken 293\n");
    let packet = String::from_utf8(output.stdout).unwrap();
    assert!(packet.contains("\"prompt_ids\":[750, 912, 2877, 11, 293, 982, 262, 470]"));
    assert!(packet.contains("\"output_ids\":[264, 488, 293],\"stop_reason\":\"limit\""));
    for field in ["load_ms", "ttft_ms", "prefill_tps", "decode_tps", "ms_per_token"] {
        let value = packet
            .split_once(&format!("\"{field}\":"))
            .unwrap()
            .1
            .split(',')
            .next()
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert!(value.is_finite() && value > 0.0);
    }
}

#[test]
fn bdd_gb05_profile_bounds() {
    for args in
        [vec![], vec!["0"], vec!["31"], vec!["513"], vec!["32", "extra"], vec!["32"], vec!["512"]]
    {
        let result = Command::new(env!("CARGO_BIN_EXE_profile"))
            .args(&args)
            .env_remove("TACOSGPU_BONSAI_GGUF")
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        let err = String::from_utf8(result.stderr).unwrap();
        assert_eq!(err.contains("missing model path"), args == ["32"] || args == ["512"]);
    }
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_gb06_profile() {
    let output = Command::new(env!("CARGO_BIN_EXE_profile")).arg("32").output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let line = String::from_utf8(output.stdout).unwrap();
    assert!(line.contains("\"block\":0,\"prompt_id\":\"even-numbers-cycled\",\"visible\":32"));
    assert!(line.contains("\"kv_bytes\":262144,\"state_bytes\":8192,\"work_bytes\":91264,\"verification_bytes\":16384"));
    assert!(line.contains("\"bit_exact\":true"));
    assert!(line
        .contains(r#""columns":["query","key","value","output","gate","up","down","attention"]"#));
    for (name, count) in [("warmup_ns", 3), ("measured_ns", 5)] {
        let records =
            line.split_once(&format!("\"{name}\":[[")).unwrap().1.split_once("]]").unwrap().0;
        let entries: Vec<_> = records.split("], [").collect();
        assert_eq!(entries.len(), count);
        for row in entries {
            let durations: Vec<u128> = row.split(", ").map(|d| d.parse().unwrap()).collect();
            assert_eq!(durations.len(), 8);
            assert!(durations.iter().all(|d| *d > 0));
        }
    }
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_gb07_panel_pair() {
    let output = Command::new(env!("CARGO_BIN_EXE_profile"))
        .args(["32", "--compare-panels"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let line = String::from_utf8(output.stdout).unwrap();
    let (scalar, panel) =
        line.split_once(r#","panel4":{"order":"alternating-scalar-first","#).unwrap();
    assert!(scalar.contains(r#""bit_exact":true"#));
    for part in [scalar, panel] {
        for (field, n) in [("warmup_ns", 3), ("measured_ns", 5)] {
            let durations =
                part.split_once(&format!("\"{field}\":[[")).unwrap().1.split_once("]]").unwrap().0;
            assert_eq!(durations.split("], [").count(), n);
            for sample in durations.split("], [") {
                assert_eq!(sample.split(", ").count(), 8);
                assert!(sample.split(", ").all(|t| t.parse::<u128>().unwrap() > 0));
            }
        }
    }
}

fn code_input() -> Vec<u8> {
    let hex = include_str!("../../../fixtures/bonsai-1.7b/token_ids.tsv")
        .lines()
        .find_map(|line| line.strip_prefix("tokens\tcode\tplain\t"))
        .unwrap()
        .split('\t')
        .next()
        .unwrap();
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn bdd_gb08_threads() {
    for flags in [
        &["--threads"][..],
        &["--threads", "0"],
        &["--threads", "5"],
        &["--threads", "+1"],
        &["--threads", "4", "--threads", "2"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_generation"))
            .args(flags)
            .args(["Cargo.toml", "512", "3"])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--threads"));
    }
    for count in ["1", "2", "3", "4"] {
        let output = threaded(
            std::ffi::OsStr::new("Cargo.toml"),
            "512",
            "3",
            b"test",
            &["--threads", count],
        );
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected model size"));
    }
}

#[ignore = "needs TACOSGPU_BONSAI_GGUF"]
#[test]
fn bdd_gb09_engine() {
    let path = std::env::var_os("TACOSGPU_BONSAI_GGUF").expect("set TACOSGPU_BONSAI_GGUF");
    let text = code_input();
    for (count, kernel, helpers) in [("1", "scalar", 0), ("4", "panel4", 3)] {
        let output = threaded(&path, "512", "3", &text, &["--threads", count]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stderr, b"token 264\ntoken 488\ntoken 293\n");
        let s = String::from_utf8(output.stdout).unwrap();
        assert!(s.contains("\"output_ids\":[264, 488, 293],\"stop_reason\":\"limit\""));
        assert!(s.contains(&format!("\"kernel_variant\":\"{kernel}\"")));
        for (field, expected) in [
            ("threads", count.parse().unwrap()),
            ("helpers_created", helpers),
            ("helpers_joined", helpers),
            ("block_projections", 28 * 7 * 11),
            ("head_projections", 3),
        ] {
            let digits =
                s.split_once(&format!("\"{field}\":")).unwrap().1.split([',', '}']).next().unwrap();
            assert_eq!(digits.parse::<usize>().unwrap(), expected, "{field}");
        }
    }
}
