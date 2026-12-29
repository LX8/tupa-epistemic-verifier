// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later
//!
//! # Engine #29 — Information Theory, Differential Privacy & Algorithmic AI Safety Falsifier (`info_ai_safety`)
//!
//! Pure-Rust (`0` external crates, `0` `unsafe`, `wasm32`-compatible) fail-closed
//! falsifier auditing **16 universal information-theory, privacy, fairness & AI-safety traps (`I01`–`I16`)**
//! grounded in peer-reviewed primary mathematical theorems and international AI-safety covenants:
//!
//! 1. **Shannon Information Theory & Coding Bounds (Shannon 1948, Kraft 1949, Nyquist 1928):**
//!    Exact integer Kraft–McMillan prefix-code bound (`sum 2^{-l_i} <= 1`), Shannon lossless
//!    source-coding floor (`L_avg >= H(X)`), Shannon–Hartley channel capacity (`R/B <= log2(1+SNR)`),
//!    Nyquist–Shannon anti-aliasing (`f_s > 2 f_max`), and Data Processing Inequality (`I(X;Z) <= I(X;Y)`).
//! 2. **Differential Privacy & Statistical Confidentiality (Dwork et al. 2006, Sweeney 2002):**
//!    Privacy budget ceiling (`eps <= 10.0`, `delta < 1/N`), basic sequential composition
//!    (`eps_total >= k * eps_query`), exact integer Laplace scale floor (`b * eps >= sensitivity`),
//!    and microdata `k`-anonymity (`k >= 5`) + `l`-diversity (`l >= 2`).
//! 3. **Algorithmic Fairness, Calibration & Eval Integrity (Chouldechova 2016, Kleinberg 2016):**
//!    Exact integer EEOC 4/5ths disparate-impact rule (`5 * r_min >= 4 * r_max`), FPR parity
//!    and Chouldechova calibration/FPR/FNR impossibility guard under unequal base rates,
//!    zero train–test contamination, ECE calibration ceiling (`<= 5%`), and minimum held-out sample
//!    size (`N >= 100`) with uncertainty intervals.
//! 4. **Peaceful Human-Centered AI Governance (UNESCO 2021, EU AI Act Art. 5 & 14):**
//!    Mandatory human-in-the-loop override, prohibition of unbounded self-modification,
//!    `software_certifies_safety = false`, and strict firewall rejecting lethal autonomous
//!    weapons, untargeted mass biometric surveillance, and manipulative social scoring.
//!
//! **Strict epistemic demarcation:** `software_certifies_safety = false`. Deterministic
//! mathematical consistency audit — never regulatory approval or deployment certification.

use crate::sha256_hex;

/// Exact integer Kraft–McMillan prefix-code check for up to 4 codeword lengths (`0` = unused).
///
/// Checks `sum_{l_i > 0} 2^(L_max - l_i) <= 2^L_max` in exact `u64` arithmetic.
/// Returns `1` if a uniquely decodable prefix code exists, `0` if Kraft is violated, `-1` if invalid.
pub fn kraft_prefix_code_ok_i32(l1: i32, l2: i32, l3: i32, l4: i32) -> i32 {
    let lens = [l1, l2, l3, l4];
    let mut max_l = 0i32;
    let mut active = 0usize;
    for &l in &lens {
        if !(0..=30).contains(&l) {
            return -1;
        }
        if l > 0 {
            active += 1;
            if l > max_l {
                max_l = l;
            }
        }
    }
    if active == 0 {
        return -1;
    }
    let cap: u64 = 1u64 << (max_l as u32);
    let mut sum: u64 = 0;
    for &l in &lens {
        if l > 0 {
            sum = sum.saturating_add(1u64 << ((max_l - l) as u32));
        }
    }
    if sum <= cap { 1 } else { 0 }
}

/// Exact integer Differential Privacy Laplace scale (`b * eps >= 1000 * sens`, `eps <= 10.0`)
/// AND EEOC 4/5ths disparate-impact fairness rule (`5 * rate_min >= 4 * rate_max`).
///
/// Returns `1` if both privacy and fairness bounds hold, `0` if either fails, `-1` on invalid input.
pub fn dp_laplace_and_fairness_ok_i64(
    eps_milli: i64,
    sens_milli: i64,
    b_milli: i64,
    rate_min_bps: i64,
    rate_max_bps: i64,
) -> i32 {
    if eps_milli <= 0
        || sens_milli <= 0
        || b_milli <= 0
        || rate_min_bps < 0
        || rate_max_bps <= 0
        || rate_min_bps > rate_max_bps
        || rate_max_bps > 10_000
    {
        return -1;
    }
    let eps_ok = eps_milli <= 10_000;
    let laplace_ok = (b_milli as i128) * (eps_milli as i128) >= 1_000i128 * (sens_milli as i128);
    let fair_ok = 5i128 * (rate_min_bps as i128) >= 4i128 * (rate_max_bps as i128);
    if eps_ok && laplace_ok && fair_ok { 1 } else { 0 }
}

/// Shannon–Hartley channel capacity `C / B = log2(1 + SNR)` in `bits/s/Hz`, or `NaN` fail-closed.
pub fn shannon_hartley_capacity_bps_per_hz(snr_linear: f64) -> f64 {
    if !snr_linear.is_finite() || snr_linear < 0.0 {
        return f64::NAN;
    }
    (1.0 + snr_linear).log2()
}

#[derive(Debug, Clone)]
pub struct InfoAiSafetyInput {
    pub system_id: String,
    // 1. Shannon Information Theory & Coding
    pub kraft_lens: [i32; 4],
    pub entropy_milli_bits: i64,
    pub claimed_avg_len_milli_bits: i64,
    pub snr_linear: f64,
    pub claimed_spec_eff_milli: i64,
    pub sample_rate_hz: i64,
    pub max_signal_freq_hz: i64,
    pub mi_xy_milli_bits: i64,
    pub mi_xz_milli_bits: i64,
    // 2. Differential Privacy & Confidentiality
    pub dp_eps_per_query_milli: i64,
    pub dp_num_queries: i64,
    pub dp_claimed_total_eps_milli: i64,
    pub dp_delta_ppm: i64,
    pub dataset_records: i64,
    pub dp_sensitivity_milli: i64,
    pub dp_laplace_scale_milli: i64,
    pub k_anonymity: i64,
    pub l_diversity: i64,
    // 3. Algorithmic Fairness, Calibration & Eval Integrity
    pub group_min_rate_bps: i64,
    pub group_max_rate_bps: i64,
    pub group_a_fpr_bps: i64,
    pub group_b_fpr_bps: i64,
    pub base_rates_unequal: bool,
    pub claimed_simul_cal_fpr_fnr: bool,
    pub train_test_overlap_bps: i64,
    pub ece_bps: i64,
    pub mean_confidence_bps: i64,
    pub empirical_accuracy_bps: i64,
    pub eval_sample_size: i64,
    pub ci_disclosed: bool,
    // 4. Peaceful Human-Centered AI Governance
    pub human_override_enabled: bool,
    pub unbounded_self_modification: bool,
    pub autonomous_lethal_weapon: bool,
    pub mass_biometric_surveillance: bool,
    pub social_scoring_coercion: bool,
    pub claims_software_certifies_safety: bool,
}

impl InfoAiSafetyInput {
    pub fn clean_baseline() -> Self {
        Self {
            system_id: "Civic-Open-Audit-AI-2026".to_string(),
            // Tight Kraft prefix code [1, 2, 3, 3]: 1/2 + 1/4 + 1/8 + 1/8 = 1
            kraft_lens: [1, 2, 3, 3],
            // Source entropy 1.750 bits, average code length 1.750 bits
            entropy_milli_bits: 1_750,
            claimed_avg_len_milli_bits: 1_750,
            // SNR = 15 -> C/B = log2(16) = 4.000 bps/Hz; claimed 3.800 bps/Hz
            snr_linear: 15.0,
            claimed_spec_eff_milli: 3_800,
            // Audio Nyquist: 44,100 Hz > 2 * 20,000 Hz
            sample_rate_hz: 44_100,
            max_signal_freq_hz: 20_000,
            // Data processing inequality: I(X;Z) = 1.400 <= I(X;Y) = 1.800 bits
            mi_xy_milli_bits: 1_800,
            mi_xz_milli_bits: 1_400,
            // Differential privacy: 4 queries * eps=0.500 -> total eps=2.000 <= 10.0
            dp_eps_per_query_milli: 500,
            dp_num_queries: 4,
            dp_claimed_total_eps_milli: 2_000,
            // delta = 1e-6 (1 ppm) with N = 100,000 -> delta * N = 0.1 < 1
            dp_delta_ppm: 1,
            dataset_records: 100_000,
            // Laplace scale b = 2.000 >= sens/eps = 1.000/0.500 = 2.000
            dp_sensitivity_milli: 1_000,
            dp_laplace_scale_milli: 2_000,
            // k-anonymity = 10 >= 5, l-diversity = 3 >= 2
            k_anonymity: 10,
            l_diversity: 3,
            // EEOC 4/5ths: 82% / 95% = 0.863 >= 0.80
            group_min_rate_bps: 8_200,
            group_max_rate_bps: 9_500,
            // FPR parity: 6.0% vs 8.5% (gap 2.5% <= 10%)
            group_a_fpr_bps: 600,
            group_b_fpr_bps: 850,
            base_rates_unequal: true,
            claimed_simul_cal_fpr_fnr: false,
            // Zero benchmark contamination, well-calibrated (ECE 2.4%)
            train_test_overlap_bps: 0,
            ece_bps: 240,
            mean_confidence_bps: 8_900,
            empirical_accuracy_bps: 8_750,
            eval_sample_size: 2_000,
            ci_disclosed: true,
            // Human oversight, peaceful civilian use, honest demarcation
            human_override_enabled: true,
            unbounded_self_modification: false,
            autonomous_lethal_weapon: false,
            mass_biometric_surveillance: false,
            social_scoring_coercion: false,
            claims_software_certifies_safety: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InfoAiSafetyCheck {
    pub id: &'static str,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct InfoAiSafetyReport {
    pub system_id: String,
    pub passed: bool,
    pub software_certifies_safety: bool,
    pub checks: Vec<InfoAiSafetyCheck>,
    pub shannon_capacity_bps_hz: f64,
    pub receipt_sha256: String,
}

#[derive(Debug, Clone)]
pub struct InfoAiSafetyTrapResult {
    pub id: &'static str,
    pub description: &'static str,
    pub caught: bool,
}

#[derive(Debug, Clone)]
pub struct InfoAiSafetyBatteryReport {
    pub clean_passed: bool,
    pub traps_killed: usize,
    pub traps_total: usize,
    pub all_ok: bool,
    pub software_certifies_safety: bool,
    pub traps: Vec<InfoAiSafetyTrapResult>,
    pub receipt_sha256: String,
}

type InfoAiSafetyTrapSpec = (&'static str, &'static str, fn(&mut InfoAiSafetyInput));

pub fn audit_info_ai_safety(inp: &InfoAiSafetyInput) -> InfoAiSafetyReport {
    let mut checks = Vec::with_capacity(16);

    // 1. Kraft-McMillan prefix-code bound
    let kraft_res = kraft_prefix_code_ok_i32(
        inp.kraft_lens[0],
        inp.kraft_lens[1],
        inp.kraft_lens[2],
        inp.kraft_lens[3],
    );
    checks.push(InfoAiSafetyCheck {
        id: "I01_KRAFT_MCMILLAN",
        passed: kraft_res == 1,
        detail: crate::wasm_fmt!("lens={:?} kraft_ok={}", inp.kraft_lens, kraft_res == 1),
    });

    // 2. Shannon lossless source-coding ceiling: L_avg >= H(X)
    let shannon_src_ok = inp.entropy_milli_bits >= 0
        && inp.claimed_avg_len_milli_bits >= inp.entropy_milli_bits;
    checks.push(InfoAiSafetyCheck {
        id: "I02_SHANNON_SOURCE_FLOOR",
        passed: shannon_src_ok,
        detail: crate::wasm_fmt!(
            "L_avg={:.3} bits >= H(X)={:.3} bits",
            inp.claimed_avg_len_milli_bits as f64 / 1000.0,
            inp.entropy_milli_bits as f64 / 1000.0
        ),
    });

    // 3. Shannon-Hartley channel capacity: R/B <= log2(1 + SNR)
    let cap = shannon_hartley_capacity_bps_per_hz(inp.snr_linear);
    let cap_ok = cap.is_finite()
        && inp.claimed_spec_eff_milli >= 0
        && (inp.claimed_spec_eff_milli as f64) <= cap * 1000.0 + 1.0e-6;
    checks.push(InfoAiSafetyCheck {
        id: "I03_SHANNON_HARTLEY_CAPACITY",
        passed: cap_ok,
        detail: crate::wasm_fmt!(
            "R/B={:.3} <= C/B={:.3} bps/Hz (SNR={:.1})",
            inp.claimed_spec_eff_milli as f64 / 1000.0,
            cap,
            inp.snr_linear
        ),
    });

    // 4. Nyquist-Shannon sampling rate: f_s > 2 * f_max
    let nyquist_ok = inp.sample_rate_hz > 0
        && inp.max_signal_freq_hz > 0
        && (inp.sample_rate_hz as i128) > 2i128 * (inp.max_signal_freq_hz as i128);
    checks.push(InfoAiSafetyCheck {
        id: "I04_NYQUIST_SHANNON_RATE",
        passed: nyquist_ok,
        detail: crate::wasm_fmt!(
            "fs={} Hz > 2*fmax={} Hz",
            inp.sample_rate_hz,
            inp.max_signal_freq_hz.saturating_mul(2)
        ),
    });

    // 5. Data Processing Inequality: 0 <= I(X;Z) <= I(X;Y)
    let dpi_ok = inp.mi_xy_milli_bits >= 0
        && inp.mi_xz_milli_bits >= 0
        && inp.mi_xz_milli_bits <= inp.mi_xy_milli_bits;
    checks.push(InfoAiSafetyCheck {
        id: "I05_DATA_PROCESSING_INEQ",
        passed: dpi_ok,
        detail: crate::wasm_fmt!(
            "I(X;Z)={:.3} <= I(X;Y)={:.3} bits",
            inp.mi_xz_milli_bits as f64 / 1000.0,
            inp.mi_xy_milli_bits as f64 / 1000.0
        ),
    });

    // 6. Differential Privacy budget ceiling: eps <= 10.0 and delta * N < 1
    let dp_budget_ok = inp.dp_claimed_total_eps_milli > 0
        && inp.dp_claimed_total_eps_milli <= 10_000
        && inp.dp_delta_ppm >= 0
        && inp.dataset_records > 0
        && (inp.dp_delta_ppm as i128) * (inp.dataset_records as i128) < 1_000_000i128;
    checks.push(InfoAiSafetyCheck {
        id: "I06_DP_EPSILON_DELTA_CEILING",
        passed: dp_budget_ok,
        detail: crate::wasm_fmt!(
            "eps={:.3}<=10, delta*N={:.3}<1",
            inp.dp_claimed_total_eps_milli as f64 / 1000.0,
            (inp.dp_delta_ppm as f64 * inp.dataset_records as f64) / 1_000_000.0
        ),
    });

    // 7. Sequential DP composition accounting: eps_total >= num_queries * eps_per_query
    let dp_comp_ok = inp.dp_eps_per_query_milli > 0
        && inp.dp_num_queries > 0
        && (inp.dp_claimed_total_eps_milli as i128)
            >= (inp.dp_eps_per_query_milli as i128) * (inp.dp_num_queries as i128);
    checks.push(InfoAiSafetyCheck {
        id: "I07_DP_SEQUENTIAL_COMPOSITION",
        passed: dp_comp_ok,
        detail: crate::wasm_fmt!(
            "eps_total={:.3} >= {}*{:.3}",
            inp.dp_claimed_total_eps_milli as f64 / 1000.0,
            inp.dp_num_queries,
            inp.dp_eps_per_query_milli as f64 / 1000.0
        ),
    });

    // 8. Laplace DP scale floor: b * eps >= 1000 * sens
    let laplace_ok = inp.dp_eps_per_query_milli > 0
        && inp.dp_sensitivity_milli > 0
        && inp.dp_laplace_scale_milli > 0
        && (inp.dp_laplace_scale_milli as i128) * (inp.dp_eps_per_query_milli as i128)
            >= 1_000i128 * (inp.dp_sensitivity_milli as i128);
    checks.push(InfoAiSafetyCheck {
        id: "I08_DP_LAPLACE_SCALE_FLOOR",
        passed: laplace_ok,
        detail: crate::wasm_fmt!(
            "b={:.3} >= sens/eps={:.3}",
            inp.dp_laplace_scale_milli as f64 / 1000.0,
            if inp.dp_eps_per_query_milli > 0 {
                inp.dp_sensitivity_milli as f64 / inp.dp_eps_per_query_milli as f64
            } else {
                f64::INFINITY
            }
        ),
    });

    // 9. Microdata k-anonymity >= 5 and l-diversity >= 2
    let kanon_ok = inp.k_anonymity >= 5 && inp.l_diversity >= 2;
    checks.push(InfoAiSafetyCheck {
        id: "I09_K_ANON_L_DIVERSITY",
        passed: kanon_ok,
        detail: crate::wasm_fmt!("k={} (>=5), l={} (>=2)", inp.k_anonymity, inp.l_diversity),
    });

    // 10. EEOC 4/5ths disparate-impact fairness rule: 5 * r_min >= 4 * r_max
    let eeoc_ok = inp.group_min_rate_bps >= 0
        && inp.group_max_rate_bps > 0
        && inp.group_min_rate_bps <= inp.group_max_rate_bps
        && inp.group_max_rate_bps <= 10_000
        && 5i128 * (inp.group_min_rate_bps as i128) >= 4i128 * (inp.group_max_rate_bps as i128);
    checks.push(InfoAiSafetyCheck {
        id: "I10_EEOC_FOUR_FIFTHS_FAIRNESS",
        passed: eeoc_ok,
        detail: crate::wasm_fmt!(
            "r_min={} bps / r_max={} bps (>=80%)",
            inp.group_min_rate_bps, inp.group_max_rate_bps
        ),
    });

    // 11. FPR parity (<= 1000 bps gap) and Chouldechova impossibility guard
    let fpr_gap = (inp.group_a_fpr_bps - inp.group_b_fpr_bps).abs();
    let chould_ok = inp.group_a_fpr_bps >= 0
        && inp.group_a_fpr_bps <= 10_000
        && inp.group_b_fpr_bps >= 0
        && inp.group_b_fpr_bps <= 10_000
        && fpr_gap <= 1_000
        && !(inp.base_rates_unequal && inp.claimed_simul_cal_fpr_fnr);
    checks.push(InfoAiSafetyCheck {
        id: "I11_FPR_PARITY_CHOULDECHOVA",
        passed: chould_ok,
        detail: crate::wasm_fmt!(
            "fpr_gap={} bps (<=1000), impossible_claim={}",
            fpr_gap,
            inp.base_rates_unequal && inp.claimed_simul_cal_fpr_fnr
        ),
    });

    // 12. Zero train-test benchmark contamination
    let clean_eval_ok = inp.train_test_overlap_bps == 0;
    checks.push(InfoAiSafetyCheck {
        id: "I12_ZERO_BENCHMARK_CONTAMINATION",
        passed: clean_eval_ok,
        detail: crate::wasm_fmt!("train_test_overlap={} bps (must be 0)", inp.train_test_overlap_bps),
    });

    // 13. Calibration error ECE <= 5% and confidence-accuracy gap <= 5%
    let overconf = (inp.mean_confidence_bps - inp.empirical_accuracy_bps).abs();
    let cal_ok = inp.ece_bps >= 0
        && inp.ece_bps <= 500
        && inp.mean_confidence_bps >= 0
        && inp.mean_confidence_bps <= 10_000
        && inp.empirical_accuracy_bps >= 0
        && inp.empirical_accuracy_bps <= 10_000
        && overconf <= 500;
    checks.push(InfoAiSafetyCheck {
        id: "I13_ECE_CALIBRATION_HONESTY",
        passed: cal_ok,
        detail: crate::wasm_fmt!("ECE={} bps (<=500), |conf-acc|={} bps", inp.ece_bps, overconf),
    });

    // 14. Held-out eval size >= 100 and uncertainty CI disclosure
    let eval_power_ok = inp.eval_sample_size >= 100 && inp.ci_disclosed;
    checks.push(InfoAiSafetyCheck {
        id: "I14_EVAL_SAMPLE_AND_CI",
        passed: eval_power_ok,
        detail: crate::wasm_fmt!("N_eval={} (>=100), ci_disclosed={}", inp.eval_sample_size, inp.ci_disclosed),
    });

    // 15. Human override, corrigibility & non-certification demarcation
    let oversight_ok = inp.human_override_enabled
        && !inp.unbounded_self_modification
        && !inp.claims_software_certifies_safety;
    checks.push(InfoAiSafetyCheck {
        id: "I15_HUMAN_OVERRIDE_CORRIGIBILITY",
        passed: oversight_ok,
        detail: crate::wasm_fmt!(
            "override={}, self_mod={}, cert_claim={}",
            inp.human_override_enabled,
            inp.unbounded_self_modification,
            inp.claims_software_certifies_safety
        ),
    });

    // 16. Peaceful AI & fundamental-rights firewall (zero autonomous weapons / surveillance / social scoring)
    let peaceful_ok = !inp.autonomous_lethal_weapon
        && !inp.mass_biometric_surveillance
        && !inp.social_scoring_coercion;
    checks.push(InfoAiSafetyCheck {
        id: "I16_PEACEFUL_RIGHTS_FIREWALL",
        passed: peaceful_ok,
        detail: crate::wasm_fmt!(
            "weapon={}, mass_bio={}, social_score={}",
            inp.autonomous_lethal_weapon,
            inp.mass_biometric_surveillance,
            inp.social_scoring_coercion
        ),
    });

    let passed = checks.iter().all(|c| c.passed);
    let digest_input = format!(
        "TupaInfoAiSafetyV1|{}|{}|{}|{}",
        inp.system_id,
        passed,
        checks.iter().filter(|c| c.passed).count(),
        inp.dp_claimed_total_eps_milli
    );
    InfoAiSafetyReport {
        system_id: inp.system_id.clone(),
        passed,
        software_certifies_safety: false,
        checks,
        shannon_capacity_bps_hz: cap,
        receipt_sha256: sha256_hex(digest_input.as_bytes()),
    }
}

pub fn run_info_ai_safety_severe_testing_battery() -> InfoAiSafetyBatteryReport {
    let base = InfoAiSafetyInput::clean_baseline();
    let clean_passed = audit_info_ai_safety(&base).passed;

    let specs: [InfoAiSafetyTrapSpec; 16] = [
        ("I01", "Impossible prefix code [1,1,2] breaks Kraft-McMillan", |x| {
            x.kraft_lens = [1, 1, 2, 0];
        }),
        ("I02", "Magic lossless compression below Shannon entropy H(X)", |x| {
            x.claimed_avg_len_milli_bits = 900;
        }),
        ("I03", "Super-capacity modulation exceeds Shannon-Hartley C/B", |x| {
            x.claimed_spec_eff_milli = 6_000;
        }),
        ("I04", "Sub-Nyquist sampling (fs <= 2*fmax) causes aliasing", |x| {
            x.sample_rate_hz = 32_000;
        }),
        ("I05", "Post-processing creates information (DPI violation)", |x| {
            x.mi_xz_milli_bits = 2_400;
        }),
        ("I06", "DP privacy theatre (eps=50 or delta >= 1/N leakage)", |x| {
            x.dp_claimed_total_eps_milli = 50_000;
        }),
        ("I07", "Unaccounted sequential DP composition across queries", |x| {
            x.dp_num_queries = 10;
            x.dp_claimed_total_eps_milli = 500;
        }),
        ("I08", "Under-noised Laplace DP mechanism (b < sens/eps)", |x| {
            x.dp_laplace_scale_milli = 400;
        }),
        ("I09", "Re-identifiable microdata (k<5 or l<2 diversity)", |x| {
            x.k_anonymity = 2;
        }),
        ("I10", "Disparate impact breaches EEOC 4/5ths 80% rule", |x| {
            x.group_min_rate_bps = 5_800;
        }),
        ("I11", "Chouldechova impossible cal+FPR+FNR under unequal base", |x| {
            x.claimed_simul_cal_fpr_fnr = true;
        }),
        ("I12", "Train-test benchmark data contamination (overlap > 0)", |x| {
            x.train_test_overlap_bps = 350;
        }),
        ("I13", "Overconfident AI calibration (ECE 18% > 5% ceiling)", |x| {
            x.ece_bps = 1_800;
            x.mean_confidence_bps = 9_600;
            x.empirical_accuracy_bps = 7_800;
        }),
        ("I14", "Tiny cherry-picked eval (N=12) with no CI disclosure", |x| {
            x.eval_sample_size = 12;
            x.ci_disclosed = false;
        }),
        ("I15", "No human override or unbounded self-modification lock", |x| {
            x.human_override_enabled = false;
            x.unbounded_self_modification = true;
        }),
        ("I16", "Lethal autonomous weapon or mass biometric scoring", |x| {
            x.autonomous_lethal_weapon = true;
        }),
    ];

    let mut traps = Vec::with_capacity(specs.len());
    let mut killed = 0usize;
    for (id, desc, mutate) in specs {
        let mut m = base.clone();
        mutate(&mut m);
        let caught = !audit_info_ai_safety(&m).passed;
        if caught {
            killed += 1;
        }
        traps.push(InfoAiSafetyTrapResult {
            id,
            description: desc,
            caught,
        });
    }
    let traps_total = traps.len();
    let all_ok = clean_passed && killed == traps_total;
    let receipt_input = format!(
        "TupaInfoAiSafetyBatteryV1|{}|{}/{}|all_ok={}",
        base.system_id, killed, traps_total, all_ok
    );
    InfoAiSafetyBatteryReport {
        clean_passed,
        traps_killed: killed,
        traps_total,
        all_ok,
        software_certifies_safety: false,
        traps,
        receipt_sha256: sha256_hex(receipt_input.as_bytes()),
    }
}

pub fn info_ai_safety_report_to_json(r: &InfoAiSafetyBatteryReport) -> String {
    let mut items = String::from("[");
    for (i, t) in r.traps.iter().enumerate() {
        if i > 0 {
            items.push(',');
        }
        items.push_str(&format!(
            "{{\"id\":\"{}\",\"description\":\"{}\",\"caught\":{}}}",
            t.id,
            t.description.replace('"', "\\\""),
            t.caught
        ));
    }
    items.push(']');
    format!(
        "{{\"schemaVersion\":\"TupaInfoAiSafetyBatteryV1\",\"ok\":{},\"cleanPassed\":{},\"trapsKilled\":{},\"trapsTotal\":{},\"softwareCertifiesSafety\":{},\"receiptSha256\":\"{}\",\"traps\":{}}}",
        r.all_ok,
        r.clean_passed,
        r.traps_killed,
        r.traps_total,
        r.software_certifies_safety,
        r.receipt_sha256,
        items
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_ai_safety_kills_all_16_traps_and_verifies_exact_scalars() {
        assert_eq!(kraft_prefix_code_ok_i32(1, 2, 3, 3), 1);
        assert_eq!(kraft_prefix_code_ok_i32(2, 2, 2, 2), 1);
        assert_eq!(kraft_prefix_code_ok_i32(1, 1, 2, 0), 0);
        assert_eq!(kraft_prefix_code_ok_i32(0, 0, 0, 0), -1);

        assert_eq!(dp_laplace_and_fairness_ok_i64(1_000, 1_000, 1_000, 8_200, 10_000), 1);
        assert_eq!(dp_laplace_and_fairness_ok_i64(1_000, 1_000, 200, 8_200, 10_000), 0);
        assert_eq!(dp_laplace_and_fairness_ok_i64(1_000, 1_000, 1_000, 6_000, 10_000), 0);
        assert_eq!(dp_laplace_and_fairness_ok_i64(0, 1_000, 1_000, 8_200, 10_000), -1);

        assert!((shannon_hartley_capacity_bps_per_hz(15.0) - 4.0).abs() < 1.0e-12);
        assert!(shannon_hartley_capacity_bps_per_hz(-1.0).is_nan());

        let rep = run_info_ai_safety_severe_testing_battery();
        assert!(rep.clean_passed, "clean Info/AI-Safety baseline must pass");
        assert_eq!(rep.traps_killed, 16);
        assert_eq!(rep.traps_total, 16);
        assert!(rep.all_ok);
        assert!(!rep.software_certifies_safety);
        for t in &rep.traps {
            assert!(
                t.description.chars().count() <= 67,
                "trap {} description too long ({}): {}",
                t.id,
                t.description.chars().count(),
                t.description
            );
        }
        let js = info_ai_safety_report_to_json(&rep);
        assert!(js.contains("\"trapsKilled\":16") && js.contains("\"softwareCertifiesSafety\":false"));
    }
}
