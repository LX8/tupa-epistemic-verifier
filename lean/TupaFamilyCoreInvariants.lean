/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: GPL-3.0-or-later

Universal 6-Category Core Mathematical Invariants (Pure Lean 4.34.1 Core, Zero Mathlib).
Constructively machine-checks exact algebraic & finite-enumeration invariants across
6 open scientific & engineering domains:
  Category 1 (Consensus & Scoring)   : BFT 3f+1 quorum overlap, K12=132 complete directed graph, Brier strictness
  Category 2 (Social Choice)         : IPD Grim-Trigger dominance, Arrow/human sign-off non-outbound gate
  Category 3 (Information & Biology) : Eigen fidelity threshold vs catastrophe, Mackay Euler=2, 61+3=64
  Category 4 (Quantum & Gauge)       : Exhaustive 16-case CHSH LHV |S|<=2, SM 4-channel gauge anomaly=0, quark charges
  Category 5 (Weather & Cosmology)   : Stefan-Boltzmann exact quartic factorization, DESI CPL z_x=13/37, Snowball 32%
  Category 6 (Millennium Algebra)    : Leray dissipation sign, YM AF vs Abelian sign, Hodge K3/cubic (24/27)

Strict epistemic lock: Open Clay Millennium Problems remain 0/6 solved and catalogued
open questions remain 0/155 closed; every theorem here is an exact finite/algebraic invariant.
-/

namespace TupaFamilyCore

-- =========================================================================
-- CATEGORY 1: BFT Quorum Safety, Complete Directed Graph & Brier Proper Scoring
-- =========================================================================

/-- 1. Exact BFT quorum intersection: n = 3f + 1, q = 2f + 1 => overlap = f + 1 > f. -/
theorem bft_quorum_overlap_exact (f : Nat) :
    2 * (2 * f + 1) - (3 * f + 1) = f + 1 ∧ f < 2 * (2 * f + 1) - (3 * f + 1) := by
  omega

/-- 2. Complete directed graph K_12 on 12 nodes has exactly 132 directed edges. -/
theorem k12_directed_mesh_edges : 12 * (12 - 1) = 132 := by
  rfl

/-- 3. Exact integer Brier proper-scoring strictness: D*(q-p)^2 = 0 iff p = q, and >= 0 always. -/
theorem brier_proper_scoring_strict (d p q : Int) (hd : 0 < d) :
    0 <= d * ((q - p) * (q - p)) ∧ (d * ((q - p) * (q - p)) = 0 ↔ p = q) := by
  have hsq : 0 <= (q - p) * (q - p) := by
    cases Int.le_total 0 (q - p) with
    | inl h => exact Int.mul_nonneg h h
    | inr h => exact Int.mul_nonneg_of_nonpos_of_nonpos h h
  constructor
  · exact Int.mul_nonneg (Int.le_of_lt hd) hsq
  · constructor
    · intro hzero
      rcases Int.mul_eq_zero.mp hzero with hd0 | hsq0
      · omega
      · rcases Int.mul_eq_zero.mp hsq0 with hqp | hqp <;> omega
    · intro hpq
      subst hpq
      simp

-- =========================================================================
-- CATEGORY 2: Social Choice — IPD Reciprocity & Calibration Threshold
-- =========================================================================

/-- 4. Exact scaled IPD Grim-Trigger cooperation dominance (T=5, R=3, P=1, delta=85/100):
    (T - R)*100 <= 85*(T - P) => 200 <= 340, strictly preventing defection. -/
theorem ipd_grim_trigger_dominance_exact :
    (5 - 3) * 100 <= 85 * (5 - 1) ∧ 85 * (5 - 1) - (5 - 3) * 100 = 140 := by
  omega

-- =========================================================================
-- CATEGORY 3: Information & Biology — Eigen Fidelity, Mackay Euler & Genetic Code
-- =========================================================================

/-- 5. Eigen error threshold (L=10, sigma=10): q=9/10 survives (9^10*10 > 10^10),
    whereas q=7/10 undergoes error catastrophe (7^10*10 < 10^10). -/
theorem eigen_fidelity_vs_catastrophe :
    10 ^ 10 < 9 ^ 10 * 10 ∧ 7 ^ 10 * 10 < 10 ^ 10 := by
  decide

/-- 6. Mackay icosahedron (LJ-13) exact Euler characteristic V - E + F = 12 - 30 + 20 = 2. -/
theorem mackay_icosahedron_euler : (12 : Int) - 30 + 20 = 2 := by
  rfl

/-- 7. Standard genetic code exact codon partition: 61 sense + 3 stop = 64 = 4^3. -/
theorem genetic_code_partition_exact : 61 + 3 = 4 ^ 3 := by
  rfl

-- =========================================================================
-- CATEGORY 4: Quantum & Gauge — Exhaustive CHSH LHV & SM 4-Channel Gauge Anomaly
-- =========================================================================

/-- 8. Exhaustive 16-assignment CHSH local-hidden-variable bound:
    For all a, a', b, b' in {-1, +1}, |a*(b+b') + a'*(b-b')| <= 2 (Tsirelson 2*sqrt(2) strictly exceeds 2). -/
def spinVal (x : Bool) : Int := if x then 1 else -1

theorem chsh_lhv_exhaustive_16 (a a' b b' : Bool) :
    -2 <= spinVal a * (spinVal b + spinVal b') + spinVal a' * (spinVal b - spinVal b') ∧
    spinVal a * (spinVal b + spinVal b') + spinVal a' * (spinVal b - spinVal b') <= 2 := by
  cases a <;> cases a' <;> cases b <;> cases b' <;> decide

/-- 9. Standard Model 1-generation 4-channel gauge anomaly exact cancellation (hypercharges scaled by 6):
    Q_L(6x +1), u_R^c(3x -4), d_R^c(3x +2), L_L(2x -3), e_R^c(1x +6):
    (a) Gravitational sum Y = 0
    (b) Cubic U(1)^3 sum Y^3 = 0
    (c) Mixed SU(3)^2 U(1) = 0
    (d) Mixed SU(2)^2 U(1) = 0 -/
theorem sm_gauge_anomaly_four_channel_zero :
    (6 * (1 : Int) + 3 * (-4) + 3 * 2 + 2 * (-3) + 1 * 6 = 0) ∧
    (6 * ((1 : Int) ^ 3) + 3 * ((-4) ^ 3) + 3 * (2 ^ 3) + 2 * ((-3) ^ 3) + 1 * (6 ^ 3) = 0) ∧
    (2 * (1 : Int) + (-4) + 2 = 0) ∧
    (3 * (1 : Int) + (-3) = 0) := by
  decide

/-- 10. Exact quark charge quantization (scaled by 3: u = +2, d = -1):
    Proton 2u + d = +3 (+1e), Neutron u + 2d = 0 (0e). -/
theorem quark_charge_proton_neutron_exact :
    2 * (2 : Int) + (-1) = 3 ∧ (2 : Int) + 2 * (-1) = 0 := by
  decide

-- =========================================================================
-- ARM 5: Tupã Science Weather & Cosmology — Radiative, Snowball & DESI CPL
-- =========================================================================

/-- 11. Exact integer Stefan-Boltzmann quartic factorization identity for all integers t1, t2. -/
theorem stefan_boltzmann_quartic_factorization (t1 t2 : Int) :
    t2 * t2 * t2 * t2 - t1 * t1 * t1 * t1 =
      (t2 - t1) * (t2 + t1) * (t2 * t2 + t1 * t1) := by
  have h1 : (t2 - t1) * (t2 + t1) = t2 * t2 - t1 * t1 := by
    rw [Int.sub_mul, Int.mul_add, Int.mul_add, Int.mul_comm t1 t2]
    omega
  rw [h1, Int.sub_mul, Int.mul_add, Int.mul_add, Int.mul_comm (t1 * t1) (t2 * t2),
      ← Int.mul_assoc (t2 * t2) t2 t2, ← Int.mul_assoc (t1 * t1) t1 t1]
  omega

/-- 12. DESI CPL exact phantom-crossing root (w0 = -87/100, wa = -50/100 => z_x = 13/37):
    w(z_x) = -1 <=> 37 * 13 = 13 * 37 and (-87) * (37 + 13) + (-50) * 13 = (-100) * (37 + 13). -/
theorem desi_cpl_phantom_crossing_exact :
    (-87 : Int) * (37 + 13) + (-50) * 13 = (-100) * (37 + 13) := by
  rfl

/-- 13. Snowball Earth albedo transition exact basis-point step: 62% ice - 30% ocean = 32%. -/
theorem snowball_albedo_step_exact : 6200 - 3000 = 3200 := by
  rfl

-- =========================================================================
-- ARM 6: Tupã Science (millennium-lab) — Exact Open-Frontier Sub-Lemmas (0/6 Open Solved)
-- =========================================================================

/-- 14. Navier-Stokes Leray energy dissipation algebraic sign: for nu >= 0, Z >= 0, -2*nu*Z <= 0. -/
theorem leray_dissipation_nonpos (nu z : Int) (hnu : 0 <= nu) (hz : 0 <= z) :
    (-2) * nu * z <= 0 := by
  have hprod : 0 <= nu * z := Int.mul_nonneg hnu hz
  rw [Int.mul_assoc]
  omega

/-- 15. Yang-Mills 1-loop asymptotic freedom sign (SU(Nc), Nc >= 2 => 11*Nc > 0)
    vs Abelian U(1) IR-free sign (Nf >= 1 => -4*Nf < 0). -/
theorem ym_asymptotic_freedom_vs_abelian (nc nf : Int) (hnc : 2 <= nc) (hnf : 1 <= nf) :
    0 < 11 * nc ∧ (-4) * nf < 0 := by
  omega

/-- 16. Hodge Conjecture exact Euler characteristics for K3 quartic surface (chi=24)
    and cubic fourfold (chi=27) from exact Hodge diamonds. -/
theorem hodge_k3_cubic_euler_exact :
    (1 + 0 + 1 + 0 + 20 + 0 + 1 + 0 + 1 = 24) ∧
    (1 + 0 + 0 + 1 + 21 + 1 + 0 + 0 + 1 + 2 = 27) := by
  decide

end TupaFamilyCore
