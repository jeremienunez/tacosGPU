# The setting `backend`, delivered

Branch `feature/tg-013-native-gpu` starts from the slice of the
[keys and values that follow a text](../s7-hybrid-engine/04-delivery.md). Its pull request targets
`main`, after that slice. The [scope](01-scope.md), the [implementation](02-implementation.md) and the
[validation](03-validation.md) follow. The [guide of the command](../../../docs/CLI.md#settings), the
table of the scenarios, the backlog and the changelog say the same.

For a person who types a command, nothing changes but one more option. A Rust caller of the core may
give the setting, and is not asked for it.

The merge is the owner's.

## The program

Branch `feature/tg-013-native-card` starts from the slice above, and its pull request targets `main`
after it. The [guide](../../../docs/NATIVE_CARD.md) says how to build the command with a graphics card,
what differs on one and what is refused. The [validation](03-validation.md#the-program) gives each proof.

For a person who keeps the usual program, nothing changes. The rest of the repository takes no crate from
elsewhere: `crates/tacosgpu-native` has its own lock.

Two things to know before a use:

- a ternary file on a card takes `--activation int8`, which must be written;
- `steps` and `lanes` of the plan stand in `crates/tacosgpu-cli/card.settings`, and are not options yet.

The merge is the owner's.

Next task: the formats of the keys and values.
