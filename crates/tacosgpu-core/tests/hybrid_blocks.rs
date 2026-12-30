//! The two kinds of block of a hybrid model, stage by stage: scenarios h07, h21, h23
//! and h25 of features/hybrid.feature.
//!
//! A block is computed in stages, and the record of parts of the small model `a` holds
//! what each stage starts from and what it must give, one record per activation rule.
//! A stage is run from the recorded values of the one before it, as docs/HYBRID.md says
//! a path is judged: a rounding may take the step beside the recorded one at the places
//! that the record lists as near ties, and nowhere else. The weights are drawn here as
//! scripts/hybrid_small.py draws them.
#[path = "support/hybrid_parts.rs"]
mod parts;
#[path = "support/hybrid_record.rs"]
#[allow(dead_code)]
mod record;
#[path = "support/hybrid_small.rs"]
mod small;

use parts::{bits, field, hold, hold_rounded, judged, lines, part, row, row_ties, state, stored};
use parts::{values, word, RULES};
use record::directory::u32_value;
use small::ternary::bound;
use small::Words;
use tacosgpu_core::{gate_f32, unfold_f32, Activation, AttentionRows, AttentionWeights, Error};
use tacosgpu_core::{Floats, Mixer, ModelRefusal, Ptq1Matrix, RecurrentRows, RecurrentWeights};

const MODEL: &str = "a";
const CASE: &str = include_str!("../../../fixtures/hybrid/attention_cases.tsv");
const GROUPED: &str = "prism.hadamard.gdn_v_grouped";
const CONTEXT: &str = "qwen35.context_length";
const KEY_HEADS: &str = "qwen35.ssm.group_count";
const VALUE_HEADS: &str = "qwen35.ssm.time_step_rank";
const RECURRENT: [&str; 10] = [
    "attn_norm.weight",
    "attn_qkv.weight",
    "attn_gate.weight",
    "ssm_conv1d.weight",
    "ssm_alpha.weight",
    "ssm_beta.weight",
    "ssm_dt.bias",
    "ssm_a",
    "ssm_norm.weight",
    "ssm_out.weight",
];
const ATTENTIVE: [&str; 7] = [
    "attn_norm.weight",
    "attn_q.weight",
    "attn_k.weight",
    "attn_v.weight",
    "attn_q_norm.weight",
    "attn_k_norm.weight",
    "attn_output.weight",
];

/// The tensors of one block of the small model, as its file holds them: the end of the
/// name, the bytes, and the sizes with the input first.
struct Stored(Vec<(&'static str, Vec<u8>, Vec<usize>)>);

impl Stored {
    fn of(block: usize, names: &[&'static str]) -> Self {
        let tensor = |name: &&'static str| {
            let (bytes, sizes) = small::stored(MODEL, &format!("blk.{block}.{name}"));
            (*name, bytes, sizes)
        };
        Self(names.iter().map(tensor).collect())
    }

    fn found(&self, name: &str) -> &(&'static str, Vec<u8>, Vec<usize>) {
        self.0.iter().find(|tensor| tensor.0 == name).unwrap()
    }

    fn floats(&self, name: &str) -> Floats<'_> {
        Floats::new(&self.found(name).1).unwrap()
    }

    fn table(&self, name: &str) -> Ptq1Matrix<'_> {
        let (_, bytes, sizes) = self.found(name);
        Ptq1Matrix::new(sizes[1], sizes[0], bytes).unwrap()
    }

    fn recurrent(&self) -> RecurrentWeights<'_> {
        RecurrentWeights {
            norm: self.floats("attn_norm.weight"),
            projection: self.table("attn_qkv.weight"),
            gate: self.table("attn_gate.weight"),
            taps: self.floats("ssm_conv1d.weight"),
            rise: self.floats("ssm_alpha.weight"),
            write: self.floats("ssm_beta.weight"),
            bias: self.floats("ssm_dt.bias"),
            rate: self.floats("ssm_a"),
            head_norm: self.floats("ssm_norm.weight"),
            output: self.table("ssm_out.weight"),
        }
    }

    fn attention(&self) -> AttentionWeights<'_> {
        AttentionWeights {
            norm: self.floats("attn_norm.weight"),
            queries: self.table("attn_q.weight"),
            keys: self.table("attn_k.weight"),
            values: self.table("attn_v.weight"),
            query_norm: self.floats("attn_q_norm.weight"),
            key_norm: self.floats("attn_k_norm.weight"),
            output: self.table("attn_output.weight"),
        }
    }
}

/// The rule of a record, and the size of the groups that it rounds.
fn rule(label: &str) -> (Activation, usize) {
    match label.strip_prefix("int8/") {
        Some(group) => {
            let group = group.parse().unwrap();
            (Activation::Int8 { group }, group)
        }
        None => (Activation::Float, 1),
    }
}

#[test]
fn bdd_h25_recurrent_block() {
    let limit = bound("states", "scaled");
    let file = Stored::of(0, &RECURRENT);
    let mut listed = 0;
    record::read(&record::directory(record::A), |configuration| {
        let configuration = configuration.unwrap();
        let (n, shape, weights) =
            (configuration.shape().embedding(), configuration.recurrent(), file.recurrent());
        let (channels, inner) = (shape.projected_len(), shape.inner_len());
        let (heads, cells) = (shape.value_heads(), shape.state() * shape.state());
        let before = (shape.kernel() - 1) * channels;
        // The rows of both mixers fit in the working row that the configuration counts,
        // and the memory of the block is the share of a recurrent block in a session.
        let context = configuration.shape().trained_context();
        let working = configuration.working_len(context).unwrap();
        assert!(RecurrentRows::len(&configuration).unwrap() <= working);
        assert!(AttentionRows::len(&configuration, context).unwrap() <= working);
        let (blocks, kept) = (configuration.shape(), configuration.attention().key_len());
        let session = blocks.recurrent_blocks() * (before + heads * cells)
            + blocks.attention_blocks() * 2 * kept * context;
        assert_eq!(configuration.session_len(context), Ok(session));
        for (label, states, record) in RULES {
            let (activation, group) = rule(label);
            let mixer = Mixer::new(&configuration, activation);
            // Étant donné l'état d'entrée du premier bloc récurrent et le relevé de ses étapes
            let inputs = state(states, "lookup");
            let [entered, conv, write, forget, gated, left, given] =
                ["entered.0", "conv.0", "write.0", "forget.0", "gated.0", "left.0", "mixer.0"]
                    .map(|name| part(record, name));
            let shared =
                [0, shape.key_heads()].map(|head| part(record, &format!("cells.0.{head}")));
            let len = RecurrentRows::len(&configuration).unwrap();
            let (mut working, mut spare) = (vec![0.0; len], vec![0.0; len]);
            let mut rows = RecurrentRows::split(&configuration, &mut working).unwrap();
            let mut whole = RecurrentRows::split(&configuration, &mut spare).unwrap();
            let mut memory = vec![0.0; before + heads * cells];
            let (mut at_once, mut update, mut other) = (memory.clone(), vec![0.0; n], 0);
            for token in 0..inputs.len() / n {
                // Quand chaque token traverse le bloc, chaque étape partant des valeurs relevées
                let (x, near) = (row(&inputs, n, token), row_ties(record, "entered.0", n, token));
                mixer.recurrent_enter(&weights, x, &mut rows).unwrap();
                let wanted = row(&entered, n, token);
                // Et un arrondi ne s'écarte du relevé que d'un pas, aux seuls endroits listés
                other += hold_rounded(label, &rows.turned()[..n], wanted, &near, group, limit);
                listed += near.len();
                rows.turned()[..n].copy_from_slice(wanted);
                // Alors la convolution, les taux, la mémoire sont ceux du relevé
                let (past, memories) = memory.split_at_mut(before);
                mixer.recurrent_project(&weights, past, &mut rows).unwrap();
                hold(label, rows.projected(), row(&conv, channels, token), limit);
                hold(label, &rows.rates()[..heads], row(&write, heads, token), limit);
                hold(label, &rows.rates()[heads..], row(&forget, heads, token), limit);
                mixer.recurrent_remember(&weights, memories, &mut rows).unwrap();
                for (head, wanted) in [0, shape.key_heads()].into_iter().zip(&shared) {
                    hold(
                        label,
                        &memories[cells * head..][..cells],
                        row(wanted, cells, token),
                        limit,
                    );
                }
                hold(label, rows.gates(), row(&gated, inner, token), limit);
                rows.gates().copy_from_slice(row(&gated, inner, token));
                let near = row_ties(record, "left.0", inner, token);
                mixer.recurrent_leave(&mut rows).unwrap();
                let wanted = row(&left, inner, token);
                other += hold_rounded(label, &rows.turned()[..inner], wanted, &near, group, limit);
                listed += near.len();
                rows.turned()[..inner].copy_from_slice(wanted);
                // Et ce que le bloc ajoute à l'état est celui du relevé
                mixer.recurrent_output(&weights, &mut rows, &mut update).unwrap();
                hold(label, &update, row(&given, n, token), limit);
                // Et sans arrondi, le bloc donne le même résultat d'une seule traite
                if activation == Activation::Float {
                    mixer
                        .recurrent_mix(&weights, x, &mut at_once, &mut whole, &mut update)
                        .unwrap();
                    hold(label, &update, row(&given, n, token), limit);
                }
            }
            let kept =
                [state(states, "memory.0.convolution"), state(states, "memory.0.recurrence")];
            hold(label, &memory[..before], &kept[0], limit);
            hold(label, &memory[before..], &kept[1], limit);
            if activation == Activation::Float {
                assert_eq!(other, 0);
                hold(label, &at_once[..before], &kept[0], limit);
                hold(label, &at_once[before..], &kept[1], limit);
            }
        }
        // A row that is not the one of the model is refused, and nothing is computed.
        let mixer = Mixer::new(&configuration, Activation::Float);
        let mut working = vec![0.0; RecurrentRows::len(&configuration).unwrap()];
        assert_eq!(
            RecurrentRows::split(&configuration, &mut working[1..]).err(),
            Some(Error::InvalidLength)
        );
        let mut rows = RecurrentRows::split(&configuration, &mut working).unwrap();
        let short = vec![0.5; n - 1];
        assert_eq!(mixer.recurrent_enter(&weights, &short, &mut rows), Err(Error::InvalidLength));
        let (mut memory, mut update) = (vec![0.0; before + heads * cells - 1], vec![0.0; n]);
        let refused =
            mixer.recurrent_mix(&weights, &vec![0.5; n], &mut memory, &mut rows, &mut update);
        assert_eq!(refused, Err(Error::InvalidLength));
        assert!(memory.iter().chain(&update).all(|value| *value == 0.0));
    });
    // The records list near ties under the rule that rounds, and the test met them.
    assert!(listed > 0);
    // The judge itself: in a group whose step is one, a value one step away is taken at
    // a listed place and nowhere else, and two steps away nowhere at all.
    let wanted = [127.0, 5.0, -3.0, 0.0];
    let moved = |place: usize, by: f32| {
        let mut found = wanted;
        found[place] += by;
        found
    };
    let size = wanted.len();
    assert_eq!(judged(&wanted, &wanted, &[], size, limit), Ok(0));
    assert_eq!(judged(&moved(1, 1.0), &wanted, &[1], size, limit), Ok(1));
    assert_eq!(judged(&moved(2, -1.0), &wanted, &[1, 2], size, limit), Ok(1));
    assert!(judged(&moved(1, 1.0), &wanted, &[2], size, limit).is_err());
    assert!(judged(&moved(1, 1.0), &wanted, &[], size, limit).is_err());
    assert!(judged(&moved(1, 2.0), &wanted, &[1], size, limit).is_err());
    assert!(judged(&moved(1, 0.5), &wanted, &[1], size, limit).is_err());
    assert!(judged(&moved(1, f32::NAN), &wanted, &[1], size, limit).is_err());
}

#[test]
fn bdd_h07_gated_attention() {
    let limit = bound("states", "scaled");
    let file = Stored::of(3, &ATTENTIVE);
    record::read(&record::directory(record::A), |configuration| {
        let configuration = configuration.unwrap();
        let (n, attention, weights) =
            (configuration.shape().embedding(), configuration.attention(), file.attention());
        let (mixed, kept, head) = (attention.query_len(), attention.key_len(), attention.head());
        let rotary = configuration.positions().rotary();
        assert!(rotary < head);
        for (label, states, record) in RULES {
            let (activation, group) = rule(label);
            let mixer = Mixer::new(&configuration, activation);
            // Étant donné l'état d'entrée du premier bloc d'attention du petit modèle
            let inputs = state(states, "block.2");
            let tokens = inputs.len() / n;
            let [entered, gated, left, given] =
                ["entered.3", "gated.3", "left.3", "mixer.3"].map(|name| part(record, name));
            // The rows are cut for the whole context of the model: a token of the text
            // sees no more than the tokens before it.
            let context = configuration.shape().trained_context();
            assert!(tokens + 2 < context);
            let len = AttentionRows::len(&configuration, context).unwrap();
            let (mut working, mut spare) = (vec![0.0; len], vec![0.0; len]);
            let mut rows = AttentionRows::split(&configuration, context, &mut working).unwrap();
            let mut whole = AttentionRows::split(&configuration, context, &mut spare).unwrap();
            let (mut keys, mut held) = (vec![0.0; kept * tokens], vec![0.0; kept * tokens]);
            let (mut cache, mut update, mut other) =
                (vec![0.0; 2 * kept * context], vec![0.0; n], 0);
            for token in 0..tokens {
                // Quand chaque token traverse l'attention en voyant ceux qui le précèdent
                let (x, near) = (row(&inputs, n, token), row_ties(record, "entered.3", n, token));
                mixer.attention_enter(&weights, x, &mut rows).unwrap();
                let wanted = row(&entered, n, token);
                other += hold_rounded(label, &rows.turned()[..n], wanted, &near, group, limit);
                rows.turned()[..n].copy_from_slice(wanted);
                {
                    let key = &mut keys[kept * token..][..kept];
                    let value = &mut held[kept * token..][..kept];
                    mixer.attention_project(&weights, key, value, &mut rows).unwrap();
                    // Et seule la première part de chaque tête tourne avec la position
                    let plain = (rows.queries().to_vec(), key.to_vec());
                    let turned = [token + 1, token + 2, token].map(|place| {
                        rows.queries().copy_from_slice(&plain.0);
                        key.copy_from_slice(&plain.1);
                        mixer.attention_turn(&weights, place, key, &mut rows).unwrap();
                        [rows.queries()[..mixed].to_vec(), key.to_vec()]
                    });
                    for (one, two) in turned[0].iter().zip(&turned[1]) {
                        for (first, second) in one.chunks(head).zip(two.chunks(head)) {
                            assert_ne!(bits(&first[..rotary]), bits(&second[..rotary]));
                            assert_eq!(bits(&first[rotary..]), bits(&second[rotary..]));
                        }
                    }
                    // The gates do not turn, and the values are stored as the table gives them.
                    assert_eq!(bits(&rows.queries()[mixed..]), bits(&plain.0[mixed..]));
                }
                let seen = kept * (token + 1);
                mixer.attention_attend(&keys[..seen], &held[..seen], &mut rows).unwrap();
                // Alors ses clés, ses valeurs et sa sortie sont celles du relevé
                hold(label, rows.mixed(), row(&gated, mixed, token), limit);
                rows.mixed().copy_from_slice(row(&gated, mixed, token));
                let near = row_ties(record, "left.3", mixed, token);
                mixer.attention_leave(&mut rows).unwrap();
                let wanted = row(&left, mixed, token);
                other += hold_rounded(label, &rows.turned()[..mixed], wanted, &near, group, limit);
                rows.turned()[..mixed].copy_from_slice(wanted);
                mixer.attention_output(&weights, &mut rows, &mut update).unwrap();
                hold(label, &update, row(&given, n, token), limit);
                if activation == Activation::Float {
                    mixer
                        .attention_mix(&weights, x, token, &mut cache, &mut whole, &mut update)
                        .unwrap();
                    hold(label, &update, row(&given, n, token), limit);
                }
            }
            let wanted = [state(states, "memory.3.keys"), state(states, "memory.3.values")];
            hold(label, &keys, &wanted[0], limit);
            hold(label, &held, &wanted[1], limit);
            if activation == Activation::Float {
                assert_eq!(other, 0);
                hold(label, &cache[..kept * tokens], &wanted[0], limit);
                hold(label, &cache[kept * context..][..kept * tokens], &wanted[1], limit);
                // What no token reached is as it was.
                assert!(cache[kept * tokens..kept * context].iter().all(|value| *value == 0.0));
            }
        }
    });
}

#[test]
fn bdd_h23_attention_ends() {
    let limit = bound("states", "scaled");
    let file = Stored::of(3, &ATTENTIVE);
    let case = &lines(CASE, "last")[0];
    let number = |name: &str| field(case, name).parse::<usize>().unwrap();
    let hexadecimal = |name: &str| u32::from_str_radix(field(case, name), 16).unwrap();
    let recorded = |name: &str| {
        let line = &lines(CASE, name)[0];
        let row = values(line[1]);
        assert_eq!(row.len(), line[0].parse::<usize>().unwrap(), "{name}");
        row
    };
    let (heads, kv, head, tokens) =
        (number("heads"), number("kv_heads"), number("head"), number("tokens"));
    let (mixed, kept) = (heads * head, kv * head);
    let names = ["queries", "gates", "key", "value", "query_gain", "key_gain", "keys", "values"];
    let counts = [mixed, mixed, kept, kept, head, head, (tokens - 1) * kept, (tokens - 1) * kept];
    let drawn: Vec<Vec<f32>> = (0..names.len())
        .map(|at| {
            let seed =
                hexadecimal("seed").wrapping_add(hexadecimal("step").wrapping_mul(at as u32));
            let (low, high) = field(case, names[at]).split_once(',').unwrap();
            Words(seed).uniform(counts[at], word(low), word(high))
        })
        .collect();
    // The small model, with the longest context that the campaign of the bench proposes.
    let mut model = record::directory(record::A);
    model.set(CONTEXT, u32_value(u32::try_from(tokens).unwrap()));
    record::read(&model, |configuration| {
        let configuration = configuration.unwrap();
        let (attention, positions) = (configuration.attention(), configuration.positions());
        let figures =
            (attention.heads(), attention.kv_heads(), attention.head(), positions.rotary());
        assert_eq!(figures, (heads, kv, head, number("rotary")));
        let sections = positions.sections().map(|section| section.to_string()).join(",");
        assert_eq!(sections, field(case, "sections"));
        assert_eq!(positions.freq_base().to_bits(), hexadecimal("base"));
        assert_eq!(configuration.rms_epsilon().to_bits(), hexadecimal("epsilon"));
        let gains = [stored(&drawn[4]), stored(&drawn[5])];
        let weights = AttentionWeights {
            query_norm: Floats::new(&gains[0]).unwrap(),
            key_norm: Floats::new(&gains[1]).unwrap(),
            ..file.attention()
        };
        let mixer = Mixer::new(&configuration, Activation::Float);
        let mut working = vec![0.0; AttentionRows::len(&configuration, tokens).unwrap()];
        let mut rows = AttentionRows::split(&configuration, tokens, &mut working).unwrap();
        let projected = |rows: &mut AttentionRows<'_>| {
            rows.queries()[..mixed].copy_from_slice(&drawn[0]);
            rows.queries()[mixed..].copy_from_slice(&drawn[1]);
        };
        // Étant donné un cache vide
        projected(&mut rows);
        let (mut key, value) = (drawn[2].clone(), drawn[3].clone());
        mixer.attention_turn(&weights, 0, &mut key, &mut rows).unwrap();
        mixer.attention_attend(&key, &value, &mut rows).unwrap();
        // Alors à la première position il ne voit que lui-même, avec un poids de un
        assert_eq!(rows.shares()[0], 1.0);
        let own = (0..heads).flat_map(|at| value[head * (at * kv / heads)..][..head].to_vec());
        let mut alone: Vec<f32> = own.collect();
        gate_f32(&mut alone, &drawn[1]).unwrap();
        assert_eq!(bits(rows.mixed()), bits(&alone));
        // puis un cache auquel il ne manque qu'une position
        projected(&mut rows);
        let (mut keys, mut held) = (drawn[6].clone(), drawn[7].clone());
        keys.extend_from_slice(&drawn[2]);
        held.extend_from_slice(&drawn[3]);
        let last = kept * (tokens - 1);
        mixer.attention_turn(&weights, tokens - 1, &mut keys[last..], &mut rows).unwrap();
        // Et à la dernière position du plus grand contexte proposé, ses clés, son angle
        // et sa sortie sont ceux du relevé
        hold("angle", rows.table(), &recorded("angle"), limit);
        hold("query", &rows.queries()[..mixed], &recorded("query"), limit);
        hold("key", &keys[last..], &recorded("key"), limit);
        mixer.attention_attend(&keys, &held, &mut rows).unwrap();
        hold("output", rows.mixed(), &recorded("output"), limit);
        // A place past the context has no row to be seen from.
        projected(&mut rows);
        let past = mixer.attention_turn(&weights, tokens, &mut key, &mut rows);
        assert_eq!(past, Err(Error::RowOutOfRange));
        assert_eq!(AttentionRows::len(&configuration, tokens + 1), None);
        assert_eq!(AttentionRows::len(&configuration, 0), None);
        // Et des scores d'attention très grands ou tous égaux donnent des poids finis de somme un
        let large = 1.0e15_f32;
        for (query, spread) in [(0.0, 0.0), (1.0, 0.0), (large, large)] {
            rows.queries()[..mixed].fill(query);
            rows.queries()[mixed..].fill(0.0);
            for (token, key) in keys.chunks_mut(kept).enumerate() {
                let side = if token % 2 == 0 { 1.0 } else { -1.0 };
                key.fill(1.0 + side * spread * (1.0 + token as f32 / tokens as f32));
            }
            mixer.attention_attend(&keys, &held, &mut rows).unwrap();
            let shares = rows.shares().to_vec();
            assert!(shares.iter().all(|share| share.is_finite() && (0.0..=1.0).contains(share)));
            let sum: f64 = shares.iter().map(|share| f64::from(*share)).sum();
            assert!((sum - 1.0).abs() <= limit, "{query:e} {spread:e}: {sum}");
            let top = shares.iter().fold(0.0_f32, |top, share| top.max(*share));
            if spread == 0.0 {
                assert!(shares.iter().all(|share| share.to_bits() == shares[0].to_bits()));
            } else {
                assert_eq!(top, 1.0);
            }
            assert!(rows.mixed().iter().all(|value| value.is_finite()));
        }
    });
}

#[test]
fn bdd_h21_head_order() {
    let limit = bound("states", "scaled");
    let file = Stored::of(0, &RECURRENT);
    for grouped in [true, false] {
        // Étant donné un petit modèle à têtes de valeurs regroupées, dont chaque tête
        // porte une marque distincte
        let mut model = record::directory(record::A);
        model.set(GROUPED, record::truth(grouped));
        record::read(&model, |configuration| {
            let configuration = configuration.unwrap();
            let (shape, rotation) = (configuration.recurrent(), configuration.rotation());
            let (size, keys, heads) = (shape.state(), shape.key_heads(), shape.value_heads());
            assert!(rotation.grouped() == grouped && heads > keys && heads <= size);
            let (mixer, weights) =
                (Mixer::new(&configuration, Activation::Float), file.recurrent());
            let mut working = vec![0.0; RecurrentRows::len(&configuration).unwrap()];
            let mut rows = RecurrentRows::split(&configuration, &mut working).unwrap();
            // The mark of a head is the place of its only value: a query and a key at the
            // place of their key head, a value at the place of its value head.
            rows.projected().fill(0.0);
            for head in 0..keys {
                rows.projected()[size * head + head] = 1.0;
                rows.projected()[size * (keys + head) + head] = 1.0;
            }
            for head in 0..heads {
                rows.projected()[size * (2 * keys + head) + head] = 1.0;
            }
            rows.rates().fill(1.0);
            rows.gates().fill(3.0);
            let mut memory = vec![0.0; heads * size * size];
            // Quand un token traverse la récurrence
            mixer.recurrent_remember(&weights, &mut memory, &mut rows).unwrap();
            let places = |values: &[f32]| -> Vec<usize> {
                (0..values.len()).filter(|at| values[*at] != 0.0).collect()
            };
            for head in 0..heads {
                // Alors chaque tête de valeurs lit la tête de clés que la référence lui associe
                let written = places(&memory[size * size * head..][..size * size]);
                assert_eq!(written, [size * (head % keys) + head], "head {head}");
                assert_eq!(places(&rows.gates()[size * head..][..size]), [head]);
            }
            // Et la sortie remet les têtes dans l'ordre attendu par la projection suivante
            let given = rows.gates().to_vec();
            mixer.recurrent_leave(&mut rows).unwrap();
            let mut left = rows.turned()[..shape.inner_len()].to_vec();
            let signs = rotation.signs(left.len());
            assert!(signs.is_some());
            unfold_f32(&mut left, signs, rotation.block()).unwrap();
            let repeat = heads / keys;
            for slot in 0..heads {
                let head = if grouped { slot / repeat + keys * (slot % repeat) } else { slot };
                let wanted = &given[size * head..][..size];
                hold("order", &left[size * slot..][..size], wanted, limit);
            }
        });
    }
    // Et un regroupement que le moteur ne connaît pas est refusé
    let mut model = record::directory(record::A);
    model.set(KEY_HEADS, u32_value(3));
    let refusal = record::refusal(&model);
    assert_eq!(refusal, Some(ModelRefusal::KeysDisagree(KEY_HEADS, VALUE_HEADS)));
}
