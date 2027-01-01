//! The shaders of the hybrid models, read as texts, against what the plan says of them.
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "support/shader.rs"]
mod shader;

use plan_record::{lines, HYBRIDS};
use shader::Entry;
use std::collections::BTreeMap;
use std::path::Path;

/// Every shader of the crate.
fn sources() -> impl Iterator<Item = String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("kernels");
    let files = std::fs::read_dir(folder).expect("the folder of the shaders");
    files.map(|file| std::fs::read_to_string(file.unwrap().path()).expect("a shader"))
}

/// Every entry of every shader of the crate, by its name.
fn entries() -> BTreeMap<String, Entry> {
    let mut found = BTreeMap::new();
    for source in sources() {
        for (name, entry) in shader::entries(&source) {
            assert!(found.insert(name.clone(), entry).is_none(), "two entries are named {name}");
        }
    }
    found
}

/// The Python reference and the shaders were written apart: what the record says of a kernel
/// is what its entry uses, no more and no less.
#[test]
fn the_record_describes_each_shader() {
    let (entries, mut called) = (entries(), BTreeMap::new());
    for model in HYBRIDS {
        for kernel in lines("kernel", model) {
            let name = kernel.plain[0];
            let key = name.split(':').next().unwrap();
            let entry = entries.get(key).unwrap_or_else(|| panic!("no shader for {name}"));
            let open = |name: &str| kernel.named.get(name).and_then(|value| value.parse().ok());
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
    }
    assert_eq!(called.len(), entries.len(), "a shader that no model calls");
}

/// Subgroups and short floats, which a card may lack: a shader that used one would turn it on.
#[test]
fn no_shader_turns_on_an_optional_function() {
    for source in sources() {
        assert!(!source.lines().any(|line| line.trim_start().starts_with("enable ")), "{source}");
    }
}
