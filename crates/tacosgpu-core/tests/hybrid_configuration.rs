//! The configuration of a hybrid model, read in the directory of its file:
//! scenarios h03, h04 and h13 to h17 of features/hybrid.feature.
//!
//! Each record of fixtures/hybrid/configuration_*.tsv holds the keys and the
//! tensors of one model, then what scripts/hybrid_configuration.py computes
//! from them. A directory is rebuilt from a record without any payload.
#[path = "support/hybrid_record.rs"]
#[allow(dead_code)]
mod record;

use record::directory::{f32_value, integers, text, texts, u32_value, value, Directory};
use record::directory::{F32_ID, PTQ1_ID};
use record::{compare, computed, directory, kinds, numbers, read, rebuilt, refusal, sign_row};
use record::{signs, stored, truth, A, B, NAMES, PINNED, VALUES, WIDTHS};
use tacosgpu_core::GgufError;
use tacosgpu_core::ModelRefusal::{
    self, InvalidKey, KeysDisagree, MissingKey, NotRotated, RotatedName, SignsAbsent, SizeOverflow,
    TensorMismatch, TensorStorage, UnknownKey, UnknownTensor, UnsupportedArchitecture,
};

const COUNTS: [&str; 15] = [
    "qwen35.block_count",
    "qwen35.context_length",
    "qwen35.embedding_length",
    "qwen35.feed_forward_length",
    "qwen35.attention.head_count",
    "qwen35.attention.head_count_kv",
    "qwen35.attention.key_length",
    "qwen35.attention.value_length",
    "qwen35.rope.dimension_count",
    "qwen35.ssm.conv_kernel",
    "qwen35.ssm.state_size",
    "qwen35.ssm.group_count",
    "qwen35.ssm.time_step_rank",
    "qwen35.ssm.inner_size",
    "qwen35.full_attention_interval",
];
const EPSILON: &str = "qwen35.attention.layer_norm_rms_epsilon";
const FREQ_BASE: &str = "qwen35.rope.freq_base";
const SECTIONS: &str = "qwen35.rope.dimension_sections";
const ROTARY: &str = "qwen35.rope.dimension_count";
const VERSION: &str = "prism.hadamard.version";
const TIED: &str = "prism.hadamard.tied_output";
const BLOCK: &str = "prism.hadamard.block_size";
const TRANSFORM: &str = "prism.hadamard.transform";
const AXIS: &str = "prism.hadamard.axis";
const MODE: &str = "prism.hadamard.sign_mode";
const INVERSE: &str = "prism.hadamard.inverse_weight_names";
const GROUPED: &str = "prism.hadamard.gdn_v_grouped";
const TOKENS: &str = "tokenizer.ggml.tokens";
const LOOKUP: &str = "token_embd.weight";

/// The refusal of a small model after one edit of its directory.
fn after(record: &str, edit: impl FnOnce(&mut Directory)) -> Option<ModelRefusal> {
    let mut edited = directory(record);
    edit(&mut edited);
    refusal(&edited)
}

fn place(directory: &Directory, tensor: &str) -> usize {
    directory.tensors.iter().position(|found| found.name == tensor).expect("a tensor of the model")
}

#[test]
fn bdd_h03_configuration() {
    // Étant donné le répertoire des deux petits modèles hybrides et ceux
    // relevés dans les fichiers 2B, 4B, 9B et 2.5 27B
    for (name, record) in [("a", A), ("b", B)].into_iter().chain(PINNED) {
        let model = directory(record);
        if !record::addressable(record) {
            // A 32-bit machine cannot address the largest file: the reader of
            // directories says so, and nothing is read of it.
            assert_eq!(record::unreadable(&model), Some(GgufError::SizeOverflow), "{name}");
            assert!(usize::BITS < 64 && name == "27b", "{name}");
            continue;
        }
        assert_eq!(record::unreadable(&model), None, "{name}");
        // Quand je lis leur configuration
        read(&model, |configuration| {
            let configuration = configuration.unwrap_or_else(|why| panic!("{name}: {why}"));
            // Alors chaque chiffre est celui du relevé, bloc par bloc :
            // récurrent ou attention
            // Et la longueur des états et de la rangée de travail est celle
            // que le script Python calcule
            let lines = computed(&configuration, model.tensors.len(), record);
            compare(&lines, record).unwrap_or_else(|why| panic!("{name}: {why}"));
            assert!(lines.iter().filter(|line| line.starts_with("lengths\t")).count() >= 2);
            // A context of no token, or past the trained one, has no length.
            let trained = configuration.shape().trained_context();
            for requested in [0, trained + 1] {
                let out = ModelRefusal::ContextOutOfRange { requested, trained };
                assert_eq!(configuration.session_len(requested), Err(out), "{name}");
                assert_eq!(configuration.working_len(requested), Err(out), "{name}");
            }
        });
    }
    // The records are of both kinds of output table and of both versions.
    let outputs: Vec<&str> =
        PINNED.iter().map(|(_, record)| record::fields(record, "output")[0][0]).collect();
    assert!(outputs.contains(&LOOKUP) && outputs.contains(&"output.weight"), "{outputs:?}");
}

#[test]
fn bdd_h04_configuration_refused() {
    // Étant donné le répertoire d'un petit modèle hybride
    for record in [A, B] {
        assert_eq!(refusal(&directory(record)), None);
        // Quand une clé manque, change de type
        for key in COUNTS {
            assert_eq!(after(record, |d| d.remove(key)), Some(MissingKey(key)));
            let others =
                [text("4"), u32_value(0), value(10, &4_u64.to_le_bytes()), f32_value(0x4080_0000)];
            for other in others {
                // Alors la configuration est refusée et la clé est nommée
                assert_eq!(after(record, |d| d.set(key, other)), Some(InvalidKey(key)), "{key}");
            }
        }
        for key in [EPSILON, FREQ_BASE] {
            assert_eq!(after(record, |d| d.remove(key)), Some(MissingKey(key)));
            for other in
                [u32_value(1), text("1e-6"), f32_value(0x7fc0_0000), f32_value(0xbf80_0000)]
            {
                assert_eq!(after(record, |d| d.set(key, other)), Some(InvalidKey(key)), "{key}");
            }
        }
        // A base of 1 or less turns nothing; an epsilon of zero is a number as another.
        assert_eq!(
            after(record, |d| d.set(FREQ_BASE, f32_value(0x3f80_0000))),
            Some(InvalidKey(FREQ_BASE))
        );
        assert_eq!(after(record, |d| d.set(EPSILON, f32_value(0))), None);
        assert_eq!(after(record, |d| d.remove(TOKENS)), Some(MissingKey(TOKENS)));
        assert_eq!(after(record, |d| d.set(TOKENS, u32_value(512))), Some(InvalidKey(TOKENS)));
        for key in [VERSION, BLOCK, TRANSFORM, AXIS, MODE, NAMES, INVERSE, WIDTHS, VALUES] {
            assert_eq!(after(record, |d| d.remove(key)), Some(MissingKey(key)));
            let other = if [VERSION, BLOCK].contains(&key) { text("1") } else { u32_value(1) };
            assert_eq!(after(record, |d| d.set(key, other)), Some(InvalidKey(key)), "{key}");
        }
        for (key, other) in [
            (VERSION, u32_value(0)),
            (VERSION, u32_value(3)),
            (BLOCK, u32_value(0)),
            (BLOCK, u32_value(96)),
            (TRANSFORM, text("sylvester")),
            (AXIS, text("output")),
            (MODE, text("random")),
            (TIED, u32_value(1)),
            (GROUPED, text("true")),
            (NAMES, texts(&[])),
            (NAMES, integers(&[1])),
            (WIDTHS, texts(&["128"])),
            (VALUES, texts(&["1"])),
        ] {
            assert_eq!(after(record, |d| d.set(key, other)), Some(InvalidKey(key)), "{key}");
        }
        // ou qu'une clé inconnue de la famille du modèle ou de la rotation apparaît
        for key in [
            "qwen35.rope.scaling.type",
            "qwen35.attention.recurrent_layers",
            "qwen35.nextn_predict_layers",
            "qwen35.block_count.",
            "prism.hadamard.signs",
            "prism.other",
        ] {
            let pair = directory(record).pairs.len();
            assert_eq!(
                after(record, |d| d.set(key, u32_value(1))),
                Some(UnknownKey { pair }),
                "{key}"
            );
        }
        // A key of another family changes nothing.
        assert_eq!(after(record, |d| d.set("qwen3.block_count", u32_value(1))), None);
        assert_eq!(after(record, |d| d.set("general.name", text("x"))), None);
        for architecture in ["qwen3", "qwen35.", "Qwen35"] {
            let found = after(record, |d| d.set("general.architecture", text(architecture)));
            assert_eq!(found, Some(UnsupportedArchitecture));
        }
        assert_eq!(
            after(record, |d| d.remove("general.architecture")),
            Some(UnsupportedArchitecture)
        );
        // The reader of the dense models gives nothing for a hybrid file.
        assert_eq!(record::as_dense(&directory(record)), Some(UnsupportedArchitecture));
    }
    // se contredit
    let (heads, kv_heads) = ("qwen35.attention.head_count", "qwen35.attention.head_count_kv");
    let (key_length, value_length) =
        ("qwen35.attention.key_length", "qwen35.attention.value_length");
    let key_heads = "qwen35.ssm.group_count";
    let (value_heads, inner) = ("qwen35.ssm.time_step_rank", "qwen35.ssm.inner_size");
    for (key, number, pair) in [
        (value_length, 64, (key_length, value_length)),
        (kv_heads, 3, (heads, kv_heads)),
        (key_heads, 3, (key_heads, value_heads)),
        (inner, 129, (inner, value_heads)),
        (ROTARY, 34, (ROTARY, key_length)),
        (VERSION, 2, (VERSION, TIED)),
        (BLOCK, 256, (BLOCK, key_length)),
        (BLOCK, 512, (BLOCK, "qwen35.embedding_length")),
    ] {
        let found = after(A, |d| d.set(key, u32_value(number)));
        assert_eq!(found, Some(KeysDisagree(pair.0, pair.1)), "{key}");
    }
    assert_eq!(after(A, |d| d.set(TIED, truth(true))), Some(KeysDisagree(VERSION, TIED)));
    assert_eq!(after(A, |d| d.set(TIED, truth(false))), None);
    assert_eq!(after(B, |d| d.set(TIED, truth(false))), Some(KeysDisagree(VERSION, TIED)));
    assert_eq!(after(B, |d| d.remove(TIED)), Some(KeysDisagree(VERSION, TIED)));
    assert_eq!(after(B, |d| d.set(VERSION, u32_value(1))), Some(KeysDisagree(VERSION, TIED)));
    // Signs that a file says it does not have.
    assert_eq!(after(A, |d| d.set(MODE, text("identity"))), Some(KeysDisagree(MODE, WIDTHS)));
    let plain = |d: &mut Directory| {
        d.set(MODE, text("identity"));
        d.remove(WIDTHS);
    };
    assert_eq!(after(A, plain), Some(KeysDisagree(MODE, VALUES)));
    let plain = |d: &mut Directory| {
        d.set(MODE, text("identity"));
        d.remove(WIDTHS);
        d.remove(VALUES);
    };
    let mut without = directory(A);
    plain(&mut without);
    read(&without, |configuration| {
        let configuration = configuration.expect("a rotation without signs");
        assert!(!configuration.rotation().explicit());
        assert!([128, 256, 384]
            .iter()
            .all(|&width| configuration.rotation().signs(width).is_none()));
    });
    // The grouped order is read when it is written, and is not without it.
    for (written, grouped) in [(Some(true), true), (Some(false), false), (None, false)] {
        for record in [A, B] {
            let mut model = directory(record);
            match written {
                Some(order) => model.set(GROUPED, truth(order)),
                None => model.pairs.retain(|(key, _)| key != GROUPED),
            }
            read(&model, |configuration| {
                assert_eq!(configuration.unwrap().rotation().grouped(), grouped)
            });
        }
    }

    // Et un tenseur absent, d'une autre forme, stocké autrement ou inconnu
    // est nommé avec son bloc
    let outside =
        [("token_embd.weight", PTQ1_ID, vec![256, 512]), ("output_norm.weight", F32_ID, vec![256])];
    let outside = outside.into_iter().chain([("output.weight", PTQ1_ID, vec![256, 512])]);
    for (name, kind, dims) in outside {
        let named = |block| TensorMismatch { block, tensor: name };
        assert_eq!(after(A, |d| d.remove_tensor(name)), Some(named(None)), "{name}");
        let wider: Vec<u64> = dims.iter().map(|dim| dim + 128).collect();
        assert_eq!(after(A, |d| d.reshape(name, kind, &wider)), Some(named(None)), "{name}");
        assert_eq!(after(A, |d| d.reshape(name, kind, &[dims[0]; 3])), Some(named(None)), "{name}");
        let other = if kind == PTQ1_ID { F32_ID } else { PTQ1_ID };
        let stored = TensorStorage { block: None, tensor: name };
        assert_eq!(after(A, |d| d.reshape(name, other, &dims)), Some(stored), "{name}");
    }
    let model = directory(A);
    for tensor in model.tensors.iter().filter(|tensor| tensor.name.starts_with("blk.")) {
        let (block, name) = tensor.name["blk.".len()..].split_once('.').unwrap();
        let block = Some(block.parse::<usize>().unwrap());
        let full = tensor.name.as_str();
        let found = after(A, |d| d.remove_tensor(full));
        assert!(
            matches!(found, Some(TensorMismatch { block: b, tensor: t }) if b == block && t == name),
            "{full}"
        );
        let mut wider = tensor.dims.clone();
        *wider.last_mut().unwrap() += 128;
        let found = after(A, |d| d.reshape(full, tensor.kind, &wider));
        assert!(
            matches!(found, Some(TensorMismatch { block: b, tensor: t }) if b == block && t == name),
            "{full}"
        );
        let other = if tensor.kind == PTQ1_ID { F32_ID } else { 1 };
        let found = after(A, |d| d.reshape(full, other, &tensor.dims));
        assert!(
            matches!(found, Some(TensorStorage { block: b, tensor: t }) if b == block && t == name),
            "{full}"
        );
    }
    // The table of tokens of a tied model is its output table: it has no other.
    let extra = |name: &str, kind| {
        let name = name.to_string();
        move |d: &mut Directory| {
            d.tensors.push(record::directory::Tensor { name, kind, dims: vec![128] });
        }
    };
    let last = directory(B).tensors.len();
    for name in [
        "output.weight",
        "blk.4.attn_norm.weight",
        "blk.0.ffn_norm.weight",
        "blk.1.ssm_a",
        "blk.0.attn_q.weight",
        "blk.00.attn_norm.weight",
        "blk..attn_norm.weight",
        "other",
    ] {
        assert_eq!(after(B, extra(name, F32_ID)), Some(UnknownTensor { tensor: last }), "{name}");
    }

    // Et une table tournée sans rangée de signes de sa largeur est refusée
    let (widths, all) = (numbers(A, WIDTHS), signs(A));
    assert_eq!(widths, [128, 256, 384]);
    let without = |width: i32, absent: ModelRefusal| {
        let start: i32 = widths.iter().take_while(|&&found| found != width).sum();
        let kept: Vec<i32> = widths.iter().copied().filter(|&found| found != width).collect();
        let mut values = all.clone();
        values.drain(start as usize..(start + width) as usize);
        let found = after(A, |d| {
            d.set(WIDTHS, integers(&kept));
            d.set(VALUES, integers(&values));
        });
        assert_eq!(found, Some(absent), "{width}");
    };
    without(256, SignsAbsent { block: None, tensor: LOOKUP });
    without(384, SignsAbsent { block: Some(0), tensor: "ffn_down.weight" });
    without(128, SignsAbsent { block: Some(3), tensor: "attn_output.weight" });
    // comme un signe qui n'est ni +1 ni -1
    for (at, wrong) in [(0, 0), (300, 2), (767, -2), (5, i32::MIN), (128, 255)] {
        let mut values = all.clone();
        values[at] = wrong;
        assert_eq!(
            after(A, |d| d.set(VALUES, integers(&values))),
            Some(InvalidKey(VALUES)),
            "{wrong}"
        );
    }
}

#[test]
fn bdd_h13_rotated_names() {
    // Étant donné le répertoire d'un petit modèle hybride
    for record in [A, B] {
        let model = directory(record);
        let names: Vec<&str> = stored(record, NAMES).split(',').collect();
        let with = |names: &[&str]| after(record, |d| d.set(NAMES, texts(names)));
        assert_eq!(with(&names), None);
        // The order of the list is free.
        let reversed: Vec<&str> = names.iter().rev().copied().collect();
        assert_eq!(with(&reversed), None);
        // Quand la liste des poids tournés oublie une table ternaire
        for forgotten in [0, 7, names.len() - 1] {
            let mut shorter = names.clone();
            let name = shorter.remove(forgotten);
            // Alors la configuration est refusée et nomme le tenseur
            assert_eq!(with(&shorter), Some(NotRotated { tensor: place(&model, name) }), "{name}");
        }
        // en répète une
        let twice = [&names[..], &[names[3]][..]].concat();
        assert_eq!(with(&twice), Some(RotatedName { name: names.len() }));
        let mut twice = names.clone();
        twice[9] = names[2];
        assert_eq!(with(&twice), Some(RotatedName { name: 9 }));
        // nomme un tenseur absent ou un tenseur flottant
        for (at, other) in [
            (4, "blk.9.ffn_up.weight"),
            (0, "blk.0.attn_norm.weight"),
            (11, "output_norm.weight"),
            (2, ""),
            (5, "blk.0.ffn_up"),
        ] {
            let mut wrong = names.clone();
            wrong[at] = other;
            assert_eq!(with(&wrong), Some(RotatedName { name: at }), "{other}");
            let longer = [&names[..], &[other][..]].concat();
            assert_eq!(with(&longer), Some(RotatedName { name: names.len() }), "{other}");
        }
        // Et la table des tokens n'est acceptée que dans la liste des rotations inverses
        let longer = [&names[..], &[LOOKUP][..]].concat();
        assert_eq!(with(&longer), Some(RotatedName { name: names.len() }));
        assert_eq!(stored(record, INVERSE), LOOKUP);
        let inverses: [&[&str]; 5] =
            [&[], &[names[0]], &[LOOKUP, LOOKUP], &[LOOKUP, names[0]], &["token_embd"]];
        for inverse in inverses {
            let found = after(record, |d| d.set(INVERSE, texts(inverse)));
            assert_eq!(found, Some(InvalidKey(INVERSE)), "{inverse:?}");
        }
    }
    // The own output table of a model is a ternary table as another.
    let names: Vec<&str> =
        stored(A, NAMES).split(',').filter(|&name| name != "output.weight").collect();
    let found = after(A, |d| d.set(NAMES, texts(&names)));
    assert_eq!(found, Some(NotRotated { tensor: place(&directory(A), "output.weight") }));
}

/// The signs of one width as the record lists them, as values.
fn listed(widths: &[i32], all: &[i32], width: usize) -> Vec<f32> {
    let start: i32 = widths.iter().take_while(|&&found| found as usize != width).sum();
    all[start as usize..start as usize + width].iter().map(|&sign| sign as f32).collect()
}

#[test]
fn bdd_h14_sign_rows() {
    // Étant donné un fichier où deux rôles ont la même largeur et un fichier
    // où ils en ont deux
    let (widths, all) = (numbers(A, WIDTHS), signs(A));
    let mut apart = directory(A);
    // Model a with 16 value heads: what its recurrent blocks give is as wide
    // as the model, and no longer as what its attention mixes.
    apart.set("qwen35.ssm.time_step_rank", u32_value(16));
    apart.set("qwen35.ssm.inner_size", u32_value(256));
    for block in 0..3 {
        for (name, kind, dims) in [
            ("attn_qkv.weight", PTQ1_ID, [256, 384]),
            ("attn_gate.weight", PTQ1_ID, [256, 256]),
            ("ssm_out.weight", PTQ1_ID, [256, 256]),
            ("ssm_conv1d.weight", F32_ID, [4, 384]),
            ("ssm_alpha.weight", F32_ID, [256, 16]),
            ("ssm_beta.weight", F32_ID, [256, 16]),
        ] {
            apart.reshape(&format!("blk.{block}.{name}"), kind, &dims);
        }
        apart.reshape(&format!("blk.{block}.ssm_dt.bias"), F32_ID, &[16]);
        apart.reshape(&format!("blk.{block}.ssm_a"), F32_ID, &[16]);
    }
    // Quand je lis les rangées de signes
    for (model, mixed, inner) in [(directory(A), 128, 128), (apart, 128, 256)] {
        read(&model, |configuration| {
            let configuration = configuration.expect("a model with its signs");
            assert!(configuration.rotation().explicit());
            assert_eq!(configuration.attention().query_len(), mixed);
            assert_eq!(configuration.recurrent().inner_len(), inner);
            // Alors chaque rôle reçoit la rangée de sa largeur, partagée ou non
            for width in [256, mixed, inner, 384] {
                let row = sign_row(&configuration, width).expect("the signs of a width");
                assert_eq!(row, listed(&widths, &all, width), "{width}");
            }
            assert_eq!(sign_row(&configuration, 512), None);
        });
    }
    // The widths are listed in any order: the signs follow that order.
    let order = [384, 128, 256];
    let moved: Vec<i32> = order
        .iter()
        .flat_map(|&width| listed(&widths, &all, width as usize))
        .map(|sign| sign as i32)
        .collect();
    let mut model = directory(A);
    model.set(WIDTHS, integers(&order));
    model.set(VALUES, integers(&moved));
    read(&model, |configuration| {
        let configuration = configuration.expect("widths in another order");
        for width in [128, 256, 384] {
            assert_eq!(
                sign_row(&configuration, width),
                Some(listed(&widths, &all, width)),
                "{width}"
            );
        }
    });
    // Et une largeur répétée
    let with = |widths: &[i32], values: &[i32]| {
        after(A, |d| {
            d.set(WIDTHS, integers(widths));
            d.set(VALUES, integers(values));
        })
    };
    let longer = [&all[..], &all[..128]].concat();
    assert_eq!(with(&[128, 256, 384, 128], &longer), Some(InvalidKey(WIDTHS)));
    assert_eq!(with(&[128, 128, 256, 384], &longer), Some(InvalidKey(WIDTHS)));
    // A width that is no whole number of blocks, that is not one, or that no table has.
    for (wrong, count) in [(192, 192), (0, 0), (-128, 0), (512, 512), (1024, 1024)] {
        let longer = [&all[..], &vec![1; count][..]].concat();
        let found = with(&[128, 256, 384, wrong], &longer);
        assert_eq!(found, Some(InvalidKey(WIDTHS)), "{wrong}");
    }
    assert_eq!(with(&[], &[]), Some(InvalidKey(WIDTHS)));
    // ou un total de signes trop court ou trop long d'une valeur, est refusé
    assert_eq!(with(&widths, &all[..all.len() - 1]), Some(KeysDisagree(WIDTHS, VALUES)));
    assert_eq!(with(&widths, &[&all[..], &[1][..]].concat()), Some(KeysDisagree(WIDTHS, VALUES)));
    assert_eq!(with(&widths, &[]), Some(KeysDisagree(WIDTHS, VALUES)));
    assert_eq!(with(&widths, &all), None);
}

/// Model a with other heads and another trained context, and no signs: the
/// widths of its attention would need more signs than a test can write.
fn sized(head: u64, heads: u64, kv_heads: u64, context: u32) -> Directory {
    let mut model = directory(A);
    model.set(MODE, text("identity"));
    model.remove(WIDTHS);
    model.remove(VALUES);
    model.set("qwen35.context_length", u32_value(context));
    for (key, number) in [
        ("key_length", head),
        ("value_length", head),
        ("head_count", heads),
        ("head_count_kv", kv_heads),
    ] {
        model.set(&format!("qwen35.attention.{key}"), u32_value(number as u32));
    }
    model.reshape("blk.3.attn_q.weight", PTQ1_ID, &[256, 2 * head * heads]);
    model.reshape("blk.3.attn_k.weight", PTQ1_ID, &[256, head * kv_heads]);
    model.reshape("blk.3.attn_v.weight", PTQ1_ID, &[256, head * kv_heads]);
    model.reshape("blk.3.attn_output.weight", PTQ1_ID, &[head * heads, 256]);
    model.reshape("blk.3.attn_q_norm.weight", F32_ID, &[head]);
    model.reshape("blk.3.attn_k_norm.weight", F32_ID, &[head]);
    model
}

#[test]
fn bdd_h15_configuration_overflow() {
    // Étant donné un répertoire dont chaque dimension est permise seule
    let largest = (isize::MAX as u128) / 4;
    // What three recurrent blocks of model a keep, whatever the context.
    let recurrent = 3 * (3 * 256 + 8 * 16 * 16);
    let mut refused = 0;
    let mut cases =
        vec![(32_u64, 4_u64, 2_u64, 32_u32), (2048, 2, 2, 1 << 20), (2048, 2, 2, u32::MAX)];
    if usize::BITS == 64 {
        // A directory of this size is one that a 32-bit machine cannot even index.
        cases.extend([
            (1 << 28, 8, 8, u32::MAX),
            (1 << 30, 2, 1, 1 << 31),
            (1 << 30, 8, 8, 1 << 31),
        ]);
    }
    for (head, heads, kv_heads, context) in cases {
        read(&sized(head, heads, kv_heads, context), |configuration| {
            let configuration = configuration.expect("each dimension alone is one of a model");
            assert_eq!(configuration.attention().key_len() as u64, head * kv_heads);
            // Quand le produit des blocs, des têtes, des largeurs et du
            // contexte dépasse l'entier de la machine
            for requested in [1, context / 2, context] {
                let wanted = recurrent + 2 * u128::from(head * kv_heads) * u128::from(requested);
                let found = configuration.session_len(requested as usize);
                if wanted > largest {
                    // Alors la longueur des rangées est refusée par une erreur typée
                    // Et aucune longueur plus courte n'est proposée
                    assert_eq!(found, Err(SizeOverflow), "{head} {context}");
                    refused += 1;
                } else {
                    assert_eq!(found.map(|len| len as u128), Ok(wanted), "{head} {context}");
                }
            }
            assert!(configuration.working_len(1).is_ok());
        });
    }
    assert!(refused >= 2, "{refused} lengths refused");
    // Counts that the machine cannot multiply give no configuration at all.
    let state = ("qwen35.ssm.state_size", "qwen35.ssm.group_count");
    let heads = ("qwen35.attention.key_length", "qwen35.attention.head_count");
    // 65,536 value heads of 65,536 values: one more value than 32 bits count. A
    // machine that counts further finds that the declared size is another.
    let found = after(A, |d| {
        d.set(state.0, u32_value(1 << 16));
        d.set("qwen35.ssm.time_step_rank", u32_value(1 << 16));
        d.set(state.1, u32_value(1));
    });
    let declared = KeysDisagree("qwen35.ssm.inner_size", "qwen35.ssm.time_step_rank");
    assert_eq!(found, Some(if usize::BITS < 64 { SizeOverflow } else { declared }));
    let found = after(A, |d| {
        d.set(state.0, u32_value(u32::MAX));
        d.set(state.1, u32_value(u32::MAX));
    });
    assert_eq!(found, Some(SizeOverflow));
    let found = after(A, |d| {
        d.set(heads.0, u32_value(u32::MAX - 1));
        d.set("qwen35.attention.value_length", u32_value(u32::MAX - 1));
        d.set(heads.1, u32_value(u32::MAX - 1));
        d.set("qwen35.attention.head_count_kv", u32_value(u32::MAX - 1));
    });
    assert_eq!(found, Some(SizeOverflow));
}

#[test]
fn bdd_h16_block_kinds() {
    // Étant donné des répertoires qui déclarent des intervalles d'attention différents
    let of_a: &[(u32, u32)] = &[(4, 4), (4, 3), (5, 4), (4, 1), (3, 4), (4, 7), (7, 2), (1, 1)];
    let of_b: &[(u32, u32)] = &[(4, 2), (5, 2), (6, 3), (2, 5)];
    for (record, cases) in [(A, of_a), (B, of_b)] {
        for &(blocks, interval) in cases {
            // Alors il suit l'intervalle déclaré, dernier bloc compris même
            // si l'intervalle ne tombe pas juste
            let wanted: String =
                (1..=blocks).map(|block| if block % interval == 0 { 'A' } else { 'R' }).collect();
            let mut model = rebuilt(record, &wanted);
            model.set("qwen35.full_attention_interval", u32_value(interval));
            // Quand je lis le type de chaque bloc
            read(&model, |configuration| {
                let configuration = configuration.unwrap_or_else(|why| panic!("{wanted}: {why}"));
                assert_eq!(kinds(&configuration), wanted);
                let (shape, memory) = (configuration.shape(), configuration.recurrent());
                assert_eq!(shape.interval(), interval as usize);
                let of_attention = wanted.matches('A').count();
                let recurrent = wanted.len() - of_attention;
                assert_eq!(
                    (shape.attention_blocks(), shape.recurrent_blocks()),
                    (of_attention, recurrent)
                );
                // What a session keeps counts each block for its own kind.
                let memories = (memory.kernel() - 1) * memory.projected_len()
                    + memory.value_heads() * memory.state() * memory.state();
                let kept = recurrent * memories
                    + of_attention * 2 * configuration.attention().key_len() * 3;
                assert_eq!(configuration.session_len(3), Ok(kept), "{wanted}");
            });
            // Et un bloc dont les tenseurs sont ceux de l'autre type est refusé avec son numéro
            for block in 0..blocks as usize {
                let other = if wanted.as_bytes()[block] == b'A' { "R" } else { "A" };
                let swapped = [&wanted[..block], other, &wanted[block + 1..]].concat();
                let mut model = rebuilt(record, &swapped);
                model.set("qwen35.full_attention_interval", u32_value(interval));
                let found = refusal(&model);
                assert!(
                    matches!(found, Some(TensorMismatch { block: Some(b), .. }) if b == block),
                    "{swapped}: {found:?}"
                );
            }
        }
    }
    // A kind that the model has no block of needs no signs and no row to work in:
    // model a without a recurrent block, whose memory would give 512 values, then
    // without a block of attention, whose heads would mix 512.
    let mut model = rebuilt(A, "AAAA");
    model.set("qwen35.full_attention_interval", u32_value(1));
    model.set("qwen35.ssm.time_step_rank", u32_value(32));
    model.set("qwen35.ssm.inner_size", u32_value(512));
    read(&model, |configuration| {
        let configuration = configuration.expect("no recurrent block");
        assert_eq!(configuration.recurrent().inner_len(), 512);
        // 256, then the longer of 3 x 256 + 256 + 128 + 8 + 1 for the attention and of
        // 2 x 256 + 2 x 384 for the feed-forward layer. The recurrent rows would take 2320.
        assert_eq!(configuration.working_len(1), Ok(1536));
    });
    let mut model = rebuilt(A, "RRR");
    model.set("qwen35.attention.head_count", u32_value(16));
    read(&model, |configuration| {
        let configuration = configuration.expect("no block of attention");
        assert_eq!(configuration.attention().query_len(), 512);
        // 256, then the longer of 4 x 256 + 2 x 128 + 2 x 8 for the recurrence and of
        // 2 x 256 + 2 x 384 for the feed-forward layer. The rows of attention would take 2569.
        assert_eq!(configuration.working_len(1), Ok(1552));
    });
    // The pinned files: three recurrent blocks, then one of attention.
    for (name, record) in PINNED {
        let recorded = record::fields(record, "kinds")[0][1];
        assert!(
            recorded.len() % 4 == 0 && recorded.as_bytes().chunks(4).all(|four| four == b"RRRA"),
            "{name}"
        );
    }
}

#[test]
fn bdd_h17_position_sections() {
    // Étant donné un fichier qui découpe la rotation des positions en sections
    for (record, rotary) in [(A, 8), (B, 16), (PINNED[1].1, 64)] {
        read(&directory(record), |configuration| {
            let positions = configuration.expect("a model").positions();
            assert_eq!(positions.rotary(), rotary);
            // Quand un texte avance
            let mut tables = Vec::new();
            for line in record::fields(record, "table") {
                let mut table = vec![0.0; rotary];
                positions.write_table(line[0].parse().unwrap(), &mut table).unwrap();
                // Alors la table des positions est celle du relevé pour du texte
                assert_eq!(format!("fnv:{:016x}", record::words::fingerprint(&table)), line[1]);
                tables.push(table);
            }
            assert!(tables.len() >= 4 && tables[0].chunks(2).all(|pair| pair == [1.0, 0.0]));
            assert!(tables[1] != tables[2] && tables[1] != tables[0]);
            // A table is written in a row of its own length and in no other.
            for len in [rotary - 2, rotary + 2, 0] {
                assert!(positions.write_table(1, &mut vec![0.0; len]).is_err());
            }
        });
    }
    // Sections that leave pairs to the fourth position, which a text does not move.
    let table_of = |sections: [i32; 4]| {
        let mut model = directory(A);
        model.set(SECTIONS, integers(&sections));
        read(&model, |configuration| {
            let positions = configuration.expect("sections that cover the pairs").positions();
            assert_eq!(positions.sections(), sections.map(|section| section as usize));
            let mut table = vec![0.0; 8];
            positions.write_table(5, &mut table).unwrap();
            let turns: Vec<bool> = (0..4).map(|pair| positions.turns(pair)).collect();
            (table, turns)
        })
    };
    let (whole, turns) = table_of([2, 1, 1, 0]);
    assert_eq!(turns, [true; 4]);
    assert!(whole.chunks(2).all(|pair| pair != [1.0, 0.0]));
    for (sections, wanted) in [
        ([1, 1, 1, 1], [true, true, true, false]),
        ([0, 0, 0, 4], [false; 4]),
        ([4, 0, 0, 0], [true, false, false, true]),
        ([0, 4, 0, 0], [false, true, false, false]),
        ([0, 2, 2, 0], [false, true, true, false]),
    ] {
        let (table, turns) = table_of(sections);
        assert_eq!(turns, wanted, "{sections:?}");
        for (pair, moves) in wanted.into_iter().enumerate() {
            let still = [1.0, 0.0];
            let wanted = if moves { &whole[2 * pair..2 * pair + 2] } else { &still[..] };
            assert_eq!(&table[2 * pair..2 * pair + 2], wanted, "{sections:?}, pair {pair}");
        }
    }
    // Et des sections qui ne couvrent pas exactement la part tournante d'une tête sont refusées
    for sections in [[11, 11, 10, 0], [2, 1, 0, 0], [2, 1, 1, 1], [0, 0, 0, 0], [4, 4, 4, 4]] {
        let found = after(A, |d| d.set(SECTIONS, integers(&sections)));
        assert_eq!(found, Some(KeysDisagree(SECTIONS, ROTARY)), "{sections:?}");
    }
    assert_eq!(after(A, |d| d.set(ROTARY, u32_value(6))), Some(KeysDisagree(SECTIONS, ROTARY)));
    assert_eq!(after(A, |d| d.remove(SECTIONS)), Some(MissingKey(SECTIONS)));
    for other in [
        integers(&[2, 1, 1]),
        integers(&[2, 1, 1, 0, 0]),
        integers(&[-1, 2, 2, 1]),
        integers(&[5, -1, 0, 0]),
        texts(&["2", "1", "1", "0"]),
        u32_value(4),
        value(
            9,
            &[
                &4_u32.to_le_bytes()[..],
                &4_u64.to_le_bytes(),
                &[2, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
            ]
            .concat(),
        ),
    ] {
        assert_eq!(after(A, |d| d.set(SECTIONS, other)), Some(InvalidKey(SECTIONS)));
    }
    // A whole head may turn.
    let whole_head = after(A, |d| {
        d.set(ROTARY, u32_value(32));
        d.set(SECTIONS, integers(&[6, 5, 5, 0]));
    });
    assert_eq!(whole_head, None);
    // A head turns by pairs, over no more than its own values.
    assert_eq!(after(A, |d| d.set(ROTARY, u32_value(7))), Some(InvalidKey(ROTARY)));
    let found = after(A, |d| {
        d.set(ROTARY, u32_value(34));
        d.set(SECTIONS, integers(&[6, 6, 5, 0]));
    });
    assert_eq!(found, Some(KeysDisagree(ROTARY, "qwen35.attention.key_length")));
}
