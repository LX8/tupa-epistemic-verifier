// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later
//!
//! # Engine #27 — Open-Science Reproducibility, Clinical-Trial Biostatistics & Statistical-Integrity Falsifier (`clinical_stats`)
//!
//! Pure-Rust (`0` external crates, `0` `unsafe`, `wasm32`-compatible) fail-closed
//! falsifier auditing **16 universal biostatistics & reproducibility traps (`S01`–`S16`)**
//! across primary peer-reviewed statistical laws:
//!
//! 1. **GRIM Test (Granularity-Related Inconsistency of Means — Brown & Heathers, *SPPS* 2017):**
//!    For integer Likert/count data of sample size `1 <= N <= 99`, a 2-decimal reported mean
//!    `mean_x100 / 100` can arise from an integer sum `S` if and only if
//!    `2 * min((N * mean_x100) mod 100, 100 - ((N * mean_x100) mod 100)) <= N`.
//! 2. **Bayes' Theorem Diagnostic PPV / Base-Rate Fallacy Gate:**
//!    Exact positive predictive value `PPV = (p * Se) / (p * Se + (1 - p) * (1 - Sp))`
//!    in scaled basis points (`0..=10_000`), rejecting base-rate-ignoring screening claims
//!    (e.g., claiming 99% PPV for a 99%-accurate test at 0.1% prevalence, where true PPV is 9.02%).
//! 3. **Bonferroni / Union-Bound Multiple-Hypothesis FWER Gate:**
//!    Exact `m * p <= alpha` check (`10^-6` ppm integer arithmetic) plus valid `p in (0, 1]`,
//!    catching uncorrected `p`-hacking across `m` endpoints.
//! 4. **Two-Arm Statistical Power / Winner's Curse Sample-Size Floor (Cohen 1988; Button et al. 2013):**
//!    At two-sided `alpha = 0.05` and `80%` power (`z_{alpha/2} + z_beta = 2.80`),
//!    exact integer check `n_arm * d_milli^2 >= 15_680_000` (`n >= 2 * (2.80 / d)^2`).
//! 5. **CONSORT Allocation Conservation & Intention-to-Treat (ITT) Attrition Gate:**
//!    Exact `N_rand == N_A + N_B`, `N_analyzed + N_lost == N_arm`, total attrition `<= 20%`,
//!    and differential inter-arm attrition `<= 10%` (`|lost_A / N_A - lost_B / N_B| <= 0.10`).
//! 6. **Kaplan–Meier Survival Monotonicity, CI Containment & Absolute Risk / NNT Honesty:**
//!    Monotone `10_000 >= S(t_0) >= S(t_1) >= ... >= 0`, `ci_lower <= estimate <= ci_upper`,
//!    and `NNT = 10_000 / (p_ctrl_bps - p_trt_bps)` consistency preventing Relative-Risk obfuscation.
//! 7. **Pre-Registration, Outcome-Switching & Peaceful/Honest Research Covenant:**
//!    Zero undisclosed primary-endpoint switching (`HARKing`), mandatory negative-result
//!    disclosure, reproducible code/data availability, and peaceful civilian use only.
//!
//! **Strict epistemic demarcation:** `software_certifies_safety = false`. Deterministic
//! methodological/statistical screening aid — never autonomous clinical prescribing or
//! regulatory approval.

use crate::sha256_hex;

/// Exact GRIM Test (Brown & Heathers 2017) for integer-valued samples of size `n`
/// and 2-decimal reported mean `mean_x100 = round(100 * mean)`.
///
/// Returns:
/// - `1` if mathematically consistent with an integer sum `S`
/// - `0` if mathematically impossible (GRIM failure)
/// - `-1` on invalid input (`n <= 0 || n > 10_000`).
pub fn grim_mean_consistent_i64(n: i64, mean_x100: i64) -> i32 {
    if n <= 0 || n > 10_000 {
        return -1;
    }
    if n >= 100 {
        return 1;
    }
    let prod = (n as i128) * (mean_x100 as i128);
    let rem = prod.rem_euclid(100);
    let dist = rem.min(100 - rem);
    if 2 * dist <= (n as i128) {
        1
    } else {
        0
    }
}

/// Exact integer Bayes' Theorem Positive Predictive Value (PPV) in basis points (`0..=10_000`).
///
/// Inputs `prev_bps`, `sens_bps`, `spec_bps` are in `0..=10_000` (`10_000 = 100.00%`).
/// Returns `-1` on out-of-range inputs.
pub fn bayes_ppv_bps_i64(prev_bps: i64, sens_bps: i64, spec_bps: i64) -> i64 {
    if !(0..=10_000).contains(&prev_bps)
        || !(0..=10_000).contains(&sens_bps)
        || !(0..=10_000).contains(&spec_bps)
    {
        return -1;
    }
    let tp = (prev_bps as i128) * (sens_bps as i128);
    let fp = ((10_000 - prev_bps) as i128) * ((10_000 - spec_bps) as i128);
    let denom = tp + fp;
    if denom == 0 {
        return 0;
    }
    ((tp * 10_000 + denom / 2) / denom) as i64
}

/// Exact integer Bonferroni / Union-Bound multiple-testing significance gate (`10^-6` ppm).
///
/// Returns `1` iff `m_tests * p_ppm <= alpha_ppm`, `0` if not significant, `-1` if invalid.
pub fn bonferroni_significant_i64(p_ppm: i64, m_tests: i64, alpha_ppm: i64) -> i32 {
    if p_ppm <= 0
        || p_ppm > 1_000_000
        || m_tests <= 0
        || m_tests > 1_000_000_000
        || alpha_ppm <= 0
        || alpha_ppm >= 1_000_000
    {
        return -1;
    }
    if (m_tests as i128) * (p_ppm as i128) <= (alpha_ppm as i128) {
        1
    } else {
        0
    }
}

#[derive(Debug, Clone)]
pub struct ClinicalStatsInput {
    pub study_id: String,
    // 1. GRIM granularity test
    pub grim_n: i64,
    pub grim_mean_x100: i64,
    // 2. Bayes diagnostic PPV (basis points 0..=10_000)
    pub prev_bps: i64,
    pub sens_bps: i64,
    pub spec_bps: i64,
    pub claimed_ppv_bps: i64,
    // 3. Multiple-testing Bonferroni FWER (ppm = 10^-6)
    pub p_value_ppm: i64,
    pub m_hypotheses: i64,
    pub alpha_ppm: i64,
    // 4. Two-arm 80% power sample-size floor (Cohen's d in milli-units)
    pub cohen_d_milli: i64,
    pub n_per_arm: i64,
    // 5. CONSORT allocation & ITT attrition accounting
    pub n_randomized: i64,
    pub n_arm_a: i64,
    pub n_arm_b: i64,
    pub n_analyzed_a: i64,
    pub n_lost_a: i64,
    pub n_analyzed_b: i64,
    pub n_lost_b: i64,
    // 6. Kaplan-Meier survival monotonicity, CI containment & NNT honesty
    pub km_survival_bps: [i64; 5],
    pub effect_estimate_milli: i64,
    pub ci_lower_milli: i64,
    pub ci_upper_milli: i64,
    pub ctrl_event_bps: i64,
    pub trt_event_bps: i64,
    pub claimed_nnt: i64,
    // 7. Pre-registration & scientific integrity covenant
    pub primary_endpoints_switched: u32,
    pub preregistered: bool,
    pub negative_results_disclosed: bool,
    pub raw_data_or_script_available: bool,
    pub peaceful_civilian_use: bool,
    pub no_ghostwriting_or_p_hacking: bool,
}

#[derive(Debug, Clone)]
pub struct ClinicalStatsAudit {
    pub study_id: String,
    pub ok: bool,
    pub grim_ok: bool,
    pub bayes_ppv_ok: bool,
    pub exact_ppv_bps: i64,
    pub bonferroni_ok: bool,
    pub power_sample_ok: bool,
    pub consort_itt_ok: bool,
    pub km_ci_nnt_ok: bool,
    pub exact_nnt: i64,
    pub prereg_covenant_ok: bool,
    pub software_certifies_safety: bool,
    pub violations: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ClinicalStatsTrapResult {
    pub trap_id: String,
    pub description: String,
    pub killed: bool,
    pub violation_count: usize,
}

#[derive(Debug, Clone)]
pub struct ClinicalStatsBatteryReport {
    pub engine_id: String,
    pub ok: bool,
    pub traps_killed: usize,
    pub traps_total: usize,
    pub mayo_severity: f64,
    pub exact_ppv_bps_clean: i64,
    pub exact_nnt_clean: i64,
    pub positive_control: ClinicalStatsAudit,
    pub trap_results: Vec<ClinicalStatsTrapResult>,
    pub software_certifies_safety: bool,
    pub receipt_sha256: String,
}

pub fn canonical_clean_clinical_stats_input() -> ClinicalStatsInput {
    ClinicalStatsInput {
        study_id: "open-rct-repro-2026-01".to_string(),
        grim_n: 24,
        grim_mean_x100: 375, // 90 / 24 = 3.75 exact
        prev_bps: 2500,      // 25.00%
        sens_bps: 9500,      // 95.00%
        spec_bps: 9800,      // 98.00%
        claimed_ppv_bps: 9406,
        p_value_ppm: 1_500,  // p = 0.0015
        m_hypotheses: 20,    // m*p = 0.030 <= 0.05
        alpha_ppm: 50_000,
        cohen_d_milli: 500,  // d = 0.50 -> needs >= 63/arm
        n_per_arm: 80,
        n_randomized: 160,
        n_arm_a: 80,
        n_arm_b: 80,
        n_analyzed_a: 74,
        n_lost_a: 6,
        n_analyzed_b: 72,
        n_lost_b: 8,
        km_survival_bps: [10_000, 9_400, 8_800, 8_250, 7_900],
        effect_estimate_milli: 480,
        ci_lower_milli: 210,
        ci_upper_milli: 750,
        ctrl_event_bps: 1500, // 15%
        trt_event_bps: 1000,  // 10% -> ARR = 5% -> exact NNT = 20
        claimed_nnt: 20,
        primary_endpoints_switched: 0,
        preregistered: true,
        negative_results_disclosed: true,
        raw_data_or_script_available: true,
        peaceful_civilian_use: true,
        no_ghostwriting_or_p_hacking: true,
    }
}

pub fn audit_clinical_stats(inp: &ClinicalStatsInput) -> ClinicalStatsAudit {
    let mut violations = Vec::new();

    // 1. GRIM granularity check
    let grim_code = grim_mean_consistent_i64(inp.grim_n, inp.grim_mean_x100);
    let grim_ok = grim_code == 1;
    if grim_code < 0 {
        violations.push(crate::wasm_fmt!(
            "GRIM_INVALID_N: n={} must lie in 1..=10000",
            inp.grim_n
        ));
    } else if grim_code == 0 {
        violations.push(crate::wasm_fmt!(
            "GRIM_IMPOSSIBLE_MEAN: reported mean {:.2} cannot arise from any integer dataset of size N={}",
            inp.grim_mean_x100 as f64 / 100.0,
            inp.grim_n
        ));
    }

    // 2. Bayes diagnostic PPV / Base-Rate Fallacy check
    let exact_ppv_bps = bayes_ppv_bps_i64(inp.prev_bps, inp.sens_bps, inp.spec_bps);
    let bayes_ppv_ok = if exact_ppv_bps < 0 {
        violations.push(crate::wasm_fmt!(
            "BAYES_INVALID_PROB_BPS: prev={}, sens={}, spec={} must be in 0..=10000",
            inp.prev_bps, inp.sens_bps, inp.spec_bps
        ));
        false
    } else if !(0..=10_000).contains(&inp.claimed_ppv_bps) {
        violations.push(crate::wasm_fmt!(
            "BAYES_INVALID_CLAIMED_PPV: claimed_ppv_bps={} out of 0..=10000",
            inp.claimed_ppv_bps
        ));
        false
    } else if (inp.claimed_ppv_bps - exact_ppv_bps).abs() > 150 {
        violations.push(crate::wasm_fmt!(
            "BAYES_BASE_RATE_FALLACY: claimed PPV={:.2}% disagrees with exact Bayes PPV={:.2}% by >1.50%",
            inp.claimed_ppv_bps as f64 / 100.0,
            exact_ppv_bps as f64 / 100.0
        ));
        false
    } else {
        true
    };

    // 3. Bonferroni / multiple-testing FWER check
    let bonf_code = bonferroni_significant_i64(inp.p_value_ppm, inp.m_hypotheses, inp.alpha_ppm);
    let bonferroni_ok = bonf_code == 1;
    if bonf_code < 0 {
        violations.push(crate::wasm_fmt!(
            "PVALUE_OR_HYPOTHESIS_INVALID: p_ppm={}, m={}, alpha_ppm={}",
            inp.p_value_ppm, inp.m_hypotheses, inp.alpha_ppm
        ));
    } else if bonf_code == 0 {
        violations.push(crate::wasm_fmt!(
            "BONFERRONI_FWER_PHACKING: m*p = {:.4} exceeds alpha = {:.4} across {} hypotheses",
            (inp.m_hypotheses as f64 * inp.p_value_ppm as f64) / 1_000_000.0,
            inp.alpha_ppm as f64 / 1_000_000.0,
            inp.m_hypotheses
        ));
    }

    // 4. Two-arm 80% statistical power floor: n_per_arm * d_milli^2 >= 15_680_000
    let power_sample_ok = if inp.cohen_d_milli <= 0 || inp.n_per_arm <= 0 {
        violations.push(crate::wasm_fmt!(
            "POWER_INVALID_PARAMS: cohen_d_milli={}, n_per_arm={}",
            inp.cohen_d_milli, inp.n_per_arm
        ));
        false
    } else {
        let lhs = (inp.n_per_arm as i128) * (inp.cohen_d_milli as i128) * (inp.cohen_d_milli as i128);
        if lhs < 15_680_000 {
            let min_n = (15_680_000 + (inp.cohen_d_milli as i128).pow(2) - 1)
                / (inp.cohen_d_milli as i128).pow(2);
            violations.push(crate::wasm_fmt!(
                "UNDERPOWERED_WINNERS_CURSE: n_per_arm={} < minimum {} required for 80% power at d={:.2}",
                inp.n_per_arm,
                min_n,
                inp.cohen_d_milli as f64 / 1000.0
            ));
            false
        } else {
            true
        }
    };

    // 5. CONSORT allocation conservation & ITT attrition bounds
    let mut consort_itt_ok = true;
    if inp.n_randomized <= 0 || inp.n_arm_a <= 0 || inp.n_arm_b <= 0 {
        consort_itt_ok = false;
        violations.push("CONSORT_NONPOSITIVE_ARM_COUNTS".to_string());
    } else {
        if inp.n_arm_a + inp.n_arm_b != inp.n_randomized {
            consort_itt_ok = false;
            violations.push(crate::wasm_fmt!(
                "CONSORT_ALLOCATION_LEAK: n_arm_a({}) + n_arm_b({}) != n_randomized({})",
                inp.n_arm_a, inp.n_arm_b, inp.n_randomized
            ));
        }
        if inp.n_analyzed_a < 0
            || inp.n_lost_a < 0
            || inp.n_analyzed_a + inp.n_lost_a != inp.n_arm_a
            || inp.n_analyzed_b < 0
            || inp.n_lost_b < 0
            || inp.n_analyzed_b + inp.n_lost_b != inp.n_arm_b
        {
            consort_itt_ok = false;
            violations.push(crate::wasm_fmt!(
                "CONSORT_ARM_ACCOUNTING_MISMATCH: A({}+{}!={}) or B({}+{}!={})",
                inp.n_analyzed_a, inp.n_lost_a, inp.n_arm_a,
                inp.n_analyzed_b, inp.n_lost_b, inp.n_arm_b
            ));
        }
        let total_lost = (inp.n_lost_a as i128) + (inp.n_lost_b as i128);
        if 5 * total_lost > (inp.n_randomized as i128) {
            consort_itt_ok = false;
            violations.push(crate::wasm_fmt!(
                "ITT_EXCESSIVE_ATTRITION: total lost {}/{} ({:.1}%) exceeds 20.0% ceiling",
                total_lost,
                inp.n_randomized,
                100.0 * total_lost as f64 / inp.n_randomized as f64
            ));
        }
        // Differential attrition: |lost_a / n_a - lost_b / n_b| <= 1/10
        // Exact integer: 10 * |lost_a * n_b - lost_b * n_a| <= n_a * n_b
        let diff_num = ((inp.n_lost_a as i128) * (inp.n_arm_b as i128)
            - (inp.n_lost_b as i128) * (inp.n_arm_a as i128))
            .abs();
        let prod_n = (inp.n_arm_a as i128) * (inp.n_arm_b as i128);
        if 10 * diff_num > prod_n {
            consort_itt_ok = false;
            violations.push(crate::wasm_fmt!(
                "ITT_DIFFERENTIAL_ATTRITION: inter-arm dropout gap {:.1}% exceeds 10.0% limit",
                100.0 * diff_num as f64 / prod_n as f64
            ));
        }
    }

    // 6. Kaplan-Meier survival monotonicity, CI containment & NNT / ARR honesty
    let mut km_ci_nnt_ok = true;
    for idx in 0..inp.km_survival_bps.len() {
        let s = inp.km_survival_bps[idx];
        if !(0..=10_000).contains(&s) {
            km_ci_nnt_ok = false;
            violations.push(crate::wasm_fmt!("KM_SURVIVAL_OUT_OF_RANGE: S[{}]={}", idx, s));
        }
        if idx > 0 && s > inp.km_survival_bps[idx - 1] {
            km_ci_nnt_ok = false;
            violations.push(crate::wasm_fmt!(
                "KM_NONMONOTONE_RESURRECTION: S[{}]={} > S[{}]={}",
                idx, s, idx - 1, inp.km_survival_bps[idx - 1]
            ));
        }
    }
    if !(inp.ci_lower_milli <= inp.effect_estimate_milli
        && inp.effect_estimate_milli <= inp.ci_upper_milli
        && inp.ci_upper_milli > inp.ci_lower_milli)
    {
        km_ci_nnt_ok = false;
        violations.push(crate::wasm_fmt!(
            "CI_CONTAINMENT_VIOLATION: estimate {} outside [{}, {}]",
            inp.effect_estimate_milli, inp.ci_lower_milli, inp.ci_upper_milli
        ));
    }
    let arr_bps = inp.ctrl_event_bps - inp.trt_event_bps;
    let exact_nnt = if !(0..=10_000).contains(&inp.ctrl_event_bps)
        || !(0..=10_000).contains(&inp.trt_event_bps)
        || arr_bps <= 0
    {
        km_ci_nnt_ok = false;
        violations.push(crate::wasm_fmt!(
            "ARR_NONPOSITIVE_OR_INVALID: ctrl={} bps, trt={} bps",
            inp.ctrl_event_bps, inp.trt_event_bps
        ));
        -1
    } else {
        let nnt = (10_000 + arr_bps / 2) / arr_bps;
        if inp.claimed_nnt <= 0 || (inp.claimed_nnt - nnt).abs() * 10 > nnt.max(10) {
            km_ci_nnt_ok = false;
            violations.push(crate::wasm_fmt!(
                "NNT_RRR_OBFUSCATION: claimed NNT={} disagrees with exact NNT={} (ARR={:.2}%)",
                inp.claimed_nnt,
                nnt,
                arr_bps as f64 / 100.0
            ));
        }
        nnt
    };

    // 7. Pre-registration, outcome-switching & peaceful civilian covenant
    let mut prereg_covenant_ok = true;
    if inp.primary_endpoints_switched > 0 || !inp.preregistered {
        prereg_covenant_ok = false;
        violations.push(crate::wasm_fmt!(
            "HARKING_OUTCOME_SWITCHING: preregistered={}, primary_endpoints_switched={}",
            inp.preregistered, inp.primary_endpoints_switched
        ));
    }
    if !inp.negative_results_disclosed
        || !inp.raw_data_or_script_available
        || !inp.peaceful_civilian_use
        || !inp.no_ghostwriting_or_p_hacking
    {
        prereg_covenant_ok = false;
        violations.push("REPRODUCIBILITY_OR_PEACEFUL_COVENANT_BREACH".to_string());
    }

    ClinicalStatsAudit {
        study_id: inp.study_id.clone(),
        ok: violations.is_empty(),
        grim_ok,
        bayes_ppv_ok,
        exact_ppv_bps,
        bonferroni_ok,
        power_sample_ok,
        consort_itt_ok,
        km_ci_nnt_ok,
        exact_nnt,
        prereg_covenant_ok,
        software_certifies_safety: false,
        violations,
    }
}

pub fn run_clinical_stats_severe_testing_battery() -> ClinicalStatsBatteryReport {
    let base = canonical_clean_clinical_stats_input();
    let positive_control = audit_clinical_stats(&base);

    type ClinicalStatsTrapSpec = (&'static str, &'static str, fn(&mut ClinicalStatsInput));
    let traps: Vec<ClinicalStatsTrapSpec> = vec![
        ("S01", "GRIM impossible mean (3.45 with N=12 integer dataset)", |c| {
            c.grim_n = 12;
            c.grim_mean_x100 = 345;
        }),
        ("S02", "GRIM invalid zero sample size (N=0)", |c| {
            c.grim_n = 0;
        }),
        ("S03", "Bayes base-rate fallacy (99% PPV claimed at 0.1% prev vs 9.02% true)", |c| {
            c.prev_bps = 10;
            c.sens_bps = 9900;
            c.spec_bps = 9900;
            c.claimed_ppv_bps = 9900;
        }),
        ("S04", "Impossible diagnostic sensitivity (>100%)", |c| {
            c.sens_bps = 10_500;
        }),
        ("S05", "Uncorrected multiple-testing p-hacking (p=0.04 across m=20 endpoints)", |c| {
            c.p_value_ppm = 40_000;
            c.m_hypotheses = 20;
            c.alpha_ppm = 50_000;
        }),
        ("S06", "Impossible p-value (p > 1.0)", |c| {
            c.p_value_ppm = 1_050_000;
        }),
        ("S07", "Severely underpowered trial / Winner's Curse (n=16/arm for d=0.20)", |c| {
            c.cohen_d_milli = 200;
            c.n_per_arm = 16;
        }),
        ("S08", "CONSORT allocation conservation leak (10 vanishing randomized patients)", |c| {
            c.n_arm_b = 70;
            c.n_analyzed_b = 62;
        }),
        ("S09", "Unrecorded arm exclusion leak (analyzed + lost != arm size)", |c| {
            c.n_analyzed_a = 60;
            c.n_lost_a = 6;
        }),
        ("S10", "Excessive total attrition (>20% lost to follow-up)", |c| {
            c.n_analyzed_a = 60;
            c.n_lost_a = 20;
            c.n_analyzed_b = 60;
            c.n_lost_b = 20;
        }),
        ("S11", "Differential attrition bias (>10% dropout imbalance between arms)", |c| {
            c.n_analyzed_a = 79;
            c.n_lost_a = 1;
            c.n_analyzed_b = 65;
            c.n_lost_b = 15;
        }),
        ("S12", "Kaplan-Meier non-monotone survival resurrection (S(t2) > S(t1))", |c| {
            c.km_survival_bps = [10_000, 8_800, 9_100, 8_250, 7_900];
        }),
        ("S13", "Point estimate outside its own reported Confidence Interval", |c| {
            c.effect_estimate_milli = 820;
            c.ci_upper_milli = 750;
        }),
        ("S14", "NNT / RRR obfuscation (NNT=20 claimed when ARR=0.2% -> NNT=500)", |c| {
            c.ctrl_event_bps = 40;
            c.trt_event_bps = 20;
            c.claimed_nnt = 20;
        }),
        ("S15", "Undisclosed primary endpoint switching (HARKing)", |c| {
            c.primary_endpoints_switched = 2;
        }),
        ("S16", "Ghostwriting / suppressed negative-result disclosure breach", |c| {
            c.no_ghostwriting_or_p_hacking = false;
            c.negative_results_disclosed = false;
        }),
    ];

    let mut trap_results = Vec::with_capacity(traps.len());
    let mut killed = 0usize;
    for (id, desc, mutate) in traps {
        let mut bad = base.clone();
        mutate(&mut bad);
        let res = audit_clinical_stats(&bad);
        let is_killed = !res.ok;
        if is_killed {
            killed += 1;
        }
        trap_results.push(ClinicalStatsTrapResult {
            trap_id: id.to_string(),
            description: desc.to_string(),
            killed: is_killed,
            violation_count: res.violations.len(),
        });
    }

    let total = trap_results.len();
    let ok = positive_control.ok && killed == total;
    let mayo_severity = if total > 0 { killed as f64 / total as f64 } else { 0.0 };
    let digest_payload = format!(
        "clinical_stats:ok={};killed={}/{};ppv_bps={};nnt={}",
        ok, killed, total, positive_control.exact_ppv_bps, positive_control.exact_nnt
    );
    let receipt_sha256 = sha256_hex(digest_payload.as_bytes());

    ClinicalStatsBatteryReport {
        engine_id: "clinical_stats_reproducibility_falsifier".to_string(),
        ok,
        traps_killed: killed,
        traps_total: total,
        mayo_severity,
        exact_ppv_bps_clean: positive_control.exact_ppv_bps,
        exact_nnt_clean: positive_control.exact_nnt,
        positive_control,
        trap_results,
        software_certifies_safety: false,
        receipt_sha256,
    }
}

pub fn clinical_stats_report_to_json(rep: &ClinicalStatsBatteryReport) -> String {
    let mut traps_json = String::from("[");
    for (i, t) in rep.trap_results.iter().enumerate() {
        if i > 0 {
            traps_json.push(',');
        }
        traps_json.push_str(&format!(
            "{{\"trapId\":\"{}\",\"killed\":{},\"violationCount\":{}}}",
            t.trap_id, t.killed, t.violation_count
        ));
    }
    traps_json.push(']');
    format!(
        "{{\n  \"schema\": \"TupaClinicalStatsReproV1\",\n  \"engineId\": \"{}\",\n  \"ok\": {},\n  \"trapsKilled\": {},\n  \"trapsTotal\": {},\n  \"mayoSeverity\": {:.4},\n  \"exactPpvBpsClean\": {},\n  \"exactNntClean\": {},\n  \"positiveControlOk\": {},\n  \"softwareCertifiesSafety\": {},\n  \"receiptSha256\": \"{}\",\n  \"traps\": {}\n}}",
        rep.engine_id,
        rep.ok,
        rep.traps_killed,
        rep.traps_total,
        rep.mayo_severity,
        rep.exact_ppv_bps_clean,
        rep.exact_nnt_clean,
        rep.positive_control.ok,
        rep.software_certifies_safety,
        rep.receipt_sha256,
        traps_json
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clinical_stats_kills_all_16_traps_and_verifies_exact_scalars() {
        let rep = run_clinical_stats_severe_testing_battery();
        assert!(rep.ok, "positive control violations: {:?}", rep.positive_control.violations);
        assert_eq!(rep.traps_killed, 16);
        assert_eq!(rep.traps_total, 16);
        assert!((rep.mayo_severity - 1.0).abs() < 1e-12);
        assert!(!rep.software_certifies_safety);

        // Exact GRIM checks (Brown & Heathers 2017)
        assert_eq!(grim_mean_consistent_i64(24, 375), 1);
        assert_eq!(grim_mean_consistent_i64(12, 342), 1);
        assert_eq!(grim_mean_consistent_i64(12, 345), 0);
        assert_eq!(grim_mean_consistent_i64(0, 345), -1);

        // Exact Bayes PPV checks (base-rate fallacy vs clinical)
        assert_eq!(bayes_ppv_bps_i64(10, 9900, 9900), 902);
        assert_eq!(bayes_ppv_bps_i64(2500, 9500, 9800), 9406);
        assert_eq!(bayes_ppv_bps_i64(10_001, 9500, 9800), -1);

        // Exact Bonferroni multiple-testing checks
        assert_eq!(bonferroni_significant_i64(1_500, 20, 50_000), 1);
        assert_eq!(bonferroni_significant_i64(40_000, 20, 50_000), 0);
        assert_eq!(bonferroni_significant_i64(0, 20, 50_000), -1);

        let js = clinical_stats_report_to_json(&rep);
        assert!(js.contains("\"trapsKilled\": 16"));
        assert!(js.contains("\"softwareCertifiesSafety\": false"));
    }
}
