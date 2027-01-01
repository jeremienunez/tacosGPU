//! The blocks of a hybrid on the processor, beside the calls of a card: every row that a kernel
//! leaves is held to the one that the processor makes.
//!
//! The processor computes stage by stage, as a whole block does. Its rows are turned but not
//! rounded: each one is rounded here, with the levels of the card where a tie allows them.
use super::follow::{Follow, Wrong};
use super::small_files::hybrid;
use super::Machine;
use std::collections::VecDeque;
use tacosgpu_core::{
    add_f32, fold_f32, greedy_token, rms_norm_f32, swiglu_f32, Activation, AttentionRows,
    AttentionWeights, Direct, Error, FeedForward, HybridWeights, Mixer, MixerWeights, Ptq1Matrix,
    RecurrentRows, RecurrentWeights, TableProduct,
};

/// The rows of words of a packed block.
const PACKED: usize = 9;
/// The binding that holds the keys and values.
const KV: u32 = 6;

/// What the next table is, and where the card leaves what it gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table {
    /// A table whose row is rounded already. Its values take the place of this row.
    Left(&'static str),
    /// The last table of a stage: its values are added to the row of the token.
    Added,
    /// The tables of the feed-forward layer: what opens, what is opened, then back.
    Gate,
    Up,
    Down,
    /// The table of the scores.
    Scores,
}

/// The processor, as the product that it asks for at each table.
pub struct Steps<'f, 's, 'm, M: Machine> {
    pub follow: Follow<'s, 'm, M>,
    weights: &'f HybridWeights<'f, 'f>,
    /// The tables to come.
    tables: VecDeque<Table>,
    /// The row of the token after what was added to it, and the one that the tables take.
    state: Vec<f32>,
    taken: Vec<f32>,
    gates: Vec<f32>,
    /// What each block remembers.
    memories: Vec<Vec<f32>>,
    /// The places of a piece of the keys and values, and those of the whole context.
    piece: usize,
    context: usize,
    /// The first kernel that is out of bounds.
    wrong: Option<Wrong>,
}

/// The values of a row that a stage computes in.
fn rows(len: Option<usize>) -> Vec<f32> {
    vec![0.0; len.expect("a length")]
}

/// A row of `kept` values for each channel, channel after channel, from one that goes token after
/// token: a card keeps the convolution the first way, the processor the second.
pub fn by_channel(memory: &[f32], channels: usize) -> Vec<f32> {
    let kept = memory.len() / channels;
    (0..memory.len()).map(|at| memory[at % kept * channels + at / kept]).collect()
}

impl<'f, 's, 'm, M: Machine> Steps<'f, 's, 'm, M> {
    /// Beside the calls of `follow`, for a context of `context` places held by pieces of `piece`.
    pub fn new(
        follow: Follow<'s, 'm, M>,
        weights: &'f HybridWeights<'f, 'f>,
        [context, piece]: [usize; 2],
    ) -> Self {
        let shape = weights.configuration().shape();
        let memory = |block| hybrid::memory(weights, block, context);
        Self {
            follow,
            weights,
            tables: VecDeque::new(),
            state: vec![0.0; shape.embedding()],
            taken: Vec::new(),
            gates: Vec::new(),
            memories: (0..shape.blocks()).map(memory).collect(),
            piece,
            context,
            wrong: None,
        }
    }

    /// What a stage of the processor says, or the kernel that was found wrong inside it.
    fn done<T>(&mut self, stage: Result<T, Error>) -> Result<T, Wrong> {
        stage.map_err(|why| self.wrong.take().unwrap_or_else(|| format!("the processor: {why}")))
    }

    /// The row of the token once normalized, by the gains that `write` gives.
    fn normed(&self, write: impl Fn(&mut [f32]) -> Result<(), Error>) -> Vec<f32> {
        let (mut row, mut gain) = (self.state.clone(), vec![0.0; self.state.len()]);
        write(&mut gain).expect("one gain for each value");
        rms_norm_f32(&mut row, &gain, self.weights.configuration().rms_epsilon()).expect("finite");
        row
    }

    /// The row `turned` of the processor, held to the card, then rounded as the card did.
    fn round(&mut self, turned: &[f32]) -> Result<Vec<f32>, Wrong> {
        self.follow.call("fold")?;
        self.follow.row("turned", 0, turned)?;
        self.follow.rounded("packed", PACKED, turned)
    }

    /// The first two rows of a stage.
    fn enter(&mut self, normed: &[f32], turned: &mut [f32]) -> Result<(), Wrong> {
        self.follow.call("norm")?;
        self.follow.row("normed", 0, normed)?;
        turned.copy_from_slice(&self.round(turned)?);
        Ok(())
    }

    fn recurrent(&mut self, block: usize, weights: &RecurrentWeights<'f>) -> Result<(), Wrong> {
        let configuration = self.weights.configuration();
        let (shape, width) = (configuration.recurrent(), self.state.len());
        let (size, keys, heads) = (shape.state(), shape.key_heads(), shape.value_heads());
        let mut working = rows(RecurrentRows::len(configuration));
        let mut rows = RecurrentRows::split(configuration, &mut working).expect("its rows");
        let mut memory = std::mem::take(&mut self.memories[block]);
        let (past, cells) = memory.split_at_mut((shape.kernel() - 1) * shape.projected_len());
        let still = Mixer::new(configuration, Activation::Float);

        let entered = still.recurrent_enter(weights, &self.state, &mut rows);
        self.done(entered)?;
        let normed = rows.normed().to_vec();
        self.enter(&normed, &mut rows.turned()[..width])?;
        self.tables.extend([Table::Left("projected"), Table::Left("gates")]);
        let projected = Mixer::with(configuration, Activation::Float, &mut *self)
            .recurrent_project(weights, past, &mut rows);
        self.done(projected)?;
        self.follow.call("rates")?;
        // A card keeps both shares of a head side by side: what stays, then what is written.
        let shares = (0..2 * heads).map(|at| rows.rates()[(1 - at % 2) * heads + at / 2]);
        self.follow.row("rates", 0, &shares.collect::<Vec<_>>())?;
        self.follow.call("convolution")?;
        self.follow.row("convolved", 0, rows.projected())?;
        self.follow.row("convolution", 0, &by_channel(past, shape.projected_len()))?;

        let remembered = still.recurrent_remember(weights, cells, &mut rows);
        self.done(remembered)?;
        self.follow.call("recurrence")?;
        self.follow.row("recurrent", 0, cells)?;
        let queries = rows.projected()[..size * keys].to_vec();
        let reads = (0..size * heads).map(|at| {
            let (head, place) = (at / size, at % size);
            let query = &queries[head % keys * size..][..size];
            let column = cells[head * size * size..].iter().skip(place).step_by(size);
            let sum: f64 = column.zip(query).map(|(x, y)| f64::from(*x) * f64::from(*y)).sum();
            (sum / (size as f64).sqrt()) as f32
        });
        self.follow.row("reads", 0, &reads.collect::<Vec<_>>())?;
        self.follow.call("heads")?;
        let (repeat, grouped) = (heads / keys, configuration.rotation().grouped());
        let head_at = |slot| if grouped { slot / repeat + keys * (slot % repeat) } else { slot };
        let opened = rows.gates();
        let mixed = (0..size * heads).map(|at| opened[size * head_at(at / size) + at % size]);
        let mixed: Vec<_> = mixed.collect();
        self.follow.row("mixed", 0, &mixed)?;

        let left = still.recurrent_leave(&mut rows);
        self.done(left)?;
        let turned = &mut rows.turned()[..shape.inner_len()];
        turned.copy_from_slice(&self.round(turned)?);
        self.tables.push_back(Table::Added);
        let mut update = vec![0.0; width];
        let given = Mixer::with(configuration, Activation::Float, &mut *self).recurrent_output(
            weights,
            &mut rows,
            &mut update,
        );
        self.done(given)?;
        self.memories[block] = memory;
        Ok(())
    }

    fn attention(&mut self, block: usize, weights: &AttentionWeights<'f>) -> Result<(), Wrong> {
        let configuration = self.weights.configuration();
        let (kept, mixed) =
            (configuration.attention().key_len(), configuration.attention().query_len());
        let (width, place) = (self.state.len(), self.follow.token);
        let mut working = rows(AttentionRows::len(configuration, self.context));
        let mut rows =
            AttentionRows::split(configuration, self.context, &mut working).expect("its rows");
        let mut memory = std::mem::take(&mut self.memories[block]);
        let (keys, values) = memory.split_at_mut(kept * self.context);
        let (own, seen) = (kept * place..kept * (place + 1), kept * (place + 1));
        let still = Mixer::new(configuration, Activation::Float);

        let entered = still.attention_enter(weights, &self.state, &mut rows);
        self.done(entered)?;
        let normed = rows.normed().to_vec();
        self.enter(&normed, &mut rows.turned()[..width])?;
        let (key, value) = (&mut keys[own.clone()], &mut values[own.clone()]);
        self.tables.extend(["projected", "key", "value"].map(Table::Left));
        let projected = Mixer::with(configuration, Activation::Float, &mut *self)
            .attention_project(weights, key, value, &mut rows);
        self.done(projected)?;
        let turned = still.attention_turn(weights, place, key, &mut rows);
        self.done(turned)?;
        self.follow.call("queries")?;
        self.follow.row("query", 0, &rows.queries()[..mixed])?;
        self.follow.call("keys")?;
        let piece = self.follow.binding(KV);
        let there = &piece[place % self.piece * 2 * kept..][..2 * kept];
        self.follow.hold("the key that is kept", &there[..kept], key)?;
        self.follow.hold("the value that is kept", &there[kept..], value)?;

        let attended = still.attention_attend(&keys[..seen], &values[..seen], &mut rows);
        self.done(attended)?;
        self.follow.attention()?;
        self.follow.row("mixed", 0, rows.mixed())?;
        let left = still.attention_leave(&mut rows);
        self.done(left)?;
        let turned = &mut rows.turned()[..mixed];
        turned.copy_from_slice(&self.round(turned)?);
        self.tables.push_back(Table::Added);
        let mut update = vec![0.0; width];
        let given = Mixer::with(configuration, Activation::Float, &mut *self).attention_output(
            weights,
            &mut rows,
            &mut update,
        );
        self.done(given)?;
        self.memories[block] = memory;
        Ok(())
    }

    fn feed_forward(&mut self, weights: &FeedForward<'f>) -> Result<(), Wrong> {
        let configuration = self.weights.configuration();
        self.follow.call("norm")?;
        let normed = self.normed(|gain| weights.norm.write(gain));
        self.follow.row("normed", 0, &normed)?;
        self.tables.extend([Table::Gate, Table::Up, Table::Down]);
        // The stage adds to a row of its own what this one receives from the last table.
        let (mut state, mut working) = (self.state.clone(), rows(FeedForward::len(configuration)));
        let fed = Mixer::with(configuration, Activation::Float, &mut *self).feed_forward(
            weights,
            &mut state,
            &mut working,
        );
        self.done(fed)
    }

    /// Take `token` through every block, then to its scores when the card computed them. Gives
    /// the token that they choose.
    pub fn token(&mut self, token: u32) -> Result<Option<u32>, Wrong> {
        let configuration = self.weights.configuration();
        self.follow.block = None;
        self.weights.lookup(token, &mut self.state).expect("a known token");
        // The table holds the row turned.
        let (mut stored, rotation) = (self.state.clone(), configuration.rotation());
        fold_f32(&mut stored, rotation.signs(self.state.len()), rotation.block()).expect("whole");
        self.follow.call("embedding")?;
        self.follow.row("normed", 0, &stored)?;
        self.follow.call("unfold")?;
        self.follow.row("hidden", 0, &self.state)?;
        for block in 0..configuration.shape().blocks() {
            self.follow.block = Some(block);
            let own = self.weights.block(block).expect("a block");
            match &own.mixer {
                MixerWeights::Recurrent(mixer) => self.recurrent(block, mixer)?,
                MixerWeights::Attention(mixer) => self.attention(block, mixer)?,
            }
            self.feed_forward(&own.after)?;
        }
        self.follow.block = None;
        if self.follow.next() == Some("next") {
            self.follow.call("next")?;
            self.follow.token += 1;
            return Ok(None);
        }
        self.follow.call("norm")?;
        let gains = self.weights.output_gains();
        let normed = self.normed(|gain| gains.write(gain));
        self.follow.row("normed", 0, &normed)?;
        self.tables.push_back(Table::Scores);
        let mut scores = vec![0.0; configuration.shape().vocabulary()];
        let (weights, state) = (self.weights, self.state.clone());
        let mut working = vec![0.0; 2 * state.len()];
        let scored =
            weights.write_scores_with(Activation::Float, &state, &mut working, &mut scores, self);
        self.done(scored)?;
        self.follow.call("shortlist")?;
        self.follow.call("winner")?;
        self.follow.token += 1;
        Ok(Some(greedy_token(&scores).expect("scores")))
    }

    /// One table, beside the calls that go to it.
    fn table(
        &mut self,
        table: Ptq1Matrix<'f>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Wrong> {
        let here = self.tables.pop_front().expect("a table that was announced");
        let taken = match here {
            Table::Left(_) | Table::Added => input.to_vec(),
            Table::Gate | Table::Scores => self.round(input)?,
            Table::Up => self.taken.clone(),
            Table::Down => {
                self.follow.call("gate")?;
                self.follow.row("gates", 0, &self.gates)?;
                self.round(input)?
            }
        };
        Direct.product(table, &taken, output).expect("a table and its row");
        self.follow.call("product")?;
        match here {
            Table::Left(name) => self.follow.row(name, 0, output),
            Table::Gate => {
                (self.taken, self.gates) = (taken, output.to_vec());
                self.follow.row("gates", 0, output)
            }
            Table::Up => {
                self.follow.row("up", 0, output)?;
                swiglu_f32(&mut self.gates, output).expect("finite values");
                Ok(())
            }
            Table::Added | Table::Down => {
                add_f32(&mut self.state, output).expect("finite values");
                self.follow.row("hidden", 0, &self.state)
            }
            Table::Scores => self.follow.row("logits", 0, output),
        }
    }
}

impl<'f, M: Machine> TableProduct<'f> for Steps<'f, '_, '_, M> {
    fn product(
        &mut self,
        table: Ptq1Matrix<'f>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        self.table(table, input, output).map_err(|wrong| {
            self.wrong = Some(wrong);
            Error::Cancelled
        })
    }
}
