//! The lengths that a shader writes for itself and that its object counts with, side by side. With
//! another value the card would leave values out and say nothing.
use super::batch::BatchProduct;
use super::binary::{activations::TOGETHER as FOUR, Goal};
use super::*;

/// The bits of a level, where the tables are ternary: one row of a packed block for each.
const BITS: u64 = 8;
/// The rows of a packed block, where the tables are binary: two shaders meet there.
const PLANES: u64 = 10;

#[test]
fn a_shader_counts_the_lengths_of_its_object() {
    // A packed block holds the rows of its bits, then one of scales: its signs are the last bit.
    let packed = Pack::words(Table::BLOCK) / 4;
    assert_eq!(packed, BITS + 1);
    assert!(4 * PLANES <= binary::Pack::words(Table::BLOCK), "a plan keeps the rows of a block");
    // The bytes of a batch take the words of the planes: four groups of eight words and a scale.
    let (groups, bytes) = (Table::BLOCK / Pack::GROUP, Pack::GROUP / WORD);
    assert_eq!(groups * (bytes + 1), Pack::words(Table::BLOCK));
    let shared = [
        (shader!("activations"), "PLANES", BITS),
        (shader!("activations"), "SHARED", Pack::GROUP),
        (shader!("activations"), "GROUPS", groups),
        (shader!("activations"), "WORDS", bytes),
        (shader!("product"), "BLOCK", Table::BLOCK),
        (shader!("product"), "MAGNITUDES", BITS - 1),
        (shader!("product"), "PACKED", packed),
        (shader!("product"), "TOGETHER", Product::SHARING),
        (shader!("batch/product"), "BLOCK", Table::BLOCK),
        (shader!("batch/product"), "BYTES", packed - 1),
        (shader!("batch/product"), "PACKED", packed),
        (shader!("batch/product"), "TOGETHER", Product::SHARING),
        (shader!("batch/product"), "TOKENS", BatchProduct::TOKENS),
        (shader!("embedding"), "BEFORE", Words::TOKENS),
        (shader!("choice"), "TOGETHER", choice::TOGETHER),
        (shader!("binary/activations"), "TOGETHER", FOUR),
        (shader!("binary/activations"), "PACKED", PLANES),
        (shader!("binary/product"), "PACKED", PLANES),
        (shader!("binary/product"), "ADDED", Goal::Added as u64),
        (shader!("binary/product"), "GATED", Goal::Gated as u64),
        (shader!("binary/embedding"), "BEFORE", Words::TOKENS),
        (shader!("striped/positions"), "STRIPE", striped::STRIPE),
        (shader!("striped/attention"), "STRIPE", striped::STRIPE),
        (shader!("positions"), "PAGE", paged::PAGE),
        (shader!("positions"), "FIRST", paged::FIRST),
        (shader!("paged/closed"), "LANES", paged::LANES),
        (shader!("paged/closed"), "PAGE", paged::PAGE),
        (shader!("paged/closed"), "FIRST", paged::FIRST),
        (shader!("paged/closed"), "WORD_BITS", paged::WORD_BITS),
        (shader!("paged/closed"), "PLAN", paged::PLAN),
        (shader!("paged/closed"), "SHARED", paged::SHARED),
        (shader!("paged/open"), "LANES", paged::LANES),
        (shader!("paged/open"), "PAGE", paged::PAGE),
        (shader!("paged/open"), "FIRST", paged::FIRST),
        (shader!("paged/close"), "LANES", paged::LANES),
        (shader!("paged/close"), "PAGE", paged::PAGE),
        (shader!("paged/close"), "WORD_BITS", paged::WORD_BITS),
        (shader!("paged/close"), "HELD", paged::HELD),
    ];
    for (shader, name, length) in shared {
        let line = format!("const {name} = {length}u;");
        assert!(shader.text.contains(&line), "{}: {line}", shader.file);
    }
}
