//! What the engine knows of each chat template: one constant card for each.
//! The writer, the checks and the reading of an answer follow the card; none
//! of them names a template.

/// The layout of one chat template, for messages that are plain texts.
pub(super) struct Layout {
    /// The SHA-256 of the text of the template.
    pub(super) fingerprint: [u8; 32],
    /// Whether a text loses the white space of ASCII at its two ends.
    pub(super) trims: bool,
    /// Whether the text between two markers is cut as one, as the reference
    /// runtime of the file cuts it; if not, each role, each text and each run
    /// of line ends is cut alone.
    pub(super) joins: bool,
    /// Whether the conversation must hold a question, and take a system
    /// message in the first place alone.
    pub(super) ordered: bool,
    /// Whether an answer given without its thinking loses what stands before
    /// a `</think>` that it holds.
    pub(super) cuts_answers: bool,
    /// The sentence that leads the system turn, unless the thinking is
    /// refused. With one, a system turn that would be empty is not written.
    pub(super) instruction: Option<&'static str>,
    /// The thinking of the earlier answers.
    pub(super) past: PastThinking,
}

/// What a template writes of the thinking that an earlier answer carries.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PastThinking {
    /// It has no thinking: the answer opens with an empty think block.
    Absent,
    /// A think block for the answers after the last question, and nothing
    /// for those before it.
    SinceQuestion,
    /// A think block for every answer, empty if it carries no thinking.
    Always,
}

impl Layout {
    /// Whether an answer may think.
    pub(super) const fn thinks(&self) -> bool {
        !matches!(self.past, PastThinking::Absent)
    }

    /// Whether the next answer begins inside a think block. Where nothing is
    /// chosen, the templates that think open it.
    pub(super) fn opens_thinking(&self, think: Option<bool>) -> bool {
        self.thinks() && think != Some(false)
    }
}

/// The template of the Bonsai 1.7B file, 4,063 bytes, as docs/MODEL.md pins it.
pub(super) const PINNED_BONSAI: Layout = Layout {
    fingerprint: [
        0x30, 0xa7, 0x5d, 0x10, 0xe6, 0x0b, 0x57, 0xe2, 0xf2, 0x60, 0x42, 0x01, 0x63, 0xdd, 0x59,
        0x72, 0x0d, 0xac, 0xf9, 0xf6, 0x3b, 0x9a, 0x8d, 0xe0, 0x70, 0xd6, 0x5d, 0xd8, 0x0a, 0x7b,
        0x30, 0xf7,
    ],
    trims: false,
    joins: false,
    ordered: false,
    cuts_answers: true,
    instruction: None,
    past: PastThinking::Absent,
};

/// The template of the Ternary Bonsai 2 files of 2B, 4B and 9B, 7,756 bytes.
pub(super) const TERNARY_BONSAI_2: Layout = Layout {
    fingerprint: [
        0xa4, 0xae, 0xe8, 0xaf, 0xcf, 0x2e, 0x07, 0x11, 0x94, 0x2c, 0xf8, 0x48, 0x89, 0x9b, 0xe6,
        0x60, 0x16, 0xf8, 0xd1, 0x4a, 0x88, 0x9f, 0xf9, 0xed, 0xe0, 0x7b, 0xca, 0x09, 0x9c, 0x28,
        0xf7, 0x15,
    ],
    trims: true,
    joins: true,
    ordered: true,
    cuts_answers: true,
    instruction: None,
    past: PastThinking::SinceQuestion,
};

/// The template of the Ternary Bonsai 2.5 file of 27B, 8,952 bytes. Its
/// sentence is the one of the level of reasoning that it takes by itself.
pub(super) const TERNARY_BONSAI_2_5: Layout = Layout {
    fingerprint: [
        0xc3, 0xcf, 0x9e, 0x34, 0xab, 0xf4, 0xf9, 0xe3, 0x6c, 0x2d, 0x72, 0x16, 0x5a, 0xa9, 0xc1,
        0x32, 0xd3, 0xe2, 0xa7, 0x25, 0xb6, 0xc2, 0x58, 0x6a, 0xaa, 0x3a, 0x8a, 0xf9, 0xd7, 0xa8,
        0x10, 0x41,
    ],
    trims: true,
    joins: true,
    ordered: true,
    cuts_answers: false,
    instruction: Some(
        "Reasoning effort is set to xhigh. Please think carefully through the task, validate key \
         assumptions, consider plausible alternatives, and prioritize correctness, consistency, \
         and clarity in the final answer.",
    ),
    past: PastThinking::Always,
};
