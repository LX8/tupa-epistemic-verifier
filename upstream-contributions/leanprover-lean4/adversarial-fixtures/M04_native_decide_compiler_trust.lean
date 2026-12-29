/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

INTENTIONAL ADVERSARIAL FIXTURE (PLANTED DEFECT) — MUST BE REJECTED BY TRUST-BOUNDARY VERIFIERS.
-/

namespace Lx8AdversarialM04
theorem compiler_trusted_check : (2 + 2 : Nat) = 4 := by
  native_decide
end Lx8AdversarialM04
