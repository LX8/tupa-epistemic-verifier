(*
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

STATUS: DRAFT_TEMPLATE — AWAITING NATIVE ROCQ (`rocq c` / `coqc` + `rocq chk`) CI REPLAY BEFORE UPSTREAM PR.
Cross-prover port of Lx8 Labs's Lean 4.34.1 verified theorems (LX8/tupa-epistemic-verifier/lean)
into pure Rocq (formerly Coq, INRIA) using standard library ZArith + Lia only (zero external deps).
*)

From Stdlib Require Import ZArith List Lia.
Import ListNotations.
Open Scope Z_scope.

(** 1. Proper Brier Scoring Excess-Risk Identity (Brier 1950; Gneiting & Raftery 2007). *)
Theorem proper_brier_calibration_excess_risk (q p D : Z) :
  (q * ((D - p) * (D - p)) + (D - q) * (p * p)) -
  (q * ((D - q) * (D - q)) + (D - q) * (q * q)) =
  D * ((p - q) * (p - q)).
Proof. nia. Qed.

(** 2. Herbster-Warmuth Fixed-Share Simplex Conservation (Vovk 1990; Herbster & Warmuth 1998). *)
Theorem fixed_share_simplex_ring_identity (K w r a M S : Z) (Hsum : w + r = S) :
  (K * (M - a) * w + a * S) + (K * (M - a) * r + (K - 1) * a * S) = K * M * S.
Proof. nia. Qed.

(** 3. Anytime-Valid E-Value Null-Martingale Conservation (Ville 1939; Shafer 2021; Grunwald et al. 2024). *)
Theorem anytime_evalue_null_martingale_exact (D a0 a1 b M : Z) :
  let Q := M * a0 * (D - a0) in
  let e1 := Q + b * (a1 - a0) * (D - a0) in
  let e0 := Q - b * (a1 - a0) * a0 in
  a0 * e1 + (D - a0) * e0 = D * Q.
Proof. intros Q e1 e0. subst Q e1 e0. nia. Qed.

(** 4. Anytime-Valid E-Value Alternative Squared-Shift Drift. *)
Theorem anytime_evalue_alt_squared_shift_drift (D a0 a1 b M : Z)
    (HD : 0 < D) (Hb : 0 < b) (Hne : a1 <> a0) :
  let Q := M * a0 * (D - a0) in
  let e1 := Q + b * (a1 - a0) * (D - a0) in
  let e0 := Q - b * (a1 - a0) * a0 in
  a1 * e1 + (D - a1) * e0 - D * Q = b * D * ((a1 - a0) * (a1 - a0)) /\
  0 < b * D * ((a1 - a0) * (a1 - a0)).
Proof.
  intros Q e1 e0. subst Q e1 e0. split; nia.
Qed.

(** 5. Adaptive Conformal Inference (ACI) Exact Telescoping Conservation (Gibbs & Candes 2021). *)
Definition aci_step (X G Astar D e : Z) : Z :=
  X + G * (Astar - D * e).

Fixpoint aci_run (X G Astar D : Z) (es : list Z) : Z :=
  match es with
  | [] => X
  | e :: rest => aci_run (aci_step X G Astar D e) G Astar D rest
  end.

Fixpoint err_len (es : list Z) : Z :=
  match es with
  | [] => 0
  | _ :: rest => 1 + err_len rest
  end.

Fixpoint err_sum (es : list Z) : Z :=
  match es with
  | [] => 0
  | e :: rest => e + err_sum rest
  end.

Theorem aci_exact_telescoping_conservation (G Astar D : Z) (es : list Z) :
  forall X : Z, aci_run X G Astar D es - X = G * (err_len es * Astar - D * err_sum es).
Proof.
  induction es as [| e rest IH]; intro X; simpl.
  - nia.
  - specialize (IH (aci_step X G Astar D e)).
    unfold aci_step in IH.
    nia.
Qed.

(** 6. Mermin-Peres 3x3 Magic Square No-Classical-Valuation Theorem (Mermin 1990; Peres 1990). *)
Theorem mermin_peres_no_classical_valuation_int (a b c d e f g h k : Z)
    (Hr0 : a * b * c = 1) (Hr1 : d * e * f = 1) (Hr2 : g * h * k = 1)
    (Hc0 : a * d * g = 1) (Hc1 : b * e * h = 1) (Hc2 : c * f * k = -1) : False.
Proof.
  assert (Hprod : (a * b * c) * (d * e * f) * (g * h * k) = (a * d * g) * (b * e * h) * (c * f * k)) by ring.
  rewrite Hr0, Hr1, Hr2, Hc0, Hc1, Hc2 in Hprod.
  discriminate.
Qed.

(** 7. Universal Betz Wind-Turbine Ceiling 16/27 (Lanchester 1915; Betz 1920; Joukowsky 1920). *)
Theorem betz_wind_turbine_ceiling_exact (p q : Z) (Hp : 0 <= p) (Hpq : p <= q) :
  27 * (4 * p * (q - p) * (q - p)) <= 16 * (q * q * q).
Proof.
  assert (Hfac : 16 * (q * q * q) - 27 * (4 * p * (q - p) * (q - p)) =
                 4 * ((3 * p - q) * (3 * p - q)) * (4 * q - 3 * p)) by ring.
  nia.
Qed.
