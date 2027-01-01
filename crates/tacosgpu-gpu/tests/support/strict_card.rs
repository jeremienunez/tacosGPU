//! A card that exists only in memory. It holds every byte that it is given, and refuses what
//! the rules of WebGPU refuse, with the limits that it was asked for and no more.
//!
//! It computes nothing: where the kernels move the place of a text on, or write the token of
//! highest score, it does so itself. That token follows from the whole text that the card
//! holds then: a word left by another text gives another token.
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use tacosgpu_gpu::{
    Access, Adapter, Back, BufferId, CardFault, Feature, Given, Kernels, Limit, ListId, Memory,
    Offer, Order, Pipeline, Queue, Span, User, Wanted, Words,
};

/// What the card writes where no token has the highest score.
const NOBODY: u32 = u32::MAX;

/// What a script does to a run.
#[derive(Debug, Clone, Default)]
pub struct Script {
    /// The tokens that the card may choose: every one below this.
    pub vocabulary: u32,
    /// The demand that fails, by its rank among those that wait for the card, and how.
    pub fails: Option<(usize, CardFault)>,
    /// The bytes that the card has. Without it, as many as it is asked for.
    pub room: Option<u64>,
}

impl Script {
    /// The token of highest score after `text`.
    pub fn chosen(&self, text: &[u32]) -> u32 {
        let mix = |state: u32, token: &u32| (state ^ token).wrapping_mul(0x0100_0193);
        (text.iter().fold(0x811c_9dc5, mix) >> 7) % self.vocabulary
    }
}

/// One submission, as the card ran it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Submission {
    /// The place of its first token.
    pub place: u32,
    /// The tokens that went through the model.
    pub tokens: Vec<u32>,
    /// Those that the scores chose, when it was read back.
    pub chosen: Option<Vec<u32>>,
    /// The place after the piece of keys and values that receives them, as the kernels read it.
    pub end: u32,
    /// The names of the kernels of its last token.
    pub kernels: Vec<String>,
    /// The groups of each of these kernels, along two axes.
    pub groups: Vec<[u32; 2]>,
    /// The buffers that these kernels are given, by their ranks.
    pub given: BTreeSet<usize>,
}

/// What the card holds and what it did. A test looks at it while an executor has the card.
#[derive(Debug, Default)]
pub struct State {
    /// The demands that wait for the card, in order: one of them may fail.
    pub waits: Vec<&'static str>,
    /// Every buffer, in the order that they were taken.
    pub buffers: Vec<Held>,
    pub submissions: Vec<Submission>,
    /// For each submission that starts a text, the buffers where a kernel wrote since the host
    /// cleared them, by their ranks.
    pub starts: Vec<Vec<usize>>,
    /// The first place whose values are not finite, which a test may change from one text to the
    /// next. Those of every place after it are not either: the text that they follow holds them.
    pub broken: Option<u32>,
    /// The most bytes that the host wrote between two waits.
    pub most_in_flight: u64,
    in_flight: u64,
    limits: BTreeMap<&'static str, u64>,
    kernels: Vec<Pipeline>,
    lists: Vec<Vec<Order>>,
    lost: bool,
    /// Whether the card was given back.
    pub closed: bool,
}

/// One buffer.
#[derive(Debug, Clone)]
pub struct Held {
    pub bytes: Vec<u8>,
    pub user: User,
    /// How many times the host wrote each word.
    pub written: Vec<u8>,
    /// How many submissions came before the host first wrote there, or cleared it.
    pub reached: Option<usize>,
    /// Whether a kernel wrote there since the host cleared it.
    pub left: bool,
    /// The words of a submission that were not read yet.
    waiting: Option<usize>,
}

pub type Seen = Rc<RefCell<State>>;

/// A card to open, and what it will do.
pub struct StrictAdapter {
    offer: Offer,
    script: Script,
    pub seen: Seen,
}

impl StrictAdapter {
    pub fn new(offer: Offer, script: Script) -> Self {
        Self { offer, script, seen: Seen::default() }
    }
}

pub struct StrictCard {
    script: Script,
    seen: Seen,
}

impl Drop for StrictCard {
    fn drop(&mut self) {
        let mut seen = self.seen.borrow_mut();
        seen.closed = true;
        seen.buffers.clear();
    }
}

/// The words of a row.
pub fn words(bytes: &[u8]) -> Vec<u32> {
    bytes.chunks_exact(4).map(|word| u32::from_le_bytes(word.try_into().unwrap())).collect()
}

fn aligned(what: &str, value: u64) {
    assert_eq!(value % 4, 0, "{what} {value}: not a multiple of 4");
}

impl State {
    fn limit(&self, limit: Limit) -> u64 {
        *self.limits.get(limit.name()).unwrap_or(&limit.guaranteed())
    }

    fn wait(&mut self, script: &Script, what: &'static str) -> Result<(), CardFault> {
        if self.lost {
            return Err(CardFault::Lost);
        }
        let rank = self.waits.len();
        self.waits.push(what);
        self.in_flight = 0;
        match &script.fails {
            Some((at, fault)) if *at == rank => {
                self.lost = *fault == CardFault::Lost;
                Err(fault.clone())
            }
            _ => Ok(()),
        }
    }

    fn kernels_buffer(&mut self, buffer: BufferId) -> &mut Held {
        let held = &mut self.buffers[buffer.0 as usize];
        assert_eq!(held.user, User::Kernels, "buffer {}: it is the host's", buffer.0);
        held
    }

    fn inside(&self, span: Span, what: &str) {
        aligned(what, span.start);
        aligned(what, span.bytes);
        let held = &self.buffers[span.buffer.0 as usize];
        assert!(span.bytes > 0, "{what}: an empty span");
        assert!(span.start + span.bytes <= held.bytes.len() as u64, "{what}: past its buffer");
    }

    /// The rules of a call, and of what it is given.
    fn check(&self, order: &Order) {
        let kernel = &self.kernels[order.kernel];
        let name = &kernel.name;
        for groups in order.groups.map(u64::from) {
            assert!((1..=self.limit(Limit::GroupsOnAxis)).contains(&groups), "{name}: {groups}");
        }
        let numbers = |given: &[Given]| given.iter().map(|one| one.binding).collect::<Vec<_>>();
        let slots: Vec<_> = kernel.slots.iter().map(|slot| slot.binding).collect();
        assert_eq!(numbers(&order.given), slots, "{name}: its bindings");
        for (at, Given { span, .. }) in order.given.iter().enumerate() {
            self.inside(*span, name);
            assert_eq!(self.buffers[span.buffer.0 as usize].user, User::Kernels, "{name}");
            assert_eq!(span.start % self.limit(Limit::OffsetAlignment), 0, "{name}: {span:?}");
            assert!(span.bytes <= self.limit(Limit::BindingSize), "{name}: {span:?}");
            for (other, Given { span: theirs, .. }) in order.given.iter().enumerate().skip(at + 1) {
                let writes = [at, other].map(|one| kernel.slots[one].access == Access::Write);
                let apart = span.buffer != theirs.buffer
                    || span.start + span.bytes <= theirs.start
                    || theirs.start + theirs.bytes <= span.start;
                assert!(apart || writes == [false, false], "{name}: {span:?} and {theirs:?}");
                // The use of a buffer is counted whole, even for two ranges that are apart.
                let alike = span.buffer != theirs.buffer || writes[0] == writes[1];
                assert!(alike, "{name}: {span:?} is read and {theirs:?} written, or the reverse");
            }
        }
    }

    /// The words of the text that a kernel is given first.
    fn text(&mut self, order: &Order) -> Text<'_> {
        let Span { buffer, start, bytes } = order.given[0].span;
        let held = &mut self.buffers[buffer.0 as usize];
        Text(&mut held.bytes[start as usize..][..bytes as usize])
    }

    /// What a kernel does to the words of the text, and the token that it read or chose.
    fn play(&mut self, script: &Script, order: &Order, submission: &mut Submission) {
        let kernel = &self.kernels[order.kernel];
        let (name, full_name) = (kernel.entry.name, kernel.name.clone());
        if name == "embedding" {
            submission.kernels.clear();
            submission.groups.clear();
            submission.given.clear();
        }
        submission.kernels.push(full_name);
        submission.groups.push(order.groups);
        for (slot, given) in kernel.slots.iter().zip(&order.given) {
            let buffer = given.span.buffer.0 as usize;
            submission.given.insert(buffer);
            self.buffers[buffer].left |= slot.access == Access::Write;
        }
        if !["embedding", "shortlist", "winner", "next"].contains(&name) {
            return;
        }
        let broken = self.broken;
        let mut text = self.text(order);
        let place = text.word(Words::PLACE);
        let sound = !broken.is_some_and(|first| first <= place);
        match name {
            "embedding" => {
                let (end, start) = (text.word(Words::END), text.word(Words::START));
                let before = submission.tokens.len() as u32;
                assert_eq!(start + before, place, "where a submission starts");
                assert!(place < end, "place {place}: past the piece that ends at {end}");
                submission.tokens.push(text.word(Words::TOKENS + u64::from(place)));
                // The kernels that judge the values of a token come after this one. The first
                // place that is not sound keeps the word.
                if !sound && text.word(Words::FAULT) == 0 {
                    text.set(Words::FAULT, place + 1);
                }
            }
            "winner" => {
                let places = 0..=u64::from(place);
                let text_so_far: Vec<_> =
                    places.map(|place| text.word(Words::TOKENS + place)).collect();
                // Among scores that are no numbers, the kernel finds no token at all.
                let chosen = if sound { script.chosen(&text_so_far) } else { NOBODY };
                text.set(Words::TOKENS + u64::from(place) + 1, chosen);
                text.set(Words::PLACE, place + 1);
            }
            "next" => text.set(Words::PLACE, place + 1),
            _ => {}
        }
    }
}

/// The words of a text, where they are on the card.
struct Text<'b>(&'b mut [u8]);

impl Text<'_> {
    fn word(&self, at: u64) -> u32 {
        words(&self.0[at as usize * 4..][..4])[0]
    }

    fn set(&mut self, at: u64, word: u32) {
        self.0[at as usize * 4..][..4].copy_from_slice(&word.to_le_bytes());
    }
}

impl Adapter for StrictAdapter {
    type Card = StrictCard;

    fn offer(&self) -> Offer {
        self.offer.clone()
    }

    fn open(self, limits: &[(Limit, u64)], features: &[Feature]) -> Result<StrictCard, CardFault> {
        let Self { offer, script, seen } = self;
        seen.borrow_mut().wait(&script, "open")?;
        for &feature in features {
            assert!(offer.has(feature), "{}: not offered", feature.name());
        }
        for &(limit, asked) in limits {
            let offered = offer.limit(limit).expect("a limit that the card tells");
            let granted = match limit {
                Limit::OffsetAlignment => asked >= offered && asked.is_power_of_two(),
                _ => asked <= offered,
            };
            assert!(granted, "{}: {asked} asked, {offered} offered", limit.name());
            let known = seen.borrow_mut().limits.insert(limit.name(), asked);
            assert_eq!(known, None, "{}: asked twice", limit.name());
        }
        Ok(StrictCard { script, seen })
    }
}

impl Memory for StrictCard {
    fn take(&mut self, wanted: &[Wanted]) -> Result<Vec<BufferId>, CardFault> {
        let mut seen = self.seen.borrow_mut();
        seen.wait(&self.script, "take")?;
        let mut held: u64 = seen.buffers.iter().map(|held| held.bytes.len() as u64).sum();
        for (at, one) in wanted.iter().enumerate() {
            aligned("a buffer", one.bytes);
            assert!((1..=seen.limit(Limit::BufferSize)).contains(&one.bytes), "{one:?}");
            held += one.bytes;
            if self.script.room.is_some_and(|room| held > room) {
                return Err(CardFault::Memory(at));
            }
        }
        let first = seen.buffers.len() as u32;
        let empty = |one: &Wanted| Held {
            bytes: vec![0; one.bytes as usize],
            written: vec![0; one.bytes as usize / 4],
            reached: None,
            left: false,
            user: one.user,
            waiting: None,
        };
        seen.buffers.extend(wanted.iter().map(empty));
        Ok((first..seen.buffers.len() as u32).map(BufferId).collect())
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        let mut seen = self.seen.borrow_mut();
        let span = Span { buffer, start, bytes: bytes.len() as u64 };
        seen.inside(span, "a write");
        let before = seen.submissions.len();
        let held = seen.kernels_buffer(buffer);
        held.reached.get_or_insert(before);
        held.bytes[start as usize..][..bytes.len()].copy_from_slice(bytes);
        for times in &mut held.written[start as usize / 4..][..bytes.len() / 4] {
            *times = times.saturating_add(1);
        }
        seen.in_flight += span.bytes;
        seen.most_in_flight = seen.most_in_flight.max(seen.in_flight);
    }

    fn clear(&mut self, buffers: &[BufferId]) {
        let mut seen = self.seen.borrow_mut();
        let before = seen.submissions.len();
        for &buffer in buffers {
            let held = seen.kernels_buffer(buffer);
            held.reached.get_or_insert(before);
            held.bytes.fill(0);
            held.left = false;
        }
    }

    fn settle(&mut self) -> Result<(), CardFault> {
        self.seen.borrow_mut().wait(&self.script, "settle")
    }
}

impl Kernels for StrictCard {
    fn compile(&mut self, kernels: &[Pipeline]) -> Result<(), CardFault> {
        let mut seen = self.seen.borrow_mut();
        seen.wait(&self.script, "compile")?;
        assert!(seen.kernels.is_empty(), "the kernels are compiled once");
        for kernel in kernels {
            let asked = [
                (Limit::Bindings, kernel.slots.len() as u64),
                (Limit::GroupLanes, kernel.lanes),
                (Limit::LanesOnAxis, kernel.lanes),
                (Limit::GroupMemory, kernel.memory),
            ];
            for (limit, asked) in asked {
                assert!(asked <= seen.limit(limit), "{}: {} {asked}", kernel.name, limit.name());
            }
        }
        seen.kernels = kernels.to_vec();
        Ok(())
    }

    fn ready(&mut self, calls: &[Order]) -> ListId {
        let mut seen = self.seen.borrow_mut();
        calls.iter().for_each(|order| seen.check(order));
        seen.lists.push(calls.to_vec());
        ListId(seen.lists.len() as u32 - 1)
    }
}

impl Queue for StrictCard {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        let mut seen = self.seen.borrow_mut();
        if seen.lost {
            return;
        }
        let orders: Vec<_> =
            lists.iter().flat_map(|list| seen.lists[list.0 as usize].clone()).collect();
        let text = seen.text(&orders[0]);
        let (place, end) = (text.word(Words::PLACE), text.word(Words::END));
        if place == 0 {
            let left = seen.buffers.iter().enumerate().filter(|(_, held)| held.left);
            let left = left.map(|(at, _)| at).collect();
            seen.starts.push(left);
        }
        let mut submission = Submission { place, end, ..Submission::default() };
        for order in &orders {
            seen.play(&self.script, order, &mut submission);
        }
        assert_eq!(submission.tokens.len(), lists.len(), "one token for each list");
        if let Some(Back { parts, into }) = back {
            let mut copied = Vec::new();
            for &part in parts {
                seen.inside(part, "what is brought back");
                let held = seen.kernels_buffer(part.buffer);
                copied.extend_from_slice(&held.bytes[part.start as usize..][..part.bytes as usize]);
            }
            submission.chosen = Some(words(&copied)[1..].to_vec());
            let reader = &mut seen.buffers[into.0 as usize];
            assert_eq!(reader.user, User::Host, "a reader belongs to the host");
            assert_eq!(reader.waiting, None, "a reader that was not read yet");
            assert!(copied.len() <= reader.bytes.len(), "{} bytes for a reader", copied.len());
            reader.bytes[..copied.len()].copy_from_slice(&copied);
            reader.waiting = Some(copied.len() / 4);
        }
        seen.submissions.push(submission);
    }

    fn read(&mut self, from: BufferId, out: &mut [u32]) -> Result<(), CardFault> {
        let mut seen = self.seen.borrow_mut();
        seen.wait(&self.script, "read")?;
        let reader = &mut seen.buffers[from.0 as usize];
        let waiting = reader.waiting.take().expect("a submission to read");
        assert!(out.len() <= waiting, "{} words, {waiting} were brought back", out.len());
        out.copy_from_slice(&words(&reader.bytes)[..out.len()]);
        Ok(())
    }
}
