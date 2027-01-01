//! The blocks of the first family on the processor, beside the calls of a card: every row that a
//! kernel leaves is held to the one that the processor makes.
use super::follow::{Follow, Wrong};
use super::Machine;
use tacosgpu_core::{
    add_f32, embedding_f32, greedy_token, rms_norm_f32, rope_f32, swiglu_f32, Activation,
    BlockWeights, Error, Gains, ModelWeights, Projection, ProjectionKind, Q1Matrix,
};

/// The rows of words of a packed block: after the scales, the sums of the magnitudes.
const PACKED: usize = 10;
/// The places that the kernels lay together, and the binding that holds the keys and values.
const STRIPE: usize = 32;
const KV: u32 = 5;
/// The sums of four values, under the signs of the first three.
const SUMS: usize = 8;

/// The tables that a row goes through in a block, in the order of the processor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table {
    Queries,
    Keys,
    Values,
    Output,
    Gate,
    Up,
    Down,
}

/// The processor, as the product that it asks for at each table.
pub struct Steps<'f, 's, 'm, M: Machine> {
    pub follow: Follow<'s, 'm, M>,
    weights: &'f ModelWeights<'f, 'f>,
    activation: Activation,
    /// The tokens of the text, those that the card wrote included.
    text: &'f [u32],
    block: usize,
    table: Table,
    /// The row of the token after what was added to it, and the one that the tables take.
    state: Vec<f32>,
    taken: Vec<f32>,
    queries: Vec<f32>,
    key: Vec<f32>,
    gate: Vec<f32>,
    /// The places of a piece of the keys and values.
    piece: usize,
    /// The first kernel that is out of bounds.
    pub wrong: Option<Wrong>,
}

impl<'f, 's, 'm, M: Machine> Steps<'f, 's, 'm, M> {
    /// Beside the calls of `follow`, which went through `text` and chose its last tokens. A
    /// piece of the keys and values holds `piece` places.
    pub fn new(
        follow: Follow<'s, 'm, M>,
        weights: &'f ModelWeights<'f, 'f>,
        activation: Activation,
        text: &'f [u32],
        piece: usize,
    ) -> Self {
        let state = vec![0.0; weights.configuration().shape().embedding];
        let row = Vec::new;
        Self {
            follow,
            weights,
            activation,
            text,
            block: 0,
            table: Table::Queries,
            state,
            taken: row(),
            queries: row(),
            key: row(),
            gate: row(),
            piece,
            wrong: None,
        }
    }

    /// The row that the next table takes, in the form of the card.
    fn take(&mut self, row: &[f32]) -> Result<(), Wrong> {
        if self.activation != Activation::Float {
            self.taken = self.follow.rounded("ready", PACKED, row)?;
            return Ok(());
        }
        self.follow.call("sums")?;
        let sums = row.chunks(4).flat_map(|four| {
            (0..SUMS).map(move |signs| {
                let one = |at: usize| if signs >> at & 1 == 1 { four[at] } else { -four[at] };
                ((one(0) + one(1)) + one(2)) + four[3]
            })
        });
        self.follow.row("ready", 0, &sums.collect::<Vec<_>>())?;
        self.taken = row.to_vec();
        Ok(())
    }

    /// The normalized row of the token, then the same in the form that the tables take.
    fn enter(&mut self, row: &[f32]) -> Result<(), Wrong> {
        self.follow.call("norm")?;
        self.follow.row("input", 0, row)?;
        self.take(row)
    }

    fn product(&mut self) -> Result<(), Wrong> {
        let float = self.activation == Activation::Float;
        self.follow.call(if float { "product_of_sums" } else { "product" })
    }

    /// Add what a table gave to the row of the token.
    fn added(&mut self, given: &[f32]) -> Result<(), Wrong> {
        add_f32(&mut self.state, given).expect("finite values");
        self.product()?;
        self.follow.row("hidden", 0, &self.state)
    }

    fn own(&self) -> BlockWeights<'f> {
        self.weights.block(self.block).expect("a block")
    }

    /// The heads of a row, normalized then turned to the place of the token.
    fn turned(&self, row: &[f32], gains: Gains<'f>) -> Vec<f32> {
        let configuration = self.weights.configuration();
        let (mut row, head) = (row.to_vec(), configuration.attention().head());
        let (mut gain, mut turns) = (vec![0.0; head], vec![0.0; head]);
        gains.write(&mut gain).expect("the gains of a head");
        rms_norm_f32(&mut row, &gain, configuration.rms_epsilon()).expect("whole heads");
        let positions = configuration.positions();
        positions.write_table(self.follow.token as u32, &mut turns).expect("the turns of a place");
        rope_f32(&mut row, &turns).expect("whole heads");
        row
    }

    /// The queries and the key of the token, and what its block keeps of it.
    fn positions(&mut self, value: &[f32]) -> Result<(), Wrong> {
        let queries = self.turned(&self.queries, self.own().query_gains());
        let key = self.turned(&self.key, self.own().key_gains());
        self.follow.call("positions")?;
        self.follow.row("projected", 0, &queries)?;
        let (kept, place) = (self.follow.binding(KV), self.follow.token % self.piece);
        let (row, head) = (key.len(), self.weights.configuration().attention().head());
        let stripe = &kept[place / STRIPE * STRIPE * 2 * row..][..STRIPE * 2 * row];
        let keys: Vec<_> = (0..row).map(|at| stripe[at * STRIPE + place % STRIPE]).collect();
        let value_at =
            |at: usize| (row + at / head * head) * STRIPE + place % STRIPE * head + at % head;
        let values: Vec<_> = (0..row).map(|at| stripe[value_at(at)]).collect();
        self.follow.hold("the key that is kept", &keys, &key)?;
        self.follow.hold("the value that is kept", &values, value)
    }

    /// The row of the next token, from the table of the tokens.
    fn start(&mut self) -> Result<(), Wrong> {
        self.follow.block = None;
        self.follow.call("embedding")?;
        let token = self.text[self.follow.token];
        embedding_f32(&self.weights.tokens(), &[token], &mut self.state).expect("a known token");
        self.follow.row("hidden", 0, &self.state)
    }

    fn in_block(
        &mut self,
        matrix: Q1Matrix<'_>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Wrong> {
        use Table::{Down, Gate, Keys, Output, Queries, Up, Values};
        if (self.table, self.block) == (Queries, 0) {
            self.start()?;
        }
        self.follow.block = Some(self.block);
        match self.table {
            Queries | Gate => self.enter(input)?,
            Output => {
                self.follow.attention()?;
                self.follow.row("input", 0, input)?;
                self.take(input)?;
            }
            Down => self.take(input)?,
            Keys | Values | Up => {}
        }
        matrix.gemv_f32(&self.taken, output).expect("a table and its row");
        self.table = match self.table {
            Queries => {
                self.product()?;
                self.follow.row("projected", 0, output)?;
                self.queries = output.to_vec();
                Keys
            }
            Keys => {
                self.follow.row("projected", self.queries.len(), output)?;
                self.key = output.to_vec();
                Values
            }
            Values => {
                self.follow.row("projected", self.queries.len() + self.key.len(), output)?;
                self.positions(output)?;
                Output
            }
            Output => {
                self.added(output)?;
                Gate
            }
            Gate => {
                self.gate = output.to_vec();
                Up
            }
            Up => {
                swiglu_f32(&mut self.gate, output).expect("finite values");
                self.product()?;
                self.follow.row("input", 0, &self.gate)?;
                Down
            }
            Down => {
                self.added(output)?;
                self.block += 1;
                if self.block == self.weights.configuration().shape().blocks {
                    self.end()?;
                }
                Queries
            }
        };
        Ok(())
    }

    /// After the last block: nothing when the next token is known, or the scores of the token
    /// and the one that they choose.
    fn end(&mut self) -> Result<(), Wrong> {
        (self.block, self.follow.block) = (0, None);
        if self.follow.next() == Some("next") {
            self.follow.call("next")?;
            self.follow.token += 1;
            return Ok(());
        }
        let (table, mut row) = (self.weights.tokens(), self.state.clone());
        let (mut gain, mut scores) = (vec![0.0; row.len()], vec![0.0; table.rows()]);
        self.weights.output_gains().write(&mut gain).expect("the gains of the output");
        let epsilon = self.weights.configuration().rms_epsilon();
        rms_norm_f32(&mut row, &gain, epsilon).expect("finite values");
        self.enter(&row)?;
        table.gemv_f32(&self.taken, &mut scores).expect("a table and its row");
        self.product()?;
        self.follow.row("logits", 0, &scores)?;
        self.follow.call("shortlist")?;
        self.follow.call("winner")?;
        self.follow.token += 1;
        let (best, chosen) =
            (greedy_token(&scores).expect("scores"), self.text.get(self.follow.token));
        if chosen.is_some_and(|&chosen| chosen != best) {
            return Err(format!("token {}: {chosen:?} was chosen for {best}", self.follow.token));
        }
        Ok(())
    }
}

impl<'a, M: Machine> Projection<'a> for Steps<'_, '_, '_, M> {
    fn project(
        &mut self,
        _: ProjectionKind,
        matrix: Q1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        // The scores are held at the end of each token: only the tables of the blocks come here.
        let held = self.in_block(matrix, input, output);
        held.map_err(|wrong| {
            self.wrong = Some(wrong);
            Error::Cancelled
        })
    }
}
