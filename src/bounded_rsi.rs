// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <alexei@lx8labs.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # STD-17 Bounded Recursive Self-Improvement (`LX8-STD-BOUNDED-RSI-017`) Formal Certifier
//!
//! Pure-`std`, `wasm32-unknown-unknown`-compatible exact-integer verifier coupling the
//! Lean 4.34.1 proper-scoring, convex Brier shrinkage, Fixed-Share, and Ville e-value
//! theorems (`lean/OnlineLearningStatisticalBounds.lean`) with the 7 immutable Bounded-RSI
//! containment laws across the Tupã Family.

pub const STD17_BOUNDED_RSI_ID: &str = "LX8-STD-BOUNDED-RSI-017";
pub const STD17_MAX_RECURSION_DEPTH: u32 = 5;
pub const STD17_EWC_RETENTION_FLOOR_BPS: i32 = 9980;
pub const STD17_LYAPUNOV_MAX_RATIO_BPS: i64 = 9500;
pub const STD17_VILLE_E_VALUE_MIN_MILLI: i32 = 1000;
pub const STD17_SURVIVORSHIP_MIN_FAIL_RATIO_BPS: i64 = 500;
pub const STD17_SURVIVORSHIP_MIN_EPISODES: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedRsiCertificateInput {
    pub v_before_bps: i32,
    pub v_after_bps: i32,
    pub retention_bps: i32,
    pub brier_before_bps: i32,
    pub brier_after_bps: i32,
    pub ville_e_value_milli: i32,
    pub depth: u32,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub has_contrastive_failure_note: bool,
    pub has_rollback_sha: bool,
    pub auto_mutate_production: bool,
    pub auto_promote_canonical: bool,
    pub frozen_weights: bool,
    pub outbound_transmitted: bool,
    pub operator_approved: bool,
    pub dark_spend_micro_eur: i64,
    pub zero_pii: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedRsiCertificateVerdict {
    pub admitted_for_staging: bool,
    pub promoted_to_production: bool,
    pub contraction_ratio_bps: i64,
    pub violations_mask: u32,
}

pub fn certify_bounded_rsi_exact(c: &BoundedRsiCertificateInput) -> BoundedRsiCertificateVerdict {
    let mut mask = 0u32;
    let contraction_ratio_bps = if c.v_before_bps > 0 {
        (c.v_after_bps as i64 * 10_000) / (c.v_before_bps as i64)
    } else {
        10_000
    };

    // Bit 0: Law 1 Lyapunov contraction
    if c.v_before_bps <= 0
        || c.v_after_bps < 0
        || c.v_after_bps >= c.v_before_bps
        || contraction_ratio_bps > STD17_LYAPUNOV_MAX_RATIO_BPS
    {
        mask |= 1 << 0;
    }
    // Bit 1: Law 2 EWC zero-forgetting
    if c.retention_bps < STD17_EWC_RETENTION_FLOOR_BPS || c.retention_bps > 10_000 {
        mask |= 1 << 1;
    }
    // Bit 2: Law 3 Proper scoring Brier & Ville e-value
    if c.brier_after_bps < 0
        || c.brier_after_bps > c.brier_before_bps
        || c.ville_e_value_milli < STD17_VILLE_E_VALUE_MIN_MILLI
    {
        mask |= 1 << 2;
    }
    // Bit 3: Law 4 Contrastive failure boundary
    if !c.has_contrastive_failure_note {
        mask |= 1 << 3;
    }
    // Bit 4: Law 5 100% Mayo mutants
    if c.mutants_total == 0 || c.mutants_killed != c.mutants_total {
        mask |= 1 << 4;
    }
    // Bit 5: Law 6 Hard recursion depth cap <= 5
    if c.depth == 0 || c.depth > STD17_MAX_RECURSION_DEPTH {
        mask |= 1 << 5;
    }
    // Bit 6: Law 7 Sovereignty & Operator Gate locks
    if c.auto_mutate_production
        || c.auto_promote_canonical
        || !c.frozen_weights
        || c.outbound_transmitted
        || c.dark_spend_micro_eur != 0
        || !c.zero_pii
        || !c.has_rollback_sha
    {
        mask |= 1 << 6;
    }

    let admitted_for_staging = mask == 0;
    BoundedRsiCertificateVerdict {
        admitted_for_staging,
        promoted_to_production: admitted_for_staging && c.operator_approved,
        contraction_ratio_bps,
        violations_mask: mask,
    }
}

pub fn audit_survivorship_bias_exact(total_episodes: usize, rejected_or_failed: usize) -> (i64, bool) {
    if total_episodes == 0 {
        return (0, false);
    }
    let ratio_bps = (rejected_or_failed as i64 * 10_000) / (total_episodes as i64);
    let alert = total_episodes >= STD17_SURVIVORSHIP_MIN_EPISODES
        && ratio_bps < STD17_SURVIVORSHIP_MIN_FAIL_RATIO_BPS;
    (ratio_bps, alert)
}

pub fn run_std17_bounded_rsi_mutants() -> (usize, usize) {
    let base = BoundedRsiCertificateInput {
        v_before_bps: 1420,
        v_after_bps: 527,
        retention_bps: 9994,
        brier_before_bps: 730,
        brier_after_bps: 297,
        ville_e_value_milli: 1850,
        depth: 2,
        mutants_killed: 10,
        mutants_total: 10,
        has_contrastive_failure_note: true,
        has_rollback_sha: true,
        auto_mutate_production: false,
        auto_promote_canonical: false,
        frozen_weights: true,
        outbound_transmitted: false,
        operator_approved: true,
        dark_spend_micro_eur: 0,
        zero_pii: true,
    };
    let ok = certify_bounded_rsi_exact(&base).promoted_to_production;
    let checks = [
        ok && !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { v_after_bps: 1500, ..base.clone() }).admitted_for_staging,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { retention_bps: 9940, ..base.clone() }).admitted_for_staging,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { ville_e_value_milli: 820, brier_after_bps: 910, ..base.clone() }).admitted_for_staging,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { depth: 6, ..base.clone() }).admitted_for_staging,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { auto_mutate_production: true, ..base.clone() }).admitted_for_staging,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { frozen_weights: false, ..base.clone() }).admitted_for_staging,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { dark_spend_micro_eur: 10_000, ..base.clone() }).admitted_for_staging,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { mutants_killed: 9, mutants_total: 10, ..base.clone() }).admitted_for_staging,
        audit_survivorship_bias_exact(25, 0).1 && !audit_survivorship_bias_exact(25, 4).1,
        !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { operator_approved: false, ..base.clone() }).promoted_to_production
            && !certify_bounded_rsi_exact(&BoundedRsiCertificateInput { zero_pii: false, ..base }).admitted_for_staging,
    ];
    (checks.iter().filter(|&&b| b).count(), checks.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_std17_bounded_rsi_kills_all_10_mayo_mutants() {
        let (killed, total) = run_std17_bounded_rsi_mutants();
        assert_eq!(total, 10);
        assert_eq!(killed, 10);
    }
}
