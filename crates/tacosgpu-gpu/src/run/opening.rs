//! A plan opened on a card: its kernels, then every buffer that it counts.
use super::angles::Angles;
use super::coming::Coming;
use super::steady::Steady;
use super::taken::Taken;
use super::{bytes_of, Adapter, Kernels, Loading, Memory, OnCard, Source, Trouble};
use crate::plan::{Choices, Computed, Made, Model, Plan, PlanRefusal, Setting};
use tacosgpu_core::HadamardMix;

/// Open `model` on the card of `adapter`, for these choices: its plan, its kernels, then every
/// buffer, those of the whole context included. What the engine computes is written there; the
/// file brings the rest, and `source` says where it holds each tensor.
///
/// A file that the plan does not fit is refused before the card is opened. On a later refusal
/// the card is dropped, and gives back what it took.
pub fn open<A: Adapter>(
    model: &dyn Model,
    choices: &Choices,
    source: &dyn Source,
    adapter: A,
) -> Result<Loading<A::Card>, Trouble> {
    let plan = Plan::new(model, choices, &adapter.offer())?;
    if plan.work().blocks.is_empty() {
        return Err(PlanRefusal::value(Setting::PLACEMENT, "blocks on the card").into());
    }
    // Before the card: one without room would hide what is wrong with the file.
    let coming = Coming::all(&plan, source)?;
    let mut card = Steady::new(adapter.open(plan.limits(), plan.features())?);
    card.compile(plan.pipelines())?;
    let taken = Taken::new(&mut card, &plan)?;
    for made in &plan.fills().made {
        let values = computed(model, made);
        let values = bytes_of(values.iter().map(|value| value.to_bits()));
        card.write(taken.buffer(made.buffer), 0, &values);
    }
    let angles = Angles::new(&plan, &taken, model.turns());
    if let Some(angles) = &angles {
        angles.keep(&mut card)?;
    }
    Ok(Loading::new(OnCard::new(card, (plan, model.vocabulary()), taken, angles), coming))
}

/// The values of a row that the engine computes.
fn computed(model: &dyn Model, made: &Made) -> Vec<f32> {
    match made.of {
        Computed::Model => model.made(made.values),
        Computed::Mix { head } => {
            let mix = HadamardMix::new(head as usize).expect("a head that the plan accepted");
            mix.signs().cycle().take(made.values as usize).collect()
        }
    }
}
