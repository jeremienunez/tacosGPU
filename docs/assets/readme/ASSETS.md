# TacosGPU · FOLD / Dessau

The [project page](../../../README.md) keeps the illustrated panels in this folder. The marks and
wordmarks are vector outlines of the selected FOLD / Dessau design.
Use the ink version on light backgrounds and ivory on dark ones.
The PNG panels use Jost Bold, DM Sans and DM Mono. The [banners](#banners) use
Gabarito and Figtree, like the [home page](../../WEB.md). GitHub handles the body text.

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
| Progress | [Planned sprints](../../PO.md) and [current work](../../../TODO.md#current-work) |
| Evidence | [S08 recorded scores](../../SESSION.md#on-the-real-file) and [cache size](../../GENERATION.md) |
| Architecture | [Greedy loop](../../GENERATION.md) and [streaming command](../../CLI.md) |
| Memory | [File size](../../MODEL.md) plus [cache formula](../../SESSION.md). Runtime overhead is additional. |

The [CI badge](../../../.github/workflows/ci.yml) follows the main
branch. The other five badges use Shields.io with the existing palette.
The Rust version comes from the [workspace](../../../Cargo.toml), like the other
[figures of the README](../../README_FACTS.md).
Link the platform badges to the relevant guides. They identify available
paths, without promising compatibility on every device.

The [roadmap workflow](../../../.github/workflows/roadmap.yml) publishes
the desktop and mobile SVGs from the [weighted backlog](../../../TODO.md).
Keep both live URLs in the README and TODO. The local SVGs are previews.
See [how the progress bar works](../../ROADMAP_STATUS.md) before editing.

Before changing a figure, check the linked record. Keep the full
design archive, fonts and review mockups outside the runtime repository.

## Banners

Each folder of [banners](banners/) holds one drawing in four files: `light`, `dark`
and their `-mobile` versions, for widths up to 600 px. The README picks one with
`<picture>`, and `light.svg` is the fallback. They add the signs of the home page to
the palette above: an arch is 1, a bowl is 0, least significant bit on top.

| Banner | What moves | Source of truth |
| --- | --- | --- |
| [hero](banners/hero/light.svg) | One byte after the other, once, 2.9 s | [Q1_0 block layout](../../../crates/tacosgpu-core/src/q1.rs) |
| [answer](banners/answer/light.svg) | The prompt, then its continuation, once, 2.8 s | [L03](../../../features/cli.feature) and [file size](../../MODEL.md) |
| [doors](banners/door-start/light.svg) | Nothing. Each is a link | Headings of the README and the page online |
| [race](banners/race/light.svg) | One sign per token at the measured instant, every 12 s | [OnePlus baseline](../../../research/baseline/README.md) |
| [measurements](banners/measurements/light.svg) | Nothing | [OnePlus baseline](../../../research/baseline/README.md) |
| [family](banners/family/light.svg) | The arches rise, once, 1 s | [Admitted files](../../../crates/tacosgpu-cli/src/admitted.rs) for the areas, [menu of the page](../../../web/site/models.mjs) for the colours |
| [wall](banners/wall/light.svg) | The mark lights up, once, 2.2 s | The sentence of the project, in bits |
| [steps](banners/steps/light.svg) | One sign on each arch hops and turns over, every 9 s | Steps of the Quick start |
| [dance](banners/dance/light.svg), [fight](banners/fight/light.svg), [bounce](banners/bounce/light.svg), [hide](banners/hide/light.svg), [knock](banners/knock/light.svg), [squeeze](banners/squeeze/light.svg), [copy](banners/copy/light.svg), [leapfrog](banners/leapfrog/light.svg), [tower](banners/tower/light.svg), [bow](banners/bow/light.svg) | n and u act before each section, every 9 s, and rest at least four tenths of it | None, they show no figure |
| [engine](banners/engine/light.svg), [rust](banners/rust/light.svg), [start](banners/start/light.svg), [path](banners/path/light.svg), [memory](banners/memory/light.svg), [proof](banners/proof/light.svg), [pull-request](banners/pull-request/light.svg) | The arches rise, once, under 1 s | The pages of [docs](../../README.md) that each section links. Their figures are checked with the text of the image |
| [fold](banners/fold/light.svg), [unfolded](banners/unfolded/light.svg) | The signs, once, when opened | [Q1_0 block layout](../../../crates/tacosgpu-core/src/q1.rs). F32 is 128 × 4 bytes |

- An image in a README runs no script and loads no other file. Letters are outlines
  and the motion is CSS. With reduced motion, each file shows its last frame.
- Colours and durations are custom properties at the top of each file, with the
  values of the page's [tokens](../../../web/site/tokens/).
- When a measurement changes, change the drawing, its `<desc>` and the text table
  together. The [checks](../../../web/tests/readme-banners.mjs) read the source again.
