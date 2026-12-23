# TacosGPU — agent entry point

TacosGPU is a Rust-first, edge-first language model inference engine. The priority
is correctness, bounded memory and measured performance on small ARM devices and browsers.

## Before editing

1. Read [CONTEXT.md](CONTEXT.md) for routing and [TODO.md](TODO.md) for priorities.
2. Read the newest relevant entry in [CHANGELOG.md](CHANGELOG.md) for handoff.
3. Read [engineering rules](icm/_shared/engineering.md).
4. Read [ICM workflow](icm/CONTEXT.md) and [active work](icm/active.md).
5. Load only the relevant requirements, scenario, code and stage contract.
   The PO is authoritative for scope; Gherkin defines acceptance.

## Working rules

- Use the four ICM stages: scope → implementation → validation → delivery.
- Keep the dependency-free, allocation-conscious `no_std` core; correctness first.
- Do not silently mark unexecuted tests, unsupported targets or speedups as verified.
- Keep scenario IDs stable, tests deterministic and performance comparisons fair.
- Do not commit credentials, model weights, raw prompts or large run artifacts.
- Do not rewrite unrelated code or introduce dependencies without justification.

## Mathematical and R&D reports

Prefer LaTeX with BibTeX for the full report and a linked Markdown synopsis for
GitHub. Use the [edge study](research/edge/paper/) as a working example. Include
a reproducible PDF build, source data for figures and tables, and primary sources.
Separate device measurements, numerical simulations, assumptions and limitations.
Keep the PDF as a build artifact and the editable sources in the repository.

## Before handing off

Run applicable checks in the stage contract. Record commands, results, environment
and limitations. If unavailable, state that explicitly and leave the gate open.
Update TODO, BDD status (if affected), and prepend a concise CHANGELOG entry.
Update the active run and its gate records. Leave the next agent one concrete next action.
