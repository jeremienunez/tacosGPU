//! Scenarios q31, q32 and q37 of features/quantization.feature: a page of keys, or of values,
//! closed in a code of 4 or of 2 bits, then read without being decoded; and the mix that no file
//! gives.
//!
//! The expected words are read from fixtures/kv/pages.tsv, which a Python script computes with no
//! code of the crate.
use tacosgpu_core::{
    ClosedPages, Error, HadamardMix, Half, KvLevels, KvMix, KvPage, KvStorage, MatrixMix,
    ModelRefusal, ModelShape,
};

const EXPECTED: &str = include_str!("../../../fixtures/kv/pages.tsv");
const PAGE: usize = 128;
/// What the bytes around a page are filled with: none may change, and none may be read.
const AROUND: u32 = 0xa5a5_a5a5;

fn lines(kind: &str) -> Vec<Vec<&'static str>> {
    let fields = EXPECTED.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    fields.filter(|fields| fields[0] == kind).collect()
}

fn words(text: &str) -> Vec<u32> {
    let word = |at: usize| u32::from_str_radix(&text[at..at + 8], 16).unwrap();
    (0..text.len()).step_by(8).map(word).collect()
}

fn floats(text: &str) -> Vec<f32> {
    words(text).into_iter().map(f32::from_bits).collect()
}

fn bits(row: &[f32]) -> Vec<u32> {
    row.iter().map(|value| value.to_bits()).collect()
}

fn levels(width: &str) -> KvLevels {
    let both = [KvLevels::FOUR_BITS, KvLevels::TWO_BITS];
    both.into_iter().find(|levels| levels.bits().to_string() == width).expect("a code")
}

/// A matrix and its inverse, for a head of this many numbers.
fn matrices(head: usize) -> [Vec<f32>; 2] {
    let line = lines("mix").into_iter().find(|line| line[1] == head.to_string()).expect("a mix");
    [floats(line[2]), floats(line[3])]
}

/// The numbers of a head, and the rows of a page, as 16 bits hold them.
fn rows(name: &str) -> (usize, Vec<f32>) {
    let line = lines("rows").into_iter().find(|line| line[1] == name).expect("the rows");
    let half = |at: usize| u32::from_str_radix(&line[3][at..at + 4], 16).unwrap();
    let value = |at: usize| {
        let bits = half(at);
        let (exponent, fraction) = ((bits >> 10 & 31) as i32, (bits & 1023) as f32);
        let size = (1.0 + fraction / 1024.0) * 2.0_f32.powi(exponent - 15);
        match (bits & 0x7fff, bits >> 15) {
            (0, _) => 0.0,
            (_, 0) => size,
            _ => -size,
        }
    };
    let rows = (0..line[3].len()).step_by(4).map(value).collect();
    (line[2].parse().unwrap(), rows)
}

fn closed(name: &str, width: &str) -> (KvPage, Vec<u32>) {
    let (head, rows) = rows(name);
    let [matrix, inverse] = matrices(head);
    let mix = MatrixMix::new(head, &matrix, &inverse).unwrap();
    let page = KvPage::new(head, levels(width)).unwrap();
    let mut words = vec![AROUND; page.words()];
    let mut lines = vec![f32::NAN; page.lines_len()];
    let number = |token: usize, at: usize| rows[token * head + at];
    page.close(number, &mix, &mut lines, &mut words).unwrap();
    (page, words)
}

/// The rows of a page, each one decoded alone in 64 bits.
fn decoded(page: &KvPage, words: &[u32], levels: &KvLevels, mix: &dyn KvMix) -> Vec<Vec<f32>> {
    let (head, width) = (page.head(), levels.bits() as usize);
    let half = |at: usize| {
        let bits = words[at / 2] >> (at % 2 * 16) & 0xffff;
        let sign = if bits >> 15 == 0 { 1.0 } else { -1.0 };
        let size = f32::from_bits(((bits & 0x7fff) + (112 << 10)) << 13);
        if bits & 0x7fff == 0 {
            0.0
        } else {
            sign * size
        }
    };
    let codes = &words[(head + PAGE) / 2..];
    let row = |token: usize| {
        let level = |at: usize| {
            let place = (token * head + at) * width;
            levels.value(codes[place / 32] >> (place % 32)) * half(head + token)
        };
        let (mixed, mut row) = ((0..head).map(level).collect::<Vec<_>>(), vec![0.0; head]);
        mix.back(&mixed, &mut row);
        row.iter().enumerate().map(|(at, value)| value + half(at)).collect()
    };
    (0..PAGE).map(row).collect()
}

#[test]
fn bdd_q31_page_closed() {
    // Étant donné 128 lignes d'une tête, une matrice et son inverse
    let pages = lines("page");
    assert_eq!(pages.len(), 2 * lines("rows").len());
    for line in &pages {
        // Quand je ferme la page dans un code à 4 bits, puis à 2 bits
        let (page, found) = closed(line[1], line[2]);
        // Alors la moyenne, les échelles et les codes rangés sont au bit ceux de la référence Python
        assert_eq!(found, words(line[3]), "{} {}", line[1], line[2]);
        // Et des lignes toutes égales sont rendues par leur seule moyenne
        if line[1] == "same" {
            let [matrix, inverse] = matrices(page.head());
            let mix = MatrixMix::new(page.head(), &matrix, &inverse).unwrap();
            let first = &rows("same").1[..page.head()];
            for row in decoded(&page, &found, &levels(line[2]), &mix) {
                assert_eq!(row, first);
            }
        }
    }
    // Et une page qui n'a pas la bonne place, ou un mélange fait pour une autre tête, est refusée
    // avant d'écrire
    let [matrix, inverse] = matrices(8);
    let mix = MatrixMix::new(8, &matrix, &inverse).unwrap();
    for (head, more, longer, wanted) in [
        (8, 1, 0, Error::InvalidLength),
        (8, 0, 1, Error::InvalidLength),
        (16, 0, 0, Error::InvalidShape),
    ] {
        let page = KvPage::new(head, KvLevels::FOUR_BITS).unwrap();
        let mut words = vec![AROUND; page.words() + more];
        let mut lines = vec![0.0; page.lines_len() + longer];
        assert_eq!(page.close(|_, _| 1.0, &mix, &mut lines, &mut words), Err(wanted));
        assert!(words.iter().all(|&word| word == AROUND));
    }
}

#[test]
fn bdd_q32_closed_pages_read() {
    let reads = lines("read");
    assert_eq!(reads.len(), 4);
    for line in reads {
        // Étant donné les pages fermées d'un texte, une requête et une part pour chaque token
        let skipped: usize = line[3].parse().unwrap();
        let [query, turned, mut shares, wanted, sum] =
            [4, 5, 6, 7, 8].map(|field| floats(line[field]));
        let pages: Vec<_> = line[2].split(',').map(|name| closed(name, line[1])).collect();
        let (page, head) = (pages[0].0, query.len());
        let [matrix, inverse] = matrices(head);
        let mix = MatrixMix::new(head, &matrix, &inverse).unwrap();
        // Other heads have their pages between two of these.
        let stride = page.words() + 3;
        let mut text = vec![AROUND; stride * pages.len() - 3];
        for (place, (_, words)) in text.chunks_mut(stride).zip(&pages) {
            place[..page.words()].copy_from_slice(words);
        }
        let read = ClosedPages::new(page, &text, stride).unwrap();
        assert_eq!(read.tokens(), shares.len());
        // Quand je demande une note par token, puis la somme des lignes pesées par leurs parts
        let mut found = vec![f32::NAN; head];
        mix.turn(&query, &mut found);
        assert_eq!(bits(&found), bits(&turned));
        let mut scores = vec![7.0; shares.len()];
        read.scores(skipped, &query, &turned, &mut scores);
        // What a token that is not read has for a share is not looked at.
        shares[..skipped].fill(f32::NAN);
        let (mut lent, mut mixed) = (vec![f32::NAN; head], vec![f32::NAN; head]);
        read.gather(skipped, &shares, &mix, &mut lent, &mut mixed);
        // Alors les notes et la somme sont au bit celles de la référence Python
        // Et les premiers tokens, gardés exacts ailleurs, n'y sont pas lus
        assert_eq!(bits(&scores[skipped..]), bits(&wanted));
        assert!(scores[..skipped].iter().all(|&score| score == 7.0));
        assert_eq!(bits(&mixed), bits(&sum));
        // Et à l'arrondi près celles de chaque ligne décodée à part
        let levels = levels(line[1]);
        let rows = pages.iter().flat_map(|(page, words)| decoded(page, words, &levels, &mix));
        let mut apart = vec![0.0_f64; head];
        for ((row, score), share) in rows.zip(&scores).zip(&shares).skip(skipped) {
            let product = |(x, y): (&f32, &f32)| f64::from(*x) * f64::from(*y);
            let size: f64 = row.iter().zip(&query).map(|pair| product(pair).abs()).sum();
            let alone: f64 = row.iter().zip(&query).map(product).sum();
            assert!((alone - f64::from(*score)).abs() <= 1e-4 * (1.0 + size), "{alone} {score}");
            for (sum, value) in apart.iter_mut().zip(&row) {
                *sum += product((value, share));
            }
        }
        for (alone, together) in apart.iter().zip(&mixed) {
            assert!((alone - f64::from(*together)).abs() < 1e-5, "{alone} {together}");
        }
    }
}

#[test]
fn a_mix_or_a_page_of_another_shape_is_refused() {
    let (four, few, many) = ([1.0, 0.0, 0.0, 1.0], [1.0; 3], [1.0; 9]);
    for (head, matrix, inverse) in
        [(2, &four[..], &few[..]), (2, &many[..], &four[..]), (3, &four[..], &four[..])]
    {
        assert_eq!(MatrixMix::new(head, matrix, inverse).unwrap_err(), Error::InvalidLength);
    }
    assert_eq!(MatrixMix::new(0, &[], &[]).unwrap_err(), Error::InvalidLength);
    for bad in [f32::NAN, f32::INFINITY] {
        let matrix = [1.0, bad, 0.0, 1.0];
        for (matrix, inverse) in [(&matrix, &four), (&four, &matrix)] {
            assert_eq!(MatrixMix::new(2, matrix, inverse).unwrap_err(), Error::NonFiniteInput);
        }
    }
    for head in [0, 7, usize::MAX - 1] {
        assert_eq!(KvPage::new(head, KvLevels::TWO_BITS).unwrap_err(), Error::InvalidShape);
    }
    let page = KvPage::new(8, KvLevels::TWO_BITS).unwrap();
    let words = vec![0; 2 * page.words()];
    for (length, stride) in [(page.words(), page.words() - 1), (words.len() - 1, page.words())] {
        let refused = ClosedPages::new(page, &words[..length], stride).unwrap_err();
        assert_eq!(refused, Error::InvalidLength);
    }
}

#[test]
fn a_row_that_leaves_the_range_is_refused() {
    let (wide, inverse) = ([f32::MAX, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 1.0]);
    let mix = MatrixMix::new(2, &wide, &inverse).unwrap();
    let page = KvPage::new(2, KvLevels::FOUR_BITS).unwrap();
    let (mut lines, mut words) = (vec![0.0; page.lines_len()], vec![0; page.words()]);
    let number = |token: usize, _: usize| if token == 5 { Half::of(4096.0).value() } else { 0.0 };
    let found = page.close(number, &mix, &mut lines, &mut words);
    assert_eq!(found, Err(Error::NonFiniteOutput));
}

#[test]
fn bdd_q37_mix_without_a_file() {
    // Étant donné une tête de 128 puis de 256 nombres
    assert_eq!(lines("signs").len(), 2);
    for line in lines("signs") {
        let head: usize = line[1].parse().unwrap();
        let (row, wanted) = (floats(line[2]), floats(line[3]));
        let mix = HadamardMix::new(head).unwrap();
        let [mut mixed, mut turned, mut back] = [0; 3].map(|_| vec![0.0; head]);
        // Quand je la mélange sans fichier, puis la ramène
        mix.mix(&row, &mut mixed);
        mix.turn(&row, &mut turned);
        mix.back(&mixed, &mut back);
        // Alors le mélange est au bit celui de la référence Python, le même pour une requête
        assert_eq!((bits(&mixed), bits(&turned)), (bits(&wanted), bits(&wanted)), "{head}");
        // Et le retour rend la ligne de départ, à l'arrondi près
        let far = |(found, given): (&f32, &f32)| (found - given).abs() > 1e-5;
        assert!(!back.iter().zip(&row).any(far), "{head}");
    }
    // Et une tête qui n'est pas une puissance de 2, ou de plus de 256 nombres, est refusée
    for head in [0, 6, 96, 512] {
        assert_eq!(HadamardMix::new(head).err(), Some(Error::InvalidShape), "{head}");
        // Et le plan mémoire la refuse avec sa raison, quand 16 bits la prennent
        let shape = ModelShape {
            blocks: 1,
            embedding: head,
            kv_heads: 1,
            key_length: head,
            value_length: head,
            vocabulary: 1,
            trained_context: PAGE,
        };
        for storage in [KvStorage::H4, KvStorage::H2] {
            let refused = Err(ModelRefusal::UnmixableHead { head });
            assert_eq!(shape.kv_cache_bytes(PAGE, storage), refused);
        }
        assert!(shape.kv_cache_bytes(PAGE, KvStorage::F16).is_ok(), "{head}");
    }
}
