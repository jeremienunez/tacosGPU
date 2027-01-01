//! The figures of a hybrid file that the kernels follow, counted on 64 bits.
use tacosgpu_core::HybridConfiguration;

/// Every figure, under the name that the core gives it.
#[derive(Debug, Clone, Copy)]
pub struct Figures {
    pub embedding: u64,
    pub feed_forward: u64,
    pub vocabulary: u64,
    pub trained_context: u64,
    pub epsilon: f32,
    /// The attention: its heads, the values of one, those that turn, and the scale of a score.
    pub heads: u64,
    pub key_value_heads: u64,
    pub head: u64,
    pub rotary: u64,
    pub scale: f32,
    /// The rows of the table of queries: the queries of every head, then their gates.
    pub query_rows: u64,
    /// The recurrent blocks: taps of the convolution, heads, the values of one, a projection.
    pub taps: u64,
    pub state: u64,
    pub key_heads: u64,
    pub value_heads: u64,
    pub projected: u64,
    pub inner: u64,
    /// The rotation: the values that it turns together, how the output tables of the recurrent
    /// blocks are laid, and whether the table of the tokens gives the scores too.
    pub fold: u64,
    pub grouped: bool,
    pub tied: bool,
}

impl Figures {
    /// What the configuration of a file says.
    pub fn of(file: &HybridConfiguration<'_>) -> Self {
        let (shape, attention) = (file.shape(), file.attention());
        let (recurrent, rotation) = (file.recurrent(), file.rotation());
        Self {
            embedding: shape.embedding() as u64,
            feed_forward: shape.feed_forward() as u64,
            vocabulary: shape.vocabulary() as u64,
            trained_context: shape.trained_context() as u64,
            epsilon: file.rms_epsilon(),
            heads: attention.heads() as u64,
            key_value_heads: attention.kv_heads() as u64,
            head: attention.head() as u64,
            rotary: file.positions().rotary() as u64,
            scale: attention.scale(),
            query_rows: file.query_rows() as u64,
            taps: recurrent.kernel() as u64,
            state: recurrent.state() as u64,
            key_heads: recurrent.key_heads() as u64,
            value_heads: recurrent.value_heads() as u64,
            projected: recurrent.projected_len() as u64,
            inner: recurrent.inner_len() as u64,
            fold: rotation.block() as u64,
            grouped: rotation.grouped(),
            tied: rotation.tied_output(),
        }
    }
}
