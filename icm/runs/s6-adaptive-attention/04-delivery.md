# TG-012 · Local experiment ready for review

`feature/tg-012-adaptive-attention` starts at `90ec084` on the local
profiling branch. The [implementation](02-implementation.md) and
[results](03-validation.md) are ready for separate review after that
parent. No new pull request, push or release. The compiled demo and
interactive report are local outputs. The default engine, README and
its progress automation are unchanged.

The selected threshold is correct on the tested traces but not the
fastest choice for the long Intel case. Keep it optional. Next compare
fixed sharing and earlier transitions in a single worker, using input
lengths excluded from tuning and checking full request duration,
transition scores and temperature over repeated sessions. Do not select
an ARM policy from these desktop measurements.
