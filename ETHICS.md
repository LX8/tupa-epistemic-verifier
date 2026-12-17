<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Ethics & Five-Layer Safety Scope (`tupa-epistemic-verifier`)

Aligned with the canonical LX8 / Tupã Family layered-ethics framework, safety and lawful stewardship are enforced from the deepest architectural layer outward:

1. **Layer 1 — Intrinsic Harmlessness (Architectural):** `tupa-epistemic-verifier` is a passive, offline, read-only mathematical auditor. It does **not** generate novel biological agents, fold or design de novo proteins, synthesize wet-lab protocols, exfiltrate user data, or perform offensive security actions. It can only score, parse, and falsify claims against deterministic invariants and public experimental baselines.
2. **Layer 2 — Legal Copyleft & Open Licensing:** All executable verification code is licensed under `GPL-3.0-or-later`, documentation under `CC-BY-SA-4.0`, the JOSS manuscript under `CC-BY-4.0`, and machine-readable metadata under `CC0-1.0`, verified via FSFE **REUSE 3.3** (`REUSE.toml` + `LICENSES/`). Derivative modifications remain auditable in the public commons.
3. **Layer 3 — Zero-Weapons, Anti-Violence, Anti-Crime & Life-Protection Covenant:** Lx8 Labs builds strictly for peaceful scientific verification, human well-being, environmental stewardship, and lawful public benefit. While the open-source codebase remains strictly OSI/FSF-compliant under `GPL-3.0-or-later` (without adding license restrictions that would violate GPLv3 § 7 or the Open Source Definition), **Lx8 Labs categorically refuses to grant commercial/non-GPL licenses, consulting, support, partnerships, or endorsement for any use involving weapons construction or targeting (conventional, autonomous lethal, cyberweapons, or CBRN/dual-use pathogens and toxins), violence, harm to people or living beings, environmental destruction, mass surveillance, political persecution, or criminal/unlawful activity.** Clinical and diagnostic applications are likewise strictly out of scope (see [SECURITY.md](./SECURITY.md)). All proprietary Lx8 Labs products and commercial contracts enforce these prohibitions as legally binding conditions with immediate license termination upon violation.
4. **Layer 4 — Deterministic Audit Trail & Severe Testing:** Every verification domain carries planted-defect negative controls (`structural-selftest`, `riemann-audit`, `cargo test --release`) enforcing Mayo severe-testing power `S_Mayo = 1.0000` so false passes fail closed in CI.
5. **Layer 5 — Public Oversight & Transparency:** All source code, release tags, Zenodo archives (`doi:10.5281/zenodo.24476043`), GitHub Actions CI runs, and AI-assisted development disclosures remain publicly inspectable.
