//! Scenarios M04 to M07 of features/memory.feature: the bytes that a model
//! file fixes. The directories are built here in memory, without any tensor
//! payload. scripts/tests/test_model_memory.py pins the same figures with
//! Python arithmetic.
mod support;

use support::qwen3_directory::{integers, model, text, texts, u32_value, Directory, F32_ID, Q1_ID};
use tacosgpu_core::KvStorage::{F16, F32};
use tacosgpu_core::ModelRefusal as R;
use tacosgpu_core::{
    Error, Gguf, GgufError, GgufLimits, KvStorage, ModelBytes, ModelShape, WorkingBytes,
};

const KEYS: [&str; 6] = [
    "qwen3.block_count",
    "qwen3.embedding_length",
    "qwen3.attention.head_count_kv",
    "qwen3.attention.key_length",
    "qwen3.attention.value_length",
    "qwen3.context_length",
];
const TOKENS: &str = "tokenizer.ggml.tokens";
const TABLE: &str = "token_embd.weight";
const KEY: &str = "attn_k.weight";
const VALUE: &str = "attn_v.weight";

/// Parse the directory alone, then hand it to `read`.
fn with_gguf<T>(directory: &Directory, read: impl FnOnce(&Gguf) -> T) -> T {
    let bytes = directory.bytes();
    let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
    let gguf = Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index);
    read(&gguf.expect("the reader accepts the directory"))
}

fn counted(directory: &Directory, context: usize, storage: KvStorage) -> Result<ModelBytes, R> {
    with_gguf(directory, |gguf| ModelBytes::count(gguf, context, storage))
}

/// One alteration of the model, refused by the shape and by the count alike.
fn refused(expected: R, edit: impl FnOnce(&mut Directory)) {
    let mut directory = model();
    edit(&mut directory);
    assert_eq!(with_gguf(&directory, ModelShape::read), Err(expected));
    assert_eq!(counted(&directory, 512, F32), Err(expected));
}

fn mismatch(block: Option<usize>, tensor: &'static str) -> R {
    R::TensorMismatch { block, tensor }
}

/// The count on integers wider than `usize`; `None` when even they overflow.
fn exact(shape: &ModelShape, context: usize, storage: KvStorage) -> Option<u128> {
    let wide = |value: usize| value as u128;
    let per_head = wide(shape.key_length).checked_add(wide(shape.value_length))?;
    let size = match storage {
        F32 => 4,
        F16 => 2,
        paged => panic!("{paged:?} has no size for one value"),
    };
    [shape.kv_heads, shape.blocks, context, size]
        .into_iter()
        .try_fold(per_head, |bytes, factor| bytes.checked_mul(wide(factor)))
}

#[test]
fn bdd_m04_model_bytes() {
    // Étant donné le répertoire d'un petit modèle Qwen3 dense, sans aucun poids
    let directory = model();
    let bytes = directory.bytes();
    let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
    let limits = GgufLimits::default();
    assert_eq!(Gguf::parse(&bytes, &limits, &mut index).err(), Some(GgufError::DataOutOfBounds));
    let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).expect("directory alone");
    assert!(bytes.len() as u64 <= gguf.data_offset() && gguf.tensor_bytes() == 17_332);

    // Quand je compte les octets pour un contexte de 512
    let shape = ModelShape::read(&gguf);
    let in_f32 = ModelBytes::count(&gguf, 512, F32);
    let in_f16 = ModelBytes::count(&gguf, 512, F16);

    // Alors je lis les dimensions du modèle
    let expected = ModelShape {
        blocks: 2,
        embedding: 256,
        kv_heads: 2,
        key_length: 64,
        value_length: 32,
        vocabulary: 5,
        trained_context: 4096,
    };
    assert_eq!(shape, Ok(expected));

    // Et chaque poste est exact à l'octet près
    // Q1_0 blocks: 10 in the table, 256 and 128 in the projections of each
    // block. 778 blocks: 2 bytes of scale and 16 of signs each. The F32 and
    // F16 tensors add 1024 + 2 x (1024 + 128) bytes to the weights.
    // Tokenizer: 4 + 51 + 20 + 22 + 4 + 1 + 5; `tokenizer_extra` is not under `tokenizer.`.
    // Logits: 5 tokens x 4. KV: (64 + 32) x 2 heads x 2 blocks x 512 cells x 4 bytes.
    let file = ModelBytes {
        weights: 15_776,
        scales: 1_556,
        tokenizer: 107,
        logits: 20,
        kv_cache: 786_432,
    };
    assert_eq!(in_f32, Ok(file));
    assert_eq!((file.weights + file.scales) as u64, gguf.tensor_bytes());

    // Et le cache KV en 16 bits pèse la moitié, les autres postes ne changent pas
    assert_eq!(in_f16, Ok(ModelBytes { kv_cache: 393_216, ..file }));

    // What the memory does not need may change without changing a figure.
    let mut other = model();
    other.remove("general.name");
    other.remove("qwen3.attention.head_count");
    other.rename_tensor("output_norm.weight", "norm.weight");
    assert_eq!(counted(&other, 512, F32), Ok(file));
}

#[test]
fn bdd_m05_model_refused() {
    // Étant donné le même répertoire, altéré à un seul endroit
    // Quand je compte les octets
    // Alors je reçois un refus typé qui nomme la clé ou le tenseur, et aucun chiffre
    assert!(counted(&model(), 512, F32).is_ok());

    refused(R::UnsupportedArchitecture, |d| d.set("general.architecture", text("llama")));
    refused(R::UnsupportedArchitecture, |d| d.set("general.architecture", u32_value(3)));
    refused(R::UnsupportedArchitecture, |d| d.remove("general.architecture"));

    for key in KEYS {
        refused(R::MissingKey(key), |d| d.remove(key));
        refused(R::InvalidKey(key), |d| d.set(key, u32_value(0)));
        refused(R::InvalidKey(key), |d| d.set(key, [&10_u32.to_le_bytes()[..], &[2; 8]].concat()));
        refused(R::InvalidKey(key), |d| d.set(key, text("2")));
    }
    refused(R::MissingKey(TOKENS), |d| d.remove(TOKENS));
    refused(R::InvalidKey(TOKENS), |d| d.set(TOKENS, texts(&[])));
    refused(R::InvalidKey(TOKENS), |d| d.set(TOKENS, text("a")));
    refused(R::InvalidKey(TOKENS), |d| d.set(TOKENS, u32_value(5)));
    // Five numbers are not five tokens, even if the table has five rows.
    refused(R::InvalidKey(TOKENS), |d| d.set(TOKENS, integers(&[1, 2, 3, 4, 5])));

    // The embedding table: one row per token, as wide as the model.
    refused(mismatch(None, TABLE), |d| d.remove_tensor(TABLE));
    refused(mismatch(None, TABLE), |d| d.reshape(TABLE, Q1_ID, &[256, 6]));
    refused(mismatch(None, TABLE), |d| d.reshape(TABLE, Q1_ID, &[128, 5]));
    refused(mismatch(None, TABLE), |d| d.reshape(TABLE, F32_ID, &[256]));
    refused(mismatch(None, TABLE), |d| d.set(TOKENS, texts(&["a", "b", "c", "d", "e", "f"])));
    refused(mismatch(None, TABLE), |d| d.set(KEYS[1], u32_value(128)));

    // The projections of each block: present, and as wide as the keys say.
    refused(mismatch(Some(1), KEY), |d| d.remove_tensor("blk.1.attn_k.weight"));
    refused(mismatch(Some(1), VALUE), |d| d.remove_tensor("blk.1.attn_v.weight"));
    refused(mismatch(Some(0), KEY), |d| d.reshape("blk.0.attn_k.weight", Q1_ID, &[256, 64]));
    refused(mismatch(Some(0), KEY), |d| d.reshape("blk.0.attn_k.weight", Q1_ID, &[128, 128]));
    refused(mismatch(Some(0), KEY), |d| d.reshape("blk.0.attn_k.weight", F32_ID, &[256]));
    refused(mismatch(Some(1), VALUE), |d| d.reshape("blk.1.attn_v.weight", Q1_ID, &[256, 128]));
    refused(mismatch(Some(0), KEY), |d| d.set(KEYS[2], u32_value(4)));
    refused(mismatch(Some(0), KEY), |d| d.set(KEYS[3], u32_value(32)));
    refused(mismatch(Some(0), VALUE), |d| d.set(KEYS[4], u32_value(64)));

    // The declared count of blocks is the count of blocks in the directory.
    refused(mismatch(Some(2), KEY), |d| d.set(KEYS[0], u32_value(3)));
    refused(mismatch(Some(2), KEY), |d| d.set(KEYS[0], u32_value(u32::MAX)));
    refused(mismatch(Some(1), KEY), |d| d.set(KEYS[0], u32_value(1)));
    refused(mismatch(Some(1), VALUE), |d| {
        d.set(KEYS[0], u32_value(1));
        d.remove_tensor("blk.1.attn_k.weight");
    });

    // No block 2. A later projection still contradicts the declared count.
    for (block, part) in [(3, KEY), (41, VALUE)] {
        refused(mismatch(Some(block), part), |d| {
            d.rename_tensor("output_norm.weight", &format!("blk.{block}.{part}"));
        });
    }
    refused(R::SizeOverflow, |d| {
        d.rename_tensor("output_norm.weight", "blk.18446744073709551616.attn_k.weight");
    });
}

#[test]
fn bdd_m06_context_bounds() {
    // Étant donné un modèle entraîné pour 4096 tokens de contexte
    let directory = model();
    let kv = |context| counted(&directory, context, F32).map(|bytes| bytes.kv_cache);

    // Quand je demande un contexte nul ou plus long
    // Alors je reçois ContextOutOfRange avec le contexte demandé et le contexte appris
    for requested in [0, 4097, usize::MAX] {
        assert_eq!(kv(requested), Err(R::ContextOutOfRange { requested, trained: 4096 }));
    }
    // Et les bornes elles-mêmes sont acceptées
    assert_eq!((kv(1), kv(4096)), (Ok(1_536), Ok(6_291_456)));

    // Et un compte qui dépasse l'entier de la machine donne SizeOverflow, jamais un chiffre faux
    let bonsai = ModelShape {
        blocks: 28,
        embedding: 2048,
        kv_heads: 8,
        key_length: 128,
        value_length: 128,
        vocabulary: 151_669,
        trained_context: 32_768,
    };
    assert_eq!(bonsai.kv_cache_bytes(512, F32), Ok(117_440_512));
    assert_eq!(bonsai.kv_cache_bytes(2048, F32), Ok(469_762_048));
    assert_eq!(bonsai.kv_cache_bytes(512, F16), Ok(58_720_256));
    assert_eq!(bonsai.logits_bytes(), Ok(606_676));
    let huge = ModelShape { blocks: usize::MAX, trained_context: usize::MAX, ..bonsai };
    let long_keys = ModelShape { key_length: usize::MAX, value_length: 1, ..bonsai };
    let mut checked = 0;
    for shape in [bonsai, huge, long_keys, ModelShape { trained_context: usize::MAX, ..bonsai }] {
        for context in [1, 512, 32_768, u32::MAX as usize, usize::MAX] {
            for storage in [F32, F16] {
                // 7.5 GB for the pinned model at its trained context: a
                // figure on a 64-bit machine, an overflow on a 32-bit one.
                let expected = match exact(&shape, context, storage).map(usize::try_from) {
                    _ if context > shape.trained_context => Err(R::ContextOutOfRange {
                        requested: context,
                        trained: shape.trained_context,
                    }),
                    Some(Ok(bytes)) => Ok(bytes),
                    _ => Err(R::SizeOverflow),
                };
                assert_eq!(shape.kv_cache_bytes(context, storage), expected, "{shape:?} {context}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 40);
    assert_eq!(exact(&bonsai, 32_768, F32), Some(7_516_192_768));
    assert_eq!(huge.kv_cache_bytes(usize::MAX, F16), Err(R::SizeOverflow));
    assert_eq!(long_keys.kv_cache_bytes(1, F16), Err(R::SizeOverflow));
    let logits = |vocabulary| ModelShape { vocabulary, ..bonsai }.logits_bytes();
    assert_eq!(logits(usize::MAX / 4), Ok(usize::MAX - 3));
    assert_eq!(logits(usize::MAX / 4 + 1), Err(R::SizeOverflow));

    // The same through a directory: a trained context of 2^32 - 1 cells.
    let mut long = model();
    long.set(KEYS[5], u32_value(u32::MAX));
    let cells = u32::MAX as usize;
    let wanted = usize::try_from(1_536_u64 * u64::from(u32::MAX)).map_err(|_| R::SizeOverflow);
    assert_eq!(counted(&long, cells, F32).map(|bytes| bytes.kv_cache), wanted);
}

#[test]
fn bdd_m07_model_plan_admission() {
    // Étant donné les octets comptés pour un contexte de 512
    let directory = model();
    let file = counted(&directory, 512, F32).expect("context 512");

    // Quand j'ajoute explicitement la part de travail du moteur
    let working = WorkingBytes { scratch: 4_000, staging: 0, margin: 1_000 };
    let plan = file.plan(working);

    // Alors le plan reprend chaque poste et l'état récurrent vaut zéro
    assert_eq!(
        (plan.weights, plan.scales, plan.tokenizer, plan.logits, plan.kv_cache),
        (15_776, 1_556, 107, 20, 786_432)
    );
    assert_eq!(
        (plan.scratch, plan.staging, plan.margin, plan.recurrent_state),
        (4_000, 0, 1_000, 0)
    );

    // Et il est admis pour un budget égal à son total, refusé pour un octet de moins
    assert_eq!(plan.total_bytes(), Ok(808_891));
    assert_eq!(plan.admit(808_891), Ok(808_891));
    let refusal = Error::InsufficientMemory { required: 808_891, budget: 808_890 };
    assert_eq!(plan.admit(808_890), Err(refusal));

    // Et sous ce même budget le contexte 2048 est refusé avec son total
    let longer = counted(&directory, 2048, F32).expect("context 2048").plan(working);
    assert_eq!(longer.kv_cache, 3_145_728);
    let refusal = Error::InsufficientMemory { required: 3_168_187, budget: 808_891 };
    assert_eq!(longer.admit(808_891), Err(refusal));

    // The share of the file alone, with the working bytes stated as zero.
    let bare = file.plan(WorkingBytes { scratch: 0, staging: 0, margin: 0 });
    assert_eq!(bare.total_bytes(), Ok(803_891));
}
