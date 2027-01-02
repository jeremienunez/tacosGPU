//! TacosGPU experimental dependency-free kernel core.
//! The internal `PackedMatrix` formats are NOT GGUF quantization identifiers.
//! `Gguf` reads the directory of a GGUF v3 file; `Q1Matrix` views a Q1_0 payload and
//! `Ptq1Matrix` a PTQ1_0 payload, the ternary format of the hybrid models.
//! `ModelBytes` counts, from that directory, the bytes that a model file fixes;
//! `HybridBytes` those of a hybrid file.
//! `rms_norm_f32`, `swiglu_f32`, `softmax_f32` and `add_f32` are the operators of the
//! reference path on one row of values; `sqrt_f32` and `exp_f32` serve them.
//! `embedding_f32` reads the rows of tokens; `RotaryPositions` writes the table of a
//! position and `rope_f32` rotates by it; `ln_f32`, `sin_f32` and `cos_f32` serve them.
//! `GroupedAttention` gives what one token takes from the tokens that it sees.
//! `ModelConfiguration` reads these figures in the directory of a model file.
//! `HybridConfiguration` reads those of a hybrid file: the kind of each block, the
//! rotation folded into its ternary tables, the positions of a text and the lengths.
//! `ModelWeights` gives the weights of that file as the views that the operators read.
//! `BlockWeights::advance` takes one token through one block, with the working row that
//! `ModelConfiguration::block_working_len` counts; `ModelWeights::write_scores` gives the
//! scores of the output.
//! `Tokenizer` reads the vocabulary of that file and gives the tokens of a text; the
//! caller lends the row that it keeps and the row in which it merges.
//! `KvCache` keeps the keys and the values of the tokens of a text in a row of the
//! caller; `ModelWeights::advance` takes a token through every block.
//! `ChatTemplate` knows the chat template of that file and writes a conversation as
//! tokens; `JoinedText` joins the parts of a text before it is cut, and `TextOut` gives
//! the bytes of the tokens that come out as whole characters.
//! `Half` is a number of the KV cache in 16 bits; `KvLayout` counts what a text takes in a
//! format, and `KvRoom` is where a session of either family keeps it.
//! `Greedy` chooses the best-scoring token and feeds it back into a bounded cache.
#![no_std]
#![forbid(unsafe_code)]

mod attention;
mod block;
mod conversation;
mod elementary;
mod gguf;
mod hybrid;
mod hybrid_session;
mod kv;
mod matrix;
mod memory;
mod mixer;
mod model;
mod operators;
mod positions;
mod ptq1;
mod q1;
mod session;
mod settings;
mod text;
mod tokenizer;
pub use attention::GroupedAttention;
pub use block::projection::{Projection, ProjectionKind};
pub use conversation::{
    sha256, ChatTemplate, Conversation, ConversationRefusal, Message, ReplyOut, ReplyPart,
    ReplyPiece, Role,
};
pub use elementary::{cos_f32, exp_f32, ln_f32, sin_f32, sqrt_f32};
pub use gguf::{
    Gguf, GgufArray, GgufError, GgufLimits, GgufMetadata, GgufStrings, GgufTensor, GgufTensorType,
    GgufTensors, GgufType, GgufValue, GGUF_DEFAULT_ALIGNMENT, GGUF_MAX_KEY_BYTES,
    GGUF_MAX_NAME_BYTES, GGUF_MAX_RANK, GGUF_VERSION,
};
pub use hybrid::{
    BlockKind, HybridConfiguration, HybridShape, HybridWeights, RecurrentShape, Rotation,
    StopTokens, TextPositions,
};
pub use hybrid_session::{GreedyRequest, HybridGreedy, HybridSession};
pub use kv::{
    ClosedPages, HadamardMix, Half, KvLayout, KvLevels, KvMix, KvPage, KvRoom, MatrixMix,
};
pub use matrix::{ActivationBlock, Format, PackedMatrix, GROUP_SIZE};
pub use memory::{
    HybridBytes, KvStorage, MemoryPlan, ModelBytes, ModelRefusal, ModelShape, SessionLayout,
    SessionRows, WorkingBytes,
};
pub use mixer::{
    causal_conv_f32, gate_f32, recurrence_f32, recurrence_rates_f32, silu_f32, unit_f32,
    Activation, AttentionRows, AttentionWeights, BySums, Direct, FeedForward, Floats, HybridBlock,
    Mixer, MixerWeights, RecurrentRows, RecurrentWeights, TableProduct,
};
pub use model::{BlockWeights, Gains, ModelConfiguration, ModelWeights};
pub use operators::{
    add_f32, embedding_f32, fold_f32, int8_groups, int8_round_f32, rms_norm_f32, rope_f32,
    softmax_f32, swiglu_f32, unfold_f32, SignRow,
};
pub use positions::{RotaryPositions, RotaryScaling};
pub use ptq1::{Ptq1Matrix, PTQ1_BYTES, PTQ1_SUMS, PTQ1_WEIGHTS};
pub use q1::{Q1Matrix, Q1_BYTES, Q1_WEIGHTS};
pub use session::{greedy_token, GenerationStep, Greedy, KvCache};
pub use text::{JoinedText, TextOut, TextRefusal};
pub use tokenizer::{
    character_class, is_combining_mark, text_pieces, text_pieces_as, CharacterClass, Markers,
    MergeFault, TextCut, TextPieces, TokenKind, Tokenizer, TokenizerRefusal, TokenizerRows,
};

/// Typed failures: no allocation or panic is necessary on malformed input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Cancelled,
    InvalidShape,
    RowOutOfRange,
    SizeOverflow,
    InvalidLength,
    InvalidCode,
    InvalidPadding,
    InvalidScale,
    InvalidEpsilon,
    InvalidFrequency,
    NonFiniteInput,
    NonFiniteOutput,
    ContextFull { context: usize },
    InsufficientMemory { required: usize, budget: usize },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
pub use settings::{
    setting, Bound, Limits, Request, Resolved, Setting, SettingKind, SettingRefusal, Standing,
    Value, CONTRADICTIONS, REQUIREMENTS, SETTINGS, SETTINGS_LEN,
};
