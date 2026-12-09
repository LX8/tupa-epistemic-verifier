<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Proposal Draft for `leanprover-community/physlib`: Zero-Dependency Exact Proofs in Quantum Error Correction, Contextuality, Relativity & Anomaly Cancellation

**Target Repository:** [`github.com/leanprover-community/physlib`](https://github.com/leanprover-community/physlib) (formerly `HEPLean/PhysLean` + `Lean-QuantumInfo`)  
**Proposed By:** Lx8 Labs (Alexei Lemos Cavalcante Ferreira, ORCID `0009-0009-0139-3700`)  
**Source File (Locally Kernel-Verified under Lean `4.34.1`):** [`Lx8PhysicsContributions.lean`](./Lx8PhysicsContributions.lean) (`9/9` theorems, `0` errors, `0` warnings, `0` `sorry`, `0` custom axioms)  
**Licensing:** Offered under Apache-2.0 to match `physlib` upon upstream PR submission.

---

## Motivation

`physlib` (unifying `PhysLean` and `Lean-QuantumInfo`) is building the open-science foundation for digitalized physics in Lean 4. As part of our zero-Mathlib verification suite at [Lx8 Labs](https://github.com/LX8/tupa-epistemic-verifier/tree/main/lean), we mechanized a collection of short, fast, exact algebraic proofs across quantum foundations, QEC, special/general relativity, Standard Model anomaly cancellation, and fluid mechanics that compile in `< 2 s` and require zero custom axioms.

## Proposed Contributions (`9` Self-Contained Theorems Ready to Port to `physlib` Types)

1. **Quantum Foundations & QEC (`QuantumInfo` / `QuantumMechanics`):**
   - `mermin_peres_no_classical_valuation_int` — Mermin–Peres $3\times 3$ Magic Square contextuality contradiction (`False`) (Mermin 1990; Peres 1990).
   - `steane_css_and_logical_algebra` — Steane `[[7,1,3]]` CSS self-orthogonality over $\mathbb{F}_2$ and logical-operator algebra (`0` axioms!) (Steane 1996; Calderbank & Shor 1996).
   - `wootters_zurek_no_cloning_orthogonality` — Wootters–Zurek no-cloning inner-product obstruction (Wootters & Zurek 1982; Dieks 1982).
   - `qec_singleton_bound_and_laflamme_saturation` — Quantum Singleton bound $2(d-1) \le n-k$ and exact `[[5,1,3]]` Laflamme saturation (Knill & Laflamme 1997).
2. **Spinors, Particle Physics & Relativity:**
   - `pauli_clifford_vector_square_norm` — Exact Pauli–Clifford identity $(\mathbf{v}\cdot\boldsymbol{\sigma})^2 = \|\mathbf{v}\|^2 I_2$ (Clifford 1878; Pauli 1927).
   - `sm_gauge_anomaly_cancellation_exact` — Exact 4-channel one-generation chiral gauge anomaly cancellation with nontriviality witness (`-216`) (`0` axioms!) (Adler 1969; Bell & Jackiw 1969; Bouchiat, Iliopoulos & Meyer 1972).
   - `christodoulou_ruffini_kerr_mass_formula` — Exact Kerr black-hole mass-area-spin identity $A^2 + J^2 = 2 M^2 A$ (Christodoulou 1970; Christodoulou & Ruffini 1971).
   - `lorentz_boost_minkowski_invariance` — Exact hyperbolic Lorentz-boost invariance of the Minkowski interval (Lorentz 1904; Minkowski 1908).
3. **Classical / Fluid Mechanics:**
   - `betz_wind_turbine_ceiling_exact` — Universal Betz wind-turbine ceiling $C_p \le 16/27$ via exact sum-of-squares factorization (Lanchester 1915; Betz 1920; Joukowsky 1920).

## Questions for `physlib` Maintainers

1. Which submodules under `Physlib/QuantumInfo/`, `Physlib/QFT/AnomalyCancellation/`, and `Physlib/Relativity/` would best house Mathlib-typed versions of these theorems (e.g., lifting `Int` identities to `ℝ` / `Matrix (Fin 2) (Fin 2) ℂ`)?
2. Would you prefer these split into 2–3 small focused PRs (QEC/Contextuality first, then Relativity/Fluid Mechanics)?
