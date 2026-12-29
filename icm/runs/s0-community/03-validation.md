# TG-003 · Community checks on 2026-12-29

Checked `44481fa` against `1886705` on Linux x86-64 with Python 3.14.4,
Rust 1.100.1 and Node 24.15.0. No inference or device campaign.

## Contributor paths

- Parsed [report.yml](../../../.github/ISSUE_TEMPLATE/report.yml) with
  PyYAML and validated it using Python jsonschema with the
  [GitHub issue forms schema](https://www.schemastore.org/github-issue-forms.json)
  (SHA-256 `1ec47cf797e35bcd46d406b1766e82d494daa8fdcf226a2d70b3e51b6cfc1f84`).
  No dependency was added to the project.
- Checked for duplicate IDs and labels. The required fields are
  `category`, `outcome` and `example`. A documentation example with
  only those fields and a regression example with environment and timings
  both satisfied the local check. An empty example failed it.
- Checked local file targets and new section links, including reporting
  a concern. Compared the guide from “Branch names” onward with the base
  byte for byte. Verified that GitHub Issues is enabled. No public issue
  was created. GitHub's live form still needs a check after merge.

## Repository checks

The [stage baseline](../../03_validation/CONTEXT.md) passed. This includes
the commands in the [guide](../../../CONTRIBUTING.md#local-checks),
the workspace release build, wasm32 check and WASI tests. The workspace
had 130 passes and 23 ignored. WASI had 110 passes and 11 ignored.
All six `python3 scripts/tests/test_roadmap.py` checks passed.
`python3 scripts/roadmap_status.py --output <temporary-directory>`
gave 100/138. Both SVGs matched the published files at `f677a0c`.
