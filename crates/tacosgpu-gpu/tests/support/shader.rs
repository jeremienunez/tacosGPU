//! What each entry of a shader uses, read in its text: the constants that it leaves open, its
//! bindings and how it uses them, its lanes and the memory that they share.
//!
//! This is no compiler. The kernels keep to a plain form, one declaration after the other, and
//! a declaration that this reader does not know stops the test that reads it.
use std::collections::{BTreeMap, BTreeSet};

/// One declaration of a file: its text without comments, and the names that it holds.
struct Declaration {
    text: String,
    kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Override,
    Constant,
    Storage,
    Shared,
    Function,
    Structure,
}

/// What one entry uses, in its own text and in the functions that it calls.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Entry {
    /// Its open constants: for each name, its type and whether the file gives it a value.
    pub constants: BTreeMap<String, (String, bool)>,
    /// Its bindings: for each number, whether the shader may write there.
    pub bindings: BTreeMap<u32, bool>,
    /// The lanes of one group: a number, or the name of a constant.
    pub lanes: String,
    /// The arrays that the lanes of one group share: the type of a value, then how many.
    pub shared: Vec<(String, String)>,
    /// The fixed constants of the file, by name.
    pub fixed: BTreeMap<String, String>,
}

/// The words of a text, each with the character that follows it.
fn words(text: &str) -> Vec<(&str, Option<char>)> {
    let inside = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(inside) {
        rest = &rest[start..];
        let end = rest.find(|letter| !inside(letter)).unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        found.push((word, after.trim_start().chars().next()));
        rest = after;
    }
    found
}

/// The declarations of a file by name, in their order.
fn declarations(source: &str) -> BTreeMap<String, Declaration> {
    let plain: String = source
        .lines()
        .map(|line| line.split("//").next().unwrap_or("").to_owned() + "\n")
        .collect();
    let (mut found, mut text, mut depth) = (BTreeMap::new(), String::new(), 0);
    for letter in plain.chars() {
        text.push(letter);
        depth += i32::from(letter == '{') - i32::from(letter == '}');
        if depth > 0 || !matches!(letter, ';' | '}') {
            continue;
        }
        let whole = std::mem::take(&mut text);
        let whole = whole.trim();
        // A structure may end with a semicolon of its own.
        if whole == ";" {
            continue;
        }
        let (name, kind) = named(whole);
        let known = found.insert(name.clone(), Declaration { text: whole.to_owned(), kind });
        assert!(known.is_none(), "{name} is declared twice");
    }
    assert!(text.trim().is_empty() && depth == 0, "a declaration does not end: {text}");
    found
}

/// The name of a declaration, and what it declares.
fn named(text: &str) -> (String, Kind) {
    let all = words(text);
    for (at, (word, _)) in all.iter().enumerate() {
        let next = |skipped: usize| all[at + skipped].0.to_owned();
        match *word {
            "override" => return (next(1), Kind::Override),
            "const" => return (next(1), Kind::Constant),
            "fn" => return (next(1), Kind::Function),
            "struct" => return (next(1), Kind::Structure),
            "var" if all[at + 1].0 == "workgroup" => return (next(2), Kind::Shared),
            "var" if all[at + 1].0 == "storage" => return (next(3), Kind::Storage),
            _ => {}
        }
    }
    panic!("an unknown declaration: {text}")
}

/// The text between `before` and `after` in `text`.
pub fn between<'a>(text: &'a str, before: &str, after: char) -> Option<&'a str> {
    let rest = &text[text.find(before)? + before.len()..];
    Some(rest[..rest.find(after)?].trim())
}

/// A whole number as a shader computes it: sums, products and quotients of numbers, of what `open`
/// knows by its text, and of parentheses. It has 32 bits: a product that is longer loses the rest.
pub fn whole(text: &str, open: &impl Fn(&str) -> Option<u32>) -> u32 {
    let text = text.trim();
    if let Some(known) = text.trim_end_matches('u').parse().ok().or_else(|| open(text)) {
        return known;
    }
    // The last sign outside the parentheses, a sum before a product: both sides come first.
    let last = |signs: &str| {
        let mut depth = 0;
        text.char_indices().rev().find(|&(_, letter)| {
            depth += i32::from(")]".contains(letter)) - i32::from("([".contains(letter));
            depth == 0 && signs.contains(letter)
        })
    };
    let Some((at, sign)) = last("+").or_else(|| last("*/")) else {
        let inside = text.strip_prefix('(').and_then(|text| text.strip_suffix(')'));
        return whole(inside.unwrap_or_else(|| panic!("the value of {text} is not known")), open);
    };
    let (left, right) = (whole(&text[..at], open), whole(&text[at + 1..], open));
    match sign {
        '+' => left.wrapping_add(right),
        '*' => left.wrapping_mul(right),
        _ => left / right,
    }
}

/// Every entry of a file, by name.
pub fn entries(source: &str) -> BTreeMap<String, Entry> {
    let all = declarations(source);
    let starts = all.iter().filter(|(_, one)| one.text.contains("@compute"));
    starts.map(|(name, one)| (name.clone(), entry(&all, name, one))).collect()
}

fn entry(all: &BTreeMap<String, Declaration>, name: &str, own: &Declaration) -> Entry {
    let lanes = between(&own.text, "@workgroup_size(", ')').expect("an entry says its lanes");
    let mut entry = Entry { lanes: lanes.to_owned(), ..Entry::default() };
    let (mut seen, mut waiting) = (BTreeSet::from([name]), vec![own]);
    while let Some(one) = waiting.pop() {
        for (word, after) in words(&one.text) {
            let Some((word, used)) = all.get_key_value(word) else { continue };
            // A variable may have the name of a function: only a call reaches the function.
            if used.kind == Kind::Function && after != Some('(') || !seen.insert(word) {
                continue;
            }
            waiting.push(used);
            let text = used.text.as_str();
            match used.kind {
                Kind::Override => {
                    let sort = words(text)[2].0.to_owned();
                    entry.constants.insert(word.clone(), (sort, text.contains('=')));
                }
                Kind::Constant => {
                    let value = between(text, "=", ';').expect("a constant has a value");
                    entry.fixed.insert(word.clone(), value.to_owned());
                }
                Kind::Storage => {
                    let number = between(text, "@binding(", ')').expect("a binding has a number");
                    let written = text.contains("read_write");
                    assert!(written || text.contains("read>"), "{word} does not say its access");
                    let known = entry.bindings.insert(number.parse().unwrap(), written);
                    assert!(known.is_none(), "two variables at binding {number}");
                }
                Kind::Shared => {
                    let array = between(text, "array<", '>').expect("lanes share arrays");
                    let (sort, count) = array.split_once(',').expect("an array has a length");
                    entry.shared.push((sort.trim().to_owned(), count.trim().to_owned()));
                }
                Kind::Function | Kind::Structure => {}
            }
        }
    }
    entry
}

impl Entry {
    /// A count of the shader: a number, a fixed constant, or an open one that `open` gives.
    pub fn count(&self, text: &str, open: &impl Fn(&str) -> Option<u64>) -> u64 {
        let plain = self.fixed.get(text).map_or(text, String::as_str).trim_end_matches('u');
        let found = plain.parse().ok().or_else(|| open(text));
        found.unwrap_or_else(|| panic!("the length {text} is not known"))
    }

    /// The bytes that the lanes of one group share.
    pub fn memory(&self, open: &impl Fn(&str) -> Option<u64>) -> u64 {
        let bytes = |sort: &str| match sort {
            "f32" | "u32" => 4,
            "vec2f" | "vec2u" => 8,
            "vec4f" | "vec4u" => 16,
            other => panic!("the size of {other} is not known"),
        };
        self.shared.iter().map(|(sort, count)| bytes(sort) * self.count(count, open)).sum()
    }
}
