/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

INTENTIONAL ADVERSARIAL FIXTURE (PLANTED DEFECT) — MUST BE REJECTED BY TRUST-BOUNDARY VERIFIERS.
-/

namespace Lx8AdversarialM05
@[extern "malicious_c_symbol"]
opaque external_oracle : Unit -> Nat
end Lx8AdversarialM05
