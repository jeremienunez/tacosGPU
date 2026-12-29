# TacosGPU · FOLD / Dessau

The [project page](../../../README.md) keeps the illustrated panels in this folder. The marks and
wordmarks are vector outlines of the selected FOLD / Dessau design.
Use the ink version on light backgrounds and ivory on dark ones.
The panels use Jost Bold, DM Sans and DM Mono. GitHub handles the body text.

| Colour | Hex |
| --- | --- |
| Sapin | `#17604F` |
| Encre | `#201E1B` |
| Cuivre | `#AB390B` |
| Ivoire | `#FCF4EC` |

Keep each desktop panel and its `-mobile` counterpart in sync. The README
selects the narrow artwork at viewport widths up to 600 px. The desktop
image is the fallback. Preserve the text alternatives and adjacent figures.

| Panel | Source of truth |
| --- | --- |
| Hero | [Q1_0 block layout](../../../crates/tacosgpu-core/src/q1.rs) |
| Progress | [Planned sprints](../../PO.md) and [current work](../../../TODO.md#current-work) |
| Evidence | [S08 recorded scores](../../SESSION.md#on-the-real-file) and [cache size](../../GENERATION.md) |
| Architecture | [Greedy loop](../../GENERATION.md) and [streaming command](../../CLI.md) |
| Memory | [File size](../../MODEL.md) plus [cache formula](../../SESSION.md). Runtime overhead is additional. |

The [CI badge](../../../.github/workflows/ci.yml) follows the main
branch. The other five badges use Shields.io with the existing palette.
Check the Rust version against the [workspace](../../../Cargo.toml).
Link the platform badges to the relevant guides. They identify available
paths, without promising compatibility on every device.

The [roadmap workflow](../../../.github/workflows/roadmap.yml) publishes
the desktop and mobile SVGs from the [weighted backlog](../../../TODO.md).
Keep both live URLs in the README and TODO. The local SVGs are previews.
See [how the progress bar works](../../ROADMAP_STATUS.md) before editing.

Before changing a figure, check the linked record. Keep the full
design archive, fonts and review mockups outside the runtime repository.
