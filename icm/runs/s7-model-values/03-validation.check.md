fail: scenario L19, the hosted runners and an ARM64 build have not run

Every check that could run on the desk computer passed, and each is in the
[record](03-validation.md): the Rust tests, the linter, the 49 Python steps of the hosted
workflow, the web modules, and five of the six scenarios, each seen failing on the baseline first.

L19 has no result: its run on a processor alone was stopped on the owner's word. A context
past 2,048 positions is accepted, planned and refused for its memory as the scenarios say,
but no generation there was compared with the reference.

The acceptance of the scope asks for the hosted runners and an ARM64 build. Neither ran: the
branch is local by the owner's word. This gate stays failed until the branch is pushed and its
workflow passes.
