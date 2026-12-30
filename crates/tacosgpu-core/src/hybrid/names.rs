//! The list of the rotated tables, held against the tensors of the file.
use super::rotation::{INVERSE, NAMES};
use super::tensor_table::LOOKUP;
use crate::{Gguf, GgufArray, GgufTensor, GgufTensorType, GgufType, GgufValue, ModelRefusal};

/// How many tables the file rotates, the table of tokens apart.
///
/// The table of tokens is the only table whose rows are unfolded, and the
/// list says so. Every other ternary table is named once among the rotated
/// tables, and the list names nothing else. A name is compared with those
/// before it: the list is no longer than the directory, which bounds the work.
pub(super) fn check(gguf: &Gguf<'_, '_>) -> Result<usize, ModelRefusal> {
    let inverse = list(gguf, INVERSE)?;
    if inverse.len() != 1 || inverse.strings().next() != Some(LOOKUP) {
        return Err(ModelRefusal::InvalidKey(INVERSE));
    }
    let names = list(gguf, NAMES)?;
    if names.is_empty() {
        return Err(ModelRefusal::InvalidKey(NAMES));
    }
    for (name, found) in names.strings().enumerate() {
        let ternary = gguf.tensor(found).is_some_and(|tensor| rotated(&tensor));
        if !ternary || names.strings().take(name).any(|earlier| earlier == found) {
            return Err(ModelRefusal::RotatedName { name });
        }
    }
    if gguf.tensors().filter(rotated).count() == names.len() {
        return Ok(names.len());
    }
    // Every name is one of a rotated table and none is there twice: a table
    // is left out.
    let named = |tensor: &GgufTensor<'_>| names.strings().any(|name| name == tensor.name());
    match gguf.tensors().position(|tensor| rotated(&tensor) && !named(&tensor)) {
        Some(tensor) => Err(ModelRefusal::NotRotated { tensor }),
        None => Err(ModelRefusal::InvalidKey(NAMES)),
    }
}

/// A ternary table whose input is rotated: any but the table of tokens.
fn rotated(tensor: &GgufTensor<'_>) -> bool {
    tensor.kind() == GgufTensorType::Ptq1 && tensor.name() != LOOKUP
}

fn list<'a>(gguf: &Gguf<'a, '_>, key: &'static str) -> Result<GgufArray<'a>, ModelRefusal> {
    match gguf.metadata(key) {
        None => Err(ModelRefusal::MissingKey(key)),
        Some(GgufValue::Array(list)) if list.element_type() == GgufType::String => Ok(list),
        Some(_) => Err(ModelRefusal::InvalidKey(key)),
    }
}
