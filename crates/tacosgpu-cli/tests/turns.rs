//! The lines in which `--turns` reads a conversation.
use tacosgpu_cli::Turns;
use tacosgpu_core::{Message, Role};

const TALK: &str =
    "system\tBe brief.\nuser\tWhy?\nthinking\tA\\tB\\n\nassistant\tC:\\\\n\\r\\nD\t.\n\
                    assistant\t\nuser\té <think>";

#[test]
fn a_conversation_is_read_line_by_line() {
    let wanted = [
        Message::new(Role::System, "Be brief."),
        Message::new(Role::User, "Why?"),
        Message::answer("A\tB\n", "C:\\n\r\nD\t."),
        Message::answer("", ""),
        Message::new(Role::User, "é <think>"),
    ];
    // With a line end after the last message, or without.
    for written in [TALK.to_owned(), format!("{TALK}\n")] {
        assert_eq!(Turns::read(written.as_bytes()).unwrap().messages(), wanted);
    }
}

#[test]
fn a_bad_line_is_refused_by_its_number_and_quotes_nothing() {
    let of = |rest: &str| format!("line 2 of the conversation{rest}");
    let known = of(": it starts by no system, user, assistant or thinking");
    let alone = of(", thinking: no assistant line right after it");
    let escape = |word| of(&format!(", {word}: a backslash is followed by none of n, t, r and \\"));
    for (line, reason) in [
        ("SECRET", of(": no tab")),
        ("", of(": no tab")),
        ("SECRET\ta", known.clone()),
        ("User\tSECRET", known.clone()),
        ("\tSECRET", known),
        ("user\tSECRET\\x", escape("user")),
        ("thinking\tSECRET\\", escape("thinking")),
        ("thinking\tSECRET", alone.clone()),
        ("thinking\tSECRET\nuser\ta", alone.clone()),
        ("thinking\tSECRET\nthinking\ta\nassistant\tb", alone),
    ] {
        for end in ["", "\n"] {
            let written = format!("user\tHello\n{line}{end}");
            // An empty last line is the end of the line before it.
            if (line, end) == ("", "") {
                continue;
            }
            assert_eq!(Turns::read(written.as_bytes()), Err(reason.clone()), "{written:?}");
        }
    }
    assert_eq!(Turns::read(&b""[..]), Err("empty input".into()));
    assert_eq!(Turns::read(&b"user\t\xff"[..]), Err("input is not UTF-8".into()));
}
