//! A card that exists only in memory. It holds every byte that it is given, and refuses what
//! the rules of WebGPU refuse, with the limits that it was asked for and no more.
//!
//! It computes nothing: where the kernels move the place of a text on, or write the token of
//! highest score, it does so itself. That token follows from the whole text that the card
//! holds then: a word left by another text gives another token. It also follows the keys and
//! values: a kernel that looks back must find there every place of the text, once. The list of a
//! batch is held to the same, token by token: `strict_batch.rs` says how.
#![allow(dead_code)]

#[path = "strict_batch.rs"]
mod strict_batch;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use strict_batch::{counting, for_one_token, List};
use tacosgpu_gpu::{
    Access, Adapter, Back, BufferId, CardFault, Constant, Feature, Given, Kernels, Limit, ListId,
    Memory, Offer, Order, Pipeline, Queue, Span, User, Wanted, Words,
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
    /// The bytes of one place in one block that keeps some, and how many blocks do. Without
    /// it, the keys and values are not followed.
    pub kept: Option<(u64, usize)>,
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
    /// The names of the kernels of its last list: its last token, or its whole batch.
    pub kernels: Vec<String>,
    /// The groups of each of these kernels, along two axes.
    pub groups: Vec<[u32; 2]>,
    /// The buffers that these kernels are given, by their ranks.
    pub given: BTreeSet<usize>,
    /// Whether it read its tokens in one list, that of a batch.
    pub batch: bool,
    /// The angles that the kernels of each of its tokens read for it, by its place, as words.
    pub angles: BTreeMap<u32, Vec<u32>>,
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
    /// The buffers of the plan: those of the first demand. The others hold keys and values.
    own: usize,
    /// The buffers that were given back, by their ranks.
    gone: BTreeSet<usize>,
    /// The most bytes that the card held at once.
    pub most_held: u64,
    /// The tokens of the text, up to the one that is computed.
    text: Vec<u32>,
    /// The places that the kernels found in each buffer of keys and values, by the place that
    /// looked, since the last kernel that moves the text on.
    found: BTreeMap<(usize, u32), u64>,
    /// What the host wrote since the submission before.
    since: Vec<Span>,
    /// The most bytes that the host wrote between two waits.
    pub most_in_flight: u64,
    in_flight: u64,
    limits: BTreeMap<&'static str, u64>,
    kernels: Vec<Pipeline>,
    lists: Vec<Option<Vec<Order>>>,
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

    /// The bytes that the card holds.
    pub fn held(&self) -> u64 {
        self.buffers.iter().map(|held| held.bytes.len() as u64).sum()
    }

    /// Every list of calls made so far: whether the card still holds it.
    pub fn lists_held(&self) -> Vec<bool> {
        self.lists.iter().map(Option::is_some).collect()
    }

    fn kernels_buffer(&mut self, buffer: BufferId) -> &mut Held {
        assert!(!self.gone.contains(&(buffer.0 as usize)), "buffer {}: given back", buffer.0);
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

    /// What a kernel does with the keys and values that it is given. The one that lays those of
    /// a token leaves in their row the place, from one on, and the token.
    fn follow(&mut self, script: &Script, order: &Order, place: u32, end: u32) {
        let Some((row, _)) = script.kept else { return };
        let own = self.own;
        let mut pieces = order.given.iter().map(|given| given.span);
        let Some(span) = pieces.rfind(|span| span.buffer.0 as usize >= own) else { return };
        let name = &self.kernels[order.kernel].name;
        assert_eq!(span.bytes % row, 0, "{name}: {span:?}, a part of a place");
        let place = place as usize;
        let lays = ["keys", "positions"].contains(&self.kernels[order.kernel].entry.name);
        let held = &mut self.buffers[span.buffer.0 as usize].bytes[..span.bytes as usize];
        let rows = (span.bytes / row) as usize;
        if lays {
            // The piece ends where the text says, and its length gives its start.
            let at = (place + rows).checked_sub(end as usize).expect("its piece");
            let mark = [place as u32 + 1, self.text[place]].map(u32::to_le_bytes).concat();
            held[at * row as usize..][..mark.len()].copy_from_slice(&mark);
            return;
        }
        let first = words(&held[..4])[0] as usize;
        assert!(first > 0, "{name}: a piece without its first place, at place {place}");
        let (first, mut found) = (first - 1, 0);
        for (held, at) in held.chunks_exact(row as usize).zip(first..=place) {
            let wanted = [at as u32 + 1, self.text[at]];
            assert_eq!(words(&held[..8]), wanted, "{name}: place {at}, seen from {place}");
            found += 1;
        }
        self.found.insert((span.buffer.0 as usize, place as u32), found);
    }

    /// The words of the text that a kernel is given first.
    fn text(&mut self, order: &Order) -> Text<'_> {
        let Span { buffer, start, bytes } = order.given[0].span;
        let held = &mut self.buffers[buffer.0 as usize];
        Text(&mut held.bytes[start as usize..][..bytes as usize])
    }

    /// The words that a span holds.
    fn words_of(&self, span: Span) -> Vec<u32> {
        let held = &self.buffers[span.buffer.0 as usize].bytes;
        words(&held[span.start as usize..][..span.bytes as usize])
    }

    /// What a list of calls does: the one of a token, or the one of a batch.
    fn play(&mut self, script: &Script, list: &[Order], submission: &mut Submission) {
        let first = self.kernels[list[0].kernel].entry.name;
        assert_eq!(first, "embedding", "a list starts with the rows of its tokens");
        let place = self.text(&list[0]).word(Words::PLACE);
        let mut judged = List::new(place, list[0].groups[1]);
        submission.kernels.clear();
        submission.groups.clear();
        submission.given.clear();
        for order in list {
            self.call(script, order, &mut judged, submission);
        }
        judged.finish(script.kept.map(|(_, blocks)| blocks), &self.since);
    }

    /// The angles that a kernel reads to turn the token at `place`, as its shader finds them:
    /// by the rank of the token in a submission that starts at `start`, or by its place where
    /// the card keeps the angles of the whole context. None for a kernel that turns nothing.
    fn angles(&self, order: &Order, place: u32, start: u32) -> Option<Vec<u32>> {
        let kernel = &self.kernels[order.kernel];
        let (binding, width, row) = match kernel.entry.name {
            "queries" | "keys" => (3, "ROTARY", place - start),
            "positions" => (4, "HEAD", place),
            _ => return None,
        };
        let constant = kernel.constants.iter().find(|(name, _)| *name == width);
        let Some(&(_, Constant::Count(count))) = constant else {
            panic!("{}: no {width}", kernel.name)
        };
        let turns = order.given.iter().find(|given| given.binding == binding);
        let Span { buffer, start: first, bytes } = turns.expect("the angles").span;
        let from = u64::from(row) * count * 4;
        assert!(from + count * 4 <= bytes, "{}: no angles for row {row}", kernel.name);
        let held = &self.buffers[buffer.0 as usize].bytes[(first + from) as usize..];
        Some(words(&held[..count as usize * 4]))
    }

    /// What a kernel does to the words of the text, and to the tokens that it reads or chooses.
    fn call(&mut self, script: &Script, order: &Order, list: &mut List, into: &mut Submission) {
        let kernel = &self.kernels[order.kernel];
        let (name, full_name) = (kernel.entry.name, kernel.name.clone());
        list.admit(name, order);
        into.kernels.push(full_name);
        into.groups.push(order.groups);
        for (slot, given) in kernel.slots.iter().zip(&order.given) {
            let buffer = given.span.buffer.0 as usize;
            into.given.insert(buffer);
            self.buffers[buffer].left |= slot.access == Access::Write;
        }
        if let Some(binding) = counting(name) {
            let count = order.given.iter().find(|given| given.binding == binding);
            let span = count.expect("the count of a batch").span;
            list.counted(name, span, self.words_of(span)[0]);
        }
        if for_one_token(name) {
            let span = order.given[0].span;
            let submitted = [into.end, into.place];
            let place = list.token(name, span, &self.words_of(span), submitted);
            if let Some(read) = self.angles(order, place, into.place) {
                // Each block of a token reads the same angles.
                if let Some(other) = into.angles.insert(place, read.clone()) {
                    assert_eq!(other, read, "{name}: other angles at place {place}");
                }
            }
            self.follow(script, order, place, into.end);
        }
        let moves = ["winner", "next", "batch_next"].contains(&name);
        if let (true, Some((_, blocks))) = (moves, script.kept) {
            let found = std::mem::take(&mut self.found).into_values().sum::<u64>();
            // Each token sees every place up to its own, its own among them.
            let places = list.first..list.first + list.tokens;
            let all = blocks as u64 * places.map(|place| u64::from(place) + 1).sum::<u64>();
            assert_eq!(found, all, "the places seen from {}, {} tokens", list.first, list.tokens);
        }
        if !moves && !["embedding", "shortlist"].contains(&name) {
            return;
        }
        let broken = self.broken;
        let mut text = self.text(order);
        let place = text.word(Words::PLACE);
        let so_far = || (0..=u64::from(place)).map(|place| Words::TOKENS + place);
        let sound = |place: u32| !broken.is_some_and(|first| first <= place);
        match name {
            "embedding" => {
                let (end, start) = (text.word(Words::END), text.word(Words::START));
                let before = into.tokens.len() as u32;
                assert_eq!(start + before, place, "where a submission starts");
                for at in place..place + list.tokens {
                    assert!(at < end, "place {at}: past the piece that ends at {end}");
                    into.tokens.push(text.word(Words::TOKENS + u64::from(at)));
                    // The kernels that judge the values of a token come after this one. The
                    // first place that is not sound keeps the word.
                    if !sound(at) && text.word(Words::FAULT) == 0 {
                        text.set(Words::FAULT, at + 1);
                    }
                }
                let read = u64::from(place + list.tokens);
                let known = (0..read).map(|at| text.word(Words::TOKENS + at)).collect();
                self.text = known;
            }
            "winner" => {
                let text_so_far: Vec<_> = so_far().map(|at| text.word(at)).collect();
                // Among scores that are no numbers, the kernel finds no token at all.
                let chosen = if sound(place) { script.chosen(&text_so_far) } else { NOBODY };
                text.set(Words::TOKENS + u64::from(place) + 1, chosen);
                text.set(Words::PLACE, place + 1);
            }
            "next" => text.set(Words::PLACE, place + 1),
            "batch_next" => text.set(Words::PLACE, place + list.tokens),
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
        let mut held = seen.held();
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
        if seen.buffers.is_empty() {
            seen.own = wanted.len();
        }
        seen.buffers.extend(wanted.iter().map(empty));
        seen.most_held = seen.most_held.max(held);
        Ok((first..seen.buffers.len() as u32).map(BufferId).collect())
    }

    fn write(&mut self, buffer: BufferId, start: u64, bytes: &[u8]) {
        let mut seen = self.seen.borrow_mut();
        let span = Span { buffer, start, bytes: bytes.len() as u64 };
        seen.inside(span, "a write");
        seen.since.push(span);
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

    fn copy(&mut self, from: BufferId, into: BufferId, bytes: u64) {
        let mut seen = self.seen.borrow_mut();
        assert_ne!(from, into, "a copy of a buffer to itself");
        for buffer in [from, into] {
            seen.inside(Span { buffer, start: 0, bytes }, "a copy");
        }
        let (copied, before) = (seen.kernels_buffer(from).bytes.clone(), seen.submissions.len());
        let held = seen.kernels_buffer(into);
        held.bytes[..bytes as usize].copy_from_slice(&copied[..bytes as usize]);
        held.reached.get_or_insert(before);
    }

    fn give_back(&mut self, buffer: BufferId) {
        let mut seen = self.seen.borrow_mut();
        seen.kernels_buffer(buffer).bytes = Vec::new();
        seen.gone.insert(buffer.0 as usize);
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
        seen.lists.push(Some(calls.to_vec()));
        ListId(seen.lists.len() as u32 - 1)
    }

    fn forget(&mut self) {
        self.seen.borrow_mut().lists.fill(None);
    }
}

impl Queue for StrictCard {
    fn submit(&mut self, lists: &[ListId], back: Option<Back<'_>>) {
        let mut seen = self.seen.borrow_mut();
        if seen.lost {
            return;
        }
        let list = |list: &ListId| seen.lists[list.0 as usize].clone().expect("a list to run");
        let lists: Vec<Vec<Order>> = lists.iter().map(list).collect();
        for span in lists.iter().flatten().flat_map(|order| &order.given).map(|given| given.span) {
            assert!(!seen.gone.contains(&(span.buffer.0 as usize)), "{span:?}: given back");
        }
        let text = seen.text(&lists[0][0]);
        let (place, end) = (text.word(Words::PLACE), text.word(Words::END));
        if place == 0 {
            let left = seen.buffers.iter().enumerate().filter(|(_, held)| held.left);
            let left = left.map(|(at, _)| at).collect();
            seen.starts.push(left);
        }
        let mut submission = Submission { place, end, ..Submission::default() };
        for list in &lists {
            seen.play(&self.script, list, &mut submission);
        }
        seen.since.clear();
        submission.batch = lists.len() == 1 && submission.tokens.len() > 1;
        let alone = submission.tokens.len() == lists.len();
        assert!(submission.batch || alone, "lists of one token each, or the one list of a batch");
        if let Some(Back { parts, into }) = back {
            assert!(!submission.batch, "a batch chooses no token");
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
