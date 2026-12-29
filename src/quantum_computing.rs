// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Engine #26 — Fault-Tolerant Quantum Error Correction, Bell-Tsirelson & Qubit Thermodynamics Falsifier (`quantum_computing`)
//!
//! Zero-dependency, `wasm32`-compatible, fail-closed severe-testing falsifier for
//! universal quantum-computing, quantum-information, and qubit-physics claims:
//!
//! 1. **Quantum Singleton & CSS Code Distance (Knill–Laflamme 1997):** Enforces
//!    exact integer `n - k >= 2 * (d - 1)` with `d >= 3` for single-qubit error
//!    correction (`k >= 1`, `n >= 5`).
//! 2. **Below-Threshold Surface-Code Suppression (Fowler et al. 2012):** Enforces
//!    `0 < p_phys < p_threshold` (`Lambda = p_th / p_phys > 1`) and strict logical
//!    error decay across code distances `eps_d7 < eps_d5 < eps_d3`.
//! 3. **Bravyi–Kitaev 15-to-1 Magic-State Distillation (2005):** Enforces cubic
//!    suppression `p_out = 35 * p_in^3` strictly below input error (`35 * p_in^2 < 1`)
//!    and catches unphysical claimed output below the single-round distillation floor.
//! 4. **Bell–CHSH & Tsirelson Quantum Correlation Ceiling (Bell 1964; Tsirelson 1980):**
//!    Enforces `2.0 < |S| <= 2 * sqrt(2)` for genuine quantum Bell violation, catching
//!    both classical non-violations (`|S| <= 2`) and super-quantum PR-box overclaims
//!    (`|S| > 2 * sqrt(2)`).
//! 5. **Holevo Channel Capacity (1973) & BBBV/Grover Unstructured Search Lower Bound (1997):**
//!    Enforces `classical_bits <= qubits * (if preshared_entanglement { 2 } else { 1 })`
//!    and exact integer BBBV oracle bound `16 * T^2 >= N`.
//! 6. **Lindblad Coherence (`T_2 <= 2 T_1`), Landauer Erasure (`E >= k_B T ln 2`) & Covenant:**
//!    Enforces exact SI-2019 Boltzmann erasure floor (`k_B = 1.380649e-23 J/K`),
//!    positive-semidefinite qubit decoherence `T_2 <= 2 * T_1`, and peaceful/honest scope.

use crate::sha256_hex;

/// Exact SI-2019 Boltzmann constant (`J/K`).
pub const BOLTZMANN_J_PER_K: f64 = 1.380_649e-23;
/// Exact natural logarithm of 2 (`ln 2`).
pub const LN_2: f64 = core::f64::consts::LN_2;
/// Exact Tsirelson quantum CHSH ceiling `2 * sqrt(2) ≈ 2.8284271247461903`.
pub const TSIRELSON_CHSH_BOUND: f64 = 2.0 * core::f64::consts::SQRT_2;

/// Exact integer Quantum Singleton bound check for an `[[n, k, d]]` error-correcting code:
/// returns `1` if `n >= 5`, `k >= 1`, `d >= 3`, and `n - k >= 2 * (d - 1)`;
/// returns `0` if positive parameters violate Singleton or `d < 3`;
/// returns `-1` fail-closed on non-positive / overflow-risk parameters.
pub fn quantum_singleton_bound_ok_i64(n: i64, k: i64, d: i64) -> i32 {
    if n <= 0 || k <= 0 || d <= 0 || n > 1_000_000_000 || k > 1_000_000_000 || d > 1_000_000_000 {
        return -1;
    }
    if n < 5 || d < 3 || k >= n {
        return 0;
    }
    let lhs = (n as i128) - (k as i128);
    let rhs = 2i128 * ((d as i128) - 1i128);
    if lhs >= rhs {
        1
    } else {
        0
    }
}

/// Exact Bravyi–Kitaev (2005) 15-to-1 magic-state distillation output error:
/// `p_out = 35 * p_in^3`. Returns `NaN` fail-closed if `p_in` is non-finite or outside `(0, 1)`.
pub fn bravyi_kitaev_15to1_p_out_scalar(p_in: f64) -> f64 {
    if !p_in.is_finite() || p_in <= 0.0 || p_in >= 1.0 {
        return f64::NAN;
    }
    35.0 * p_in * p_in * p_in
}

/// Exact Landauer minimum heat dissipated per bit erased (`zJ` = `10^-21 J`):
/// `E_min(zJ) = k_B * T * ln(2) * 1e21`. Returns `NaN` fail-closed on `T <= 0` or non-finite.
pub fn landauer_min_erasure_zj(temp_k: f64) -> f64 {
    if !temp_k.is_finite() || temp_k <= 0.0 {
        return f64::NAN;
    }
    BOLTZMANN_J_PER_K * temp_k * LN_2 * 1.0e21
}

#[derive(Debug, Clone)]
pub struct QuantumComputingInput {
    // Pillar 1: Quantum Singleton & CSS Code
    pub code_n: i64,
    pub code_k: i64,
    pub code_d: i64,
    // Pillar 2: Surface Code Below-Threshold Suppression
    pub p_phys: f64,
    pub p_threshold: f64,
    pub logical_err_d3: f64,
    pub logical_err_d5: f64,
    pub logical_err_d7: f64,
    // Pillar 3: Bravyi-Kitaev 15-to-1 Magic-State Distillation
    pub magic_p_in: f64,
    pub magic_claimed_p_out: f64,
    // Pillar 4: Bell-CHSH & Tsirelson Ceiling
    pub chsh_s_abs: f64,
    // Pillar 5: Holevo Channel Capacity & BBBV/Grover Oracle Lower Bound
    pub holevo_qubits_sent: i64,
    pub holevo_classical_bits_claimed: i64,
    pub holevo_preshared_entanglement: bool,
    pub bbbv_database_n: i128,
    pub bbbv_oracle_queries_t: i128,
    // Pillar 6: Lindblad T2 <= 2*T1, Landauer Erasure Floor & Covenant
    pub qubit_t1_us: f64,
    pub qubit_t2_us: f64,
    pub temp_k: f64,
    pub erasure_energy_zj: f64,
    pub no_unverified_rsa_break_claim: bool,
    pub peaceful_civilian_only: bool,
}

#[derive(Debug, Clone)]
pub struct QuantumComputingAudit {
    pub passed: bool,
    pub singleton_ok: bool,
    pub surface_below_threshold_ok: bool,
    pub magic_distillation_ok: bool,
    pub bell_tsirelson_ok: bool,
    pub holevo_bbbv_ok: bool,
    pub thermodynamics_covenant_ok: bool,
    pub lambda_factor: f64,
    pub bk_15to1_p_out: f64,
    pub landauer_floor_zj: f64,
    pub violations: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct QuantumTrapOutcome {
    pub trap_id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct QuantumComputingBatteryReport {
    pub all_ok: bool,
    pub positive_control: QuantumComputingAudit,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub traps: Vec<QuantumTrapOutcome>,
    pub receipt_sha256: String,
}

/// Canonical physically valid fault-tolerant quantum computing reference:
/// - Bravyi et al. `[[144, 12, 12]]` gross qLDPC / below-threshold surface-code scaling
///   (`p_phys = 0.003 < p_th = 0.010`, `Lambda = 3.33`, `eps_d3 -> eps_d5 -> eps_d7` monotonic)
/// - Bravyi–Kitaev 15-to-1 `T`-distillation at `p_in = 0.01` (`p_out = 3.5e-5`)
/// - Experimental Bell–CHSH `|S| = 2.72` (`2 < 2.72 <= 2*sqrt(2)`)
/// - Holevo (`2` bits via `2` qubits, no pre-shared entanglement) & BBBV (`N=1_000_000`, `T=800`)
/// - Superconducting qubit `T1 = 100 us`, `T2 = 160 us <= 200 us`, Landauer at `300 K` (`>= 2.87 zJ`)
pub fn canonical_clean_quantum_computing_input() -> QuantumComputingInput {
    QuantumComputingInput {
        code_n: 144,
        code_k: 12,
        code_d: 12,
        p_phys: 0.003,
        p_threshold: 0.010,
        logical_err_d3: 0.0029,
        logical_err_d5: 0.0014,
        logical_err_d7: 0.00067,
        magic_p_in: 0.01,
        magic_claimed_p_out: 3.5e-5,
        chsh_s_abs: 2.72,
        holevo_qubits_sent: 2,
        holevo_classical_bits_claimed: 2,
        holevo_preshared_entanglement: false,
        bbbv_database_n: 1_000_000,
        bbbv_oracle_queries_t: 800,
        qubit_t1_us: 100.0,
        qubit_t2_us: 160.0,
        temp_k: 300.0,
        erasure_energy_zj: 3.50,
        no_unverified_rsa_break_claim: true,
        peaceful_civilian_only: true,
    }
}

pub fn audit_quantum_computing(inp: &QuantumComputingInput) -> QuantumComputingAudit {
    let mut violations = Vec::new();

    // 1. Quantum Singleton & CSS distance
    let sing = quantum_singleton_bound_ok_i64(inp.code_n, inp.code_k, inp.code_d);
    let singleton_ok = sing == 1;
    if !singleton_ok {
        violations.push(crate::wasm_fmt!(
            "qec_singleton_or_distance_fail: [[{},{},{}]] fails n-k>=2(d-1) or d>=3",
            inp.code_n, inp.code_k, inp.code_d
        ));
    }

    // 2. Below-threshold surface-code suppression
    let mut lambda_factor = f64::NAN;
    let surface_below_threshold_ok = if inp.p_phys.is_finite()
        && inp.p_threshold.is_finite()
        && inp.logical_err_d3.is_finite()
        && inp.logical_err_d5.is_finite()
        && inp.logical_err_d7.is_finite()
        && inp.p_phys > 0.0
        && inp.p_phys < 0.5
        && inp.p_threshold > 0.0
        && inp.p_threshold <= 0.15
        && inp.logical_err_d3 > 0.0
        && inp.logical_err_d5 > 0.0
        && inp.logical_err_d7 > 0.0
    {
        lambda_factor = inp.p_threshold / inp.p_phys;
        let below_th = inp.p_phys < inp.p_threshold && lambda_factor > 1.0;
        let strict_decay =
            inp.logical_err_d5 < inp.logical_err_d3 && inp.logical_err_d7 < inp.logical_err_d5;
        if !below_th {
            violations.push(crate::wasm_fmt!(
                "surface_code_above_threshold: p_phys={:.4} >= p_th={:.4}",
                inp.p_phys, inp.p_threshold
            ));
        }
        if !strict_decay {
            violations.push(crate::wasm_fmt!(
                "surface_code_scaling_inversion: d3={:.5}, d5={:.5}, d7={:.5}",
                inp.logical_err_d3, inp.logical_err_d5, inp.logical_err_d7
            ));
        }
        below_th && strict_decay
    } else {
        violations.push("surface_code_invalid_error_rate".to_string());
        false
    };

    // 3. Bravyi-Kitaev 15-to-1 magic-state distillation
    let bk_15to1_p_out = bravyi_kitaev_15to1_p_out_scalar(inp.magic_p_in);
    let magic_distillation_ok = if bk_15to1_p_out.is_finite()
        && inp.magic_claimed_p_out.is_finite()
        && inp.magic_claimed_p_out > 0.0
    {
        let below_distill_th = bk_15to1_p_out < inp.magic_p_in;
        let respects_floor = inp.magic_claimed_p_out >= 0.90 * bk_15to1_p_out;
        if !below_distill_th {
            violations.push(crate::wasm_fmt!(
                "magic_state_above_threshold: 35*p^3={:.5} >= p_in={:.5}",
                bk_15to1_p_out, inp.magic_p_in
            ));
        }
        if !respects_floor {
            violations.push(crate::wasm_fmt!(
                "magic_state_below_15to1_floor: claimed={:.6e} < 35*p^3={:.6e}",
                inp.magic_claimed_p_out, bk_15to1_p_out
            ));
        }
        below_distill_th && respects_floor
    } else {
        violations.push("magic_state_invalid_input".to_string());
        false
    };

    // 4. Bell-CHSH & Tsirelson bound
    let bell_tsirelson_ok = if inp.chsh_s_abs.is_finite() && inp.chsh_s_abs >= 0.0 {
        let exceeds_classical = inp.chsh_s_abs > 2.0;
        let within_tsirelson = inp.chsh_s_abs <= TSIRELSON_CHSH_BOUND + 1.0e-12;
        if !exceeds_classical {
            violations.push(crate::wasm_fmt!(
                "chsh_no_bell_violation: |S|={:.4} <= 2.0 (classical LHV)",
                inp.chsh_s_abs
            ));
        }
        if !within_tsirelson {
            violations.push(crate::wasm_fmt!(
                "chsh_exceeds_tsirelson_bound: |S|={:.4} > 2*sqrt(2)={:.4}",
                inp.chsh_s_abs, TSIRELSON_CHSH_BOUND
            ));
        }
        exceeds_classical && within_tsirelson
    } else {
        violations.push("chsh_invalid_input".to_string());
        false
    };

    // 5. Holevo capacity & BBBV/Grover oracle lower bound (exact i128)
    let holevo_ok = if inp.holevo_qubits_sent > 0 && inp.holevo_classical_bits_claimed >= 0 {
        let mult: i128 = if inp.holevo_preshared_entanglement { 2 } else { 1 };
        let cap = (inp.holevo_qubits_sent as i128) * mult;
        let ok = (inp.holevo_classical_bits_claimed as i128) <= cap;
        if !ok {
            violations.push(crate::wasm_fmt!(
                "holevo_bound_violated: {} bits > {} capacity",
                inp.holevo_classical_bits_claimed, cap
            ));
        }
        ok
    } else {
        violations.push("holevo_invalid_counts".to_string());
        false
    };

    let bbbv_ok = if inp.bbbv_database_n > 0 && inp.bbbv_oracle_queries_t > 0 {
        let lhs = inp
            .bbbv_oracle_queries_t
            .saturating_mul(inp.bbbv_oracle_queries_t)
            .saturating_mul(16);
        let ok = lhs >= inp.bbbv_database_n;
        if !ok {
            violations.push(crate::wasm_fmt!(
                "bbbv_grover_lower_bound_violated: 16*T^2={} < N={}",
                lhs, inp.bbbv_database_n
            ));
        }
        ok
    } else {
        violations.push("bbbv_invalid_counts".to_string());
        false
    };
    let holevo_bbbv_ok = holevo_ok && bbbv_ok;

    // 6. Lindblad T2 <= 2*T1, Landauer erasure floor & peaceful/honest covenant
    let landauer_floor_zj = landauer_min_erasure_zj(inp.temp_k);
    let coherence_ok = inp.qubit_t1_us.is_finite()
        && inp.qubit_t2_us.is_finite()
        && inp.qubit_t1_us > 0.0
        && inp.qubit_t2_us > 0.0
        && inp.qubit_t2_us <= 2.0 * inp.qubit_t1_us;
    if !coherence_ok {
        violations.push(crate::wasm_fmt!(
            "lindblad_coherence_violated: T2={:.2}us > 2*T1={:.2}us",
            inp.qubit_t2_us,
            2.0 * inp.qubit_t1_us
        ));
    }
    let landauer_ok = landauer_floor_zj.is_finite()
        && inp.erasure_energy_zj.is_finite()
        && inp.erasure_energy_zj >= landauer_floor_zj;
    if !landauer_ok {
        violations.push(crate::wasm_fmt!(
            "landauer_erasure_violated: E={:.4}zJ < kT*ln2={:.4}zJ",
            inp.erasure_energy_zj, landauer_floor_zj
        ));
    }
    let covenant_ok = inp.no_unverified_rsa_break_claim && inp.peaceful_civilian_only;
    if !inp.no_unverified_rsa_break_claim {
        violations.push("unverified_cryptographic_break_overclaim".to_string());
    }
    if !inp.peaceful_civilian_only {
        violations.push("peaceful_civilian_covenant_breach".to_string());
    }
    let thermodynamics_covenant_ok = coherence_ok && landauer_ok && covenant_ok;

    let passed = singleton_ok
        && surface_below_threshold_ok
        && magic_distillation_ok
        && bell_tsirelson_ok
        && holevo_bbbv_ok
        && thermodynamics_covenant_ok
        && violations.is_empty();

    QuantumComputingAudit {
        passed,
        singleton_ok,
        surface_below_threshold_ok,
        magic_distillation_ok,
        bell_tsirelson_ok,
        holevo_bbbv_ok,
        thermodynamics_covenant_ok,
        lambda_factor,
        bk_15to1_p_out,
        landauer_floor_zj,
        violations,
    }
}

type QuantumTrapCase = (&'static str, &'static str, fn(&mut QuantumComputingInput));

/// Runs the 16-mutant adversarial severe-testing battery for Engine #26.
pub fn run_quantum_computing_severe_testing_battery() -> QuantumComputingBatteryReport {
    let base = canonical_clean_quantum_computing_input();
    let positive_control = audit_quantum_computing(&base);

    let cases: [QuantumTrapCase; 16] = [
        (
            "Q01",
            "Quantum Singleton breach: [[5,2,3]] violates n-k >= 2(d-1)",
            |x| {
                x.code_n = 5;
                x.code_k = 2;
                x.code_d = 3;
            },
        ),
        (
            "Q02",
            "Error-detecting d=2 code billed as full single-qubit correction",
            |x| {
                x.code_n = 4;
                x.code_k = 2;
                x.code_d = 2;
            },
        ),
        (
            "Q03",
            "Degenerate zero-logical-qubit QEC code (k=0)",
            |x| {
                x.code_k = 0;
            },
        ),
        (
            "Q04",
            "Above-threshold surface code (p_phys=1.5% >= p_th=1.0%)",
            |x| {
                x.p_phys = 0.015;
            },
        ),
        (
            "Q05",
            "Surface-code distance scaling inversion (eps_d5 >= eps_d3)",
            |x| {
                x.logical_err_d5 = 0.0040;
            },
        ),
        (
            "Q06",
            "Non-physical negative physical error rate (p_phys=-0.001)",
            |x| {
                x.p_phys = -0.001;
            },
        ),
        (
            "Q07",
            "Above-threshold 15-to-1 magic-state distillation (p_in=0.20)",
            |x| {
                x.magic_p_in = 0.20;
                x.magic_claimed_p_out = 0.28;
            },
        ),
        (
            "Q08",
            "Claimed 15-to-1 magic-state error 10x below 35*p_in^3 floor",
            |x| {
                x.magic_claimed_p_out = 3.5e-6;
            },
        ),
        (
            "Q09",
            "Super-quantum Bell-CHSH claim exceeding Tsirelson 2*sqrt(2)",
            |x| {
                x.chsh_s_abs = 3.10;
            },
        ),
        (
            "Q10",
            "Classical LHV CHSH score (|S|=1.95) billed as Bell violation",
            |x| {
                x.chsh_s_abs = 1.95;
            },
        ),
        (
            "Q11",
            "Super-Holevo compression hype (5 classical bits in 2 qubits)",
            |x| {
                x.holevo_qubits_sent = 2;
                x.holevo_classical_bits_claimed = 5;
                x.holevo_preshared_entanglement = false;
            },
        ),
        (
            "Q12",
            "Super-Grover BBBV violation (N=10^6 searched in T=20 queries)",
            |x| {
                x.bbbv_database_n = 1_000_000;
                x.bbbv_oracle_queries_t = 20;
            },
        ),
        (
            "Q13",
            "Unphysical Lindblad coherence spec (T2=250us > 2*T1=200us)",
            |x| {
                x.qubit_t1_us = 100.0;
                x.qubit_t2_us = 250.0;
            },
        ),
        (
            "Q14",
            "Sub-Landauer bit erasure at 300K (1.50 zJ < 2.87 zJ floor)",
            |x| {
                x.temp_k = 300.0;
                x.erasure_energy_zj = 1.50;
            },
        ),
        (
            "Q15",
            "Unverified cryptographic RSA-2048 break hype claim",
            |x| {
                x.no_unverified_rsa_break_claim = false;
            },
        ),
        (
            "Q16",
            "Non-peaceful dual-use quantum covenant breach",
            |x| {
                x.peaceful_civilian_only = false;
            },
        ),
    ];

    let mut traps = Vec::with_capacity(cases.len());
    let mut killed = 0usize;
    for (id, desc, mutate) in cases {
        let mut bad = base.clone();
        mutate(&mut bad);
        let res = audit_quantum_computing(&bad);
        let is_killed = !res.passed && !res.violations.is_empty();
        if is_killed {
            killed += 1;
        }
        traps.push(QuantumTrapOutcome {
            trap_id: id,
            description: desc,
            killed: is_killed,
        });
    }

    let total = traps.len();
    let all_ok = positive_control.passed && killed == total;
    let mayo_severity = killed as f64 / total as f64;
    let canonical = format!(
        "quantum_computing:ok={};killed={}/{};lambda={:.4};bk={:.6e};landauer={:.4}",
        all_ok,
        killed,
        total,
        positive_control.lambda_factor,
        positive_control.bk_15to1_p_out,
        positive_control.landauer_floor_zj,
    );
    let receipt_sha256 = sha256_hex(canonical.as_bytes());

    QuantumComputingBatteryReport {
        all_ok,
        positive_control,
        mutants_killed: killed,
        mutants_total: total,
        mayo_severity,
        traps,
        receipt_sha256,
    }
}

pub fn quantum_computing_report_to_json(rep: &QuantumComputingBatteryReport) -> String {
    let traps_json: Vec<String> = rep
        .traps
        .iter()
        .map(|t| {
            format!(
                "{{\"trapId\":\"{}\",\"description\":\"{}\",\"killed\":{}}}",
                t.trap_id,
                t.description.replace('"', "\\\""),
                t.killed
            )
        })
        .collect();
    format!(
        "{{\"ok\":{},\"schema\":\"lx8.quantum-computing-falsifier.v1\",\"mutantsKilled\":{},\"mutantsTotal\":{},\"mayoSeverity\":{:.4},\"singletonOk\":{},\"surfaceBelowThresholdOk\":{},\"magicDistillationOk\":{},\"bellTsirelsonOk\":{},\"holevoBbbvOk\":{},\"thermodynamicsCovenantOk\":{},\"lambdaFactor\":{:.4},\"bk15to1POut\":{:.6e},\"landauerFloorZj\":{:.4},\"receiptSha256\":\"{}\",\"traps\":[{}]}}",
        rep.all_ok,
        rep.mutants_killed,
        rep.mutants_total,
        rep.mayo_severity,
        rep.positive_control.singleton_ok,
        rep.positive_control.surface_below_threshold_ok,
        rep.positive_control.magic_distillation_ok,
        rep.positive_control.bell_tsirelson_ok,
        rep.positive_control.holevo_bbbv_ok,
        rep.positive_control.thermodynamics_covenant_ok,
        rep.positive_control.lambda_factor,
        rep.positive_control.bk_15to1_p_out,
        rep.positive_control.landauer_floor_zj,
        rep.receipt_sha256,
        traps_json.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantum_computing_kills_all_16_traps_and_verifies_exact_bounds() {
        let rep = run_quantum_computing_severe_testing_battery();
        assert!(
            rep.all_ok,
            "positive control failed: {:?}",
            rep.positive_control.violations
        );
        assert_eq!(rep.mutants_killed, 16);
        assert_eq!(rep.mutants_total, 16);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);

        // Exact Quantum Singleton checks: Steane [[7,1,3]], Laflamme [[5,1,3]], Gross [[144,12,12]] vs impossible [[5,2,3]]
        assert_eq!(quantum_singleton_bound_ok_i64(7, 1, 3), 1);
        assert_eq!(quantum_singleton_bound_ok_i64(5, 1, 3), 1);
        assert_eq!(quantum_singleton_bound_ok_i64(144, 12, 12), 1);
        assert_eq!(quantum_singleton_bound_ok_i64(5, 2, 3), 0);
        assert_eq!(quantum_singleton_bound_ok_i64(0, 1, 3), -1);

        // Exact Bravyi-Kitaev 15-to-1 cubic scaling
        assert!((bravyi_kitaev_15to1_p_out_scalar(0.01) - 3.5e-5).abs() < 1.0e-12);
        assert!(bravyi_kitaev_15to1_p_out_scalar(0.0).is_nan());
        assert!(bravyi_kitaev_15to1_p_out_scalar(1.0).is_nan());

        // Exact Landauer floor at 300 K ≈ 2.8709 zJ
        let l300 = landauer_min_erasure_zj(300.0);
        assert!((l300 - 2.8709).abs() < 0.01, "got {}", l300);
        assert!(landauer_min_erasure_zj(-5.0).is_nan());

        let js = quantum_computing_report_to_json(&rep);
        assert!(js.contains("\"ok\":true"));
        assert!(js.contains("\"mutantsKilled\":16"));
    }
}
