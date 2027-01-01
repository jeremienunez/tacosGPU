//! A model that a graphics card computes, served to its page.
use super::import;
use crate::account::{Account, OfCard};
use crate::answer::{Book, Desk};
use crate::file::{Admitted, Arrival, File, Start, DENSE, HYBRID};
use crate::served::{Asked, Listener, Served};
use crate::settings::{Backend, Settings};
use crate::{Failure, Refusal, Stop};
use tacosgpu_gpu::{open, Adapter, Card, OnCard, Setting};

/// Every published file: the card has kernels for both families.
const PUBLISHED: &[Admitted] = &{
    let [small, medium, large, largest] = HYBRID;
    [DENSE, small, medium, large, largest]
};

/// The model on the card that `A` finds. The family of the file, its dimensions and its tensors
/// are read in the file: no model is written here.
pub struct Graphics<A: Adapter> {
    /// The files that it takes.
    list: &'static [Admitted],
    settings: Settings,
    /// The card, until a file is read for it.
    adapter: Option<A>,
    model: Option<Opened<A>>,
}

/// A model whose whole file was proven, and what its requests are answered with.
struct Opened<A: Adapter> {
    book: &'static Book,
    desk: Desk,
    account: Account,
    card: OnCard<A::Card>,
}

impl<A: Adapter> Graphics<A> {
    /// It takes the files of `list` alone, on the card of `adapter`.
    pub fn new(adapter: A, list: &'static [Admitted]) -> Self {
        Self { list, settings: Settings::default(), adapter: Some(adapter), model: None }
    }
}

impl<A: Adapter + Default> Default for Graphics<A> {
    fn default() -> Self {
        Self::new(A::default(), PUBLISHED)
    }
}

impl<A: Adapter> Served for Graphics<A> {
    fn takes(&self, size: u64) -> bool {
        self.list.iter().any(|file| file.size == size)
    }

    fn choose(&mut self, settings: &[u8]) -> Result<(), Refusal> {
        self.settings = Settings::read(settings, Backend::Card)?;
        Ok(())
    }

    /// The card is asked for nothing before the plan is accepted, and it computes nothing before
    /// the last byte of the file was checked. On a refusal it has given everything back.
    fn load(&mut self, file: &dyn File) -> Result<(), Refusal> {
        // One card, for one model.
        if self.adapter.is_none() {
            return Err(Failure::InvalidModel.into());
        }
        let mut arrival = Arrival::new(file, self.list)?;
        let book = Book::keep(Start::read(&mut arrival)?.into_bytes())?;
        let settled = self.settings.clone().settle(arrival.admitted().name, book.limits())?;
        let desk = Desk::open(book, &settled)?;
        let model = book.model();
        let choices = settled.choices(model.blocks())?;
        let account = Account::of(Backend::Card, &settled, &choices.homes);
        let adapter = self.adapter.take().ok_or(Failure::InvalidModel)?;
        let loading = open(&*model, &choices, &book.gguf, adapter)?;
        let card = import(arrival, book.start, loading)?;
        self.model = Some(Opened { book, desk, account, card });
        Ok(())
    }

    fn declared_context(&self) -> Option<u64> {
        self.model.as_ref().map(|opened| opened.book.limits().context)
    }

    fn thinks(&self) -> bool {
        self.model.as_ref().is_some_and(|opened| opened.book.thinks())
    }

    fn request_bytes(&self) -> usize {
        self.model.as_ref().map_or(0, |opened| opened.desk.request_bytes())
    }

    fn row(&mut self) -> Vec<u8> {
        self.model.as_mut().map(|opened| opened.desk.row()).unwrap_or_default()
    }

    fn account(&self) -> Option<&Account> {
        self.model.as_ref().map(|opened| &opened.account)
    }

    fn answer(&mut self, asked: &Asked<'_>, page: &dyn Listener) -> Result<Stop, Refusal> {
        let opened = self.model.as_mut().ok_or(Failure::InvalidModel)?;
        let Opened { desk, card, account, .. } = opened;
        card.recount();
        let end = desk.answer(card, asked, page);
        account.asked(held_and_asked(card));
        end
    }
}

/// What the card holds for the model, and what the request asked of it.
fn held_and_asked<C: Card>(card: &OnCard<C>) -> OfCard {
    let plan = card.plan();
    let (batch, asked) = (plan.batch(), plan.choices().batch);
    // Only `steps` brings a batch under the one asked: a submission holds no more tokens.
    let brought_down = asked.is_some_and(|asked| batch < asked);
    OfCard {
        bytes: card.bytes(),
        // A plan whose bytes cannot be counted was refused before the model.
        whole: plan.whole().unwrap_or(0),
        batch,
        batch_held_by: brought_down.then_some(Setting::STEPS.name),
        tally: card.tally(),
    }
}
