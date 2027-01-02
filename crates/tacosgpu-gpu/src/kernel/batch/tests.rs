//! What each object of a batch says of itself: its name, its constants and groups, its
//! bindings, and the sizes that it refuses. The rows of a token are the first ones of a batch.
use super::*;
use crate::kernel::{inverse_root, Access, Constant, Held, Kernel, Misfit, Row, Rule, Table, WORD};
use crate::kernel::{Convolution, Next, Pack, Product, Recurrence};
use Constant::{Count, Float};

const BATCH: u64 = 19;
const WIDTH: u64 = 256;
const HIDDEN: u64 = 384;
const STATE: u64 = 16;
const KEY_HEADS: u64 = 2;
const VALUE_HEADS: u64 = 2;
/// The values of the projection of one token: queries, keys, then values.
const PROJECTED: u64 = (2 * KEY_HEADS + VALUE_HEADS) * STATE;
const EPSILON: f32 = 1.0;
/// What a card takes along one axis, so that a table goes on one line or on several.
const MOST: [u64; 2] = [3, 65_535];

/// A kernel, the name of a size that it refuses, that size and what it must be.
type Refused = (Box<dyn Kernel>, &'static str, u64, Rule);

/// As many values, wherever they are.
fn row(values: u64) -> Row {
    Row::new(Held::Buffer(0), values)
}

fn pack(values: u64) -> Pack {
    Pack { row: row(values), into: row(Pack::words(values)), text: row(8) }
}

fn product(columns: u64, rows: u64, tokens: u64) -> BatchProduct {
    let table = Table { columns, rows, signs: row(1), scales: row(2) };
    let one = Product {
        packed: row(Pack::words(columns)),
        table,
        into: row(rows),
        add: true,
        sharing: Product::SHARING[1],
    };
    BatchProduct { one, count: row(1), tokens, batch: BATCH }
}

fn convolution(taps: u64) -> BatchConvolution {
    let [from, into] = [row(WIDTH); 2];
    let one = Convolution { row: from, taps: row(1), memory: row(WIDTH), into, count: taps };
    BatchConvolution { one, count: row(1) }
}

fn recurrence(state: u64, batch: u64) -> BatchRecurrence {
    let [memory, rates] = [row(1), row(2)];
    let projected = row((2 * KEY_HEADS + VALUE_HEADS) * state);
    let (into, key_heads) = (row(VALUE_HEADS * state), KEY_HEADS);
    let one = Recurrence { projected, rates, memory, into, state, key_heads, epsilon: EPSILON };
    BatchRecurrence { one, count: row(1), batch }
}

fn next() -> BatchNext {
    BatchNext { one: Next { text: row(8) }, count: row(1) }
}

/// The numbers of the bindings, and those that are written.
fn slots(kernel: &dyn Kernel) -> (Vec<u32>, Vec<u32>) {
    let bindings = kernel.bindings();
    let written = bindings.iter().filter(|one| one.access == Access::Write);
    (bindings.iter().map(|one| one.number).collect(), written.map(|one| one.number).collect())
}

#[test]
fn each_object_says_what_its_entry_takes() {
    let packing = PackBytes { one: pack(WIDTH), batch: BATCH };
    assert_eq!(packing.name(), format!("pack_bytes:{WIDTH}"));
    assert_eq!(packing.constants(), [("VALUES", Count(WIDTH)), ("BATCH", Count(BATCH))]);
    // The second axis is the rank of the token, which the caller of a batch sets.
    assert_eq!((packing.lanes(), packing.groups(1)), (pack(WIDTH).lanes(), [1, 1]));
    assert_eq!(slots(&packing), (vec![0, 1, 2], vec![1, 2]));

    let table = product(WIDTH, HIDDEN, BATCH);
    assert_eq!(table.name(), format!("batch_product:{WIDTH}x{HIDDEN}+"));
    let constants = [
        ("COLUMNS", Count(WIDTH)),
        ("ROWS", Count(HIDDEN)),
        ("ADD", Count(1)),
        ("SHARING", Count(Product::SHARING[1])),
        ("BATCH", Count(BATCH)),
    ];
    assert_eq!(table.constants(), constants);
    let memory = table.one.memory() * BatchProduct::TOKENS;
    assert_eq!((table.lanes(), table.memory()), (table.one.lanes(), memory));
    assert_eq!(slots(&table), (vec![0, 1, 2, 3, 4], vec![3]));

    let convolved = convolution(4);
    assert_eq!(convolved.name(), "batch_convolution");
    assert_eq!(convolved.constants(), [("CHANNELS", Count(WIDTH)), ("TAPS", Count(4))]);
    assert_eq!(convolved.groups(1), [2, 1]);
    assert_eq!(slots(&convolved), (vec![0, 1, 2, 3, 4], vec![2, 3]));

    let memory = recurrence(STATE, BATCH);
    assert_eq!(memory.name(), "batch_recurrence");
    let constants = [
        ("STATE", Count(STATE)),
        ("KEY_HEADS", Count(KEY_HEADS)),
        ("SCALE", Float(inverse_root(STATE))),
        ("EPSILON", Float(EPSILON)),
        ("VALUE_HEADS", Count(VALUE_HEADS)),
        ("PROJECTED", Count(PROJECTED)),
        ("BATCH", Count(BATCH)),
    ];
    assert_eq!(memory.constants(), constants);
    assert_eq!((memory.lanes(), memory.memory()), (STATE, 4 * STATE * WORD));
    assert_eq!((memory.groups(1), slots(&memory)), ([2, 1], (vec![0, 1, 2, 3, 4], vec![2, 3])));

    assert_eq!((next().name(), next().lanes()), ("batch_next".to_owned(), 1));
    assert_eq!((next().constants(), next().groups(1)), (vec![], [1, 1]));
    assert_eq!(slots(&next()), (vec![0, 1], vec![0]));
}

/// Each row of the table is computed once for each token of the call, and no token past it is
/// written, as the shader counts its units: eight a group, along both axes.
#[test]
fn every_row_is_computed_once_for_each_token() {
    const ROWS: [u64; 5] = [1, 8, 21, 64, 384];
    for (rows, tokens, most) in ROWS
        .into_iter()
        .flat_map(|rows| (1..=BATCH).flat_map(move |tokens| MOST.map(|most| (rows, tokens, most))))
    {
        let [across, down] = product(WIDTH, rows, tokens).groups(most);
        let mut times = vec![0; (rows * tokens) as usize];
        for unit in 0..across * down * 8 {
            let (own, first) = (unit % rows, unit / rows * BatchProduct::TOKENS);
            for token in (first..first + BatchProduct::TOKENS).filter(|&token| token < tokens) {
                times[(token * rows + own) as usize] += 1;
            }
        }
        let once = times.iter().all(|&times| times == 1);
        assert!(once && across <= most, "{rows} rows, {tokens} tokens: {across} by {down}");
    }
}

#[test]
fn an_object_refuses_what_its_entry_does_not_take() {
    const UNEVEN: u64 = 130;
    const THIRDS: u64 = 48;
    const LENGTH: &str = "the values of the projection of a token";
    // A value short, and the projections of a whole batch, as a caller that does not cut its
    // row would give them.
    const SHORT: u64 = PROJECTED - 1;
    const UNCUT: u64 = BATCH * PROJECTED;
    let blocks = Rule::MultipleOf(Table::BLOCK);
    let packing = |values, batch| PackBytes { one: pack(values), batch };
    let many = |tokens| product(WIDTH, 8, tokens);
    let projected = |values| {
        let mut memory = recurrence(STATE, BATCH);
        memory.one.projected = row(values);
        memory
    };
    let refused: Vec<Refused> = vec![
        (Box::new(packing(UNEVEN, 1)), "the values that a table takes", UNEVEN, blocks),
        (Box::new(packing(WIDTH, 0)), "the tokens of a batch", 0, Rule::AtLeast(1)),
        (Box::new(product(UNEVEN, 8, 1)), "the columns of a table", UNEVEN, blocks),
        (Box::new(many(0)), "the tokens of a call", 0, Rule::AtLeast(1)),
        (Box::new(many(BATCH + 1)), "the tokens of a call", BATCH + 1, Rule::AtMost(BATCH)),
        (Box::new(convolution(1)), "the taps of the convolution", 1, Rule::AtLeast(2)),
        (
            Box::new(recurrence(THIRDS, BATCH)),
            "the values of a head of a recurrent block",
            THIRDS,
            Rule::PowerOfTwo,
        ),
        (Box::new(recurrence(STATE, 0)), "the tokens of a batch", 0, Rule::AtLeast(1)),
        (Box::new(projected(SHORT)), LENGTH, SHORT, Rule::AtLeast(PROJECTED)),
        (Box::new(projected(UNCUT)), LENGTH, UNCUT, Rule::AtMost(PROJECTED)),
    ];
    for (kernel, dimension, found, rule) in refused {
        let wanted = Misfit { dimension, found, rule };
        assert_eq!(kernel.check(), Err(wanted), "{}", kernel.name());
    }
}
