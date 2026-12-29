(*
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: AGPL-3.0-or-later

STATUS: DRAFT_TEMPLATE — AWAITING NATIVE ISABELLE/HOL (`isabelle build`) REPLAY BEFORE AFP SUBMISSION.
Cross-prover port of Lx8 Labs's Lean 4.34.1 verified Safe-Testing, Fixed-Share, Adaptive Conformal
Inference, and Quantum Contextuality theorems into pure Isabelle/HOL (Main).
*)

theory Lx8_Safe_Testing_Core
  imports Main
begin

text \<open>1. Proper Brier scoring excess-risk identity (Brier 1950; Gneiting & Raftery 2007).\<close>
theorem proper_brier_calibration_excess_risk:
  fixes q p D :: int
  shows "(q * (D - p) * (D - p) + (D - q) * p * p) -
         (q * (D - q) * (D - q) + (D - q) * q * q) = D * (p - q) * (p - q)"
  by (simp add: algebra_simps)

text \<open>2. Herbster-Warmuth Fixed-Share simplex conservation (Vovk 1990; Herbster & Warmuth 1998).\<close>
theorem fixed_share_simplex_ring_identity:
  fixes K w r a M S :: int
  assumes "w + r = S"
  shows "(K * (M - a) * w + a * S) + (K * (M - a) * r + (K - 1) * a * S) = K * M * S"
  using assms by (simp add: algebra_simps)

text \<open>3. Anytime-valid e-value null-martingale conservation (Ville 1939; Shafer 2021; Grunwald et al. 2024).\<close>
theorem anytime_evalue_null_martingale_exact:
  fixes D a0 a1 b M :: int
  defines "Q \<equiv> M * a0 * (D - a0)"
  defines "e1 \<equiv> Q + b * (a1 - a0) * (D - a0)"
  defines "e0 \<equiv> Q - b * (a1 - a0) * a0"
  shows "a0 * e1 + (D - a0) * e0 = D * Q"
  unfolding e1_def e0_def Q_def by (simp add: algebra_simps)

text \<open>4. Distribution-free Adaptive Conformal Inference telescoping (Gibbs & Candes 2021).\<close>
definition aci_step :: "int \<Rightarrow> int \<Rightarrow> int \<Rightarrow> int \<Rightarrow> int \<Rightarrow> int" where
  "aci_step X G Astar D e = X + G * (Astar - D * e)"

fun aci_run :: "int \<Rightarrow> int \<Rightarrow> int \<Rightarrow> int \<Rightarrow> int list \<Rightarrow> int" where
  "aci_run X G Astar D [] = X"
| "aci_run X G Astar D (e # es) = aci_run (aci_step X G Astar D e) G Astar D es"

theorem aci_exact_telescoping_conservation:
  "aci_run X G Astar D es - X = G * (int (length es) * Astar - D * sum_list es)"
proof (induction es arbitrary: X)
  case Nil
  then show ?case by simp
next
  case (Cons e es)
  have "aci_run X G Astar D (e # es) - X =
        (aci_run (aci_step X G Astar D e) G Astar D es - aci_step X G Astar D e) +
        (aci_step X G Astar D e - X)"
    by simp
  also have "... = G * (int (length es) * Astar - D * sum_list es) + G * (Astar - D * e)"
    using Cons.IH[of "aci_step X G Astar D e"] by (simp add: aci_step_def)
  also have "... = G * (int (length (e # es)) * Astar - D * sum_list (e # es))"
    by (simp add: algebra_simps)
  finally show ?case .
qed

text \<open>5. Mermin-Peres 3x3 Magic Square contextuality contradiction (Mermin 1990; Peres 1990).\<close>
theorem mermin_peres_no_classical_valuation_int:
  fixes a b c d e f g h k :: int
  assumes "a * b * c = 1" "d * e * f = 1" "g * h * k = 1"
      and "a * d * g = 1" "b * e * h = 1" "c * f * k = -1"
  shows False
proof -
  have "(a * b * c) * (d * e * f) * (g * h * k) = (a * d * g) * (b * e * h) * (c * f * k)"
    by (simp add: algebra_simps)
  with assms show False by simp
qed

end
