<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Lx8 Labs — IP-Safe Upstream Contribution Guide for `leanprover` & Open-Science Peer Provers

**Publisher:** [Lx8 Labs](https://lx8labs.com) (`github.com/LX8`) · Berlin, Germany  
**Purpose:** Define concrete, high-value, **IP-safe** open-source contributions that Lx8 Labs can offer to **`github.com/leanprover` (Lean FRO)** and vetted public-interest / open-science formal-verification ecosystems worldwide — strengthening proof-assistant soundness, multi-kernel verification, and open-science libraries **without** exposing Lx8 Labs's proprietary local-first software IP.

---

## 1. Strict IP Boundary (Open Public Good vs. Protected Lx8 Labs IP)

| Contribute Openly Upstream (Public Good) | Keep Private inside Lx8 Labs (Protected IP) |
| :--- | :--- |
| Adversarial Lean 4 trust-boundary & elaborator-bypass test fixtures (`sorry`, `admit`, `axiom`, `native_decide`, `@[extern]`, `unsafe`, `skipKernelTC`, `MVarId.assign`, `kexactB`, `kcopy`, nested comment/string evasion, `Statement.lean` drift mutants) | Private multi-agent runtime orchestration (`Tupã` Life-OS, `aimem` pro memory/federation engine, `Curupira` fleet/RF shield, `Tupã Artesão` native IDE, `Uirapuru` live-events platform) |
| Zero-Mathlib `grind`/`omega` regression suite (`192` standalone Lean `4.34.1` theorems compiling in `< 15 s` with zero dependencies) | Proprietary closed-loop frontier optimization heuristics, internal cluster orchestration, and private domain datasets |
| Reusable pure mathematical & physical lemmas (e.g., exact-integer Brier/Murphy shrinkage, Herbster–Warmuth Fixed-Share simplex conservation, Ville e-value martingale conservation, Gibbs–Candès ACI telescoping, Pauli/Clifford, 4-channel chiral anomalies, Betz 16/27, Steane `[[7,1,3]]`, Mermin–Peres) | Commercial product UX, desktop/mobile native clients, and unreleased research pipelines |
| Open provenance schemas (`Lean4LakeBuildReceiptV1`, W3C RO-Crate 1.1 SHA-256 receipts, multi-kernel `lake check --paranoid` / `nanoda` audit envelopes) | Private signing keys, internal fleet topology, and operational telemetry |

---

## 2. Concrete Ways Lx8 Labs Can Help `github.com/leanprover` (Lean FRO)

**Governance & Mission Verification:** The **Lean Focused Research Organization (Lean FRO)** is a 501(c)(3) nonprofit building Lean 4 as an open-source public good (backed by Simons Foundation / Sloan Foundation / philanthropic funding; core roadmap emphasizes **Trust, Rigor, and Independent Multi-Kernel Verification**, including merging `leanprover/comparator` into core `lake check` / `lake check --paranoid` in Lean `v4.35.0` alongside independent checkers like `nanoda` and `lean4lean`).

1. **`leanprover/lean4` (`lake check` / `lake comparator` in `v4.35.0+`):**
   - **Adversarial Trust-Boundary Regression Fixtures:** Contribute a clean, self-contained suite of *planted-defect* `.lean` test cases (the `12/12` CMI statement-fidelity mutants + elaborator-bypass & comment-obfuscation probes from `src/lib.rs` / `tests/cmi_fidelity_tests.rs`) so `lake check --paranoid` and `lake comparator` are continuously regression-tested against AI-generated proof shortcuts.
   - **Zero-Mathlib `grind`/`omega` Benchmark Corpus:** Offer this 7-module, `192`-theorem zero-Mathlib Lake package (`lean/`) as a fast (`< 15 s`) CI benchmark for `grind`/`omega` soundness and compile-time regressions across Lean 4 releases (`v4.34.1 → v4.35.0+`).
   - **Deterministic Tamper-Evident Receipt Output (`--receipt-json` RFC):** Propose an optional JSON receipt format for `lake check` recording exact toolchain commit, per-file SHA-256, `#print axioms` output, and multi-kernel verdict (`official` + `nanoda` + `lean4lean`) compatible with W3C RO-Crate 1.1.
2. **`leanprover-community/physlib` (formerly `PhysLean` / `HepLean` + `Lean-QuantumInfo`):**
   - **Governance:** Community-run open-science repository under `leanprover-community`, initiated by Joseph Tooby-Smith (University of Bath), dedicated to open digitalization of physics & quantum information.
   - **IP-Safe Upstream PRs:** Offer clean, Mathlib-adapted ports of our verified physics & quantum-information modules (`mermin_peres_no_classical_valuation_int`, `steane_css_and_logical_algebra`, `wootters_zurek_no_cloning_orthogonality`, `qec_singleton_bound_and_laflamme_saturation`, `pauli_clifford_vector_square_norm`, `sm_gauge_anomaly_cancellation_exact`, `christodoulou_ruffini_kerr_mass_formula`, `betz_wind_turbine_ceiling_exact`).
3. **`leanprover-community/mathlib4`:**
   - **Governance:** Open, community-stewarded Apache-2.0 mathematical library.
   - **IP-Safe Upstream PRs:** Contribute general, dependency-clean algebraic/statistical lemmas from `OnlineLearningStatisticalBounds.lean` (exact-integer Brier/Murphy convex shrinkage, Herbster–Warmuth Fixed-Share simplex conservation, Ville e-value martingale conservation, and Gibbs–Candès ACI exact telescoping conservation by structural induction).
4. **`nanoda` (Rust independent kernel) & `GasStationManager/SafeVerify`:**
   - **IP-Safe Contribution:** Share our zero-dependency Rust `.lean` lexical/trust-boundary pre-scanner test vectors and `.olean`/environment-hacking negative controls (hardening AI-benchmark pipelines like PutnamBench and MiniF2F against metaprogramming bypasses without touching Lx8 Labs's private engines).

---

## 3. Vetted Global Open-Science & Public-Interest Formal-Verification Peer Projects

All projects below were audited for **public-interest open-source governance, academic/nonprofit stewardship, transparency, and alignment with open-knowledge values**:

| Project | Governance / Stewardship | License / Ethos | IP-Safe Way Lx8 Labs Can Help |
| :--- | :--- | :--- | :--- |
| **Lean FRO (`github.com/leanprover`)** | 501(c)(3) Nonprofit FRO | Apache-2.0 · Open public good | Adversarial `lake check`/`comparator` mutant fixtures, `192`-theorem zero-Mathlib `grind`/`omega` benchmark, W3C RO-Crate JSON receipt RFC |
| **Physlib (`leanprover-community/physlib`)** | Open academic physics & quantum-info community | Apache-2.0 · Open science | Contribute QEC (Steane, Singleton, Mermin–Peres), Pauli/Clifford, SM anomaly, Kerr/Betz exact proofs |
| **Mathlib (`leanprover-community/mathlib4`)** | Open global mathematician community | Apache-2.0 · Open mathematics | Contribute online-learning & safe-testing exact theorems (Fixed-Share, Ville e-values, ACI telescoping) |
| **Rocq (`rocq-prover/rocq`, formerly Coq)** | **INRIA** (French national public research institute) & open consortium | LGPL-2.1 · Public academic research | Cross-prover (Lean 4 ↔ Rocq) benchmark ports of our zero-dependency exact-integer suite + shared adversarial AI-proof verification spec (interoperating with *ITPEval* / multi-ITP trust benchmarks) |
| **Isabelle / AFP (`isabelle.in.tum.de`)** | **TU Munich** & **University of Cambridge** | BSD-3-Clause · Open academic | Submit a self-contained AFP entry mirroring our Safe-Testing / Fixed-Share / Ville / ACI exact-integer theorems + cross-checker receipt schema |
| **Agda (`agda/agda`)** | **Chalmers University of Technology** & open PLT community | MIT · Open academic constructive math | Contribute purely constructive (0-axiom, 0-`Classical.choice`) fragments from `HumanityEnvironmentInvariants.lean` and `OnlineLearningStatisticalBounds.lean` as constructive proof benchmarks |
| **Metamath & Metamath Zero (`metamath` / `mm0`)** | Open minimalist public-domain verification community | CC0 / Public Domain | Align our minimal zero-axiom theorems (`0` axioms in `#print axioms`) and independent kernel verification receipts with Metamath's minimal-TCB philosophy |
| **Equational Theories (`teorth/equational_theories`) & `PrimeNumberTheoremAnd`** | Open collaborative public-interest math (Terence Tao, Alex Kontorovich & global volunteers) | Apache-2.0 · Open collaborative math | Offer zero-dependency Rust/WASM statement-fidelity & anti-`sorry` CI auditing (`tupa-epistemic-verifier audit-lean`) for large crowdsourced / AI-assisted PR queues |
| **Open Global-Health & Reproducible Science (DNDi / JOSS / FSFE REUSE / W3C RO-Crate)** | Public-interest nonprofit & open-science standards bodies | GPL-3.0 / CC-BY / open standards | Continue publishing zero-dependency offline biophysics audits (6 neglected-disease targets), REUSE 3.3 manifests, and tamper-evident RO-Crate receipts |

---

## 4. Upstream Submission Protocol (Human-Gated)

Lx8 Labs never opens unsolicited spam PRs on external repositories. Every upstream contribution follows four gates:
1. **Verify locally first** in `LX8/tupa-epistemic-verifier` (`lake build`, `cargo test --release`, `0` `sorry`, `0` warnings, `0` OPSEC leaks, REUSE 3.3 pass).
2. **Audit IP boundary** to confirm zero leakage of proprietary Lx8 Labs platform code or unpublished commercial IP.
3. **Open a concise Discussion / Issue / RFC first** on the target upstream repository (`leanprover/lean4`, `leanprover-community/physlib`, `rocq-prover/rocq`, etc.) citing this live verified package as reproducible proof of work.
4. **Submit focused, idiomatic PRs** only after maintainer alignment and human sign-off.

---

## 5. Ready-to-Submit Contribution Packs in This Repository

All four IP-audited upstream packs are packaged in [`../upstream-contributions/`](../upstream-contributions/):
- [`../upstream-contributions/leanprover-lean4/`](../upstream-contributions/leanprover-lean4/) — `10/10` adversarial trust-boundary fixtures + `CleanControl.lean` + `run_adversarial_suite.sh` + `RFC_LAKE_CHECK_ADVERSARIAL_AND_RECEIPT_JSON.md`.
- [`../upstream-contributions/physlib/`](../upstream-contributions/physlib/) — Kernel-verified `Lx8PhysicsContributions.lean` (`9/9`) + `PROPOSAL_PHYSLIB_QEC_AND_EXACT_PHYSICS.md`.
- [`../upstream-contributions/mathlib4/`](../upstream-contributions/mathlib4/) — Kernel-verified `SafeTestingOnlineBounds.lean` (`13/13`) + `PROPOSAL_MATHLIB4_ONLINE_LEARNING_SAFE_TESTING.md`.
- [`../upstream-contributions/cross-prover/`](../upstream-contributions/cross-prover/) — `MULTI_ITP_VERIFICATION_SPEC.md` + `DRAFT_TEMPLATE` ports for Rocq, Isabelle/HOL, and Agda.
