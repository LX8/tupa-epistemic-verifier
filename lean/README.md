<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Lx8 Labs — Zero-Mathlib Lean `4.34.1` Formal Verification Package (`200/200` Theorems)

**Publisher:** [Lx8 Labs](https://lx8labs.com) (`github.com/LX8`, Berlin, Germany)  
**Author:** Alexei Lemos Cavalcante Ferreira ([ORCID 0009-0009-0139-3700](https://orcid.org/0009-0009-0139-3700))

A self-contained, **zero-Mathlib** Lean `4.34.1` Lake package constructively machine-checking **200/200** exact algebraic, combinatorial, physical, statistical, biomolecular co-folding, and sovereign-systems theorems across **8 standalone modules** (`0` errors, `0` warnings, `0` `sorry`, `0` custom axioms; `44/200` depend on **zero axioms at all**).

| Module | Declarations | Zero-Axiom | Axioms | SHA-256 | Receipt |
| :--- | ---: | ---: | :--- | :--- | :--- |
| [`HumanityEnvironmentInvariants.lean`](./HumanityEnvironmentInvariants.lean) | 18 | 5 | 0 custom (`0` `Classical.choice`) | `00875c91d5095221…` | [`KERNEL_RECEIPT.json`](./KERNEL_RECEIPT.json) |
| [`TupaFamilyCoreInvariants.lean`](./TupaFamilyCoreInvariants.lean) | 16 | 10 | 0 custom (Lean `4.34.1` core only) | `b176646cd0e79579…` | [`FAMILY_KERNEL_RECEIPT.json`](./FAMILY_KERNEL_RECEIPT.json) |
| [`TupaEpistemicCoreInvariants.lean`](./TupaEpistemicCoreInvariants.lean) | 16 | 2 | 0 custom (Lean `4.34.1` core only) | `c257bea90f9bab52…` | [`EPISTEMIC_CORE_KERNEL_RECEIPT.json`](./EPISTEMIC_CORE_KERNEL_RECEIPT.json) |
| [`MillenniumFrontierSublemmas.lean`](./MillenniumFrontierSublemmas.lean) | 25 | 7 | 0 custom (Lean `4.34.1` core only) | `29379ab2a25a26bf…` | [`MILLENNIUM_FRONTIER_KERNEL_RECEIPT.json`](./MILLENNIUM_FRONTIER_KERNEL_RECEIPT.json) |
| [`OpenQuestionsPhysicsAndNature.lean`](./OpenQuestionsPhysicsAndNature.lean) | 71 | 18 | 0 custom (Lean `4.34.1` core only) | `c8edfb79a56be701…` | [`OPENQ_PHYSICS_NATURE_KERNEL_RECEIPT.json`](./OPENQ_PHYSICS_NATURE_KERNEL_RECEIPT.json) |
| [`OnlineLearningStatisticalBounds.lean`](./OnlineLearningStatisticalBounds.lean) | 28 | 1 | 0 custom (Lean `4.34.1` core only) | `4f59dce7076c92e3…` | [`ONLINE_LEARNING_KERNEL_RECEIPT.json`](./ONLINE_LEARNING_KERNEL_RECEIPT.json) |
| [`SovereignSystemsContainment.lean`](./SovereignSystemsContainment.lean) | 18 | 0 | 0 custom (Lean `4.34.1` core only) | `4ffcb6a0e42fc113…` | [`SOVEREIGN_SYSTEMS_KERNEL_RECEIPT.json`](./SOVEREIGN_SYSTEMS_KERNEL_RECEIPT.json) |
| [`AlphaFoldCofoldingInvariants.lean`](./AlphaFoldCofoldingInvariants.lean) | 8 | 1 | 0 custom (Lean `4.34.1` core only) | `ea86b83f3bad4789…` | [`ALPHAFOLD_COFOLDING_KERNEL_RECEIPT.json`](./ALPHAFOLD_COFOLDING_KERNEL_RECEIPT.json) |
| **Package Total (`lake build`)** | **200** | **44** | **0 `sorry`, 0 custom axioms** | — | [`LAKE_BUILD_RECEIPT.json`](./LAKE_BUILD_RECEIPT.json) |

Together with the 34 Mathlib `v4.34.1` declarations recorded in the companion physics corpus (`BipartiteTheorems.lean` + `Lx8Equilibrium.lean`), the combined Lx8 Labs corpus carries **234** Lean `4.34.1` kernel-checked declarations (`200` zero-Mathlib Lake + `34` Mathlib).

## Catalog, Research Attributions & Upstream Ecosystem Guide

- **[`OPEN_QUESTIONS_AND_SOLUTIONS_CATALOG.md`](./OPEN_QUESTIONS_AND_SOLUTIONS_CATALOG.md)** — Complete map of all `192` zero-Mathlib Lean theorems, all `6` Clay Millennium frontier sub-lemmas (`0/6` open solved), all `155` catalogued All-Sciences Open Questions (`0/155` closed), and explicitly proved no-go theorems & refutations (including transparent self-falsifications).
- **[`RESEARCH_ATTRIBUTIONS.md`](./RESEARCH_ATTRIBUTIONS.md)** & **[`research_attributions.bib`](./research_attributions.bib)** — Full verified author, researcher, and scientific-collaboration attribution registry crediting every mathematician, physicist, computer scientist, statistician, biologist, and experimental group whose theorems, barriers, equations, or datasets were formalized or audited.
- **[`UPSTREAM_ECOSYSTEM_CONTRIBUTION_GUIDE.md`](./UPSTREAM_ECOSYSTEM_CONTRIBUTION_GUIDE.md)** — IP-safe upstream collaboration blueprint for [`github.com/leanprover`](https://github.com/leanprover) (`lean4`, `comparator`/`lake check`, `physlib`, `mathlib4`, `nanoda`, `SafeVerify`) and vetted public-interest open-science peer provers (`Rocq`/INRIA, `Isabelle/AFP`, `Agda`, `Metamath`, `Equational Theories`, `PrimeNumberTheoremAnd`).

## Reproduce in `< 15 s` (No Mathlib Download Required)

```bash
lake build
! grep -rnE "\b(sorry|admit|axiom)\b" *.lean
```

## Epistemic Scope

Lean verifies that each mathematical statement follows from its definitions and hypotheses inside the official Lean `4.34.1` kernel; it is **not** empirical confirmation of any physical model and **does not** close open problems. Strict locks remain intact: **`0/6` open Clay Millennium Prize Problems solved**, **`0/155` All-Sciences Open Questions closed**, **`0.5/11` Bipartite `SPECULATION` freeze**, **`E-ladder 0/4`**.
