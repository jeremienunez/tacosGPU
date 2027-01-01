//! The settings of the engine: one table, read by the command line, by the API and
//! by the worker.
//!
//! - `kinds`: what a setting is, and the value that an entry gives it.
//! - `table`: every setting.
//! - `pairs`: the settings that cannot or must go together.
//! - `request`: what an entry asks for, checked setting by setting.
//! - `resolved`: the settings of an accepted request, each with its value.
//! - `refusal`: why a request is refused; each names its setting.
mod kinds;
mod pairs;
mod refusal;
mod request;
mod resolved;
mod table;

pub use kinds::{Bound, Limits, Setting, SettingKind, Standing, Value};
pub use pairs::{CONTRADICTIONS, REQUIREMENTS};
pub use refusal::SettingRefusal;
pub use request::Request;
pub use resolved::Resolved;
pub use table::{setting, SETTINGS, SETTINGS_LEN};
