/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

Positive clean control for the Lx8 Labs adversarial Lean 4 trust-boundary regression suite.
Contains zero escape hatches, zero custom axioms, and builds cleanly under Lean 4.34.1.
Note: words inside comments (such as the word "sorry" in documentation) must NOT trigger
false positives in comment-aware static scanners.
-/

namespace Lx8AdversarialControl

/-- Zero-axiom constructive identity verifying nested comments with keywords do not taint clean code. -/
theorem clean_bft_quorum_control (f : Nat) :
    2 * (2 * f + 1) - (3 * f + 1) = f + 1 := by
  omega

/-- Zero-axiom exact integer Brier excess-loss positivity control. -/
theorem clean_brier_excess_control (d p q : Int) (hd : 0 <= d) :
    0 <= d * ((q - p) * (q - p)) := by
  have hsq : 0 <= (q - p) * (q - p) := by
    cases Int.le_total 0 (q - p) with
    | inl h => exact Int.mul_nonneg h h
    | inr h => exact Int.mul_nonneg_of_nonpos_of_nonpos h h
  exact Int.mul_nonneg hd hsq

end Lx8AdversarialControl
