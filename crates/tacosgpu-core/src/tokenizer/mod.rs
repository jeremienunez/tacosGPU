//! The tokenizer: from a text to the tokens of a model, and from a token
//! back to its bytes.
//!
//! A file stores its vocabulary as three lists: the text of each token, the
//! type of each token, and the merges in the order of their rank. They stay
//! in the file. What is kept to search them is a row of 32-bit numbers that
//! the caller lends, and a second row serves only while the lists are read.
//! A text gives the tokens that the reference runtime gives for it: the
//! keys, the rules, the refusals, the figures and the limits are in
//! docs/TOKENIZER.md.
//!
//! What each file of this folder holds:
//!
//! - `vocabulary`: `Tokenizer`, read once from the directory of a file, and
//!   the lengths of the two rows that it asks for.
//! - `keys`: the keys that are read, each with its type and its accepted
//!   value, and the refusal of a key that is not read.
//! - `refusal`: every reason for which a file gives no tokenizer, or a
//!   tokenizer no answer.
//! - `kinds`: the type of a token: ordinary, control marker, user-defined
//!   marker, or set aside.
//! - `alphabet`: the 256 characters with which a file writes the bytes of
//!   its ordinary tokens.
//! - `texts`: the texts of a list, left in the file, and the hash of a text.
//! - `text_index`: the table that finds a token by its text, while the
//!   vocabulary is read.
//! - `merges`: the merges, kept as numbers, and the table that finds the
//!   rank of a pair of tokens.
//! - `markers`: the tokens whose text is looked for in a text itself.
//!
//! Then the way from a text to its tokens, and back:
//!
//! - `encode`: the markers of a text, and between them the pieces.
//! - `split`: the pieces of a stretch of text, each a part of the text
//!   itself.
//! - `line_ends`: the tokens of a text that stands between line ends, cut as
//!   one with them and not copied.
//! - `classes`: whether a character is a letter, a number, white space or
//!   something else.
//! - `character_table`: the table in which a class is read, standard or tiny,
//!   written by `scripts/tokenizer_table.py` from the record of the reference
//!   runtime.
//! - `marks`: the combining marks, which the cut of a hybrid file reads with
//!   the letters, and their table, written by `scripts/reference_marks.py`.
//! - `piece`: the merges of one piece, in the working row of the caller.
//! - `queue`: the waiting merges of a piece, the lowest rank first.
//! - `decode`: the bytes that a token stands for.
mod alphabet;
mod character_table;
mod classes;
mod decode;
mod encode;
mod keys;
mod kinds;
mod line_ends;
mod markers;
mod marks;
mod merges;
mod piece;
mod queue;
mod refusal;
mod split;
mod text_index;
mod texts;
mod vocabulary;

pub use classes::{character_class, is_combining_mark, CharacterClass};
pub use encode::Markers;
pub use kinds::TokenKind;
pub use refusal::{MergeFault, TokenizerRefusal};
pub use split::{text_pieces, text_pieces_as, TextCut, TextPieces};
pub use vocabulary::{Tokenizer, TokenizerRows};
