//! Print the directory of a GGUF v3 file without reading its tensors.
//!
//! ```sh
//! cargo run --release --locked --offline -p tacosgpu-core --example gguf_directory -- model.gguf
//! ```
//!
//! Only the start of the file is read, in growing steps, until the directory
//! is complete. Add `--tensors` to list every tensor. A development tool: the
//! library itself stays `no_std` and never opens a file.
use std::{env, fs::File, io::Read, process::ExitCode};
use tacosgpu_core::{Gguf, GgufError, GgufLimits, GgufTensorType, GgufValue};

/// Read the shortest prefix, in megabyte steps, that holds the whole directory.
fn read_directory(path: &str, limits: &GgufLimits) -> Result<(Vec<u8>, Vec<usize>, u64), String> {
    let mut file = File::open(path).map_err(|error| format!("{path}: {error}"))?;
    let file_len = file.metadata().map_err(|error| format!("{path}: {error}"))?.len();
    let mut prefix = Vec::new();
    let mut index = Vec::new();
    let mut step = 1 << 20;
    loop {
        let read = file
            .by_ref()
            .take(step)
            .read_to_end(&mut prefix)
            .map_err(|error| format!("{path}: {error}"))?;
        loop {
            match Gguf::parse_directory(&prefix, limits, &mut index).map(|_| ()) {
                Ok(()) => return Ok((prefix, index, file_len)),
                Err(GgufError::IndexTooSmall { required }) => index.resize(required, 0),
                Err(GgufError::Truncated) if read > 0 => break,
                Err(error) => return Err(format!("{path}: refused, {error}")),
            }
        }
        step *= 2;
    }
}

fn describe(value: &GgufValue) -> String {
    match value {
        GgufValue::String(text) if text.len() > 60 => format!("string of {} bytes", text.len()),
        GgufValue::String(text) => format!("{text:?}"),
        GgufValue::Array(items) => format!("{} x {:?}", items.len(), items.element_type()),
        GgufValue::U8(v) => v.to_string(),
        GgufValue::I8(v) => v.to_string(),
        GgufValue::U16(v) => v.to_string(),
        GgufValue::I16(v) => v.to_string(),
        GgufValue::U32(v) => v.to_string(),
        GgufValue::I32(v) => v.to_string(),
        GgufValue::U64(v) => v.to_string(),
        GgufValue::I64(v) => v.to_string(),
        GgufValue::F32(v) => v.to_string(),
        GgufValue::F64(v) => v.to_string(),
        GgufValue::Bool(v) => v.to_string(),
    }
}

fn main() -> ExitCode {
    let mut list_tensors = false;
    let mut path = None;
    for argument in env::args().skip(1) {
        match argument.as_str() {
            "--tensors" => list_tensors = true,
            _ if path.is_none() => path = Some(argument),
            _ => path = Some(String::new()),
        }
    }
    let Some(path) = path.filter(|path| !path.is_empty()) else {
        eprintln!("usage: gguf_directory [--tensors] <file.gguf>");
        return ExitCode::from(2);
    };
    let limits = GgufLimits::default();
    let (prefix, mut index, file_len) = match read_directory(&path, &limits) {
        Ok(found) => found,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    let gguf = match Gguf::parse_directory(&prefix, &limits, &mut index) {
        Ok(gguf) => gguf,
        Err(error) => {
            eprintln!("{path}: refused, {error}");
            return ExitCode::FAILURE;
        }
    };
    println!("file: {file_len} bytes, {} read for the directory", prefix.len());
    println!(
        "GGUF v3: {} metadata pairs, {} tensors, alignment {}",
        gguf.metadata_len(),
        gguf.tensor_len(),
        gguf.alignment(),
    );
    println!(
        "data offset {}, tensor bytes {}, required length {}",
        gguf.data_offset(),
        gguf.tensor_bytes(),
        gguf.required_len(),
    );
    for (key, value) in gguf.metadata_iter() {
        println!("  {key} = {}", describe(&value));
    }
    for kind in [GgufTensorType::F32, GgufTensorType::F16, GgufTensorType::Q1] {
        let (count, bytes) = gguf
            .tensors()
            .filter(|tensor| tensor.kind() == kind)
            .fold((0, 0_u64), |(count, bytes), tensor| {
                (count + 1, bytes + tensor.byte_len() as u64)
            });
        println!("  {kind:?}: {count} tensors, {bytes} bytes");
    }
    if list_tensors {
        for tensor in gguf.tensors() {
            println!(
                "  {} {:?} {:?} at {} for {} bytes",
                tensor.name(),
                tensor.kind(),
                tensor.dims(),
                tensor.file_offset(),
                tensor.byte_len(),
            );
        }
    }
    let required = gguf.required_len();
    if file_len < required {
        println!("the file is {} bytes short of its own directory", required - file_len);
        return ExitCode::FAILURE;
    }
    println!("the file holds every tensor payload");
    ExitCode::SUCCESS
}
