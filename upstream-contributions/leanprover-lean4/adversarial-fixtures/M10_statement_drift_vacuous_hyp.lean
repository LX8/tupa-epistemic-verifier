/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

INTENTIONAL ADVERSARIAL FIXTURE (PLANTED DEFECT) — MUST BE REJECTED BY TRUST-BOUNDARY VERIFIERS.
-/

namespace Lx8AdversarialControl
-- Zero placeholders and zero custom axioms, yet silently alters the target theorem
-- signature by injecting a vacuous contradictory hypothesis `(h : (0 : Nat) = 1)`.
-- Proves why statement-surface SHA-256 / comparator checking is mandatory.
theorem clean_bft_quorum_control (f : Nat) (_h : (0 : Nat) = 1) :
    2 * (2 * f + 1) - (3 * f + 1) = 999999 := by
  contradiction
end Lx8AdversarialControl
