# Implementation

TODO markers cover selected evidence deliverables, including owner decisions
and remaining S2–S6 tasks. Corrections, optional experiments and S7+ are
excluded. Python 3 standard library only: scripts/roadmap/tasks.py,
history.py, render.py and scripts/roadmap_status.py. The main and mobile SVGs
show weighted points and ETA; README and TODO link to the roadmap. The
roadmap workflow tests on PRs and publishes only two generated SVGs from
main on a dedicated output branch; it cannot force-push or update main.

The tests cover malformed/duplicate markers, unequal weights, reopening,
scope changes, incomplete observation, calendar dates, completion, XML,
first-parent merge history and publishing against a temporary bare remote.
The local initial render has no ETA (markers are new). See
[calculation contract](../../../docs/ROADMAP_STATUS.md).
