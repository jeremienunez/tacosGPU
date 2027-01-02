//! Scenarios q33 to q36 of features/quantization.feature: a text whose keys and values are kept
//! in pages of 4 or of 2 bits, through the small models of both families.
//!
//! fixtures/kv/paged_texts.tsv states what each text gives; scripts/kv_paged.py writes it with no
//! code of the crate. The dense reference computes in 32 bits as the engine does: its words are
//! the words of the engine. The hybrid one computes in 64 bits. The engine follows it within the
//! bound `states` of fixtures/hybrid/tolerances.tsv until a page is read, then within `MOVED`.
// The records of the two families read the files that build a model through the same helpers.
#![allow(clippy::duplicate_mod)]
#[path = "support/session_record.rs"]
#[allow(dead_code, unused_imports)]
mod dense;
#[path = "support/hybrid_run.rs"]
mod hybrid;

use core::cell::Cell;
use dense::{bits, numbers, ModelFile};
use hybrid::file::record::directory::u32_value;
use hybrid::file::small::ternary::bound;
use hybrid::parts::{gap, hold, values};
use tacosgpu_core::{
    greedy_token, Activation, Error, Gguf, GgufLimits, HybridSession, HybridWeights, KvCache,
    KvLayout, KvMix, KvPage, KvRoom, KvStorage, MatrixMix, ModelWeights,
};

const EXPECTED: &str = include_str!("../../../fixtures/kv/paged_texts.tsv");
const PAGE: usize = 128;
/// What the rows hold before a text: a number read before it is written would show.
const LEFT: (u32, f32) = (0xffff_ffff, f32::NAN);
const FORMATS: [KvStorage; 2] = [KvStorage::M4, KvStorage::M2];
/// Every format in pages: those of `FORMATS` are lent their mixes, the others take none.
const PAGED: [KvStorage; 4] = [KvStorage::H4, KvStorage::H2, KvStorage::M4, KvStorage::M2];
const RULE: Activation = Activation::Float;
/// A context for the small hybrid models, whose files declare 32 tokens: less than a page.
const DECLARED: u32 = 512;

/// How far the states may be once a closed page is read. The rows of the two writings differ by
/// the rounding of their sums: a few numbers fall on the other side of a limit between two codes,
/// and move by a whole level. The two formats are more than ten times further apart.
const MOVED: f64 = 1e-3;

/// The lines of a kind for a model and a format, without these three fields.
fn lines(kind: &str, model: &str, storage: KvStorage) -> Vec<Vec<&'static str>> {
    let width = storage.levels().unwrap().bits();
    let start = format!("{kind}\t{model}\t{width}\t");
    let own = EXPECTED.lines().filter_map(|line| line.strip_prefix(&start));
    own.map(|line| line.split('\t').collect()).collect()
}

/// The text of a model, then the tokens that it chooses after it in this format.
fn text_of(model: &str, storage: KvStorage) -> (Vec<u32>, Vec<u32>) {
    let start = format!("text\t{model}\t");
    let text = EXPECTED.lines().find_map(|line| line.strip_prefix(&start)).unwrap();
    (numbers(text), numbers(lines("chosen", model, storage)[0][0]))
}

/// The fingerprint of scripts/kv_paged.py: FNV-1a, one step for each word.
fn fingerprint(words: &[u32]) -> String {
    let print = words.iter().fold(0xcbf2_9ce4_8422_2325, |state: u64, &word| {
        (state ^ u64::from(word)).wrapping_mul(0x100_0000_01b3)
    });
    format!("fnv:{print:016x}")
}

/// The matrix of the head at `place` and its inverse, as the script makes them: signs of
/// Hadamard times powers of two, other ones for the next head.
fn matrices(place: usize, head: usize) -> [Vec<f32>; 2] {
    let gain = |at: usize| 2.0_f32.powi(((at + place) % 3) as i32 - 1);
    let sign = |row: usize, at: usize| if (row & at).count_ones() % 2 == 0 { 1.0 } else { -1.0 };
    let each = |from: &dyn Fn(usize, usize) -> f32| {
        (0..head * head).map(|index| from(index / head, index % head)).collect()
    };
    [
        each(&|row, at| sign(row, at) * gain(at) / head as f32),
        each(&|at, row| sign(row, at) / gain(at)),
    ]
}

/// A mix that leaves the 32-bit range once, when it has mixed so many rows.
#[derive(Debug)]
struct Failing<'m> {
    inner: MatrixMix<'m>,
    left: Cell<usize>,
}

impl KvMix for Failing<'_> {
    fn head(&self) -> usize {
        self.inner.head()
    }

    fn mix(&self, row: &[f32], mixed: &mut [f32]) {
        self.inner.mix(row, mixed);
        if self.left.get() == 1 {
            mixed[0] = f32::INFINITY;
        }
        self.left.set(self.left.get().saturating_sub(1));
    }

    fn back(&self, mixed: &[f32], row: &mut [f32]) {
        self.inner.back(mixed, row);
    }

    fn turn(&self, query: &[f32], turned: &mut [f32]) {
        self.inner.turn(query, turned);
    }
}

/// Lend `work` a room in pages, full of what another text left. The last mix fails at the row
/// `fails` that it mixes, never when this is zero. What the words hold at the end is given back.
fn with_room(
    layout: KvLayout,
    head: usize,
    fails: usize,
    work: impl FnOnce(KvRoom<'_>),
) -> Vec<u32> {
    let pairs: Vec<_> = (0..layout.mixes()).map(|place| matrices(place, head)).collect();
    let mixes: Vec<_> = pairs
        .iter()
        .enumerate()
        .map(|(place, [matrix, inverse])| Failing {
            inner: MatrixMix::new(head, matrix, inverse).unwrap(),
            left: Cell::new(if place + 1 == pairs.len() { fails } else { 0 }),
        })
        .collect();
    let mixes: Vec<&dyn KvMix> = mixes.iter().map(|mix| mix as &dyn KvMix).collect();
    let (mut words, mut desk) = (vec![LEFT.0; layout.words()], vec![LEFT.1; layout.desk_len()]);
    work(KvRoom::mixed(layout, &mut words, &mut desk, &mixes).unwrap());
    words
}

fn with_dense<T>(check: impl FnOnce(&ModelWeights<'_, '_>) -> T) -> T {
    let bytes = ModelFile::small().bytes();
    let mut index = [0; 64];
    let gguf = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).unwrap();
    check(&ModelWeights::read(&gguf).unwrap())
}

/// A small hybrid model whose file declares a context of more than a page.
fn with_hybrid<T>(model: &str, check: impl FnOnce(&HybridWeights<'_, '_>) -> T) -> T {
    let mut directory = hybrid::file::directory(model);
    let declared = directory.pairs.iter_mut().find(|pair| pair.0.ends_with(".context_length"));
    declared.expect("a context").1 = u32_value(DECLARED);
    hybrid::weights(&hybrid::file::written(model, &directory), check)
}

/// Take the text of the dense model through it, and hold what each token gives to the record.
fn dense_text(weights: &ModelWeights<'_, '_>, storage: KvStorage, more: usize, fails: usize) {
    let configuration = weights.configuration();
    let (shape, heads) = (configuration.shape(), configuration.attention());
    let (text, chosen) = text_of("dense", storage);
    let all = [&text[..], &chosen].concat();
    let context = all.len() + more;
    let layout = configuration.kv_layout(storage, context).unwrap();
    let seen = lines("seen", "dense", storage);
    let mut held = 0;
    let words = with_room(layout, heads.head(), fails, |room| {
        let mut cache = KvCache::stored(&configuration, room).unwrap();
        let mut state = vec![LEFT.1; shape.embedding];
        let mut working = vec![LEFT.1; configuration.block_working_len(context).unwrap()];
        let mut scores = vec![LEFT.1; shape.vocabulary];
        for (place, &token) in all.iter().enumerate() {
            // Et le modèle continue le texte par les tokens de la référence
            if place >= text.len() {
                assert_eq!(greedy_token(&scores), Ok(token), "{storage:?} {place}");
            }
            if fails != 0 && place + 1 == PAGE {
                // Quand le token qui remplit la page est calculé
                // Alors il est refusé, et le modèle dense tient les tokens d'avant
                let refused = weights.advance(token, &mut cache, &mut state, &mut working);
                assert_eq!((refused, cache.tokens()), (Err(Error::NonFiniteOutput), place));
            }
            weights.advance(token, &mut cache, &mut state, &mut working).unwrap();
            weights.write_scores(&state, &mut working, &mut scores).unwrap();
            if let Some(line) = seen.iter().find(|line| line[0] == place.to_string()) {
                let scores: Vec<_> =
                    bits(&scores).iter().map(|word| format!("{word:08x}")).collect();
                let found = [fingerprint(&bits(&state)), scores.join(",")];
                assert_eq!(found, line[1..], "{storage:?} {place}");
                held += 1;
            }
        }
        assert_eq!((cache.tokens(), cache.keys(0), cache.values(0)), (all.len(), None, None));
    });
    // The closed pages come after the page that fills and the first four tokens.
    let pages: Vec<_> = seen.iter().filter(|line| line[0] == "page").collect();
    assert_eq!((held, pages.len()), (6, shape.blocks));
    for (block, own) in words.chunks_exact(words.len() / shape.blocks).enumerate() {
        let line = pages.iter().find(|line| line[1] == block.to_string()).unwrap();
        let closed = &own[heads.key_len() * (PAGE + 4)..][..line[3].parse().unwrap()];
        assert_eq!(fingerprint(closed), line[4], "{storage:?} block {block}");
    }
}

#[test]
fn bdd_q33_dense_text_in_pages() {
    // Étant donné le petit modèle dense, et un mélange pour les clés et pour les valeurs de
    // chaque tête
    with_dense(|weights| {
        for storage in FORMATS {
            // Quand un texte de plus de 128 tokens traverse tous les blocs, en 4 bits puis en 2
            // Alors les pages fermées, les états et les scores sont au bit ceux de la référence
            dense_text(weights, storage, 0, 0);
        }
        // Et la place du texte n'y change rien
        dense_text(weights, KvStorage::M2, PAGE, 0);
        // Et un contexte qui finit avec une page se remplit jusqu'au bout, et la garde en 16 bits
        let halves = filled(weights, KvStorage::F16, PAGE);
        assert!(PAGED.iter().all(|&storage| filled(weights, storage, PAGE) == halves));
        for storage in [KvStorage::H4, KvStorage::H2, KvStorage::M2] {
            filled(weights, storage, 2 * PAGE);
        }
    });
}

/// Fill a context to its last token, and give back what the words hold.
fn filled(weights: &ModelWeights<'_, '_>, storage: KvStorage, context: usize) -> Vec<u32> {
    let configuration = weights.configuration();
    let layout = configuration.kv_layout(storage, context).unwrap();
    let fill = |room: KvRoom<'_>| {
        let mut cache = KvCache::stored(&configuration, room).unwrap();
        let mut state = vec![0.0; configuration.shape().embedding];
        let mut working = vec![0.0; configuration.block_working_len(context).unwrap()];
        let (text, _) = text_of("dense", KvStorage::M4);
        for &token in text.iter().cycle().take(context) {
            weights.advance(token, &mut cache, &mut state, &mut working).unwrap();
        }
        assert_eq!(cache.tokens(), context);
    };
    if FORMATS.contains(&storage) {
        return with_room(layout, configuration.attention().head(), 0, fill);
    }
    let (mut words, mut desk) = (vec![LEFT.0; layout.words()], vec![LEFT.1; layout.desk_len()]);
    fill(KvRoom::new(layout, &mut words, &mut desk).unwrap());
    words
}

#[test]
fn bdd_q34_hybrid_text_in_pages() {
    let limit = bound("states", "scaled");
    for model in ["a", "b"] {
        // Étant donné un petit modèle hybride, et un mélange pour les clés et pour les valeurs
        // de chaque tête
        with_hybrid(model, |weights| {
            let configuration = weights.configuration();
            let (shape, head) = (configuration.shape(), configuration.attention().head());
            let mut states = Vec::new();
            for storage in FORMATS {
                let (text, chosen) = text_of(model, storage);
                let all = [&text[..], &chosen].concat();
                let layout = configuration.kv_layout(storage, all.len()).unwrap();
                let seen = lines("seen", model, storage);
                let (width, mut lasts) = (shape.embedding(), Vec::new());
                with_room(layout, head, 0, |room| {
                    let mut memories = vec![LEFT.1; configuration.memories_len().unwrap()];
                    let mut session =
                        HybridSession::stored(configuration, RULE, &mut memories, room).unwrap();
                    let mut state = vec![LEFT.1; width];
                    let mut last = state.clone();
                    let mut working = vec![LEFT.1; configuration.working_len(all.len()).unwrap()];
                    let mut scores = vec![LEFT.1; shape.vocabulary()];
                    // Quand un texte de plus de 128 tokens traverse tous les blocs
                    for (place, &token) in all.iter().enumerate() {
                        // Et le modèle continue le texte par les tokens de la référence
                        if place >= text.len() {
                            assert_eq!(greedy_token(&scores), Ok(token), "{model} {place}");
                        }
                        weights.advance(token, &mut session, &mut state, &mut working).unwrap();
                        weights.write_scores(RULE, &state, &mut working, &mut scores).unwrap();
                        if let Some(line) = seen.iter().find(|line| line[0] == place.to_string()) {
                            weights.write_last(&state, &mut last, &mut working).unwrap();
                            lasts.push((line[0], last.clone(), values(line[1])));
                        }
                    }
                });
                // Alors les états sont ceux de la référence Python, à la tolérance nommée
                assert!(lasts.len() == seen.len() && seen.len() >= 6, "{model}");
                for (place, found, wanted) in &lasts {
                    let limit = if *place == "127" { limit } else { MOVED };
                    hold(&format!("{model} {storage:?} {place}"), found, wanted, limit);
                }
                states.push(lasts);
            }
            // The bound tells the two formats apart: one read for the other would not hold.
            for (four, two) in states[0].iter().zip(&states[1]).filter(|(four, _)| four.0 != "127")
            {
                assert!(gap(&four.2, &two.2) > 10.0 * MOVED, "{model} {}", four.0);
            }
        });
    }
}

#[test]
fn bdd_q35_page_that_cannot_be_coded() {
    // Étant donné un mélange qui sort une fois des nombres de 32 bits
    // Et le même token, puis le reste du texte, donnent ce qu'ils auraient donné
    with_dense(|weights| dense_text(weights, KvStorage::M4, 0, 7));
    // Et la session hybride est gâtée jusqu'à ce qu'elle reparte de zéro
    with_hybrid("b", |weights| {
        let configuration = weights.configuration();
        let layout = configuration.kv_layout(KvStorage::M4, PAGE + 1).unwrap();
        with_room(layout, configuration.attention().head(), 7, |room| {
            let mut memories = vec![0.0; configuration.memories_len().unwrap()];
            let mut session =
                HybridSession::stored(configuration, RULE, &mut memories, room).unwrap();
            let mut state = vec![0.0; configuration.shape().embedding()];
            let mut working = vec![0.0; configuration.working_len(PAGE + 1).unwrap()];
            let mut advance = |session: &mut HybridSession<'_>| {
                weights.advance(3, session, &mut state, &mut working)
            };
            for _ in 1..PAGE {
                advance(&mut session).unwrap();
            }
            for _ in 0..2 {
                assert_eq!(advance(&mut session), Err(Error::NonFiniteOutput));
                assert_eq!(session.tokens(), PAGE - 1);
            }
            session.reset();
            assert_eq!((advance(&mut session), session.tokens()), (Ok(()), 1));
        });
    });
}

#[test]
fn bdd_q36_mixes_of_another_model_refused() {
    with_dense(|weights| {
        let configuration = weights.configuration();
        let head = configuration.attention().head();
        // Étant donné un format en pages, et les mélanges d'un modèle
        let layout = configuration.kv_layout(KvStorage::M4, 300).unwrap();
        let counted = 2 * configuration.shape().blocks * configuration.attention().kv_heads();
        assert_eq!(layout.mixes(), counted);
        let (own, short) = (matrices(0, head), matrices(0, head / 2));
        let own = MatrixMix::new(head, &own[0], &own[1]).unwrap();
        let short = MatrixMix::new(head / 2, &short[0], &short[1]).unwrap();
        let refused = |layout: KvLayout, more: usize, mixes: &[&dyn KvMix]| {
            let mut words = vec![0; layout.words() + more];
            let mut desk = vec![0.0; layout.desk_len()];
            KvRoom::mixed(layout, &mut words, &mut desk, mixes).err()
        };
        let mixes = vec![&own as &dyn KvMix; counted];
        assert_eq!(refused(layout, 0, &mixes), None);
        assert_eq!(refused(layout, 1, &mixes), Some(Error::InvalidLength));
        // Quand il en manque un, ou qu'un mélange est fait pour une tête d'une autre taille
        // Alors la place est refusée
        assert_eq!(refused(layout, 0, &mixes[1..]), Some(Error::InvalidLength));
        assert_eq!(refused(layout, 0, &[]), Some(Error::InvalidLength));
        let other = [&mixes[1..], &[&short as &dyn KvMix]].concat();
        assert_eq!(refused(layout, 0, &other), Some(Error::InvalidShape));
        // Et un format en pages ne se prend pas sans mélange, ni un autre format avec
        let (mut words, mut desk) = (vec![0; layout.words()], vec![0.0; layout.desk_len()]);
        let without = KvRoom::new(layout, &mut words, &mut desk).err();
        assert_eq!(without, Some(Error::InvalidShape));
        let halves = configuration.kv_layout(KvStorage::F16, 300).unwrap();
        assert_eq!(halves.mixes(), 0);
        assert_eq!(refused(halves, 0, &[]), Some(Error::InvalidShape));
        // Et un format dont le mélange n'a pas de fichier se prend sans mélange, jamais avec
        for storage in [KvStorage::H4, KvStorage::H2] {
            let own = configuration.kv_layout(storage, 300).unwrap();
            assert_eq!((own.mixes(), refused(own, 0, &[])), (0, Some(Error::InvalidShape)));
            let (mut words, mut desk) = (vec![0; own.words()], vec![0.0; own.desk_len()]);
            assert!(KvRoom::new(own, &mut words, &mut desk).is_ok(), "{storage:?}");
        }
    });
}

#[test]
fn a_context_within_a_page_closes_none() {
    with_dense(|weights| {
        let configuration = weights.configuration();
        let heads = configuration.attention();
        for storage in PAGED {
            let words = |context| configuration.kv_layout(storage, context).unwrap().words();
            let halves =
                |context| configuration.kv_layout(KvStorage::F16, context).unwrap().words();
            assert_eq!([1, 127, 128].map(words), [1, 127, 128].map(halves));
            let page = KvPage::new(heads.head(), storage.levels().unwrap()).unwrap().words();
            let blocks = configuration.shape().blocks;
            let (first, pages) = (4 * heads.key_len(), 2 * heads.kv_heads() * page);
            for (context, closed) in [(129, 1), (256, 1), (257, 2), (4096, 31)] {
                let wanted = halves(128) + blocks * (first + closed * pages);
                assert_eq!(words(context), wanted, "{storage:?} {context}");
            }
        }
    });
}
