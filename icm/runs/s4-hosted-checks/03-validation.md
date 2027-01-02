# One script for each group of checks: what ran

On 2027-01-02, at commit `4559a8b`. At home: Linux x86-64, Rust 1.100.1, an Intel Arrow Lake card.

| Check | Where | Result |
| :--- | :--- | :--- |
| Every script of [ci/](../../../ci/README.md), each called by its job | [Hosted run](https://github.com/jeremienunez/tacosGPU/actions/runs/53273398199), x86-64 and ARM | Pass, nine jobs, the longest in 9 min 10 s |
| The home page, built and tested | [Hosted run](https://github.com/jeremienunez/tacosGPU/actions/runs/53273398210) | Pass |
| `ci/repository-rules.sh`, the lints of the workspace and of the native crate, the tests of its library | At home | Pass |
| The guard of the models over the workflows and the scripts | Both | Pass |
| A prompt without room on the card, then another one on the same model | The tests of the web module, on a card that the test imitates | Pass |

Not shown:

- No real card was lost: the sentence of the native program for a lost card has no test.
- `ci/web-types/check.sh` ran on the hosted machines only: it needs the network.
- The hosted machines have no graphics card. The proofs of a card are run by hand.
