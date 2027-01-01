//! The keys and values of a text follow it: what the plan gives at each step.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;

use pinned_models::card;
use plan_record::{DENSE, HYBRIDS};
use std::collections::BTreeMap;
use tacosgpu_gpu::{Growth, Plan};

/// scripts/gpu_room.py writes it, and says what its lines hold.
const RECORD: &str = include_str!("records/room.tsv");

/// One step of a text, as the reference counts it.
#[derive(Debug, PartialEq, Eq)]
struct Step {
    places: u64,
    growth: Growth,
    total: u64,
}

/// The steps of each prompt of `model` in the record.
fn recorded(model: &str) -> BTreeMap<u64, Vec<Step>> {
    let mut steps = BTreeMap::<u64, Vec<Step>>::new();
    for line in RECORD.lines().filter(|line| line.starts_with(&format!("room\t{model}\t"))) {
        let named: BTreeMap<_, _> =
            line.split('\t').filter_map(|one| one.split_once('=')).collect();
        let count = |name: &str| named[name].parse::<u64>().expect("a count");
        let added = named["added"].split(',').map(|places| places.parse().expect("places"));
        let growth = Growth { added: added.collect(), copied: count("copied") };
        let step = Step { places: count("places"), growth, total: count("total") };
        steps.entry(count("prompt")).or_default().push(step);
    }
    assert!(!steps.is_empty(), "no line of {model}");
    steps
}

#[test]
fn bdd_w108_plan_grows_kv() {
    for name in [DENSE].into_iter().chain(HYBRIDS) {
        // Étant donné un modèle, le contexte que son fichier déclare et un texte qui s'allonge
        // jusqu'à le remplir
        pinned_models::with(name, |model| {
            let choices = pinned_models::choices(model, model.context());
            let plan = Plan::new(model, &choices, &card()).expect("a plan");
            let places = plan.places();
            for (prompt, steps) in recorded(name) {
                // Quand je demande le plan du départ, puis celui de chaque agrandissement
                let (mut pieces, mut room) = (Vec::<u64>::new(), 0);
                for step in &steps {
                    let asked = match room {
                        0 => places.least(prompt),
                        room => places.after(room, room + 1),
                    };
                    let growth = places.growth(&pieces, asked);
                    // Alors le départ prend la place du prompt, jamais celle de tout le contexte
                    // Et chaque agrandissement donne les tampons, les copies et le total de la
                    // référence Python, sans dépasser le contexte
                    // Et aucune constante de noyau ni aucun autre tampon ne change : le plan est le
                    // même, et ce total est celui de ses tampons et des places
                    let found = Step { places: asked, total: plan.with(asked).unwrap(), growth };
                    assert_eq!(&found, step, "{name}: from {prompt}, after {room}");
                    let Growth { mut added, copied } = found.growth;
                    if copied > 0 {
                        assert_eq!(pieces.pop(), Some(copied), "{name}: its last piece");
                        added[0] += copied;
                    }
                    pieces.extend(added);
                    assert!(pieces.iter().rev().skip(1).all(|&piece| piece == places.most));
                    assert_eq!(pieces.iter().sum::<u64>(), asked, "{name}");
                    room = asked;
                }
                assert_eq!(room, places.whole, "{name}: the whole context");
                let first = steps[0].places;
                assert!(first >= prompt && first < prompt + places.step, "{name}: {first}");
                // Et sans budget le plan dit ce que prend le départ, ce que coûte un token et ce
                // que prendrait tout le contexte
                let token = places.blocks.len() as u64 * places.bytes;
                assert_eq!(places.token(), token, "{name}");
                assert_eq!(plan.with(first).unwrap(), plan.fixed().unwrap() + first * token);
                assert_eq!(plan.whole(), plan.with(places.whole), "{name}");
            }
        });
    }
}
