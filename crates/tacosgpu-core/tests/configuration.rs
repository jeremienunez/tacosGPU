//! Scenarios R01 to R04 of features/configuration.feature: the configuration
//! that a model file fixes, and every refusal.
//!
//! The directories are built in memory from two records, without any tensor
//! payload: a small model with four different sizes, and the pinned model.
//! scripts/model_configuration.py writes each record from a manifest, with no
//! code of the crate: the keys, the sorts of tensors, then what the
//! configuration must give.
#[path = "support/configuration_record.rs"]
mod record;

use record::directory::{
    f32_value, integers, text, texts, u32_value, value, Directory, Tensor, F16_ID, F32_ID, Q1_ID,
};
use record::{compare, computed, expected, fields, PINNED, SMALL};
use tacosgpu_core::ModelRefusal as R;
use tacosgpu_core::{
    rms_norm_f32, Error, Gguf, GgufError, GgufLimits, GroupedAttention, ModelConfiguration,
    ModelShape, RotaryPositions, RotaryScaling,
};

const ARCHITECTURE: &str = "general.architecture";
const TOKENS: &str = "tokenizer.ggml.tokens";
const KV_HEADS: &str = "qwen3.attention.head_count_kv";
const KEY_LENGTH: &str = "qwen3.attention.key_length";
const VALUE_LENGTH: &str = "qwen3.attention.value_length";
const FEED_FORWARD: &str = "qwen3.feed_forward_length";
const HEADS: &str = "qwen3.attention.head_count";
const EPSILON: &str = "qwen3.attention.layer_norm_rms_epsilon";
const FREQ_BASE: &str = "qwen3.rope.freq_base";
const SCALING: &str = "qwen3.rope.scaling.type";
const FACTOR: &str = "qwen3.rope.scaling.factor";
const ORIGINAL_CONTEXT: &str = "qwen3.rope.scaling.original_context_length";
/// The keys that are whole numbers, in the order in which they are read, the
/// list of tokens between them at its place.
const COUNTS: [&str; 9] = [
    "qwen3.block_count",
    "qwen3.embedding_length",
    KV_HEADS,
    KEY_LENGTH,
    VALUE_LENGTH,
    "qwen3.context_length",
    FEED_FORWARD,
    HEADS,
    ORIGINAL_CONTEXT,
];
const FLOATS: [&str; 3] = [EPSILON, FREQ_BASE, FACTOR];
/// Every key that is read after the architecture, in the order of the refusals.
const ORDER: [&str; 14] = [
    COUNTS[0],
    COUNTS[1],
    KV_HEADS,
    KEY_LENGTH,
    VALUE_LENGTH,
    TOKENS,
    COUNTS[5],
    FEED_FORWARD,
    HEADS,
    EPSILON,
    FREQ_BASE,
    SCALING,
    FACTOR,
    ORIGINAL_CONTEXT,
];

/// Parse the directory alone, then hand it to `read`.
fn with_gguf<T>(directory: &Directory, read: impl FnOnce(&Gguf) -> T) -> T {
    let bytes = directory.bytes();
    let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
    let gguf = Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index);
    read(&gguf.expect("the reader accepts the directory"))
}

fn read(directory: &Directory) -> Result<ModelConfiguration, R> {
    with_gguf(directory, ModelConfiguration::read)
}

/// The small model, altered.
fn altered(edit: impl FnOnce(&mut Directory)) -> Directory {
    let mut directory = record::directory(SMALL);
    edit(&mut directory);
    directory
}

/// One alteration of the small model gives this refusal, and no configuration.
#[track_caller]
fn refused(expected: R, edit: impl FnOnce(&mut Directory)) {
    assert_eq!(read(&altered(edit)), Err(expected));
}

/// One alteration of the small model changes nothing of its configuration.
#[track_caller]
fn unchanged(edit: impl FnOnce(&mut Directory)) {
    assert_eq!(read(&altered(edit)), read(&record::directory(SMALL)));
}

/// The small model with other sizes: the keys, and every dimension of every
/// tensor that holds one of the sizes.
fn resized(keys: &[(&str, u32)], sizes: &[(u64, u64)]) -> Directory {
    altered(|d| {
        for &(key, value) in keys {
            d.set(key, u32_value(value));
        }
        for dim in d.tensors.iter_mut().flat_map(|tensor| tensor.dims.iter_mut()) {
            if let Some(&(_, to)) = sizes.iter().find(|(from, _)| from == dim) {
                *dim = to;
            }
        }
    })
}

fn tensor(name: &str, kind: u32, dims: &[u64]) -> Tensor {
    Tensor { name: name.into(), kind, dims: dims.to_vec() }
}

fn mismatch(block: Option<usize>, tensor: &'static str) -> R {
    R::TensorMismatch { block, tensor }
}

/// The name of a sort of tensor of the record, as a refusal carries it.
fn static_name(name: &str) -> &'static str {
    let names = [
        "token_embd.weight",
        "output_norm.weight",
        "attn_norm.weight",
        "attn_q.weight",
        "attn_k.weight",
        "attn_v.weight",
        "attn_q_norm.weight",
        "attn_k_norm.weight",
        "attn_output.weight",
        "ffn_norm.weight",
        "ffn_gate.weight",
        "ffn_up.weight",
        "ffn_down.weight",
    ];
    names.into_iter().find(|known| *known == name).unwrap_or_else(|| panic!("{name}"))
}

#[test]
fn bdd_r01_small_model_configuration() {
    // Étant donné le répertoire d'un petit modèle Qwen3 dense, sans aucun poids
    let directory = record::directory(SMALL);
    let bytes = directory.bytes();
    let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
    let limits = GgufLimits::default();
    assert_eq!(Gguf::parse(&bytes, &limits, &mut index).err(), Some(GgufError::DataOutOfBounds));
    let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).expect("directory alone");
    assert!(bytes.len() as u64 <= gguf.data_offset());

    // Quand je lis sa configuration
    let configuration = ModelConfiguration::read(&gguf).expect("a dense Qwen3");

    // Alors je lis ses chiffres, l'epsilon de ses normalisations et la base de ses positions
    let shape = ModelShape {
        blocks: 2,
        embedding: 256,
        kv_heads: 2,
        key_length: 64,
        value_length: 64,
        vocabulary: 5,
        trained_context: 4096,
    };
    assert_eq!(configuration.shape(), shape);
    assert_eq!(configuration.feed_forward(), 512);
    assert_eq!(configuration.rms_epsilon().to_bits(), 0x3727_c5ac);
    assert_eq!(configuration.rms_epsilon(), 1e-5);
    assert_eq!(configuration.freq_base(), 10_000.0);
    let scaling = RotaryScaling::Yarn { factor: 2.0, original_context: 1024 };
    assert_eq!(configuration.scaling(), scaling);

    // Et le plan de l'attention et celui des positions sont ceux de ces chiffres
    let attention = configuration.attention();
    assert_eq!(attention, GroupedAttention::new(6, 2, 64).unwrap());
    assert_eq!((attention.heads(), attention.kv_heads(), attention.head()), (6, 2, 64));
    assert_eq!((attention.scale(), attention.query_len(), attention.key_len()), (0.125, 384, 128));
    assert_eq!(configuration.positions(), RotaryPositions::new(64, 10_000.0, scaling).unwrap());
    assert_eq!(configuration.positions().head(), 64);

    // Et chaque ligne est celle que le script Python tire du manifeste du petit modèle
    let lines = computed(&configuration, gguf.tensor_len());
    assert_eq!(compare(&lines, SMALL), Ok(()));
    assert_eq!((lines.len(), expected(SMALL).len(), gguf.tensor_len()), (10, 10, 24));
    assert_eq!(lines[5], "table\t1\tfnv:04e079886e806ef0");

    // Et le plan mémoire lit les mêmes sept chiffres
    assert_eq!(ModelShape::read(&gguf), Ok(shape));

    // Et la normalisation accepte l'epsilon lu
    let mut row = [3.0_f32; 64];
    assert_eq!(rms_norm_f32(&mut row, &[1.0; 64], configuration.rms_epsilon()), Ok(()));

    // Et ce que la configuration ne juge pas peut changer sans la changer
    unchanged(|d| d.set("general.name", text("Other")));
    unchanged(|d| d.set("general.sampling.top_k", u32_value(20)));
    unchanged(|d| d.set("tokenizer.ggml.eos_token_id", u32_value(2)));
    unchanged(|d| d.set(TOKENS, texts(&["a", "bc", "", "é", "日本"])));
    unchanged(|d| d.pairs.reverse());
    unchanged(|d| d.tensors.reverse());
    // A key that only looks like one of a judged family is not of that family.
    for key in
        ["qwen3", "qwen3_extra", "xqwen3.block_count", "general.qwen3.x", "prism", "prismatic.x"]
    {
        unchanged(|d| d.set(key, u32_value(9)));
    }
}

#[test]
fn bdd_r02_pinned_figures() {
    // Étant donné un répertoire qui porte les clés et les tenseurs relevés pour le modèle figé
    let directory = record::directory(PINNED);
    assert_eq!((directory.pairs.len(), directory.tensors.len()), (15, 310));
    assert_eq!((fields(PINNED, "key").len(), fields(PINNED, "tensor").len()), (15, 13));

    // Quand je lis sa configuration
    let (configuration, shape, tensors) = with_gguf(&directory, |gguf| {
        (ModelConfiguration::read(gguf), ModelShape::read(gguf), gguf.tensor_len())
    });
    let configuration = configuration.expect("the pinned figures are those of a dense Qwen3");

    // Alors chaque ligne est celle que le script Python tire du manifeste de référence
    let lines = computed(&configuration, tensors);
    assert_eq!(compare(&lines, PINNED), Ok(()));
    assert_eq!(lines.len(), 10);

    // Et ce sont les chiffres du modèle figé
    let pinned = ModelShape {
        blocks: 28,
        embedding: 2048,
        kv_heads: 8,
        key_length: 128,
        value_length: 128,
        vocabulary: 151_669,
        trained_context: 32_768,
    };
    assert_eq!((configuration.shape(), shape), (pinned, Ok(pinned)));
    assert_eq!((configuration.feed_forward(), configuration.attention().heads()), (6144, 16));
    assert_eq!(configuration.rms_epsilon().to_bits(), 0x3586_37bd);
    assert_eq!(configuration.attention(), GroupedAttention::new(16, 8, 128).unwrap());
    assert_eq!(configuration.attention().scale().to_bits(), 0x3db5_04f3);
    let scaling = RotaryScaling::Yarn { factor: 4.0, original_context: 8192 };
    assert_eq!(configuration.positions(), RotaryPositions::new(128, 1e6, scaling).unwrap());

    // Et un relevé modifié est refusé en nommant la ligne en cause
    let wanted = expected(PINNED);
    for (line, kind) in wanted.iter().zip(["figures", "epsilon", "attention", "positions"]) {
        assert!(line.starts_with(kind), "{line}");
    }
    for line in &wanted {
        let other = format!("{line}0");
        assert_eq!(PINNED.matches(&format!("{line}\n")).count(), 1, "{line}");
        let refusal = compare(&lines, &PINNED.replace(&format!("{line}\n"), &format!("{other}\n")));
        let refusal = refusal.unwrap_err();
        assert!(refusal.contains(&format!("`{other}`")) && refusal.contains(&format!("`{line}`")));
    }
    let shorter = PINNED.rsplit_once("census\t").map_or("", |(head, _)| head);
    assert_eq!(compare(&lines, shorter).unwrap_err(), "10 lines computed, 9 recorded");
}

#[test]
fn bdd_r03_keys_refused() {
    // Étant donné le répertoire du petit modèle, altéré dans ses clés
    // Quand je lis sa configuration
    // Alors je reçois un refus typé qui nomme la clé, et aucune configuration
    assert!(read(&record::directory(SMALL)).is_ok());

    refused(R::UnsupportedArchitecture, |d| d.remove(ARCHITECTURE));
    refused(R::UnsupportedArchitecture, |d| d.set(ARCHITECTURE, text("qwen3next")));
    refused(R::UnsupportedArchitecture, |d| d.set(ARCHITECTURE, u32_value(3)));

    let wide = value(10, &2_u64.to_le_bytes());
    for key in COUNTS {
        refused(R::MissingKey(key), |d| d.remove(key));
        refused(R::InvalidKey(key), |d| d.set(key, u32_value(0)));
        refused(R::InvalidKey(key), |d| d.set(key, wide.clone()));
        refused(R::InvalidKey(key), |d| d.set(key, f32_value(0x4000_0000)));
        refused(R::InvalidKey(key), |d| d.set(key, text("2")));
        refused(R::InvalidKey(key), |d| d.set(key, integers(&[2])));
    }
    refused(R::MissingKey(TOKENS), |d| d.remove(TOKENS));
    refused(R::InvalidKey(TOKENS), |d| d.set(TOKENS, texts(&[])));
    refused(R::InvalidKey(TOKENS), |d| d.set(TOKENS, integers(&[1, 2, 3, 4, 5])));
    for key in FLOATS {
        refused(R::MissingKey(key), |d| d.remove(key));
        refused(R::InvalidKey(key), |d| d.set(key, u32_value(2)));
        refused(R::InvalidKey(key), |d| d.set(key, value(12, &2.0_f64.to_le_bytes())));
        refused(R::InvalidKey(key), |d| d.set(key, text("2.0")));
    }

    // Et l'epsilon est celui que la normalisation accepte : zéro ou plus
    let smallest = 0x0000_0001;
    for (word, accepted) in [
        (0x0000_0000, true),
        (0x8000_0000, true), // -0
        (smallest, true),
        (f32::MAX.to_bits(), true),
        (0x8000_0001, false), // the negative number nearest to zero
        (0xb586_37bd, false),
        (f32::INFINITY.to_bits(), false),
        (f32::NEG_INFINITY.to_bits(), false),
        (f32::NAN.to_bits(), false),
    ] {
        let read = read(&altered(|d| d.set(EPSILON, f32_value(word))));
        let epsilon = f32::from_bits(word);
        match read {
            Ok(configuration) => assert_eq!(configuration.rms_epsilon().to_bits(), word),
            Err(refusal) => assert_eq!(refusal, R::InvalidKey(EPSILON), "{word:08x}"),
        }
        assert_eq!(read.is_ok(), accepted, "{word:08x}");
        let normalized = rms_norm_f32(&mut [1.0, 2.0], &[1.0, 1.0], epsilon);
        assert_eq!(normalized != Err(Error::InvalidEpsilon), accepted, "{word:08x}");
    }

    // Et seule l'extension yarn est lue
    refused(R::MissingKey(SCALING), |d| d.remove(SCALING));
    refused(R::InvalidKey(SCALING), |d| d.set(SCALING, u32_value(2)));
    refused(R::InvalidKey(SCALING), |d| d.set(SCALING, texts(&["yarn"])));
    for other in ["none", "linear", "longrope", "", "YARN", "yarn ", "yarn\0"] {
        refused(R::UnsupportedScaling, |d| d.set(SCALING, text(other)));
    }

    // Et une clé qui n'est pas lue est refusée à sa place dans le fichier
    let pairs = record::directory(SMALL).pairs.len();
    for key in [
        "qwen3.rope.dimension_count",
        "qwen3.rope.scale_linear",
        "qwen3.rope.scaling.attn_factor",
        "qwen3.rope.scaling.finetuned",
        "qwen3.rope.scaling.yarn_ext_factor",
        "qwen3.rope.scaling.yarn_attn_factor",
        "qwen3.rope.scaling.yarn_beta_fast",
        "qwen3.rope.scaling.yarn_beta_slow",
        "qwen3.rope.scaling.yarn_log_multiplier",
        "qwen3.attention.causal",
        "qwen3.attention.layer_norm_epsilon",
        "qwen3.vocab_size",
        "qwen3.block_count ",
        "qwen3.",
        "prism.hadamard.version",
        "prism.hadamard.tied_output",
        "prism.",
    ] {
        refused(R::UnknownKey { pair: pairs }, |d| d.set(key, u32_value(1)));
        refused(R::UnknownKey { pair: 0 }, |d| d.pairs.insert(0, (key.into(), text("x"))));
    }
    refused(R::UnknownKey { pair: 3 }, |d| {
        d.pairs.insert(3, ("prism.hadamard.version".into(), u32_value(1)));
        d.set("qwen3.vocab_size", u32_value(5));
    });
    // The first one in the file, which is not the first one by name.
    refused(R::UnknownKey { pair: 3 }, |d| {
        d.pairs.insert(3, ("qwen3.vocab_size".into(), u32_value(5)));
        d.set("prism.hadamard.version", u32_value(1));
    });
    refused(R::UnknownKey { pair: pairs - 1 }, |d| {
        d.pairs.insert(pairs - 1, ("qwen3.z".into(), u32_value(5)));
        d.set("prism.a", u32_value(1));
        d.set("qwen3.a", u32_value(1));
    });

    // Et deux clés qui se contredisent sont nommées toutes les deux
    let lengths = R::KeysDisagree(KEY_LENGTH, VALUE_LENGTH);
    refused(lengths, |d| d.set(VALUE_LENGTH, u32_value(32)));
    refused(lengths, |d| d.set(KEY_LENGTH, u32_value(66)));
    let heads = R::KeysDisagree(HEADS, KV_HEADS);
    refused(heads, |d| d.set(HEADS, u32_value(5)));
    refused(heads, |d| d.set(HEADS, u32_value(1)));
    refused(heads, |d| d.set(KV_HEADS, u32_value(4)));
    let odd = |d: &mut Directory| {
        d.set(KEY_LENGTH, u32_value(63));
        d.set(VALUE_LENGTH, u32_value(63));
    };
    refused(R::InvalidKey(KEY_LENGTH), odd);

    // Et la base et le facteur sont ceux que le plan des positions accepte
    for word in [0x3f80_0000, 0x3f00_0000, 0, 0xc000_0000, 0x7f80_0000, 0x7fc0_0000] {
        refused(R::InvalidKey(FREQ_BASE), |d| d.set(FREQ_BASE, f32_value(word)));
    }
    // The float after 1 is a base: its step between pairs rounds to exactly 1.
    assert!(read(&altered(|d| d.set(FREQ_BASE, f32_value(0x3f80_0001)))).is_ok());
    let largest = f32::MAX.to_bits();
    let factors = [0x3f7f_ffff, 0, 0xc080_0000, 0x7f80_0000, 0x7fc0_0000];
    for word in factors.into_iter().chain([largest - 2, largest - 1, largest]) {
        refused(R::InvalidKey(FACTOR), |d| d.set(FACTOR, f32_value(word)));
    }
    for word in [0x3f80_0000, largest - 3] {
        let read = read(&altered(|d| d.set(FACTOR, f32_value(word)))).expect("a factor");
        let scaling = RotaryScaling::Yarn { factor: f32::from_bits(word), original_context: 1024 };
        assert_eq!(read.scaling(), scaling);
    }

    // Et de deux fautes, la première dans l'ordre annoncé est rendue
    refused(R::UnsupportedArchitecture, |d| {
        d.remove(ARCHITECTURE);
        d.remove(ORDER[0]);
    });
    for keys in ORDER.windows(2) {
        refused(R::MissingKey(keys[0]), |d| {
            d.remove(keys[0]);
            d.remove(keys[1]);
        });
    }
    refused(R::InvalidKey(EPSILON), |d| {
        d.set(EPSILON, f32_value(0xb586_37bd));
        d.remove(FREQ_BASE);
    });
    refused(R::UnsupportedScaling, |d| {
        d.set(SCALING, text("none"));
        d.remove(FACTOR);
    });
    refused(R::MissingKey(ORIGINAL_CONTEXT), |d| {
        d.remove(ORIGINAL_CONTEXT);
        d.set("qwen3.vocab_size", u32_value(5));
    });
    refused(R::UnknownKey { pair: pairs }, |d| {
        d.set("qwen3.vocab_size", u32_value(5));
        d.set(VALUE_LENGTH, u32_value(32));
    });
    refused(lengths, |d| {
        d.set(VALUE_LENGTH, u32_value(32));
        d.set(HEADS, u32_value(5));
    });
    refused(heads, |d| {
        odd(d);
        d.set(HEADS, u32_value(5));
    });
    refused(R::InvalidKey(KEY_LENGTH), |d| {
        odd(d);
        d.set(FREQ_BASE, f32_value(0x3f80_0000));
    });
    refused(R::InvalidKey(FREQ_BASE), |d| {
        d.set(FREQ_BASE, f32_value(0x3f80_0000));
        d.set(FACTOR, f32_value(0));
    });
    refused(R::InvalidKey(FACTOR), |d| {
        d.set(FACTOR, f32_value(0));
        d.remove_tensor("token_embd.weight");
    });

    // Et une rangée de têtes que la machine ne peut pas compter est refusée
    let long = |d: &mut Directory| {
        for key in [HEADS, KV_HEADS, KEY_LENGTH, VALUE_LENGTH] {
            d.set(key, u32_value(65_536));
        }
    };
    #[cfg(target_pointer_width = "32")]
    refused(R::SizeOverflow, long);
    // A 64-bit machine counts it, and finds no projection that long.
    #[cfg(target_pointer_width = "64")]
    refused(mismatch(Some(0), "attn_q.weight"), long);
}

#[test]
fn bdd_r04_tensors_refused() {
    // Étant donné le répertoire du petit modèle, altéré dans ses tenseurs
    // Quand je lis sa configuration
    // Alors chaque tenseur absent, rangé autrement ou d'autres dimensions est refusé et nommé
    let sorts = fields(SMALL, "tensor");
    assert_eq!(sorts.len(), 13);
    let (mut checked, mut swapped) = (0, 0);
    for sort in &sorts {
        let (table, dims): (bool, Vec<u64>) =
            (sort[1] == "Q1_0", sort[2].split('x').map(|dim| dim.parse().unwrap()).collect());
        assert_eq!(dims.len(), if table { 2 } else { 1 }, "{sort:?}");
        // A tensor outside the blocks once; a tensor of a block in the first and in the last.
        let places = match sort[0].strip_prefix("blk.N.") {
            Some(name) => vec![(Some(0), name), (Some(1), name)],
            None => vec![(None, sort[0])],
        };
        for (block, short) in places {
            let name = block.map_or(short.to_string(), |block| format!("blk.{block}.{short}"));
            let (name, short) = (name.as_str(), static_name(short));
            let (kind, other) = if table { (Q1_ID, F32_ID) } else { (F32_ID, F16_ID) };
            let stored = R::TensorStorage { block, tensor: short };

            refused(mismatch(block, short), |d| d.remove_tensor(name));
            refused(mismatch(block, short), |d| d.rename_tensor(name, &format!("{name}x")));
            refused(stored, |d| d.reshape(name, other, &dims));
            // The storage is looked at before the dimensions.
            refused(stored, |d| d.reshape(name, other, &[dims[0] + 128]));
            // Each dimension wrong alone, then another number of dimensions.
            let shapes: Vec<Vec<u64>> = if table {
                refused(stored, |d| d.reshape(name, F16_ID, &dims));
                // The two dimensions taken for each other, where a row can be that long.
                if dims[1] % 128 == 0 {
                    refused(mismatch(block, short), |d| d.reshape(name, kind, &[dims[1], dims[0]]));
                    swapped += 1;
                }
                vec![
                    vec![dims[0] + 128, dims[1]],
                    vec![dims[0], dims[1] + 1],
                    vec![dims[0], dims[1], 1],
                    vec![dims[0]],
                ]
            } else {
                vec![vec![dims[0] + 128], vec![dims[0] - 1], vec![dims[0], 1]]
            };
            for shape in shapes {
                refused(mismatch(block, short), |d| d.reshape(name, kind, &shape));
            }
            checked += 1;
        }
    }
    // Every table but the one of the tokens, whose 5 rows are not a row of a 1-bit table.
    assert_eq!((checked, swapped), (2 + 2 * 11, 2 * 7));
    // Gains of a whole number of blocks cannot pass for a 1-bit table either.
    refused(R::TensorStorage { block: None, tensor: "output_norm.weight" }, |d| {
        d.reshape("output_norm.weight", Q1_ID, &[256])
    });

    // Et chacune des sept tailles que les clés donnent aux tenseurs est tenue par un tenseur
    // Tokens, width, heads of queries, heads of keys, feed-forward, head, blocks.
    refused(mismatch(None, "token_embd.weight"), |d| d.set(TOKENS, texts(&["a"; 6])));
    refused(mismatch(None, "token_embd.weight"), |d| d.set(COUNTS[1], u32_value(128)));
    refused(mismatch(Some(0), "attn_q.weight"), |d| d.set(HEADS, u32_value(4)));
    refused(mismatch(Some(0), "attn_k.weight"), |d| d.set(KV_HEADS, u32_value(1)));
    refused(mismatch(Some(0), "ffn_gate.weight"), |d| d.set(FEED_FORWARD, u32_value(640)));
    refused(mismatch(Some(0), "attn_q.weight"), |d| {
        d.set(KEY_LENGTH, u32_value(32));
        d.set(VALUE_LENGTH, u32_value(32));
    });
    // A block more than the file holds, then far more: the walk stops at the first absent tensor.
    for blocks in [3, u32::MAX] {
        refused(mismatch(Some(2), "attn_norm.weight"), |d| d.set(COUNTS[0], u32_value(blocks)));
    }

    // Et un tenseur que le moteur ne lit pas est refusé à sa place dans le fichier
    let tensors = record::directory(SMALL).tensors.len();
    for (name, kind, dims) in [
        ("output.weight", Q1_ID, &[256, 5][..]),
        ("blk.0.attn_q.bias", F32_ID, &[384]),
        ("blk.1.attn_qkv.weight", Q1_ID, &[256, 640]),
        ("rope_freqs.weight", F32_ID, &[32]),
        ("blk.2.attn_q.weight", Q1_ID, &[256, 384]),
        ("blk.7.attn_k.weight", Q1_ID, &[256, 128]),
        ("blk.00.attn_q.weight", Q1_ID, &[256, 384]),
        ("blk.01.attn_q.weight", Q1_ID, &[256, 384]),
        ("blk.+1.attn_q.weight", Q1_ID, &[256, 384]),
        ("blk..attn_q.weight", Q1_ID, &[256, 384]),
        ("blk.1", F32_ID, &[256]),
        ("blk.1.", F32_ID, &[256]),
        ("blk.1.attn_q.weightx", Q1_ID, &[256, 384]),
        ("blk.0.blk.0.attn_norm.weight", F32_ID, &[256]),
        ("blk.18446744073709551616.attn_k.weight", Q1_ID, &[256, 128]),
        ("token_embd.weightx", Q1_ID, &[256, 5]),
        ("xblk.0.attn_norm.weight", F32_ID, &[256]),
    ] {
        refused(R::UnknownTensor { tensor: tensors }, |d| d.tensors.push(tensor(name, kind, dims)));
        refused(R::UnknownTensor { tensor: 0 }, |d| d.tensors.insert(0, tensor(name, kind, dims)));
    }
    // With one block less in the keys, the tensors of the last block are not read.
    refused(R::UnknownTensor { tensor: 2 + 11 }, |d| d.set(COUNTS[0], u32_value(1)));

    // Et de deux fautes, la première dans l'ordre annoncé est rendue
    let extra = |d: &mut Directory| d.tensors.insert(0, tensor("output.weight", Q1_ID, &[256, 5]));
    refused(R::UnknownTensor { tensor: 0 }, extra);
    refused(mismatch(None, "token_embd.weight"), |d| {
        extra(d);
        d.reshape("output_norm.weight", F16_ID, &[256]);
        d.remove_tensor("token_embd.weight");
    });
    refused(R::TensorStorage { block: None, tensor: "output_norm.weight" }, |d| {
        extra(d);
        d.reshape("output_norm.weight", F16_ID, &[256]);
        d.remove_tensor("blk.0.attn_norm.weight");
    });
    // The file writes the tensors of a block in another order than a block uses them.
    let order: Vec<&str> = sorts.iter().filter_map(|sort| sort[0].strip_prefix("blk.N.")).collect();
    for sorts in order.windows(2) {
        refused(mismatch(Some(0), static_name(sorts[0])), |d| {
            extra(d);
            d.remove_tensor(&format!("blk.1.{}", sorts[0]));
            d.remove_tensor(&format!("blk.0.{}", sorts[1]));
            d.remove_tensor(&format!("blk.0.{}", sorts[0]));
        });
    }

    // Et ce que le plan mémoire refuse de ses tenseurs ne donne pas de configuration non plus
    for edit in [
        (|d: &mut Directory| d.remove_tensor("token_embd.weight")) as fn(&mut Directory),
        |d: &mut Directory| d.reshape("blk.1.attn_k.weight", Q1_ID, &[256, 256]),
        |d: &mut Directory| d.reshape("blk.0.attn_v.weight", Q1_ID, &[256, 64]),
        |d: &mut Directory| d.tensors.push(tensor("blk.9.attn_v.weight", Q1_ID, &[256, 128])),
    ] {
        let directory = altered(edit);
        assert!(with_gguf(&directory, ModelShape::read).is_err());
        assert!(read(&directory).is_err());
    }

    // Et un modèle dont une ligne de table à 1 bit n'est pas un multiple de 128 valeurs n'a pas de répertoire que le lecteur accepte
    // The width, the feed-forward and the values of a head in turn, the keys
    // and every tensor following. With rows of whole blocks it is another model.
    let head = |values| [(KEY_LENGTH, values), (VALUE_LENGTH, values)];
    for (keys, sizes, figures) in [
        (&[(COUNTS[1], 384)][..], &[(256, 384)][..], (384, 512, 64)),
        (&[(FEED_FORWARD, 640)], &[(512, 640)], (256, 640, 64)),
        (&head(128), &[(64, 128), (384, 768), (128, 256)], (256, 512, 128)),
    ] {
        let read = read(&resized(keys, sizes)).expect("rows of whole blocks");
        assert_eq!((read.shape().embedding, read.feed_forward(), read.attention().head()), figures);
    }
    for (keys, sizes) in [
        (&[(COUNTS[1], 257)][..], &[(256, 257)][..]),
        (&[(FEED_FORWARD, 513)], &[(512, 513)]),
        (&head(66), &[(64, 66), (384, 396), (128, 132)]),
    ] {
        let directory = resized(keys, sizes);
        let bytes = directory.bytes();
        let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
        let parsed = Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index);
        assert_eq!(parsed.err(), Some(GgufError::InvalidDimensions), "{keys:?}");
    }
}
