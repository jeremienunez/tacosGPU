//! Refusals of a setting request before the model is opened.
use super::kinds::SettingKind;
use super::table::setting;
use core::fmt::{self, Display, Formatter};

/// Why a setting request is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingRefusal {
    /// The name is not in the table.
    Unknown,
    /// The setting was given more than once.
    Repeated {
        /// The setting name.
        name: &'static str,
    },
    /// The setting expects a value.
    NoValue {
        /// The setting name.
        name: &'static str,
    },
    /// The value has another kind than the setting.
    NotOfKind {
        /// The setting name.
        name: &'static str,
    },
    /// A choice is not one of its offered texts.
    NotOffered {
        /// The setting name.
        name: &'static str,
        /// The offered texts.
        offered: &'static [&'static str],
    },
    /// A required setting is absent.
    Missing {
        /// The setting name.
        name: &'static str,
    },
    /// A count is outside its bounds.
    OutOfBounds {
        /// The setting name.
        name: &'static str,
        /// The low bound.
        low: u64,
        /// The high bound.
        high: u64,
    },
    /// Two settings cannot be given together.
    Contradiction {
        /// The first setting name.
        first: &'static str,
        /// The second setting name.
        second: &'static str,
    },
    /// One setting needs another.
    Requires {
        /// The setting name.
        name: &'static str,
        /// The needed setting name.
        needs: &'static str,
    },
}
impl Display for SettingRefusal {
    /// One line, which never quotes what was given: a name of the table, and
    /// what the setting expects.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Unknown => f.write_str("unknown or misplaced argument"),
            Self::Repeated { name } => write!(f, "--{name}: repeated argument"),
            Self::NoValue { name } | Self::NotOfKind { name } => {
                write!(f, "--{name}: ")?;
                match setting(name).map(|item| item.kind) {
                    Some(SettingKind::Switch) => f.write_str("takes no value"),
                    Some(SettingKind::Count) => f.write_str("expected an unsigned decimal integer"),
                    Some(SettingKind::Text) => f.write_str("expected a file path"),
                    Some(SettingKind::Choice(offered)) => one_of(f, offered),
                    None => f.write_str("expected a value"),
                }
            }
            Self::NotOffered { name, offered } => {
                write!(f, "--{name}: ")?;
                one_of(f, offered)
            }
            Self::Missing { name } => write!(f, "missing --{name}"),
            Self::OutOfBounds { name, low, high } if high == u64::MAX => {
                write!(f, "expected --{name} {low} or more")
            }
            Self::OutOfBounds { name, low, high } => {
                write!(f, "expected --{name} {low}..={high}")
            }
            Self::Contradiction { first, second } => {
                write!(f, "--{first} cannot be combined with --{second}")
            }
            Self::Requires { name, needs } => write!(f, "--{name} requires --{needs}"),
        }
    }
}

/// `expected a|b`: the texts that a choice takes.
fn one_of(f: &mut Formatter<'_>, offered: &[&str]) -> fmt::Result {
    f.write_str("expected ")?;
    for (place, item) in offered.iter().enumerate() {
        if place != 0 {
            f.write_str("|")?;
        }
        f.write_str(item)?;
    }
    Ok(())
}
