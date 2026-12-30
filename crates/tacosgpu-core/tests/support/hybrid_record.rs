//! Reads a record of hybrid configuration, as scripts/hybrid_configuration.py
//! writes it from the start of a model file, with no code of the crate. A
//! record holds the keys and every tensor of a model, then what its
//! configuration must give. fixtures/hybrid/README.md describes the lines.
//!
//! From a record this file builds the directory that it describes, without
//! any payload, rebuilds it with other blocks, and writes the lines of a
//! configuration as the record holds them.
#[path = "qwen3_directory.rs"]
#[allow(dead_code)]
pub mod directory;
#[path = "operator_fixture.rs"]
#[allow(dead_code)]
pub mod words;

use directory::{
    f32_value, integers, text, texts, u32_value, value, Directory, Tensor, F32_ID, PTQ1_ID,
};
use tacosgpu_core::{
    fold_f32, BlockKind, Gguf, GgufError, GgufLimits, HybridConfiguration, ModelConfiguration,
    ModelRefusal,
};

/// The two small models: `a` keeps its own output table, `b` ties it.
pub const A: &str = include_str!("../../../../fixtures/hybrid/configuration_a.tsv");
pub const B: &str = include_str!("../../../../fixtures/hybrid/configuration_b.tsv");
/// The four pinned files, from their own directories.
pub const PINNED: [(&str, &str); 4] = [
    ("2b", include_str!("../../../../fixtures/hybrid/configuration_2b.tsv")),
    ("4b", include_str!("../../../../fixtures/hybrid/configuration_4b.tsv")),
    ("9b", include_str!("../../../../fixtures/hybrid/configuration_9b.tsv")),
    ("27b", include_str!("../../../../fixtures/hybrid/configuration_27b.tsv")),
];
pub const NAMES: &str = "prism.hadamard.weight_names";
pub const WIDTHS: &str = "prism.hadamard.sign_widths";
pub const VALUES: &str = "prism.hadamard.sign_values";

/// The lines of one kind, each as its fields after the kind.
pub fn fields<'a>(record: &'a str, kind: &str) -> Vec<Vec<&'a str>> {
    record
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|fields| fields[0] == kind)
        .map(|fields| fields[1..].to_vec())
        .collect()
}

/// What a configuration must give: every line that the record was not given.
pub fn expected(record: &str) -> Vec<&str> {
    let given = |line: &&str| {
        ["#", "file\t", "key\t", "tensor\t"].iter().any(|start| line.starts_with(start))
    };
    record.lines().filter(|line| !given(line)).collect()
}

/// The value of a key of a record, as the record writes it.
pub fn stored<'a>(record: &'a str, key: &str) -> &'a str {
    let found = fields(record, "key").into_iter().find(|fields| fields[0] == key);
    found.unwrap_or_else(|| panic!("no key {key}"))[2]
}

/// The whole numbers of a list of a record.
pub fn numbers(record: &str, key: &str) -> Vec<i32> {
    stored(record, key).split(',').map(|number| number.parse().unwrap()).collect()
}

/// The signs of a record: `count:bits` in hexadecimal, a set bit for -1, the
/// last sign in the lowest bit.
pub fn signs(record: &str) -> Vec<i32> {
    let (count, digits) = stored(record, VALUES).split_once(':').unwrap();
    let bits: Vec<i32> = digits
        .chars()
        .flat_map(|digit| {
            let digit = digit.to_digit(16).unwrap();
            (0..4).rev().map(move |bit| if digit >> bit & 1 == 1 { -1 } else { 1 })
        })
        .collect();
    bits[bits.len() - count.parse::<usize>().unwrap()..].to_vec()
}

/// A truth value, as a file stores it.
pub fn truth(value_of: bool) -> Vec<u8> {
    value(7, &[u8::from(value_of)])
}

/// The directory that the keys and the tensors of a record describe: no payload.
pub fn directory(record: &str) -> Directory {
    let mut pairs = Vec::new();
    for key in fields(record, "key") {
        let stored = match key[1] {
            "UINT32" => u32_value(key[2].parse().unwrap()),
            "FLOAT32" => f32_value(u32::from_str_radix(key[2], 16).unwrap()),
            "STRING" => text(key[2]),
            "BOOL" => truth(key[2] == "true"),
            "COUNT" => texts(&vec![""; key[2].parse().unwrap()]),
            "STRINGS" => texts(&key[2].split(',').collect::<Vec<_>>()),
            "INT32S" => integers(&numbers(record, key[0])),
            "SIGNS" => integers(&signs(record)),
            other => panic!("{other}"),
        };
        pairs.push((key[0].to_string(), stored));
    }
    let tensors = fields(record, "tensor").into_iter().map(|sort| {
        let kind = match sort[1] {
            "PTQ1_0" => PTQ1_ID,
            "F32" => F32_ID,
            other => panic!("{other}"),
        };
        let dims = sort[2].split('x').map(|dim| dim.parse().unwrap()).collect();
        Tensor { name: sort[0].into(), kind, dims }
    });
    Directory { pairs, tensors: tensors.collect() }
}

/// The directory of a record with other blocks: `kinds` gives each block the
/// tensors of the first recurrent block of the record (`R`) or of its first
/// attention block (`A`). The count of blocks and the list of the rotated
/// tables follow; the interval is left to the caller.
pub fn rebuilt(record: &str, kinds: &str) -> Directory {
    let mut directory = directory(record);
    let recorded = fields(record, "kinds")[0][1];
    let of_block = |block: usize| {
        let start = format!("blk.{block}.");
        let inside = directory.tensors.iter().filter(move |tensor| tensor.name.starts_with(&start));
        inside.map(move |tensor| (tensor.name[format!("blk.{block}.").len()..].to_string(), tensor))
    };
    let mut tensors: Vec<Tensor> = directory
        .tensors
        .iter()
        .filter(|tensor| !tensor.name.starts_with("blk."))
        .cloned()
        .collect();
    for (block, kind) in kinds.chars().enumerate() {
        let model = recorded.find(kind).expect("the record has a block of each kind");
        tensors.extend(of_block(model).map(|(name, tensor)| Tensor {
            name: format!("blk.{block}.{name}"),
            ..tensor.clone()
        }));
    }
    let rotated: Vec<&str> = tensors
        .iter()
        .filter(|tensor| tensor.kind == PTQ1_ID && tensor.name != "token_embd.weight")
        .map(|tensor| tensor.name.as_str())
        .collect();
    directory.set(NAMES, texts(&rotated));
    directory.set("qwen35.block_count", u32_value(kinds.len() as u32));
    directory.tensors = tensors;
    directory
}

/// Whether this machine can address the whole file of a record. Its length
/// is the second field of its `file` line.
pub fn addressable(record: &str) -> bool {
    let bytes: u64 = fields(record, "file")[0][1].parse().unwrap();
    usize::try_from(bytes).is_ok()
}

/// Why the reader of directories gives nothing for a directory, if it gives nothing.
pub fn unreadable(directory: &Directory) -> Option<GgufError> {
    let bytes = directory.bytes();
    let mut index = vec![0; directory.pairs.len() + directory.tensors.len()];
    Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index).err()
}

/// Reads the configuration of a directory and gives what `with` makes of it.
pub fn read<R>(
    directory: &Directory,
    with: impl FnOnce(Result<HybridConfiguration<'_>, ModelRefusal>) -> R,
) -> R {
    let (bytes, limits) = (directory.bytes(), GgufLimits::default());
    let required = match Gguf::parse_directory(&bytes, &limits, &mut []) {
        Err(GgufError::IndexTooSmall { required }) => required,
        other => panic!("a directory needs an index: {:?}", other.err()),
    };
    let mut index = vec![0; required];
    let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).expect("a directory");
    with(HybridConfiguration::read(&gguf))
}

/// Why the reader of the dense models gives nothing for a directory.
pub fn as_dense(directory: &Directory) -> Option<ModelRefusal> {
    let (bytes, limits) = (directory.bytes(), GgufLimits::default());
    let mut index = vec![0; directory.pairs.len() + directory.tensors.len()];
    let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).expect("a directory");
    ModelConfiguration::read(&gguf).err()
}

/// Why a directory gives no configuration, if it gives none.
pub fn refusal(directory: &Directory) -> Option<ModelRefusal> {
    read(directory, |configuration| configuration.err())
}

/// The signs of one width, as the values that a row of ones becomes.
pub fn sign_row(configuration: &HybridConfiguration<'_>, width: usize) -> Option<Vec<f32>> {
    let signs = configuration.rotation().signs(width)?;
    let mut ones = vec![1.0_f32; width];
    fold_f32(&mut ones, Some(signs), 1).unwrap();
    Some(ones)
}

/// The kind of each block, as a record writes it; no block follows the last one.
pub fn kinds(configuration: &HybridConfiguration<'_>) -> String {
    let blocks = configuration.shape().blocks();
    assert_eq!(configuration.block_kind(blocks), None);
    (0..blocks)
        .map(|block| match configuration.block_kind(block) {
            Some(BlockKind::Recurrent) => 'R',
            Some(BlockKind::Attention) => 'A',
            None => '?',
        })
        .collect()
}

/// A length as a record writes it. One that no row of this machine can hold
/// must be refused as such: the number of the record is then given back.
fn length(found: Result<usize, ModelRefusal>, recorded: &str) -> String {
    let wanted: u64 = recorded.split_once('=').unwrap().1.parse().unwrap();
    match found {
        Ok(len) => len.to_string(),
        Err(ModelRefusal::SizeOverflow) if wanted > isize::MAX as u64 / 4 => wanted.to_string(),
        Err(refusal) => refusal.to_string(),
    }
}

/// The lines of a configuration, as a record holds them, for the positions
/// and the contexts of the record. `tensors` is how many tensors the
/// directory holds.
pub fn computed(c: &HybridConfiguration<'_>, tensors: usize, record: &str) -> Vec<String> {
    let (shape, attention, recurrent) = (c.shape(), c.attention(), c.recurrent());
    let (positions, rotation) = (c.positions(), c.rotation());
    let sections = positions.sections().map(|section| section.to_string()).join(",");
    let mut lines = vec![
        format!(
            "figures\tblocks={}\tembedding={}\tfeed_forward={}\tvocabulary={}\ttrained_context={}",
            shape.blocks(),
            shape.embedding(),
            shape.feed_forward(),
            shape.vocabulary(),
            shape.trained_context()
        ),
        format!("epsilon\t{:08x}", c.rms_epsilon().to_bits()),
        format!(
            "attention\theads={}\tkv_heads={}\thead={}\tqueries={}\tkeys={}\tmixed={}",
            attention.heads(),
            attention.kv_heads(),
            attention.head(),
            c.query_rows(),
            attention.key_len(),
            attention.query_len()
        ),
        format!(
            "recurrent\tkernel={}\tstate={}\tkey_heads={}\tvalue_heads={}\tprojected={}\tinner={}",
            recurrent.kernel(),
            recurrent.state(),
            recurrent.key_heads(),
            recurrent.value_heads(),
            recurrent.projected_len(),
            recurrent.inner_len()
        ),
        format!("kinds\tinterval={}\t{}", shape.interval(), kinds(c)),
        format!(
            "positions\trotary={}\tfreq_base={:08x}\tsections={sections}\tmoving={}",
            positions.rotary(),
            positions.freq_base().to_bits(),
            (0..positions.rotary() / 2).filter(|&pair| positions.turns(pair)).count()
        ),
    ];
    for line in fields(record, "table") {
        let mut table = vec![0.0; positions.rotary()];
        positions.write_table(line[0].parse().unwrap(), &mut table).unwrap();
        lines.push(format!("table\t{}\tfnv:{:016x}", line[0], words::fingerprint(&table)));
    }
    lines.push(format!(
        "rotation\tversion={}\ttied={}\tblock={}\tgrouped={}\tfolded={}\tinverse=1",
        rotation.version(),
        rotation.tied_output(),
        rotation.block(),
        rotation.grouped(),
        rotation.folded()
    ));
    let roles = [
        ("embedding", shape.embedding()),
        ("mixed", attention.query_len()),
        ("inner", recurrent.inner_len()),
        ("feed_forward", shape.feed_forward()),
    ];
    for (role, width) in roles {
        let row = sign_row(c, width).unwrap_or_else(|| panic!("no signs of width {width}"));
        lines.push(format!("signs\t{role}\twidth={width}\tfnv:{:016x}", words::fingerprint(&row)));
    }
    lines.push(format!("output\t{}", c.output_table()));
    for line in fields(record, "lengths") {
        let context = line[0].split_once('=').unwrap().1.parse().unwrap();
        lines.push(format!(
            "lengths\tcontext={context}\tsession={}\tworking={}",
            length(c.session_len(context), line[1]),
            length(c.working_len(context), line[2])
        ));
    }
    lines.push(format!("census\ttensors={tensors}"));
    lines
}

/// Compare with the record; the first difference is named.
pub fn compare(lines: &[String], record: &str) -> Result<(), String> {
    let wanted = expected(record);
    if wanted.len() != lines.len() {
        return Err(format!("{} lines computed, {} recorded", lines.len(), wanted.len()));
    }
    match wanted.iter().zip(lines).find(|(wanted, computed)| *wanted != computed) {
        Some((wanted, computed)) => Err(format!("recorded `{wanted}`, computed `{computed}`")),
        None => Ok(()),
    }
}
