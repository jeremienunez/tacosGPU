//! Scenarios q26 to q29 of features/quantization.feature: a text whose keys and values are
//! kept in 16 bits, through the small models of both families.
//!
//! fixtures/kv states what each text gives; scripts/kv_sessions.py writes it with no code of
//! the crate. The dense reference computes in 32 bits as the engine does: its words are the
//! words of the engine. The hybrid one computes in 64 bits: the engine follows it within the
//! bound `states` of fixtures/hybrid/tolerances.tsv.
// The records of the two families read the files that build a model through the same helpers.
#![allow(clippy::duplicate_mod)]
#[path = "support/session_record.rs"]
#[allow(dead_code, unused_imports)]
mod dense;
#[path = "support/hybrid_run.rs"]
mod hybrid;

use dense::{bits, expected_in, fingerprint, numbers, record, stated, texts_in, ModelFile, Token};
use hybrid::file::small::ternary::bound;
use hybrid::parts::{hold, lines, values};
use tacosgpu_core::GenerationStep::{Limit, Token as Chosen};
use tacosgpu_core::{
    Activation, Error, Gguf, GgufLimits, Greedy, GreedyRequest, Half, HybridGreedy, HybridSession,
    HybridWeights, KvCache, KvLayout, KvRoom, KvStorage, MixerWeights, ModelRefusal, ModelWeights,
    Projection, ProjectionKind, Ptq1Matrix, Q1Matrix, TableProduct,
};

const DENSE: &str = include_str!("../../../fixtures/kv/dense_sixteen_bits.tsv");
const HYBRID: &str = include_str!("../../../fixtures/kv/hybrid_sixteen_bits.tsv");
/// What the rows hold before a text: a number read before it is written would show.
const LEFT: (u32, f32) = (0xffff_ffff, f32::NAN);
const RULE: Activation = Activation::Float;
/// A token that the small dense model gives to end a text, and that the reference never chose.
const EOS: u32 = 1;

fn with_dense<T>(file: &ModelFile, check: impl FnOnce(&ModelWeights<'_, '_>) -> T) -> T {
    let bytes = file.bytes();
    let mut index = [0; 64];
    let gguf = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).unwrap();
    check(&ModelWeights::read(&gguf).unwrap())
}

/// The rows of a room, full of what another text left.
fn rows(layout: KvLayout) -> (Vec<u32>, Vec<f32>) {
    (vec![LEFT.0; layout.words()], vec![LEFT.1; layout.desk_len()])
}

/// A 16-bit number that the cache may hold, in 32 bits: normal, or zero without a sign.
fn opened(half: u16) -> f32 {
    let (exponent, fraction) = (i32::from(half >> 10 & 31), f32::from(half & 1023));
    assert!(half == 0 || (1..31).contains(&exponent), "{half:04x}");
    let size = (1.0 + fraction / 1024.0) * 2_f32.powi(exponent - 15);
    match half {
        0 => 0.0,
        _ if half >> 15 == 0 => size,
        _ => -size,
    }
}

/// What each block keeps of a text of `tokens` tokens, its keys then its values, read by hand:
/// two numbers in a word, the first in the low bits. The places after the text must be as
/// they were left.
fn kept(layout: KvLayout, words: &[u32], blocks: usize, tokens: usize) -> Vec<[Vec<f32>; 2]> {
    let side = |side: &[u32]| {
        let (written, rest) = side.split_at(side.len() / layout.context() * tokens);
        assert!(rest.iter().all(|word| *word == LEFT.0));
        written.iter().flat_map(|word| [*word as u16, (word >> 16) as u16]).map(opened).collect()
    };
    let blocks = words.chunks_exact(words.len() / blocks);
    blocks.map(|own| own.split_at(own.len() / 2)).map(|(k, v)| [side(k), side(v)]).collect()
}

/// A product that writes an infinite number in one of its results.
struct Faulty {
    calls: usize,
    at: usize,
}

impl Faulty {
    fn at(at: usize) -> Self {
        Self { calls: 0, at }
    }

    fn never() -> Self {
        Self::at(usize::MAX)
    }

    fn spoil(&mut self, output: &mut [f32]) {
        if self.calls == self.at {
            output[output.len() - 1] = f32::INFINITY;
        }
        self.calls += 1;
    }
}

impl<'a> Projection<'a> for Faulty {
    fn project(
        &mut self,
        _: ProjectionKind,
        matrix: Q1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        matrix.gemv_f32(input, output)?;
        self.spoil(output);
        Ok(())
    }
}

/// The same for a hybrid model, where the table is known by the place of its bytes.
struct FaultyTable(Option<*const u8>);

impl<'a> TableProduct<'a> for FaultyTable {
    fn product(
        &mut self,
        table: Ptq1Matrix<'a>,
        input: &[f32],
        output: &mut [f32],
    ) -> Result<(), Error> {
        table.gemv_f32(input, output)?;
        if self.0 == Some(table.packed_bytes().as_ptr()) {
            output[0] = f32::INFINITY;
        }
        Ok(())
    }
}

/// The small dense model with gains that take the second block out of the 32-bit range.
fn overflowing() -> ModelFile {
    let mut file = ModelFile::small();
    for gain in file.payload("blk.1.attn_norm.weight").chunks_exact_mut(4) {
        gain.copy_from_slice(&f32::MAX.to_le_bytes());
    }
    file
}

/// Take a text through the small dense model in 16 bits: what each token gives. Before each
/// token, the same token is refused by the weights that overflow.
fn dense_text(weights: &ModelWeights<'_, '_>, text: &[u32], context: usize) -> Vec<Token> {
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let layout = configuration.kv_layout(KvStorage::F16, context).unwrap();
    let (mut words, mut desk) = rows(layout);
    let room = KvRoom::new(layout, &mut words, &mut desk).unwrap();
    let mut cache = KvCache::stored(&configuration, room).unwrap();
    assert_eq!((cache.context(), cache.tokens()), (context, 0));
    let mut state = vec![LEFT.1; shape.embedding];
    let mut working = vec![LEFT.1; configuration.block_working_len(context).unwrap()];
    let mut scores = vec![LEFT.1; shape.vocabulary];
    let mut seen = Vec::new();
    for &token in text {
        let held = cache.tokens();
        let refused = with_dense(&overflowing(), |faulty| {
            faulty.advance(text[0], &mut cache, &mut state, &mut working)
        });
        assert_eq!((refused, cache.tokens()), (Err(Error::NonFiniteOutput), held));
        weights.advance(token, &mut cache, &mut state, &mut working).unwrap();
        weights.write_scores(&state, &mut working, &mut scores).unwrap();
        seen.push((token, fingerprint(&state), bits(&scores)));
    }
    // Only the exact format shows its rows.
    assert_eq!((cache.tokens(), cache.keys(0), cache.values(0)), (text.len(), None, None));
    let (key, kept) =
        (configuration.attention().key_len(), kept(layout, &words, shape.blocks, text.len()));
    let of = |(place, (token, state, scores))| {
        let side = |side: usize| {
            let rows = kept.iter().map(|own| &own[side][key * place..][..key]);
            rows.map(fingerprint).collect()
        };
        Token { token, keys: side(0), values: side(1), state, scores }
    };
    seen.into_iter().enumerate().map(of).collect()
}

#[test]
fn bdd_q26_dense_text_in_16_bits() {
    // Étant donné le petit modèle dense et un cache en 16 bits
    with_dense(&ModelFile::small(), |weights| {
        let configuration = weights.configuration();
        let blocks = configuration.shape().blocks;
        for (name, text) in texts_in(DENSE) {
            // Quand les tokens d'un texte traversent tous les blocs
            // Alors les clés et les valeurs rangées, les états et les scores sont au bit ceux
            // de la référence Python
            let wanted = expected_in(DENSE, name, &text, blocks);
            assert_eq!(dense_text(weights, &text, text.len()), wanted, "text {name}");
            // Et la place du texte n'y change rien
            assert_eq!(dense_text(weights, &text, text.len() + 3), wanted, "text {name}");
        }
        for line in record::fields(DENSE, "generated") {
            let [name, after, chosen] = line[..] else { panic!("{line:?}") };
            let text = texts_in(DENSE).into_iter().find(|text| text.0 == stated(name, "text"));
            let text = &text.unwrap().1[..stated(after, "after").parse().unwrap()];
            let chosen = numbers(stated(chosen, "tokens"));
            assert!(!chosen.contains(&EOS));
            let layout = configuration.kv_layout(KvStorage::F16, text.len() + chosen.len());
            let (mut words, mut desk) = rows(layout.unwrap());
            let room = KvRoom::new(layout.unwrap(), &mut words, &mut desk).unwrap();
            let cache = KvCache::stored(&configuration, room).unwrap();
            let mut state = vec![LEFT.1; configuration.shape().embedding];
            let needed = configuration.block_working_len(cache.context()).unwrap();
            let mut working = vec![LEFT.1; needed];
            let mut scores = vec![LEFT.1; configuration.shape().vocabulary];
            // Et le modèle continue le texte par les tokens de la référence
            let lent = (cache, &mut state[..], &mut working[..]);
            let (limit, mut product) = (chosen.len(), Faulty::never());
            let mut greedy =
                Greedy::in_cache(weights, text, EOS, limit, lent, &mut product, || false).unwrap();
            for token in chosen {
                assert_eq!(greedy.step(&mut working, &mut scores), Ok(Chosen(token)), "{name}");
            }
            assert_eq!(greedy.step(&mut working, &mut scores), Ok(Limit), "{name}");
        }
    });
}

/// The record of a hybrid model: its text, the tokens that it chooses after it, and a state.
fn hybrid_record(model: &str) -> (Vec<u32>, Vec<u32>, impl Fn(&str) -> Vec<f32> + '_) {
    let own = move |kind| lines(HYBRID, kind).into_iter().filter(move |line| line[0] == model);
    let text = own("text").next().unwrap();
    let state = move |name: &str| {
        let line = own("state").find(|line| line[1] == name).unwrap();
        let row = values(line[3]);
        assert_eq!(row.len().to_string(), line[2]);
        row
    };
    (numbers(text[1]), numbers(text[2]), state)
}

/// Hold the numbers that a cache keeps to the values that the reference had before it stored
/// them: each is the 16-bit number nearest to a value within the bound.
fn hold_stored(what: &str, found: &[f32], wanted: &[f32], limit: f64) {
    assert_eq!(found.len(), wanted.len(), "{what}");
    let largest = wanted.iter().fold(0.0_f32, |all, value| all.max(value.abs()));
    let reach = (f64::from(largest) * limit) as f32;
    for (place, (&found, &wanted)) in found.iter().zip(wanted).enumerate() {
        let [low, high] = [wanted - reach, wanted + reach].map(|value| Half::of(value).value());
        assert!((low..=high).contains(&found), "{what} {place}: {found} for {wanted}");
    }
}

#[test]
fn bdd_q27_hybrid_text_in_16_bits() {
    let limit = bound("states", "scaled");
    for model in ["a", "b"] {
        let (text, chosen, state_of) = hybrid_record(model);
        // Étant donné un petit modèle hybride et un cache en 16 bits
        hybrid::weights(&hybrid::file::file(model), |weights| {
            let configuration = weights.configuration();
            let shape = configuration.shape();
            let (blocks, width) = (shape.attention_blocks(), shape.embedding());
            // The last token chosen does not go through the model.
            let all = [&text[..], &chosen[..chosen.len() - 1]].concat();
            let context = all.len() + 1;
            let layout = configuration.kv_layout(KvStorage::F16, context).unwrap();
            let (mut words, mut desk) = rows(layout);
            let mut memories = vec![LEFT.1; configuration.memories_len().unwrap()];
            let (mut state, mut last) = (vec![LEFT.1; width], vec![LEFT.1; width]);
            let mut working = vec![LEFT.1; configuration.working_len(context).unwrap()];
            let mut scores = vec![LEFT.1; shape.vocabulary()];
            let (mut lasts, mut scored) = (Vec::new(), Vec::new());
            {
                let room = KvRoom::new(layout, &mut words, &mut desk).unwrap();
                let mut session =
                    HybridSession::stored(configuration, RULE, &mut memories, room).unwrap();
                // Quand les tokens d'un texte traversent tous les blocs
                for &token in &all {
                    weights.advance(token, &mut session, &mut state, &mut working).unwrap();
                    weights.write_last(&state, &mut last, &mut working).unwrap();
                    weights.write_scores(RULE, &state, &mut working, &mut scores).unwrap();
                    lasts.extend(&last);
                    scored.extend(&scores);
                }
                assert_eq!((session.tokens(), session.context()), (all.len(), context));
                // The keys and the values are not in the row of the session.
                let attention =
                    (0..shape.blocks()).filter(|&block| session.memory(block).unwrap().is_empty());
                assert_eq!(attention.count(), blocks, "{model}");
            }
            // Alors les états et les scores sont ceux de la référence Python, à la tolérance
            // nommée
            hold(&format!("{model} last"), &lasts, &state_of("last"), limit);
            hold(&format!("{model} scores"), &scored, &state_of("scores"), limit);
            // Et chaque clé et chaque valeur rangée est le nombre 16 bits le plus proche
            let (key, sides) =
                (configuration.attention().key_len(), kept(layout, &words, blocks, all.len()));
            let found: Vec<f32> = (0..all.len())
                .flat_map(|place| {
                    sides.iter().flatten().map(move |side| &side[key * place..][..key])
                })
                .flatten()
                .copied()
                .collect();
            hold_stored(&format!("{model} kept"), &found, &state_of("kept"), limit);
            // Et le modèle continue le texte par les tokens de la référence
            let room = KvRoom::new(layout, &mut words, &mut desk).unwrap();
            let session = HybridSession::stored(configuration, RULE, &mut memories, room).unwrap();
            let request = GreedyRequest { prompt: &text, stops: &[], limit: chosen.len() };
            let mut greedy =
                HybridGreedy::new(weights, session, &request, &mut state, &mut working).unwrap();
            for &token in &chosen {
                assert_eq!(greedy.step(&mut working, &mut scores), Ok(Chosen(token)), "{model}");
            }
            assert_eq!(greedy.step(&mut working, &mut scores), Ok(Limit), "{model}");
        });
    }
}

/// What the first token of a text gives when its keys or its values hold an infinite number,
/// in the exact format, then in 16 bits.
fn dense_refusals(weights: &ModelWeights<'_, '_>, at: usize) -> [Option<Error>; 2] {
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let mut working = vec![0.0; configuration.block_working_len(2).unwrap()];
    let (mut state, mut other) = (vec![0.0; shape.embedding], vec![0.0; shape.embedding]);
    let mut row = vec![0.0; configuration.cache_len(2).unwrap()];
    let exact = Greedy::new_with(
        weights,
        &[0],
        EOS,
        1,
        (&mut row, &mut state, &mut working),
        &mut Faulty::at(at),
    );
    let layout = configuration.kv_layout(KvStorage::F16, 2).unwrap();
    let (mut words, mut desk) = rows(layout);
    let room = KvRoom::new(layout, &mut words, &mut desk).unwrap();
    let cache = KvCache::stored(&configuration, room).unwrap();
    let lent = (cache, &mut other[..], &mut working[..]);
    let stored = Greedy::in_cache(weights, &[0], EOS, 1, lent, &mut Faulty::at(at), || false).err();
    // The first block refused it: nothing was stored, there or after.
    assert!(words.iter().all(|word| *word == LEFT.0), "product {at}");
    [exact.err(), stored]
}

/// The same for a hybrid model, then the whole text again in the session that refused it.
fn hybrid_refusals(weights: &HybridWeights<'_, '_>, table: *const u8) -> [Option<Error>; 2] {
    let configuration = weights.configuration();
    let mut state = vec![0.0; configuration.shape().embedding()];
    let mut working = vec![0.0; configuration.working_len(2).unwrap()];
    let layout = configuration.kv_layout(KvStorage::F16, 2).unwrap();
    let (mut words, mut desk) = rows(layout);
    let mut exact = vec![0.0; configuration.session_len(2).unwrap()];
    let mut memories = vec![0.0; configuration.memories_len().unwrap()];
    let room = KvRoom::new(layout, &mut words, &mut desk).unwrap();
    let sessions = [
        HybridSession::new(configuration, RULE, 2, &mut exact).unwrap(),
        HybridSession::stored(configuration, RULE, &mut memories, room).unwrap(),
    ];
    sessions.map(|mut session| {
        let mut product = FaultyTable(Some(table));
        let mut advance = |session: &mut HybridSession<'_>, product: &mut FaultyTable| {
            weights.advance_with(0, session, &mut state, &mut working, product).err()
        };
        let refused = advance(&mut session, &mut product);
        // The session is spoiled until it starts again.
        assert_eq!(advance(&mut session, &mut FaultyTable(None)), refused);
        session.reset();
        assert_eq!(advance(&mut session, &mut FaultyTable(None)), None);
        refused
    })
}

#[test]
fn bdd_q28_infinite_number_refused() {
    // Étant donné une clé, puis une valeur, qui contient un nombre infini
    with_dense(&ModelFile::small(), |weights| {
        // The products of a block: its queries, its keys, its values.
        for at in [1, 2] {
            // Quand le token rejoint le cache, au format exact puis en 16 bits
            // Alors il est refusé avec la même erreur, au lieu d'être rangé au plus grand
            // nombre fini
            let [exact, stored] = dense_refusals(weights, at);
            assert_eq!((exact, stored), (Some(Error::NonFiniteInput), exact), "product {at}");
        }
    });
    hybrid::weights(&hybrid::file::file("a"), |weights| {
        let blocks =
            (0..weights.configuration().shape().blocks()).filter_map(|block| {
                match weights.block(block).unwrap().mixer {
                    MixerWeights::Attention(mixer) => Some([mixer.keys, mixer.values]),
                    MixerWeights::Recurrent(_) => None,
                }
            });
        for table in blocks.flatten() {
            let [exact, stored] = hybrid_refusals(weights, table.packed_bytes().as_ptr());
            assert_eq!((exact, stored), (Some(Error::NonFiniteOutput), exact));
        }
    });
}

#[test]
fn bdd_q29_room_of_another_model_refused() {
    with_dense(&ModelFile::small(), |weights| {
        let dense = weights.configuration();
        // Étant donné des lignes comptées pour un modèle, un contexte et un format
        let trained = dense.shape().trained_context;
        for (context, storage) in [(1, KvStorage::F16), (trained, KvStorage::F16)] {
            let layout = dense.kv_layout(storage, context).unwrap();
            assert_eq!(2 * layout.words(), dense.cache_len(context).unwrap());
            assert_eq!(layout.desk_len(), 2 * dense.attention().key_len());
        }
        for context in [0, trained + 1] {
            let refused = ModelRefusal::ContextOutOfRange { requested: context, trained };
            assert_eq!(dense.kv_layout(KvStorage::F16, context), Err(refused));
        }
        let layout = dense.kv_layout(KvStorage::F16, 3).unwrap();
        let (words, desk) = (layout.words(), layout.desk_len());
        // Quand je prête une ligne trop courte ou trop longue
        for (words, desk) in
            [(words - 1, desk), (words + 1, desk), (words, desk - 1), (words, desk + 1)]
        {
            let (mut words, mut desk) = (vec![0; words], vec![0.0; desk]);
            // Alors elle est refusée
            let refused = KvRoom::new(layout, &mut words, &mut desk).err();
            assert_eq!(refused, Some(Error::InvalidLength));
        }
        // Et le format exact, qui calcule dans sa propre ligne, n'y a pas de place
        let exact = dense.kv_layout(KvStorage::F32, 3).unwrap();
        assert_eq!((exact.words(), exact.desk_len()), (dense.cache_len(3).unwrap(), 0));
        let refused = KvRoom::new(exact, &mut vec![0; exact.words()], &mut []).err();
        assert_eq!(refused, Some(Error::InvalidShape));
        // Et des lignes comptées pour un modèle sont refusées par un autre
        hybrid::weights(&hybrid::file::file("a"), |weights| {
            let hybrid = weights.configuration();
            let (mut words, mut desk) = rows(layout);
            let mut memories = vec![0.0; hybrid.memories_len().unwrap()];
            let room = KvRoom::new(layout, &mut words, &mut desk).unwrap();
            let refused = HybridSession::stored(hybrid, RULE, &mut memories, room).err();
            assert_eq!(refused, Some(Error::InvalidLength));
            let own = hybrid.kv_layout(KvStorage::F16, 3).unwrap();
            let (mut words, mut desk) = rows(own);
            let room = KvRoom::new(own, &mut words, &mut desk).unwrap();
            assert_eq!(KvCache::stored(&dense, room).err(), Some(Error::InvalidLength));
            // A row of memories that also has room for the keys and the values.
            let mut long = vec![0.0; hybrid.session_len(3).unwrap()];
            let room = KvRoom::new(own, &mut words, &mut desk).unwrap();
            let refused = HybridSession::stored(hybrid, RULE, &mut long, room).err();
            assert_eq!(refused, Some(Error::InvalidLength));
        });
    });
}

/// A text goes on in a longer row in 32 bits alone. A cache of 16 bits neither gives its tokens
/// nor takes any: refused, with nothing written.
#[test]
fn a_cache_of_sixteen_bits_is_not_copied() {
    with_dense(&ModelFile::small(), |weights| {
        let configuration = weights.configuration();
        let layout = configuration.kv_layout(KvStorage::F16, 3).unwrap();
        let (mut words, mut desk) = rows(layout);
        let room = KvRoom::new(layout, &mut words, &mut desk).unwrap();
        let mut stored = KvCache::stored(&configuration, room).unwrap();
        let mut row = vec![-7.5; configuration.cache_len(3).unwrap()];
        let mut exact = KvCache::new(&configuration, &mut row).unwrap();
        let mut state = vec![0.0; configuration.shape().embedding];
        let mut working = vec![0.0; configuration.block_working_len(3).unwrap()];
        weights.advance(4, &mut stored, &mut state, &mut working).unwrap();
        assert_eq!(stored.copy_to(&mut exact), Err(Error::InvalidLength));
        assert_eq!(exact.tokens(), 0);
        weights.advance(4, &mut exact, &mut state, &mut working).unwrap();
        weights.advance(0, &mut exact, &mut state, &mut working).unwrap();
        assert_eq!(exact.copy_to(&mut stored), Err(Error::InvalidLength));
        assert_eq!(stored.tokens(), 1);
    });
}
