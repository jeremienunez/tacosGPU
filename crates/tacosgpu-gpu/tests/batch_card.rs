//! A plan with a batch on a card: it answers as without one, and a buffer that has no room is
//! named with the batch that sizes it.
#[path = "support/batched.rs"]
#[allow(dead_code)]
mod batched;
#[path = "support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use batched::speaking;
use small_files::strict_card::Script;
use small_files::{choices, file, loaded, offer, opened, script, with, HYBRIDS};
use tacosgpu_core::{GenerationStep, GreedyRequest};
use tacosgpu_gpu::{Answer, Choices, Part, Plan, Setting, Trouble};

/// A context that holds the prompt and the answer of these tests.
const CONTEXT: u64 = 32;
/// The batch of these tests: the tokens of a submission in the choices of the small files.
const BATCH: u64 = 4;
/// The tokens of the prompt, more than two submissions, and those of the answer.
const PROMPT: u32 = 11;
const ANSWER: usize = 9;

#[test]
fn a_plan_with_a_batch_answers_as_without_one() {
    for name in HYBRIDS {
        let bytes = file(name);
        with(name, &bytes, |gguf, model| {
            let answered = |batch| {
                let choices = Choices { batch, ..choices(model, CONTEXT) };
                let (file, speaks) = ((gguf, &bytes[..]), speaking(offer()));
                let (card, _) = loaded(file, model, &choices, &speaks, script(model));
                let mut card = card.expect("a model on its card");
                let tokens = model.vocabulary() as u32;
                let prompt: Vec<u32> = (0..PROMPT).map(|at| 3 * at % tokens).collect();
                let request = GreedyRequest { prompt: &prompt, stops: &[], limit: ANSWER };
                let mut answer = Answer::new(&mut card, &request, &|| false).expect("an answer");
                let mut said = Vec::new();
                while let GenerationStep::Token(token) = answer.step().expect("a step") {
                    said.push(token);
                }
                said
            };
            let (one, many) = (answered(None), answered(Some(BATCH)));
            assert_eq!(one.len(), ANSWER, "{name}");
            assert_eq!(one, many, "{name}");
        });
    }
}

#[test]
fn a_buffer_of_a_batch_without_room_is_named_with_the_batch() {
    for name in HYBRIDS {
        let bytes = file(name);
        with(name, &bytes, |gguf, model| {
            let choices = Choices { batch: Some(BATCH), ..choices(model, CONTEXT) };
            let offer = speaking(offer());
            let plan = Plan::new(model, &choices, &offer).expect("a plan");
            let (mut before, mut sent) = (0, Vec::new());
            for (at, buffer) in plan.buffers().iter().enumerate() {
                // Room for every buffer before this one, and one byte short of this one.
                let room = Some(before + buffer.bytes - 1);
                let script = Script { room, ..script(model) };
                let (refused, _) = opened(gguf, model, &choices, &offer, script);
                let Err(Trouble::Memory { bytes: missed, setting, .. }) = refused else {
                    panic!("{name}: no room for buffer {at}")
                };
                let named = match buffer.part {
                    Part::Working | Part::Batch => Some(Setting::BATCH),
                    Part::Sent | Part::Readers => Some(Setting::STEPS),
                    Part::Text | Part::Angles => Some(Setting::CONTEXT),
                    Part::Weights | Part::Memories => None,
                };
                assert_eq!((missed, setting), (buffer.bytes, named), "{name}: {}", buffer.name);
                if buffer.part == Part::Batch {
                    sent.push(buffer.name.clone());
                }
                before += buffer.bytes;
            }
            assert_eq!(sent, ["batch"], "{name}");
        });
    }
}
