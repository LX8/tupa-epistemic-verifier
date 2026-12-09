<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Proposal Draft for `leanprover-community/mathlib4`: Exact Algebraic & Inductive Foundations for Proper Scoring, Fixed-Share Switching, Safe Testing (E-Values) & Adaptive Conformal Inference

**Target Venue:** Lean Zulip (`#mathlib4` / `#probability`) -> [`github.com/leanprover-community/mathlib4`](https://github.com/leanprover-community/mathlib4)  
**Proposed By:** Lx8 Labs (Alexei Lemos Cavalcante Ferreira, ORCID `0009-0009-0139-3700`)  
**Source File (Locally Kernel-Verified under Lean `4.34.1`):** [`SafeTestingOnlineBounds.lean`](./SafeTestingOnlineBounds.lean) (`13/13` theorems, `0` errors, `0` warnings, `0` `sorry`, `0` custom axioms)  
**Licensing:** Offered under Apache-2.0 to match `mathlib4` upon upstream PR submission.

---

## Summary

We would like to contribute general, Mathlib-idiomatic generalizations (over `CommRing` / `LinearOrderedField` / `ℝ`) of `13` machine-checked theorems from modern statistical learning and safe anytime-valid inference:

1. **Proper Scoring & Convex Brier Shrinkage** (Brier 1950; Stein 1956; Murphy 1973; Gneiting & Raftery 2007):
   - Exact Brier excess-risk quadratic identity, anti-correlation rejection ($\lambda^* = 0$ whenever $C \le 0$), closed-form shrinkage dual-dominance ($0 < C < E$), and non-stationary regime sign-flip degradation.
2. **Herbster–Warmuth Fixed-Share Online Switching** (Vovk 1990; Herbster & Warmuth 1998):
   - Exact simplex conservation and strict anti-lock-in weight floor for $K$-expert switching aggregation, plus contraction identity for adaptive mixing rates.
3. **Anytime-Valid Sequential E-Values & Ville Martingales** (Ville 1939; Shafer 2021; Grünwald, de Heide & Koolen 2024; Ramdas et al. 2023):
   - Exact null-martingale conservation ($\mathbb{E}_{H_0}[E] = 1$), strict zero-bankruptcy floor under conservative betting fractions, and exact squared-shift drift under $H_1$.
4. **Distribution-Free Adaptive Conformal Inference (ACI)** (Gibbs & Candès 2021; Vovk, Gammerman & Shafer 2005):
   - Structural-induction proof of exact telescoping conservation over arbitrary non-stationary error sequences, finite-sample coverage envelope without distributional assumptions, and two-regime step-size conservation.

## Suggested Mathlib Generalization Path

All `13` theorems currently compile in `< 2 s` in pure Lean `4.34.1` over `Int` (denominator-cleared exact form for zero-float runtime safety). For `mathlib4`, we propose generalizing the ring identities to `CommRing` / `LinearOrderedCommRing` and connecting `anytime_evalue_null_martingale_exact` to `MeasureTheory.Supermartingale` and `ProbabilityTheory` optional-stopping APIs.
