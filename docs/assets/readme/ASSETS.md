# TacosGPU · FOLD / Dessau

The [project page](../../../README.md) uses local files. The marks and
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

The progress bar shows the current sprint and the target sprint for
the web MVP. Update both `progress.svg` and `progress-mobile.svg`, the
text alternatives in the README and TODO, and the roadmap when either
sprint changes. Earlier positions show sequence, not gate acceptance.

Before changing a figure, check the linked record. Keep the full
design archive, fonts and review mockups outside the runtime repository.
