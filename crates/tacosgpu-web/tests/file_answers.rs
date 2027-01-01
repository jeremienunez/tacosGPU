//! What the web module takes from its file, on a small model written in memory: the room of its
//! readers (N12) and the context that the file declares (W113). The pinned file weighs too much
//! for a test that always runs: tests/context.rs holds it when it is asked for.
#[path = "support/small.rs"]
mod small;

use small::{continued, Small};
use tacosgpu_core::sha256;
use tacosgpu_web::{Bonsai, Failure, Stop};

/// The places of a directory and the bytes of a token that the module could read before it
/// counted them in the file.
const FORMER: usize = 512;
/// A context of these tests, and a text of one token.
const CONTEXT: usize = 24;
const PROMPT: &str = "a";
/// What the small model answers to that text, and the text that it makes: a token over 255 is
/// written in digits.
const ANSWER: [u32; 4] = [63, 322, 63, 574];
const WRITTEN: &str = "?322?574";

#[test]
fn bdd_n12_capacities_counted_in_file() {
    let asked = |model: Small| {
        let model = model.admitted()?;
        let mut rows = model.rows(CONTEXT, None)?;
        let (stop, ids, text) = continued(&model, &mut rows, PROMPT, ANSWER.len());
        stop.map(|stop| (stop, ids, text))
    };
    assert_eq!(asked(Small::new()), Ok((Stop::Limit, ANSWER.to_vec(), WRITTEN.to_owned())));
    // Étant donné un fichier dont le répertoire et le plus long token dépassent les capacités
    // écrites avant
    let mut unread = vec![
        (FORMER, FORMER),
        (FORMER + 1, 3),
        (0, FORMER + 1),
        (FORMER + 1, FORMER + 1),
        (2 * FORMER, 4 * FORMER),
    ];
    unread.retain(|&(places, letters)| {
        let long = "x".repeat(letters);
        let model = Small::new().crowded(places).writing(ANSWER[1], long.clone());
        assert!(model.places() >= places);
        // Quand je l'ouvre dans le module web
        // Alors il est lu et son texte est rendu
        let text = WRITTEN.replace(&ANSWER[1].to_string(), &long);
        asked(model) != Ok((Stop::Limit, ANSWER.to_vec(), text))
    });
    assert_eq!(unread, [], "places and letters of the files that are not read");
}

#[test]
fn a_file_is_admitted_by_its_digest_and_by_no_other() {
    let bytes = Small::new().bytes();
    let mut digest = sha256(&bytes);
    assert!(Bonsai::admitted(bytes.clone(), &digest).is_ok());
    digest[31] ^= 1;
    assert_eq!(Bonsai::admitted(bytes, &digest).err(), Some(Failure::InvalidModel));
}

#[test]
fn the_room_of_the_longest_token_is_counted_with_the_context() {
    // What a file asks for is known before anything is taken: one byte short refuses it.
    let bytes = |letters: usize| {
        let model = Small::new().writing(ANSWER[1], "x".repeat(letters)).admitted().unwrap();
        let bytes = model.context_bytes(CONTEXT).unwrap();
        assert_eq!(model.rows(CONTEXT, Some(bytes)).unwrap().context(), CONTEXT);
        let short = model.rows(CONTEXT, Some(bytes - 1));
        assert_eq!(short.err(), Some(Failure::InsufficientMemory));
        bytes
    };
    // A letter more takes its byte, and the three of a character that replaces it in the text.
    assert_eq!(bytes(FORMER + 1) - bytes(FORMER), 4);
    assert_eq!(bytes(4 * FORMER) - bytes(FORMER), 4 * 3 * FORMER);
}

#[test]
fn the_length_that_the_file_declares_is_the_longest_context() {
    for declared in [CONTEXT, 3 * CONTEXT] {
        let model = Small::new().declaring(declared as u32).admitted().unwrap();
        assert_eq!(model.declared_context(), Ok(declared));
        // Held, the whole length is taken. Not held, it is refused and no smaller one is taken.
        let bytes = model.context_bytes(declared).unwrap();
        assert_eq!(model.rows(declared, Some(bytes)).unwrap().context(), declared);
        let short = model.rows(declared, Some(bytes - 1));
        assert_eq!(short.err(), Some(Failure::InsufficientMemory));
        assert_eq!(model.rows(declared + 1, None).err(), Some(Failure::InvalidContext));
    }
}
