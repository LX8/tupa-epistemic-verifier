<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Lx8 Labs — IP-Safe Upstream Contribution Packs (`leanprover`, `physlib`, `mathlib4` & Multi-ITP Peers)

**Publisher:** [Lx8 Labs](https://lx8labs.com) (`github.com/LX8`, Berlin, Germany)  
**Author:** Alexei Lemos Cavalcante Ferreira ([ORCID 0009-0009-0139-3700](https://orcid.org/0009-0009-0139-3700))

This directory packages **100% IP-safe, self-contained, review-ready public-good contributions** prepared by Lx8 Labs for [`github.com/leanprover`](https://github.com/leanprover) (Lean FRO) and vetted public-interest / academic formal-verification communities worldwide.

## Strict IP & Verification Boundary

1. **Zero Proprietary Lx8 Labs IP:** None of Lx8 Labs's private local-first software engines (`Tupã` Life-OS, `aimem` pro memory/federation engine, `Curupira` security shield, `Tupã Artesão` native IDE, `Uirapuru` events engine, internal frontier hunters, or unpublished private pipelines) is included or referenced.
2. **Honest Compiler-Verification Demarcation:**
   - Every **Lean `4.34.1`** positive contribution file in this directory is **locally kernel-compiled (`lean` `4.34.1`, `0` errors, `0` warnings, `0` `sorry`, `0` custom axioms)** and verified by `#print axioms`.
   - Every **adversarial fixture** in `leanprover-lean4/adversarial-fixtures/` is an *intentional planted defect* verifying fail-closed rejection (`10/10` caught, `1/1` clean control accepted, $S_{\mathrm{Mayo}} = 1.0000$).
   - Every **cross-prover template** (`Rocq .v`, `Isabelle .thy`, `Agda .agda`) is explicitly marked **`DRAFT_TEMPLATE`** until replayed by its native compiler (`coqc`/`rocq`, `isabelle`, `agda`) in the target upstream CI.

## Directory Map

| Pack | Target Upstream Ecosystem | Governance / Ethos | Local Verification Status | Key Files |
| :--- | :--- | :--- | :--- | :--- |
| **1. Lean 4 Trust & Receipts** | [`leanprover/lean4`](https://github.com/leanprover/lean4) (`lake check`, `comparator`, `nanoda`, `lean4lean`, `SafeVerify`) | 501(c)(3) Nonprofit FRO · Apache-2.0 | **VERIFIED** (`lean 4.34.1` clean control + `10/10` adversarial fixtures caught) | [`leanprover-lean4/RFC_LAKE_CHECK_ADVERSARIAL_AND_RECEIPT_JSON.md`](./leanprover-lean4/RFC_LAKE_CHECK_ADVERSARIAL_AND_RECEIPT_JSON.md), [`run_adversarial_suite.sh`](./leanprover-lean4/run_adversarial_suite.sh) |
| **2. Physics & QEC (`physlib`)** | [`leanprover-community/physlib`](https://github.com/leanprover-community/physlib) (formerly `PhysLean` / `HepLean` + `Lean-QuantumInfo`) | Open academic physics community · Apache-2.0 | **VERIFIED** (`lean 4.34.1` `9/9` theorems, `0` errors, `0` warnings, `0` custom axioms) | [`physlib/Lx8PhysicsContributions.lean`](./physlib/Lx8PhysicsContributions.lean), [`PROPOSAL_PHYSLIB_QEC_AND_EXACT_PHYSICS.md`](./physlib/PROPOSAL_PHYSLIB_QEC_AND_EXACT_PHYSICS.md) |
| **3. Safe Testing & Online Learning (`mathlib4`)** | [`leanprover-community/mathlib4`](https://github.com/leanprover-community/mathlib4) | Open mathematician community · Apache-2.0 | **VERIFIED** (`lean 4.34.1` `13/13` theorems, `0` errors, `0` warnings, `0` custom axioms) | [`mathlib4/SafeTestingOnlineBounds.lean`](./mathlib4/SafeTestingOnlineBounds.lean), [`PROPOSAL_MATHLIB4_ONLINE_LEARNING_SAFE_TESTING.md`](./mathlib4/PROPOSAL_MATHLIB4_ONLINE_LEARNING_SAFE_TESTING.md) |
| **4. Multi-ITP Cross-Prover & Open Math** | **Rocq** (INRIA), **Isabelle/AFP** (TU Munich / Cambridge), **Agda** (Chalmers), **Metamath/MM0** (CC0), **`teorth/equational_theories`**, **`PrimeNumberTheoremAnd`** | Public academic / nonprofit / CC0 open knowledge | **SPEC + `DRAFT_TEMPLATE`s** (awaiting native `coqc`/`isabelle`/`agda` CI replay) | [`cross-prover/MULTI_ITP_VERIFICATION_SPEC.md`](./cross-prover/MULTI_ITP_VERIFICATION_SPEC.md), [`Lx8SafeTestingAndQuantumCore.v`](./cross-prover/Lx8SafeTestingAndQuantumCore.v), [`Lx8_Safe_Testing_Core.thy`](./cross-prover/Lx8_Safe_Testing_Core.thy), [`Lx8ConstructiveCore.agda`](./cross-prover/Lx8ConstructiveCore.agda) |
