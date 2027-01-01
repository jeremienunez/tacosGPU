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
