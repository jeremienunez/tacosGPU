//! Scenarios of features/gguf.feature. Fixtures are built here in memory;
//! scripts/check_oracle.py rebuilds the reference one with its own writer and
//! pins the same length, digest, offsets, ranges and projection.
use tacosgpu_core::GgufError as E;
use tacosgpu_core::GgufTensorType::{Ptq1, F16, F32, Q1};
use tacosgpu_core::{
    Error, Gguf, GgufLimits, GgufType, GgufValue, GGUF_DEFAULT_ALIGNMENT, GGUF_MAX_KEY_BYTES,
    GGUF_MAX_NAME_BYTES,
};

/// GGML identifiers of the four tensor types the reader accepts.
const F32_ID: u32 = 0;
const F16_ID: u32 = 1;
const Q1_ID: u32 = 41;
const PTQ1_ID: u32 = 143;
/// Reference fixture: 24 header bytes, 546 of metadata, 142 of tensor entries.
const DIRECTORY_END: usize = 712;
const DATA_OFFSET: usize = 736;
const REQUIRED_LEN: usize = 876;
const PERMISSIVE: GgufLimits = GgufLimits {
    max_metadata: usize::MAX,
    max_tensors: usize::MAX,
    max_string_bytes: usize::MAX,
    max_array_elements: usize::MAX,
};

fn string(bytes: &[u8]) -> Vec<u8> {
    [&(bytes.len() as u64).to_le_bytes()[..], bytes].concat()
}

fn scalar(kind: u32, value: &[u8]) -> Vec<u8> {
    [&kind.to_le_bytes()[..], value].concat()
}

fn text(value: &[u8]) -> Vec<u8> {
    scalar(8, &string(value))
}

fn array(element: u32, count: u64, payload: &[u8]) -> Vec<u8> {
    let head = [9_u32.to_le_bytes(), element.to_le_bytes()].concat();
    [&head[..], &count.to_le_bytes(), payload].concat()
}

fn strings(values: &[&[u8]]) -> Vec<u8> {
    values.iter().flat_map(|value| string(value)).collect()
}

fn u32_value(value: u32) -> Vec<u8> {
    scalar(4, &value.to_le_bytes())
}

#[derive(Clone)]
struct Tensor {
    name: Vec<u8>,
    dims: Vec<u64>,
    kind: u32,
    /// `None` stores the offset an upstream writer would.
    offset: Option<u64>,
    data: Vec<u8>,
}

fn tensor(name: &str, dims: &[u64], kind: u32, data: Vec<u8>) -> Tensor {
    let (name, dims) = (name.into(), dims.to_vec());
    Tensor { name, dims, kind, offset: None, data }
}

#[derive(Clone)]
struct Fixture {
    magic: [u8; 4],
    version: u32,
    /// `None` stores the real count.
    tensor_count: Option<u64>,
    pair_count: Option<u64>,
    pairs: Vec<(Vec<u8>, Vec<u8>)>,
    tensors: Vec<Tensor>,
    /// Alignment of the layout; the stored `general.alignment` pair is separate.
    alignment: usize,
}

impl Fixture {
    fn directory(&self) -> Vec<u8> {
        let tensor_count = self.tensor_count.unwrap_or(self.tensors.len() as u64);
        let pair_count = self.pair_count.unwrap_or(self.pairs.len() as u64);
        let mut out = self.magic.to_vec();
        out.extend_from_slice(&self.version.to_le_bytes());
        out.extend_from_slice(&tensor_count.to_le_bytes());
        out.extend_from_slice(&pair_count.to_le_bytes());
        for (key, value) in &self.pairs {
            out.extend_from_slice(&string(key));
            out.extend_from_slice(value);
        }
        let mut next = 0_u64;
        for tensor in &self.tensors {
            out.extend_from_slice(&string(&tensor.name));
            out.extend_from_slice(&(tensor.dims.len() as u32).to_le_bytes());
            for dim in &tensor.dims {
                out.extend_from_slice(&dim.to_le_bytes());
            }
            out.extend_from_slice(&tensor.kind.to_le_bytes());
            out.extend_from_slice(&tensor.offset.unwrap_or(next).to_le_bytes());
            next += tensor.data.len().next_multiple_of(self.alignment) as u64;
        }
        out
    }

    fn build(&self) -> Vec<u8> {
        let mut out = self.directory();
        out.resize(out.len().next_multiple_of(self.alignment), 0);
        for tensor in &self.tensors {
            out.extend_from_slice(&tensor.data);
            out.resize(out.len().next_multiple_of(self.alignment), 0);
        }
        out
    }

    fn value(&mut self, key: &str) -> &mut Vec<u8> {
        let pair = self.pairs.iter_mut().find(|(k, _)| k == key.as_bytes());
        &mut pair.unwrap().1
    }

    fn push(&mut self, key: &[u8], value: Vec<u8>) {
        self.pairs.push((key.to_vec(), value));
    }

    fn reshape(&mut self, tensor: usize, kind: u32, dims: &[u64]) {
        self.tensors[tensor].kind = kind;
        self.tensors[tensor].dims = dims.to_vec();
    }
}

/// Two rows of two Q1_0 blocks: +0.5 then -2 on the first row, -1 then +0.25 on the second.
fn q1_payload() -> Vec<u8> {
    let blocks = [(0x3800_u16, 255_u8), (0x4000, 0), (0x3c00, 0), (0x3400, 255)];
    let block = |&(scale, bits): &(u16, u8)| [&scale.to_le_bytes()[..], &[bits; 16]].concat();
    blocks.iter().flat_map(block).collect()
}

const HALVES: [u16; 6] = [0x3c00, 0xc000, 0x3800, 0x0000, 0x7bff, 0x0001];
const NORM: [f32; 3] = [1.0, -2.5, 0.125];
const TOKENS: [&str; 4] = ["a", "", "é", "日本"];

fn reference() -> Fixture {
    let shape = [256_u32.to_le_bytes(), 2_u32.to_le_bytes()].concat();
    let tokens = strings(&TOKENS.map(str::as_bytes));
    let pairs: Vec<(&str, Vec<u8>)> = vec![
        ("general.architecture", text(b"tacos")),
        ("general.alignment", u32_value(32)),
        ("fixture.u8", scalar(0, &[250])),
        ("fixture.i8", scalar(1, &(-3_i8).to_le_bytes())),
        ("fixture.u16", scalar(2, &65000_u16.to_le_bytes())),
        ("fixture.i16", scalar(3, &(-1234_i16).to_le_bytes())),
        ("fixture.i32", scalar(5, &(-100_000_i32).to_le_bytes())),
        ("fixture.f32", scalar(6, &0.5_f32.to_le_bytes())),
        ("fixture.flag", scalar(7, &[1])),
        ("fixture.u64", scalar(10, &((1_u64 << 40) + 7).to_le_bytes())),
        ("fixture.i64", scalar(11, &(-(1_i64 << 40)).to_le_bytes())),
        ("fixture.f64", scalar(12, &(-0.25_f64).to_le_bytes())),
        ("fixture.shape", array(4, 2, &shape)),
        ("fixture.tokens", array(8, 4, &tokens)),
        ("fixture.mask", array(7, 3, &[1, 0, 1])),
        ("fixture.empty", array(6, 0, &[])),
    ];
    let norm = NORM.iter().flat_map(|value| value.to_le_bytes()).collect();
    let halves = HALVES.iter().flat_map(|half| half.to_le_bytes()).collect();
    Fixture {
        magic: *b"GGUF",
        version: 3,
        tensor_count: None,
        pair_count: None,
        pairs: pairs.into_iter().map(|(key, value)| (key.into(), value)).collect(),
        tensors: vec![
            tensor("q1.weight", &[256, 2], Q1_ID, q1_payload()),
            tensor("norm.weight", &[3], F32_ID, norm),
            tensor("half.table", &[2, 3], F16_ID, halves),
        ],
        alignment: 32,
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let step = |digest: u64, &byte| (digest ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, step)
}

fn outcome(bytes: &[u8], limits: &GgufLimits, index: &mut [usize]) -> Result<(), E> {
    Gguf::parse(bytes, limits, index).map(|_| ())
}

fn edited(edit: impl FnOnce(&mut Fixture)) -> Vec<u8> {
    let mut fixture = reference();
    edit(&mut fixture);
    fixture.build()
}

/// The reference fixture, once edited, is refused with `expected` under the default limits.
#[track_caller]
fn refuses(expected: E, edit: impl FnOnce(&mut Fixture)) {
    assert_eq!(outcome(&edited(edit), &GgufLimits::default(), &mut [0; 64]), Err(expected));
}

/// Same, with every caller limit lifted: only the bytes and the arithmetic can refuse.
#[track_caller]
fn refuses_unlimited(expected: E, edit: impl FnOnce(&mut Fixture)) {
    assert_eq!(outcome(&edited(edit), &PERMISSIVE, &mut [0; 64]), Err(expected));
}

#[track_caller]
fn accepts(edit: impl FnOnce(&mut Fixture)) -> Vec<u8> {
    let bytes = edited(edit);
    assert_eq!(outcome(&bytes, &GgufLimits::default(), &mut [0; 64]), Ok(()));
    bytes
}

/// Use everything a validated directory exposes and check what must then hold.
fn walk(gguf: &Gguf, bytes: &[u8], whole_file: bool) {
    let mut pairs = 0;
    for (key, value) in gguf.metadata_iter() {
        assert_eq!(gguf.metadata(key), Some(value), "{key}");
        if let GgufValue::Array(items) = value {
            let is_text = items.element_type() == GgufType::String;
            assert_eq!(items.strings().count(), if is_text { items.len() } else { 0 }, "{key}");
        }
        pairs += 1;
    }
    assert_eq!(pairs, gguf.metadata_len());
    let (mut tensors, mut total) = (0, 0_u64);
    for tensor in gguf.tensors() {
        let (name, start, len) = (tensor.name(), tensor.file_offset(), tensor.byte_len());
        let found = gguf.tensor(name).unwrap();
        assert_eq!((found.file_offset(), found.byte_len()), (start, len), "{name}");
        assert!(start % gguf.alignment() as u64 == 0 && start >= gguf.data_offset(), "{name}");
        match tensor.payload(tensor.kind()) {
            Ok(payload) => {
                let at = usize::try_from(start).expect("a position in memory");
                assert!(std::ptr::eq(payload, &bytes[at..at + len]), "{name}");
            }
            Err(error) => assert!(!whole_file && error == E::DataOutOfBounds, "{name}"),
        }
        let _ = tensor.q1_matrix();
        total += len as u64;
        tensors += 1;
    }
    assert_eq!((tensors, total), (gguf.tensor_len(), gguf.tensor_bytes()));
    assert!(!whole_file || gguf.required_len() <= bytes.len() as u64);
}

#[test]
fn bdd_g02() {
    // Given: a valid file. When: it is cut at every length. Then: a stable refusal.
    let limits = GgufLimits::default();
    let bytes = reference().build();
    for len in 0..bytes.len() {
        let expected = match len {
            _ if len < DIRECTORY_END => Err(E::Truncated),
            _ if len < REQUIRED_LEN => Err(E::DataOutOfBounds),
            _ => Ok(()),
        };
        assert_eq!(outcome(&bytes[..len], &limits, &mut [0; 19]), expected, "{len} bytes");
    }

    // Given: counts, lengths, dimensions and offsets far beyond the file.
    // Then: each is refused by a limit, by the index or by checked arithmetic.
    for count in [u64::MAX, 1 << 63, 1 << 40] {
        let long_value = [&8_u32.to_le_bytes()[..], &count.to_le_bytes()].concat();
        refuses(E::TooManyTensors, |f| f.tensor_count = Some(count));
        refuses(E::TooManyMetadata, |f| f.pair_count = Some(count));
        refuses(E::InvalidKey, |f| f.push(&[], count.to_le_bytes().to_vec()));
        refuses(E::StringTooLong, |f| f.push(b"k", long_value));
        refuses(E::ArrayTooLong, |f| f.push(b"k", array(0, count, &[])));
        refuses(E::ArrayTooLong, |f| f.push(b"k", array(8, count, &[])));
        refuses(E::InvalidOffset, |f| f.tensors[1].offset = Some(count));
    }
    for sign_bit in [u64::MAX, 1 << 63] {
        refuses(E::InvalidDimensions, |f| f.tensors[1].dims = vec![sign_bit]);
    }
    // With the caller's limits lifted, the bytes left and the index still bound the work.
    let many = 1 << 30;
    let required = many as usize + 16;
    refuses_unlimited(E::IndexTooSmall { required }, |f| f.tensor_count = Some(many));
    let required = many as usize + 3;
    refuses_unlimited(E::IndexTooSmall { required }, |f| f.pair_count = Some(many));
    refuses_unlimited(E::SizeOverflow, |f| f.tensor_count = Some(usize::MAX as u64));
    // A value that announces 2^30 bytes or elements and stops after its header.
    // No tensor follows, so no later byte can pass for content on any `usize`.
    let long_value = [&8_u32.to_le_bytes()[..], &many.to_le_bytes()].concat();
    for value in [long_value, array(0, many, &[]), array(8, many, &[])] {
        let mut cut = reference();
        cut.tensors.clear();
        cut.push(b"k", value);
        assert_eq!(outcome(&cut.directory(), &PERMISSIVE, &mut [0; 64]), Err(E::Truncated));
    }
    let wraps = usize::MAX as u64 / 8 + 1;
    refuses_unlimited(E::SizeOverflow, |f| f.push(b"k", array(10, wraps, &[])));

    // Products, padding and file positions that leave usize. A position is counted
    // on 64 bits: where a length fits 32 bits, the payload is only missing.
    let placed = if usize::BITS < 64 { E::DataOutOfBounds } else { E::SizeOverflow };
    let half = usize::MAX as u64 / 2;
    refuses(E::SizeOverflow, |f| f.reshape(2, F32_ID, &[half]));
    refuses(E::SizeOverflow, |f| f.reshape(2, F32_ID, &[1 << 16; 4]));
    refuses(placed, |f| f.reshape(2, F16_ID, &[half / 4, 4]));
    refuses(placed, |f| f.reshape(2, F16_ID, &[half]));
    refuses(E::SizeOverflow, |f| f.reshape(2, Q1_ID, &[128 << 20, half]));
    // This one fits alone, but not once placed after the directory.
    refuses(placed, |f| f.reshape(2, F16_ID, &[half - 255]));
    // A declared gibibyte is located, never allocated, and found missing.
    refuses(E::DataOutOfBounds, |f| f.reshape(2, F32_ID, &[1 << 28]));

    // Upstream counts elements as int64. A Q1_0 shape can leave that count while
    // its packed bytes still fit usize: the directory alone must refuse it.
    let directory = |dims: &[u64]| {
        let mut fixture = reference();
        fixture.reshape(2, Q1_ID, dims);
        let bytes = fixture.directory();
        Gguf::parse_directory(&bytes, &limits, &mut [0; 64]).map(|gguf| gguf.tensor_bytes())
    };
    for dims in
        [&[128, 1 << 56][..], &[1 << 62, 2], &[1 << 32, 1 << 32], &[128, 1 << 20, 1 << 20, 65536]]
    {
        assert_eq!(directory(dims), Err(E::SizeOverflow), "{dims:?}");
        refuses(E::SizeOverflow, |f| f.reshape(2, Q1_ID, dims));
    }
    // One row less stays below i64::MAX. The shape is then accepted wherever
    // its 18 bytes per row fit usize, and its payload is missing from the file.
    let rows = (1_u64 << 56) - 1;
    // The table is a length in memory; the sum of the three is one of the file.
    let packed =
        |rows: u64| usize::try_from(18 * rows).map(|_| 18 * rows + 84).map_err(|_| E::SizeOverflow);
    assert_eq!(directory(&[128, rows]), packed(rows));
    assert_eq!(directory(&[128, 1 << 20, 1 << 20, 65535]), packed(65535 << 40));
    let missing = packed(rows).map_or(E::SizeOverflow, |_| E::DataOutOfBounds);
    refuses(missing, |f| f.reshape(2, Q1_ID, &[128, rows]));

    // Given: every directory byte altered three ways. Then: no panic, and an
    // accepted file still honours every guarantee of a validated directory.
    let mut mutated = bytes.clone();
    let mut accepted = 0;
    for position in 0..DIRECTORY_END {
        for mask in [0x01, 0x80, 0xff] {
            mutated[position] ^= mask;
            let mut index = [0; 64];
            if let Ok(gguf) = Gguf::parse(&mutated, &limits, &mut index) {
                walk(&gguf, &mutated, true);
                accepted += 1;
            }
            let prefix = &mutated[..DIRECTORY_END];
            if let Ok(gguf) = Gguf::parse_directory(prefix, &limits, &mut index) {
                walk(&gguf, prefix, false);
            }
            mutated[position] ^= mask;
        }
    }
    assert_eq!(mutated, bytes);
    assert!(accepted > 0 && accepted < 3 * DIRECTORY_END, "{accepted} mutations accepted");
}

#[test]
fn bdd_g03_gguf_q1_by_name() {
    // Given: the reference fixture, byte for byte the one the Python oracle writes.
    let bytes = reference().build();
    assert_eq!((bytes.len(), fnv1a64(&bytes)), (896, 0x7edb_0b4e_14ca_72fc));
    // When: the Q1_0 tensor is resolved by name. The view outlives the index.
    let (tensor, matrix) = {
        let mut index = [0; 19];
        let gguf = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).unwrap();
        assert_eq!((gguf.metadata_len(), gguf.tensor_len()), (16, 3));
        assert_eq!((gguf.alignment(), gguf.data_offset()), (32, DATA_OFFSET as u64));
        assert_eq!((gguf.tensor_bytes(), gguf.required_len()), (96, REQUIRED_LEN as u64));
        walk(&gguf, &bytes, true);
        let tensor = gguf.tensor("q1.weight").unwrap();
        (tensor, tensor.q1_matrix().unwrap())
    };
    // Then: the exact range is borrowed and projects to the independent golden values.
    assert_eq!((tensor.name(), tensor.kind(), tensor.dims()), ("q1.weight", Q1, &[256, 2][..]));
    assert_eq!((tensor.file_offset(), tensor.byte_len()), (736, 72));
    assert!(std::ptr::eq(tensor.payload(Q1).unwrap(), &bytes[736..808]));
    assert_eq!((matrix.rows(), matrix.cols()), (2, 256));
    let mut output = [0.0; 2];
    matrix.gemv_f32(&[1.0; 256], &mut output).unwrap();
    assert_eq!(output, [-192.0, -96.0]);
}

#[test]
fn bdd_g04_gguf_typed_tensors() {
    let limits = GgufLimits::default();
    let bytes = reference().build();
    let mut index = [0; 19];
    let gguf = Gguf::parse(&bytes, &limits, &mut index).unwrap();
    // F32 and F16 tensors: exact borrowed ranges, in the stored byte order.
    let norm = gguf.tensor("norm.weight").unwrap();
    assert_eq!((norm.kind(), norm.dims(), norm.file_offset()), (F32, &[3][..], 832));
    let payload = norm.payload(F32).unwrap();
    assert!(std::ptr::eq(payload, &bytes[832..844]));
    let decode = |chunk: &[u8]| f32::from_le_bytes(chunk.try_into().unwrap());
    assert_eq!(payload.chunks_exact(4).map(decode).collect::<Vec<_>>(), NORM);
    let half = gguf.tensor("half.table").unwrap();
    assert_eq!((half.kind(), half.dims(), half.file_offset()), (F16, &[2, 3][..], 864));
    let payload = half.payload(F16).unwrap();
    assert!(std::ptr::eq(payload, &bytes[864..876]));
    let decode = |chunk: &[u8]| u16::from_le_bytes(chunk.try_into().unwrap());
    assert_eq!(payload.chunks_exact(2).map(decode).collect::<Vec<_>>(), HALVES);
    // A payload is only handed out as the type it is stored in.
    let q1 = gguf.tensor("q1.weight").unwrap();
    for (tensor, wrong) in [(norm, F16), (norm, Q1), (half, F32), (half, Q1), (q1, F32), (q1, F16)]
    {
        assert_eq!(tensor.payload(wrong), Err(E::TypeMismatch), "{}", tensor.name());
    }
    assert_eq!(norm.q1_matrix().unwrap_err(), E::TypeMismatch);
    assert_eq!(half.q1_matrix().unwrap_err(), E::TypeMismatch);
    // File order is payload order; lookups do not depend on it.
    let order: Vec<_> = gguf.tensors().map(|t| (t.name(), t.file_offset())).collect();
    assert_eq!(order, [("q1.weight", 736), ("norm.weight", 832), ("half.table", 864)]);
    assert!(gguf.tensor("missing").is_none() && gguf.tensor("").is_none());

    // The stored alignment moves the data section and pads every payload.
    let mut wide = reference();
    wide.alignment = 64;
    *wide.value("general.alignment") = u32_value(64);
    let bytes = wide.build();
    let gguf = Gguf::parse(&bytes, &limits, &mut index).unwrap();
    assert_eq!((bytes.len(), gguf.alignment(), gguf.data_offset()), (1024, 64, 768));
    assert_eq!(gguf.tensors().map(|t| t.file_offset()).collect::<Vec<_>>(), [768, 896, 960]);
    walk(&gguf, &bytes, true);
    // Without the pair, the default applies: 33 bytes less directory, same padding rule.
    let mut plain = reference();
    plain.pairs.remove(1);
    let bytes = plain.build();
    let gguf = Gguf::parse(&bytes, &limits, &mut index).unwrap();
    assert_eq!((gguf.alignment(), gguf.data_offset()), (GGUF_DEFAULT_ALIGNMENT, 704));
    assert_eq!((GGUF_DEFAULT_ALIGNMENT, gguf.metadata("general.alignment")), (32, None));
    walk(&gguf, &bytes, true);

    // Q1_0 views: one row for rank 1, no matrix above rank 2, scales checked by the view.
    let mut shapes = reference();
    shapes.tensors = vec![
        tensor("row", &[128], Q1_ID, q1_payload()[..18].to_vec()),
        tensor("cube", &[128, 1, 2], Q1_ID, q1_payload()[..36].to_vec()),
        tensor("nan", &[128], Q1_ID, [&[0x00, 0x7e][..], &[0; 16]].concat()),
    ];
    let bytes = shapes.build();
    let gguf = Gguf::parse(&bytes, &limits, &mut index).unwrap();
    let row = gguf.tensor("row").unwrap().q1_matrix().unwrap();
    assert_eq!((row.rows(), row.cols()), (1, 128));
    let cube = gguf.tensor("cube").unwrap();
    assert_eq!((cube.dims(), cube.byte_len()), (&[128, 1, 2][..], 36));
    assert_eq!(cube.q1_matrix().unwrap_err(), E::InvalidRank);
    let nan = gguf.tensor("nan").unwrap();
    assert_eq!(nan.q1_matrix().unwrap_err(), E::Payload(Error::InvalidScale));
}

#[test]
fn bdd_g05_gguf_metadata_values() {
    let bytes = reference().build();
    let mut index = [0; 19];
    let gguf = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).unwrap();
    // Every scalar type, by key.
    for (key, expected) in [
        ("general.architecture", GgufValue::String("tacos")),
        ("general.alignment", GgufValue::U32(32)),
        ("fixture.u8", GgufValue::U8(250)),
        ("fixture.i8", GgufValue::I8(-3)),
        ("fixture.u16", GgufValue::U16(65000)),
        ("fixture.i16", GgufValue::I16(-1234)),
        ("fixture.i32", GgufValue::I32(-100_000)),
        ("fixture.f32", GgufValue::F32(0.5)),
        ("fixture.flag", GgufValue::Bool(true)),
        ("fixture.u64", GgufValue::U64((1 << 40) + 7)),
        ("fixture.i64", GgufValue::I64(-(1 << 40))),
        ("fixture.f64", GgufValue::F64(-0.25)),
    ] {
        assert_eq!(gguf.metadata(key), Some(expected), "{key}");
    }
    let value = |key: &str| gguf.metadata(key).unwrap();
    assert_eq!(value("fixture.u8").as_u64(), Some(250));
    assert_eq!(value("fixture.u16").as_u64(), Some(65000));
    assert_eq!(value("general.alignment").as_u64(), Some(32));
    assert_eq!(value("fixture.u64").as_u64(), Some((1 << 40) + 7));
    assert_eq!((value("fixture.i32").as_u64(), value("fixture.flag").as_u64()), (None, None));
    assert_eq!(value("general.architecture").as_str(), Some("tacos"));
    assert_eq!((value("fixture.u8").as_str(), value("fixture.tokens").as_str()), (None, None));
    for missing in ["", "fixture", "fixture.u8 ", "general.architecture\0", "zzz"] {
        assert_eq!(gguf.metadata(missing), None, "{missing:?}");
    }
    // Arrays stay in the file: element type, count and stored bytes.
    let array = |key: &str| match value(key) {
        GgufValue::Array(items) => items,
        other => panic!("{key}: {other:?}"),
    };
    let shape = array("fixture.shape");
    assert_eq!((shape.element_type(), shape.len()), (GgufType::U32, 2));
    assert_eq!(shape.payload(), [0, 1, 0, 0, 2, 0, 0, 0]);
    let tokens = array("fixture.tokens");
    assert_eq!((tokens.element_type(), tokens.len()), (GgufType::String, 4));
    assert_eq!((tokens.payload().len(), tokens.strings().collect::<Vec<_>>()), (41, TOKENS.into()));
    let mask = array("fixture.mask");
    assert_eq!((mask.element_type(), mask.payload()), (GgufType::Bool, &[1, 0, 1][..]));
    assert_eq!((mask.strings().next(), mask.is_empty()), (None, false));
    let empty = array("fixture.empty");
    assert_eq!((empty.element_type(), empty.len(), empty.is_empty()), (GgufType::F32, 0, true));
    assert!(empty.payload().is_empty());
    // File order is kept for iteration, whatever the order of the index.
    let keys: Vec<_> = gguf.metadata_iter().map(|(key, _)| key.as_bytes().to_vec()).collect();
    let stored: Vec<_> = reference().pairs.into_iter().map(|(key, _)| key).collect();
    assert_eq!(keys, stored);
}

#[test]
fn bdd_g06_gguf_limits() {
    let bytes = reference().build();
    let exact =
        GgufLimits { max_metadata: 16, max_tensors: 3, max_string_bytes: 6, max_array_elements: 4 };
    assert_ne!(exact, GgufLimits::default());
    assert_eq!(outcome(&bytes, &exact, &mut [0; 19]), Ok(()));
    // One less than the file needs, one limit at a time.
    for (limits, expected) in [
        (GgufLimits { max_metadata: 15, ..exact }, E::TooManyMetadata),
        (GgufLimits { max_tensors: 2, ..exact }, E::TooManyTensors),
        (GgufLimits { max_string_bytes: 5, ..exact }, E::StringTooLong),
        (GgufLimits { max_string_bytes: 4, ..exact }, E::StringTooLong),
        (GgufLimits { max_array_elements: 3, ..exact }, E::ArrayTooLong),
        (GgufLimits { max_metadata: 0, max_tensors: 0, ..exact }, E::TooManyTensors),
    ] {
        assert_eq!(outcome(&bytes, &limits, &mut [0; 19]), Err(expected), "{limits:?}");
    }
    // The index is sized from the header, before the directory is walked.
    let too_small = Err(E::IndexTooSmall { required: 19 });
    for len in [0, 1, 18] {
        assert_eq!(outcome(&bytes, &exact, &mut vec![0; len]), too_small, "index of {len}");
    }
    assert_eq!(outcome(&bytes[..24], &exact, &mut []), too_small);
    let mut index = [usize::MAX; 40];
    let gguf = Gguf::parse(&bytes, &exact, &mut index).unwrap();
    walk(&gguf, &bytes, true);
    assert_eq!(index[19..], [usize::MAX; 21]);
    // Fixed ceilings of the format: key and tensor name lengths.
    assert_eq!((GGUF_MAX_KEY_BYTES, GGUF_MAX_NAME_BYTES), (65_535, 63));
    accepts(|f| f.push(&[b'k'; 65_535], scalar(0, &[1])));
    refuses(E::InvalidKey, |f| f.push(&[b'k'; 65_536], scalar(0, &[1])));
    accepts(|f| f.tensors[0].name = vec![b'n'; 63]);
    refuses(E::InvalidTensorName, |f| f.tensors[0].name = vec![b'n'; 64]);
}

#[test]
fn bdd_g07_gguf_invalid_names() {
    // Strings that are not UTF-8, wherever they are stored.
    for invalid in [&[0xff, 0xfe][..], &[0xc3, 0x28], &[0xc3], &[b'a', 0x80], &[0xed, 0xa0, 0x80]] {
        refuses(E::InvalidUtf8, |f| f.push(invalid, scalar(0, &[1])));
        refuses(E::InvalidUtf8, |f| f.push(b"k", text(invalid)));
        refuses(E::InvalidUtf8, |f| f.push(b"k", array(8, 2, &strings(&[b"ok", invalid]))));
        refuses(E::InvalidUtf8, |f| f.tensors[1].name = invalid.to_vec());
    }
    // Keys: not empty, no NUL, unique.
    refuses(E::InvalidKey, |f| f.push(b"", scalar(0, &[1])));
    refuses(E::InvalidKey, |f| f.push(b"a\0b", scalar(0, &[1])));
    refuses(E::InvalidKey, |f| f.pairs[5].0 = b"\0".to_vec());
    refuses(E::DuplicateKey, |f| f.push(b"fixture.u8", scalar(0, &[250])));
    refuses(E::DuplicateKey, |f| f.push(b"fixture.tokens", text(b"x")));
    refuses(E::DuplicateKey, |f| f.push(b"general.alignment", u32_value(32)));
    refuses(E::DuplicateKey, |f| f.pairs[15].0 = f.pairs[0].0.clone());
    accepts(|f| f.push("fixture.É".as_bytes(), text(b"NUL \0 is allowed in a value")));
    // Tensor names: not empty, no NUL, unique.
    refuses(E::InvalidTensorName, |f| f.tensors[0].name.clear());
    refuses(E::InvalidTensorName, |f| f.tensors[2].name = b"a\0".to_vec());
    refuses(E::DuplicateTensor, |f| f.tensors[2].name = b"q1.weight".to_vec());
    refuses(E::DuplicateTensor, |f| f.tensors[0].name = b"norm.weight".to_vec());
    // Rank 1 to 4, positive dimensions, whole Q1_0 blocks.
    for rank in [0, 5, 6, 64] {
        refuses(E::InvalidRank, |f| f.tensors[1].dims = vec![1; rank]);
    }
    // The rank is refused before the type is read.
    refuses(E::InvalidRank, |f| (f.tensors[1].dims, f.tensors[1].kind) = (vec![], 99));
    accepts(|f| f.tensors[1].dims = vec![3, 1, 1, 1]);
    for dims in [&[0][..], &[3, 0], &[0, 3], &[1, 1, 1, 0]] {
        refuses(E::InvalidDimensions, |f| f.tensors[1].dims = dims.to_vec());
    }
    for dims in [&[127, 2][..], &[129, 2], &[2, 256], &[1]] {
        refuses(E::InvalidDimensions, |f| f.tensors[0].dims = dims.to_vec());
    }
    // Alignment: a u32 power of two, nothing else.
    for alignment in [0, 3, 12, 48, 96, u32::MAX] {
        refuses(E::InvalidAlignment, |f| *f.value("general.alignment") = u32_value(alignment));
    }
    for stored in [
        scalar(10, &32_u64.to_le_bytes()),
        scalar(5, &32_i32.to_le_bytes()),
        scalar(2, &32_u16.to_le_bytes()),
        text(b"32"),
        array(4, 1, &32_u32.to_le_bytes()),
    ] {
        refuses(E::InvalidAlignment, |f| *f.value("general.alignment") = stored);
    }
    for alignment in [1, 2, 8, 4096] {
        let bytes = accepts(|f| {
            f.alignment = alignment as usize;
            *f.value("general.alignment") = u32_value(alignment);
        });
        assert_eq!(bytes.len() % alignment as usize, 0);
    }
}

#[test]
fn bdd_g08_gguf_invalid_ranges() {
    // Payloads follow each other, each padded to the alignment: 0, 96, 128.
    for (tensor, offset) in [
        (0, 32),  // the data section does not start with the first tensor
        (1, 0),   // same range as the first tensor
        (1, 64),  // aligned, inside the first tensor
        (1, 72),  // right after the first tensor, unaligned
        (1, 97),  // unaligned
        (1, 128), // aligned, leaves a gap
        (2, 96),  // same range as the second tensor
        (2, 160), // aligned, leaves a gap
    ] {
        refuses(E::InvalidOffset, |f| f.tensors[tensor].offset = Some(offset));
    }
    refuses(E::InvalidOffset, |f| {
        f.tensors[1].offset = Some(128);
        f.tensors[2].offset = Some(96);
    });
    // A payload the file does not hold.
    let bytes = reference().build();
    let limits = GgufLimits::default();
    let missing = Err(E::DataOutOfBounds);
    assert_eq!(outcome(&bytes[..REQUIRED_LEN - 1], &limits, &mut [0; 19]), missing);
    assert_eq!(outcome(&bytes[..DATA_OFFSET], &limits, &mut [0; 19]), missing);
    refuses(E::DataOutOfBounds, |f| f.tensors[2].dims = vec![2, 300]);
    // Tensor types outside F32, F16, Q1_0 and PTQ1_0 are named, never reinterpreted.
    for kind in [2, 8, 24, 28, 30, 34, 40, 42, 43, 142, 144, 0x0100_0000, u32::MAX] {
        refuses(E::UnsupportedTensorType(kind), |f| f.tensors[1].kind = kind);
    }
}

#[test]
fn bdd_g09_gguf_header_rejects() {
    for magic in [*b"GGML", *b"gguf", *b"GGUf", *b"FUGG", [0; 4]] {
        refuses(E::BadMagic, |f| f.magic = magic);
    }
    // 0x0300_0000 is how a big-endian version 3 file reads.
    for version in [0, 1, 2, 4, 0x0300_0000, u32::MAX] {
        refuses(E::UnsupportedVersion(version), |f| f.version = version);
    }
    for kind in [13, 14, 100, 0x0800_0000, u32::MAX] {
        refuses(E::InvalidMetadataType, |f| f.push(b"k", scalar(kind, &[0; 8])));
        refuses(E::InvalidMetadataType, |f| f.push(b"k", array(kind, 1, &[0; 8])));
    }
    refuses(E::InvalidMetadataType, |f| f.push(b"k", array(9, 1, &array(0, 1, &[7]))));
    for byte in [2, 0x80, 0xff] {
        refuses(E::InvalidBool, |f| f.push(b"k", scalar(7, &[byte])));
        refuses(E::InvalidBool, |f| f.push(b"k", array(7, 3, &[1, byte, 0])));
    }
}

#[test]
fn bdd_g10_gguf_directory_prefix() {
    // Given: only the directory of the reference file, as a download would start.
    let bytes = reference().build();
    let prefix = &bytes[..DIRECTORY_END];
    let limits = GgufLimits::default();
    let mut index = [0; 19];
    assert_eq!(outcome(prefix, &limits, &mut index), Err(E::DataOutOfBounds));
    let short = Gguf::parse_directory(&prefix[..DIRECTORY_END - 1], &limits, &mut index);
    assert_eq!(short.unwrap_err(), E::Truncated);
    // When: the directory is validated alone. Then: the plan of the whole file is known.
    let gguf = Gguf::parse_directory(prefix, &limits, &mut index).unwrap();
    assert_eq!(
        (gguf.data_offset(), gguf.required_len()),
        (DATA_OFFSET as u64, REQUIRED_LEN as u64)
    );
    assert_eq!(gguf.tensor_bytes(), 96);
    assert_eq!(gguf.metadata("general.architecture"), Some(GgufValue::String("tacos")));
    walk(&gguf, prefix, false);
    let q1 = gguf.tensor("q1.weight").unwrap();
    assert_eq!((q1.file_offset(), q1.byte_len()), (736, 72));
    assert_eq!(q1.payload(Q1), Err(E::DataOutOfBounds));
    assert_eq!(q1.q1_matrix().unwrap_err(), E::DataOutOfBounds);
    assert_eq!(q1.payload(F32), Err(E::TypeMismatch));
    // A model far larger than the prefix is planned without being read.
    let mut large = reference();
    large.reshape(2, F32_ID, &[1 << 14, 1 << 14]);
    let directory = large.directory();
    let gguf = Gguf::parse_directory(&directory, &limits, &mut index).unwrap();
    assert_eq!(gguf.tensor_bytes(), 72 + 12 + (1 << 30));
    assert_eq!(gguf.required_len(), DATA_OFFSET as u64 + 128 + (1 << 30));
    // A file without tensors has no data section to align or to require.
    let mut bare = reference();
    bare.tensors.clear();
    let bytes = bare.directory();
    let gguf = Gguf::parse(&bytes, &limits, &mut index).unwrap();
    assert_eq!((bytes.len(), gguf.tensor_len(), gguf.tensor_bytes()), (570, 0, 0));
    assert_eq!((gguf.data_offset(), gguf.required_len(), gguf.tensors().count()), (570, 570, 0));
    walk(&gguf, &bytes, true);
    bare.pairs.clear();
    let bytes = bare.directory();
    let gguf = Gguf::parse(&bytes, &limits, &mut []).unwrap();
    assert_eq!((bytes.len(), gguf.metadata_len(), gguf.tensor_len()), (24, 0, 0));
    assert_eq!((gguf.alignment(), gguf.required_len()), (GGUF_DEFAULT_ALIGNMENT, 24));
    assert_eq!(gguf.metadata_iter().count(), 0);
}

/// How many places the index of a file takes, asked of its first bytes alone.
#[test]
fn places_counted_in_the_header() {
    const HEADER: usize = 24;
    let limits = GgufLimits::default();
    let bytes = reference().build();
    let asked = outcome(&bytes, &limits, &mut []);
    assert_eq!(asked, Err(E::IndexTooSmall { required: 19 }));
    for length in [HEADER, HEADER + 1, DIRECTORY_END, bytes.len()] {
        assert_eq!(Gguf::places(&bytes[..length], &limits), Ok(19), "{length}");
    }
    // A header cut short says nothing, and what it says is held to the limits of the caller.
    for length in 0..HEADER {
        assert_eq!(Gguf::places(&bytes[..length], &limits), Err(E::Truncated), "{length}");
    }
    assert_eq!(Gguf::places(b"GGML and the rest of the file", &limits), Err(E::BadMagic));
    let most = |pairs, tensors| GgufLimits { max_metadata: pairs, max_tensors: tensors, ..limits };
    let (pairs, tensors) = (reference().pairs.len(), reference().tensors.len());
    assert_eq!(pairs + tensors, 19);
    assert_eq!(Gguf::places(&bytes, &most(pairs, tensors)), Ok(19));
    assert_eq!(Gguf::places(&bytes, &most(pairs - 1, tensors)), Err(E::TooManyMetadata));
    assert_eq!(Gguf::places(&bytes, &most(pairs, tensors - 1)), Err(E::TooManyTensors));
    // A file without a pair nor a tensor takes none.
    let mut bare = reference();
    (bare.pairs, bare.tensors) = (Vec::new(), Vec::new());
    assert_eq!(Gguf::places(&bare.directory(), &limits), Ok(0));
}

/// Two rows of two PTQ1_0 blocks: every weight is +1, 0 or -1 times the scale of its block.
fn ptq1_payload() -> Vec<u8> {
    let blocks = [(0x3800_u16, 255_u8), (0xc000, 128), (0x3c00, 0), (0x3400, 255)];
    let block = |&(scale, digits): &(u16, u8)| [&[digits; 26][..], &scale.to_le_bytes()].concat();
    blocks.iter().flat_map(block).collect()
}

/// The reference file with a PTQ1_0 tensor of two rows of 256 weights in the last place.
fn ternary() -> Fixture {
    let mut fixture = reference();
    fixture.tensors[2] = tensor("ternary.weight", &[256, 2], PTQ1_ID, ptq1_payload());
    fixture
}

#[test]
fn bdd_g11_ternary_tensor() {
    let (bytes, limits, mut index) = (ternary().build(), GgufLimits::default(), [0; 19]);
    let gguf = Gguf::parse(&bytes, &limits, &mut index).unwrap();
    let found = gguf.tensor("ternary.weight").unwrap();
    assert_eq!((found.kind(), found.dims(), found.byte_len()), (Ptq1, &[256, 2][..], 112));
    // Its 112 bytes are borrowed from the file, and seen as a ternary table.
    let payload = found.payload(Ptq1).unwrap();
    assert_eq!(payload, &ptq1_payload()[..]);
    assert_eq!(payload.as_ptr(), bytes[found.file_offset() as usize..].as_ptr());
    let table = found.ptq1_matrix().unwrap();
    assert_eq!((table.rows(), table.cols()), (2, 256));
    assert_eq!(table.packed_bytes().as_ptr(), payload.as_ptr());
    let mut row = [7.0_f32; 256];
    table.decode_row(0, &mut row).unwrap();
    assert!(row[..128].iter().all(|&w| w == 0.5) && row[128..].iter().all(|&w| w == 0.0));
    table.decode_row(1, &mut row).unwrap();
    assert!(row[..128].iter().all(|&w| w == -1.0) && row[128..].iter().all(|&w| w == 0.25));
    let mut y = [0.0_f32; 2];
    table.gemv_f32(&[1.0; 256], &mut y).unwrap();
    assert_eq!(y, [64.0, -96.0]);
    // One view a storage: a Q1_0 view of this tensor is refused, and a PTQ1_0 view of another.
    assert_eq!(found.q1_matrix().unwrap_err(), E::TypeMismatch);
    assert_eq!(found.payload(Q1), Err(E::TypeMismatch));
    assert_eq!(found.payload(F32), Err(E::TypeMismatch));
    for other in ["q1.weight", "norm.weight"] {
        assert_eq!(gguf.tensor(other).unwrap().ptq1_matrix().unwrap_err(), E::TypeMismatch);
    }
    // A row of the table is whole blocks of 128 weights, at every rank.
    for dims in [&[200, 2][..], &[127], &[129, 1], &[64, 4], &[1, 256]] {
        refuses(E::InvalidDimensions, |f| f.reshape(2, PTQ1_ID, dims));
    }
    // One row for rank 1, no table above rank 2, scales checked by the view.
    let mut shapes = reference();
    shapes.tensors = vec![
        tensor("row", &[128], PTQ1_ID, ptq1_payload()[..28].to_vec()),
        tensor("cube", &[128, 1, 2], PTQ1_ID, ptq1_payload()[..56].to_vec()),
        tensor("nan", &[128], PTQ1_ID, [&[0; 26][..], &[0x00, 0x7e]].concat()),
    ];
    let bytes = shapes.build();
    let gguf = Gguf::parse(&bytes, &limits, &mut index).unwrap();
    let row = gguf.tensor("row").unwrap().ptq1_matrix().unwrap();
    assert_eq!((row.rows(), row.cols()), (1, 128));
    let cube = gguf.tensor("cube").unwrap();
    assert_eq!((cube.dims(), cube.byte_len()), (&[128, 1, 2][..], 56));
    assert_eq!(cube.ptq1_matrix().unwrap_err(), E::InvalidRank);
    assert_eq!(
        gguf.tensor("nan").unwrap().ptq1_matrix().unwrap_err(),
        E::Payload(Error::InvalidScale)
    );
}

#[test]
fn bdd_g12_ternary_last_byte() {
    let (padded, limits, mut index) = (ternary().build(), GgufLimits::default(), [0; 19]);
    let required = Gguf::parse(&padded, &limits, &mut index).unwrap().required_len() as usize;
    // Given: a file that ends with the last byte of its PTQ1_0 tensor, with no padding after.
    let whole = &padded[..required];
    assert!(required < padded.len());
    let gguf = Gguf::parse(whole, &limits, &mut index).unwrap();
    let found = gguf.tensor("ternary.weight").unwrap();
    assert_eq!(found.file_offset() as usize + found.byte_len(), whole.len());
    let last = found.ptq1_matrix().unwrap().stripe(1, 1).unwrap();
    assert_eq!(last.packed_bytes().as_ptr_range().end, whole.as_ptr_range().end, "no copy");
    let mut row = [7.0_f32; 256];
    last.decode_row(0, &mut row).unwrap();
    assert_eq!((row[0], row[255]), (-1.0, 0.25));
    // Cut by one byte, the file is refused before any weight is read.
    let cut = &whole[..required - 1];
    assert_eq!(outcome(cut, &limits, &mut index), Err(E::DataOutOfBounds));
    let gguf = Gguf::parse_directory(cut, &limits, &mut index).unwrap();
    let found = gguf.tensor("ternary.weight").unwrap();
    assert_eq!(found.payload(Ptq1), Err(E::DataOutOfBounds));
    assert_eq!(found.ptq1_matrix().unwrap_err(), E::DataOutOfBounds);
}

#[test]
fn bdd_g13_sizes_beyond_address() {
    let limits = GgufLimits::default();
    let directory = |edit: &dyn Fn(&mut Fixture)| {
        let mut fixture = ternary();
        edit(&mut fixture);
        let bytes = fixture.directory();
        let offsets = |gguf: Gguf| gguf.tensors().map(|t| t.file_offset()).collect::<Vec<_>>();
        Gguf::parse_directory(&bytes, &limits, &mut [0; 64]).map(offsets)
    };
    assert_eq!(directory(&|_| ()), Ok(vec![736, 832, 864]));
    // Sizes: tables of 0.9 GB, 3.8 GB and 15 GB of PTQ1_0 before the last tensor.
    for rows in [1_u64 << 20, 1 << 22, 1 << 24] {
        let bytes = 4096 / 128 * 28 * rows;
        // A table longer than this machine addresses is refused; one that fits has the
        // exact positions after it, never the low bits of a larger number.
        let fits = usize::try_from(bytes).is_ok();
        let expected = match fits {
            true => Ok(vec![736, 736 + bytes, 736 + bytes + 32]),
            false => Err(E::SizeOverflow),
        };
        let found = directory(&|f| {
            f.tensors[0] =
                tensor("ternary.large", &[4096, rows], PTQ1_ID, vec![0; bytes as usize % 32]);
            f.tensors[1].offset = Some(bytes);
            f.tensors[2].offset = Some(bytes + 32);
        });
        assert_eq!(found, expected, "{rows} rows");
    }
    // Offsets: the right place plus 2^32, plus 2^63, or the largest number of the format.
    for beyond in [1_u64 << 32, 1 << 40, 1 << 63, u64::MAX - 128] {
        for tensor in [1, 2] {
            let right = [0, 96, 128][tensor];
            assert_eq!(
                directory(&|f| f.tensors[tensor].offset = Some(right + beyond)),
                Err(E::InvalidOffset)
            );
        }
    }
    // Sizes beyond the number of the format: upstream counts elements as int64.
    for dims in
        [&[128, 1 << 56][..], &[1 << 62, 2], &[1 << 32, 1 << 32], &[128, 1 << 20, 1 << 20, 65536]]
    {
        assert_eq!(directory(&|f| f.reshape(2, PTQ1_ID, dims)), Err(E::SizeOverflow), "{dims:?}");
    }
    for dims in [&[128, 1 << 63][..], &[u64::MAX, 1], &[128, 0]] {
        assert_eq!(
            directory(&|f| f.reshape(2, PTQ1_ID, dims)),
            Err(E::InvalidDimensions),
            "{dims:?}"
        );
    }
    // One row less than 2^56 stays in the format: accepted where its 28 bytes a row fit.
    let rows = (1_u64 << 56) - 1;
    let fits = usize::try_from(28 * rows + 864).is_ok();
    assert_eq!(directory(&|f| f.reshape(2, PTQ1_ID, &[128, rows])).is_ok(), fits);
    assert_eq!(
        directory(&|f| f.reshape(2, PTQ1_ID, &[128, rows])).err(),
        (!fits).then_some(E::SizeOverflow)
    );
    refuses(if fits { E::DataOutOfBounds } else { E::SizeOverflow }, |f| {
        f.reshape(2, PTQ1_ID, &[128, rows])
    });
}

/// A directory alone, whose data passes what 32 bits count, gives every position exactly, on a
/// machine of 32 bits too. No payload is built.
#[test]
fn a_directory_past_4_gib_gives_exact_positions() {
    // Three tables of 2 GiB each, each a length that 32 bits hold, then a small one.
    const FLOATS: u64 = 1 << 29;
    const LONG: u64 = 4 * FLOATS;
    let tables = [("first", FLOATS), ("second", FLOATS), ("third", FLOATS), ("last", 3)];
    let mut far = reference();
    far.tensors = (0_u64..)
        .zip(tables)
        .map(|(at, (name, floats))| {
            let mut table = tensor(name, &[floats], F32_ID, Vec::new());
            table.offset = Some(at * LONG);
            table
        })
        .collect();
    let bytes = far.directory();
    let start = (bytes.len() as u64).next_multiple_of(32);
    let (limits, mut index) = (GgufLimits::default(), [0; 64]);
    assert_eq!(outcome(&bytes, &limits, &mut index), Err(E::DataOutOfBounds));
    let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).unwrap();
    assert_eq!(gguf.data_offset(), start);
    assert_eq!(gguf.tensor_bytes(), 3 * LONG + 12);
    assert_eq!(gguf.required_len(), start + 3 * LONG + 12);
    let places: Vec<_> = gguf.tensors().map(|table| table.file_offset()).collect();
    assert_eq!(places, [start, start + LONG, start + 2 * LONG, start + 3 * LONG]);
    // Looked up by name too, and a payload that is not there is never another one.
    let last = gguf.tensor("last").unwrap();
    assert_eq!((last.file_offset(), last.byte_len()), (start + 3 * LONG, 12));
    assert_eq!(last.payload(F32), Err(E::DataOutOfBounds));
}
