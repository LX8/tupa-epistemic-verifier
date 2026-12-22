<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Live Case Study: Sub-Millisecond Lean 4 Statement-Fidelity & Anti-"Leanslop" Auditing

**Tool:** [`tupa-epistemic-verifier`](../README.md) (`tev`, `v0.21.0`, zero external crates, `0` `unsafe`)  
**Context:** Bastounis, Circelli & Hansen (`arXiv:2610.08144`, Oct 2026) proved that faithful natural-language-to-Lean autoformalization sits at Solvability Complexity Index $\mathrm{SCI} = \infty$ (strictly harder than the Halting Problem, $\mathrm{SCI} = 1$). Even when the official Lean 4 kernel checks a proof with zero errors, a subtle mismatch in the theorem's *statement* or a hidden compiler bypass can render a formally "green" repository mathematically vacuous.

---

## 1. Exact Live Receipts Reproduced Locally (`2026-12-22`)

Every receipt below was generated offline on CPU (`EUR 0.00`, zero LLM tokens, zero network):

| Audit Command | Scope | Measured Latency | Verdict & Receipt |
| :--- | :--- | ---: | :--- |
| `tev cmi-fidelity-selftest -j` | `6/6` canonical Clay Millennium statements + `12/12` `arXiv:2610.08144` drift mutants | **`0.92 ms`** (`916.68 µs`) | **`PASS`** (`12/12` killed, $S_{\mathrm{Mayo}} = 1.0000$; `0/6` solved by Lx8) |
| `tev audit-lean-project ./lean -j` | `9` standalone Lean `4.34.1` modules (`300/300` theorems, `63` zero-axiom) | **`36.05 ms`** | **`MACHINE_VERIFIED_MULTI_KERNEL`** (`0` unsound files, `0` bypass files; `sha256:fcdea5a91dd5e981…`) |
| `tev audit-lean-statement lean/UniversalKnowledgeAndHumanity.lean -j` | Statement-surface extraction (`imports`, custom `def`s, theorems) | **`< 2 ms`** | **`0` imports (zero Mathlib)** · `2` transparent helper defs (`lx8ConstitutionalAdmit`, `euclidCell`) · `100` theorems (`sha256:b2e4f06f551083c5…`) |
| `tev manifest` | Canonical SSOT across all `30/30` engines (`533/533` mutants, `82` WASM) | **`~700 ms`** | **`PASS`** (`30/30`, `533/533`, `82` WASM in `408.3 KiB` gzip, `300` Lean; `sha256:d9f22ab2558489d2…`) |

---

## 2. What `grep sorry` Misses — and `tev` Catches in `< 1 ms`

1. **Silent Statement Weakening (`arXiv:2610.08144` Traps):**
   - **`NS-M1` (Forced vs. Unforced Navier–Stokes):** Silently adding a nonzero external force $f \ne 0$ (CMI statements C/D) while claiming unforced $f = 0$ (statements A/B). Flagged immediately (`ns_forced_nonzero_drift_cmi_cd_not_unforced_ab`).
   - **`NS-M2` (2D / Inviscid Collapse):** Dropping `Fin 3`, positive viscosity $\nu > 0$, or $\nabla \cdot u = 0$.
   - **`RH-M1` (Height-Truncated Critical Strip):** Restricting $|\operatorname{Im}(s)| < 10^{13}$ instead of quantifying over *all* nontrivial zeros of $\zeta(s)$.
   - **`YM-M1 / YM-M2`:** Conflating continuum existence with mass gap $\Delta > 0$ or conflating experimental $N_f > 0$ QCD resonance fits with pure Yang–Mills axioms.
2. **Compiler & Metaprogramming Bypasses (`12/12` Anti-Leanslop Mutants):**
   - Catches `sorry`, `admit`, custom `axiom`, `native_decide`, combined `@[inline, implemented_by]`, post-declaration `attribute [implemented_by]`, `@[csimp]`, `@[export]`, `Lean.ofReduceBool`, `Lean.ofReduceNat`, `Lean.trustCompiler`, `MVarId.assign`, `macro_rules`/`addDecl`/`initialize`, stale Lean `v4.33.1` CVE exposure, and signature drift against a locked `Challenge.lean`.

---

## 3. Drop-In 3-Line CI Gate for Any Lean 4 / Open-Science Repository

```yaml
- uses: LX8/tupa-epistemic-verifier@v0.21.0
  with:
    mode: audit-lean-project
    path: ./lean
```

Or locally in 10 seconds with zero dependencies:

```bash
tev ./my-lean-repo -c ./my-lean-repo/Challenge.lean -j
tev cmi-fidelity-selftest -j
tev manifest
```

---

## 4. Epistemic Honesty Boundary

- `tev` checks **statement surfaces, challenge locks, and trust boundaries** deterministically; it does **not** replace multi-kernel Lean replay (`leanprover/comparator`, `nanoda`) or human mathematical refereeing.
- Strict locks remain intact: **`0/6`** open Clay Millennium Prize Problems solved by Lx8 Labs · **`0/155`** catalogued All-Sciences Open Questions closed · `software_certifies_safety = false`.
