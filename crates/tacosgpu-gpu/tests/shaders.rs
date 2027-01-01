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
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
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

/// A table of tokens may hold more values than 32 bits count, and a plan accepts it: its blocks
/// fit them. Found by its values, the row of token 524,288 would be that of token 0.
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
#[test]
fn a_token_far_in_its_table_finds_its_own_row() {
    const WIDTH: u32 = 8_192;
    const TOKEN: &str = "tokens[BEFORE + tokens[0]]";
    let source = sources().find(|source| source.contains(TOKEN)).expect("the shader of a token");
    let block = shader::between(&source, "let block =", ';').expect("the block of a value");
    let fixed = &shader::entries(&source)["embedding"].fixed;
    for token in [0, 1, 524_287, 524_288, 599_999] {
        for column in [0, 127, 128, WIDTH - 1] {
            let open = |name: &str| match name {
                "WIDTH" => Some(WIDTH),
                "column" => Some(column),
                TOKEN => Some(token),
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

/// Subgroups and short floats, which a card may lack: a shader that used one would turn it on.
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
#[test]
fn no_shader_turns_on_an_optional_function() {
    for source in sources() {
        assert!(!source.lines().any(|line| line.trim_start().starts_with("enable ")), "{source}");
    }
}
