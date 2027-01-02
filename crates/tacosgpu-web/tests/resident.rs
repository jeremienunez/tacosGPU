//! What a card is asked for the 1.7B: the plan counted from its file, for the settings that a page
//! writes. The name of this file is older than the plan: ci/wasm-tests.sh runs it by that name.
#[path = "../../tacosgpu-gpu/tests/support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "../../tacosgpu-gpu/tests/support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "../../tacosgpu-gpu/tests/support/strict_card.rs"]
mod strict_card;

use pinned_models::{card, card_with, dense, with};
use plan_record::DENSE;
use strict_card::{Script, StrictAdapter};
use tacosgpu_core::{setting, Gguf, GgufLimits, Limits, ModelConfiguration};
use tacosgpu_gpu::{open, Choices, Dense, Limit, Model, Offer, Plan, Trouble};
use tacosgpu_web::settings::{Backend, Settings};
use tacosgpu_web::{Failure, Refusal};

/// The context that the first kernels held, and the bytes of their buffers.
const FIRST: u64 = 512;
const WHOLE: u64 = 360_846_312;
/// The table of the tokens, which one binding holds, and the groups that its product asks for.
const HEAD: u64 = 43_680_672;
const GROUPS: u64 = 512;
/// The bytes of one place in the keys and values of a block, and the places of a short piece.
const PLACE: u64 = 8192;
const SHORT: u64 = 8192;

/// The bytes that the card is asked for, or why it is asked for nothing.
fn asked(context: u64, budget: Option<u64>, offer: &Offer) -> Result<u64, Refusal> {
    let directory = dense::directory(dense::PINNED);
    let (bytes, limits) = (directory.bytes(), GgufLimits::default());
    let mut index = vec![0; directory.pairs.len() + directory.tensors.len()];
    let gguf = Gguf::parse_directory(&bytes, &limits, &mut index).expect("its directory");
    let model = Dense::new(&ModelConfiguration::read(&gguf).expect("its figures"));
    let choices = chosen(&model, context, budget)?;
    match Plan::new(&model, &choices, offer) {
        Ok(plan) => Ok(plan.whole().expect("its bytes")),
        Err(refused) => {
            // The card refuses for the same reason, and nothing was created on it.
            let adapter = StrictAdapter::new(offer.clone(), Script::default());
            let seen = adapter.seen.clone();
            let trouble = open(&model, &choices, &gguf, adapter).err().expect("the same refusal");
            assert_eq!(trouble, Trouble::Plan(refused));
            assert!(seen.borrow().waits.is_empty() && seen.borrow().buffers.is_empty());
            Err(trouble.into())
        }
    }
}

/// The settings as a page writes them, under what the file declares.
fn chosen(model: &Dense, context: u64, budget: Option<u64>) -> Result<Choices, Refusal> {
    let budget = budget.map_or(String::new(), |bytes| format!("gpu-budget-bytes={bytes}\n"));
    let lines = format!(
        "context={context}\nactivation=int8\nactivation-group=32\nkv-format=f32\nkv-home=card\n\
         placement=card\nsteps=8\nlanes=16\n{budget}"
    );
    let file = Limits { context: model.context(), ..Limits::unknown() };
    let settled = Settings::read(lines.as_bytes(), Backend::Card)?.settle("1.7b.gguf", file)?;
    settled.choices(model.blocks())
}

#[test]
fn bdd_w08_resident_bonsai() {
    // One copy of its 197 tables, with everything that its first 512 places need.
    assert_eq!(asked(FIRST, Some(WHOLE), &card()), Ok(WHOLE));
    let refused = asked(FIRST, Some(WHOLE - 1), &card()).unwrap_err();
    assert_eq!(
        (refused.code, refused.setting),
        (Failure::InsufficientMemory, Some("gpu-budget-bytes"))
    );
    // A card that cannot bind the table of the tokens, or that runs too few groups, is refused.
    for (limit, least) in [(Limit::BindingSize, HEAD), (Limit::GroupsOnAxis, GROUPS)] {
        assert_eq!(asked(FIRST, None, &card_with(&[(limit, Some(least))])), Ok(WHOLE));
        let refused = asked(FIRST, None, &card_with(&[(limit, Some(least - 1))])).unwrap_err();
        assert_eq!(refused.code, Failure::DeviceLimits, "{refused}");
    }
}

#[test]
fn bdd_w96_webgpu_waits() {
    // A card that offers what the standard promises, and not one byte more, holds them all.
    let card = Offer::new(|limit| Some(limit.guaranteed()), &[]);
    let offered = setting("context").expect("the setting").offered;
    let longest = with(DENSE, |model| model.context());
    for context in [1, FIRST - 1, FIRST, FIRST + 1, longest].into_iter().chain(offered.to_vec()) {
        let bytes = asked(context, None, &card).unwrap_or_else(|why| panic!("{context}: {why}"));
        // Under a budget, the same card is asked for the same bytes, or for nothing: it is never
        // another context that is opened.
        assert_eq!(asked(context, Some(bytes), &card), Ok(bytes), "{context}");
        let refused = asked(context, Some(bytes - 1), &card).unwrap_err();
        assert_eq!(refused.setting, Some("gpu-budget-bytes"), "{context}");
    }
    // One that binds less at once holds them all too: the keys and values are cut into more
    // pieces, and the size of a piece bounds no context.
    let piece = Some(SHORT * PLACE);
    let small = card_with(&[(Limit::BufferSize, piece), (Limit::BindingSize, piece)]);
    for context in [SHORT, SHORT + 1, longest] {
        assert_eq!(asked(context, None, &small), asked(context, None, &card), "{context}");
    }
    // No card is asked for a context that the file does not declare.
    for context in [0, longest + 1] {
        let refused = asked(context, None, &card).unwrap_err();
        assert_eq!((refused.code, refused.setting), (Failure::InvalidContext, Some("context")));
    }
}
