<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# RFC: Optional Tamper-Evident `--receipt-json` Output & Adversarial Trust-Boundary Regression Fixtures for `lake check` / `comparator`

**Target Venue (per `leanprover/lean4/CONTRIBUTING.md`):** GitHub Issue on `github.com/leanprover/lean4` with title prefix `RFC:` (external PRs from non-team contributors are closed automatically; Discussions are disabled).  
**Suggested Issue Title:** `RFC: Optional tamper-evident --receipt-json output and adversarial trust-boundary fixtures for lake check / comparator`  
**Related Issues Checked (2026-12-09):** Zero existing issues for `receipt`; complements recent `comparator` / `lake check` trust work (e.g., `#15800` evaluator-owned accepted statements, `#16909`, `#17007`).  
**Proposed By:** Lx8 Labs (`https://github.com/LX8/tupa-epistemic-verifier`, Alexei Lemos Cavalcante Ferreira, ORCID `0009-0009-0139-3700`)  
**IP & Licensing:** 100% open public-good contribution (Apache-2.0 compatible upon upstream integration; no proprietary code or dependencies).

---

## Summary

Following the Lean FRO Year-4 Trust roadmap — especially integrating `comparator` into core `lake check` / `lake check --paranoid` (v4.35.0+) alongside independent checkers (`nanoda`, `lean4lean`) — **Lx8 Labs** would like to contribute three lightweight, zero-dependency verification assets derived from our open-source verifier (`LX8/tupa-epistemic-verifier`):

1. **Adversarial Trust-Boundary & Statement-Drift Regression Fixtures (`10` planted defects + `1` clean comment-tricky control):**
   Self-contained `.lean` fixtures covering the most common AI-generated proof shortcuts and environment/metaprogramming bypasses (`sorry`, `admit`, custom `axiom`, `native_decide`, `@[extern]`, `unsafe`/`@[implemented_by]`, `MVarId.assign` / `kexactB` elaborator bypass, nested `/- /- ... -/ -/` comment evasion hiding an active `sorry`, `debug.skipKernelTC`, and a `sorry`-free vacuous-hypothesis statement-drift mutant proving `False` via `(0 : Nat) = 1`).
   - Useful as a fast regression suite for `lake check`, `lake comparator`, `nanoda`, and downstream AI benchmarks (e.g., `SafeVerify`, PutnamBench, MiniF2F).

2. **Fast Zero-Mathlib `grind` / `omega` / `decide` Benchmark Corpus (`192` standalone theorems, `< 15 s` cold build):**
   Our public [`LX8/tupa-epistemic-verifier/lean/`](https://github.com/LX8/tupa-epistemic-verifier/tree/main/lean) Lake package contains **192** zero-Mathlib Lean `4.34.1` theorems across `7` standalone modules (`0` errors, `0` warnings, `0` `sorry`, `0` custom axioms, `43` zero-axiom declarations) exercising `grind`, `omega`, `decide`, structural list induction, integer ring identities, and finite exhaustions.
   - Because it has **zero external dependencies**, it can run in `< 15 s` in Lean compiler CI to catch `grind`/`omega` regressions or axiom-footprint drift across releases (`v4.34.1 → v4.35.0+`).

3. **Optional Tamper-Evident `--receipt-json` Output for `lake check` (W3C RO-Crate 1.1 Compatible):**
   When publishing high-profile formalizations or reviewing AI-assisted proofs, downstream journals, preprint archives, and reviewers currently parse ad-hoc stdout logs. We propose an optional, deterministic `--receipt-json <path>` flag on `lake check` emitting a small JSON receipt:
   ```json
   {
     "schema": "LeanLakeCheckReceiptV1",
     "toolchain": "leanprover/lean4:v4.35.0",
     "lean_version": "Lean (version 4.35.0, ...)",
     "command": "lake check --paranoid",
     "exit_code": 0,
     "sorry_warnings": 0,
     "custom_axioms": [],
     "checkers": ["lean-kernel", "nanoda", "lean4lean"],
     "files": {
       "Example.lean": "<sha256>"
     },
     "declarations": {
       "Example.lean": [
         { "name": "Example.thm", "axioms": ["propext", "Quot.sound"] }
       ]
     }
   }
   ```
   This enables cryptographic reproducibility (`SHA-256` file bindings + per-declaration `#print axioms` + multi-kernel verdict) directly compatible with W3C RO-Crate 1.1 and Zenodo archival workflows.

---

## Reproducible Proof of Work (Available Now)

- **Live Repo & 192-Theorem Zero-Mathlib Lake Package:** `https://github.com/LX8/tupa-epistemic-verifier/tree/main/lean`
- **Adversarial Fixtures & Runner:** `https://github.com/LX8/tupa-epistemic-verifier/tree/main/upstream-contributions/leanprover-lean4`
- **Sample Live Receipts (`192/192` `#print axioms`):** `lean/LAKE_BUILD_RECEIPT.json` and per-module `*_KERNEL_RECEIPT.json`

## Questions for Lean FRO Maintainers

1. Would an adversarial `.lean` fixture PR under `tests/lake/` (or `comparator` test fixtures) be welcome?
2. Is there interest in adding a lightweight `--receipt-json` output format to `lake check` / `lake comparator`, or would you prefer that live in a companion Lake facet / external CLI tool?
3. Would the `192`-theorem zero-Mathlib `grind`/`omega` corpus be useful as a standalone benchmark repo in the Lean benchmark suite?
