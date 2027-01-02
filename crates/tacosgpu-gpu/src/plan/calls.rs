//! The kernels of a draft and their calls, in the order of a token.
use super::sizes::{word, Overflow};
use super::{Call, Draft, PlanRefusal};
use crate::kernel::{Constant, Kernel, Pipeline, Step, Steps};

impl Draft {
    /// What runs before the first block.
    pub fn start(&mut self, steps: &Steps) -> Result<(), PlanRefusal> {
        self.work.start = self.calls(steps)?;
        Ok(())
    }

    /// What the next block runs.
    pub fn block(&mut self, steps: &Steps) -> Result<(), PlanRefusal> {
        let calls = self.calls(steps)?;
        self.work.blocks.push(calls);
        Ok(())
    }

    /// What runs after the last block: when the scores choose the next token, and when it is
    /// known.
    pub fn end(&mut self, choice: &Steps, no_choice: &Steps) -> Result<(), PlanRefusal> {
        self.work.choice = self.calls(choice)?;
        self.work.no_choice = self.calls(no_choice)?;
        Ok(())
    }

    /// What the next block runs once a page of its text is full: nothing for a block that
    /// keeps its places one by one.
    pub fn closing(&mut self, steps: &Steps) -> Result<(), PlanRefusal> {
        let calls = self.calls(steps)?;
        self.work.closing.extend(calls);
        Ok(())
    }

    fn calls(&mut self, steps: &Steps) -> Result<Vec<Step<Call>>, PlanRefusal> {
        steps.iter().map(|step| step.map(|kernel| self.call(kernel.as_ref()))).collect()
    }

    /// A call of `kernel`, whose pipeline enters the plan the first time that it is called.
    pub(super) fn call(&mut self, kernel: &dyn Kernel) -> Result<Call, PlanRefusal> {
        kernel.check()?;
        let pipeline = Pipeline::of(kernel);
        let past = |over: Overflow| over.of(kernel.name(), None);
        for (_, constant) in &pipeline.constants {
            if let Constant::Count(count) = constant {
                word(*count).map_err(past)?;
            }
        }
        let [across, down] = kernel.groups(self.most);
        let held = kernel.bindings().into_iter().map(|binding| binding.held).collect();
        let groups = [word(across).map_err(past)?, word(down).map_err(past)?];
        Ok(Call { pipeline: self.pipeline(pipeline), groups, held })
    }

    /// The place of `new` among the kernels of the plan. Where others bear its name and differ
    /// from it, it takes its rank after them: `gate`, then `gate:2`.
    fn pipeline(&mut self, mut new: Pipeline) -> usize {
        let (name, mut rank) = (new.name.clone(), 1);
        while let Some(known) = self.pipelines.iter().position(|other| other.name == new.name) {
            if self.pipelines[known] == new {
                return known;
            }
            rank += 1;
            new.name = format!("{name}:{rank}");
        }
        self.pipelines.push(new);
        self.pipelines.len() - 1
    }
}
