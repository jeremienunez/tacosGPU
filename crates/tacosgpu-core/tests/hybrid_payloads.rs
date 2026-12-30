//! The payloads of a hybrid file at fault: scenario h34 of features/hybrid.feature.
//!
//! The file of each small model is written whole, then given with its end cut or with
//! one value replaced, and its weights are asked for. The reader checks the tensors in
//! the order of its table: the table of tokens, the gains of the output, the output
//! table when the model has one of its own, then the blocks one after the other. The
//! file holds them in another order, which is what lets the two be told apart.
#[path = "support/hybrid_run.rs"]
mod run;

use run::file;
use run::file::record::directory::PTQ1_ID;
use run::{cut_refusal, refusal};
use tacosgpu_core::ModelRefusal;

/// Scales that no weight can have: the two infinities, then two that are no number.
const NO_SCALE: [u16; 4] = [0x7c00, 0xfc00, 0x7e00, 0xffff];
/// The same for a 32-bit value.
const NO_VALUE: [u32; 4] = [0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0x7f80_0001];
/// A ternary table is made of blocks of this many bytes, each ending with its scale.
const BLOCK: usize = 28;
const SCALE: usize = 2;
/// The first tensor of the table, and the second.
const LOOKUP: &str = "token_embd.weight";
const GAINS: &str = "output_norm.weight";
/// The first tensor of a block in the table.
const BEFORE: &str = "attn_norm.weight";

/// The block of a tensor of the file, and its name inside the block.
fn named(name: &str) -> (Option<usize>, &str) {
    match name.strip_prefix("blk.").and_then(|rest| rest.split_once('.')) {
        Some((block, rest)) => (Some(block.parse().unwrap()), rest),
        None => (None, name),
    }
}

/// What a refusal says of a payload: how it is at fault, its block, its name.
fn fault(refusal: Option<ModelRefusal>) -> (String, Option<usize>, String) {
    match refusal {
        Some(ModelRefusal::TensorTruncated { block, tensor }) => {
            ("cut".into(), block, tensor.into())
        }
        Some(ModelRefusal::TensorNotFinite { block, tensor }) => {
            ("not finite".into(), block, tensor.into())
        }
        other => (format!("{other:?}"), None, String::new()),
    }
}

/// The same, as it is expected for a tensor of the file.
fn wanted(how: &str, name: &str) -> (String, Option<usize>, String) {
    let (block, rest) = named(name);
    (how.into(), block, rest.into())
}

#[test]
fn bdd_h34_payloads_refused() {
    for model in ["a", "b"] {
        // Étant donné le fichier d'un petit modèle hybride, altéré dans ses poids
        let directory = file::directory(model);
        let (whole, places) = file::laid(model, &directory);
        let place = |name: &str| places.iter().find(|(found, _)| found == name).unwrap().1.clone();
        let (first, last) = (&places[0], &places[places.len() - 1]);
        let (table, gains) = (place(LOOKUP), place(GAINS));
        // The file does not hold its tensors in the order of the table.
        assert!(first.0 != LOOKUP && gains.start < table.start, "{model}");
        assert!(last.0.starts_with("blk."), "{model}");

        // Quand je lis ses poids
        // Alors le fichier intact est accepté, jusqu'au dernier octet de son dernier tenseur
        assert_eq!(refusal(&whole), None, "{model}");
        assert_eq!(cut_refusal(&whole[..last.1.end]), None, "{model}");

        // Et chaque tenseur coupé d'un octet est refusé, et le tenseur nommé avec son bloc
        // est bien coupé
        let end = &whole[..last.1.end - 1];
        assert_eq!(fault(cut_refusal(end)), wanted("cut", &last.0), "{model}");
        for (at, (name, place)) in places.iter().enumerate() {
            let (how, block, tensor) = fault(cut_refusal(&whole[..place.end - 1]));
            let cut = places[at..].iter().any(|(other, _)| named(other) == (block, &*tensor));
            assert!(how == "cut" && cut, "{model} {name}: {how} {block:?} {tensor}");
        }

        // Et de plusieurs tenseurs coupés, le premier dans l'ordre de la table est nommé,
        // pas le premier du fichier
        let alone = &whole[..first.1.start];
        assert_eq!(fault(cut_refusal(alone)), wanted("cut", LOOKUP), "{model}");
        let inside = places.iter().position(|(name, _)| name.starts_with("blk.")).unwrap();
        assert!(places[inside..].iter().all(|(name, _)| name.starts_with("blk.")), "{model}");
        assert_ne!(named(&places[inside].0), (Some(0), BEFORE), "{model}");
        let outside = &whole[..places[inside].1.start];
        let before = format!("blk.0.{BEFORE}");
        assert_eq!(fault(cut_refusal(outside)), wanted("cut", &before), "{model}");

        // Et un tenseur coupé passe avant toute valeur fautive
        let scale = table.start + BLOCK - SCALE..table.start + BLOCK;
        let mut both = end.to_vec();
        both[scale.clone()].copy_from_slice(&NO_SCALE[2].to_le_bytes());
        assert_eq!(fault(cut_refusal(&both)), wanted("cut", &last.0), "{model}");

        // Et chaque échelle et chaque valeur 32 bits infinie ou qui n'est pas un nombre est
        // refusée et nommée avec son bloc
        let mut file = whole.clone();
        for (tensor, (name, place)) in directory.tensors.iter().zip(&places) {
            assert_eq!(&tensor.name, name, "{model}");
            let (first, patterns): (usize, Vec<Vec<u8>>) = if tensor.kind == PTQ1_ID {
                let patterns = NO_SCALE.iter().map(|pattern| pattern.to_le_bytes().to_vec());
                (place.start + BLOCK - SCALE, patterns.collect())
            } else {
                (
                    place.start,
                    NO_VALUE.iter().map(|pattern| pattern.to_le_bytes().to_vec()).collect(),
                )
            };
            // The first scale or value of the tensor, then the last.
            for at in [first, place.end - patterns[0].len()] {
                for pattern in &patterns {
                    let span = at..at + pattern.len();
                    file[span.clone()].copy_from_slice(pattern);
                    let found = fault(refusal(&file));
                    assert_eq!(
                        found,
                        wanted("not finite", name),
                        "{model} at {at}: {pattern:02x?}"
                    );
                    file[span.clone()].copy_from_slice(&whole[span]);
                }
            }
        }
        assert_eq!(refusal(&file), None, "{model}");

        // Et de deux valeurs fautives, la première dans l'ordre de la table est nommée
        file[gains.start..gains.start + 4].copy_from_slice(&NO_VALUE[2].to_le_bytes());
        assert_eq!(fault(refusal(&file)), wanted("not finite", GAINS), "{model}");
        file[scale].copy_from_slice(&NO_SCALE[2].to_le_bytes());
        assert_eq!(fault(refusal(&file)), wanted("not finite", LOOKUP), "{model}");
    }
}
