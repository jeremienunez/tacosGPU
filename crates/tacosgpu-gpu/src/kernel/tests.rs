//! What a kernel refuses by itself. The reader of a file refuses most of these sizes before it:
//! those that a file brings as far as a plan are tried in `tests/`, from outside the crate.
use super::*;

/// As many values, wherever they are.
const fn row(values: u64) -> Row {
    Row::new(Held::Buffer(0), values)
}

/// One row of a table as wide as this.
const fn table(columns: u64) -> Table {
    Table { columns, rows: 1, signs: row(0), scales: row(0) }
}

/// An attention of one head, which holds as many values, over a text of `context` places.
const fn look(head: u64, context: u64) -> Look {
    let (all, held) = (row(head), Held::Piece { block: 0, piece: 0 });
    Look {
        text: row(1),
        query: all,
        projected: all,
        kv: held,
        shares: row(1),
        into: all,
        head,
        key_heads: 1,
        context,
        scale: 1.0,
    }
}

/// A kernel, the name of a size that its shader does not take, that size and what it must be.
type Refused = (Box<dyn Kernel>, &'static str, u64, Rule);

/// Every kernel whose shader asks something of its sizes refuses the others by itself: it does
/// not count on the reader of the file.
#[test]
fn a_kernel_refuses_the_sizes_that_its_shader_does_not_take() {
    /// Two values past a block: a multiple of neither 128 nor 4.
    const UNEVEN: u64 = 130;
    /// A multiple of 16 that is no power of two.
    const THIRDS: u64 = 48;
    const WHOLE: u64 = 64;
    /// Three blocks: a group of a binary table takes two at once.
    const HALF_A_GROUP: u64 = 3 * Table::BLOCK;
    const LONG: u64 = 512;
    const BLOCKS: Rule = Rule::MultipleOf(Table::BLOCK);
    const TABLE: &str = "the columns of a table";
    const TAKEN: &str = "the values that a table takes";
    const HEAD: &str = "the values of a head of attention";
    const STATE: &str = "the values of a head of a recurrent block";

    let one = row(1);
    let embedding = |columns| Embedding { text: one, table: table(columns), into: one };
    let product = |columns| Product {
        packed: one,
        table: table(columns),
        into: one,
        add: false,
        sharing: Product::SHARING[1],
    };
    let pack = |values| Pack { row: row(values), into: one, text: one };
    let turn =
        |values, block| Turn { way: Way::Fold, row: row(values), signs: one, into: one, block };
    let rates =
        Rates { row: row(UNEVEN), keep: one, write: one, speed: one, shift: one, into: one };
    let convolution = Convolution { row: one, taps: one, memory: one, into: one, count: 1 };
    let recurrence = Recurrence {
        projected: one,
        rates: one,
        memory: one,
        into: row(THIRDS),
        state: THIRDS,
        key_heads: 1,
        epsilon: 0.0,
    };
    let heads = Heads {
        reads: row(THIRDS),
        gates: one,
        gain: row(THIRDS),
        into: one,
        key_heads: 1,
        grouped: false,
        epsilon: 0.0,
    };
    let head = Head { values: THIRDS, rotary: 2, epsilon: 0.0 };
    let (text, gain, turns, kv) = (one, one, one, Held::Piece { block: 0, piece: 0 });
    let signs = |columns| binary::Table { columns, rows: 1, held: one };
    let signed = |columns| binary::Embedding { text: one, table: signs(columns), into: one };
    let multiplied = |columns| binary::Product {
        form: binary::Form::Planes,
        ready: one,
        table: signs(columns),
        into: one,
        goal: binary::Goal::Written,
        lanes: 4,
    };
    let formed = |form, values| binary::Pack { form, row: row(values), into: one, text: one };
    let turned = |values| striped::Positions {
        text,
        projected: one,
        query_gain: gain,
        key_gain: gain,
        turns,
        kv,
        heads: striped::Heads { values, queries: 1, keys: 1 },
        epsilon: 0.0,
    };
    let pairs = Rule::MultipleOf(2 * Table::BLOCK);
    let queries = Queries { text, projected: one, gain, turns, into: row(THIRDS), head };
    let keys = Keys { text, keys: row(THIRDS), gain, turns, values: one, kv, head };

    let refused: Vec<Refused> = vec![
        (Box::new(embedding(UNEVEN)), TABLE, UNEVEN, BLOCKS),
        (Box::new(embedding(0)), TABLE, 0, BLOCKS),
        (Box::new(product(UNEVEN)), TABLE, UNEVEN, BLOCKS),
        (Box::new(product(0)), TABLE, 0, BLOCKS),
        (Box::new(pack(UNEVEN)), TAKEN, UNEVEN, BLOCKS),
        (Box::new(pack(0)), TAKEN, 0, BLOCKS),
        (
            Box::new(turn(THIRDS, THIRDS)),
            "the values that a rotation turns together",
            THIRDS,
            Rule::PowerOfTwo,
        ),
        (
            Box::new(turn(THIRDS, WHOLE)),
            "the values of a rotated row",
            THIRDS,
            Rule::MultipleOf(WHOLE),
        ),
        (Box::new(rates), "the width of the model", UNEVEN, Rule::MultipleOf(4)),
        (Box::new(convolution), "the taps of the convolution", 1, Rule::AtLeast(2)),
        (Box::new(recurrence), STATE, THIRDS, Rule::PowerOfTwo),
        (Box::new(heads), STATE, THIRDS, Rule::PowerOfTwo),
        (Box::new(queries), HEAD, THIRDS, Rule::PowerOfTwo),
        (Box::new(keys), HEAD, THIRDS, Rule::PowerOfTwo),
        (Box::new(Whole(look(2, 1))), HEAD, 2, Rule::MultipleOf(4)),
        (Box::new(Whole(look(LONG, 1))), HEAD, LONG, Rule::AtMost(LONG / 2)),
        (Box::new(signed(UNEVEN)), TABLE, UNEVEN, BLOCKS),
        (Box::new(signed(0)), TABLE, 0, BLOCKS),
        (Box::new(multiplied(UNEVEN)), TABLE, UNEVEN, BLOCKS),
        (Box::new(multiplied(0)), TABLE, 0, BLOCKS),
        (Box::new(formed(binary::Form::Planes, HALF_A_GROUP)), TAKEN, HALF_A_GROUP, pairs),
        (Box::new(formed(binary::Form::Sums, HALF_A_GROUP)), TAKEN, HALF_A_GROUP, pairs),
        (Box::new(formed(binary::Form::Planes, 0)), TAKEN, 0, pairs),
        (Box::new(turned(THIRDS)), HEAD, THIRDS, Rule::PowerOfTwo),
        (Box::new(turned(1)), HEAD, 1, Rule::AtLeast(2)),
        (Box::new(turned(LONG / 2)), HEAD, LONG / 2, Rule::AtMost(LONG / 4)),
    ];
    for (kernel, dimension, found, rule) in refused {
        let wanted = Misfit { dimension, found, rule };
        assert_eq!(kernel.check(), Err(wanted), "{}", kernel.name());
    }
}

/// The plan of the first family binds as written all that changes, and would hide a kernel that
/// does not say what it writes. Each one says it by itself, as its shader does.
#[test]
fn a_kernel_says_which_bindings_it_writes() {
    let written = |kernel: &dyn Kernel| -> Vec<u32> {
        let bindings = kernel.bindings().into_iter();
        bindings.filter(|one| one.access == Access::Write).map(|one| one.number).collect()
    };
    let (text, row, into, form) = (row(1), row(1), row(1), binary::Form::Planes);
    let (kv, shares) = (Held::Piece { block: 0, piece: 0 }, into);
    let (context, scale) = (1, 1.0);
    let table = binary::Table { columns: 1, rows: 1, held: row };
    let heads = striped::Heads { values: 1, queries: 1, keys: 1 };
    assert_eq!(written(&binary::Embedding { text, table, into }), [2]);
    assert_eq!(written(&binary::Pack { form, row, into, text }), [1, 2]);
    let (ready, goal, lanes) = (row, binary::Goal::Written, 1);
    assert_eq!(written(&binary::Product { form, ready, table, into, goal, lanes }), [2]);
    let (projected, query_gain, key_gain, turns, epsilon) = (row, row, row, row, 0.0);
    let turned =
        striped::Positions { text, projected, query_gain, key_gain, turns, kv, heads, epsilon };
    assert_eq!(written(&turned), [1, 5]);
    let look = striped::Look { text, projected, kv, shares, into, heads, context, scale };
    let each: Vec<_> = look.step().each().into_iter().map(|one| written(one.as_ref())).collect();
    assert_eq!(each, [vec![3, 4], vec![3], vec![3], vec![3, 4]]);
}

/// The gate takes a row of any length: its last group may be part full, and it runs.
#[test]
fn the_last_group_of_a_gate_may_be_part_full() {
    const LENGTHS: [(u64, u64); 5] = [(1, 1), (127, 1), (128, 1), (129, 2), (384, 3)];
    for (values, groups) in LENGTHS {
        let gate = Gate { gates: row(values), up: row(values) };
        assert_eq!((gate.check(), gate.groups(1)), (Ok(()), [groups, 1]), "{values}");
    }
}
