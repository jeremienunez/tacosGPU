//! Every kernel of this family, each written once.
use super::arena::SCORES;
use super::figures::Figures;
use super::given::Given;
use super::shader::Shader;
use super::tables::Table;
use crate::kernel::{Attention, Constant, Entry, Rule, WORD};
use crate::plan::{Choices, PlanRefusal, Setting};
use tacosgpu_core::Activation;

/// The lanes of a group, by the work that they share.
const MIDDLE: u64 = 64;
const WIDE: u64 = 128;
/// The values that a lane rounds at once, those that share a scale, and those of a group.
const TOGETHER: u64 = 4;
const UNIT: u64 = 32;
const ROUNDED: u64 = MIDDLE * TOGETHER;
/// The lanes that may share one row of a table.
const LANES: [u64; 2] = [4, 16];
/// The groups of a product go along one axis up to this many, then by rows of 256.
const AXIS: u64 = 512;
const ROW: u64 = 256;

const STATE: &str = "state";
const PRODUCTS: &str = "products";

use Constant::{Count, Float};

/// The figures of a file, and the choices that its kernels follow.
#[derive(Debug, Clone, Copy)]
pub struct Kernels {
    figures: Figures,
    context: u64,
    lanes: u64,
    integer: bool,
}

impl Kernels {
    /// The kernels for these choices. Refuses a choice that they do not take.
    pub fn new(figures: Figures, choices: &Choices) -> Result<Self, PlanRefusal> {
        let integer = match choices.activation {
            Activation::Float => false,
            Activation::Int8 { group } if group as u64 == UNIT => true,
            Activation::Int8 { .. } => {
                let takes = format!("{UNIT} values to a scale");
                return Err(PlanRefusal::value(Setting::ACTIVATION_GROUP, takes));
            }
        };
        if !LANES.contains(&choices.lanes) {
            let takes = LANES.map(|lanes| lanes.to_string()).join(" or ");
            return Err(PlanRefusal::value(Setting::LANES, takes + " lanes to a row"));
        }
        Ok(Self { figures, context: choices.context, lanes: choices.lanes, integer })
    }

    /// One group of `lanes` lanes that share `shared` values. What differs follows.
    fn shader(&self, name: &'static str, given: Given, lanes: u64, shared: u64) -> Shader {
        Shader {
            name,
            entry: Entry { file: STATE, name },
            lanes,
            memory: shared * WORD,
            constants: Vec::new(),
            groups: [1, 1],
            sizes: Vec::new(),
            given,
        }
    }

    /// The row of the token.
    pub fn embed(&self, given: Given) -> Shader {
        let Figures { embedding, vocabulary, .. } = self.figures;
        Shader {
            constants: vec![("WIDTH", Count(embedding)), ("VOCABULARY", Count(vocabulary))],
            groups: [embedding.div_ceil(MIDDLE), 1],
            ..self.shader("embed", given, MIDDLE, 0)
        }
    }

    /// The norm before the attention, or the last one: the first gains that are given.
    pub fn attention_norm(&self, given: Given) -> Shader {
        Shader { constants: self.norm(), ..self.shader("attNorm", given, WIDE, WIDE) }
    }

    /// The norm before the feed-forward layer: the gains that follow those of the heads.
    pub fn feed_forward_norm(&self, given: Given) -> Shader {
        Shader { constants: self.norm(), ..self.shader("ffnNorm", given, WIDE, WIDE) }
    }

    fn norm(&self) -> Vec<(&'static str, Constant)> {
        let Figures { embedding, head, epsilon, .. } = self.figures;
        vec![("WIDTH", Count(embedding)), ("HEAD", Count(head)), ("EPSILON", Float(epsilon))]
    }

    /// `values` activations made ready for a table, by the rule of the plan.
    pub fn pack(&self, given: Given, values: u64) -> Shader {
        // The largest value of each four, the bytes and the planes, then a sum and a scale for
        // each unit of 32 values.
        let shared = 3 * MIDDLE + 2 * ROUNDED / UNIT;
        let (name, shared) = if self.integer { ("quantize", shared) } else { ("prepareF32", 0) };
        Shader {
            entry: Entry { file: PRODUCTS, name },
            groups: [values / ROUNDED, 1],
            sizes: vec![("the values that a table takes", values, Rule::MultipleOf(ROUNDED))],
            ..self.shader(name, given, MIDDLE, shared)
        }
    }

    /// A table multiplied by the activations that are ready.
    pub fn product(&self, given: Given, table: &Table) -> Shader {
        // Two rows of the table share the lanes of a group.
        let count = (table.rows * self.lanes).div_ceil(2 * MIDDLE);
        Shader {
            entry: Entry { file: PRODUCTS, name: "product" },
            constants: vec![
                ("ROWS", Count(table.rows)),
                ("WIDTH", Count(table.width)),
                ("MODE", Count(table.goal as u64)),
                ("LANES", Count(self.lanes)),
                ("INTEGER", Count(u64::from(self.integer))),
            ],
            groups: if count > AXIS { [ROW, count.div_ceil(ROW)] } else { [count, 1] },
            ..self.shader(table.name, given, MIDDLE, 2 * MIDDLE)
        }
    }

    /// The queries and the keys normalized and turned, then the keys and the values kept.
    pub fn rotate(&self, given: Given) -> Shader {
        let Figures { heads, key_value_heads, head, .. } = self.figures;
        let mut constants = self.norm();
        constants.extend([("HEADS", Count(heads)), ("KEY_HEADS", Count(key_value_heads))]);
        let dimension = "the values of a head of attention";
        Shader {
            constants,
            groups: [heads + key_value_heads, 1],
            sizes: vec![
                (dimension, head, Rule::PowerOfTwo),
                (dimension, head, Rule::AtLeast(2)),
                (dimension, head, Rule::AtMost(WIDE)),
            ],
            ..self.shader("rotate", given, MIDDLE, WIDE)
        }
    }

    /// What the token takes from those that it sees.
    pub fn attention(&self, given: Given) -> Attention<Shader> {
        let Figures { heads, key_value_heads, head, scale, .. } = self.figures;
        let (count, places) = (("HEADS", Count(heads)), ("CONTEXT", Count(self.context)));
        let values =
            vec![("HEAD", Count(head)), count, ("KEY_HEADS", Count(key_value_heads)), places];
        let scaled = [values.clone(), vec![("SCALE", Float(scale))]].concat();
        let kernel = |name, constants, shared| Shader {
            constants,
            groups: [heads, 1],
            ..self.shader(name, given, WIDE, shared)
        };
        Attention {
            whole: kernel("attention", scaled.clone(), 2 * WIDE),
            score: kernel("score", scaled, WIDE),
            share: kernel("share", vec![count, places], WIDE),
            mix: kernel("mix", values, 0),
        }
    }

    /// The best of each 512 scores.
    pub fn shortlist(&self, given: Given) -> Shader {
        let vocabulary = self.figures.vocabulary;
        Shader {
            constants: vec![("VOCABULARY", Count(vocabulary))],
            groups: [vocabulary.div_ceil(SCORES), 1],
            ..self.shader("shortlist", given, WIDE, WIDE)
        }
    }

    /// The best of them all: the next token.
    pub fn choose(&self, given: Given) -> Shader {
        let count = self.figures.vocabulary.div_ceil(SCORES);
        Shader {
            constants: vec![("GROUPS", Count(count))],
            ..self.shader("choose", given, WIDE, WIDE)
        }
    }

    /// On to the next token, which is known.
    pub fn advance(&self, given: Given) -> Shader {
        self.shader("advance", given, 1, 0)
    }
}
