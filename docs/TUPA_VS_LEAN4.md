<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# How Is `tupa-epistemic-verifier` Different From Lean 4 (and Why Do We Need Both)?

A frequent question from formal-verification researchers and engineers is: **"Lean 4 is already a deterministic proof checker — how is `tupa-epistemic-verifier` different, and why do we need it?"**

The short answer: **they are not competitors, and BOTH are 100% deterministic.**
What is *probabilistic* is the **upstream AI / LLM** (or noisy empirical data). Lean 4 proves deductive math theorems inside a formal kernel; `tupa-epistemic-verifier` **includes** a `192/192` zero-Mathlib Lean `4.34.1` package (`lean/`) and **wraps the trust boundary around Lean 4** to cover five real-world failure modes that a theorem prover alone does not handle.

---

## The Three-Layer Mental Model

| Layer | Probabilistic or Deterministic? | Role |
| :--- | :--- | :--- |
| **1. Upstream AI / LLM / Predictors** *(LLMs, AlphaFold, Boltz-2)* | **Probabilistic / stochastic** | Generates fast candidate proofs, code, claims, or 3D structures — can hallucinate or cheat. |
| **2. Lean 4 (`4.34.1`) Kernel** | **100% Deterministic** | Deductively verifies that a formal proof term follows from its definitions and axioms (`∀ x, P(x)`). |
| **3. `tupa-epistemic-verifier` (Rust / WebAssembly)** | **100% Deterministic** (`0` LLM tokens) | Audits Lean's surrounding trust boundary, checks statement fidelity, audits real-world scientific data (`.cif`/`.pdb`), meta-verifies itself via `172/172` adversarial mutants, scores stochastic AI predictions deterministically (`Brier`/`LogSumExp`/`Vovk`), and emits tamper-evident **W3C RO-Crate 1.1 `SHA-256`** receipts. |

---

## Five Things Lean 4 Alone Does Not Do (Where `tupa-epistemic-verifier` Adds Value)

1. **Audits Lean 4's Trust Boundary (`audit-lean`):**
   LLMs frequently produce Lean files that compile with `0 errors` while sneaking in escape hatches (`sorry`, `admit`, custom `axiom`, `native_decide`, `@[extern]`, `unsafe`, `skipKernelTC`, `MVarId.assign`). `audit-lean` strips comments/strings, flags every soundness bypass, checks `lean-toolchain` advisories, and supports multi-kernel demarcation (`leanprover/comparator` + `nanoda`).
2. **Checks Statement Fidelity (`audit-lean-statement`, `audit-cmi-statement`):**
   Lean proves that a proof matches its *written type signature*, not that the type signature matches the intended problem. `tupa-epistemic-verifier` extracts custom definitions, imports, and `SHA-256` fingerprints of `Statement.lean` for mathematical alignment audits (`12/12` Clay Millennium statement-rewriting mutants killed).
3. **Verifies Empirical & Physical Artifacts (`audit-protein`, `audit-chemistry`, `audit-pocket`, `audit-anm`, …):**
   A deductive theorem prover cannot directly parse experimental `.cif`/`.pdb` protein structures to verify steric clashes, bond chemistry, electrostatics, transmembrane transfer energy, or 3D dynamics in milliseconds. `tupa-epistemic-verifier` runs deterministic physical checks offline on CPU or in-browser via WebAssembly (`22/22` WASM exports, `115/115` structural mutants killed).
4. **Meta-Verifies the Verifier Itself (`verify-verifiers`):**
   A silent bug inside a checker can return green `PASS` results forever. `verify-verifiers` runs **`172/172` adversarial mutation tests** across all `8/8` engines ($S_{\mathrm{Mayo}} = 1.0000$) to prove every detector actually catches subtle fakes.
5. **Zero-Dependency Portability & Cryptographic Provenance (`ro-crate`):**
   Compiled from pure Rust `std` (`[dependencies]` is empty) to native CLI and `wasm32`, emitting **W3C RO-Crate 1.1 `SHA-256`** manifests with zero cloud upload and zero GPU requirement.

---

## Side-by-Side Summary

| Question | Lean 4 (`4.34.1`) | `tupa-epistemic-verifier` (`v0.18.0`) |
| :--- | :--- | :--- |
| Deterministic? | **Yes (100%)** | **Yes (100%)** |
| Proves universal math theorems (`∀ x`)? | **Yes (primary job)** | **Uses Lean 4** (ships `192/192` zero-Mathlib theorems in `lean/`, builds in `< 15 s`) |
| Catches `sorry` / `axiom` / `native_decide` / `Statement.lean` tampering automatically? | Manual `#print axioms` + human review | **Yes (automated CLI & JSON report)** |
| Audits real-world 3D `.cif`/`.pdb` structures & scientific files? | No | **Yes (offline, ms-scale, CLI + WASM)** |
| Built-in adversarial mutation testing of the checker? | No | **Yes (`172/172` mutants killed, $S_{\mathrm{Mayo}} = 1.0000$)** |
| Tamper-evident W3C RO-Crate `SHA-256` audit receipts? | No | **Yes** |
| Replaces Lean 4's kernel? | — | **No — complements and audits Lean 4** |

---

## Epistemic Honesty Note

- **Deterministic scoring of uncertain data is still deterministic:** Modules like `Brier` / `LogSumExp` / `Tsallis-q` / `Vovk` apply exact, reproducible formulas to probabilistic predictions; they do not inject randomness into verification.
- **No open-problem overclaims:** Bundled Lean theorems verify bounded invariants and frontier sub-lemmas only (`0/6` open Clay Millennium problems solved, `0/155` All-Sciences Open Questions closed).
