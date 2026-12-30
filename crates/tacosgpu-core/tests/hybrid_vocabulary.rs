//! Scenario D15 of features/tokenizer.feature: a hybrid file whose vocabulary and whose
//! tables do not count the same tokens is refused with both counts.
//!
//! The directory of each small model is written without a payload: the refusal comes
//! from the directory alone, before a weight is read. The vocabulary is given one token
//! more or less, then each table one row more or less: the table of tokens, and the
//! output table of the model that has one of its own.
#[path = "support/hybrid_run.rs"]
mod run;

use run::cut_refusal;
use run::file;
use run::file::record::directory::{texts, PTQ1_ID};
use tacosgpu_core::ModelRefusal;

const TOKENS: &str = "tokenizer.ggml.tokens";
const LOOKUP: &str = "token_embd.weight";
const OUTPUT: &str = "output.weight";

#[test]
fn bdd_d15_vocabulary_and_head() {
    let mut output_tables = 0;
    for model in ["a", "b"] {
        let whole = file::directory(model);
        let lookup = whole.tensors.iter().find(|tensor| tensor.name == LOOKUP).expect("a table");
        let (wide, tokens) = (lookup.dims[0], lookup.dims[1]);
        let own_output = whole.tensors.iter().any(|tensor| tensor.name == OUTPUT);
        output_tables += usize::from(own_output);
        // The directory as it is passes the census: only its payloads are missing.
        let unchanged = cut_refusal(&whole.bytes());
        assert!(matches!(unchanged, Some(ModelRefusal::TensorTruncated { .. })), "{unchanged:?}");
        let counts = |stated: u64, rows: u64| {
            Some(ModelRefusal::VocabularyMismatch { tokens: stated as usize, rows: rows as usize })
        };
        // Étant donné un fichier dont le vocabulaire compte un token de plus ou de moins que la table de sortie
        for stated in [tokens - 1, tokens + 1] {
            let mut directory = whole.clone();
            let words: Vec<String> = (0..stated).map(|token| format!("t{token}")).collect();
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            directory.set(TOKENS, texts(&words));
            // Quand je l'ouvre
            let refusal = cut_refusal(&directory.bytes());
            // Alors il est refusé avant toute génération, avec les deux comptes
            assert_eq!(refusal, counts(stated, tokens), "{model}: {stated} tokens");
        }
        // The same when a table is the one that counts a row more or less.
        for name in [LOOKUP, OUTPUT] {
            if name == OUTPUT && !own_output {
                continue;
            }
            for rows in [tokens - 1, tokens + 1] {
                let mut directory = whole.clone();
                directory.reshape(name, PTQ1_ID, &[wide, rows]);
                assert_eq!(cut_refusal(&directory.bytes()), counts(tokens, rows), "{model} {name}");
            }
        }
        // A table of another width is no matter of vocabulary: it is named as before.
        let mut directory = whole.clone();
        directory.reshape(LOOKUP, PTQ1_ID, &[wide + wide, tokens]);
        let named = ModelRefusal::TensorMismatch { block: None, tensor: LOOKUP };
        assert_eq!(cut_refusal(&directory.bytes()), Some(named), "{model}");
    }
    // One of the two small models has an output table of its own.
    assert!(output_tables > 0, "no small model has an output table of its own");
}
