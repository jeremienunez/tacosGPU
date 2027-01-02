//! Scenarios V01 to V03 of features/weights.feature: the weights of a model
//! file as the views that the operators read, and every refusal.
//!
//! The file of the small model is built in memory: its directory from the
//! record of its configuration, then the payload of each tensor, drawn from
//! the seed that fixtures/weights/small_weights.tsv states.
//! scripts/model_weights.py writes that record with no code of the crate: it
//! builds the same file, reads it back and decodes every weight.
#[path = "support/weights_record.rs"]
mod support;

use std::collections::BTreeSet;
use support::record::directory::{Tensor, F32_ID};
use support::words::{assert_expected, row};
use support::{block_views, decoded, digest, fields, line, recorded, views, written};
use support::{ModelFile, View};
use tacosgpu_core::ModelRefusal as R;
use tacosgpu_core::{
    embedding_f32, rms_norm_f32, Error, Gguf, GgufError, GgufLimits, ModelConfiguration,
    ModelWeights,
};

/// Room for the 15 pairs and the 24 tensors of the small model, and for a few more.
const INDEX: usize = 64;
const EPSILON: &str = "qwen3.attention.layer_norm_rms_epsilon";
/// A value that no gain of these tests is: a row still full of it was not written.
const UNWRITTEN: f32 = -7.5;
/// Half-floats that are no number: both infinities and two NaN.
const NO_SCALE: [u16; 4] = [0x7c00, 0xfc00, 0x7e00, 0xffff];
/// Floats that are no number: both infinities and two NaN.
const NO_GAIN: [u32; 4] = [0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0x7f80_0001];

/// The lines of the views of a file, or why it gives no weight. The directory
/// reader is used: it accepts bytes that end before a payload.
fn view_lines(bytes: &[u8]) -> Result<Vec<String>, R> {
    let mut index = [0_usize; INDEX];
    let gguf = Gguf::parse_directory(bytes, &GgufLimits::default(), &mut index).expect("directory");
    let weights = ModelWeights::read(&gguf)?;
    Ok(views(&weights).iter().map(|(name, view)| line(name, view)).collect())
}

fn refusal(bytes: &[u8]) -> Option<R> {
    view_lines(bytes).err()
}

/// The block of a tensor, when it is in one, and its name after the block.
fn named(name: &'static str) -> (Option<usize>, &'static str) {
    match name.strip_prefix("blk.").and_then(|rest| rest.split_once('.')) {
        Some((block, tensor)) => (Some(block.parse().unwrap()), tensor),
        None => (None, name),
    }
}

/// The names of the lines of one kind, in the order of the record.
fn names(kind: &str) -> Vec<&'static str> {
    fields(kind).iter().map(|line| line[0]).collect()
}

/// The file without the last byte of its last payload.
fn cut(file: &ModelFile) -> Vec<u8> {
    let last = file.directory.tensors.last().expect("a tensor").name.clone();
    let mut bytes = file.bytes();
    bytes.truncate(file.end(&last) - 1);
    bytes
}

#[test]
fn bdd_v01_small_model_views() {
    // Étant donné le fichier d'un petit modèle Qwen3 dense, octet pour octet celui que le script Python a écrit
    let small = ModelFile::small();
    let file = small.bytes();
    let stated = format!("file\tbytes={}\tfnv:{:016x}", file.len(), digest(&file));
    assert_eq!(recorded(&["file"]), [stated]);

    // Quand je lis ses poids
    let limits = GgufLimits::default();
    let mut index = [0_usize; INDEX];
    let gguf = Gguf::parse(&file, &limits, &mut index).expect("the whole file");
    let read = ModelWeights::read(&gguf).expect("the weights of a dense Qwen3");

    // Alors chaque table et chaque gain a les tailles et l'empreinte que le script Python a relevées
    let all = views(&read);
    let lines: Vec<String> = all.iter().map(|(name, view)| line(name, view)).collect();
    assert_eq!(lines, recorded(&["table", "gains"]));
    let (mut tables, mut gains, mut bytes, mut blocks) = (0, 0, 0, 0);
    for (_, view) in &all {
        match view {
            View::Table(table) => {
                tables += 1;
                blocks += table.rows() * table.cols() / 128;
                bytes += table.rows() * table.cols() / 128 * 18;
            }
            View::Gains(values) => {
                gains += 1;
                bytes += values.len() * 4;
            }
        }
    }
    assert_eq!((tables, gains, bytes, blocks), (15, 9, 190_644, 10_250));
    let census = format!("census\ttables={tables}\tgains={gains}\tbytes={bytes}\tblocks={blocks}");
    assert_eq!(recorded(&["census"]), [census]);
    assert_eq!((bytes as u64, lines.len()), (gguf.tensor_bytes(), gguf.tensor_len()));

    // Et aucun tenseur n'a les valeurs d'un autre
    let prints: BTreeSet<&str> =
        lines.iter().map(|line| line.rsplit('\t').next().unwrap()).collect();
    assert_eq!(prints.len(), 24);

    // Et les blocs 0 et 1 sont donnés, pas le bloc 2 ni le plus grand numéro
    assert!(read.block(0).is_some() && read.block(1).is_some());
    assert!(read.block(2).is_none() && read.block(usize::MAX).is_none());

    // Et la configuration gardée est celle que le répertoire donne seul
    let alone = small.directory.bytes();
    let mut other = [0_usize; INDEX];
    let dry = Gguf::parse_directory(&alone, &limits, &mut other).expect("directory alone");
    assert!(alone.len() as u64 <= dry.data_offset());
    assert_eq!(ModelConfiguration::read(&dry), Ok(read.configuration()));
    assert_eq!(ModelConfiguration::read(&gguf), Ok(read.configuration()));

    // Et un bloc reste lisible une fois le répertoire et son index disparus
    let (tokens, output_gains, block) = {
        let mut index = vec![0_usize; INDEX];
        let gguf = Gguf::parse(&file, &limits, &mut index).expect("the whole file");
        let weights = ModelWeights::read(&gguf).expect("the weights of a dense Qwen3");
        (weights.tokens(), weights.output_gains(), weights.block(1).expect("block 1"))
    };
    let mut kept = vec![
        line("token_embd.weight", &View::Table(tokens)),
        line("output_norm.weight", &View::Gains(output_gains)),
    ];
    kept.extend(block_views(&block).map(|(name, view)| line(&format!("blk.1.{name}"), &view)));
    assert_eq!(kept, [&lines[..2], &lines[13..]].concat());

    // Et les mêmes vues sont lues quand le fichier range ses tenseurs dans un autre ordre
    let reversed = small.reversed().bytes();
    assert_ne!(reversed, file);
    assert_eq!(view_lines(&reversed).as_ref(), Ok(&lines));
    assert_eq!(view_lines(&file), Ok(lines));
}

#[test]
fn bdd_v02_views_in_operators() {
    // Étant donné les poids du petit modèle
    let file = ModelFile::small().bytes();
    let mut index = [0_usize; INDEX];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut index).expect("the whole file");
    let read = ModelWeights::read(&gguf).expect("the weights of a dense Qwen3");
    let configuration = read.configuration();
    let all = views(&read);

    // Quand je cherche quatre tokens dans la table des tokens
    let lookups = fields("lookup");
    assert_eq!(lookups.len(), 1);
    let [name, tokens, looked] = lookups[0][..] else { panic!("{lookups:?}") };
    assert_eq!((name, tokens), ("token_embd.weight", "4,0,2,2"));
    let tokens: Vec<u32> = tokens.split(',').map(|token| token.parse().unwrap()).collect();
    let table = read.tokens();
    let mut rows = vec![f32::NAN; tokens.len() * table.cols()];
    embedding_f32(&table, &tokens, &mut rows).unwrap();

    // Et que je normalise une rangée avec chacun des neuf gains, écrit dans une rangée
    let mut results = Vec::new();
    for norm in fields("norm") {
        let [name, drawn, expected] = norm[..] else { panic!("{norm:?}") };
        let Some((_, View::Gains(gains))) = all.iter().find(|(found, _)| found == name) else {
            panic!("{name}: no gains");
        };
        let (mut values, gain) = (row(drawn), written(gains));
        rms_norm_f32(&mut values, &gain, configuration.rms_epsilon()).unwrap();
        results.push((name, gain.len(), values, expected));
    }

    // Alors chaque résultat est mot pour mot celui du script Python
    assert_expected("lookup", &rows, looked);
    for (name, _, values, expected) in &results {
        assert_expected(name, values, expected);
    }
    let normalized: Vec<&str> = results.iter().map(|result| result.0).collect();
    assert_eq!(normalized, names("gains"));
    assert_eq!(normalized.len(), 9);

    // Et chaque gain normalise autant de valeurs qu'un bloc lui en donne
    let (attention, wide) = (configuration.attention(), configuration.shape().embedding);
    for (name, gains, values, _) in &results {
        let wanted = match named(name).1 {
            "attn_q_norm.weight" => (attention.head(), attention.query_len()),
            "attn_k_norm.weight" => (attention.head(), attention.key_len()),
            _ => (wide, wide),
        };
        assert_eq!((*gains, values.len()), wanted, "{name}");
    }
    assert_eq!(
        (attention.head(), attention.query_len(), attention.key_len(), wide),
        (64, 384, 128, 256)
    );
}

#[test]
fn bdd_v03_weights_refused() {
    // Étant donné le fichier du petit modèle, altéré dans ses poids
    let small = ModelFile::small();
    let whole = small.bytes();
    let all = names("payload");
    let (tables, gains) = (names("table"), names("gains"));
    assert_eq!((all.len(), tables.len(), gains.len()), (24, 15, 9));
    let (first, last) = (all[0], all[23]);
    assert_eq!((first, last), ("token_embd.weight", "blk.1.ffn_down.weight"));
    let truncated = |name| {
        let (block, tensor) = named(name);
        Some(R::TensorTruncated { block, tensor })
    };
    let not_finite = |name| {
        let (block, tensor) = named(name);
        Some(R::TensorNotFinite { block, tensor })
    };
    let limits = GgufLimits::default();

    // Quand je lis ses poids
    let lines = view_lines(&whole).expect("the weights of a dense Qwen3");

    // Alors un refus de la configuration passe avant tout
    // The first table holds a scale that is no number, and the last payload is cut.
    let mut faulty = small.clone();
    faulty.payload(first)[..2].copy_from_slice(&NO_SCALE[0].to_le_bytes());
    let mut keyless = faulty.clone();
    keyless.directory.remove(EPSILON);
    assert_eq!(refusal(&cut(&keyless)), Some(R::MissingKey(EPSILON)));
    let mut short = faulty.clone();
    short.payloads.remove(short.place("blk.1.ffn_up.weight"));
    short.directory.remove_tensor("blk.1.ffn_up.weight");
    let absent = R::TensorMismatch { block: Some(1), tensor: "ffn_up.weight" };
    assert_eq!(refusal(&cut(&short)), Some(absent));
    let mut more = faulty.clone();
    let bias = Tensor { name: "blk.0.attn_q.bias".into(), kind: F32_ID, dims: vec![384] };
    more.directory.tensors.push(bias);
    more.payloads.push(vec![0; 384 * 4]);
    assert_eq!(refusal(&cut(&more)), Some(R::UnknownTensor { tensor: 24 }));

    // Et chaque tenseur coupé d'un octet est refusé et nommé avec son bloc
    let mut problems = Vec::new();
    for &name in &all {
        let bytes = &whole[..small.end(name) - 1];
        let mut index = [0_usize; INDEX];
        if Gguf::parse(bytes, &limits, &mut index).err() != Some(GgufError::DataOutOfBounds) {
            problems.push(format!("{name} cut: accepted by the full reader"));
        }
        let got = refusal(bytes);
        if got != truncated(name) {
            problems.push(format!("{name} cut: {got:?}"));
        }
    }

    // Et un tenseur qui finit exactement avec les octets donnés est entier
    for pair in all.windows(2) {
        let got = refusal(&whole[..small.end(pair[0])]);
        if got != truncated(pair[1]) {
            problems.push(format!("bytes that end with {}: {got:?}", pair[0]));
        }
    }
    // In the opposite order the table of tokens is last, and 12 bytes of padding follow it.
    let reversed = small.reversed();
    let turned = reversed.bytes();
    let exact = &turned[..reversed.end(first)];
    assert_eq!(turned.len() - exact.len(), 12);
    assert_eq!(view_lines(exact).as_ref(), Ok(&lines));
    assert_eq!(refusal(&exact[..exact.len() - 1]), truncated(first));

    // Et de plusieurs tenseurs coupés, le premier dans l'ordre de la table est nommé, pas le premier du fichier
    for &name in &all {
        let got = refusal(&turned[..reversed.end(name) - 1]);
        if got != truncated(first) {
            problems.push(format!("opposite order, {name} cut: {got:?}"));
        }
    }

    // Et chaque table dont une échelle est infinie ou n'est pas un nombre est refusée et nommée
    // The scale is in front of each block of 18 bytes: the last block, then the first.
    for &name in &tables {
        let len = small.payloads[small.place(name)].len();
        for (at, pattern) in [len - 18, 0].into_iter().flat_map(|at| NO_SCALE.map(|p| (at, p))) {
            let mut file = small.clone();
            file.payload(name)[at..at + 2].copy_from_slice(&pattern.to_le_bytes());
            let got = refusal(&file.bytes());
            if got != not_finite(name) {
                problems.push(format!("{name}, scale {pattern:04x} at {at}: {got:?}"));
            }
        }
    }

    // Et chaque gain infini ou qui n'est pas un nombre est refusé et nommé
    for &name in &gains {
        let len = small.payloads[small.place(name)].len();
        for (at, pattern) in [len - 4, 0].into_iter().flat_map(|at| NO_GAIN.map(|p| (at, p))) {
            let mut file = small.clone();
            file.payload(name)[at..at + 4].copy_from_slice(&pattern.to_le_bytes());
            let got = refusal(&file.bytes());
            if got != not_finite(name) {
                problems.push(format!("{name}, gain {pattern:08x} at {at}: {got:?}"));
            }
        }
    }
    assert_eq!(problems, Vec::<String>::new());
    // The full reader accepts such a file: the refusal is the one of the weights.
    let mut file = small.clone();
    file.payload(last)[..2].copy_from_slice(&NO_SCALE[2].to_le_bytes());
    let bytes = file.bytes();
    let mut index = [0_usize; INDEX];
    let gguf = Gguf::parse(&bytes, &limits, &mut index).expect("the whole file");
    assert_eq!(ModelWeights::read(&gguf).err(), not_finite(last));
    assert!(ModelConfiguration::read(&gguf).is_ok());

    // Et de deux tenseurs fautifs, le premier dans l'ordre de la table est nommé
    for (early, late) in [
        ("blk.0.attn_k_norm.weight", last),
        ("blk.0.attn_norm.weight", "blk.0.attn_q.weight"),
        ("blk.0.attn_v.weight", "blk.0.attn_q_norm.weight"),
    ] {
        let mut two = small.clone();
        for name in [early, late] {
            let len = two.payloads[two.place(name)].len();
            if gains.contains(&name) {
                two.payload(name)[len - 4..].copy_from_slice(&NO_GAIN[0].to_le_bytes());
            } else {
                two.payload(name)[len - 18..len - 16].copy_from_slice(&NO_SCALE[2].to_le_bytes());
            }
        }
        assert_eq!(refusal(&two.bytes()), not_finite(early), "{early} and {late}");
        assert_eq!(refusal(&two.reversed().bytes()), not_finite(early), "{early} and {late}");
    }

    // Et un fichier coupé est refusé avant qu'une valeur soit lue
    assert_eq!(refusal(&faulty.bytes()), not_finite(first));
    assert_eq!(refusal(&cut(&faulty)), truncated(last));
    // In the opposite order the faulty table of tokens is the one that is cut.
    let mut other = small.clone();
    other.payload("blk.0.attn_norm.weight")[..4].copy_from_slice(&NO_GAIN[2].to_le_bytes());
    assert_eq!(refusal(&other.reversed().bytes()), not_finite("blk.0.attn_norm.weight"));
    assert_eq!(refusal(&cut(&other.reversed())), truncated(first));

    // Et les plus grandes et les plus petites valeurs finies sont acceptées et rendues
    let scales: [(u16, f32); 7] = [
        (0x7bff, 65_504.0),
        (0xfbff, -65_504.0),
        (0x0000, 0.0),
        (0x8000, -0.0),
        (0x0001, 1.0 / 16_777_216.0),
        (0x03ff, 1_023.0 / 16_777_216.0),
        (0x0400, 1.0 / 16_384.0),
    ];
    for (pattern, scale) in scales {
        let mut file = small.clone();
        let len = file.payloads[file.place(last)].len();
        file.payload(last)[len - 18..len - 16].copy_from_slice(&pattern.to_le_bytes());
        let signs = file.payloads[file.place(last)][len - 16..].to_vec();
        let bytes = file.bytes();
        let mut index = [0_usize; INDEX];
        let gguf = Gguf::parse(&bytes, &limits, &mut index).expect("the whole file");
        let read =
            ModelWeights::read(&gguf).unwrap_or_else(|error| panic!("{pattern:04x}: {error}"));
        let weights = decoded(&read.block(1).expect("block 1").down());
        let wanted: Vec<u32> = (0..128)
            .map(|bit| if signs[bit / 8] >> (bit % 8) & 1 == 1 { scale } else { -scale })
            .map(f32::to_bits)
            .collect();
        let found: Vec<u32> = weights[weights.len() - 128..].iter().map(|w| w.to_bits()).collect();
        assert_eq!(found, wanted, "{pattern:04x}");
        assert!(wanted.contains(&scale.to_bits()) && wanted.contains(&(-scale).to_bits()));
    }
    for gain in [f32::MAX, f32::MIN, f32::MIN_POSITIVE, f32::from_bits(1), 0.0, -0.0] {
        let mut file = small.clone();
        let len = file.payloads[file.place("output_norm.weight")].len();
        file.payload("output_norm.weight")[len - 4..].copy_from_slice(&gain.to_le_bytes());
        let bytes = file.bytes();
        let mut index = [0_usize; INDEX];
        let gguf = Gguf::parse(&bytes, &limits, &mut index).expect("the whole file");
        let read = ModelWeights::read(&gguf).unwrap_or_else(|error| panic!("{gain:e}: {error}"));
        let row = written(&read.output_gains());
        assert_eq!(row.last().map(|value| value.to_bits()), Some(gain.to_bits()), "{gain:e}");
    }

    // Et un gain écrit dans une rangée d'une autre longueur est refusé, la rangée intacte
    let mut index = [0_usize; INDEX];
    let gguf = Gguf::parse(&whole, &limits, &mut index).expect("the whole file");
    let read = ModelWeights::read(&gguf).expect("the weights of a dense Qwen3");
    let block = read.block(1).expect("block 1");
    for (view, len) in [(read.output_gains(), 256), (block.key_gains(), 64)] {
        assert_eq!((view.len(), view.is_empty()), (len, false));
        for other in [0, len - 1, len + 1] {
            let mut row = vec![UNWRITTEN; other];
            assert_eq!(view.write(&mut row), Err(Error::InvalidLength), "{len} into {other}");
            assert!(row.iter().all(|value| value.to_bits() == UNWRITTEN.to_bits()));
        }
        let mut row = vec![UNWRITTEN; len];
        assert_eq!(view.write(&mut row), Ok(()));
        assert!(row.iter().all(|value| value.is_finite() && *value != UNWRITTEN));
    }
}
