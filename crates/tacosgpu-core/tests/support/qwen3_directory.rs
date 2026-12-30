//! The directory of a small dense Qwen3 model, written in memory without
//! tensor payloads, and the edits tests make to it.

/// GGML identifiers of the tensor types.
pub const F32_ID: u32 = 0;
pub const F16_ID: u32 = 1;
pub const Q1_ID: u32 = 41;
/// The ternary tables of the hybrid models.
#[allow(dead_code)]
pub const PTQ1_ID: u32 = 143;
/// The data section of the files written here is aligned as upstream does by default.
const ALIGNMENT: u64 = 32;

fn string(bytes: &[u8]) -> Vec<u8> {
    [&(bytes.len() as u64).to_le_bytes()[..], bytes].concat()
}

/// A metadata value: its type identifier, then its stored bytes.
pub fn value(kind: u32, stored: &[u8]) -> Vec<u8> {
    [&kind.to_le_bytes()[..], stored].concat()
}

/// A 32-bit float, given by its word. The memory tests write none.
#[allow(dead_code)]
pub fn f32_value(word: u32) -> Vec<u8> {
    value(6, &word.to_le_bytes())
}

pub fn u32_value(number: u32) -> Vec<u8> {
    value(4, &number.to_le_bytes())
}

pub fn text(content: &str) -> Vec<u8> {
    value(8, &string(content.as_bytes()))
}

/// A list of texts: element type 8, count, then each text with its length.
pub fn texts(items: &[&str]) -> Vec<u8> {
    let stored: Vec<u8> = items.iter().flat_map(|item| string(item.as_bytes())).collect();
    let head = [&8_u32.to_le_bytes()[..], &(items.len() as u64).to_le_bytes()].concat();
    value(9, &[head, stored].concat())
}

/// A list of 32-bit integers: element type 5.
pub fn integers(items: &[i32]) -> Vec<u8> {
    let stored: Vec<u8> = items.iter().flat_map(|item| item.to_le_bytes()).collect();
    let head = [&5_u32.to_le_bytes()[..], &(items.len() as u64).to_le_bytes()].concat();
    value(9, &[head, stored].concat())
}

#[derive(Clone)]
pub struct Tensor {
    pub name: String,
    pub kind: u32,
    pub dims: Vec<u64>,
}

impl Tensor {
    /// Payload size, as upstream computes it; wraps on sizes no file can have.
    fn byte_len(&self) -> u64 {
        let rest: u64 = self.dims.iter().skip(1).fold(1, |all, &dim| all.wrapping_mul(dim));
        let row = match self.kind {
            F32_ID => self.dims[0].wrapping_mul(4),
            F16_ID => self.dims[0].wrapping_mul(2),
            PTQ1_ID => (self.dims[0] / 128).wrapping_mul(28),
            _ => (self.dims[0] / 128).wrapping_mul(18),
        };
        row.wrapping_mul(rest)
    }
}

#[derive(Clone)]
pub struct Directory {
    pub pairs: Vec<(String, Vec<u8>)>,
    pub tensors: Vec<Tensor>,
}

impl Directory {
    /// Header, metadata pairs and tensor entries of a GGUF v3 file: no payload.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = b"GGUF".to_vec();
        out.extend_from_slice(&3_u32.to_le_bytes());
        out.extend_from_slice(&(self.tensors.len() as u64).to_le_bytes());
        out.extend_from_slice(&(self.pairs.len() as u64).to_le_bytes());
        for (key, stored) in &self.pairs {
            out.extend_from_slice(&string(key.as_bytes()));
            out.extend_from_slice(stored);
        }
        let mut offset = 0_u64;
        for tensor in &self.tensors {
            out.extend_from_slice(&string(tensor.name.as_bytes()));
            out.extend_from_slice(&(tensor.dims.len() as u32).to_le_bytes());
            for dim in &tensor.dims {
                out.extend_from_slice(&dim.to_le_bytes());
            }
            out.extend_from_slice(&tensor.kind.to_le_bytes());
            out.extend_from_slice(&offset.to_le_bytes());
            offset = offset.wrapping_add(tensor.byte_len().next_multiple_of(ALIGNMENT));
        }
        out
    }

    /// Replace the value under `key`, or add the pair.
    pub fn set(&mut self, key: &str, stored: Vec<u8>) {
        match self.pairs.iter_mut().find(|(name, _)| name == key) {
            Some(pair) => pair.1 = stored,
            None => self.pairs.push((key.into(), stored)),
        }
    }

    pub fn remove(&mut self, key: &str) {
        let before = self.pairs.len();
        self.pairs.retain(|(name, _)| name != key);
        assert_eq!(self.pairs.len() + 1, before, "{key}");
    }

    fn tensor(&mut self, name: &str) -> &mut Tensor {
        let found = self.tensors.iter_mut().find(|tensor| tensor.name == name);
        found.unwrap_or_else(|| panic!("no tensor {name}"))
    }

    pub fn reshape(&mut self, name: &str, kind: u32, dims: &[u64]) {
        let tensor = self.tensor(name);
        (tensor.kind, tensor.dims) = (kind, dims.to_vec());
    }

    pub fn rename_tensor(&mut self, name: &str, new: &str) {
        self.tensor(name).name = new.into();
    }

    pub fn remove_tensor(&mut self, name: &str) {
        self.tensor(name);
        self.tensors.retain(|tensor| tensor.name != name);
    }
}

/// Two blocks, 256 wide, 2 KV heads, keys of 64 and values of 32, 5 tokens,
/// trained for 4096 tokens of context. Tensor payloads: 17,332 bytes.
pub fn model() -> Directory {
    let tensor =
        |name: &str, kind, dims: &[u64]| Tensor { name: name.into(), kind, dims: dims.to_vec() };
    let mut tensors = vec![
        tensor("output_norm.weight", F32_ID, &[256]),
        tensor("token_embd.weight", Q1_ID, &[256, 5]),
    ];
    for block in 0..2 {
        tensors.extend([
            tensor(&format!("blk.{block}.attn_k.weight"), Q1_ID, &[256, 128]),
            tensor(&format!("blk.{block}.attn_k_norm.weight"), F16_ID, &[64]),
            tensor(&format!("blk.{block}.attn_norm.weight"), F32_ID, &[256]),
            tensor(&format!("blk.{block}.attn_v.weight"), Q1_ID, &[256, 64]),
        ]);
    }
    let pairs = [
        ("general.architecture", text("qwen3")),
        ("general.name", text("Synthetic")),
        ("qwen3.block_count", u32_value(2)),
        ("qwen3.context_length", u32_value(4096)),
        ("qwen3.embedding_length", u32_value(256)),
        ("qwen3.attention.head_count", u32_value(4)),
        ("qwen3.attention.head_count_kv", u32_value(2)),
        ("qwen3.attention.key_length", u32_value(64)),
        ("qwen3.attention.value_length", u32_value(32)),
        ("tokenizer.ggml.model", text("gpt2")),
        ("tokenizer.ggml.tokens", texts(&["a", "bc", "", "é", "日本"])),
        ("tokenizer.ggml.token_type", integers(&[1, 1, 3, 1, 1])),
        ("tokenizer.ggml.merges", texts(&["a b", "b c"])),
        ("tokenizer.ggml.eos_token_id", u32_value(2)),
        ("tokenizer.ggml.add_bos_token", value(7, &[0])),
        ("tokenizer.chat_template", text("{{x}}")),
        ("tokenizer_extra", u32_value(9)),
    ];
    Directory { pairs: pairs.map(|(key, stored)| (key.into(), stored)).to_vec(), tensors }
}
