//! What only the driver of a card can show, without a model: a refusal of its own, a kernel that
//! does not compile, a demand that names nothing. None of them is said by a planted mishap.
use crate::bench::Bench;
use crate::proofs::{Machine, Proof};
use tacosgpu_gpu::{
    Adapter, Back, BufferId, CardFault, Kernels, Limit, Memory, Queue, Span, User, Wanted,
};
use tacosgpu_native::Native;

/// A row that any card has room for, and what is written in it.
const ROW: [u32; 4] = [3, 1, 4, 1];
const BYTES: u64 = 16;
/// What is asked of a card: some demands wait for it, the others do not.
type Ask<T> = fn(&mut Native) -> T;

pub fn proofs() -> Vec<Proof<Bench>> {
    vec![
        ("card-refuses-room", refuses_room),
        ("card-unknown-numbers", unknown_numbers),
        ("card-lost-alone", lost_alone),
    ]
}

/// An open card with these limits, and no luck on it.
fn opened(bench: &Bench, limits: &[(Limit, u64)]) -> Native {
    bench.found().open(limits, &[]).expect("a card")
}

const fn row(user: User) -> Wanted {
    Wanted { bytes: BYTES, user }
}

/// Write a row, copy it into another, and read it back.
fn there_and_back(card: &mut Native) -> Result<[u32; 4], CardFault> {
    let wanted = [row(User::Kernels), row(User::Kernels), row(User::Host)];
    let [from, into, host] = card.take(&wanted)?[..] else { panic!("three buffers") };
    let bytes: Vec<_> = ROW.into_iter().flat_map(u32::to_le_bytes).collect();
    card.write(from, 0, &bytes);
    card.copy(from, into, BYTES);
    let part = Span { buffer: into, start: 0, bytes: BYTES };
    card.submit(&[], Some(Back { parts: &[part], into: host }));
    let mut found = [0; 4];
    card.read(host, &mut found)?;
    for buffer in [from, into, host] {
        card.give_back(buffer);
    }
    card.settle().map(|()| found)
}

/// The driver itself has no room for the largest buffer that it can make: the one that is missing
/// is named, and the card serves as before. What else uses the card takes its share of it: the
/// card is the fullest one that still opens.
fn refuses_room(bench: &Bench) {
    let most = bench.found().offer().limit(Limit::BufferSize).expect("a limit");
    let open = |full| {
        let mut card = bench.found().crowded(full)?.open(&[(Limit::BufferSize, most)], &[]).ok()?;
        there_and_back(&mut card).is_ok().then_some((full, card))
    };
    let (full, mut card) = (1..=100).find_map(open).expect("a card with some room");
    bench.say(true, &format!("full past {full} hundredths of its memory"));
    let before = there_and_back(&mut card);
    bench.say(before == Ok(ROW), &format!("a row goes there and back: {before:?}"));
    let whole = Wanted { bytes: most, user: User::Kernels };
    let refused = card.take(&[row(User::Kernels), whole, row(User::Host)]);
    bench.say(refused == Err(CardFault::Memory(1)), &format!("{most} bytes: {refused:?}"));
    let after = there_and_back(&mut card);
    bench.say(after == Ok(ROW), &format!("after the refusal: {after:?}"));
}

/// A demand that names what the card has not is told by the next one that waits.
fn unknown_numbers(bench: &Bench) {
    let nowhere = BufferId(7);
    let demands: [(&str, Ask<()>); 4] = [
        ("write", |card| card.write(BufferId(7), 0, &[0; 4])),
        ("clear", |card| card.clear(&[BufferId(7)])),
        ("copy", |card| card.copy(BufferId(7), BufferId(7), 4)),
        ("give back", |card| card.give_back(BufferId(7))),
    ];
    for (name, ask) in demands {
        let mut card = opened(bench, &[]);
        ask(&mut card);
        let told = card.settle();
        bench.say(matches!(told, Err(CardFault::Refused(_))), &format!("{name}: {told:?}"));
    }
    let mut card = opened(bench, &[]);
    let told = card.read(nowhere, &mut [0]);
    bench.say(matches!(told, Err(CardFault::Refused(_))), &format!("read: {told:?}"));
}

/// Every demand of a lost card that waits says that it is lost.
fn lost_alone(bench: &Bench) {
    let demands: [(&str, Ask<Result<(), CardFault>>); 4] = [
        ("take", |card| card.take(&[row(User::Kernels)]).map(|_| ())),
        ("settle", Memory::settle),
        ("compile", |card| card.compile(&[])),
        ("there and back", |card| there_and_back(card).map(|_| ())),
    ];
    for (name, ask) in demands {
        let mut card = opened(bench, &[]);
        card.lose();
        for time in ["once", "again"] {
            let told = ask(&mut card);
            bench.say(told == Err(CardFault::Lost), &format!("{name}, {time}: {told:?}"));
        }
    }
}
