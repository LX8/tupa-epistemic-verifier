/-
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: GPL-3.0-or-later

tupa-epistemic-verifier — AlphaFold 3, Dunbrack ipSAE2, AFDB v6 & AlphaFold Kinome Invariants
(Pure Lean 4.34.1, zero Mathlib).
Scope: Machine-checks 8 exact algebraic, order-theoretic, and domain-demarcation theorems mirroring
Engine #10 (`src/alphafold_next.rs`):
  1. AlphaFold 3 clash-penalty strict dominance (`0.8*ipTM + 0.2*pTM + 0.5*dis - 100*has_clash`)
  2. AlphaFold 3 monomer-vs-multimer ranking limit reduction (`ipTM = pTM`)
  3. Dunbrack (2025) ipSAE PAE-threshold disordered-tail rescue inequality
  4. Dunbrack ipSAE2 / Zhang-Skolnick Lorentzian PAE kernel strict monotonicity
  5. Directional ipSAE_min <= ipSAE_max & empty-interface mirage collapse
  6. AlphaFold Kinome (Dec 2026) Ser/Thr-only domain gate (deterministic Tyrosine abstention)
  7. AlphaFold Kinome 0-indexed bulk ID to 1-indexed UniProt site bijection
  8. AlphaFold DB v6 (>50% pLDDT < 50) uncropped whole-protein rigid docking exclusion
Status: Official Lean 4.34.1 kernel checked (`lake build`), 0 placeholders, 0 custom axioms.
-/

namespace AlphaFoldCofoldingInvariants

/-- 1. AlphaFold 3 Clash-Penalty Dominance (Abramson et al., Nature 2024):
    In exact 10x-permille integer units (`ipTM, pTM, dis in [0, 1000]`, max blend `15000`,
    clash penalty `-1000000`), ANY clashing pose scores strictly below ANY clash-free pose
    regardless of confidence or disordered-fraction bonus. -/
theorem af3_clash_penalty_strictly_dominates
    (ipClash ptmClash disClash ipClean ptmClean disClean : Int)
    (hIp1 : ipClash <= 1000) (hPtm1 : ptmClash <= 1000) (hDis1 : disClash <= 1000)
    (hIp0 : 0 <= ipClean) (hPtm0 : 0 <= ptmClean) (hDis0 : 0 <= disClean) :
    8 * ipClash + 2 * ptmClash + 5 * disClash - 1000000 <
    8 * ipClean + 2 * ptmClean + 5 * disClean := by
  omega

/-- 2. AlphaFold 3 Monomer-Homomer Ranking Limit Consistency:
    When `ipTM = pTM`, the multimer blend `0.8*ipTM + 0.2*pTM + 0.5*dis` reduces identically
    to the monomer score `1.0*pTM + 0.5*dis`. -/
theorem af3_monomer_vs_multimer_reduction_identity (ptm dis clashPen : Int) :
    8 * ptm + 2 * ptm + 5 * dis - clashPen = 10 * ptm + 5 * dis - clashPen := by
  omega

/-- 3. Dunbrack (2025) ipSAE Disordered-Tail Rescue Theorem (Cross-Multiplied Exact Form):
    Given `k` structured core interface pairs with total alignment score `sumCore` and `t`
    disordered-tail pairs (`PAE >= 10 A`) with total score `sumTail`, whenever the core mean
    strictly exceeds the tail mean (`k * sumTail < t * sumCore`), PAE filtering strictly
    eliminates whole-chain dilution: `k * (sumCore + sumTail) < (k + t) * sumCore`. -/
theorem ipsae_pae_filter_eliminates_idr_tail_dilution
    (k t sumCore sumTail : Int)
    (hCoreBeatsTail : k * sumTail < t * sumCore) :
    k * (sumCore + sumTail) < (k + t) * sumCore := by
  have hid : (k + t) * sumCore - k * (sumCore + sumTail) = t * sumCore - k * sumTail := by grind
  omega

/-- 4. Dunbrack ipSAE2 / Zhang-Skolnick Lorentzian PAE Kernel Strict Monotonicity:
    For non-negative PAE errors `0 <= e1 < e2`, the squared Lorentzian denominator `d0^2 + e^2`
    strictly grows (`d0^2 + e1^2 < d0^2 + e2^2`), giving strictly larger weight to tighter PAE pairs. -/
theorem ipsae_lorentzian_kernel_denom_strict_monotone
    (d0 e1 e2 : Int) (he1 : 0 <= e1) (hlt : e1 < e2) :
    d0 * d0 + e1 * e1 < d0 * d0 + e2 * e2 := by
  have hdiff : 0 < e2 - e1 := by omega
  have hsum : 0 < e2 + e1 := by omega
  have hprod : 0 < (e2 - e1) * (e2 + e1) := Int.mul_pos hdiff hsum
  have hid : e2 * e2 - e1 * e1 = (e2 - e1) * (e2 + e1) := by grind
  omega

/-- 5. Directional ipSAE_min <= ipSAE_max & Mirage Collapse:
    Asymmetric directional interface scores satisfy `min(ab, ba) <= max(ab, ba)`, and when
    one direction has zero aligned pairs (`ab = 0`), `min(0, ba) = 0` (killing ipTM mirages). -/
theorem ipsae_directional_min_le_max_and_mirage_zero (ab ba : Nat) :
    min ab ba <= max ab ba ∧ min 0 ba = 0 := by
  omega

/-- 6. AlphaFold Kinome (Dec 2026) Ser/Thr-Only Domain Gate (0 axioms):
    ASCII residue gate `(c == 83 || c == 84)` accepts Ser ('S' = 83) and Thr ('T' = 84) while
    deterministically abstaining (`false`) on Tyrosine ('Y' = 89) and Alanine ('A' = 65). -/
theorem af_kinome_ser_thr_exclusivity_abstain_tyr :
    ((83 == 83) || (83 == 84)) = true ∧
    ((84 == 83) || (84 == 84)) = true ∧
    ((89 == 83) || (89 == 84)) = false ∧
    ((65 == 83) || (65 == 84)) = false := by
  decide

/-- 7. AlphaFold Kinome 0-Indexed Bulk ID to 1-Indexed UniProt Coordinate Bijection:
    Every 0-indexed position `idx0 : Nat` maps to a strictly positive 1-indexed UniProt position
    `1 <= idx0 + 1` with exact inverse `(idx0 + 1) - 1 = idx0`. -/
theorem af_kinome_one_indexed_offset_bijection (idx0 : Nat) :
    1 <= idx0 + 1 ∧ (idx0 + 1) - 1 = idx0 := by
  omega

/-- 8. AlphaFold DB v6 Intrinsically Disordered Protein (IDR) Whole-Protein Docking Guard:
    When `> 50%` of residues have `pLDDT < 50` (`totalRes < 2 * lowPlddtRes`) and the protein is
    uncropped (`cropped = false`), whole-protein rigid docking evaluates strictly to `false`. -/
theorem afdb_v6_idr_docking_guard_soundness
    (lowPlddtRes totalRes : Nat) (cropped : Bool)
    (hMajorityIdr : totalRes < 2 * lowPlddtRes)
    (hUncropped : cropped = false) :
    (!(decide (totalRes < 2 * lowPlddtRes) && !cropped)) = false := by
  subst hUncropped
  simp [hMajorityIdr]

end AlphaFoldCofoldingInvariants
