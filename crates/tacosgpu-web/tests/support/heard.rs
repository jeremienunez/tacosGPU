//! A page that keeps what it hears of an answer, and that may want no more of it.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use tacosgpu_core::{ReplyPart, ReplyPiece};
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::{Asked, Listener};
use tacosgpu_web::{Failure, Rows, Stop};

pub struct Heard {
    /// The tokens of each prompt that was taken.
    pub prompts: RefCell<Vec<usize>>,
    /// The tokens given, and the text of the answer with what was left of it at the end; what
    /// came as thinking; then the text that each fragment brought, whatever it belongs to.
    pub ids: RefCell<Vec<u32>>,
    pub text: RefCell<String>,
    pub thinking: RefCell<String>,
    pub pieces: RefCell<Vec<String>>,
    /// How many times a text was ended.
    pub ends: Cell<usize>,
    /// The tokens after which it wants no more.
    most: usize,
}

impl Heard {
    pub fn all() -> Self {
        Self::until(usize::MAX)
    }

    pub fn until(most: usize) -> Self {
        let (prompts, ids, text, thinking, pieces) = Default::default();
        Self { prompts, ids, text, thinking, pieces, ends: Cell::new(0), most }
    }
}

impl Listener for Heard {
    fn prefill(&self, tokens: usize) {
        self.prompts.borrow_mut().push(tokens);
    }

    fn fragment(&self, token: Option<u32>, ReplyPiece { part, text }: ReplyPiece<'_>) {
        self.ids.borrow_mut().extend(token);
        let whole = match part {
            ReplyPart::Thinking => &self.thinking,
            ReplyPart::Answer => &self.text,
        };
        whole.borrow_mut().push_str(text);
        self.pieces.borrow_mut().push(text.to_owned());
        self.ends.set(self.ends.get() + usize::from(token.is_none()));
    }

    fn cancelled(&self) -> bool {
        self.ids.borrow().len() >= self.most
    }
}

/// What a request gave: why it stopped, its tokens and its text.
pub type Gave = (Result<Stop, Failure>, Vec<u32>, String);

/// Ask for the answer to these bytes, in the rows of a context.
pub fn answer(rows: &mut Rows, (input, bytes): (Input, &[u8]), quota: usize) -> Gave {
    let heard = Heard::all();
    let asked = Asked { input, bytes, quota: Some(quota as u64) };
    let stop = rows.answer(&asked, &heard).map_err(|refusal| refusal.code);
    (stop, heard.ids.take(), heard.text.take())
}
