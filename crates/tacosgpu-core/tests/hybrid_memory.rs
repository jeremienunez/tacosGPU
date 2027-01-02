//! Scenario M13 of features/memory.feature: the bytes that a hybrid file and a
//! session fix, item by item, held to the Python reference.
//!
//! The directory of each pinned file is rebuilt from its record, without a payload:
//! nothing here reads a weight. fixtures/hybrid/memory.tsv is written by
//! scripts/hybrid_memory.py from the same records, for the contexts that the table of
//! the settings offers. The record of a file states its tokens as a count only: the
//! rebuilt directory holds as many empty texts, so the stored tokenizer is checked
//! here against that count, and against the real files nowhere in this test.
#[path = "support/hybrid_file.rs"]
mod file;

use file::record::{addressable, directory, fields, PINNED};
use tacosgpu_core::{
    setting, Error, Gguf, GgufError, GgufLimits, HybridBytes, KvStorage, ModelRefusal, WorkingBytes,
};

const MEMORY: &str = include_str!("../../../fixtures/hybrid/memory.tsv");
/// The items of a line `plan`, in the order of the record.
const ITEMS: [&str; 7] =
    ["weights", "scales", "logits", "attention_cache", "convolution", "recurrent", "working"];
/// An empty text is stored as its length alone, on eight bytes.
const EMPTY_TEXT: usize = 8;
const VALUE: usize = core::mem::size_of::<f32>();
/// What a caller states beyond the file: three figures that differ.
const WORKING: WorkingBytes = WorkingBytes { scratch: 4096, staging: 8192, margin: 16384 };

/// The field `name=<number>` among the fields of a line.
fn stated(line: &[&str], name: &str) -> usize {
    let found = line.iter().find_map(|field| field.strip_prefix(name)?.strip_prefix('='));
    found.unwrap_or_else(|| panic!("no {name} in {line:?}")).parse().expect("a number")
}

#[test]
fn bdd_m13_hybrid_ledger() {
    // Étant donné le répertoire de chaque fichier hybride figé et chaque contexte proposé
    let offered = setting("context").expect("the setting of the context").offered;
    let recorded: Vec<u64> = fields(MEMORY, "contexts")[0][0]
        .split(',')
        .map(|context| context.parse().expect("a context"))
        .collect();
    assert_eq!(recorded, offered, "run scripts/hybrid_memory.py with the offered contexts");
    assert!(offered.len() > 1);
    let plans = fields(MEMORY, "plan");
    assert_eq!(plans.len(), PINNED.len() * offered.len());
    for (name, record) in PINNED {
        let model = directory(record);
        let bytes = model.bytes();
        let limits = GgufLimits::default();
        let Err(GgufError::IndexTooSmall { required }) =
            Gguf::parse_directory(&bytes, &limits, &mut [])
        else {
            panic!("{name}: a directory needs an index")
        };
        let mut places = vec![0; required];
        let gguf = Gguf::parse_directory(&bytes, &limits, &mut places).expect("a directory");
        if !addressable(record) {
            // The plan counts what memory holds, and a 32-bit one cannot hold the
            // largest file: its directory is read, and nothing is counted for it.
            let context = usize::try_from(offered[0]).expect("a context");
            let refused = Err(ModelRefusal::SizeOverflow);
            assert_eq!(HybridBytes::count(&gguf, context), refused, "{name}");
            assert!(usize::BITS < 64 && name == "27b", "{name}");
            continue;
        }
        let (figures, attention) = (&fields(record, "figures")[0], &fields(record, "attention")[0]);
        let blocks = fields(record, "kinds")[0].last().expect("the kinds").matches('A').count();
        assert!(blocks > 0, "{name}");
        let mut counted = Vec::new();
        for &context in offered {
            let context = usize::try_from(context).expect("a context");
            // Quand je calcule le plan mémoire
            let found = HybridBytes::count(&gguf, context)
                .unwrap_or_else(|refusal| panic!("{name} at {context}: {refusal:?}"));
            // Alors chaque poste est celui de la référence Python
            let wanted = format!("context={context}");
            let line = plans.iter().find(|line| line[0] == name && line[1] == wanted);
            let line = line.unwrap_or_else(|| panic!("{name}: no plan for {wanted}"));
            let items = [
                found.weights,
                found.scales,
                found.logits,
                found.attention_cache,
                found.convolution,
                found.recurrent,
                found.working,
            ];
            assert_eq!(items, ITEMS.map(|item| stated(line, item)), "{name} at {context}");
            assert_eq!(found.tokenizer, stated(figures, "vocabulary") * EMPTY_TEXT, "{name}");
            // Et le cache d'attention ne compte que les blocs d'attention et suit le contexte
            let cache = blocks * 2 * stated(attention, "keys") * context * VALUE;
            assert_eq!(found.attention_cache, cache, "{name} at {context}");
            // Et le total exact est admis, un octet de moins est refusé avant la lecture des poids
            let plan = found.plan(WORKING).expect("a plan");
            assert_eq!(plan.kv_cache, found.attention_cache);
            assert_eq!(plan.recurrent_state, found.convolution + found.recurrent);
            assert_eq!(plan.scratch, found.working + WORKING.scratch);
            assert_eq!((plan.staging, plan.margin), (WORKING.staging, WORKING.margin));
            let total = plan.total_bytes().expect("a total");
            let summed: usize = items.iter().sum::<usize>() + found.tokenizer;
            assert_eq!(total, summed + WORKING.scratch + WORKING.staging + WORKING.margin);
            assert_eq!(plan.admit(total), Ok(total), "{name} at {context}");
            let short = Error::InsufficientMemory { required: total, budget: total - 1 };
            assert_eq!(plan.admit(total - 1), Err(short), "{name} at {context}");
            // Et en 16 bits le cache en prend la moitié, et un token une clé et une valeur de plus
            // pour les calculer
            let half = HybridBytes::count_in(&gguf, context, KvStorage::F16).expect("a count");
            let desk = 2 * stated(attention, "keys") * VALUE;
            let (attention_cache, working) = (cache / 2, found.working + desk);
            assert_eq!(half, HybridBytes { attention_cache, working, ..found }, "{name}");
            let exact = HybridBytes::count_in(&gguf, context, KvStorage::F32);
            assert_eq!(exact, Ok(found), "{name}");
            counted.push(found);
        }
        // Et la mémoire de convolution et la mémoire récurrente ne dépendent pas du contexte
        let first = counted[0];
        for found in &counted {
            assert_eq!(
                (found.convolution, found.recurrent, found.weights, found.scales),
                (first.convolution, first.recurrent, first.weights, first.scales),
                "{name}"
            );
        }
        assert!(first.convolution > 0 && first.recurrent > 0, "{name}");
        // A context out of the trained range is refused, and nothing is counted for it.
        assert!(HybridBytes::count(&gguf, 0).is_err(), "{name}");
    }
}
