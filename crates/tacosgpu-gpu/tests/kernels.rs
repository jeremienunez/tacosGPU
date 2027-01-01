//! What every kernel of a plan keeps to, whatever its model: one contract for all of them.
#[path = "support/pinned_models.rs"]
#[allow(dead_code)]
mod pinned_models;
#[path = "support/plan_record.rs"]
#[allow(dead_code)]
mod plan_record;
#[path = "support/shader.rs"]
#[allow(dead_code)]
mod shader;

use pinned_models::{card, choices, models, with};
use plan_record::DENSE;
use std::collections::BTreeMap;
use std::path::Path;
use tacosgpu_gpu::{Access, Call, Choices, Constant, Held, Limit, Plan};

/// Gives `check` the plan of each model, for the whole context of its file.
fn each(models: impl IntoIterator<Item = &'static str>, check: impl Fn(&str, &Plan)) {
    for name in models {
        with(name, |model| {
            let plan = Plan::new(model, &choices(model, model.context()), &card());
            check(name, &plan.unwrap_or_else(|refusal| panic!("{name}: {refusal}")));
        });
    }
}

#[test]
fn a_kernel_has_one_name_and_each_name_one_kernel() {
    each(models(), |model, plan| {
        let kernels = plan.pipelines();
        for (at, kernel) in kernels.iter().enumerate() {
            let twice = kernels[..at].iter().any(|other| other.name == kernel.name);
            assert!(!twice, "{model}: two kernels are named {}", kernel.name);
            assert!(plan.work().calls().any(|call| call.pipeline == at), "{model}: {kernel:?}");
        }
    });
}

#[test]
fn a_call_has_groups_that_the_card_takes() {
    let most = Limit::GroupsOnAxis.guaranteed();
    each(models(), |model, plan| {
        for call in plan.work().calls() {
            let name = &plan.pipelines()[call.pipeline].name;
            let fits = call.groups.iter().all(|&count| (1..=most).contains(&u64::from(count)));
            assert!(fits, "{model}: {name} runs on {:?} groups", call.groups);
        }
    });
}

#[test]
fn a_call_is_given_one_thing_for_each_binding_and_nothing_twice() {
    each(models(), |model, plan| {
        for Call { pipeline, held, .. } in plan.work().calls() {
            let kernel = &plan.pipelines()[*pipeline];
            assert_eq!(kernel.slots.len(), held.len(), "{model}: {}", kernel.name);
            for (at, one) in held.iter().enumerate() {
                assert!(
                    !held[..at].contains(one),
                    "{model}: {} is given {one:?} twice",
                    kernel.name
                );
                let known = match *one {
                    Held::Buffer(buffer) => buffer < plan.buffers().len(),
                    Held::Zone { buffer, zone } => zone < plan.buffers()[buffer].zones.len(),
                    Held::Piece { block, .. } => plan.places().blocks.contains(&block),
                };
                assert!(known, "{model}: {} is given {one:?}, which the plan has not", kernel.name);
            }
        }
    });
}

/// The object and its shader were written apart: the constants, the bindings and how they are
/// used, the lanes and the memory of a group are the same on both sides. The shader gives no
/// constant a value of its own.
#[cfg_attr(target_os = "wasi", ignore = "WASI gives no folder, and the shaders are in one")]
#[test]
fn bdd_w131_shader_constants() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("kernels");
    let apart = |name| {
        with(name, |model| {
            let choices = Choices { separate: true, ..choices(model, model.context()) };
            Plan::new(model, &choices, &card()).expect("its plan")
        })
    };
    for name in models() {
        // Bound as written, a shader changes nowhere else: its lines are as many, and its text
        // comes back once the accesses do.
        for kernel in apart(name).pipelines() {
            let (own, text) = (kernel.source(), kernel.entry.shader.text);
            let bound = shader::entries(&own)[kernel.entry.name].bindings.clone();
            let slots = kernel.slots.iter().map(|one| (one.binding, one.access == Access::Write));
            assert_eq!(bound, slots.collect(), "{name}: {}", kernel.name);
            let plain = |text: &str| text.replace("<storage, read_write>", "<storage, read>");
            assert_eq!(plain(&own), plain(text), "{name}: {}", kernel.name);
        }
    }
    each(models(), |model, plan| {
        for kernel in plan.pipelines() {
            let (name, file) =
                (&kernel.name, folder.join(kernel.entry.shader.file).with_extension("wgsl"));
            let source = std::fs::read_to_string(&file).unwrap_or_else(|_| panic!("no {file:?}"));
            assert_eq!(source, kernel.entry.shader.text, "{model}: {name} carries another text");
            let entries = shader::entries(&source);
            let entry = entries.get(kernel.entry.name);
            let entry =
                entry.unwrap_or_else(|| panic!("{model}: {file:?} has no entry for {name}"));
            let slots =
                kernel.slots.iter().map(|slot| (slot.binding, slot.access == Access::Write));
            let mut slots = slots.collect::<BTreeMap<_, _>>();
            if model == DENSE {
                // All that changes is bound as written there, even where the shader only reads:
                // `bdd_w126_no_alias` holds the plan to that.
                for (binding, written) in &mut slots {
                    *written &= entry.bindings.get(binding) == Some(&true);
                }
            }
            assert_eq!(slots, entry.bindings, "{model}: {name}");
            let sort = |value: &Constant| match value {
                Constant::Count(_) => "u32",
                Constant::Float(_) => "f32",
            };
            let given = kernel.constants.iter().map(|(name, value)| (*name, sort(value)));
            let open =
                entry.constants.iter().map(|(name, (sort, _))| (name.as_str(), sort.as_str()));
            assert_eq!(given.collect::<BTreeMap<_, _>>(), open.collect(), "{model}: {name}");
            let valued = entry.constants.iter().find(|(_, (_, valued))| *valued);
            assert_eq!(valued, None, "{model}: {name}, a constant has a value in the shader");
            // What a card compiles says how the plan binds each thing, whatever the caller chose.
            let compiled = shader::entries(&kernel.source());
            let bound = kernel.slots.iter().map(|one| (one.binding, one.access == Access::Write));
            let bound = bound.collect::<BTreeMap<_, _>>();
            assert_eq!(compiled[kernel.entry.name].bindings, bound, "{model}: {name}");
            let value = |name: &str| {
                kernel.constants.iter().find_map(|(other, value)| match value {
                    Constant::Count(count) if *other == name => Some(*count),
                    _ => None,
                })
            };
            assert_eq!(entry.count(&entry.lanes, &value), kernel.lanes, "{model}: {name}, lanes");
            assert_eq!(entry.memory(&value), kernel.memory, "{model}: {name}, memory");
        }
    });
}
