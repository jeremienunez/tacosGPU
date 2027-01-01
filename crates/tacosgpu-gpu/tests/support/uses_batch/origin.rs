//! Where what a token reads comes from.
use super::{Bound, Kind, Tag};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// Written for the token, by its call of this rank.
    Own(usize),
    /// A memory as the token before it left it.
    Previous,
    /// Keys and values of the tokens before it.
    Past,
    /// A head of attention that no token holds.
    Closed,
    /// What the host wrote for this token.
    Host,
    Weights,
    /// Anything else: what another token wrote, or what was left there.
    Other,
}

/// The place that the word `word` holds, where `each` words make one, from the place `from` at
/// the word `base`.
fn held_at(base: u64, each: u64, from: u64, word: u64) -> u64 {
    from + (word - base) / each
}

/// Where the words `low..high` of a buffer come from, which hold `tag`, for the token at the
/// place `own` in a list whose first token is at `first`. `rank` counts the calls that this
/// token had before this one, and `plus` what the shader adds to a word of a place.
pub fn origin(
    tag: Tag,
    bound: Bound,
    [low, high]: [u64; 2],
    [own, first]: [u64; 2],
    rank: usize,
    plus: Option<u64>,
) -> Origin {
    match bound.kind {
        // A word of a piece has its place by where it is: it must hold that one.
        Kind::Kept { first: from, each } => {
            let start = bound.start / 4;
            let places = [low, high - 1].map(|word| held_at(start, each, from, word));
            let held = match tag {
                Tag::Made { place, .. } => place,
                Tag::Kept { base, each, first } => held_at(base, each, first, low),
                _ => return Origin::Other,
            };
            match tag {
                _ if held != places[0] => Origin::Other,
                _ if places[1] < own => Origin::Past,
                Tag::Made { by, .. } if places[0] == own => Origin::Own(by),
                _ => Origin::Other,
            }
        }
        Kind::Memory => match tag {
            Tag::Memory if own == first => Origin::Previous,
            Tag::Made { place, by } if place + 1 == own && by == rank => Origin::Previous,
            _ => Origin::Other,
        },
        _ => match tag {
            Tag::Made { place, by } if place == own => Origin::Own(by),
            Tag::Stands { closed: true, .. } => Origin::Closed,
            Tag::Stands { place, by, .. } if place == own => Origin::Own(by),
            Tag::Place(place) if plus.is_some_and(|plus| place + plus == own) => Origin::Host,
            Tag::Ids { base } if high == low + 1 && low - base == own => Origin::Host,
            Tag::Angles { base, each, first }
                if [low, high - 1].map(|word| held_at(base, each, first, word)) == [own; 2] =>
            {
                Origin::Host
            }
            Tag::Fault | Tag::End(_) | Tag::Start(_) | Tag::Count(_) => Origin::Host,
            _ => Origin::Other,
        },
    }
}
