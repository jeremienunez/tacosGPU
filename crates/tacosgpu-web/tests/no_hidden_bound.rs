//! No bound of ours in the budget nor in a request: the card and the context alone refuse. The card
//! is the strict one of the GPU crate, and the long answer comes from an executor that computes
//! nothing.
#[path = "support/known.rs"]
mod known;
#[path = "support/readable.rs"]
mod readable;
#[path = "support/small.rs"]
mod small;
#[path = "../../tacosgpu-gpu/tests/support/small_files.rs"]
#[allow(dead_code)]
mod small_files;

use known::Known;
use small::heard::Heard;
use small::Small;
use small_files::{offer, opened, script, HYBRIDS};
use tacosgpu_gpu::{PlanRefusal, Trouble};
use tacosgpu_web::answer::{Book, Desk};
use tacosgpu_web::prompt::Input;
use tacosgpu_web::served::Asked;
use tacosgpu_web::settings::{Backend, Settings};
use tacosgpu_web::{Failure, Refusal, Stop};

/// What a page gives to a card, without a budget. The file answers for the context.
const GIVEN: &str = "activation=int8\nactivation-group=32\nsteps=4\nlanes=16\nkv-format=f32\n\
    kv-home=card\nplacement=card\n";
/// What the word of a request could hold before: 17 bits of bytes, then 14 bits of tokens.
const FORMER_BYTES: usize = (1 << 17) - 1;
const FORMER_QUOTA: usize = (1 << 14) - 1;

#[test]
fn bdd_w111_web_no_hidden_bound() {
    for name in HYBRIDS {
        // Étant donné le backend WebGPU et un contexte que la carte tient
        let book = Book::keep(readable::hybrid(name)).unwrap();
        let model = book.model();
        let open = |budget: Option<u64>| {
            let budget = budget.map(|bytes| format!("gpu-budget-bytes={bytes}\n"));
            let lines = GIVEN.to_owned() + &budget.unwrap_or_default();
            let given = Settings::read(lines.as_bytes(), Backend::Card).unwrap();
            let settled = given.settle(name, book.limits()).unwrap();
            let choices = settled.choices(model.blocks()).unwrap();
            assert_eq!(choices.context, model.context(), "{name}: the whole context");
            let (loading, seen) = opened(&book.gguf, &*model, &choices, &offer(), script(&*model));
            let taken = seen.borrow().buffers.len();
            (loading.map(|_| ()), taken)
        };
        // Quand je ne donne pas de budget, puis un budget au-delà d'un entier de 32 bits, puis un
        // budget plus petit que le contexte entier demandé
        // Alors les deux premiers sont admis
        for budget in [None, Some(1 << 32), Some((1 << 32) + 1), Some(u64::MAX)] {
            let (loading, taken) = open(budget);
            assert!(loading.is_ok() && taken > 0, "{name}: {budget:?}: {loading:?}");
        }
        // et le troisième refusé avec les deux montants avant tout tampon
        let needed = match open(Some(1)) {
            (Err(Trouble::Plan(PlanRefusal::Budget { needed, given: 1 })), 0) => needed,
            other => panic!("{name}: {other:?}"),
        };
        let (short, taken) = open(Some(needed - 1));
        let refusal = Refusal::from(short.unwrap_err());
        let why = (refusal.code, refusal.setting, taken);
        assert_eq!(why, (Failure::InsufficientMemory, Some("gpu-budget-bytes"), 0), "{name}");
        let amounts = [needed, needed - 1].map(|amount| amount.to_string());
        assert!(amounts.iter().all(|amount| refusal.says.contains(amount)), "{refusal}");
        assert!(open(Some(needed)).0.is_ok(), "{name}: the exact budget");
    }

    // Et un prompt et un quota plus grands que ce que l'ancienne demande pouvait ranger sont servis
    let (bytes, quota) = (FORMER_BYTES + 1, FORMER_QUOTA + 1);
    let context = bytes + quota;
    let book = Book::keep(Small::new().declaring(context as u32).bytes()).unwrap();
    let settled =
        Settings::read(b"kv-format=f32", Backend::Card).unwrap().settle("small", book.limits());
    let mut desk = Desk::open(book, &settled.unwrap()).unwrap();
    let choices = vec![u32::from(b'b'); quota + 1];
    let mut known = Known::new(context as u64, 600, &choices, &[64]);
    let (text, ids) = ("a ".repeat(bytes / 2), vec!["599"; bytes].join(","));
    assert_eq!(text.len(), bytes);
    for (input, prompt) in [(Input::Text, &text), (Input::Ids, &ids)] {
        // The quota is the whole room, then one token more: the context ends that one.
        for (quota, stop) in [(quota, Stop::Limit), (quota + 1, Stop::Context)] {
            let heard = Heard::all();
            let asked = Asked { input, bytes: prompt.as_bytes(), quota: Some(quota as u64) };
            assert_eq!(desk.answer(&mut known, &asked, &heard), Ok(stop), "{input:?}");
            assert_eq!(heard.prompts.take(), [bytes], "{input:?}");
            assert_eq!(heard.ids.borrow().len(), FORMER_QUOTA + 1, "{input:?}");
            let (received, most) = known.started.last().expect("a prompt");
            assert_eq!((received.len(), *most), (bytes, quota), "{input:?}");
        }
    }
}
