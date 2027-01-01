# TG-013 · The command line is ready for its pull request

Branch `feature/tg-013-default-config` starts at `6ac0dc3`, the head of `main`. The
[scope](01-scope.md) and the failing tests precede the [implementation](02-implementation.md).
[Validation](03-validation.md) gives the results and what was not run. The BDD matrix, the
[guide of the command line](../../../docs/CLI.md), the [memory page](../../../docs/MEMORY.md),
the backlog and the changelog say the same.

This record covers the prepared slice. The pull request and its GitHub checks record
publication and merge. The merge into `main` is the owner's.

A Rust caller changes one thing for a hybrid file: it gives the activation rule and its group.
The changelog says so.

Next task: on `feature/tg-013-file-capacities`, which starts from this branch, count the places
of the directory and the longest token in the file, and let the web module answer from the file
as the command line does.
