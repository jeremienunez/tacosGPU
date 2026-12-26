//! Benchmark of the cut of a text into pieces, the step before the merges.
//!
//! Six fixed texts of about 8 KiB are cut again and again; for each, the
//! program prints one line of JSON with the median of 31 samples. The texts,
//! their lengths and the checksums of their pieces are those of the study of
//! 2026-12-26 on the cut of Unicode text (see docs/TOKENIZER.md): the program
//! stops before any measure if a text or its pieces are not those.
//! No claim about a whole tokenizer, nor about the hardware of a user.
//!
//! ```sh
//! cargo run --release -p tacosgpu-bench --bin pieces
//! cargo run --release -p tacosgpu-bench --bin pieces --features tiny-character-table
//! ```
use std::{hint::black_box, time::Instant};
use tacosgpu_core::text_pieces;

/// A name, the text that is repeated, the bytes of the text that is cut,
/// and the checksum of its pieces.
type Case = (&'static str, &'static str, usize, u64);

const CASES: [Case; 6] = [
    (
        "code",
        "fn step(v: &[u32]) -> u32 { v.iter().copied().sum() } // total\n",
        8253,
        11_480_526_192_409_010_366,
    ),
    (
        "fr",
        "Aujourd’hui, Agnès a écrit un résumé. Est-ce qu’il tient en 512 tokens ?\n",
        8262,
        5_448_343_404_530_160_167,
    ),
    (
        "mixed",
        "Écrire à Tokyo 東京 北京 한글 ภาษาไทย ความรู้ مُحَمَّد שלום ١٢३ 🇫🇷 👩🏽‍💻 é. \r\n",
        8288,
        7_274_894_121_988_851_041,
    ),
    (
        "cjk",
        "一段文章，包含中文、汉字和数字１２３。東京で日本語を読みます。서울 한국어\n",
        8250,
        13_172_520_967_847_685_147,
    ),
    (
        "thai",
        "การทดลองภาษาไทย ความรู้คือพลัง ทดสอบการแบ่งคำ ตัวเลขไทย ๑๒๓\n",
        8330,
        18_115_024_706_188_054_091,
    ),
    ("blanks", "  \t\r\n \t    \n\u{a0}  word!   \t\n\n", 8208, 5_334_244_722_942_331_953),
];
/// Each text is repeated until it has at least this many bytes.
const AT_LEAST: usize = 8192;
const SAMPLES: usize = 31;
/// The microseconds that one sample aims to last, far above the grain of a clock.
const AIMED: f64 = 4000.0;

/// The text of a case: its words, repeated whole.
fn text_of(case: &Case) -> String {
    case.1.repeat(AT_LEAST.div_ceil(case.1.len()))
}

/// The count of the pieces of a text, and a checksum of their lengths in order.
fn walk(text: &str) -> (usize, u64) {
    let add = |(count, sum): (usize, u64), piece: &str| {
        (count + 1, sum.wrapping_mul(33).wrapping_add(piece.len() as u64))
    };
    text_pieces(text).fold((0, 1), add)
}

/// The microseconds that one cut of the text takes, over `times` cuts.
fn sample(text: &str, times: usize) -> f64 {
    let start = Instant::now();
    for _ in 0..times {
        black_box(walk(black_box(text)));
    }
    start.elapsed().as_secs_f64() * 1.0e6 / times as f64
}

fn main() {
    assert!(std::env::args().nth(1).is_none(), "usage: pieces, with no argument");
    let (table, table_bytes) =
        if cfg!(feature = "tiny-character-table") { ("tiny", 4473) } else { ("standard", 8328) };
    for case in &CASES {
        let (name, _, bytes, checksum) = *case;
        let text = text_of(case);
        assert_eq!(text.len(), bytes, "{name}: another text");
        let (pieces, found) = walk(&text);
        assert_eq!(found, checksum, "{name}: other pieces");
        let mut times = 16;
        for _ in 0..5 {
            times = ((AIMED / sample(&text, times).max(0.1)) as usize).clamp(1, 10_000);
        }
        let mut samples = [0.0_f64; SAMPLES];
        for kept in &mut samples {
            *kept = sample(&text, times);
        }
        samples.sort_unstable_by(f64::total_cmp);
        println!("{{\"benchmark\":\"text_pieces\",\"table\":\"{table}\",\"table_bytes\":{table_bytes},\"arch\":\"{}\",\"text\":\"{name}\",\"bytes\":{bytes},\"pieces\":{pieces},\"cuts_per_sample\":{times},\"samples\":{SAMPLES},\"median_us\":{:.3}}}",
            std::env::consts::ARCH, samples[SAMPLES / 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::{text_of, walk, CASES};

    #[test]
    fn the_texts_and_their_pieces_are_those_of_the_study() {
        let found = CASES.each_ref().map(|case| (text_of(case).len(), walk(&text_of(case)).1));
        assert_eq!(found, CASES.map(|(_, _, bytes, checksum)| (bytes, checksum)));
    }

    #[test]
    fn the_checksum_tells_the_order_of_the_pieces() {
        assert_eq!(walk(""), (0, 1));
        assert_eq!(walk("ab c"), (2, (33 + 2) * 33 + 2));
        assert_eq!([walk("a bcd").1, walk("abc d").1], [(33 + 1) * 33 + 4, (33 + 3) * 33 + 2]);
    }
}
