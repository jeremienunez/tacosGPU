//! The operators of a recurrent block, one at a time: scenarios h05, h06, h18 to h20,
//! h22 and h24 of features/hybrid.feature.
//!
//! What enters and what leaves each operator comes from the records of parts of the small
//! model `a`, one per activation rule, and from the cases of the recurrence:
//! fixtures/hybrid/README.md describes them. The weights are drawn here as
//! scripts/hybrid_small.py draws them.
#[path = "support/hybrid_parts.rs"]
mod parts;
#[path = "support/hybrid_small.rs"]
mod small;

use parts::{bits, field, hold, lines, part, state, stored, values, word, CASES, RULES};
use small::ternary::bound;
use small::{number, Words};
use tacosgpu_core::Error::{InvalidLength, InvalidScale, NonFiniteInput, NonFiniteOutput};
use tacosgpu_core::{causal_conv_f32, gate_f32, recurrence_f32, recurrence_rates_f32};
use tacosgpu_core::{silu_f32, swiglu_f32, unit_f32, Floats};

const MODEL: &str = "a";

/// Values of a head, key heads, value heads, values that the convolution carries.
fn shape() -> (usize, usize, usize, usize) {
    let (size, keys, heads) =
        (number(MODEL, "state"), number(MODEL, "key_heads"), number(MODEL, "value_heads"));
    (size, keys, heads, 2 * size * keys + size * heads)
}

fn epsilon() -> f32 {
    f32::from_bits(small::word(MODEL, "epsilon"))
}

fn silu(x: f64) -> f64 {
    x / (1.0 + (-x).exp())
}

#[test]
fn bdd_h05_convolution() {
    let limit = bound("states", "scaled");
    let (.., channels) = shape();
    let kernel = number(MODEL, "kernel");
    let taps = small::floats(MODEL, "blk.0.ssm_conv1d.weight");
    assert_eq!(taps.len(), kernel * channels);
    // The taps stay where the file holds them: low byte first, read when they are used.
    let file = stored(&taps);
    let held = Floats::new(&file).unwrap();
    assert_eq!((held.len(), bits(&held.iter().collect::<Vec<_>>())), (taps.len(), bits(&taps)));
    for (label, states, record) in RULES {
        // Étant donné les entrées de la convolution du premier bloc du petit modèle
        let (inputs, wanted) = (part(record, "mixed.0"), part(record, "conv.0"));
        let mut past = vec![0.0; (kernel - 1) * channels];
        for (token, input) in inputs.chunks(channels).enumerate() {
            // Quand je les donne une par une, avec la mémoire des trois précédentes
            let mut row = input.to_vec();
            causal_conv_f32(held, &mut past, &mut row).unwrap();
            // Alors chaque sortie est celle de la convolution du texte entier
            hold(label, &row, &wanted[channels * token..][..channels], limit);
            let whole: Vec<f32> = (0..channels)
                .map(|c| {
                    let seen = (0..kernel).filter(|back| *back <= token).map(|back| {
                        let tap = taps[kernel * c + kernel - 1 - back];
                        f64::from(tap) * f64::from(inputs[channels * (token - back) + c])
                    });
                    silu(seen.sum()) as f32
                })
                .collect();
            hold(label, &row, &whole, limit);
            // Et la mémoire contient les trois dernières entrées, dans l'ordre
            for back in 0..kernel - 1 {
                let kept = &past[channels * (kernel - 2 - back)..][..channels];
                match token.checked_sub(back) {
                    Some(at) => assert_eq!(bits(kept), bits(&inputs[channels * at..][..channels])),
                    None => assert!(kept.iter().all(|value| value.to_bits() == 0)),
                }
            }
        }
        hold(label, &past, &state(states, "memory.0.convolution"), limit);
        // Et un premier token ne voit que des zéros derrière lui
        let mut other = taps.clone();
        for tap in other.chunks_mut(kernel) {
            tap[..kernel - 1].fill(f32::MAX);
        }
        let (mut first, mut same) = (inputs[..channels].to_vec(), inputs[..channels].to_vec());
        let other = stored(&other);
        causal_conv_f32(held, &mut vec![0.0; (kernel - 1) * channels], &mut first).unwrap();
        let unseen = Floats::new(&other).unwrap();
        causal_conv_f32(unseen, &mut vec![0.0; (kernel - 1) * channels], &mut same).unwrap();
        assert_eq!(bits(&first), bits(&same));
    }
    // A fault is refused before the memory or the row changes.
    let (past, row) = (vec![0.25; (kernel - 1) * channels], vec![0.5; channels]);
    let refused = |taps: &[f32], past: &[f32], row: &[f32]| {
        let (mut kept, mut given) = (past.to_vec(), row.to_vec());
        let file = stored(taps);
        let found = causal_conv_f32(Floats::new(&file).unwrap(), &mut kept, &mut given);
        assert_eq!((bits(&kept), bits(&given)), (bits(past), bits(row)));
        found
    };
    assert_eq!(refused(&taps, &past, &row[1..]), Err(InvalidLength));
    assert_eq!(refused(&taps, &past[1..], &row), Err(InvalidLength));
    assert_eq!(refused(&taps[1..], &past, &row), Err(InvalidLength));
    assert_eq!(refused(&taps, &past, &[]), Err(InvalidLength));
    // A memory with one row too many, and taps that are not whole channels.
    assert_eq!(refused(&taps, &[&past[..], &row[..]].concat(), &row), Err(InvalidLength));
    assert_eq!(refused(&[&taps[..], &row[..1]].concat(), &past, &row), Err(InvalidLength));
    let spoiled = |values: &[f32], with: f32| {
        let mut out = values.to_vec();
        out[1] = with;
        out
    };
    // A tap that is not a number is refused when the file is read, and so are bytes
    // that are not whole values.
    assert_eq!(Floats::new(&stored(&spoiled(&taps, f32::NAN))).err(), Some(InvalidScale));
    assert_eq!(Floats::new(&stored(&spoiled(&taps, f32::INFINITY))).err(), Some(InvalidScale));
    for cut in 1..file.len().min(4) {
        assert_eq!(Floats::new(&file[cut..]).err(), Some(InvalidLength), "{cut} bytes less");
    }
    assert!(Floats::new(&[]).unwrap().is_empty());
    assert_eq!(refused(&taps, &spoiled(&past, f32::INFINITY), &row), Err(NonFiniteInput));
    assert_eq!(refused(&taps, &past, &spoiled(&row, f32::NAN)), Err(NonFiniteInput));
    // A sum that leaves the 32-bit range is signalled, and the memory is as it was.
    let (huge, large) = (vec![f32::MAX; kernel * channels], vec![f32::MAX; channels]);
    assert_eq!(
        refused(&huge, &vec![f32::MAX; (kernel - 1) * channels], &large),
        Err(NonFiniteOutput)
    );
    // The first channels stay in range and the last one does not: nothing of the first
    // channels is kept either.
    let mut late = taps.to_vec();
    late[kernel * (channels - 1)..].fill(f32::MAX);
    let twos = (vec![2.0; (kernel - 1) * channels], vec![2.0; channels]);
    assert_eq!(refused(&late, &twos.0, &twos.1), Err(NonFiniteOutput));
    // With the taps of the model the same rows pass: only the last channel is at fault.
    let (mut kept, mut given) = twos.clone();
    causal_conv_f32(Floats::new(&stored(&taps)).unwrap(), &mut kept, &mut given).unwrap();
}

/// One token through every head of the first recurrent block: what the heads read.
fn advance(memory: &mut [f32], conv: &[f32], forget: &[f32], write: &[f32]) -> Vec<f32> {
    let (size, keys, heads, _) = shape();
    let mut row = conv.to_vec();
    unit_f32(&mut row[..2 * size * keys], size, epsilon()).unwrap();
    let mut read = vec![0.0; size * heads];
    for head in 0..heads {
        let shared = head % keys;
        let (query, key) = (&row[size * shared..][..size], &row[size * (keys + shared)..][..size]);
        let value = &row[size * (2 * keys + head)..][..size];
        let cells = &mut memory[size * size * head..][..size * size];
        let out = &mut read[size * head..][..size];
        recurrence_f32(cells, query, key, value, forget[head], write[head], out).unwrap();
    }
    read
}

#[test]
fn bdd_h06_recurrence() {
    let limit = bound("states", "scaled");
    let (size, keys, heads, channels) = shape();
    let cells = size * size;
    for (label, states, record) in RULES {
        // Étant donné les requêtes, clés, valeurs, oublis et poids d'écriture relevés
        let conv = part(record, "conv.0");
        let (forget, write) = (part(record, "forget.0"), part(record, "write.0"));
        let shared = [0, keys].map(|head| (head, part(record, &format!("cells.0.{head}"))));
        let reads = part(record, "read.0");
        let mut memory = vec![0.0; cells * heads];
        for (token, row) in conv.chunks(channels).enumerate() {
            // Quand je mets à jour la mémoire de chaque tête, token par token
            let rates = (&forget[heads * token..][..heads], &write[heads * token..][..heads]);
            let read = advance(&mut memory, row, rates.0, rates.1);
            // Alors la mémoire après chaque token et ce que le token y lit sont ceux du relevé
            hold(label, &read, &reads[size * heads * token..][..size * heads], limit);
            for (head, wanted) in &shared {
                let kept = &memory[cells * head..][..cells];
                hold(label, kept, &wanted[cells * token..][..cells], limit);
            }
            // Et deux têtes de valeurs qui partagent une tête de clés gardent chacune sa mémoire
            assert_ne!(bits(&memory[..cells]), bits(&memory[cells * keys..][..cells]));
        }
        hold(label, &memory, &state(states, "memory.0.recurrence"), limit);
    }
    // Et des longueurs ou des valeurs fautives sont refusées avant toute écriture
    let (memory, row, read) = (vec![0.5; cells], vec![0.25; size], vec![7.0; size]);
    let refused = |memory: &[f32], rows: [&[f32]; 3], rates: (f32, f32), read: &[f32]| {
        let (mut kept, mut out) = (memory.to_vec(), read.to_vec());
        let found =
            recurrence_f32(&mut kept, rows[0], rows[1], rows[2], rates.0, rates.1, &mut out);
        assert_eq!((bits(&kept), bits(&out)), (bits(memory), bits(read)));
        found
    };
    let (rows, rates) = ([&row[..]; 3], (0.5, 0.5));
    assert_eq!(refused(&memory[1..], rows, rates, &read), Err(InvalidLength));
    assert_eq!(refused(&memory, rows, rates, &read[1..]), Err(InvalidLength));
    assert_eq!(refused(&[&memory[..], &row[..1]].concat(), rows, rates, &read), Err(InvalidLength));
    assert_eq!(refused(&memory, rows, rates, &[&read[..], &row[..1]].concat()), Err(InvalidLength));
    assert_eq!(refused(&[], [&[]; 3], rates, &[]), Err(InvalidLength));
    for short in 0..rows.len() {
        let mut rows = rows;
        rows[short] = &row[1..];
        assert_eq!(refused(&memory, rows, rates, &read), Err(InvalidLength));
        let mut spoiled = row.clone();
        spoiled[2] = f32::NAN;
        rows[short] = &spoiled;
        assert_eq!(refused(&memory, rows, rates, &read), Err(NonFiniteInput));
    }
    let mut spoiled = memory.clone();
    spoiled[3] = f32::NEG_INFINITY;
    assert_eq!(refused(&spoiled, rows, rates, &read), Err(NonFiniteInput));
    // A decay or a write weight is a share: between zero and one.
    for wrong in [-0.25, 1.5, f32::NAN, f32::INFINITY] {
        assert_eq!(refused(&memory, rows, (wrong, 0.5), &read), Err(InvalidScale));
        assert_eq!(refused(&memory, rows, (0.5, wrong), &read), Err(InvalidScale));
    }
    for edge in [(0.0, 1.0), (1.0, 0.0)] {
        let (mut kept, mut out) = (memory.clone(), read.clone());
        recurrence_f32(&mut kept, &row, &row, &row, edge.0, edge.1, &mut out).unwrap();
    }
    // The first value of a head stays in range and the second does not: nothing of the
    // first is kept either.
    let (pair, late) = ([2.0, 0.0], [1.0, f32::MAX]);
    let found = refused(&[0.0; 4], [&pair, &pair, &late], (1.0, 1.0), &[7.0; 2]);
    assert_eq!(found, Err(NonFiniteOutput));
    // What a token reads is the 64-bit sum over the square root of the size, rounded
    // once: here an empty memory that takes the value whole and gives it back.
    let mut draw = Words(small::word(MODEL, "seed"));
    let (one, drawn) = ([1.0, 0.0], draw.uniform(size * heads, -4.0, 4.0));
    for value in drawn.chunks(one.len()) {
        let (mut kept, mut out) = ([0.0; 4], [0.0; 2]);
        recurrence_f32(&mut kept, &one, &one, value, 1.0, 1.0, &mut out).unwrap();
        let exact: Vec<f32> =
            value.iter().map(|x| (f64::from(*x) / 2.0_f64.sqrt()) as f32).collect();
        assert_eq!(bits(&out), bits(&exact));
    }
}

#[test]
fn bdd_h18_recurrence_long() {
    let limit = bound("states", "scaled");
    // Étant donné une suite aussi longue que le plus grand contexte proposé
    let head = &lines(CASES, "long")[0];
    let number = |name: &str| field(head, name).parse::<usize>().unwrap();
    let hexadecimal = |name: &str| u32::from_str_radix(field(head, name), 16).unwrap();
    let (size, tokens, epsilon) = (number("size"), number("tokens"), word(field(head, "epsilon")));
    let drawn: Vec<Vec<f32>> = ["query", "key", "value", "forget", "write"]
        .into_iter()
        .enumerate()
        .map(|(at, name)| {
            let seed =
                hexadecimal("seed").wrapping_add(hexadecimal("step").wrapping_mul(at as u32));
            let (low, high) = field(head, name).split_once(',').unwrap();
            let count = tokens * if at < 3 { size } else { 1 };
            Words(seed).uniform(count, word(low), word(high))
        })
        .collect();
    let recorded = lines(CASES, "read");
    assert_eq!(recorded.last().unwrap()[0].parse(), Ok(tokens));
    let (mut memory, mut read, mut seen) = (vec![0.0; size * size], vec![0.0; size], 0);
    for token in 0..tokens {
        // Quand la mémoire d'une tête avance token par token
        let row = |name: usize| drawn[name][size * token..][..size].to_vec();
        let (mut query, mut key, value) = (row(0), row(1), row(2));
        unit_f32(&mut query, size, epsilon).unwrap();
        unit_f32(&mut key, size, epsilon).unwrap();
        let rates = (drawn[3][token], drawn[4][token]);
        recurrence_f32(&mut memory, &query, &key, &value, rates.0, rates.1, &mut read).unwrap();
        // Alors aux positions relevées par la référence, l'écart relatif reste sous la tolérance
        if let Some(wanted) = recorded.iter().find(|line| line[0].parse() == Ok(token + 1)) {
            hold("read", &read, &values(wanted[1]), limit);
            seen += 1;
        }
    }
    assert!(seen == recorded.len() && seen > 1);
    // Et toutes les valeurs restent finies jusqu'à la dernière position
    let last = &lines(CASES, "memory")[0];
    assert_eq!(last[0].parse(), Ok(tokens));
    hold("memory", &memory, &values(last[1]), limit);
}

#[test]
fn bdd_h19_recurrence_rates() {
    let limit = bound("states", "scaled");
    let share = |value: f32| (0.0..=1.0).contains(&value);
    let mut reached = [false; 4];
    // Étant donné des entrées de porte nulles, très négatives et très positives, encore finies
    let gates: Vec<f32> = lines(CASES, "write").iter().map(|line| word(line[0])).collect();
    assert!(gates.contains(&0.0) && gates.contains(&f32::MAX) && gates.contains(&f32::MIN));
    for line in lines(CASES, "forget") {
        let [gate, bias, rate, wanted] = [0, 1, 2, 3].map(|at| word(line[at]));
        let written = lines(CASES, "write")
            .into_iter()
            .find(|line| word(line[0]).to_bits() == gate.to_bits());
        // Quand je calcule l'oubli et le poids d'écriture
        let (mut write, mut forget) = ([gate], [gate]);
        let file = (stored(&[bias]), stored(&[rate]));
        let held = (Floats::new(&file.0).unwrap(), Floats::new(&file.1).unwrap());
        recurrence_rates_f32(&mut write, &mut forget, held.0, held.1).unwrap();
        // Alors les deux restent entre zéro et un, bornes comprises
        assert!(share(write[0]) && share(forget[0]), "{line:?}");
        for (seen, bound) in reached.iter_mut().zip([(0, 0.0), (0, 1.0), (1, 0.0), (1, 1.0)]) {
            *seen |= [forget[0], write[0]][bound.0] == bound.1;
        }
        // Et chaque valeur est celle du relevé à la tolérance nommée
        assert!((f64::from(forget[0]) - f64::from(wanted)).abs() <= limit, "{line:?}");
        // The decay is the 64-bit one rounded once: null where the reference is, and
        // only there.
        assert_eq!(forget[0] == 0.0, wanted == 0.0, "{line:?}");
        let wanted = word(written.unwrap()[1]);
        assert!((f64::from(write[0]) - f64::from(wanted)).abs() <= limit, "{line:?}");
    }
    assert_eq!(reached, [true; 4], "each bound is reached by the decay and by the write weight");
    // A fault is refused before anything is written.
    let refused = |write: &[f32], forget: &[f32], bias: &[f32], rate: &[f32]| {
        let (mut first, mut second) = (write.to_vec(), forget.to_vec());
        let file = (stored(bias), stored(rate));
        let held = (Floats::new(&file.0).unwrap(), Floats::new(&file.1).unwrap());
        let found = recurrence_rates_f32(&mut first, &mut second, held.0, held.1);
        assert_eq!((bits(&first), bits(&second)), (bits(write), bits(forget)));
        found
    };
    let (row, rate) = ([0.5, -0.5], [-1.0, -0.5]);
    assert_eq!(refused(&row[1..], &row, &row, &rate), Err(InvalidLength));
    assert_eq!(refused(&row, &row[1..], &row, &rate), Err(InvalidLength));
    assert_eq!(refused(&row, &row, &row[1..], &rate), Err(InvalidLength));
    assert_eq!(refused(&row, &row, &row, &rate[1..]), Err(InvalidLength));
    assert_eq!(refused(&[], &[], &[], &[]), Err(InvalidLength));
    assert_eq!(refused(&[0.5, f32::NAN], &row, &row, &rate), Err(NonFiniteInput));
    assert_eq!(refused(&row, &[f32::INFINITY, 0.5], &row, &rate), Err(NonFiniteInput));
    // A rate over zero would make the memory grow.
    for wrong in [0.5, f32::MIN_POSITIVE, f32::MAX] {
        assert_eq!(refused(&row, &row, &row, &[-1.0, wrong]), Err(InvalidScale));
    }
    // A rate of zero keeps everything: the decay is one.
    let file = (stored(&row), stored(&[-1.0, -0.0]));
    let (bias, rate) = (Floats::new(&file.0).unwrap(), Floats::new(&file.1).unwrap());
    let (mut write, mut forget) = (row, row);
    recurrence_rates_f32(&mut write, &mut forget, bias, rate).unwrap();
    assert!(forget[0] < 1.0 && forget[1] == 1.0);
}

#[test]
fn bdd_h20_recurrence_silent_input() {
    let (size, ..) = shape();
    let mut draw = Words(small::word(MODEL, "seed"));
    // Étant donné une mémoire déjà remplie
    let memory = draw.uniform(size * size, -1.0, 1.0);
    let (mut query, value) = (draw.uniform(size, -1.0, 1.0), draw.uniform(size, -1.0, 1.0));
    unit_f32(&mut query, size, epsilon()).unwrap();
    // Quand arrive un token dont la clé est nulle, puis un token dont la requête est nulle
    for floor in [epsilon(), 0.0] {
        let mut silent = vec![0.0; 2 * size];
        silent[size + 1] = -0.0;
        unit_f32(&mut silent, size, floor).unwrap();
        assert!(silent.iter().all(|value| *value == 0.0));
        let (mut kept, mut read) = (memory.clone(), vec![0.0; size]);
        recurrence_f32(&mut kept, &query, &silent[..size], &value, 0.75, 0.5, &mut read).unwrap();
        // Alors avec une clé nulle la mémoire ne fait que décroître
        let decayed: Vec<f32> = memory.iter().map(|cell| 0.75 * cell).collect();
        assert_eq!(bits(&kept), bits(&decayed));
        assert!(read.iter().any(|value| *value != 0.0));
        // Et avec une requête nulle la lecture vaut zéro
        let key = query.clone();
        recurrence_f32(&mut kept, &silent[..size], &key, &value, 0.75, 0.5, &mut read).unwrap();
        assert!(read.iter().all(|value| *value == 0.0));
        assert_ne!(bits(&kept), bits(&decayed));
        // Et tout reste fini
        assert!(kept.iter().chain(&read).all(|value| value.is_finite()));
    }
    // A row is brought to length one, or left null: never divided by nothing.
    let mut rows = draw.uniform(3 * size, -4.0, 4.0);
    rows[size..2 * size].fill(0.0);
    unit_f32(&mut rows, size, 0.0).unwrap();
    for (at, row) in rows.chunks(size).enumerate() {
        let length = row.iter().map(|value| f64::from(*value).powi(2)).sum::<f64>().sqrt();
        assert!((length - if at == 1 { 0.0 } else { 1.0 }).abs() < f64::from(f32::EPSILON) * 4.0);
    }
    // Each value is the 64-bit quotient by the length of its row, rounded once.
    let drawn = draw.uniform(3 * size, -4.0, 4.0);
    let mut unit = drawn.clone();
    unit_f32(&mut unit, size, 0.0).unwrap();
    for (found, row) in unit.chunks(size).zip(drawn.chunks(size)) {
        let squares: f64 = row.iter().map(|value| f64::from(*value) * f64::from(*value)).sum();
        let exact: Vec<f32> =
            row.iter().map(|value| (f64::from(*value) / squares.sqrt()) as f32).collect();
        assert_eq!(bits(found), bits(&exact));
    }
    // A row shorter than the floor is divided by the floor.
    let mut short = vec![0.0; size];
    short[0] = 0.25;
    unit_f32(&mut short, size, 0.5).unwrap();
    assert_eq!(short[0], 0.5);
    let refused =
        |values: &[f32], row: usize, floor: f32| unit_f32(&mut values.to_vec(), row, floor);
    assert_eq!(refused(&rows, 0, 0.0), Err(InvalidLength));
    assert_eq!(refused(&rows[1..], size, 0.0), Err(InvalidLength));
    assert_eq!(refused(&[], size, 0.0), Err(InvalidLength));
    assert_eq!(refused(&rows, size, -1.0), Err(tacosgpu_core::Error::InvalidEpsilon));
    assert_eq!(refused(&rows, size, f32::NAN), Err(tacosgpu_core::Error::InvalidEpsilon));
    rows[5] = f32::NAN;
    assert_eq!(refused(&rows, size, 0.0), Err(NonFiniteInput));
}

#[test]
fn bdd_h22_state_width() {
    // Étant donné une mémoire et une écriture trop petite pour changer la même valeur en binary16
    let case = &lines(CASES, "width")[0];
    let (size, cell): (usize, usize) = (case[0].parse().unwrap(), case[1].parse().unwrap());
    let [memory, key, value, after] = [2, 3, 4, 5].map(|at| values(case[at]));
    assert_eq!((memory.len(), key.len(), value.len()), (size * size, size, size));
    // Quand l'écriture est ajoutée
    let (mut kept, mut read) = (memory.clone(), vec![0.0; size]);
    recurrence_f32(&mut kept, &key, &key, &value, 1.0, 1.0, &mut read).unwrap();
    // Alors la mémoire F32 change, du montant du relevé
    assert_ne!(kept[cell].to_bits(), memory[cell].to_bits());
    assert_eq!(kept[cell] - memory[cell], after[cell] - memory[cell]);
    assert_eq!(bits(&kept), bits(&after));
    // The amount is under half the step of a binary16 beside the cell: 2^-11 beside one.
    let amount = kept[cell] - memory[cell];
    assert!(memory[cell] == 1.0 && amount > 0.0 && amount < 2.0_f32.powi(-11));
    // What the memory is computed from stays in 32 bits too: two rates that a binary16
    // cannot tell apart give two decays.
    let rates = stored(&[-1.0, -1.0 - amount]);
    let (bias, mut write, mut forget) = (stored(&[0.0; 2]), [0.0; 2], [0.0; 2]);
    let held = (Floats::new(&bias).unwrap(), Floats::new(&rates).unwrap());
    recurrence_rates_f32(&mut write, &mut forget, held.0, held.1).unwrap();
    assert!(forget[1] < forget[0] && forget[0] < 1.0, "{forget:?}");
    // A tensor of 32-bit floats is read where the file holds it: into a row of its own
    // length, or as rows that each multiply one input.
    let file = stored(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let table = Floats::new(&file).unwrap();
    let (input, mut row, mut sums) = ([1.0, 0.5, 0.25], [0.0; 6], [0.0; 2]);
    table.write(&mut row).unwrap();
    assert_eq!(stored(&row), file);
    table.gemv_f32(&input, &mut sums).unwrap();
    assert_eq!(sums, [2.75, 8.0]);
    assert_eq!(table.write(&mut row[1..]), Err(InvalidLength));
    assert_eq!(table.write(&mut [0.0; 7]), Err(InvalidLength));
    assert_eq!(table.gemv_f32(&input, &mut sums[1..]), Err(InvalidLength));
    assert_eq!(table.gemv_f32(&input, &mut [0.0; 3]), Err(InvalidLength));
    assert_eq!(table.gemv_f32(&input[1..], &mut sums), Err(InvalidLength));
    assert_eq!(table.gemv_f32(&[], &mut sums), Err(InvalidLength));
    assert_eq!(table.gemv_f32(&[1.0, f32::NAN, 0.25], &mut sums), Err(NonFiniteInput));
    assert_eq!(sums, [2.75, 8.0]);
}

#[test]
fn bdd_h24_gate_extremes() {
    let limit = bound("states", "scaled");
    let close = |found: f32, wanted: f32| {
        let scale = f64::from(wanted.abs()).max(1.0);
        found.is_finite() && (f64::from(found) - f64::from(wanted)).abs() <= limit * scale
    };
    // Étant donné des entrées finies allant du plus petit au plus grand nombre
    let sizes = [f32::from_bits(1), f32::MIN_POSITIVE, 1.0e-20, 0.5, 1.0, 3.0, 1.0e20, f32::MAX];
    let inputs: Vec<f32> =
        sizes.into_iter().flat_map(|size| [size, -size]).chain([0.0, -0.0]).collect();
    let (shut, open) = ([-1.0e4, -1.0e30, f32::MIN], [1.0e4, 1.0e30, f32::MAX]);
    for &input in &inputs {
        // Quand elles traversent la porte de l'attention, celle de la récurrence et l'activation
        // Alors une porte fermée rend zéro et une porte ouverte rend son entrée
        for (gates, wanted) in [(shut, 0.0), (open, input)] {
            let mut values = [input; 3];
            gate_f32(&mut values, &gates).unwrap();
            assert!(values.iter().all(|value| close(*value, wanted)), "{input:e}: {values:?}");
        }
        let mut one = [input];
        gate_f32(&mut one, &[0.0]).unwrap();
        assert!(close(one[0], input / 2.0));
        // The gate of a recurrent block and the activation: shut for a low value, the
        // value itself for a high one.
        let mut activated = [input];
        silu_f32(&mut activated).unwrap();
        let wanted = silu(f64::from(input)) as f32;
        assert!(close(activated[0], wanted), "{input:e}: {activated:?} for {wanted:e}");
        assert!(close(
            activated[0],
            if input < -100.0 {
                0.0
            } else if input > 100.0 {
                input
            } else {
                wanted
            }
        ));
        let mut gate = [input];
        swiglu_f32(&mut gate, &[1.0]).unwrap();
        assert_eq!(gate[0].to_bits(), activated[0].to_bits());
    }
    for gate in shut {
        let mut closed = [gate];
        swiglu_f32(&mut closed, &[f32::MAX]).unwrap();
        assert_eq!(closed[0], 0.0);
    }
    // Et un résultat non fini est signalé, jamais rendu
    let mut wide = [f32::MAX, 2.0];
    assert_eq!(swiglu_f32(&mut wide, &[1.0, f32::MAX]), Err(NonFiniteOutput));
    let refused = |values: &[f32], gates: &[f32]| {
        let mut out = values.to_vec();
        let found = gate_f32(&mut out, gates);
        assert_eq!(bits(&out), bits(values));
        found
    };
    assert_eq!(refused(&[1.0, 2.0], &[1.0]), Err(InvalidLength));
    assert_eq!(refused(&[1.0], &[1.0, 2.0]), Err(InvalidLength));
    assert_eq!(refused(&[], &[]), Err(InvalidLength));
    assert_eq!(refused(&[1.0, f32::NAN], &[1.0, 1.0]), Err(NonFiniteInput));
    assert_eq!(refused(&[1.0, 1.0], &[f32::INFINITY, 1.0]), Err(NonFiniteInput));
    assert_eq!(silu_f32(&mut []), Err(InvalidLength));
    let mut spoiled = [1.0, f32::NEG_INFINITY];
    assert_eq!(silu_f32(&mut spoiled), Err(NonFiniteInput));
    assert_eq!(spoiled[0], 1.0);
}
