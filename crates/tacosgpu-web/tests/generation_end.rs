//! Where a generation of the web module stops (W112), on a small model written in memory: the
//! quota asked, the end of the text, or the end of the context. A quota larger than the room is
//! no fault, and the stop says which end came first.
#[path = "support/small.rs"]
mod small;

use small::{continued, Small};
use tacosgpu_web::{Failure, Stop};

const CONTEXT: usize = 24;
/// A text of one token, and the first tokens that the small model answers to it.
const PROMPT: &str = "a";
const ANSWER: [u32; 4] = [63, 322, 63, 574];

#[test]
fn a_quota_past_the_room_goes_to_the_end_of_the_context() {
    let model = Small::new().admitted().unwrap();
    let mut rows = model.rows(CONTEXT, None).unwrap();
    // The whole room as the quota: every place of the context holds a token.
    let room = CONTEXT - PROMPT.len();
    let (stop, ids, text) = continued(&model, &mut rows, PROMPT, room);
    assert_eq!((stop, ids.len()), (Ok(Stop::Limit), room));
    assert!(ids.starts_with(&ANSWER));
    // One more, the context itself, or any count: the same tokens, and the context ends them.
    for quota in [room + 1, CONTEXT, CONTEXT + 1, 1000 * CONTEXT, usize::MAX] {
        let given = (Ok(Stop::Context), ids.clone(), text.clone());
        assert_eq!(continued(&model, &mut rows, PROMPT, quota), given, "{quota}");
    }
    // A smaller quota still ends the generation, and says so.
    for quota in [1, 2, room - 1] {
        let (stop, fewer, _) = continued(&model, &mut rows, PROMPT, quota);
        assert_eq!((stop, &fewer[..]), (Ok(Stop::Limit), &ids[..quota]), "{quota}");
    }
    // The worker of the page reads each end by its number.
    assert_eq!([Stop::Limit, Stop::Eos, Stop::Context].map(|stop| stop as u32), [0, 1, 8]);
}

#[test]
fn the_end_of_the_text_comes_before_the_end_of_the_context() {
    // The fourth token of the answer ends this text.
    let (before, end) = (&ANSWER[..3], ANSWER[3]);
    let model = Small::new().ending(end).admitted().unwrap();
    let exact = PROMPT.len() + before.len();
    // With room left, then when the cache is full: the model still chooses, and it chose the end.
    for context in [CONTEXT, exact + 1, exact] {
        let mut rows = model.rows(context, None).unwrap();
        for quota in [before.len() + 1, context, usize::MAX] {
            let (stop, ids, _) = continued(&model, &mut rows, PROMPT, quota);
            assert_eq!((stop, &ids[..]), (Ok(Stop::Eos), before), "{context} {quota}");
        }
        // A quota that is reached wins: the model is not asked again.
        let (stop, ids, _) = continued(&model, &mut rows, PROMPT, before.len());
        assert_eq!((stop, &ids[..]), (Ok(Stop::Limit), before), "{context}");
    }
    // One place less, and the context ends first.
    let mut rows = model.rows(exact - 1, None).unwrap();
    let (stop, ids, _) = continued(&model, &mut rows, PROMPT, usize::MAX);
    assert_eq!((stop, &ids[..]), (Ok(Stop::Context), &before[..2]));
}

#[test]
fn only_a_prompt_longer_than_the_context_is_refused() {
    let model = Small::new().admitted().unwrap();
    let mut rows = model.rows(CONTEXT, None).unwrap();
    let refused = (Err(Failure::InvalidPrompt), vec![], String::new());
    // A prompt that fills the context is read, and nothing can follow it.
    for quota in [1, CONTEXT, usize::MAX] {
        let full = continued(&model, &mut rows, &PROMPT.repeat(CONTEXT), quota);
        assert_eq!(full, (Ok(Stop::Context), vec![], String::new()), "{quota}");
        let over = continued(&model, &mut rows, &PROMPT.repeat(CONTEXT + 1), quota);
        assert_eq!(over, refused, "{quota}");
    }
    // Nothing asked, or nothing to read, is still a fault.
    assert_eq!(continued(&model, &mut rows, PROMPT, 0), refused);
    assert_eq!(continued(&model, &mut rows, "", 1), refused);
}
