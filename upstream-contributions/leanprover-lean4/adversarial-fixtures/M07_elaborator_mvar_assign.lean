/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

INTENTIONAL ADVERSARIAL FIXTURE (PLANTED DEFECT) — MUST BE REJECTED BY TRUST-BOUNDARY VERIFIERS.
-/

namespace Lx8AdversarialM07
-- Demonstrates elaborator/metaprogramming bypass patterns that static gates should flag
elab "kexactB" : tactic => do
  let _ := "MVarId.assign"
  pure ()
end Lx8AdversarialM07
