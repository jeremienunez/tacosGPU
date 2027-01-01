//! Files of other sizes, from the records of the small models: a test changes some figures, and
//! every tensor follows them, as the core wants before it reads a file.
use super::pinned_models::{dense, hybrid, of_dense, of_hybrid};
use std::collections::BTreeMap;
use tacosgpu_gpu::Model;

const TOKENS: &str = "tokenizer.ggml.tokens";
/// The rotation of a file that has no signs of its own.
const MODE: &str = "prism.hadamard.sign_mode";

/// The figures that a test changes, each by its key without its family.
pub type Changed<'a> = &'a [(&'a str, u32)];

/// The whole numbers of a record by their keys, without the family, and those of a test.
fn figures(keys: Vec<Vec<&str>>, family: &str, changed: Changed<'_>) -> BTreeMap<String, u32> {
    let numbers = keys.into_iter().filter_map(|key| {
        let name = match (key[0], key[1]) {
            (TOKENS, _) => "tokens",
            (name, "UINT32") => name.strip_prefix(family)?,
            _ => return None,
        };
        Some((name.to_owned(), key[2].parse().expect("a whole number")))
    });
    let mut all: BTreeMap<String, u32> = numbers.collect();
    for &(name, value) in changed {
        assert!(all.insert(name.to_owned(), value).is_some(), "the record has no {name}");
    }
    all
}

/// The name of a tensor without its block.
fn short(name: &str) -> &str {
    let inside = name.strip_prefix("blk.").and_then(|rest| rest.split_once('.'));
    inside.map_or(name, |(_, name)| name)
}

/// Gives `with` the hybrid model of a record once these figures are changed. The lengths that
/// follow from them do.
pub fn with_hybrid<R>(record: &str, changed: Changed<'_>, with: impl FnOnce(&dyn Model) -> R) -> R {
    use hybrid::directory::{text, texts, u32_value};
    let mut all = figures(hybrid::fields(record, "key"), "qwen35.", changed);
    all.insert("attention.value_length".into(), all["attention.key_length"]);
    all.insert("ssm.inner_size".into(), all["ssm.state_size"] * all["ssm.time_step_rank"]);
    let figure = |name: &str| u64::from(all[name]);
    let (wide, inside) = (figure("embedding_length"), figure("feed_forward_length"));
    let (tokens, head) = (figure("tokens"), figure("attention.key_length"));
    let mixed = figure("attention.head_count") * head;
    let (state, heads) = (figure("ssm.state_size"), figure("ssm.time_step_rank"));
    let (taps, inner) = (figure("ssm.conv_kernel"), figure("ssm.inner_size"));
    let projected = 2 * figure("ssm.group_count") * state + inner;
    let mut directory = hybrid::directory(record);
    directory.set(TOKENS, texts(&vec![""; tokens as usize]));
    for (name, value) in all.iter().filter(|(name, _)| *name != "tokens") {
        directory.set(&format!("qwen35.{name}"), u32_value(*value));
    }
    directory.set(MODE, text("identity"));
    directory.remove(hybrid::WIDTHS);
    directory.remove(hybrid::VALUES);
    for tensor in &mut directory.tensors {
        tensor.dims = match short(&tensor.name) {
            "token_embd.weight" | "output.weight" => vec![wide, tokens],
            "attn_norm.weight" | "post_attention_norm.weight" | "output_norm.weight" => vec![wide],
            "attn_q.weight" => vec![wide, 2 * mixed],
            "attn_k.weight" | "attn_v.weight" => {
                vec![wide, figure("attention.head_count_kv") * head]
            }
            "attn_q_norm.weight" | "attn_k_norm.weight" => vec![head],
            "attn_output.weight" => vec![mixed, wide],
            "ffn_gate.weight" | "ffn_up.weight" => vec![wide, inside],
            "ffn_down.weight" => vec![inside, wide],
            "attn_qkv.weight" => vec![wide, projected],
            "attn_gate.weight" => vec![wide, inner],
            "ssm_alpha.weight" | "ssm_beta.weight" => vec![wide, heads],
            "ssm_conv1d.weight" => vec![taps, projected],
            "ssm_a" | "ssm_dt.bias" => vec![heads],
            "ssm_norm.weight" => vec![state],
            "ssm_out.weight" => vec![inner, wide],
            other => panic!("the size of {other} is not known"),
        };
    }
    of_hybrid(&directory, with)
}

/// The same for the small model of the first family.
pub fn with_dense<R>(changed: Changed<'_>, with: impl FnOnce(&dyn Model) -> R) -> R {
    use dense::directory::{texts, u32_value};
    let mut all = figures(dense::fields(dense::SMALL, "key"), "qwen3.", changed);
    all.insert("attention.value_length".into(), all["attention.key_length"]);
    let figure = |name: &str| u64::from(all[name]);
    let (wide, inside) = (figure("embedding_length"), figure("feed_forward_length"));
    let (tokens, head) = (figure("tokens"), figure("attention.key_length"));
    let queries = figure("attention.head_count") * head;
    let mut directory = dense::directory(dense::SMALL);
    directory.set(TOKENS, texts(&vec![""; tokens as usize]));
    for (name, value) in all.iter().filter(|(name, _)| *name != "tokens") {
        directory.set(&format!("qwen3.{name}"), u32_value(*value));
    }
    for tensor in &mut directory.tensors {
        tensor.dims = match short(&tensor.name) {
            "token_embd.weight" => vec![wide, tokens],
            "attn_norm.weight" | "ffn_norm.weight" | "output_norm.weight" => vec![wide],
            "attn_q.weight" => vec![wide, queries],
            "attn_k.weight" | "attn_v.weight" => {
                vec![wide, figure("attention.head_count_kv") * head]
            }
            "attn_q_norm.weight" | "attn_k_norm.weight" => vec![head],
            "attn_output.weight" => vec![queries, wide],
            "ffn_gate.weight" | "ffn_up.weight" => vec![wide, inside],
            "ffn_down.weight" => vec![inside, wide],
            other => panic!("the size of {other} is not known"),
        };
    }
    of_dense(&directory, with)
}
