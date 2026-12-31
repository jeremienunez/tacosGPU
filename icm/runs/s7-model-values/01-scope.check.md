pass

Scope review, 2026-12-31. The owner gave the decision and its reason in his own words that day
and approved the change in advance; the scope adds nothing to it. The six scenarios state the
bound, the spelling and the two proofs that nothing else moved. The exclusions are named: the
web module, the GPU paths, the list of admitted files, the bounds of the benchmark programs.

Checked on the baseline `eee60f7` before any code: the directory of the 1.7B file declares
32,768 tokens, the hybrid path already resolves a request under the limits that it reads, and
the commands recorded in `fixtures/hybrid/dense_commands.tsv` hold three refusals that cite
2,048.

This gate says that the scope is coherent and can be acted on. It implies no code.

Second slice, the web module, 2026-12-31. The owner chose to go on with the run that day, and
during the slice said again that he wants no restriction on the side of the context: the scope
lists every bound of ours that limited it in the module, direct or not, and removes each. What
stays is named as a limit of the machine or as work of the GPU nodes. Checked on the baseline
`495a934` before any code: the tests of the web crate pass on the pinned file, and the module
refuses a context of 2,048 through its ceiling of 512 MiB.

Correction of pull request 73, 2026-12-31. The owner refused the two defaults that the slice
had named in the web crate. The scope now says that the module writes no value: the page
gives the context at creation and the quota with each request, and each is refused by its
name when it is missing. The table of the settings required both already. What the site and
the standalone page ask, and a default configuration of the command line, are named out of
scope.

Second correction of pull request 73, 2026-12-31. A review of pull requests 72 to 74 found that
the WebGPU variant, asked by name where JSPI is missing, let the processor stand in at a
context that its kernels do not hold. W96 already forbade it; the scenario gains one clause
that says so for every reason to fall back, with the same ID, and the scope names the two
cases that the tests hold. The fallback at the context of the kernels stays.
