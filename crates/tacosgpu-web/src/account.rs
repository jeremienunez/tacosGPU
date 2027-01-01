//! What the module says to its page of an end, in JSON.
use super::Refusal;
use std::fmt::Write;

/// A refusal: its kind, the setting to change when one is the cause, and the reason.
pub fn refused(refusal: &Refusal) -> String {
    let setting = refusal.setting.map_or_else(|| "null".to_owned(), quoted);
    let (code, says) = (quoted(refusal.code.name()), quoted(&refusal.says));
    format!(r#"{{"code":{code},"setting":{setting},"says":{says}}}"#)
}

/// A text as JSON writes it.
fn quoted(text: &str) -> String {
    let mut written = String::from('"');
    for letter in text.chars() {
        match letter {
            '"' | '\\' => written.extend(['\\', letter]),
            // Writing in a text never fails.
            _ if letter.is_control() => drop(write!(written, "\\u{:04x}", u32::from(letter))),
            _ => written.push(letter),
        }
    }
    written.push('"');
    written
}
