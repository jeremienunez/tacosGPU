//! The shaders, read as texts, against what the records of plans and of batches say of them.
#[path = "support/batch_kernels.rs"]
mod batch_kernels;
#[path = "support/batch_record.rs"]
#[allow(dead_code)]
mod batch_record;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "support/shader.rs"]
mod shader;

use plan_record::{lines, DENSE, HYBRIDS};
use shader::Entry;
use std::collections::BTreeMap;
use std::path::Path;

/// The entries that only a batch calls, one object for each.
const OF_A_BATCH: [&str; 5] =
    ["pack_bytes", "batch_product", "batch_convolution", "batch_recurrence", "batch_next"];

/// Every shader of the crate, with the folder that holds it when it has one of its own.
fn sources() -> Vec<(Option<String>, String)> {
    let mut found = Vec::new();
    let mut waiting = vec![(None, Path::new(env!("CARGO_MANIFEST_DIR")).join("kernels"))];
    while let Some((folder, path)) = waiting.pop() {
        for file in std::fs::read_dir(path).expect("a folder of shaders") {
            let file = file.unwrap();
            if file.file_type().unwrap().is_dir() {
                waiting.push((Some(file.file_name().into_string().unwrap()), file.path()));
            } else {
                let text = std::fs::read_to_string(file.path()).expect("a shader");
                found.push((folder.clone(), text));
            }
        }
    }
    found
}

/// Every entry of every shader of the crate: those of a folder apart, then by its name.
fn entries() -> BTreeMap<(Option<String>, String), Entry> {
    let mut found = BTreeMap::new();
    for (folder, source) in sources() {
        for (name, entry) in shader::entries(&source) {
            let known = found.insert((folder.clone(), name.clone()), entry);
            assert!(known.is_none(), "two entries are named {name}");
        }
    }
    found
}

/// The folders that `model` looks in for a kernel, the first one that has it. The tables of a
/// hybrid are ternary, those of the first family binary, and its keys go by stripes. Those that
/// only a batch calls have a folder of their own.
fn folders(model: &str) -> Vec<Option<String>> {
    let own = ["binary", "striped"].map(|name| Some(name.to_owned()));
    let own = own.into_iter().filter(|_| model == DENSE);
    own.chain([None, Some("batch".to_owned())]).collect()
}

/// The Python reference and the shaders were written apart: what the records say of a kernel
/// is what its entry uses, no more and no less.
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
#[test]
fn the_record_describes_each_shader() {
    let (entries, mut called) = (entries(), BTreeMap::new());
    // The products of the first family have one name for two entries, by the form of the row.
    let named = HYBRIDS.into_iter().chain([DENSE]).flat_map(|model| {
        let kernels = lines("kernel", model).into_iter().chain(batch_record::kernels(model));
        kernels.flat_map(move |kernel| {
            let key = kernel.plain[0].split(':').next().unwrap();
            let second = (model == DENSE && key == "product").then_some("product_of_sums");
            [Some(key), second].into_iter().flatten().map(move |key| (model, kernel.clone(), key))
        })
    });
    for (model, kernel, key) in named {
        let name = kernel.plain[0];
        let found = folders(model)
            .into_iter()
            .find_map(|folder| entries.get_key_value(&(folder, key.to_owned())));
        let (key, entry) = found.unwrap_or_else(|| panic!("no shader for {name}"));
        // A length is a field of the record, or one that the file computes, as PARTS.
        let fixed = |name: &str| entry.fixed.get(name).map(|one| shader::whole(one, &|_| None));
        let open = |name: &str| match kernel.named.get(name) {
            Some(value) => value.parse().ok(),
            None => entry.fixed.get(name).map(|one| u64::from(shader::whole(one, &fixed))),
        };
        let found = [
            ("lanes", entry.count(&entry.lanes, &open)),
            ("memory", entry.memory(&open)),
            ("bindings", entry.bindings.len() as u64),
        ];
        for (what, found) in found {
            assert_eq!(found, kernel.count(what), "{model}, {name}: {what}");
        }
        let capitals = |name: &&&str| name.chars().all(|letter| !letter.is_lowercase());
        let given: Vec<&str> = kernel.named.keys().filter(capitals).copied().collect();
        let wanted: Vec<&str> = entry.constants.keys().map(String::as_str).collect();
        assert_eq!(wanted, given, "{model}, {name}: its constants");
        let valued = entry.constants.iter().find(|(_, (_, valued))| *valued);
        assert_eq!(valued, None, "{model}, {name}: a shader gives a value to its constant");
        called.insert(key, ());
    }
    // The records name no kernel of the pages: the proof of the judge calls them on a card.
    let of_the_pages = |(folder, name): &&(Option<String>, String)| {
        folder.as_deref() == Some("paged") || name == "keep_half"
    };
    let apart = entries.keys().filter(of_the_pages).count();
    assert_eq!(called.len() + apart, entries.len(), "a shader that no model calls");
}

/// No record says which bindings a kernel writes: the object of each kernel of a batch does, and
/// is held to its shader.
#[test]
fn each_kernel_of_a_batch_describes_its_shader() {
    let kernels = batch_kernels::all();
    let entries: Vec<_> = kernels.iter().map(|one| one.entry().name).collect();
    assert_eq!(entries, OF_A_BATCH, "one object for each entry of a batch");
    for kernel in kernels {
        batch_kernels::hold(kernel.as_ref());
    }
}

/// A table of tokens may hold more values than 32 bits count, and a plan accepts it: its blocks
/// fit them. Found by its values, the row of token 524,288 would be that of token 0.
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
#[test]
fn a_token_far_in_its_table_finds_its_own_row() {
    const WIDTH: u32 = 8_192;
    const TOKEN: &str = "tokens[BEFORE + tokens[0]]";
    // The same word, for the token of a batch at its rank.
    const RANKED: &str = "tokens[BEFORE + tokens[0] + id.y]";
    let sources = sources().into_iter().map(|(_, source)| source);
    let named = |source: &String| source.contains(TOKEN) || source.contains(RANKED);
    let sources: Vec<_> = sources.filter(named).collect();
    assert_eq!(sources.len(), 2, "one shader of tokens for each format of their table");
    for source in &sources {
        let block = shader::between(source, "let block =", ';').expect("the block of a value");
        let fixed = &shader::entries(source)["embedding"].fixed;
        for token in [0, 1, 524_287, 524_288, 599_999] {
            for column in [0, 127, 128, WIDTH - 1] {
                let open = |name: &str| match name {
                    "WIDTH" => Some(WIDTH),
                    "column" => Some(column),
                    TOKEN | RANKED => Some(token),
                    name => fixed.get(name).map(|value| shader::whole(value, &|_| None)),
                };
                assert_eq!(
                    shader::whole(block, &open),
                    token * (WIDTH / 128) + column / 128,
                    "{token}"
                );
            }
        }
    }
}

/// Subgroups and short floats, which a card may lack: a shader that used one would turn it on.
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
#[test]
fn no_shader_turns_on_an_optional_function() {
    for (_, source) in sources() {
        assert!(!source.lines().any(|line| line.trim_start().starts_with("enable ")), "{source}");
    }
}

/// The host gives the tokens chosen before the place that the fault names: each kernel that
/// raises it writes the place plus one, and leaves the one that an earlier token wrote. A kernel
/// that a batch is given keeps the smallest place, for a later token may raise it first.
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
#[test]
fn a_fault_names_the_first_place_that_has_one() {
    // Those that are given one token at a time write a word that is still zero.
    const ALONE: &str = "if (atomicLoad(&tokens.fault) == 0u) \
        { atomicStore(&tokens.fault, tokens.place + 1u); }";
    // Those of a batch write a word that is zero or holds a later place, by one same function. It
    // is held whole: without `held = swapped.old_value;`, two lanes that raise the fault at once
    // may never leave its loop.
    const SMALLEST: &str = "fn raise_fault(token: u32) {
  let raised = tokens.place + token + 1u;
  var held = atomicLoad(&tokens.fault);
  while (held == 0u || held > raised) {
    let swapped = atomicCompareExchangeWeak(&tokens.fault, held, raised);
    if (swapped.exchanged) { return; }
    held = swapped.old_value;
  }
}";
    let sources = sources().into_iter().map(|(_, source)| source);
    let raising: Vec<_> = sources.filter(|source| source.contains("fault: atomic<u32>")).collect();
    assert_eq!(raising.len(), 4, "the norm, the activations of each family, and the choice");
    let of_a_batch = |source: &String| source.contains("fn raise_fault(token: u32)");
    let (batched, alone): (Vec<_>, Vec<_>) = raising.into_iter().partition(of_a_batch);
    assert_eq!((batched.len(), alone.len()), (2, 2), "the norm and the activations of a hybrid");
    for source in alone {
        let about = source.lines().next();
        assert_eq!(source.matches("atomicStore(").count(), 1, "{about:?}");
        assert!(source.contains(ALONE), "{about:?}");
    }
    for source in batched {
        let about = source.lines().next();
        assert_eq!(source.matches("atomicStore(").count(), 0, "{about:?}");
        assert_eq!(source.matches("atomicCompareExchangeWeak(").count(), 1, "{about:?}");
        assert!(source.contains(SMALLEST), "{about:?}");
    }
}
