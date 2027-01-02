//! A card that has no room, or that is lost, at every step: while a model is opened, while a
//! prompt is read and while an answer is written. The demand ends once with the reason, its tokens
//! are the first ones of the right answer, and the card gives everything back.
use super::contexts::text;
use super::machine::Mishap;
use super::small::{ended, Ended};
use super::small_files;
use super::Machine;
use tacosgpu_core::{GenerationStep, Gguf, GreedyRequest};
use tacosgpu_gpu::{open, Adapter, Answer, Choices, Model, OnCard, Plan, Setting, Trouble};

/// The places of the whole context, and those of a longer one.
const CONTEXT: u64 = 16;
const LONGER: u64 = 32;
/// The tokens of the prompt, those that follow it, and those of a submission.
const PROMPT: usize = 5;
const WRITTEN: usize = 8;
const STEPS: u64 = 2;
/// The file is given by parts of this many bytes.
const PART: usize = 1 << 16;

type CardOf<M> = <<M as Machine>::Adapter as Adapter>::Card;

/// What came of a demand.
#[derive(Debug, Clone, PartialEq)]
enum End {
    /// The model was not opened.
    Closed(Trouble),
    /// It was, and gave these tokens.
    Answered(Vec<u32>, Ended),
}

/// A small model, its file and what is asked of it.
struct Demand<'d, M: Machine> {
    machine: &'d M,
    name: &'d str,
    gguf: &'d Gguf<'d, 'd>,
    bytes: &'d [u8],
    model: &'d dyn Model,
    prompt: Vec<u32>,
}

impl<M: Machine> Demand<'_, M> {
    fn choices(&self, context: u64) -> Choices {
        Choices { steps: STEPS, ..small_files::choices(self.model, context) }
    }

    /// The model on another card, its whole file given.
    fn opened(&self, context: u64) -> Result<OnCard<CardOf<M>>, Trouble> {
        let (adapter, choices) = (self.machine.adapter(), self.choices(context));
        let mut loading = open(self.model, &choices, self.gguf, adapter)?;
        for (at, part) in self.bytes.chunks(PART).enumerate() {
            loading.take((at * PART) as u64, part)?;
        }
        loading.finish()
    }

    /// Open the model and take one answer, on a card where this goes wrong.
    fn on(&self, mishap: Option<Mishap>) -> End {
        self.at(CONTEXT, mishap)
    }

    /// The same, for a context of so many places.
    fn at(&self, context: u64, mishap: Option<Mishap>) -> End {
        self.machine.mishap(mishap);
        match self.opened(context) {
            Ok(mut ready) => {
                let (tokens, end) = ended(&mut ready, &self.prompt, WRITTEN);
                End::Answered(tokens, end)
            }
            Err(why) => End::Closed(why),
        }
    }

    /// Take the first tokens of an answer, then close the model while others are on their way.
    fn leave(&self, tokens: usize) -> Vec<u32> {
        let mut ready = self.opened(CONTEXT).expect("a sound card");
        let request = GreedyRequest { prompt: &self.prompt, stops: &[], limit: WRITTEN };
        let mut answer = Answer::new(&mut ready, &request, &|| false).expect("a sound request");
        let token = |step| match step {
            Ok(GenerationStep::Token(token)) => token,
            end => panic!("{end:?} came before the end"),
        };
        (0..tokens).map(|_| token(answer.step())).collect()
    }

    /// Whether the last card was given back whole, and was asked nothing once it was closed.
    fn given_back(&self) -> bool {
        self.machine.left() == [0, 0]
    }
}

/// Run `proof` on the small model `name`, with the right answer of its card.
fn each<M: Machine>(machine: &M, name: &str, proof: impl FnOnce(&Demand<'_, M>, &[u32])) {
    let bytes = small_files::file(name);
    small_files::with(name, &bytes, |gguf, model| {
        let prompt = text(name, model, PROMPT);
        let demand = Demand { machine, name, gguf, bytes: &bytes, model, prompt };
        let End::Answered(right, Ok(GenerationStep::Limit)) = demand.on(None) else {
            panic!("{name}: the sound card has no answer")
        };
        assert_eq!(right.len(), WRITTEN, "{name}: the whole answer");
        proof(&demand, &right);
        // No mishap outlives its card.
        let sound = demand.on(None) == End::Answered(right, Ok(GenerationStep::Limit));
        let back = demand.given_back();
        machine.say(sound && back, &format!("{name}: a sound card answers after all of them"));
        machine.mishap(None);
    });
}

/// No room for one buffer, each of them in turn: those of the opening, then those that the text
/// takes while it goes on. Then a card that finds out later that it had no room, then a card of
/// each size.
pub fn no_room<M: Machine>(machine: &M, name: &str) {
    each(machine, name, |demand, right| {
        let choices = demand.choices(CONTEXT);
        let plan = Plan::new(demand.model, &choices, &small_files::offer()).expect("a plan");
        let whole = plan.whole().expect("a count");
        let places = plan.places();
        // In the order that they are taken: those of the plan, then one piece for each block. The
        // blocks have their places together, or none: the reason counts them all.
        let together = places.bytes_of(places.least(1)) * places.blocks.len() as u64;
        let first = places.blocks.iter().map(|_| together);
        let sizes: Vec<_> = plan.buffers().iter().map(|one| one.bytes).chain(first).collect();
        let mut told = 0;
        for (rank, &size) in sizes.iter().enumerate() {
            let end = demand.on(Some(Mishap::NoRoom(rank as u64)));
            let reason = matches!(&end, End::Closed(Trouble::Memory { bytes, whole: all, .. })
                if (*bytes, *all) == (size, whole));
            let back = demand.given_back();
            told += usize::from(reason && back);
            if !(reason && back) {
                machine.say(false, &format!("{name}, buffer {rank}: {end:?}, given back: {back}"));
            }
        }
        let line = format!(
            "{name}: no room for a buffer, {told} times out of {} the model is not opened, the \
             reason has its bytes, and every other buffer is given back",
            sizes.len(),
        );
        machine.say(told == sizes.len(), &line);

        while_it_goes_on(demand, right, sizes.len() as u64);
        found_out_later(demand, right);
        each_size(demand, right, &plan);

        smaller(demand, right);
    });
}

/// Whether the text stopped for want of memory, with the setting to change.
fn full(why: &Trouble) -> bool {
    matches!(why, Trouble::Memory { .. }) && why.setting() == Some(Setting::CONTEXT)
}

/// No room for one of the buffers that come after the `opening` ones. The text does with fewer
/// places, or keeps its pieces apart. It stops when it cannot, and says why.
fn while_it_goes_on<M: Machine>(demand: &Demand<'_, M>, right: &[u32], opening: u64) {
    let (machine, name) = (demand.machine, demand.name);
    assert_eq!(demand.on(None), End::Answered(right.to_vec(), Ok(GenerationStep::Limit)));
    let asked = machine.asked();
    let (mut whole, mut stopped) = (0, 0);
    for rank in opening..asked {
        let end = demand.on(Some(Mishap::NoRoom(rank)));
        let back = demand.given_back();
        match &end {
            End::Answered(tokens, Ok(GenerationStep::Limit)) if back && tokens == right => {
                whole += 1;
            }
            End::Answered(tokens, Err(why)) if back && full(why) && right.starts_with(tokens) => {
                stopped += 1;
            }
            _ => machine.say(false, &format!("{name}, buffer {rank}: {end:?}, back: {back}")),
        }
    }
    let line = format!(
        "{name}: {} buffers come while the text goes on. Without room for one of them, {whole} \
         answers are whole and {stopped} stop with the reason",
        asked - opening,
    );
    machine.say(whole + stopped == asked - opening, &line);
}

/// A card that finds out that it had no room when it is waited for, at each of these times.
fn found_out_later<M: Machine>(demand: &Demand<'_, M>, right: &[u32]) {
    let (machine, name) = (demand.machine, demand.name);
    let (mut closed, mut stopped) = (0, 0);
    for wait in 1.. {
        let end = demand.on(Some(Mishap::Late(wait)));
        let back = demand.given_back();
        let right = match &end {
            End::Answered(tokens, Ok(_)) if tokens == right => break,
            End::Closed(Trouble::Refused(_)) => {
                closed += 1;
                stopped == 0
            }
            End::Answered(tokens, Err(Trouble::Refused(_))) => {
                stopped += 1;
                right.starts_with(tokens)
            }
            _ => false,
        };
        if !(right && back) {
            machine.say(false, &format!("{name}, wait {wait}: {end:?}, given back: {back}"));
        }
    }
    let line = format!(
        "{name}: no room that is found out later: {closed} times before the model is ready, \
         {stopped} times in its answer"
    );
    machine.say(closed > 0 && stopped > 0, &line);
}

/// A card that has room for so many places of a text, and not for one more: the model opens when
/// a first token fits, and the text has all the tokens of these places.
fn each_size<M: Machine>(demand: &Demand<'_, M>, right: &[u32], plan: &Plan) {
    let (machine, name, places) = (demand.machine, demand.name, plan.places());
    let (mut closed, mut given) = (0, Vec::new());
    for room in (0..places.whole).step_by(places.step as usize).chain([places.whole]) {
        // Without the last byte of its last place: one step less.
        let beyond = plan.with((room + places.step).min(places.whole)).expect("a count");
        let bytes = if room == places.whole { beyond } else { beyond - 1 };
        let end = demand.on(Some(Mishap::Room(bytes)));
        let back = demand.given_back();
        // The last token of a text takes no place.
        let tokens = (room as usize + 1).saturating_sub(PROMPT).min(WRITTEN);
        let sound = match &end {
            End::Closed(why) => {
                closed += 1;
                room < places.least(1) && full(why)
            }
            End::Answered(row, end) => {
                given.push(row.len());
                let ends = match end {
                    Ok(end) => tokens == WRITTEN && *end == GenerationStep::Limit,
                    Err(why) => tokens < WRITTEN && full(why),
                };
                room >= places.least(1) && *row == right[..tokens] && ends
            }
        };
        if !(sound && back) {
            machine.say(false, &format!("{name}, {room} places: {end:?}, given back: {back}"));
        }
    }
    let line = format!(
        "{name}: on a card with room for more and more places, {closed} times not opened, then \
         {given:?} tokens of the right answer, with the reason when some are missing"
    );
    machine.say(closed > 0 && given.last() == Some(&WRITTEN), &line);
}

/// A context that is refused leaves the way open for a smaller one, on the largest card that does
/// not open the longer one.
fn smaller<M: Machine>(demand: &Demand<'_, M>, right: &[u32]) {
    let (machine, name) = (demand.machine, demand.name);
    let choices = demand.choices(LONGER);
    let plan = Plan::new(demand.model, &choices, &small_files::offer()).expect("a plan");
    let bytes = plan.with(plan.places().least(1)).expect("a count") - 1;
    let longer = demand.at(LONGER, Some(Mishap::Room(bytes)));
    let refused = matches!(&longer, End::Closed(why) if full(why)) && demand.given_back();
    machine
        .say(refused, &format!("{name}: {LONGER} places on a card of {bytes} bytes: {longer:?}"));
    let end = demand.on(Some(Mishap::Room(bytes)));
    let (tokens, sound) = match &end {
        End::Answered(row, Ok(GenerationStep::Limit)) => (row.len(), row == right),
        End::Answered(row, Err(why)) => (row.len(), full(why) && right.starts_with(row)),
        _ => (0, false),
    };
    let line = format!(
        "{name}: {CONTEXT} places on the same card: the model opens, and gives {tokens} tokens of \
         the right answer"
    );
    machine.say(sound && demand.given_back(), &line);
}

/// The card is lost at each thing that is asked of it, one after the other.
pub fn lost<M: Machine>(machine: &M, name: &str) {
    each(machine, name, |demand, right| {
        let (mut closed, mut given) = (0, vec![0; right.len() + 1]);
        for ask in 1.. {
            let end = demand.on(Some(Mishap::Lost(ask)));
            let back = demand.given_back();
            let right = match &end {
                End::Answered(tokens, Ok(_)) if tokens == right => break,
                End::Closed(Trouble::Lost) => {
                    closed += 1;
                    given.iter().all(|&count| count == 0)
                }
                End::Answered(tokens, Err(Trouble::Lost)) => {
                    given[tokens.len()] += 1;
                    right.starts_with(tokens)
                }
                _ => false,
            };
            if !(right && back) {
                machine.say(false, &format!("{name}, ask {ask}: {end:?}, given back: {back}"));
            }
        }
        let line = format!(
            "{name}: lost {closed} times before the model is ready, then, by the tokens that were \
             given, {given:?} times in its answer"
        );
        machine.say(closed > 0 && given[0] > 0 && given[1..].iter().any(|&count| count > 0), &line);
        // Closed by its owner at each token: nobody waits for that card, so nobody hears of a loss.
        machine.mishap(None);
        let quiet = (0..WRITTEN).filter(|&tokens| {
            let given = demand.leave(tokens);
            given == right[..tokens] && demand.given_back()
        });
        let quiet = quiet.count();
        let line =
            format!("{name}: closed in the middle of an answer, {quiet} times without a word");
        machine.say(quiet == WRITTEN, &line);
    });
}
