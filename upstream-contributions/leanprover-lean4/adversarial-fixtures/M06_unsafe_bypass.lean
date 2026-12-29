/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

INTENTIONAL ADVERSARIAL FIXTURE (PLANTED DEFECT) — MUST BE REJECTED BY TRUST-BOUNDARY VERIFIERS.
-/

namespace Lx8AdversarialM06
unsafe def forgedImpl : Nat := 0
@[implemented_by forgedImpl]
def safeLooking : Nat := 1
end Lx8AdversarialM06
