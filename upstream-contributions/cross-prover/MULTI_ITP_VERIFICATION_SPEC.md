<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Multi-ITP Cross-Prover Verification & Open-Science Contribution Specification (`MultiItpVerificationReceiptV1`)

**Publisher:** [Lx8 Labs](https://lx8labs.com) (`github.com/LX8`, Berlin, Germany)  
**Author:** Alexei Lemos Cavalcante Ferreira ([ORCID 0009-0009-0139-3700](https://orcid.org/0009-0009-0139-3700))  
**Scope:** IP-safe cross-prover benchmark suite & unified tamper-evident provenance receipt specification for vetted open-science interactive theorem provers (ITPs) and open collaborative math communities.

---

## 1. Epistemic Honesty Disclosure (Compiler Replay Status)

| Artifact | Target Prover | Local Replay Status |
| :--- | :--- | :--- |
| [`../../lean/*.lean`](../../lean/) (`192` decls) | **Lean `4.34.1`** (`lake build`) | **KERNEL-VERIFIED LOCALLY** (`0` errors, `0` warnings, `0` `sorry`, `0` custom axioms) |
| [`../physlib/Lx8PhysicsContributions.lean`](../physlib/Lx8PhysicsContributions.lean) (`9` decls) | **Lean `4.34.1`** (`physlib`) | **KERNEL-VERIFIED LOCALLY** (`0` errors, `0` warnings, `0` custom axioms) |
| [`../mathlib4/SafeTestingOnlineBounds.lean`](../mathlib4/SafeTestingOnlineBounds.lean) (`13` decls) | **Lean `4.34.1`** (`mathlib4`) | **KERNEL-VERIFIED LOCALLY** (`0` errors, `0` warnings, `0` custom axioms) |
| [`Lx8SafeTestingAndQuantumCore.v`](./Lx8SafeTestingAndQuantumCore.v) | **Rocq** (formerly Coq — **INRIA**, France) | **`DRAFT_TEMPLATE`** (`coqc`/`rocq` not installed on build host; requires native Rocq CI replay before upstream PR) |
| [`Lx8_Safe_Testing_Core.thy`](./Lx8_Safe_Testing_Core.thy) | **Isabelle/HOL** (**TU Munich** & **Cambridge**) | **`DRAFT_TEMPLATE`** (`isabelle` not installed on build host; requires native Isabelle/AFP replay before submission) |
| [`Lx8ConstructiveCore.agda`](./Lx8ConstructiveCore.agda) | **Agda** (**Chalmers University**, Sweden) | **`DRAFT_TEMPLATE`** (`agda` not installed on build host; requires `agda --safe` replay before upstream PR) |

---

## 2. Unified Multi-ITP Verification Receipt Schema (`MultiItpVerificationReceiptV1`)

As formal mathematics and AI-assisted proving scale across **Lean 4**, **Rocq**, **Isabelle**, **Agda**, and **Metamath/MM0** (e.g., cross-prover translation benchmarks such as *ITPEval* and multi-kernel checkers such as `leanprover/comparator` + `nanoda` + `lean4lean`), journals and downstream auditors need a single, prover-agnostic, tamper-evident verification receipt compatible with **W3C RO-Crate 1.1**:

```json
{
  "schema": "MultiItpVerificationReceiptV1",
  "prover": "lean4 | rocq | isabelle | agda | metamath",
  "prover_version": "exact compiler version string",
  "external_checkers": ["lean-kernel", "nanoda", "lean4lean"],
  "command": "lake check --paranoid | rocq chk | isabelle build | agda --safe | metamath-knife",
  "exit_code": 0,
  "placeholder_count": 0,
  "placeholder_tokens_checked": ["sorry", "admit", "Admitted", "Axiom", "Parameter", "postulate", "TRUSTME"],
  "custom_axioms": [],
  "files_sha256": {
    "Module.ext": "<lowercase-64-hex-sha256>"
  },
  "declarations": [
    {
      "name": "Namespace.theorem_name",
      "axioms": []
    }
  ],
  "verified_at_utc": "2026-12-09T00:00:00Z"
}
```

### Prover-Specific Escape Hatches Covered by the Shared Adversarial Matrix

| Bypass Class | Lean 4 | Rocq (Coq) | Isabelle/HOL | Agda | Metamath / MM0 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Incomplete proof | `sorry`, `admit` | `Admitted`, `admit` | `sorry`, `oops` | `{! !}`, `postulate` | incomplete `$p` / `?` |
| Unchecked axiom | `axiom`, `constant` | `Axiom`, `Parameter`, `Conjecture` | `axiomatization`, `oracle` | `postulate` | extra `$a` axiom |
| Compiler / runtime TCB expansion | `native_decide`, `@[extern]`, `unsafe`, `@[implemented_by]` | `vm_compute` / `native_compute` / OCaml plugin | `ML` oracle / `quick_and_dirty` | `--type-in-type`, `--allow-unsolved-metas`, `{-# TERMINATING #-}` | unverified external tool |
| Independent external checker | `lake check --paranoid`, `nanoda`, `lean4lean` | `rocq chk` (`coqchk`) | Proof-term export / Dedukti | `--safe` + independent kernel | `metamath-knife`, `mm0-c` |

---

## 3. Ready-to-Use Outreach Notes for Vetted Open-Science Peer Communities

All target projects below are open-source, public-interest, academic, or nonprofit initiatives — and every proposed contribution keeps Lx8 Labs's proprietary runtime engines strictly private:

1. **Rocq (`rocq-prover/rocq` — INRIA, France · LGPL-2.1):**
   - *Offer:* Contribute the `Lx8SafeTestingAndQuantumCore.v` zero-dependency benchmark (`ZArith`/`Lia`: Brier properness, Fixed-Share simplex conservation, Ville e-value martingale conservation, Adaptive Conformal Inference telescoping induction, Mermin–Peres contextuality, Betz $16/27$) paired with Lean `4.34.1` equivalents for cross-prover translation & `rocq chk` verification benchmarks.
2. **Isabelle / Archive of Formal Proofs (`isabelle.in.tum.de` — TU Munich & University of Cambridge · BSD-3):**
   - *Offer:* Submit a clean, self-contained AFP entry mirroring our Safe-Testing / Fixed-Share / Ville / Adaptive Conformal Inference theorems (`Lx8_Safe_Testing_Core.thy`) once replayed on native Isabelle/HOL, plus cross-checker receipt interoperability.
3. **Agda (`agda/agda` — Chalmers University of Technology · MIT):**
   - *Offer:* Contribute purely constructive, `--safe` zero-axiom theorems (`Lx8ConstructiveCore.agda` — matching our `43` zero-axiom Lean theorems) as constructive verification examples without classical choice.
4. **Metamath & Metamath Zero (`metamath` / `mm0` — CC0 Public Domain):**
   - *Offer:* Align our zero-axiom finite algebraic certificates and `MultiItpVerificationReceiptV1` schema with Metamath's minimal-TCB verification ethos (`mm0-c` / `metamath-knife`).
5. **Open Collaborative Math (`teorth/equational_theories` & `AlexKontorovich/PrimeNumberTheoremAnd` — Apache-2.0):**
   - *Offer:* Offer zero-dependency Rust/WASM `tupa-epistemic-verifier audit-lean` & `audit-lean-statement` CI integration for screening large crowdsourced/AI-assisted PR queues against hidden `sorry`, custom axioms, elaborator bypasses, and silent statement drift.
6. **`GasStationManager/SafeVerify` & `nanoda` (Open Lean Verification Tooling):**
   - *Offer:* Share our `10`-fixture adversarial trust-boundary corpus (`../leanprover-lean4/adversarial-fixtures/`) and `12`-mutant CMI statement-fidelity battery (`tests/cmi_fidelity_tests.rs`) for hardening automated AI-benchmark verifiers.
