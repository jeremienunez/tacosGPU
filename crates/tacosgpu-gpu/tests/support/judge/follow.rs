//! The calls that a card ran one at a time, looked at one after the other. The processor makes
//! the same rows beside them, and the first kernel whose row is out of bounds is named.
use super::gaps::gap;
use super::levels::{Beside, Packed};
use super::small::Small;
use super::watched::Left;
use super::Machine;

/// Why a card is wrong: the token, the block, the kernel and what it left.
pub type Wrong = String;

/// The calls of a text.
pub struct Follow<'s, 'm, M: Machine> {
    small: &'s Small<'m, M>,
    calls: std::iter::Peekable<std::vec::IntoIter<Left>>,
    /// The call that is looked at.
    now: Left,
    /// The token and the block that it belongs to.
    pub token: usize,
    pub block: Option<usize>,
    /// How far a row may be, by its largest value, and a rounding from a tie, in steps.
    bound: f64,
    near_tie: f64,
    /// What was found: the calls, the rows, the largest gap and where it was, the ties.
    pub ran: usize,
    pub rows: usize,
    pub worst: (f64, String),
    pub beside: Beside,
}

impl<'s, 'm, M: Machine> Follow<'s, 'm, M> {
    /// The calls that `small` ran since it was last asked.
    pub fn new(small: &'s Small<'m, M>, bound: f64, near_tie: f64) -> Self {
        Self {
            small,
            calls: small.calls().into_iter().peekable(),
            now: Left { kernel: "nothing", pipeline: 0, groups: [0, 0], rows: Vec::new() },
            token: 0,
            block: None,
            bound,
            near_tie,
            ran: 0,
            rows: 0,
            worst: (0.0, String::new()),
            beside: Beside::default(),
        }
    }

    /// Say what came of the whole text: every kernel is right, or the first one that is not.
    pub fn verdict(mut self, machine: &M, name: &str, done: Result<(), Wrong>) {
        let after = self.next().map(|kernel| format!("{kernel} came after the text"));
        if let Some(wrong) = done.err().or(after) {
            return machine.say(false, &format!("{name}: {wrong}"));
        }
        let (Beside { count, farthest }, (worst, place)) = (self.beside, &self.worst);
        let line = format!(
            "{name}: {} calls, {} rows, the largest gap {worst:.1e} at {place}; {count} values on \
             the other side of a tie, at most {farthest:.1e} of a step from it",
            self.ran, self.rows,
        );
        machine.say(true, &line);
    }

    /// The kernel that comes next, if there is one.
    pub fn next(&mut self) -> Option<&'static str> {
        self.calls.peek().map(|call| call.kernel)
    }

    /// Look at the next call, which runs `kernel`.
    pub fn call(&mut self, kernel: &str) -> Result<(), Wrong> {
        match self.calls.next() {
            Some(call) if call.kernel == kernel => {
                (self.now, self.ran) = (call, self.ran + 1);
                Ok(())
            }
            other => {
                let found = other.map_or("nothing", |call| call.kernel);
                Err(format!("{}: {found} came where {kernel} does", self.here()))
            }
        }
    }

    fn here(&self) -> String {
        let block =
            self.block.map_or(String::from("outside the blocks"), |at| format!("block {at}"));
        format!("token {}, {block}, {}", self.token, self.now.kernel)
    }

    /// The words that the call left in the row `name`.
    fn words(&self, name: &str) -> &[u32] {
        let (buffer, start, _) = self.small.place(self.block, name);
        let here = |span: &tacosgpu_gpu::Span| span.buffer == buffer && span.start == start;
        let row = self.now.rows.iter().find(|(_, span, _)| here(span));
        &row.unwrap_or_else(|| panic!("{}: nothing left in {name}", self.here())).2
    }

    /// The words that the call left in its binding `number`.
    pub fn binding(&self, number: u32) -> Vec<f32> {
        let row = self.now.rows.iter().find(|(binding, ..)| *binding == number);
        row.expect("a row that is written").2.iter().copied().map(f32::from_bits).collect()
    }

    /// Hold `found` to `wanted`, which the processor made.
    pub fn hold(&mut self, what: &str, found: &[f32], wanted: &[f32]) -> Result<(), Wrong> {
        let apart = gap(found, wanted);
        self.rows += 1;
        if apart > self.bound {
            let far = |at: &usize| (f64::from(found[*at]) - f64::from(wanted[*at])).abs();
            let at = (0..wanted.len().min(found.len())).max_by(|a, b| far(a).total_cmp(&far(b)));
            let at = at.unwrap_or(0);
            let here = self.here();
            return Err(format!(
                "{here}: {what} is {apart:.1e} away, value {at} the most: {} for {}",
                found[at], wanted[at],
            ));
        }
        if apart > self.worst.0 {
            self.worst = (apart, format!("{}, {what}", self.here()));
        }
        Ok(())
    }

    /// Hold the values of the row `name`, from value `start` on, to `wanted`.
    pub fn row(&mut self, name: &str, start: usize, wanted: &[f32]) -> Result<(), Wrong> {
        let found = &self.words(name)[start..][..wanted.len()];
        let found: Vec<_> = found.iter().copied().map(f32::from_bits).collect();
        self.hold(name, &found, wanted)
    }

    /// Look at the call that rounds `row`, and round it as the card did. A packed block takes
    /// `rows` rows of words in the row `name`.
    pub fn rounded(&mut self, name: &str, rows: usize, row: &[f32]) -> Result<Vec<f32>, Wrong> {
        self.call("pack")?;
        let (mut row, mut beside) = (row.to_vec(), self.beside);
        let packed = Packed { words: self.words(name), rows };
        let done = packed.round(&mut row, self.near_tie, &mut beside);
        done.map_err(|why| format!("{}: {why}", self.here()))?;
        self.beside = beside;
        Ok(row)
    }

    /// Look at the calls of an attention, whatever the pieces that hold the text.
    pub fn attention(&mut self) -> Result<(), Wrong> {
        let mut pieces = 0;
        while self.next() == Some("score") {
            self.call("score")?;
            pieces += 1;
        }
        if pieces == 0 {
            return self.call("attention");
        }
        self.call("share")?;
        (0..pieces).try_for_each(|_| self.call("mix"))
    }
}
