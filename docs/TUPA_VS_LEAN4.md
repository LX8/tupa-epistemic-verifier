<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# How Is `tupa-epistemic-verifier` Different From Lean 4 (and Why Do We Need Both)?

A frequent question from formal-verification researchers and engineers is: **"Lean 4 is already a deterministic proof checker — how is `tupa-epistemic-verifier` different, and why do we need it?"**

The short answer: **they are not competitors, and BOTH are 100% deterministic.**
What is *probabilistic* is the **upstream AI / LLM** (or noisy empirical data). Lean 4 proves deductive math theorems inside a formal kernel; `tupa-epistemic-verifier` (`tev`) **includes** a `265/265` zero-Mathlib Lean `4.34.1` package (`lean/`, `9` modules) and **wraps the trust boundary around Lean 4** to cover five real-world failure modes that a theorem prover alone does not handle.

---

## The Three-Layer Mental Model

| Layer | Probabilistic or Deterministic? | Role |
| :--- | :--- | :--- |
| **1. Upstream AI / LLM / Predictors** *(LLMs, AlphaFold, Boltz-2)* | **Probabilistic / stochastic** | Generates fast candidate proofs, code, claims, or 3D structures — can hallucinate or cheat. |
| **2. Lean 4 (`4.34.1`) Kernel** | **100% Deterministic** | Deductively verifies that a formal proof term follows from its definitions and axioms (`∀ x, P(x)`). |
| **3. `tupa-epistemic-verifier` (`tev`, Rust / WebAssembly)** | **100% Deterministic** (`0` LLM tokens) | Audits Lean's surrounding trust boundary, locks `Challenge.lean` theorem signatures across whole repos (`audit-lean-project`), audits AlphaFold 3/AFDB v6/AF-Kinome/ipSAE2 & `.cif`/`.pdb` structures (`tev explain`), Seismic/Wildfire/Tsunami/Levee evacuation (`tev quake`), Maternal/Neonatal PPH, NICU, Pediatric Dual-Cap & ABO/Rh triage (`tev maternal`), Climate-Health WHO air/water, `ISO 7243 WBGT` & ocean `[H+]` (`tev climate`), Clean-Energy `48V LiFePO4`/Shockley–Queisser/Carnot microgrids (`tev grid`), Post-Quantum FIPS 203 `ML-KEM` & Shamir `M31` zero-escrow civic vaults (`tev pqc`/`tev shamir`), NTD drug-resistance $\Delta\Delta G$ & Global-South `CRISPR` guides (`tev ntd`), ecoacoustics (`tev forest`), WMO `EW4All` dam/flood/water safety (`tev dam`), Agro-CRISPR/Aflatoxin/`NH3` (`tev agro`), Civic `MES` participatory budgeting + archival/creator seal + UNESCO SLM-tutor (`tev civic`/`tev tutor`/`tev archive`), 6-pillar scientific de-biasing (`tev bias`) & all 27 knowledge disciplines (`tev knowledge`/`tev pad`), meta-verifies itself via `419/419` adversarial mutants across `23/23` engines, and emits tamper-evident **W3C RO-Crate 1.1 `SHA-256`** (+ `CARE`/Nagoya) receipts. |

---

## Five Things Lean 4 Alone Does Not Do (Where `tupa-epistemic-verifier` Adds Value)

1. **Audits Lean 4's Trust Boundary (`audit-lean`, `audit-lean-project`):**
   LLMs frequently produce Lean files that compile with `0 errors` while sneaking in escape hatches (`sorry`, `admit`, custom `axiom`, `native_decide`, combined `@[inline, implemented_by]`, post-declaration `attribute [implemented_by]`, `@[csimp]`, `@[extern]`, `unsafe`, `Lean.ofReduceBool`/`trustCompiler`, `skipKernelTC`, `MVarId.assign`, `macro_rules`/`addDecl`/`initialize`). `audit-lean-project` scans whole repositories recursively, strips comments/strings, checks `lean-toolchain` advisories, and supports multi-kernel demarcation (`leanprover/comparator` + `nanoda`).
2. **Checks Statement Fidelity & Challenge Locking (`audit-lean-statement`, `audit-lean-project --challenge`, `audit-cmi-statement`):**
   Lean proves that a proof matches its *written type signature*, not that the type signature matches the intended problem. `tupa-epistemic-verifier` locks solution theorem signatures against an immutable `Challenge.lean` and extracts custom definitions, imports, and `SHA-256` fingerprints of `Statement.lean` for mathematical alignment audits (`12/12` Lean + `12/12` Clay Millennium statement-rewriting mutants killed).
3. **Verifies Empirical, AlphaFold Next & Physical Artifacts (`tev explain`, `tev af3`, `audit-protein`, `audit-chemistry`, `audit-pocket`, `audit-anm`, …):**
   A deductive theorem prover cannot directly parse experimental or predicted `.cif`/`.pdb`/PAE, PQC/Shamir vaults, NTD resistance assays, `.wav`, civic ballots, school STEM equations, or `EW4All`/`CRISPR` sensor files to verify steric clashes, `ipSAE2` interfaces, rainforest chainsaw harmonics, Aflatoxin `B1` grain moisture, `MES` minority budgets, or tailings-dam `FS` in milliseconds. `tupa-epistemic-verifier` runs deterministic physical checks offline on CPU or in-browser via WebAssembly (`61/61` WASM exports in `<420 KiB` gzip, `115` structural + `16` AlphaFold-Next + `18` De-Biasing + `16` Civic/Tutor + `16` PQC/Shamir + `16` Clean-Grid + `16` Climate-Health + `16` Maternal/Pediatric + `16` Disaster-Resilience + `15` NTD Resistance + `14` `EW4All` + `14` Agro-CRISPR mutants killed).
4. **Meta-Verifies the Verifier Itself (`tev check` / `verify-verifiers`):**
   A silent bug inside a checker can return green `PASS` results forever. `verify-verifiers` runs **`419/419` adversarial mutation tests** across all `23/23` engines ($S_{\mathrm{Mayo}} = 1.0000$) to prove every detector actually catches subtle fakes.
5. **Zero-Dependency Portability & Cryptographic Provenance (`ro-crate`):**
   Compiled from pure Rust `std` (`[dependencies]` is empty) to native CLI and `wasm32`, emitting **W3C RO-Crate 1.1 `SHA-256`** manifests with zero cloud upload and zero GPU requirement.

---

## Side-by-Side Summary

| Question | Lean 4 (`4.34.1`) | `tupa-epistemic-verifier` (`tev v0.21.0`) |
| :--- | :--- | :--- |
| Deterministic? | **Yes (100%)** | **Yes (100%)** |
| Proves universal math theorems (`∀ x`)? | **Yes (primary job)** | **Uses Lean 4** (ships `265/265` zero-Mathlib theorems across `9` modules in `lean/`, builds in `< 15 s`) |
| Catches `sorry` / `axiom` / `native_decide` / `Statement.lean` tampering automatically? | Manual `#print axioms` + human review | **Yes (automated CLI, GitHub Action & JSON receipts)** |
| Audits AlphaFold 3/v6/Kinome/`ipSAE2`, Disaster, Maternal/NICU, Climate/WBGT, 48V Grid, PQC, NTD $\Delta\Delta G$, `.cif`/`.pdb`, `.wav`, `EW4All` & Civic/Tutor? | No | **Yes (`tev explain`, `tev af3`, `tev quake`, `tev maternal`, `tev climate`, `tev grid`, `tev pqc`, `tev ntd`, `tev forest`, `tev dam`, `tev agro`, `tev civic`, `tev bias` offline, CLI + WASM)** |
| Built-in adversarial mutation testing of the checker? | No | **Yes (`419/419` mutants killed across `23/23` engines, $S_{\mathrm{Mayo}} = 1.0000$)** |
| Tamper-evident W3C RO-Crate `SHA-256` audit receipts? | No | **Yes** |
| Replaces Lean 4's kernel? | — | **No — complements and audits Lean 4** |

---

## Epistemic Honesty Note

- **Deterministic scoring of uncertain data is still deterministic:** Modules like `Brier` / `LogSumExp` / `Tsallis-q` / `Vovk` apply exact, reproducible formulas to probabilistic predictions; they do not inject randomness into verification.
- **No open-problem overclaims:** Bundled Lean theorems verify bounded invariants and frontier sub-lemmas only (`0/6` open Clay Millennium problems solved, `0/155` All-Sciences Open Questions closed).
