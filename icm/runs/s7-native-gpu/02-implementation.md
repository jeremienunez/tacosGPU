# What the first slice adds

| File | What it holds |
| :--- | :--- |
| [table.rs](../../../crates/tacosgpu-core/src/settings/table.rs) | the row `backend`, absent when nobody gives it |
| [default.settings](../../../crates/tacosgpu-cli/default.settings) | `backend=cpu` |
| [backend.rs](../../../crates/tacosgpu-cli/src/backend.rs) | what this program refuses. Both paths of the command ask it first, before a file is opened |
| [usual_build.rs](../../../crates/tacosgpu-cli/tests/usual_build.rs) | W103: the crates of the lock, and the refusal |
| [check_dependencies.py](../../../scripts/check_dependencies.py) | the manifests and the locks that Git knows |

A Rust caller of the core may give the setting and is not asked for it: it chooses what computes by
what it calls. The web module keeps its own words, and refuses this one among the settings of a
model.

The refusal stands in one function. The native program will hand its card to the command there.

## The program

| File | What it holds |
| :--- | :--- |
| [card/](../../../crates/tacosgpu-native/src/card/mod.rs) | the driver: `found` finds a card and opens it, `limits` reads what it offers, `buffers` and `programs` keep what it holds, `flights` what it still computes, `waiting` waits for it, `driver` tells why it stopped |
| [main.rs](../../../crates/tacosgpu-native/src/main.rs) | the program: the command, with that card |
| [card/](../../../crates/tacosgpu-cli/src/card/mod.rs) of the command | one answer on any card: the file, the choices, the plan, the tokens, and the reasons in the words of the options |
| [rules.rs](../../../crates/tacosgpu-cli/src/hybrid/rules.rs) | what the settings may ask of a file together, the same on both paths |
| [judge.rs](../../../crates/tacosgpu-native/tests/judge.rs) | the proofs on the cards of the machine. It has its own `main`, so that a missing card is ignored and not passed |
| [on_a_card.rs](../../../crates/tacosgpu-cli/tests/on_a_card.rs) | the command on the simulated card of `tacosgpu-gpu`, whose tokens are never those of the processor |
| [native_requests.py](../../../scripts/native_requests.py) | recorded requests on a published file, with the rules of the page |

The driver asks for each buffer under an error scope, so a refusal leaves the card usable. When a
card is lost, `wgpu` may first say something else: that a buffer is not mapped, or that nothing was
sent. The driver asks the card itself before it gives a reason.

`check_bdd.py` knows a third kind of proof, `@carte`: the judge says `passed("...")` once the steps
passed on a graphics card.
