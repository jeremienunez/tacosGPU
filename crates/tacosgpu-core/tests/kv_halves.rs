//! Scenario q25 of features/quantization.feature: one number of the KV cache in 16 bits.
//!
//! The expected bits are read from fixtures/kv/sixteen_bits.tsv. A Python script writes that
//! file with its own binary16 and no code of the crate.
use tacosgpu_core::Half;

const EXPECTED: &str = include_str!("../../../fixtures/kv/sixteen_bits.tsv");

fn lines(kind: &str) -> Vec<Vec<&'static str>> {
    let fields = EXPECTED.lines().map(|line| line.split('\t').collect::<Vec<_>>());
    fields.filter(|fields| fields[0] == kind).collect()
}

fn word(text: &str) -> u32 {
    u32::from_str_radix(text, 16).unwrap()
}

/// The fingerprint of scripts/operator_float32.py: FNV-1a, one step for each word.
fn fingerprint(values: impl Iterator<Item = f32>) -> u64 {
    values.fold(0xcbf2_9ce4_8422_2325, |state, value| {
        (state ^ u64::from(value.to_bits())).wrapping_mul(0x100_0000_01b3)
    })
}

#[test]
fn bdd_q25_sixteen_bits_in_core() {
    // Étant donné des valeurs normales, à mi-chemin, trop petites et trop grandes
    let (cases, sweeps) = (lines("value"), lines("sweep"));
    assert_eq!((cases.len(), sweeps.len()), (72, 2));
    for fields in cases {
        // Quand le cœur les range en 16 bits, puis les relit
        let half = Half::of(f32::from_bits(word(fields[1])));
        // Alors les bits rangés et les valeurs relues sont ceux de la référence Python
        assert_eq!(u32::from(half.bits()), word(fields[2]), "{}", fields[1]);
        assert_eq!(half.value().to_bits(), word(fields[3]), "{}", fields[1]);
    }
    for fields in sweeps {
        let words = (word(fields[1])..=word(fields[2])).step_by(fields[3].parse().unwrap());
        assert_eq!(words.clone().count().to_string(), fields[4]);
        let read = words.map(|word| Half::of(f32::from_bits(word)).value());
        assert_eq!(format!("fnv:{:016x}", fingerprint(read)), fields[5]);
    }
    // Et une valeur trop petite est rangée à zéro, une valeur trop grande à la plus grande finie
    let edges = [(1e-10, 0.0), (-1e-10, 0.0), (1e10, 65504.0), (-1e10, -65504.0)];
    for (value, stored) in edges {
        assert_eq!(Half::of(value).value().to_bits(), f32::to_bits(stored));
    }
}

#[test]
fn a_stored_number_is_stored_as_itself() {
    for bits in (0x0400..=0x7bff_u16).flat_map(|bits| [bits, bits | 0x8000]) {
        let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
        let (exponent, fraction) = (i32::from(bits >> 10 & 31), f32::from(bits & 1023));
        let value = sign * (1.0 + fraction / 1024.0) * 2.0_f32.powi(exponent - 15);
        assert_eq!((Half::of(value).bits(), Half::of(value).value()), (bits, value));
    }
}
