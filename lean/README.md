<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Tupã Humanity, Family Core & Epistemic Verifier — Zero-Mathlib Lean `4.34.1` Package

A self-contained, **zero-Mathlib** Lean `4.34.1` Lake package constructively machine-checking **50/50** exact algebraic and finite-enumeration invariants (`0` errors, `0` `sorry`, `0` custom axioms) — mirrored identically in `LX8/tupa-epistemic-verifier/lean/` and `docs/lean4-humanity/`.

| Module | Declarations | Axioms | SHA-256 | Receipt |
| :--- | ---: | :--- | :--- | :--- |
| `HumanityEnvironmentInvariants.lean` | 18 | 0 custom (`0` Classical.choice; `5/18` depend on **0 axioms at all**) | `00875c91d5095221…` | `KERNEL_RECEIPT.json` |
| `TupaFamilyCoreInvariants.lean` | 16 | 0 custom (`10/16` depend on **0 axioms at all**) | `b176646cd0e79579…` | `FAMILY_KERNEL_RECEIPT.json` |
| `TupaEpistemicCoreInvariants.lean` | 16 | 0 custom (standard Lean `4.34.1` core only; `2/16` depend on **0 axioms at all**) | `c257bea90f9bab52…` | `EPISTEMIC_CORE_KERNEL_RECEIPT.json` |
| **Package Total (`lake build`)** | **50** | **0 `sorry`, 0 custom axioms** | — | `LAKE_BUILD_RECEIPT.json` |

Together with the 34 Mathlib `v4.34.1` declarations recorded in `verification/lean4/BUILD_RECEIPT.json`, the corpus now carries **84** Lean `4.34.1` kernel-checked declarations (`34` Mathlib + `50` zero-Mathlib Lake).

## Reproduce in `< 10 s` (No Mathlib Download Required)

```bash
lake build
```

## Epistemic Scope

Lean verifies that each mathematical statement follows from its definitions and hypotheses inside the Lean `4.34.1` kernel; it is **not** empirical confirmation of any physical model and **does not** close open problems. Strict locks remain intact: **`0/6` open Clay Millennium Prize Problems solved**, **`0/155` All-Sciences Open Questions closed**, **`0.5/11` Bipartite `SPECULATION` freeze**, **`E-ladder 0/4`**.

### Newly Added Constructive Humanity & Environment Theorems (#15–#18)
- `aquifer_recharge_prevents_depletion` (Watershed & drought aquifer stock conservation, 0 `Classical.choice`)
- `renewable_grid_reserve_covers_contingency` (Clean-energy N-1 spinning/storage contingency reserve margin, 0 `Classical.choice`)
- `therapeutic_index_safety_window_holds` (Open drug-discovery / DNDi therapeutic-index safety margin, **0 axioms**)
- `reforestation_additionality_strictly_increases_removal` (Ecosystem restoration net carbon additionality, **0 axioms**)

### Epistemic & Geometric Verifier Core Module (`TupaEpistemicCoreInvariants.lean`, 16/16 Theorems)
- Machine-checks the verifier's own algebraic foundations in Lean `4.34.1` core (`0 sorry`, `0` custom axioms): `am_gm_exact_int`, `cauchy_schwarz_2d_exact_int`, `cauchy_schwarz_5d_lagrange_identity` (5D Lagrange/Binet–Cauchy identity on `Z^5` certifying exact-`i128` 5D kissing checks), `brier_strict_properness_exact_int`, `tsallis_q2_strict_properness_exact_int`, `mayo_severity_strict_monotone` (0 axioms), `d5_root_kissing_40_angle_cert`, `jtms_monotone_retraction_sound` (0 axioms), `vovk_weight_simplex_bounds`, and `paley_hadamard_single_bit_flip_detect`.
- Additional verifier-core proofs (#11–#16): `cauchy_schwarz_3d_lagrange_identity`, `parallelogram_triangle_sq_bound_3d`, `quadratic_divergence_symmetric_strict`, `leray_discrete_energy_strict_decay`, `horn_quaternion_norm_multiplicative` (Euler four-square identity certifying Horn `SO(3)` superposition), and `brier_jensen_refinement_convexity`.
