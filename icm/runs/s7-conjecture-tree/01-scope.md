# TG-017 — the tree of conjectures becomes a check of the repository

## Requirements and baseline

The [tree of conjectures](../../../research/conjectures/README.md) writes each measurable claim of the
project with what it forbids, and a program tries to refute it on the measurements that the
repository records. It was built as a side study, outside Git. This slice makes it a part of
development: a check that runs on every push, a step of the scope and validation stages, and a
link to the scenarios that state a measured target.

It serves two rules that the repository already has. The [PO](../../../docs/PO.md) says that the message
"faster, lighter" requires comparative results for NFR-05 and NFR-06, and that the limits are
published otherwise (G4). The [agent entry point](../../../AGENTS.md) forbids marking a speedup as verified
when it is not. Today a person holds both rules by reading pages. The tree names NFR-01, NFR-02,
NFR-03, NFR-05, NFR-06 and NFR-07.

Baseline `2397380`, `origin/main` after pull request 71. Measured on 2026-12-31 on this
baseline, with the three study folders copied in:

- the tree reads 30 recorded files. 26 are on the baseline, byte for byte the files the verdicts
  were computed from. Four are not in Git: the two result files of the study's own trials,
  `research/magnitude/floors.csv` and `research/horizonkv/rounding.csv`;
- `python3 research/conjectures/falsify.py --check` passes: 65 conjectures, 20 refuted,
  5 contested, 13 untested, 27 standing; the root is contested;
- the code that gives the verdicts imports the standard library only. Its four test files pass
  under Python 3.10, 3.11 and 3.14. The hosted runners use Python 3.12, which was not tried;
- `check_icm.py`, `check_layout.py` and `check_bdd.py` pass (247 scenarios, 193 with a Rust test).

## Inputs

- The study: [guide](../../../research/conjectures/README.md), [findings](../../../research/conjectures/RESULTS.fr.md), [computed tree](../../../research/conjectures/ARBRE.fr.md),
  [rules of the trials](../../../research/conjectures/trials/criteria.md), `tree.json`, `verdicts.csv`.
- The two studies it reads: [Magnitude](../../../research/magnitude/RESULTS.fr.md) and [HorizonKV](../../../research/horizonkv/RESULTS.fr.md).
- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [planned scenarios](../../../features/roadmap.feature), [remaining evidence](../../../docs/DEVICES.md#remaining-evidence),
  [engineering rules](../../_shared/engineering.md), [layout rule](../../../CONTRIBUTING.md).
- The contracts of the [scope](../../01_scope/CONTEXT.md) and [validation](../../03_validation/CONTEXT.md) stages, the [template](../../_templates/work-item.md), the
  [hosted checks](../../../.github/workflows/ci.yml).
- [check_bdd.py](../../../scripts/check_bdd.py): `@implemented` means a Rust test of the same name. A scenario that a
  Python test checks stays `@planned` in the registry, and the matrix says where it passed, as
  [the README scenarios](../../../features/readme.feature) do.

## Scope

One slice, Python and pages only. No Rust code changes.

1. **The three studies enter Git.** Magnitude, HorizonKV and the tree, one commit each, with
   their rows in the context map, the backlog and the changelog.
2. **One check.** `python3 scripts/check_conjectures.py` fails, with one line that names the
   leaf, the file or the scenario, when:
   - a file that the tree reads changed and the verdicts were not computed again;
   - the root is refuted: a claim that the project keeps is contradicted by the record, and
     was not set aside with its lesson and the conjecture that replaces it;
   - a leaf names a scenario that `features/` does not hold;
   - the matrix says `Passed` for a scenario that a leaf names, while a leaf that bears on it
     is refuted, contested or untested;
   - the rule of a trial changed after it was recorded.
   A contested or untested leaf does not fail the check: it is a result, shown as it is.
3. **A leaf names its scenarios.** A new field `scenario` holds whole tags, such as `bdd_w03`.
   Proposed first links, to confirm leaf by leaf during implementation:

   | Scenario | Leaves | Why |
   |---|---|---|
   | `bdd_w03` | W3a, W3b, W3c, D2 | throughput against BitGPU per GPU; D2 is the sustained part |
   | `bdd_a02` | N8 | NEON against scalar and llama.cpp |
   | `bdd_t01` | D1 | thirty minutes, native |
   | `bdd_k01` | M1, M11 | quality of the Q8 cache apart from F32; measured peak memory |
   | `bdd_h01` | none | no leaf tests the 2B model: the recorded runs use other sizes |

4. **A rule written before the measure stays written.** Each trial leaf records the SHA-256 of
   its section of the rules file. A rule that proved badly chosen is replaced by a new trial
   under a new name, as the study already does.
5. **The hosted checks run it.** `ci.yml` gains the check and five test files: the four that
   exist for the verdicts and the cutting of passages, and the one of this slice. They need no package, no
   network and no model. The two test files of the passage search need numpy and requests: they
   stay local, and the search itself stays a tool run by hand with its key.
6. **The stages use it.**
   - Scope: a slice that states a measurable gain, share, duration or equality of outputs names
     the leaf that it tests, or adds it with what it forbids and its threshold. Written in the
     scope, the threshold is written before the measure.
   - Validation: the check joins the required baseline, and the record cites the lines of
     `verdicts.csv` that moved.
   - Template and BDD page: one line each.
7. **The scenarios of this slice.** A new `features/conjectures.feature`, six scenarios `CJ01`
   to `CJ06`, planned in the registry and checked by `scripts/tests/test_conjectures.py`.

## Expected behavior

The scenarios, as they would be written:

```gherkin
@planned @bdd_cj01_verdicts_follow
Scénario: Une mesure consignée change
  Étant donné un arbre dont chaque verdict cite l'empreinte des fichiers qu'il a lus
  Quand un de ces fichiers change et que je lance python3 scripts/check_conjectures.py
  Alors le contrôle échoue et nomme le fichier et les feuilles qui le lisent
  Et après python3 research/conjectures/falsify.py, il passe et le diff montre les verdicts qui ont bougé

@planned @bdd_cj02_kept_claim_refuted
Scénario: Une affirmation gardée est réfutée
  Étant donné un arbre dont la racine devient réfutée
  Quand je lance le contrôle
  Alors il échoue et nomme les feuilles réfutées qui pèsent
  Et il passe quand elles sont écartées avec leur leçon et la conjecture qui les remplace

@planned @bdd_cj03_open_claims_do_not_block
Scénario: Une affirmation contestée ou sans mesure ne bloque pas
  Étant donné des feuilles contestées ou à éprouver, et une racine qui n'est pas réfutée
  Quand je lance le contrôle
  Alors il passe et l'arbre calculé les montre telles quelles

@planned @bdd_cj04_unknown_scenario
Scénario: Une feuille nomme un scénario qui n'existe pas
  Étant donné une feuille dont le champ scenario cite un identifiant absent de features/
  Quand je lance le contrôle
  Alors il échoue et nomme la feuille et l'identifiant

@planned @bdd_cj05_passed_too_early
Scénario: La matrice annonce trop tôt un scénario mesuré
  Étant donné un scénario nommé par une feuille qui pèse et qui ne tient pas
  Quand sa ligne de docs/BDD.md commence par « Passed »
  Alors le contrôle échoue et nomme le scénario et la feuille

@planned @bdd_cj06_rule_changed_afterwards
Scénario: La règle d'un essai change après la mesure
  Étant donné un essai dont la règle a été écrite avant la mesure et son empreinte consignée
  Quand le texte de cette règle change
  Alors le contrôle échoue et nomme l'essai
```

## Failure cases

- A recorded file that a leaf reads is missing, or a page no longer holds a sentence that a test
  quotes: the check fails and names the leaf and the file. Nine leaves read a page and not a data
  file today (X3a to X3d, X4e, N9, N10, H3, H4), so rewording one of these pages fails the check
  until the verdicts are computed again or the test is corrected. This slice accepts that cost.
- `tree.json` lacks a field, holds an unknown kind or names a parent that does not exist: refused,
  as today.
- The check never reaches the network, and never starts a model or a measurement.

## Decisions of the owner

The owner approved the five proposals below on 2026-12-31, as written.

1. **Task and names.** The backlog has no task for this work. Proposed: `TG-017`, run
   `s7-conjecture-tree`, branch `feature/tg-017-conjecture-tree`.
2. **Magnitude and HorizonKV on this branch.** The tree reads one file of each and links their
   pages, so it cannot pass in Git without them. Proposed: one commit each on this branch,
   before the tree. The other way is a branch of their own, merged first.
3. **What blocks.** Proposed: only a stale tree, a refuted root, a broken link and a changed
   rule. A refutation is handled by setting the claim aside in the open, not by a red build
   that stays red.
4. **Scenario W03 and NFR-06.** The scenario says "cinq runs mesurés" and "+20 % débit
   soutenu", and not what the 20 % is judged on. The record refutes "in every session" (14 of
   47 sessions under the threshold on the RTX 5070 Ti Laptop) and keeps "the median of the
   paired sessions, GPU by GPU". Proposed text, the scenario staying `@planned @stretch`:

   ```gherkin
   Étant donné le même GGUF, prompt, contexte, sampling, cache et appareil
   Quand les moteurs alternent dans des sessions appariées de cinq runs mesurés
   Alors la cible est, sur chaque GPU, -25 % de mémoire de travail ou +20 % de débit soutenu en médiane des sessions appariées d'une campagne
   Et la qualité et les divergences sont rapportées
   ```

   NFR-06 would gain the same words. "Soutenu" still has no duration in either text: the link
   to D2 makes thirty minutes the working reading, and the owner may write it.
5. **Scenario T01 and leaf D1.** T01 asks for a real Android device of 4 to 6 GB. D1 says "a
   real ARM64 device" and names no memory. The OnePlus 15 is not such a device: the matrix
   already counts its run as a rehearsal for A01. Proposed: D1 keeps its statement, and its
   next test says that only a device of 4 to 6 GB, or a run held to that budget, counts for
   T01.

## Out of scope

- Any new measurement, on the desk computer, the phone or a browser, and the trial that leaf
  N4c asks for.
- Summaries of measurements as data files in place of quoted pages, for the nine leaves above:
  to agree with the owner of the bench.
- The programme of tests computed from the tree, and the table of requirements against leaves.
  NFR-04 and NFR-08 to NFR-12 have no leaf today.
- The passage search in the hosted checks.
- The 193 scenarios with a Rust test, and every scenario identifier. The identifiers of the
  leaves stay too: a leaf `W3` and a scenario `W03` look alike, so a leaf always cites the
  whole tag.

## Acceptance

- `python3 scripts/check_conjectures.py` passes on the branch, and each of the six scenarios
  has a test that makes it fail for its own reason and for no other.
- `python3 research/conjectures/falsify.py --check` still gives the 65 verdicts of the baseline,
  byte for byte, apart from the fields that this slice adds.
- The four existing test files and the new one pass under Python 3.10, 3.11 and 3.14 here, and
  on both hosted runners.
- `check_bdd.py`, `check_icm.py`, `check_layout.py` and the tests of the workflows pass. No code
  file passes 200 lines.
- No name, address, personal path or key in what is committed; the vectors stay outside Git.

## Dependencies

- Local commits only, by the owner's word of 2026-12-31: nothing is pushed, and the branch is
  rebased before its pull request.
- The other checkouts hold the three study folders as untracked copies. Once this branch is
  merged, a checkout that takes `main` must first remove its copies, or Git refuses to
  overwrite them.
