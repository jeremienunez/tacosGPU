//! What a plan does with kernels that no file asks of it yet. Those of real files are tried in
//! `tests/`, from outside the crate.
use super::*;
use crate::kernel::{Binding, Constant, Entry, Gate, Held, Kernel, Row, Shader, Steps};
use tacosgpu_core::{Activation, KvStorage};

/// A model of one block, which runs the kernels that a test gives it.
struct OneBlock<F>(F);

impl<F: Fn(&mut Draft) -> Steps> Model for OneBlock<F> {
    fn context(&self) -> u64 {
        1
    }

    fn blocks(&self) -> usize {
        1
    }

    fn lay(&self, _: &Choices, draft: &mut Draft) -> Result<(), PlanRefusal> {
        let steps = (self.0)(draft);
        draft.block(&steps)
    }

    fn vocabulary(&self) -> u64 {
        1
    }

    fn turns(&self) -> Box<dyn Turns> {
        unreachable!("no text goes through this model")
    }
}

/// The plan of this block, on a card that has room for all.
fn plan(steps: impl Fn(&mut Draft) -> Steps) -> Result<Plan, PlanRefusal> {
    let model = OneBlock(steps);
    let choices = Choices {
        context: model.context(),
        steps: 1,
        batch: None,
        activation: Activation::Float,
        kv_format: KvStorage::F32,
        kv_home: Home::Card,
        homes: vec![Home::Card],
        budget: None,
        lanes: 1,
        separate: false,
        timed: false,
    };
    Plan::new(&model, &choices, &Offer::new(|_| Some(u64::MAX), &[]))
}

/// Two kernels of one entry whose constants differ are two kernels for a card. Each has a name
/// of its own, and a call runs the one of its size.
#[test]
fn two_kernels_of_one_entry_bear_two_names() {
    const WIDTHS: [u64; 5] = [512, 256, 512, 384, 256];
    const KERNELS: [(&str, u64); 3] = [("gate", 512), ("gate:2", 256), ("gate:3", 384)];
    let plan = plan(|draft| {
        let mut row = |name, width| draft.shared(Part::Working, name, &[width]).expect("a row");
        WIDTHS.map(|width| Gate { gates: row("gates", width), up: row("up", width) }.into()).into()
    });
    let plan = plan.unwrap_or_else(|refusal| panic!("{refusal}"));
    let kernels = plan.pipelines().iter().map(|one| (one.name.as_str(), one.constants.clone()));
    let wanted = KERNELS.map(|(name, width)| (name, vec![("VALUES", Constant::Count(width))]));
    assert_eq!(kernels.collect::<Vec<_>>(), wanted);
    let run = plan.work().calls().map(|call| call.pipeline);
    assert_eq!(run.collect::<Vec<_>>(), [0, 1, 0, 2, 1]);
}

/// A kernel without a constant, with the lanes that a test gives it.
struct Lanes(u64);

impl Kernel for Lanes {
    fn entry(&self) -> Entry {
        Shader { file: "gate", text: "" }.entry("gate")
    }

    fn lanes(&self) -> u64 {
        self.0
    }

    fn bindings(&self) -> Vec<Binding> {
        Vec::new()
    }
}

/// The constants alone do not make a kernel: a card compiles its lanes and its bindings too.
#[test]
fn two_kernels_of_the_same_constants_are_told_apart() {
    let plan = plan(|_| [4, 8, 4].map(|lanes| Lanes(lanes).into()).into());
    let plan = plan.unwrap_or_else(|refusal| panic!("{refusal}"));
    let kernels = plan.pipelines().iter().map(|one| (one.name.as_str(), one.lanes));
    assert_eq!(kernels.collect::<Vec<_>>(), [("gate", 4), ("gate:2", 8)]);
    let run = plan.work().calls().map(|call| call.pipeline);
    assert_eq!(run.collect::<Vec<_>>(), [0, 1, 0]);
}

/// A shader counts on 32 bits: a kernel whose row is longer is refused by its name.
#[test]
fn a_count_past_the_bits_of_a_shader_is_refused_by_its_kernel() {
    const PAST: u64 = 1 << 32;
    let row = |buffer| Row::new(Held::Buffer(buffer), PAST);
    let refused = plan(|_| vec![Gate { gates: row(0), up: row(1) }.into()]);
    let wanted = PlanRefusal::SizeOverflow { by: "gate".to_owned(), setting: None };
    assert_eq!(refused, Err(wanted));
}

/// A plan counts the rows that the engine computes, and computes none: a file may declare one of
/// gigabytes, and its refusal costs nothing. This model has no row to give.
#[test]
fn a_plan_computes_no_row() {
    const VALUES: u64 = 1 << 30;
    let plan = plan(|draft| {
        let ones = draft.made("ones", VALUES).expect("a row");
        vec![Gate { gates: ones, up: ones }.into()]
    });
    let plan = plan.unwrap_or_else(|refusal| panic!("{refusal}"));
    assert_eq!(plan.fills().made, [Made { buffer: 0, values: VALUES, of: Computed::Model }]);
}
