# The conversation of the hybrid models, delivery · 2027-01-01

Delivered from `feature/tg-013-hybrid-conversation`, with `main` at `a62eefc` merged into it. What
each part holds is in [the implementation](02-implementation.md), and what was run in
[the validation](03-validation.md).

For a caller of the web module: `generate` takes `think`, a result has `thinking` beside `text`, and
each token says its `part`. A caller that gives the past turns back must give `thinking` with each
answer. Without it the field is empty, and nothing fails.

## Next

The home page opens the 2B, the 4B and the 9B with this conversation, on
`feature/tg-013-site-hybrids`. The command line holds it too, on
`feature/tg-013-conversation-command`: `--turns` and `--think`, described in
[its guide](../../../docs/CLI.md#hold-a-conversation-of-several-turns). This closes the run.
