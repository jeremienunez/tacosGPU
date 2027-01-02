//! G01: the pinned Bonsai 1.7B GGUF against the reference manifest that
//! scripts/model_reference.py writes with another project's reader.
//!
//! The file weighs 248 MB and must stay out of Git, so the test is ignored by
//! default. Fetch the file with scripts/fetch_pinned_model.sh, then run:
//!
//! ```sh
//! TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
//!   cargo test --release -p tacosgpu-core --test model -- --ignored
//! ```
use tacosgpu_core::{
    Gguf, GgufError, GgufLimits, GgufTensor, GgufTensorType, GgufType, GgufValue, GGUF_VERSION,
    Q1_BYTES,
};

const MANIFEST: &str = include_str!("../../../fixtures/bonsai-1.7b/reference_directory.tsv");
const VARIABLE: &str = "TACOSGPU_BONSAI_GGUF";

/// CRC-32 as `zlib.crc32` computes it for the reference.
struct Crc([u32; 256]);

impl Crc {
    fn new() -> Self {
        let mut table = [0_u32; 256];
        for (entry, byte) in table.iter_mut().zip(0_u32..) {
            *entry =
                (0..8).fold(byte, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 });
        }
        Self(table)
    }

    /// Checksum of the chunks, as if they were one run of bytes.
    fn of<T: AsRef<[u8]>>(&self, chunks: impl IntoIterator<Item = T>) -> u32 {
        let mut state = !0_u32;
        for chunk in chunks {
            for &byte in chunk.as_ref() {
                state = self.0[usize::from((state as u8) ^ byte)] ^ (state >> 8);
            }
        }
        !state
    }
}

/// The reference names value types as llama.cpp does.
fn type_name(kind: GgufType) -> &'static str {
    match kind {
        GgufType::U8 => "UINT8",
        GgufType::I8 => "INT8",
        GgufType::U16 => "UINT16",
        GgufType::I16 => "INT16",
        GgufType::U32 => "UINT32",
        GgufType::I32 => "INT32",
        GgufType::F32 => "FLOAT32",
        GgufType::Bool => "BOOL",
        GgufType::String => "STRING",
        GgufType::Array => "ARRAY",
        GgufType::U64 => "UINT64",
        GgufType::I64 => "INT64",
        GgufType::F64 => "FLOAT64",
    }
}

fn value_text(value: GgufValue<'_>, crc: &Crc) -> String {
    match value {
        GgufValue::U8(v) => format!("UINT8\t{v}"),
        GgufValue::I8(v) => format!("INT8\t{v}"),
        GgufValue::U16(v) => format!("UINT16\t{v}"),
        GgufValue::I16(v) => format!("INT16\t{v}"),
        GgufValue::U32(v) => format!("UINT32\t{v}"),
        GgufValue::I32(v) => format!("INT32\t{v}"),
        GgufValue::U64(v) => format!("UINT64\t{v}"),
        GgufValue::I64(v) => format!("INT64\t{v}"),
        GgufValue::F32(v) => format!("FLOAT32\t{:08x}", v.to_bits()),
        GgufValue::F64(v) => format!("FLOAT64\t{:016x}", v.to_bits()),
        GgufValue::Bool(v) => format!("BOOL\t{v}"),
        GgufValue::String(v) => format!("STRING\t{}:{:08x}", v.len(), crc.of([v])),
        GgufValue::Array(v) => {
            let (kind, stored) = (type_name(v.element_type()), v.payload());
            format!("ARRAY\t{kind}:{}:{}:{:08x}", v.len(), stored.len(), crc.of([stored]))
        }
    }
}

fn tensor_text(tensor: &GgufTensor<'_>, file: &[u8], crc: &Crc) -> String {
    let (name, kind) = (tensor.name(), tensor.kind());
    let payload = tensor.payload(kind).unwrap_or_else(|error| panic!("{name}: {error}"));
    // Et aucun fichier entier supplémentaire n'est conservé : a payload is a
    // view into the bytes of the file, at the position the directory gives.
    let view = file.as_ptr_range();
    assert!(view.contains(&payload.as_ptr()) && payload.as_ptr_range().end <= view.end, "{name}");
    let at = usize::try_from(tensor.file_offset()).expect("a position in memory");
    assert_eq!(file.get(at..).map(<[u8]>::as_ptr), Some(payload.as_ptr()));
    let stored = match kind {
        GgufTensorType::F32 => "F32",
        GgufTensorType::F16 => "F16",
        GgufTensorType::Q1 => "Q1_0",
        GgufTensorType::Ptq1 => "PTQ1_0",
    };
    let dims: Vec<String> = tensor.dims().iter().map(usize::to_string).collect();
    let (at, len) = (tensor.file_offset(), tensor.byte_len());
    let line = format!(
        "tensor\t{name}\t{stored}\t{}\t{at}\t{len}\tpayload={:08x}",
        dims.join("x"),
        crc.of([payload])
    );
    if kind != GgufTensorType::Q1 {
        return line;
    }
    let matrix = tensor.q1_matrix().unwrap_or_else(|error| panic!("{name}: {error}"));
    let mut row = vec![0.0_f32; matrix.cols()];
    matrix.decode_row(0, &mut row).unwrap_or_else(|error| panic!("{name}: {error}"));
    let scales = crc.of(payload.chunks_exact(Q1_BYTES).map(|block| &block[..2]));
    let row0 = crc.of(row.iter().map(|weight| weight.to_le_bytes()));
    format!("{line}\tblocks={}\tscales={scales:08x}\trow0={row0:08x}", len / Q1_BYTES)
}

/// Every line of the manifest, rebuilt from the file with this crate alone.
fn read_lines(file: &[u8]) -> Vec<String> {
    let limits = GgufLimits::default();
    // The reader says how long the index must be before it walks anything.
    let required = match Gguf::parse(file, &limits, &mut []) {
        Err(GgufError::IndexTooSmall { required }) => required,
        other => panic!("expected the index size, got {other:?}"),
    };
    let mut index = vec![0_usize; required];
    let gguf = Gguf::parse(file, &limits, &mut index).expect("the pinned file is accepted");
    let crc = Crc::new();
    let count = |key: &str| match gguf.metadata(key) {
        Some(GgufValue::Array(array)) => array.len(),
        Some(GgufValue::String(text)) => text.len(),
        other => panic!("{key}: {other:?}"),
    };
    let mut lines = vec![
        format!(
            "header\tversion={GGUF_VERSION}\talignment={}\tpairs={}\ttensors={}\tdata_offset={}\ttensor_bytes={}\trequired_len={}",
            gguf.alignment(),
            gguf.metadata_len(),
            gguf.tensor_len(),
            gguf.data_offset(),
            gguf.tensor_bytes(),
            gguf.required_len()
        ),
        format!(
            "tokenizer\ttokens={}\tmerges={}\ttemplate_bytes={}",
            count("tokenizer.ggml.tokens"),
            count("tokenizer.ggml.merges"),
            count("tokenizer.chat_template")
        ),
    ];
    for (key, value) in gguf.metadata_iter() {
        assert_eq!(gguf.metadata(key), Some(value), "{key}: lookup by key");
        lines.push(format!("meta\t{key}\t{}", value_text(value, &crc)));
    }
    for tensor in gguf.tensors() {
        let found = gguf.tensor(tensor.name()).expect("lookup by name");
        assert_eq!((found.file_offset(), found.dims()), (tensor.file_offset(), tensor.dims()));
        lines.push(tensor_text(&tensor, file, &crc));
    }
    assert_eq!(lines.len(), 2 + gguf.metadata_len() + gguf.tensor_len());

    // US-02 on the real file: the directory alone gives the same figures, and
    // a payload that was not supplied is reported, never invented.
    let mut index = vec![0_usize; required];
    let directory = usize::try_from(gguf.data_offset()).expect("a length in memory");
    let prefix = file.get(..directory).expect("the directory is in the file");
    let dry = Gguf::parse_directory(prefix, &limits, &mut index).expect("directory alone");
    assert_eq!(
        (dry.required_len(), dry.tensor_bytes()),
        (gguf.required_len(), gguf.tensor_bytes())
    );
    let absent = dry.tensor("token_embd.weight").expect("embedding");
    assert_eq!(absent.payload(absent.kind()), Err(GgufError::DataOutOfBounds));
    lines
}

/// Compare with the manifest; the first difference names its tensor or key.
fn compare(file_len: usize, lines: &[String], manifest: &str) -> Result<(), String> {
    let mut expected = manifest.lines().filter(|line| !line.starts_with('#'));
    let pinned = expected.next().unwrap_or_default();
    if pinned.split('\t').nth(2) != Some(file_len.to_string().as_str()) {
        return Err(format!("{file_len} bytes read, manifest says `{pinned}`"));
    }
    let expected: Vec<&str> = expected.collect();
    if expected.len() != lines.len() {
        return Err(format!("{} lines read, {} in the manifest", lines.len(), expected.len()));
    }
    match expected.iter().zip(lines).find(|(wanted, read)| *wanted != read) {
        Some((wanted, read)) => Err(format!("manifest `{wanted}`, file `{read}`")),
        None => Ok(()),
    }
}

#[ignore = "needs the pinned 248 MB model file: see docs/MODEL.md"]
#[test]
fn bdd_g01() {
    // Étant donné un GGUF Bonsai 1.7B et son tokenizer à hash connu
    let path = std::env::var(VARIABLE)
        .unwrap_or_else(|_| panic!("set {VARIABLE} to the pinned Bonsai-1.7B-Q1_0.gguf"));
    let file = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));

    // Quand le loader analyse les métadonnées et les tenseurs
    let lines = read_lines(&file);

    // Alors les formes, offsets, types et échelles concordent avec la référence
    assert_eq!(compare(file.len(), &lines, MANIFEST), Ok(()));
    assert_eq!(lines.iter().filter(|line| line.contains("\tQ1_0\t")).count(), 197);
    assert_eq!(lines.iter().filter(|line| line.contains("\tF32\t")).count(), 113);

    // The comparison is not vacuous: a manifest that differs is refused, and
    // the refusal names the tensor or the key.
    let altered = [
        (
            "token_embd.weight\tQ1_0\t2048x151669\t5953312",
            "token_embd.weight\tQ1_0\t2048x151669\t5953344",
        ),
        ("qwen3.block_count\tUINT32\t28", "qwen3.block_count\tUINT32\t27"),
        ("blk.0.attn_q.weight\tQ1_0\t2048x2048", "blk.0.attn_q.weight\tQ1_0\t2048x1024"),
        ("tokenizer\ttokens=151669", "tokenizer\ttokens=151670"),
    ];
    for (from, to) in altered {
        assert_eq!(MANIFEST.matches(from).count(), 1, "{from}");
        let refusal = compare(file.len(), &lines, &MANIFEST.replace(from, to)).unwrap_err();
        assert!(refusal.contains(from) && refusal.contains(to), "{refusal}");
    }
    // Checksums count too: the first payload, the first scales, the first decoded row.
    let checks = [
        ("\tpayload=", "output_norm.weight"),
        ("\tscales=", "token_embd.weight"),
        ("\trow0=", "token_embd.weight"),
    ];
    for (field, name) in checks {
        let wrong = MANIFEST.replacen(field, &format!("{field}0"), 1);
        assert!(compare(file.len(), &lines, &wrong).unwrap_err().contains(name), "{field}");
    }
    // 2 summary lines, 32 pairs and 310 tensors are read; drop the last tensor of the manifest.
    let shorter = MANIFEST.rsplit_once("tensor\t").map_or("", |(head, _)| head);
    let refusal = compare(file.len(), &lines, shorter).unwrap_err();
    assert_eq!(refusal, "344 lines read, 343 in the manifest");
    assert!(compare(file.len() - 1, &lines, MANIFEST).unwrap_err().contains("248302272"));

    // Et aucun fichier entier supplémentaire n'est conservé inutilement en RAM
    // Linux reports the peak resident memory of the process: the file once,
    // plus a margin of a quarter, far below two copies.
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        let peak = status.lines().find_map(|line| line.strip_prefix("VmHWM:"));
        let kib: usize = peak
            .and_then(|text| text.trim().trim_end_matches("kB").trim().parse().ok())
            .expect("peak resident memory");
        assert!(kib * 1024 < file.len() + file.len() / 4, "peak resident memory: {kib} KiB");
    }
}
