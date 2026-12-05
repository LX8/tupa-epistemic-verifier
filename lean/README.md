<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Tupã Humanity, Environment & 6-Arm Family Core — Zero-Mathlib Lean `4.34.1` Package

A self-contained, **zero-Mathlib** Lean `4.34.1` Lake package constructively machine-checking **30/30** exact algebraic and finite-enumeration invariants (`0` errors, `0` `sorry`, `0` custom axioms) — mirrored identically in `LX8/tupa-epistemic-verifier/lean/` and `docs/lean4-humanity/`.

| Module | Declarations | Axioms | SHA-256 | Receipt |
| :--- | ---: | :--- | :--- | :--- |
| `HumanityEnvironmentInvariants.lean` | 14 | 0 custom (`0` Classical.choice; purely constructive) | `74ea32ae21463ebe…` | `KERNEL_RECEIPT.json` |
| `TupaFamilyCoreInvariants.lean` | 16 | 0 custom (`10/16` depend on **0 axioms at all**) | `5418ae65a8117d99…` | `FAMILY_KERNEL_RECEIPT.json` |
| **Package Total (`lake build`)** | **30** | **0 `sorry`, 0 custom axioms** | — | `LAKE_BUILD_RECEIPT.json` |

Together with the 34 Mathlib `v4.34.1` declarations recorded in `verification/lean4/BUILD_RECEIPT.json`, the corpus now carries **64** Lean `4.34.1` kernel-checked declarations.

## Reproduce in `< 10 s` (No Mathlib Download Required)

```bash
lake build
```

## Epistemic Scope

Lean verifies that each mathematical statement follows from its definitions and hypotheses inside the Lean `4.34.1` kernel; it is **not** empirical confirmation of any physical model and **does not** close open problems. Strict locks remain intact: **`0/6` open Clay Millennium Prize Problems solved**, **`0/155` All-Sciences Open Questions closed**, **`0.5/11` Bipartite `SPECULATION` freeze**, **`E-ladder 0/4`**.
