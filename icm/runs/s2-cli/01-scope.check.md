pass

The [scope](01-scope.md) ties L01–L05 to the existing public API and
the pinned inputs. The plain text in `token_ids.tsv` and the two messages
in `conversation_tokens.tsv` agree with the JSON sources. The input IDs
agree with `reference_outputs.tsv` in both cases. The 15-token prompt has
eight expected additions. The 33-token chat leaves one slot at context 34
for 10331, followed by EOS. These counts also fix the boundary cases.

On Linux x86-64 at `295fc9d`, Rust 1.81.0 ran
`cargo test --workspace --locked --offline` with 102 passed and 10 ignored.
Python 3.12.14 passed `python3 scripts/check_oracle.py`,
`python3 scripts/generation_scores.py --check`,
`python3 scripts/tests/test_workflow_paths.py` and
`python3 scripts/tests/test_model_text_commands.py`. The pinned model ran
in [CI](https://github.com/jeremienunez/tacosGPU/actions/runs/52108020731).

After adding L01–L05, `python3 scripts/check_bdd.py` found 101 mapped tests
and 16 planned scenarios. `python3 scripts/check_icm.py`,
`python3 scripts/check_layout.py` and `git diff --cached --check` passed.

Only the scope is complete. The CLI, its five tests, the independent logit
comparison and the device run are still pending.
