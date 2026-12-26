//! Scenarios B01 to B06 of features/block.feature: the product of a table by
//! a row, one token through one block, and the scores of the output.
//!
//! The file of the small model is built in memory, as tests/weights.rs builds
//! it. fixtures/block/small_block.tsv states what the products, the steps and
//! the scores must give. scripts/model_block.py writes that record with no
//! code of the crate, each result held against exact arithmetic.
#[path = "support/block_record.rs"]
mod support;

use support::model::{digest, views, ModelFile, View};
use support::words::{assert_expected, fingerprint, row};
use support::{bits, fields, record, recorded, rows_of, text};
use tacosgpu_core::{
    embedding_f32, BlockWeights, Error, Gguf, GgufLimits, ModelConfiguration, ModelWeights,
    Q1Matrix,
};

/// Room for the 15 pairs and the 24 tensors of the small model, and for a few more.
const INDEX: usize = 64;
/// A value that no result of these tests is: a row still full of it was not written.
const UNWRITTEN: f32 = -7.5;
/// Values that are no finite number.
const NO_NUMBER: [f32; 3] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
/// Half-floats: the scales 0.5, 1 and 2.
const HALF: u16 = 0x3800;
const ONE: u16 = 0x3c00;
const TWO: u16 = 0x4000;
/// The first position that a 32-bit float does not tell from the next one.
const SHARED_FROM: u32 = 1 << 24;
/// What a case changes in a step, and the value that a case replaces in it.
type Alter = fn(&mut Step);
type Place = fn(&mut Step) -> &mut f32;

/// 2 to the power `exponent`, for a power that a 32-bit float holds.
fn power_of_two(exponent: u32) -> f32 {
    f32::from_bits((exponent + 127) << 23)
}

/// The weights of the small model, read from the bytes of its file.
fn with_small<T>(check: impl FnOnce(&ModelWeights<'_, '_>) -> T) -> T {
    let file = ModelFile::small().bytes();
    let mut index = [0_usize; INDEX];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut index).expect("the whole file");
    check(&ModelWeights::read(&gguf).expect("the weights of a dense Qwen3"))
}

/// The configuration of the pinned model, from the directory that its record describes.
fn pinned_configuration() -> ModelConfiguration {
    let directory = record::directory(record::PINNED);
    let bytes = directory.bytes();
    let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
    let gguf = Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index);
    ModelConfiguration::read(&gguf.expect("the directory")).expect("the pinned figures")
}

/// The 15 tables of the weights, in the order of the engine, each under the name of its tensor.
fn tables<'a>(weights: &ModelWeights<'a, '_>) -> Vec<(String, Q1Matrix<'a>)> {
    let table = |(name, view)| match view {
        View::Table(table) => Some((name, table)),
        View::Gains(_) => None,
    };
    views(weights).into_iter().filter_map(table).collect()
}

/// Take the tokens of the record through every block, each seeing those
/// before it. `filler` is what the working row and the place of each token
/// hold before; the working row is `extra` values longer than a block needs.
/// Gives the lines of the steps, as the record writes them, and the last
/// state of each token.
///
/// At each step, the rows of the tokens before must stay as they were, and
/// so must the working row past what the block needs.
fn through_blocks(
    weights: &ModelWeights<'_, '_>,
    filler: f32,
    extra: usize,
) -> (Vec<String>, Vec<Vec<f32>>) {
    let configuration = weights.configuration();
    let (width, blocks) = (configuration.shape().embedding, configuration.shape().blocks);
    let row = configuration.attention().key_len();
    let text = text();
    let mut keys = vec![vec![filler; row * text.len()]; blocks];
    let mut values = keys.clone();
    let (mut lines, mut last) = (Vec::new(), Vec::new());
    for (before, &(token, position)) in text.iter().enumerate() {
        let mut state = vec![filler; width];
        embedding_f32(&weights.tokens(), &[token], &mut state).unwrap();
        for block in 0..blocks {
            let (visible, start) = (before + 1, before * row);
            let needed = configuration.block_working_len(visible).unwrap();
            let mut working = vec![filler; needed];
            working.extend(vec![UNWRITTEN; extra]);
            let seen_keys = &mut keys[block][..start + row];
            let seen_values = &mut values[block][..start + row];
            let earlier = (bits(&seen_keys[..start]), bits(&seen_values[..start]));
            let own = weights.block(block).expect("a block of the model");
            let advanced = own.advance(position, &mut state, seen_keys, seen_values, &mut working);
            assert_eq!(advanced, Ok(()), "block {block}, token {token}");
            assert_eq!((bits(&seen_keys[..start]), bits(&seen_values[..start])), earlier);
            assert_eq!(bits(&working[needed..]), bits(&vec![UNWRITTEN; extra]));
            lines.push(format!(
                "step\tblock={block}\ttoken={token}\tposition={position}\tvisible={visible}\
                 \tstate=fnv:{:016x}\tkey=fnv:{:016x}\tvalue=fnv:{:016x}",
                fingerprint(&state),
                fingerprint(&seen_keys[start..]),
                fingerprint(&seen_values[start..])
            ));
        }
        last.push(state);
    }
    (lines, last)
}

/// Everything that a block takes for one token.
#[derive(Clone)]
struct Step {
    position: u32,
    state: Vec<f32>,
    keys: Vec<f32>,
    values: Vec<f32>,
    working: Vec<f32>,
}

impl Step {
    /// The second token of the text in front of the first block, which has
    /// seen the first token: two rows of keys and of values, the first ones
    /// written by the block.
    fn second_token(weights: &ModelWeights<'_, '_>) -> Self {
        let configuration = weights.configuration();
        let row = configuration.attention().key_len();
        let [(first, first_position), (second, position)] = text()[..2] else { panic!("a text") };
        let mut state = vec![f32::NAN; configuration.shape().embedding];
        let (mut keys, mut values) = (vec![UNWRITTEN; 2 * row], vec![UNWRITTEN; 2 * row]);
        let mut working = vec![UNWRITTEN; configuration.block_working_len(2).unwrap()];
        let block = weights.block(0).expect("the first block");
        embedding_f32(&weights.tokens(), &[first], &mut state).unwrap();
        let (key, value) = (&mut keys[..row], &mut values[..row]);
        block.advance(first_position, &mut state, key, value, &mut working).unwrap();
        embedding_f32(&weights.tokens(), &[second], &mut state).unwrap();
        working.fill(UNWRITTEN);
        Self { position, state, keys, values, working }
    }

    fn advance(&mut self, block: &BlockWeights<'_>) -> Result<(), Error> {
        let Self { position, state, keys, values, working } = self;
        block.advance(*position, state, keys, values, working)
    }

    /// Every word that a block could write.
    fn words(&self) -> [Vec<u32>; 4] {
        [&self.state, &self.keys, &self.values, &self.working].map(|values| bits(values))
    }
}

/// The two `edge` lines: one more token in front of the first block, seeing
/// the three of the text. First the row of token 1 at the largest position
/// that 32 bits hold, then a state of zeros at position 12.
fn edge_lines(weights: &ModelWeights<'_, '_>) -> Vec<String> {
    let configuration = weights.configuration();
    let (width, row) = (configuration.shape().embedding, configuration.attention().key_len());
    let block = weights.block(0).expect("the first block");
    let visible = text().len() + 1;
    let mut working = vec![f32::NAN; configuration.block_working_len(visible).unwrap()];
    let (mut keys, mut values) = (vec![f32::NAN; visible * row], vec![f32::NAN; visible * row]);
    for (before, (token, position)) in text().into_iter().enumerate() {
        let mut state = vec![f32::NAN; width];
        embedding_f32(&weights.tokens(), &[token], &mut state).unwrap();
        let (seen_keys, seen_values) =
            (&mut keys[..(before + 1) * row], &mut values[..(before + 1) * row]);
        block.advance(position, &mut state, seen_keys, seen_values, &mut working).unwrap();
    }
    let mut second_row = vec![f32::NAN; width];
    embedding_f32(&weights.tokens(), &[1], &mut second_row).unwrap();
    let edges = [("last-position", u32::MAX, second_row), ("zeros", 12, vec![0.0; width])];
    let line = |(name, position, mut state): (&str, u32, Vec<f32>)| {
        assert_eq!(
            block.advance(position, &mut state, &mut keys, &mut values, &mut working),
            Ok(())
        );
        let own = keys.len() - row;
        format!(
            "edge\t{name}\tblock=0\tposition={position}\tvisible={visible}\
             \tstate=fnv:{:016x}\tkey=fnv:{:016x}\tvalue=fnv:{:016x}",
            fingerprint(&state),
            fingerprint(&keys[own..]),
            fingerprint(&values[own..])
        )
    };
    edges.into_iter().map(line).collect()
}

#[test]
fn bdd_b01_table_by_row() {
    // Étant donné les poids du petit modèle, dont le fichier est octet pour octet celui du relevé
    let file = ModelFile::small().bytes();
    let stated = format!("file\tbytes={}\tfnv:{:016x}", file.len(), digest(&file));
    assert_eq!(recorded("file"), [stated]);
    with_small(|weights| {
        // Quand je multiplie chacune des 15 tables par la rangée tirée pour elle
        let (all, products) = (tables(weights), fields("product"));
        let names: Vec<&str> = all.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, products.iter().map(|line| line[0]).collect::<Vec<_>>());
        assert_eq!(names.len(), 15);

        // Alors chaque résultat a l'empreinte que le script Python a relevée
        for (line, (name, table)) in products.iter().zip(&all) {
            let [_, drawn, expected] = line[..] else { panic!("{line:?}") };
            let mut output = vec![f32::NAN; table.rows()];
            assert_eq!(table.gemv_f32(&row(drawn), &mut output), Ok(()), "{name}");
            assert_expected(name, &output, expected);
        }

        // Et la table des tokens, multipliée par les cinq rangées écrites en toutes lettres, donne mot pour mot les résultats relevés
        let (tokens, written) = (weights.tokens(), fields("written"));
        let labels: Vec<&str> = written.iter().map(|line| line[0]).collect();
        assert_eq!(labels, ["order", "sum", "rounding", "lanes", "groups"]);
        for line in &written {
            let [label, tensor, input, expected] = line[..] else { panic!("{line:?}") };
            assert_eq!(tensor, "token_embd.weight");
            let mut output = vec![f32::NAN; tokens.rows()];
            assert_eq!(tokens.gemv_f32(&row(input), &mut output), Ok(()), "{label}");
            assert_expected(label, &output, expected);
        }
    });

    // Et une somme qui sort des 32 bits en cours de route puis y revient est un résultat comme un autre
    let bytes = rows_of(&[ONE]);
    let ones = Q1Matrix::new(1, 128, &bytes).expect("one row of weights of 1");
    let mut input = [0.0_f32; 128];
    input[..5].copy_from_slice(&[f32::MAX, f32::MAX, -f32::MAX, -f32::MAX, 1.5]);
    let mut output = [f32::NAN];
    assert_eq!(ones.gemv_f32(&input, &mut output), Ok(()));
    assert_eq!(output[0].to_bits(), 1.5_f32.to_bits());
}

#[test]
fn bdd_b02_product_refused() {
    with_small(|weights| {
        // Étant donné chaque table du petit modèle
        for (name, table) in tables(weights) {
            let (rows, cols) = (table.rows(), table.cols());
            let input = vec![0.25_f32; cols];
            let mut output = vec![UNWRITTEN; rows];
            let untouched = bits(&output);

            // Quand je lui donne une rangée ou une sortie d'une autre longueur
            // Alors le produit est refusé, la sortie intacte
            for len in [0, cols - 1, cols + 1] {
                let other = vec![0.25_f32; len];
                assert_eq!(
                    table.gemv_f32(&other, &mut output),
                    Err(Error::InvalidLength),
                    "{name}"
                );
            }
            assert_eq!(bits(&output), untouched, "{name}");
            for len in [0, rows - 1, rows + 1] {
                let mut other = vec![UNWRITTEN; len];
                assert_eq!(table.gemv_f32(&input, &mut other), Err(Error::InvalidLength), "{name}");
                assert_eq!(bits(&other), bits(&vec![UNWRITTEN; len]), "{name}");
            }

            // Et une rangée dont la dernière valeur est infinie ou n'est pas un nombre est refusée, la sortie intacte
            for bad in NO_NUMBER {
                let mut other = input.clone();
                other[cols - 1] = bad;
                assert_eq!(
                    table.gemv_f32(&other, &mut output),
                    Err(Error::NonFiniteInput),
                    "{name}"
                );
                assert_eq!(bits(&output), untouched, "{name}");

                // Et une longueur fautive passe avant une valeur fautive
                let found = table.gemv_f32(&other, &mut output[..rows - 1]);
                assert_eq!(found, Err(Error::InvalidLength), "{name}");
                other.push(0.25);
                assert_eq!(
                    table.gemv_f32(&other, &mut output),
                    Err(Error::InvalidLength),
                    "{name}"
                );
                assert_eq!(bits(&output), untouched, "{name}");
            }

            // Et une rangée des plus grandes valeurs finies donne un résultat qui sort des 32 bits : refusé
            let largest = vec![f32::MAX; cols];
            assert_eq!(
                table.gemv_f32(&largest, &mut output),
                Err(Error::NonFiniteOutput),
                "{name}"
            );
        }
    });

    // Et le plus grand résultat fini est accepté, et une somme qui le dépasse à la dernière ligne seulement est refusée
    let bytes = rows_of(&[HALF, ONE]);
    let table = Q1Matrix::new(2, 128, &bytes).expect("a row of weights of 0.5 and a row of 1");
    let mut input = [0.0_f32; 128];
    input[127] = f32::MAX;
    let mut output = [UNWRITTEN; 2];
    assert_eq!(table.gemv_f32(&input, &mut output), Ok(()));
    assert_eq!(bits(&output), bits(&[f32::MAX / 2.0, f32::MAX]));
    // The step between the largest floats is 2^104. A sum under halfway to
    // the float that would follow the largest is the largest; halfway, it is
    // rounded up and leaves the range.
    input[126] = power_of_two(102);
    assert_eq!(table.gemv_f32(&input, &mut output), Ok(()));
    assert_eq!(output[1].to_bits(), f32::MAX.to_bits());
    input[126] = power_of_two(103);
    assert_eq!(table.gemv_f32(&input, &mut output), Err(Error::NonFiniteOutput));
    // Twice the largest in the last row only: the first row is within the
    // range and written, and the refusal is the one of the last row.
    input[126] = f32::MAX;
    output = [UNWRITTEN; 2];
    assert_eq!(table.gemv_f32(&input, &mut output), Err(Error::NonFiniteOutput));
    assert_eq!(bits(&output), bits(&[f32::MAX, UNWRITTEN]));

    // Et un produit infini est refusé, comme l'infini moins l'infini
    let bytes = rows_of(&[TWO]);
    let twice = Q1Matrix::new(1, 128, &bytes).expect("one row of weights of 2");
    let mut input = [0.0_f32; 128];
    input[127] = f32::MAX;
    assert_eq!(twice.gemv_f32(&input, &mut [0.0]), Err(Error::NonFiniteOutput));
    input[126] = -f32::MAX;
    assert_eq!(twice.gemv_f32(&input, &mut [0.0]), Err(Error::NonFiniteOutput));
    // Half the largest, twice, is the largest: this table refuses nothing else.
    input[126] = 0.0;
    input[127] = f32::MAX / 2.0;
    let mut output = [UNWRITTEN];
    assert_eq!(twice.gemv_f32(&input, &mut output), Ok(()));
    assert_eq!(output[0].to_bits(), f32::MAX.to_bits());
}

#[test]
fn bdd_b03_tokens_through_blocks() {
    // Étant donné trois tokens du petit modèle, aux positions 0, 3 et 11
    assert_eq!(text(), [(4, 0), (0, 3), (2, 11)]);
    with_small(|weights| {
        // Quand chaque token traverse les deux blocs, en voyant les tokens qui le précèdent
        let (lines, states) = through_blocks(weights, 0.0, 0);

        // Alors après chacune des six étapes, l'état, la clé et la valeur du token ont l'empreinte relevée par le script Python
        assert_eq!(lines, recorded("step"));
        assert_eq!(lines.len(), 6);

        // Et les mêmes mots sortent quand la rangée de travail et la place du token ne contenaient aucun nombre
        for filler in NO_NUMBER {
            let (other_lines, other_states) = through_blocks(weights, filler, 0);
            assert_eq!(other_lines, lines);
            for (other, state) in other_states.iter().zip(&states) {
                assert_eq!(bits(other), bits(state));
            }
        }

        // Et les clés et les valeurs des tokens précédents restent intactes
        // `through_blocks` holds it at each step: four of the six steps see a token before.
        let seeing: Vec<&String> =
            lines.iter().filter(|line| !line.contains("\tvisible=1\t")).collect();
        assert_eq!(seeing.len(), 4);

        // Et un quatrième token à la plus grande position que 32 bits tiennent, puis un état de zéros, ont devant le premier bloc les empreintes relevées
        let edges = edge_lines(weights);
        assert_eq!(edges, recorded("edge"));
        assert!(edges[0].contains("\tposition=4294967295\t") && edges.len() == 2);

        // Et le deuxième token, à la même position et depuis le même état mais sans voir le premier, sort du premier bloc avec un autre état, celui que le script a relevé pour lui seul, et avec la même clé et la même valeur
        let block = weights.block(0).expect("the first block");
        let row = weights.configuration().attention().key_len();
        let mut seeing = Step::second_token(weights);
        let mut alone = seeing.clone();
        // Only the rows of the first token go: the token keeps its own place.
        (alone.keys, alone.values) = (alone.keys.split_off(row), alone.values.split_off(row));
        assert_eq!((seeing.advance(&block), alone.advance(&block)), (Ok(()), Ok(())));
        assert_ne!(bits(&seeing.state), bits(&alone.state));
        let state_of = |step: &Step| format!("\tstate=fnv:{:016x}", fingerprint(&step.state));
        let second =
            format!("step\tblock=0\ttoken=0\tposition=3\tvisible=2{}\t", state_of(&seeing));
        assert!(lines[2].starts_with(&second), "{}", lines[2]);
        let lone = format!("alone\tblock=0\ttoken=0\tposition=3\tvisible=1{}", state_of(&alone));
        assert_eq!(vec![lone], recorded("alone"));
        assert_eq!(bits(&seeing.keys[row..]), bits(&alone.keys));
        assert_eq!(bits(&seeing.values[row..]), bits(&alone.values));

        // Et aux positions 16 777 216 et 16 777 217, qu'un nombre flottant à 32 bits ne sépare plus, le bloc donne les mêmes mots, et d'autres à la position d'avant comme à celle d'après
        let at = |position: u32| {
            let mut step = Step::second_token(weights);
            step.position = position;
            assert_eq!(step.advance(&block), Ok(()));
            step.words()
        };
        assert_eq!(at(SHARED_FROM), at(SHARED_FROM + 1));
        assert_ne!(at(SHARED_FROM - 1), at(SHARED_FROM));
        assert_ne!(at(SHARED_FROM + 1), at(SHARED_FROM + 2));
    });
}

#[test]
fn bdd_b04_block_refused() {
    with_small(|weights| {
        // Étant donné le deuxième token du texte, devant le premier bloc qui a déjà vu le premier
        let block = weights.block(0).expect("the first block");
        let ready = Step::second_token(weights);
        let row = ready.keys.len() / 2;
        let mut accepted = ready.clone();
        assert_eq!(accepted.advance(&block), Ok(()));
        let state = format!("\tstate=fnv:{:016x}\t", fingerprint(&accepted.state));
        assert!(recorded("step")[2].contains(&state), "{state}");

        // Quand je donne un état, des clés, des valeurs ou une rangée de travail d'une longueur fautive
        let lengths: [(&str, Alter); 10] = [
            ("a state one value short", |step| step.state.truncate(step.state.len() - 1)),
            ("a state one value longer", |step| step.state.push(0.0)),
            ("no state", |step| step.state.clear()),
            ("no row of keys nor of values", |step| {
                step.keys.clear();
                step.values.clear();
            }),
            ("keys and values one value short of two rows", |step| {
                step.keys.truncate(step.keys.len() - 1);
                step.values.truncate(step.values.len() - 1);
            }),
            ("keys and values one value past two rows", |step| {
                step.keys.push(0.0);
                step.values.push(0.0);
            }),
            ("values one row short of the keys", |step| step.values.truncate(step.keys.len() / 2)),
            ("values one row past the keys", |step| {
                step.values.extend(vec![0.0; step.keys.len() / 2])
            }),
            ("a working row one value short", |step| step.working.truncate(step.working.len() - 1)),
            ("no working row", |step| step.working.clear()),
        ];
        for (what, alter) in &lengths {
            let mut step = ready.clone();
            alter(&mut step);
            let before = step.words();

            // Alors le bloc refuse, et rien n'est écrit
            assert_eq!(step.advance(&block), Err(Error::InvalidLength), "{what}");
            assert_eq!(step.words(), before, "{what}");
        }

        // Et un état, une clé ou une valeur d'un token précédent dont la dernière valeur est infinie ou n'est pas un nombre est refusé, et rien n'est écrit
        let places: [(&str, Place); 3] = [
            ("the last value of the state", |step| step.state.last_mut().unwrap()),
            ("the last value of the key of the token before", |step| {
                let row = step.keys.len() / 2;
                &mut step.keys[row - 1]
            }),
            ("the last value of the value of the token before", |step| {
                let row = step.values.len() / 2;
                &mut step.values[row - 1]
            }),
        ];
        for (what, place) in &places {
            for bad in NO_NUMBER {
                let mut step = ready.clone();
                *place(&mut step) = bad;
                let before = step.words();
                assert_eq!(step.advance(&block), Err(Error::NonFiniteInput), "{what} {bad}");
                assert_eq!(step.words(), before, "{what} {bad}");
            }
        }

        // Et une longueur fautive passe avant une valeur fautive
        for (what, alter) in &lengths {
            let mut step = ready.clone();
            alter(&mut step);
            for values in [&mut step.state, &mut step.keys, &mut step.values] {
                values.iter_mut().take(row).for_each(|value| *value = f32::NAN);
            }
            let before = step.words();
            assert_eq!(step.advance(&block), Err(Error::InvalidLength), "{what}");
            assert_eq!(step.words(), before, "{what}");
        }

        // Et un état des plus grandes valeurs finies est refusé parce que son résultat sort des 32 bits
        let mut step = ready.clone();
        step.state.fill(f32::MAX);
        assert_eq!(step.advance(&block), Err(Error::NonFiniteOutput));

        // Et des valeurs précédentes aussi grandes sont refusées de même, plus loin dans le bloc
        let mut step = ready.clone();
        step.values[..row].fill(f32::MAX);
        assert_eq!(step.advance(&block), Err(Error::NonFiniteOutput));
        // The key of the token is the one of the accepted step: the block went past it.
        assert_eq!(bits(&step.keys[row..]), bits(&accepted.keys[row..]));
        assert_ne!(bits(&step.keys[row..]), bits(&ready.keys[row..]));
    });
}

#[test]
fn bdd_b05_working_row() {
    // Étant donné la configuration du petit modèle et celle du modèle figé
    let small = with_small(|weights| weights.configuration());
    let pinned = pinned_configuration();
    let rows = |configuration: &ModelConfiguration| {
        let (shape, attention) = (configuration.shape(), configuration.attention());
        let heads = 2 * attention.query_len() + 2 * attention.head();
        3 * shape.embedding + heads + 2 * configuration.feed_forward()
    };
    assert_eq!((rows(&small), rows(&pinned)), (2_688, 22_784));

    // Quand je demande la longueur de la rangée de travail pour un nombre de tokens visibles
    let lines: Vec<String> = (1..=3)
        .map(|visible| (visible, small.block_working_len(visible).unwrap()))
        .map(|(visible, values)| format!("working\tvisible={visible}\tvalues={values}"))
        .collect();

    // Alors le petit modèle en demande 2 688 valeurs et une par token visible, comme le script Python
    assert_eq!(lines, recorded("working"));
    for visible in [0, 1, 3, 4_096] {
        assert_eq!(small.block_working_len(visible), Ok(2_688 + visible));
    }

    // Et le modèle figé en demande 22 784 et une par token visible
    for visible in [0, 1, 512, 32_768] {
        assert_eq!(pinned.block_working_len(visible), Ok(22_784 + visible));
    }

    // Et un nombre de tokens qui fait déborder le compte est refusé, le plus grand compte possible accepté
    for (configuration, fixed) in [(&small, 2_688), (&pinned, 22_784)] {
        assert_eq!(configuration.block_working_len(usize::MAX - fixed), Ok(usize::MAX));
        let past = configuration.block_working_len(usize::MAX - fixed + 1);
        assert_eq!(past, Err(Error::SizeOverflow));
        assert_eq!(configuration.block_working_len(usize::MAX), Err(Error::SizeOverflow));
    }

    // Et une rangée de travail plus longue est acceptée, donne les mêmes mots, et sa fin reste intacte
    with_small(|weights| {
        let (lines, states) = through_blocks(weights, 0.0, 0);
        let (longer_lines, longer_states) = through_blocks(weights, 0.0, 5);
        assert_eq!(longer_lines, lines);
        for (longer, state) in longer_states.iter().zip(&states) {
            assert_eq!(bits(longer), bits(state));
        }
    });
}

#[test]
fn bdd_b06_output_scores() {
    with_small(|weights| {
        // Étant donné l'état de chacun des trois tokens après le dernier bloc
        let (_, states) = through_blocks(weights, 0.0, 0);
        let (width, vocabulary) = (weights.tokens().cols(), weights.tokens().rows());
        assert_eq!((states.len(), width, vocabulary), (3, 256, 5));

        // Quand je demande ses scores de sortie
        let mut lines = Vec::new();
        for (state, (token, position)) in states.iter().zip(text()) {
            let mut scores = vec![f32::NAN; vocabulary];
            let mut working = vec![f32::NAN; 2 * width];
            assert_eq!(weights.write_scores(state, &mut working, &mut scores), Ok(()));
            let words: Vec<String> =
                scores.iter().map(|score| format!("{:08x}", score.to_bits())).collect();
            lines.push(format!("scores\ttoken={token}\tposition={position}\t{}", words.join(",")));

            // Et une rangée de travail plus longue est acceptée, sa fin intacte
            let mut longer = vec![0.0; 2 * width];
            longer.extend([UNWRITTEN; 5]);
            let mut again = vec![0.0; vocabulary];
            assert_eq!(weights.write_scores(state, &mut longer, &mut again), Ok(()));
            assert_eq!(bits(&again), bits(&scores));
            assert_eq!(bits(&longer[2 * width..]), bits(&[UNWRITTEN; 5]));
        }

        // Alors les cinq scores sont mot pour mot ceux du script Python
        assert_eq!(lines, recorded("scores"));

        // Et la rangée du token 0, prise telle quelle dans la table, où l'epsilon du fichier pèse, a mot pour mot les scores relevés
        let mut direct = vec![f32::NAN; width];
        embedding_f32(&weights.tokens(), &[0], &mut direct).unwrap();
        let (mut scores, mut working) = (vec![f32::NAN; vocabulary], vec![f32::NAN; 2 * width]);
        assert_eq!(weights.write_scores(&direct, &mut working, &mut scores), Ok(()));
        let words: Vec<String> =
            scores.iter().map(|score| format!("{:08x}", score.to_bits())).collect();
        assert_eq!(vec![format!("direct\ttoken=0\t{}", words.join(","))], recorded("direct"));

        // What a refusal leaves: whether the working row and the scores are as they were.
        let attempt = |state: &[f32], working: usize, scores: usize| {
            let (mut working, mut scores) = (vec![UNWRITTEN; working], vec![UNWRITTEN; scores]);
            let result = weights.write_scores(state, &mut working, &mut scores);
            let written = working.iter().chain(&scores).any(|value| *value != UNWRITTEN);
            (result, written)
        };
        let state = &states[2];
        let refused = (Err(Error::InvalidLength), false);

        // Et un état, des scores ou une rangée de travail d'une longueur fautive sont refusés, et rien n'est écrit
        let lengths = [
            ("a state one value short", width - 1, 2 * width, vocabulary),
            ("a state one value longer", width + 1, 2 * width + 2, vocabulary),
            ("no state", 0, 2 * width, vocabulary),
            ("scores that are one short", width, 2 * width, vocabulary - 1),
            ("scores that are one more", width, 2 * width, vocabulary + 1),
            ("no score", width, 2 * width, 0),
            ("a working row one value short", width, 2 * width - 1, vocabulary),
            ("no working row", width, 0, vocabulary),
        ];
        for (what, values, working, scores) in lengths {
            let mut given = state.clone();
            given.resize(values, 0.5);
            assert_eq!(attempt(&given, working, scores), refused, "{what}");

            // Et une longueur fautive passe avant une valeur fautive
            given.fill(f32::NAN);
            assert_eq!(attempt(&given, working, scores), refused, "{what}");
        }

        // Et un état dont la dernière valeur est infinie ou n'est pas un nombre est refusé, et rien n'est écrit
        for bad in NO_NUMBER {
            let mut given = state.clone();
            given[width - 1] = bad;
            let found = attempt(&given, 2 * width, vocabulary);
            assert_eq!(found, (Err(Error::NonFiniteInput), false), "{bad}");
        }

        // Et un état des plus grandes valeurs finies est refusé parce que son résultat sort des 32 bits
        let largest = vec![f32::MAX; width];
        assert_eq!(attempt(&largest, 2 * width, vocabulary).0, Err(Error::NonFiniteOutput));
    });
}
