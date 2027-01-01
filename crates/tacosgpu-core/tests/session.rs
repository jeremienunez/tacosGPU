//! Scenarios S02 to S06 of features/session.feature: the tokens of a text
//! through every block, and the cache that keeps their keys and their values.
//!
//! The file of the small model is built in memory, as tests/weights.rs builds
//! it. fixtures/session/small_session.tsv states what the tokens of two texts
//! must give, and how many values a cache holds. scripts/model_session.py
//! writes that record with no code of the crate, each step held against exact
//! arithmetic.
#[path = "support/session_record.rs"]
mod support;

use support::record::directory::{u32_value, Q1_ID};
use support::{bits, expected, fields, fingerprint, record, stated, text, texts, ModelFile, Token};
use tacosgpu_core::{
    Error, Gguf, GgufLimits, Greedy, KvCache, KvStorage, ModelConfiguration, ModelRefusal,
    ModelWeights,
};

/// Room for the 15 pairs and the 24 tensors of the small model, and for a few more.
const INDEX: usize = 64;
/// A value that no result of these tests is: a row still full of it was not written.
const UNWRITTEN: f32 = -7.5;
/// Values that are no finite number.
const NO_NUMBER: [f32; 3] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
/// The bytes of the plan of the pinned model, which another script wrote.
const PINNED_PLAN: &str = include_str!("../../../fixtures/bonsai-1.7b/memory_plan.tsv");

/// The weights of a model, read from the bytes of its file.
fn with_model<T>(file: &ModelFile, check: impl FnOnce(&ModelWeights<'_, '_>) -> T) -> T {
    let bytes = file.bytes();
    let mut index = [0_usize; INDEX];
    let gguf = Gguf::parse(&bytes, &GgufLimits::default(), &mut index).expect("the whole file");
    check(&ModelWeights::read(&gguf).expect("the weights of a dense Qwen3"))
}

/// The weights of the small model.
fn with_small<T>(check: impl FnOnce(&ModelWeights<'_, '_>) -> T) -> T {
    with_model(&ModelFile::small(), check)
}

/// The configuration of the pinned model, from the directory that its record describes.
fn pinned_configuration() -> ModelConfiguration {
    let directory = record::directory(record::PINNED);
    let bytes = directory.bytes();
    let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
    let gguf = Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index);
    ModelConfiguration::read(&gguf.expect("the directory")).expect("the pinned figures")
}

/// Two models that differ from the small one in one of the two sizes that a
/// cache is cut from: one block where it has two, then keys of 64 values
/// where it has keys of 128.
fn one_size_apart() -> [ModelConfiguration; 2] {
    let mut one_block = record::directory(record::SMALL);
    one_block.set("qwen3.block_count", u32_value(1));
    let second: Vec<_> = one_block.tensors.iter().map(|tensor| tensor.name.clone()).collect();
    for name in second.iter().filter(|name| name.starts_with("blk.1.")) {
        one_block.remove_tensor(name);
    }
    let mut short_keys = record::directory(record::SMALL);
    short_keys.set("qwen3.attention.head_count_kv", u32_value(1));
    for block in 0..2 {
        for table in ["attn_k", "attn_v"] {
            short_keys.reshape(&format!("blk.{block}.{table}.weight"), Q1_ID, &[256, 64]);
        }
    }
    [one_block, short_keys].map(|directory| {
        let bytes = directory.bytes();
        let mut index = vec![0_usize; directory.pairs.len() + directory.tensors.len()];
        let gguf = Gguf::parse_directory(&bytes, &GgufLimits::default(), &mut index);
        ModelConfiguration::read(&gguf.expect("the directory")).expect("a dense Qwen3")
    })
}

/// A row for a cache of `context` tokens, full of `filler`.
fn cache_row(configuration: &ModelConfiguration, context: usize, filler: f32) -> Vec<f32> {
    vec![filler; configuration.cache_len(context).expect("a context of the model")]
}

/// The working row of a block for `visible` tokens, full of `filler`.
fn working_row(configuration: &ModelConfiguration, visible: usize, filler: f32) -> Vec<f32> {
    vec![filler; configuration.block_working_len(visible).unwrap()]
}

/// Every word that a cache shows: the keys, then the values, of each block.
fn held(cache: &KvCache<'_>, blocks: usize) -> Vec<u32> {
    let rows = (0..blocks).flat_map(|block| [cache.keys(block), cache.values(block)]);
    rows.flat_map(|row| bits(row.expect("a block of the model"))).collect()
}

/// What the token that just went through gives: its key and its value in
/// each block, the last rows that the cache shows there, its state, and the
/// scores of that state. `working` serves the scores too.
fn seen(
    weights: &ModelWeights<'_, '_>,
    cache: &KvCache<'_>,
    token: u32,
    state: &[f32],
    working: &mut [f32],
) -> Token {
    let shape = weights.configuration().shape();
    let key = weights.configuration().attention().key_len();
    let last = |rows: Option<&[f32]>| {
        let rows = rows.expect("a block of the model");
        fingerprint(&rows[rows.len() - key..])
    };
    let mut scores = vec![UNWRITTEN; shape.vocabulary];
    assert_eq!(weights.write_scores(state, working, &mut scores), Ok(()));
    Token {
        token,
        keys: (0..shape.blocks).map(|block| last(cache.keys(block))).collect(),
        values: (0..shape.blocks).map(|block| last(cache.values(block))).collect(),
        state: fingerprint(state),
        scores: bits(&scores),
    }
}

/// Take the tokens of a text through every block, in a cache cut in `row`.
/// The state and the working row hold `filler` before each token. The
/// working row is the one of the tokens held and one more, shorter than the
/// row of the context until the last token, and `extra` values longer.
///
/// After each token the cache must hold one token more, the rows of the
/// tokens before must be the words that they were, and the working row past
/// what a block needs must be left alone.
fn through(
    weights: &ModelWeights<'_, '_>,
    tokens: &[u32],
    row: &mut [f32],
    filler: f32,
    extra: usize,
) -> Vec<Token> {
    let configuration = weights.configuration();
    let shape = configuration.shape();
    let mut cache = KvCache::new(&configuration, row).expect("a row of the model");
    assert_eq!((cache.tokens(), held(&cache, shape.blocks)), (0, Vec::new()));
    let mut out = Vec::new();
    for (place, &token) in tokens.iter().enumerate() {
        let needed = configuration.block_working_len(place + 1).unwrap();
        let before = (0..shape.blocks)
            .map(|block| [bits(cache.keys(block).unwrap()), bits(cache.values(block).unwrap())])
            .collect::<Vec<_>>();
        let mut state = vec![filler; shape.embedding];
        let mut working = vec![filler; needed + extra];
        assert_eq!(weights.advance(token, &mut cache, &mut state, &mut working), Ok(()));
        assert_eq!(cache.tokens(), place + 1);
        for (block, [keys, values]) in before.iter().enumerate() {
            assert_eq!(&bits(cache.keys(block).unwrap())[..keys.len()], &keys[..]);
            assert_eq!(&bits(cache.values(block).unwrap())[..values.len()], &values[..]);
        }
        assert_eq!(bits(&working[needed..]), bits(&vec![filler; extra]));
        out.push(seen(weights, &cache, token, &state, &mut working));
    }
    out
}

/// The tokens of a text of the record, in a row of their own.
fn alone(weights: &ModelWeights<'_, '_>, tokens: &[u32], filler: f32) -> Vec<Token> {
    let mut row = cache_row(&weights.configuration(), tokens.len(), filler);
    through(weights, tokens, &mut row, filler, 0)
}

#[test]
fn bdd_s02_text_through_blocks() {
    // Étant donné le petit modèle et les deux textes du relevé, chacun avec un cache coupé pour ses tokens
    assert_eq!(texts(), [("a", vec![4, 0, 2, 0]), ("b", vec![1, 3, 1])]);
    with_small(|weights| {
        let configuration = weights.configuration();
        let blocks = configuration.shape().blocks;
        for (name, tokens) in texts() {
            // Quand chaque token avance, l'un après l'autre
            let found = alone(weights, &tokens, UNWRITTEN);

            // Alors après chaque token, son état après le dernier bloc, puis sa clé et sa valeur dans chaque bloc, ont l'empreinte relevée par le script Python, et ses cinq scores sont ceux du relevé, mot pour mot
            let wanted = expected(name, blocks);
            assert_eq!(found, wanted, "text {name}");
            assert!(wanted.iter().all(|token| token.scores.len() == 5 && token.keys.len() == 2));

            // Et le cache compte un token de plus après chaque token
            // Et les clés et les valeurs des tokens déjà gardés restent mot pour mot ce qu'elles étaient
            // Et à chaque token, la rangée de travail des tokens gardés et d'un de plus suffit, sans attendre celle du contexte
            // `through` holds the three at each token.

            // Et les mêmes mots sortent quand la rangée du cache, l'état et la rangée de travail ne contenaient aucun nombre, et quand la rangée du cache venait de servir à l'autre texte
            for filler in NO_NUMBER {
                assert_eq!(alone(weights, &tokens, filler), wanted, "text {name}, {filler}");
            }
            let other = text(if name == "a" { "b" } else { "a" });
            let longest = tokens.len().max(other.len());
            let mut row = cache_row(&configuration, longest, UNWRITTEN);
            through(weights, &other, &mut row, UNWRITTEN, 0);
            assert!(row.iter().any(|value| *value != UNWRITTEN));
            assert_eq!(through(weights, &tokens, &mut row, UNWRITTEN, 0), wanted, "text {name}");

            // Et une rangée de travail plus longue est acceptée, sa fin intacte
            let mut row = cache_row(&configuration, tokens.len(), UNWRITTEN);
            assert_eq!(through(weights, &tokens, &mut row, UNWRITTEN, 3), wanted, "text {name}");
        }

        // Et un token qui revient dans un texte garde la même valeur dans le premier bloc, avec une autre clé, et une autre valeur dans le second
        for (name, first, second) in [("a", 1, 3), ("b", 0, 2)] {
            let wanted = expected(name, blocks);
            let (first, second) = (&wanted[first], &wanted[second]);
            assert_eq!(first.token, second.token);
            assert_eq!(first.values[0], second.values[0]);
            assert_ne!(first.keys[0], second.keys[0]);
            assert_ne!(first.values[1], second.values[1]);
            assert_ne!(first.state, second.state);
        }
    });
}

/// The most bytes that one row holds: half of what the machine addresses,
/// less one. No slice is longer.
const LONGEST_ROW: u128 = isize::MAX as u128;

/// The bytes of a cache of 32-bit values for a context, on whole numbers
/// that hold any count.
fn exact_bytes(configuration: &ModelConfiguration, context: usize) -> u128 {
    let shape = configuration.shape();
    let per_head = (shape.key_length + shape.value_length) as u128;
    per_head * shape.kv_heads as u128 * shape.blocks as u128 * context as u128 * 4
}

#[test]
fn bdd_s03_cache_row() {
    // Étant donné la configuration du petit modèle et celle du modèle figé
    let small = with_small(|weights| weights.configuration());
    let pinned = pinned_configuration();

    // Quand je demande la longueur de la rangée d'un cache pour un contexte
    // Alors le petit modèle en demande 512 valeurs par token, comme le script Python
    let recorded = fields("cache");
    assert_eq!(recorded.len(), 3);
    for line in &recorded {
        let [context, values] = line[..] else { panic!("{line:?}") };
        let context: usize = stated(context, "context").parse().unwrap();
        assert_eq!(small.cache_len(context), Ok(stated(values, "values").parse().unwrap()));
        assert_eq!(small.cache_len(context), Ok(512 * context));
    }

    // Et le modèle figé en demande 57 344 par token, soit 29 360 128 au contexte 512 : quatre fois ce compte donne les 117 440 512 octets du plan mémoire
    assert_eq!(pinned.cache_len(1), Ok(57_344));
    assert_eq!(pinned.cache_len(512), Ok(29_360_128));
    assert!(PINNED_PLAN.lines().any(|line| line == "kv\tF32\t512\t117440512"));
    assert_eq!(pinned.cache_len(512).map(|values| 4 * values), Ok(117_440_512));

    // Et au contexte 512, les autres rangées d'un texte du modèle figé font 8 192 octets pour l'état, 93 184 pour la rangée de travail et 606 676 pour les scores
    assert_eq!(4 * pinned.shape().embedding, 8_192);
    assert_eq!(pinned.block_working_len(512).map(|values| 4 * values), Ok(93_184));
    assert_eq!(4 * pinned.shape().vocabulary, 606_676);

    // Et à chaque contexte essayé, face à une arithmétique exacte : quatre fois le compte est le chiffre du plan mémoire en valeurs de 32 bits tant qu'une rangée peut tenir ces octets ; au-delà le compte est refusé, même là où le plan sait encore compter les octets
    let (mut too_long, mut uncounted) = (0, 0);
    for configuration in [&small, &pinned] {
        let trained = configuration.shape().trained_context;
        // For the pinned model where a count is 32 bits: 9,362 tokens are the last whose
        // bytes a row can hold, and 18,724 the last whose bytes the plan can count.
        let tried = [1, 2, 3, 511, 512, 513, 2_048, 4_096, 9_362, 9_363, 18_724, 18_725, trained];
        for context in tried {
            let context = context.min(trained);
            let planned = configuration.shape().kv_cache_bytes(context, KvStorage::F32);
            let exact = exact_bytes(configuration, context);
            let counted = usize::try_from(exact).map_err(|_| ModelRefusal::SizeOverflow);
            assert_eq!(planned, counted, "{context}");
            if exact <= LONGEST_ROW {
                let bytes = counted.unwrap();
                assert_eq!(bytes % 4, 0);
                assert_eq!(configuration.cache_len(context), Ok(bytes / 4), "{context}");
            } else {
                let found = configuration.cache_len(context);
                assert_eq!(found, Err(ModelRefusal::SizeOverflow), "{context}");
                too_long += 1;
                uncounted += usize::from(planned.is_err());
            }
        }
    }
    // Where a count is 32 bits, the pinned model at 9,363 and 18,724 tokens, whose bytes
    // the plan counts, then at 18,725 and at its trained context, where it cannot.
    assert_eq!((too_long, uncounted), if usize::BITS == 32 { (4, 2) } else { (0, 0) });

    // Et une rangée tient au plus la moitié de ce que la machine adresse : là où un compte fait 32 bits, 2 147 483 647 octets, et le modèle figé est pris jusqu'au contexte 9 362 et refusé à partir de 9 363, soit 9 362 contextes pris sur ses 32 768 ; sur 64 bits, tous sont pris
    assert_eq!(LONGEST_ROW, if usize::BITS == 32 { 2_147_483_647 } else { (1 << 63) - 1 });
    assert_eq!(pinned.shape().trained_context, 32_768);
    let taken = (1..=32_768).filter(|&context| {
        let found = pinned.cache_len(context);
        let fits = exact_bytes(&pinned, context) <= LONGEST_ROW;
        assert_eq!(found.is_ok(), fits, "{context}");
        assert!(found == Ok(57_344 * context) || found == Err(ModelRefusal::SizeOverflow));
        fits
    });
    assert_eq!(taken.count(), if usize::BITS == 32 { 9_362 } else { 32_768 });
    assert_eq!(pinned.cache_len(9_362), Ok(536_854_528));
    let next = pinned.cache_len(9_363);
    if usize::BITS == 32 {
        assert_eq!(next, Err(ModelRefusal::SizeOverflow));
    } else {
        assert_eq!(next, Ok(536_911_872));
    }
    for line in PINNED_PLAN.lines().filter(|line| line.starts_with("kv\tF32\t")) {
        let [_, _, context, bytes] = line.split('\t').collect::<Vec<_>>()[..] else { panic!() };
        let (context, bytes): (usize, u128) = (context.parse().unwrap(), bytes.parse().unwrap());
        assert_eq!(exact_bytes(&pinned, context), bytes);
    }

    // Et un contexte de zéro ou plus long que le contexte d'entraînement est refusé, avec le contexte demandé
    for (configuration, trained) in [(&small, 4_096), (&pinned, 32_768)] {
        assert_eq!(configuration.shape().trained_context, trained);
        for requested in [0, trained + 1, usize::MAX] {
            let refusal = ModelRefusal::ContextOutOfRange { requested, trained };
            assert_eq!(configuration.cache_len(requested), Err(refusal));
        }
    }

    // Et une rangée de cette longueur donne un cache vide de ce contexte
    for (configuration, contexts) in [(&small, [1, 3, 4_096]), (&pinned, [1, 2, 3])] {
        for context in contexts {
            let mut row = cache_row(configuration, context, UNWRITTEN);
            let cache = KvCache::new(configuration, &mut row).expect("a whole number of tokens");
            assert_eq!((cache.context(), cache.tokens()), (context, 0));
            let blocks = configuration.shape().blocks;
            assert_eq!(held(&cache, blocks), Vec::new());
            assert!(cache.keys(blocks).is_none() && cache.values(blocks).is_none());
            assert!(cache.keys(usize::MAX).is_none() && cache.values(usize::MAX).is_none());
        }
    }

    // Et une rangée vide, d'une valeur de moins ou de plus qu'un nombre entier de tokens, ou plus longue que le contexte d'entraînement est refusée
    let refused = |configuration: &ModelConfiguration, len: usize| {
        let mut row = vec![UNWRITTEN; len];
        let found = KvCache::new(configuration, &mut row).map(|cache| cache.context());
        assert_eq!(found, Err(Error::InvalidLength), "{len}");
        assert!(row.iter().all(|value| *value == UNWRITTEN));
    };
    // 256 values are the keys of one token of the small model without its values.
    for len in [0, 1, 256, 511, 513, 1_535, 1_537, 512 * 4_096 - 1, 512 * 4_096 + 1, 512 * 4_097] {
        refused(&small, len);
    }
    for len in [0, 512, 57_343, 57_345, 2 * 57_344 - 1] {
        refused(&pinned, len);
    }
}

/// The first three tokens of text a in a cache of three tokens, then what
/// `check` finds of a fourth token: the cache, the weights, and the words
/// that the cache shows before.
fn with_full_cache(check: impl FnOnce(&ModelWeights<'_, '_>, &mut KvCache<'_>, Vec<u32>)) {
    with_small(|weights| {
        let configuration = weights.configuration();
        let mut row = cache_row(&configuration, 3, UNWRITTEN);
        let mut cache = KvCache::new(&configuration, &mut row).unwrap();
        let mut state = vec![UNWRITTEN; configuration.shape().embedding];
        let mut working = working_row(&configuration, 3, UNWRITTEN);
        for &token in &text("a")[..3] {
            assert_eq!(weights.advance(token, &mut cache, &mut state, &mut working), Ok(()));
        }
        let before = held(&cache, configuration.shape().blocks);
        // A full cache shows its whole row: three tokens, two blocks, keys and values.
        assert_eq!(before.len(), 3 * 512);
        check(weights, &mut cache, before);
    });
}

#[test]
fn bdd_s04_cache_full() {
    // Étant donné un cache coupé pour trois tokens, qui tient les trois premiers tokens du premier texte
    with_full_cache(|weights, cache, before| {
        let configuration = weights.configuration();
        let (blocks, width) = (configuration.shape().blocks, configuration.shape().embedding);
        assert_eq!((cache.context(), cache.tokens()), (3, 3));

        // Quand un quatrième token avance
        let mut state = vec![UNWRITTEN; width];
        // La rangée de travail du contexte, celle de trois tokens visibles.
        let mut working = working_row(&configuration, 3, UNWRITTEN);
        let fourth = text("a")[3];
        let found = weights.advance(fourth, cache, &mut state, &mut working);

        // Alors il est refusé parce que le cache est plein, avec le contexte de 3
        assert_eq!(found, Err(Error::ContextFull { context: 3 }));

        // Et rien n'est écrit : ni l'état, ni la rangée de travail, ni la rangée du cache
        let unwritten = |row: &[f32]| row.iter().all(|value| *value == UNWRITTEN);
        assert!(unwritten(&state) && unwritten(&working));
        assert_eq!((cache.tokens(), held(cache, blocks)), (3, before.clone()));
        // Asked again, the same answer.
        let again = weights.advance(fourth, cache, &mut state, &mut working);
        assert_eq!(again, Err(Error::ContextFull { context: 3 }));

        // Et la rangée de travail du contexte suffit pour apprendre que le cache est plein ; une valeur de moins, ou un état d'une valeur de moins ou de plus, et c'est la longueur qui est refusée
        let needed = working.len();
        assert_eq!(needed + 1, configuration.block_working_len(4).unwrap());
        let found = weights.advance(fourth, cache, &mut state, &mut working[..needed - 1]);
        assert_eq!(found, Err(Error::InvalidLength));
        let found = weights.advance(fourth, cache, &mut state[..width - 1], &mut working);
        assert_eq!(found, Err(Error::InvalidLength));
        let mut long = vec![UNWRITTEN; width + 1];
        let found = weights.advance(fourth, cache, &mut long, &mut working);
        assert_eq!(found, Err(Error::InvalidLength));
        assert!(unwritten(&long));

        // Et un token hors du vocabulaire, devant un cache plein, apprend que le cache est plein
        for token in [5, u32::MAX] {
            let found = weights.advance(token, cache, &mut state, &mut working);
            assert_eq!(found, Err(Error::ContextFull { context: 3 }));
        }
        assert!(unwritten(&state) && unwritten(&working));
        assert_eq!((cache.tokens(), held(cache, blocks)), (3, before));
    });

    with_small(|weights| {
        let configuration = weights.configuration();
        let blocks = configuration.shape().blocks;
        // Et les trois tokens ont donné les mots du relevé, ceux qu'ils donnent dans un cache plus grand
        let tokens = text("a");
        let wanted = expected("a", blocks);
        assert_eq!(alone(weights, &tokens[..3], UNWRITTEN), wanted[..3]);
        assert_eq!(alone(weights, &tokens, UNWRITTEN), wanted);
        let mut row = cache_row(&configuration, 9, UNWRITTEN);
        assert_eq!(through(weights, &tokens, &mut row, UNWRITTEN, 0), wanted);

        // Et un cache d'un seul token prend un token et refuse le deuxième
        let mut row = cache_row(&configuration, 1, UNWRITTEN);
        let mut cache = KvCache::new(&configuration, &mut row).unwrap();
        let mut state = vec![UNWRITTEN; configuration.shape().embedding];
        let mut working = working_row(&configuration, 1, UNWRITTEN);
        assert_eq!(weights.advance(tokens[0], &mut cache, &mut state, &mut working), Ok(()));
        assert_eq!(seen(weights, &cache, tokens[0], &state, &mut working), wanted[0]);
        let found = weights.advance(tokens[1], &mut cache, &mut state, &mut working);
        assert_eq!(found, Err(Error::ContextFull { context: 1 }));
        assert_eq!(cache.tokens(), 1);
    });
}

/// The small model with gains before the attention of its second block that
/// take every result out of the 32-bit range.
fn overflowing_in_second_block() -> ModelFile {
    let mut file = ModelFile::small();
    let gains = file.payload("blk.1.attn_norm.weight");
    assert_eq!(gains.len(), 4 * 256);
    for gain in gains.chunks_exact_mut(4) {
        gain.copy_from_slice(&f32::MAX.to_le_bytes());
    }
    file
}

/// The small model, said to be trained for another context: every size that
/// a cache is cut from is the same.
fn trained_for(context: u32) -> ModelFile {
    let mut file = ModelFile::small();
    file.directory.set("qwen3.context_length", u32_value(context));
    file
}

#[test]
fn bdd_s05_token_refused() {
    with_small(|weights| {
        let configuration = weights.configuration();
        let (blocks, width) = (configuration.shape().blocks, configuration.shape().embedding);
        let (tokens, wanted) = (text("a"), expected("a", blocks));
        let key = configuration.attention().key_len();
        // The place of the second token in the keys of the first block, and in its values.
        let places = [key..2 * key, 4 * 2 * key + key..4 * 2 * key + 2 * key];
        let mut row = cache_row(&configuration, 4, UNWRITTEN);
        {
            // Étant donné un cache qui tient le premier token du premier texte
            let mut cache = KvCache::new(&configuration, &mut row).unwrap();
            let mut state = vec![UNWRITTEN; width];
            let mut working = working_row(&configuration, 4, UNWRITTEN);
            assert_eq!(weights.advance(tokens[0], &mut cache, &mut state, &mut working), Ok(()));
            let before = held(&cache, blocks);
            let unwritten = |row: &[f32]| row.iter().all(|value| *value == UNWRITTEN);
            state.fill(UNWRITTEN);
            working.fill(UNWRITTEN);

            // Quand je donne un état ou une rangée de travail d'une longueur fautive, ou un cache coupé pour un autre modèle
            // Alors le token est refusé, et rien n'est écrit
            let needed = configuration.block_working_len(2).unwrap();
            let pinned = pinned_configuration();
            let mut other_row = cache_row(&pinned, 2, UNWRITTEN);
            let mut other = KvCache::new(&pinned, &mut other_row).unwrap();
            // Two caches whose row is as long as the row of four tokens of the small
            // model: eight tokens of a model of one block, or of keys half as long.
            let apart = one_size_apart();
            let figures = apart.each_ref().map(|other| {
                (other.shape().blocks, other.attention().key_len(), other.cache_len(8))
            });
            assert_eq!(figures, [(1, 128, Ok(2_048)), (2, 64, Ok(2_048))]);
            assert_eq!(configuration.cache_len(4), Ok(2_048));
            let mut apart_rows = [vec![UNWRITTEN; 2_048], vec![UNWRITTEN; 2_048]];
            let [one_block, short_keys] = &mut apart_rows;
            let mut one_block = KvCache::new(&apart[0], one_block).unwrap();
            let mut short_keys = KvCache::new(&apart[1], short_keys).unwrap();
            assert_eq!((one_block.context(), short_keys.context()), (8, 8));
            let mut wide = vec![UNWRITTEN; needed];
            for token in [tokens[1], 5] {
                // Et une longueur fautive passe avant un token hors du vocabulaire
                for len in [0, width - 1, width + 1] {
                    let mut short = vec![UNWRITTEN; len];
                    let found = weights.advance(token, &mut cache, &mut short, &mut working);
                    assert_eq!(found, Err(Error::InvalidLength), "a state of {len}");
                    assert!(unwritten(&short));
                }
                for len in [0, needed - 1] {
                    let found = weights.advance(token, &mut cache, &mut state, &mut wide[..len]);
                    assert_eq!(found, Err(Error::InvalidLength), "a working row of {len}");
                }
                let found = weights.advance(token, &mut other, &mut state, &mut working);
                assert_eq!(found, Err(Error::InvalidLength), "the cache of the pinned model");
                // Et un cache d'un modèle qui n'a pas le même nombre de blocs, ou pas des clés de la même longueur, est refusé même quand sa rangée a une longueur que le petit modèle accepte
                let found = weights.advance(token, &mut one_block, &mut state, &mut working);
                assert_eq!(found, Err(Error::InvalidLength), "a cache of one block");
                let found = weights.advance(token, &mut short_keys, &mut state, &mut working);
                assert_eq!(found, Err(Error::InvalidLength), "a cache of keys of 64");
            }
            assert!(unwritten(&state) && unwritten(&working) && unwritten(&wide));
            assert_eq!((other.tokens(), held(&other, 28)), (0, Vec::new()));
            assert_eq!((one_block.tokens(), short_keys.tokens()), (0, 0));
            assert!(apart_rows.iter().flatten().all(|value| *value == UNWRITTEN));
            assert_eq!((cache.tokens(), held(&cache, blocks)), (1, before.clone()));

            // Et un cache coupé pour un modèle des mêmes tailles, mais d'un contexte plus long que celui pour lequel ces poids ont été entraînés, est refusé pour sa longueur, plein ou non, et rien n'est écrit ; un cache de leur contexte d'entraînement est pris
            with_model(&trained_for(2), |short| {
                // The same model, but for the context that it was trained for.
                let shorter = short.configuration();
                assert_eq!(shorter.shape().trained_context, 2);
                assert_eq!(configuration.shape().trained_context, 4_096);
                assert_eq!((shorter.shape().blocks, shorter.attention().key_len()), (blocks, key));
                assert_eq!(shorter.shape().embedding, width);
                assert_eq!(shorter.block_working_len(4), Ok(working.len()));
                // The cache of four tokens that holds one, then an empty one of three, then a
                // full one of three: each cut by the model trained for 4,096 tokens.
                for token in [tokens[1], 5] {
                    let found = short.advance(token, &mut cache, &mut state, &mut working);
                    assert_eq!(found, Err(Error::InvalidLength), "a cache of four tokens");
                }
                assert_eq!((cache.tokens(), held(&cache, blocks)), (1, before.clone()));
                let mut long_row = cache_row(&configuration, 3, UNWRITTEN);
                let mut long = KvCache::new(&configuration, &mut long_row).unwrap();
                for token in [tokens[0], 5] {
                    let found = short.advance(token, &mut long, &mut state, &mut working);
                    assert_eq!(found, Err(Error::InvalidLength), "a cache of three tokens");
                }
                assert_eq!(long.tokens(), 0);
                assert!(unwritten(&state) && unwritten(&working) && unwritten(&long_row));
                let mut row_of_two = cache_row(&configuration, 2, UNWRITTEN);
                let mut edge = KvCache::new(&configuration, &mut row_of_two).unwrap();
                let (mut state, mut working) = (state.clone(), working.clone());
                for (place, &token) in tokens[..2].iter().enumerate() {
                    let found = short.advance(token, &mut edge, &mut state, &mut working);
                    assert_eq!((found, edge.tokens()), (Ok(()), place + 1));
                }
                let found = short.advance(tokens[2], &mut edge, &mut state, &mut working);
                assert_eq!(found, Err(Error::ContextFull { context: 2 }));
            });
            with_full_cache(|_, full, before| {
                with_model(&trained_for(2), |short| {
                    let found = short.advance(tokens[3], full, &mut state, &mut working);
                    assert_eq!(found, Err(Error::InvalidLength), "a full cache of three tokens");
                });
                assert_eq!((full.tokens(), held(full, blocks)), (3, before));
            });
            assert!(unwritten(&state) && unwritten(&working));

            // Et un token hors du vocabulaire est refusé, et rien n'est écrit
            for token in [5, 6, u32::MAX] {
                let found = weights.advance(token, &mut cache, &mut state, &mut working);
                assert_eq!(found, Err(Error::RowOutOfRange), "token {token}");
            }
            assert!(unwritten(&state) && unwritten(&working));
            assert_eq!((cache.tokens(), held(&cache, blocks)), (1, before.clone()));
        }
        // Nothing was written at the place of the second token either.
        assert!(other_rows_unwritten(&row, key));
        for place in &places {
            assert!(row[place.clone()].iter().all(|value| *value == UNWRITTEN));
        }

        // Et avec des poids faits pour qu'un résultat sorte des 32 bits dans le second bloc, le token est refusé alors que le premier bloc a déjà écrit sa clé et sa valeur, celles du relevé
        let before = {
            let mut cache = KvCache::new(&configuration, &mut row).unwrap();
            let mut state = vec![UNWRITTEN; width];
            let mut working = working_row(&configuration, 4, UNWRITTEN);
            assert_eq!(weights.advance(tokens[0], &mut cache, &mut state, &mut working), Ok(()));
            let before = held(&cache, blocks);
            with_model(&overflowing_in_second_block(), |faulty| {
                assert_eq!(faulty.configuration(), configuration);
                let found = faulty.advance(tokens[1], &mut cache, &mut state, &mut working);
                assert_eq!(found, Err(Error::NonFiniteOutput));
                // The same weights refuse the first token of a text too: in their second block.
                let mut fresh_row = cache_row(&configuration, 1, UNWRITTEN);
                let mut fresh = KvCache::new(&configuration, &mut fresh_row).unwrap();
                let found = faulty.advance(tokens[0], &mut fresh, &mut state, &mut working);
                assert_eq!((found, fresh.tokens()), (Err(Error::NonFiniteOutput), 0));
            });

            // Et le cache tient toujours le même token, avec les mêmes mots
            assert_eq!((cache.tokens(), held(&cache, blocks)), (1, before.clone()));
            before
        };
        let [key_place, value_place] = places.clone();
        assert_eq!(fingerprint(&row[key_place]), wanted[1].keys[0]);
        assert_eq!(fingerprint(&row[value_place]), wanted[1].values[0]);

        // Et le token suivant, avec les poids du relevé, donne les mots du relevé
        // The row keeps what the refused token left: a cache cut again in it starts
        // empty, takes the first token again, and goes on.
        let mut cache = KvCache::new(&configuration, &mut row).unwrap();
        let mut state = vec![UNWRITTEN; width];
        let mut working = working_row(&configuration, 4, UNWRITTEN);
        assert_eq!(weights.advance(tokens[0], &mut cache, &mut state, &mut working), Ok(()));
        assert_eq!(held(&cache, blocks), before);
        with_model(&overflowing_in_second_block(), |faulty| {
            let found = faulty.advance(tokens[1], &mut cache, &mut state, &mut working);
            assert_eq!((found, cache.tokens()), (Err(Error::NonFiniteOutput), 1));
        });
        for (&token, wanted) in tokens[1..].iter().zip(&wanted[1..]) {
            assert_eq!(weights.advance(token, &mut cache, &mut state, &mut working), Ok(()));
            assert_eq!(&seen(weights, &cache, token, &state, &mut working), wanted);
        }
        assert_eq!(cache.tokens(), 4);
    });
}

/// Whether a row of a cache of four tokens of the small model, which holds
/// one token, is unwritten everywhere but at the place of that token: the
/// first row of the keys and of the values of each of the two blocks.
fn other_rows_unwritten(row: &[f32], key: usize) -> bool {
    let block = 4 * key;
    assert_eq!(row.len(), 4 * block);
    row.chunks_exact(block).all(|rows| {
        rows[..key].iter().all(|value| *value != UNWRITTEN)
            && rows[key..].iter().all(|value| *value == UNWRITTEN)
    })
}

#[test]
fn bdd_s06_two_texts() {
    // Étant donné les poids du petit modèle, lus une fois, et un cache par texte
    with_small(|weights| {
        let configuration = weights.configuration();
        let blocks = configuration.shape().blocks;
        let texts = [text("a"), text("b")];
        let wanted = [expected("a", blocks), expected("b", blocks)];
        // Tour à tour, puis dans un autre ordre : 0 est le premier texte, 1 le second.
        for order in [[0, 1, 0, 1, 0, 1, 0], [1, 1, 0, 0, 0, 1, 0]] {
            let mut rows = [4, 3].map(|context| cache_row(&configuration, context, UNWRITTEN));
            let [first, second] = &mut rows;
            let mut caches = [first, second].map(|row| KvCache::new(&configuration, row).unwrap());

            // Quand les tokens des deux textes avancent tour à tour, avec un seul état et une seule rangée de travail pour les deux
            let mut state = vec![UNWRITTEN; configuration.shape().embedding];
            let mut working = working_row(&configuration, 4, UNWRITTEN);
            let mut found = [Vec::new(), Vec::new()];
            for which in order {
                let cache = &mut caches[which];
                let token = texts[which][cache.tokens()];
                assert_eq!(weights.advance(token, cache, &mut state, &mut working), Ok(()));
                found[which].push(seen(weights, cache, token, &state, &mut working));
            }

            // Alors chaque token de chaque texte donne les mots de son relevé
            // Et il en va de même dans un autre ordre
            assert_eq!(found, wanted, "{order:?}");
            assert_eq!(caches.map(|cache| cache.tokens()), [4, 3]);
        }
    });
}

/// A text goes on in a longer row: what its cache held is there, for the same model alone, and a
/// row is taken back only for the tokens that it can hold.
#[test]
fn a_cache_goes_on_in_a_longer_row() {
    with_small(|weights| {
        let configuration = weights.configuration();
        let mut short = cache_row(&configuration, 3, f32::NAN);
        let mut cache = KvCache::new(&configuration, &mut short).unwrap();
        let mut state = vec![0.0; configuration.shape().embedding];
        let mut work = working_row(&configuration, 3, f32::NAN);
        for token in [4, 0, 2] {
            weights.advance(token, &mut cache, &mut state, &mut work).unwrap();
        }
        let whole = held(&cache, 2);
        for context in [3, 4, 9] {
            let mut row = cache_row(&configuration, context, -7.5);
            let mut longer = KvCache::new(&configuration, &mut row).unwrap();
            assert_eq!(cache.copy_to(&mut longer), Ok(()));
            assert_eq!((longer.tokens(), longer.context()), (3, context));
            assert_eq!(held(&longer, 2), whole);
            // Taken back with its tokens, the row still holds them.
            let again = KvCache::resume(&configuration, &mut row, 3).unwrap();
            assert_eq!(held(&again, 2), whole);
        }
        // Fewer places than tokens, or another model, and nothing is written.
        let mut row = cache_row(&configuration, 2, -7.5);
        let mut fewer = KvCache::new(&configuration, &mut row).unwrap();
        assert_eq!(cache.copy_to(&mut fewer), Err(Error::InvalidLength));
        assert_eq!(fewer.tokens(), 0);
        assert!(row.iter().all(|&value| value == -7.5));
        assert_eq!(KvCache::resume(&configuration, &mut row, 3).err(), Some(Error::InvalidLength));
        for other in one_size_apart() {
            let mut row = cache_row(&other, 9, -7.5);
            let mut foreign = KvCache::new(&other, &mut row).unwrap();
            assert_eq!(cache.copy_to(&mut foreign), Err(Error::InvalidLength));
            assert_eq!(foreign.tokens(), 0);
        }
        // A session goes on with a cache that holds tokens, the state of this model and its end.
        let mut go_on = |tokens, width, end| {
            let cache = KvCache::resume(&configuration, &mut short, tokens).unwrap();
            Greedy::resume(weights, end, 1, cache, &mut state[..width]).map(drop)
        };
        let width = configuration.shape().embedding;
        assert_eq!(go_on(3, width, 1), Ok(()));
        assert_eq!(go_on(0, width, 1), Err(Error::InvalidLength));
        assert_eq!(go_on(3, width - 1, 1), Err(Error::InvalidLength));
        assert_eq!(go_on(3, width, 5), Err(Error::RowOutOfRange));
    });
}
