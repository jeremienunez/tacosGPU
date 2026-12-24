pass

Scope review, 2026-12-24: the slice is the next action named by the delivery
record of the previous run and the first open task of the [TODO](../../../TODO.md)
that does not wait on the owner. Its inputs are in the repository and its
baseline was measured before any change: five unformatted files, no Clippy
warning with 1.95.0, no CI job at the declared minimum version.

The acceptance needs no new scenario. Each claim has a mechanical proof, and
each new check must be seen failing before it is trusted.

Decisions taken here, open to the owner's correction:

- The `lint` job uses the toolchain of the runner, as every other job does,
  with warnings as errors. A new Rust release can add a lint and turn the job
  red on an unrelated change. The other choice is to pin a version for that
  job and raise it by hand.
- The `minimum-rust` job tests with 1.81.0 on x86-64 only. It does not lint
  or format with that version.
- The two research files over 200 lines are left to a second slice, with the
  evidence of their own workflows.
- Formatting is the output of `rustfmt` as configured. No line is arranged
  by hand to shorten the diff.

No code or runtime success is implied by this gate.
