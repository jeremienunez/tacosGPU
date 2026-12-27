//! Scenario X01 of features/text.feature: the SHA-256 of some bytes.
//!
//! The engine knows a chat template by the SHA-256 of its text.
//! fixtures/text/fingerprints.tsv holds what the `hashlib` of Python gives
//! for 205 messages; the first three values below are the examples that NIST
//! gives for the standard, and no script of this repository wrote them.
use tacosgpu_core::{sha256, ChatTemplate};

const RECORD: &str = include_str!("../../../fixtures/text/fingerprints.tsv");
const MODEL_PAGE: &str = include_str!("../../../docs/MODEL.md");
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const LETTERS: &[u8] = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
const OF_LETTERS: &str = "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1";
const OF_MILLION: &str = "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0";

fn hexadecimal(digest: [u8; 32]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The message of a length, by the rule that the record states.
fn message(length: usize) -> Vec<u8> {
    (0..length).map(|place| ((131 * place + 89) % 256) as u8).collect()
}

#[test]
fn bdd_x01_fingerprint() {
    // Étant donné les exemples que le NIST donne pour la norme SHA-256, et le relevé écrit par la bibliothèque hashlib de Python
    let lines: Vec<Vec<&str>> = RECORD
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(lines[0], ["rule", "byte i of a message is (131 * i + 89) modulo 256"]);
    assert_eq!(lines[1], ["count", "messages", "205"]);

    // Quand je calcule l'empreinte de chaque message
    let found = |bytes: &[u8]| hexadecimal(sha256(bytes));

    // Alors le message vide, « abc » et le message de 56 lettres donnent les empreintes de la norme
    assert_eq!(found(b""), EMPTY);
    assert_eq!(found(b"abc"), ABC);
    assert_eq!((LETTERS.len(), found(LETTERS)), (56, OF_LETTERS.to_string()));

    // Et un million de lettres « a » donnent l'empreinte de la norme
    assert_eq!(found(&vec![b'a'; 1_000_000]), OF_MILLION);

    // Et chacun des 205 messages du relevé, de 0 à 200 octets puis de 1 000, 4 063, 65 536 et 100 000 octets, donne l'empreinte que hashlib a écrite
    let mut lengths = Vec::new();
    for line in &lines[2..] {
        let ["sha256", length, digest] = line[..] else { panic!("{line:?}") };
        let length: usize = length.parse().unwrap();
        assert_eq!(found(&message(length)), digest, "{length} bytes");
        lengths.push(length);
    }
    let stated: Vec<usize> = (0..=200).chain([1_000, 4_063, 65_536, 100_000]).collect();
    assert_eq!(lengths, stated);

    // Et l'empreinte que le moteur tient pour le gabarit du modèle figé est celle que la page du modèle épingle, pour 4 063 octets
    let pinned = hexadecimal(ChatTemplate::PinnedBonsai.fingerprint());
    let row = MODEL_PAGE.lines().find(|line| line.starts_with("| `chat_template.jinja` |"));
    let cells: Vec<&str> = row.expect("the row of the template").split(" | ").collect();
    assert_eq!(cells[3..], ["4,063", &format!("`{pinned}` |")[..]]);
    assert_eq!(pinned, "30a75d10e60b57e2f260420163dd59720dacf9f63b9a8de070d65dd80a7b30f7");
}
