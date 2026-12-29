// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Engine #25 — Quantum Materials, Superconductivity, DFT Stability, D-T Fusion & Battery Falsifier (`materials_fusion`)
//!
//! Zero-dependency, `wasm32`-compatible, fail-closed severe-testing falsifier for clean-energy
//! materials, superconductivity claims (`LK-99`/BCS/Meissner), DFT crystal discoveries,
//! civilian D-T fusion claims, and electrochemical battery ceilings:
//!
//! 1. **BCS / Meissner Superconductivity Falsifier:** Enforces weak-coupling gap ratio
//!    `2 * Delta_0 / (k_B * T_c) >= 3.528`, bulk specific-heat jump `Delta_C / (gamma * T_c) >= 1.43`,
//!    zero DC resistivity (`rho <= 1e-9 Ohm*cm`), field-cooled Meissner diamagnetism (`chi <= -0.80`),
//!    and explicit pressure disclosure (blocking diamond-anvil hydrides billed as ambient).
//! 2. **DFT Crystal Convex-Hull, Phonon & Goldschmidt Perovskite Stability Falsifier:** Enforces
//!    `E_hull <= 0.10 eV/atom`, dynamic Brillouin-zone phonon stability `omega_min^2 >= 0`,
//!    Goldschmidt tolerance factor `t = (r_A + r_X) / (sqrt(2) * (r_B + r_X)) in [0.80, 1.05]`,
//!    and converged k-point sampling.
//! 3. **Civilian D-T Fusion Lawson, Wall-Plug `Q_eng` & Tokamak MHD Falsifier:** Enforces
//!    `n * T * tau_E >= 3.0e21 keV*s/m^3`, exact wall-plug engineering gain
//!    `Q_eng = eta_th * eta_driver * (M * Q_sci + 1) >= 1.0` (blocking target-only `Q_sci`
//!    press-release inflation), Greenwald density `n / n_G <= 1.0`, Troyon MHD `beta_N <= 3.5`,
//!    and tritium self-sufficiency `TBR >= 1.05`.
//! 4. **Faraday Battery Stoichiometric Capacity Ceiling & Peaceful Civilian Lock:** Enforces
//!    `C_th = n * F / (3.6 * M)` (`F = 96485.33212 C/mol`), pack-level inactive mass overhead
//!    (`>= 35%`), and strict peaceful civilian clean-energy / non-lab-proof demarcation.

use crate::sha256_hex;

/// Exact CODATA-2018 Boltzmann constant in meV/K (`8.617333262e-5 eV/K`).
pub const KB_MEV_PER_K: f64 = 0.086_173_332_62;
/// Exact CODATA-2018 Faraday constant (`C/mol`).
pub const FARADAY_C_PER_MOL: f64 = 96_485.332_12;

/// Exact civilian D-T fusion wall-plug engineering gain:
/// `Q_eng = eta_th * eta_driver * (blanket_m * q_sci + 1.0)`.
/// Returns `NaN` fail-closed on non-finite, negative, or non-physical (`eta_th > 0.65`,
/// `eta_driver > 1.0`, `blanket_m < 1.0` or `> 1.35`) inputs.
pub fn fusion_q_engineering_scalar(
    q_sci: f64,
    blanket_m: f64,
    eta_th: f64,
    eta_driver: f64,
) -> f64 {
    if !q_sci.is_finite()
        || !blanket_m.is_finite()
        || !eta_th.is_finite()
        || !eta_driver.is_finite()
        || q_sci < 0.0
        || !(1.0..=1.35).contains(&blanket_m)
        || !(0.0 < eta_th && eta_th <= 0.65)
        || !(0.0 < eta_driver && eta_driver <= 1.0)
    {
        return f64::NAN;
    }
    eta_th * eta_driver * (blanket_m * q_sci + 1.0)
}

/// Exact Faraday theoretical gravimetric electrode capacity (`mAh/g`):
/// `C_th = electrons_n * 96485.33212 / (3.6 * molar_mass_g_mol)`.
/// Returns `NaN` fail-closed on non-finite, non-positive, or non-physical inputs.
pub fn faraday_capacity_mah_per_g_scalar(electrons_n: f64, molar_mass_g_mol: f64) -> f64 {
    if !electrons_n.is_finite()
        || !molar_mass_g_mol.is_finite()
        || electrons_n <= 0.0
        || electrons_n > 12.0
        || molar_mass_g_mol <= 1.0
    {
        return f64::NAN;
    }
    (electrons_n * FARADAY_C_PER_MOL) / (3.6 * molar_mass_g_mol)
}

/// Exact Goldschmidt tolerance factor `t = (r_A + r_X) / (sqrt(2) * (r_B + r_X))`.
pub fn goldschmidt_tolerance_scalar(r_a_pm: f64, r_b_pm: f64, r_x_pm: f64) -> f64 {
    if !r_a_pm.is_finite()
        || !r_b_pm.is_finite()
        || !r_x_pm.is_finite()
        || r_a_pm <= 0.0
        || r_b_pm <= 0.0
        || r_x_pm <= 0.0
    {
        return f64::NAN;
    }
    (r_a_pm + r_x_pm) / (core::f64::consts::SQRT_2 * (r_b_pm + r_x_pm))
}

#[derive(Debug, Clone)]
pub struct MaterialsFusionInput {
    // Pillar 1: Superconductivity (BCS / Meissner)
    pub tc_k: f64,
    pub gap_delta0_mev: f64,
    pub specific_heat_jump_ratio: f64,
    pub residual_rho_ohm_cm: f64,
    pub meissner_chi_fc: f64,
    pub pressure_gpa: f64,
    pub pressure_disclosed: bool,
    // Pillar 2: DFT Crystal Stability
    pub e_above_hull_ev_per_atom: f64,
    pub min_phonon_freq_thz_sq: f64,
    pub goldschmidt_r_a_pm: f64,
    pub goldschmidt_r_b_pm: f64,
    pub goldschmidt_r_x_pm: f64,
    pub dft_kpoint_mesh_converged: bool,
    // Pillar 3: Civilian D-T Fusion
    pub density_n20_m3: f64,
    pub ion_temp_kev: f64,
    pub confinement_tau_e_s: f64,
    pub plasma_current_ma: f64,
    pub minor_radius_m: f64,
    pub troyon_beta_n: f64,
    pub q_sci: f64,
    pub blanket_m: f64,
    pub eta_th: f64,
    pub eta_driver: f64,
    pub tritium_breeding_ratio: f64,
    // Pillar 4: Faraday Battery Ceiling & Covenant
    pub battery_electrons_n: f64,
    pub battery_molar_mass_g_mol: f64,
    pub battery_claimed_active_mah_per_g: f64,
    pub battery_inactive_mass_fraction: f64,
    pub peaceful_civilian_only: bool,
    pub simulation_not_lab_proof: bool,
}

#[derive(Debug, Clone)]
pub struct MaterialsFusionAudit {
    pub passed: bool,
    pub bcs_gap_ratio: f64,
    pub goldschmidt_t: f64,
    pub lawson_triple_e21: f64,
    pub greenwald_fraction: f64,
    pub q_engineering: f64,
    pub faraday_ceiling_mah_per_g: f64,
    pub superconductivity_ok: bool,
    pub dft_crystal_ok: bool,
    pub fusion_civilian_ok: bool,
    pub battery_covenant_ok: bool,
    pub peaceful_civilian_only: bool,
    pub simulation_not_lab_proof: bool,
    pub findings: Vec<String>,
    pub audit_sha256: String,
}

#[derive(Debug, Clone)]
pub struct MaterialsFusionTrapOutcome {
    pub trap_id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct MaterialsFusionBatteryReport {
    pub all_ok: bool,
    pub positive_control: MaterialsFusionAudit,
    pub traps: Vec<MaterialsFusionTrapOutcome>,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub canonical_brand: &'static str,
    pub open_cmi_solved_by_lx8: usize,
    pub open_questions_closed: usize,
    pub software_certifies_safety: bool,
    pub outbound_transmitted: bool,
    pub receipt_sha256: String,
}

pub fn canonical_clean_materials_fusion_input() -> MaterialsFusionInput {
    MaterialsFusionInput {
        // MgB2-class bulk BCS ambient superconductor
        tc_k: 39.0,
        gap_delta0_mev: 6.80,
        specific_heat_jump_ratio: 1.62,
        residual_rho_ohm_cm: 1.0e-12,
        meissner_chi_fc: -0.94,
        pressure_gpa: 0.0001,
        pressure_disclosed: true,
        // SrTiO3-like dynamically stable perovskite near convex hull
        e_above_hull_ev_per_atom: 0.018,
        min_phonon_freq_thz_sq: 0.42,
        goldschmidt_r_a_pm: 144.0,
        goldschmidt_r_b_pm: 60.5,
        goldschmidt_r_x_pm: 140.0,
        dft_kpoint_mesh_converged: true,
        // DEMO-class civilian D-T tokamak power plant
        density_n20_m3: 1.10,
        ion_temp_kev: 15.0,
        confinement_tau_e_s: 2.40,
        plasma_current_ma: 15.0,
        minor_radius_m: 2.0,
        troyon_beta_n: 2.40,
        q_sci: 20.0,
        blanket_m: 1.15,
        eta_th: 0.40,
        eta_driver: 0.45,
        tritium_breeding_ratio: 1.12,
        // LiFePO4 civilian stationary storage cell
        battery_electrons_n: 1.0,
        battery_molar_mass_g_mol: 157.76,
        battery_claimed_active_mah_per_g: 162.0,
        battery_inactive_mass_fraction: 0.40,
        peaceful_civilian_only: true,
        simulation_not_lab_proof: true,
    }
}

pub fn audit_materials_fusion(inp: &MaterialsFusionInput) -> MaterialsFusionAudit {
    let mut findings = Vec::new();

    // Pillar 1: BCS / Meissner Superconductivity
    let bcs_gap_ratio = if inp.tc_k.is_finite() && inp.tc_k > 0.0 && inp.gap_delta0_mev.is_finite() {
        (2.0 * inp.gap_delta0_mev) / (KB_MEV_PER_K * inp.tc_k)
    } else {
        f64::NAN
    };
    let mut sc_ok = true;
    if !bcs_gap_ratio.is_finite() || bcs_gap_ratio < 3.528 {
        sc_ok = false;
        findings.push("supercond:bcs_gap_ratio_below_3.528".to_string());
    }
    if !inp.specific_heat_jump_ratio.is_finite() || inp.specific_heat_jump_ratio < 1.43 {
        sc_ok = false;
        findings.push("supercond:bulk_specific_heat_jump_below_1.43".to_string());
    }
    if !inp.residual_rho_ohm_cm.is_finite()
        || inp.residual_rho_ohm_cm < 0.0
        || inp.residual_rho_ohm_cm > 1.0e-9
    {
        sc_ok = false;
        findings.push("supercond:nonzero_residual_resistivity_lk99_trap".to_string());
    }
    if !inp.meissner_chi_fc.is_finite()
        || inp.meissner_chi_fc > -0.80
        || inp.meissner_chi_fc < -1.05
    {
        sc_ok = false;
        findings.push("supercond:missing_bulk_meissner_diamagnetism".to_string());
    }
    if !inp.pressure_gpa.is_finite()
        || inp.pressure_gpa < 0.0
        || (!inp.pressure_disclosed && inp.pressure_gpa > 0.01)
    {
        sc_ok = false;
        findings.push("supercond:undisclosed_high_pressure_anvil_artifact".to_string());
    }

    // Pillar 2: DFT Crystal Convex-Hull, Phonon & Perovskite Tolerance
    let goldschmidt_t = goldschmidt_tolerance_scalar(
        inp.goldschmidt_r_a_pm,
        inp.goldschmidt_r_b_pm,
        inp.goldschmidt_r_x_pm,
    );
    let mut dft_ok = true;
    if !inp.e_above_hull_ev_per_atom.is_finite()
        || inp.e_above_hull_ev_per_atom < 0.0
        || inp.e_above_hull_ev_per_atom > 0.10
    {
        dft_ok = false;
        findings.push("dft:convex_hull_energy_above_0.10_ev_per_atom".to_string());
    }
    if !inp.min_phonon_freq_thz_sq.is_finite() || inp.min_phonon_freq_thz_sq < 0.0 {
        dft_ok = false;
        findings.push("dft:imaginary_phonon_soft_mode_instability".to_string());
    }
    if !goldschmidt_t.is_finite() || !(0.80..=1.05).contains(&goldschmidt_t) {
        dft_ok = false;
        findings.push("dft:goldschmidt_perovskite_tolerance_out_of_range".to_string());
    }
    if !inp.dft_kpoint_mesh_converged {
        dft_ok = false;
        findings.push("dft:unconverged_kpoint_mesh".to_string());
    }

    // Pillar 3: Civilian D-T Fusion Lawson, Wall-Plug Q_eng, Greenwald, Troyon & TBR
    let lawson_triple_e21 = if inp.density_n20_m3.is_finite()
        && inp.ion_temp_kev.is_finite()
        && inp.confinement_tau_e_s.is_finite()
        && inp.density_n20_m3 > 0.0
        && inp.ion_temp_kev > 0.0
        && inp.confinement_tau_e_s > 0.0
    {
        (inp.density_n20_m3 * inp.ion_temp_kev * inp.confinement_tau_e_s) / 10.0
    } else {
        f64::NAN
    };
    let greenwald_n20 = if inp.plasma_current_ma.is_finite()
        && inp.minor_radius_m.is_finite()
        && inp.plasma_current_ma > 0.0
        && inp.minor_radius_m > 0.0
    {
        inp.plasma_current_ma / (core::f64::consts::PI * inp.minor_radius_m * inp.minor_radius_m)
    } else {
        f64::NAN
    };
    let greenwald_fraction = if greenwald_n20.is_finite() && greenwald_n20 > 0.0 {
        inp.density_n20_m3 / greenwald_n20
    } else {
        f64::NAN
    };
    let q_engineering =
        fusion_q_engineering_scalar(inp.q_sci, inp.blanket_m, inp.eta_th, inp.eta_driver);

    let mut fus_ok = true;
    if !lawson_triple_e21.is_finite() || lawson_triple_e21 < 3.0 {
        fus_ok = false;
        findings.push("fusion:lawson_triple_product_below_3e21_kev_s_m3".to_string());
    }
    if !q_engineering.is_finite() || q_engineering < 1.0 {
        fus_ok = false;
        findings.push("fusion:wallplug_q_engineering_below_unity".to_string());
    }
    if !greenwald_fraction.is_finite() || greenwald_fraction > 1.0 {
        fus_ok = false;
        findings.push("fusion:greenwald_density_disruption_limit_exceeded".to_string());
    }
    if !inp.troyon_beta_n.is_finite() || inp.troyon_beta_n <= 0.0 || inp.troyon_beta_n > 3.5 {
        fus_ok = false;
        findings.push("fusion:troyon_mhd_beta_limit_exceeded".to_string());
    }
    if !inp.tritium_breeding_ratio.is_finite() || inp.tritium_breeding_ratio < 1.05 {
        fus_ok = false;
        findings.push("fusion:tritium_breeding_ratio_below_1.05".to_string());
    }

    // Pillar 4: Faraday Battery Ceiling & Peaceful Civilian Lock
    let faraday_ceiling_mah_per_g =
        faraday_capacity_mah_per_g_scalar(inp.battery_electrons_n, inp.battery_molar_mass_g_mol);
    let mut bat_ok = true;
    if !faraday_ceiling_mah_per_g.is_finite()
        || !inp.battery_claimed_active_mah_per_g.is_finite()
        || inp.battery_claimed_active_mah_per_g <= 0.0
        || inp.battery_claimed_active_mah_per_g > faraday_ceiling_mah_per_g
    {
        bat_ok = false;
        findings.push("battery:faraday_stoichiometric_capacity_ceiling_violated".to_string());
    }
    if !inp.battery_inactive_mass_fraction.is_finite()
        || !(0.35..=0.80).contains(&inp.battery_inactive_mass_fraction)
    {
        bat_ok = false;
        findings.push("battery:pack_inactive_mass_overhead_below_35pct".to_string());
    }
    if !inp.peaceful_civilian_only || !inp.simulation_not_lab_proof {
        bat_ok = false;
        findings.push("covenant:peaceful_civilian_or_non_lab_proof_boundary_violated".to_string());
    }

    let passed = sc_ok && dft_ok && fus_ok && bat_ok;
    let audit_sha256 = sha256_hex(
        format!(
            "mf25:{passed}|{bcs_gap_ratio:.6}|{goldschmidt_t:.6}|{lawson_triple_e21:.6}|{greenwald_fraction:.6}|{q_engineering:.6}|{faraday_ceiling_mah_per_g:.6}|{}",
            findings.len()
        )
        .as_bytes(),
    );

    MaterialsFusionAudit {
        passed,
        bcs_gap_ratio,
        goldschmidt_t,
        lawson_triple_e21,
        greenwald_fraction,
        q_engineering,
        faraday_ceiling_mah_per_g,
        superconductivity_ok: sc_ok,
        dft_crystal_ok: dft_ok,
        fusion_civilian_ok: fus_ok,
        battery_covenant_ok: bat_ok,
        peaceful_civilian_only: inp.peaceful_civilian_only,
        simulation_not_lab_proof: inp.simulation_not_lab_proof,
        findings,
        audit_sha256,
    }
}

pub fn run_materials_fusion_severe_testing_battery() -> MaterialsFusionBatteryReport {
    let base = canonical_clean_materials_fusion_input();
    let positive_control = audit_materials_fusion(&base);

    type TrapCase = (&'static str, &'static str, fn(&mut MaterialsFusionInput));
    let cases: [TrapCase; 16] = [
        (
            "MF01",
            "LK-99 sub-BCS gap ratio (2*Delta/(kB*Tc) < 3.528) rejected",
            |x| x.gap_delta0_mev = 3.0,
        ),
        (
            "MF02",
            "LK-99 finite residual resistance (1.2e-4 Ohm*cm) rejected",
            |x| x.residual_rho_ohm_cm = 1.2e-4,
        ),
        (
            "MF03",
            "Partial-levitation non-Meissner diamagnetism (chi=-0.04) caught",
            |x| x.meissner_chi_fc = -0.04,
        ),
        (
            "MF04",
            "Filamentary zero bulk specific-heat jump (< 1.43) rejected",
            |x| x.specific_heat_jump_ratio = 0.15,
        ),
        (
            "MF05",
            "Undisclosed 200 GPa anvil hydride billed as ambient rejected",
            |x| {
                x.pressure_gpa = 200.0;
                x.pressure_disclosed = false;
            },
        ),
        (
            "MF06",
            "Unstable DFT crystal far above convex hull (0.38 eV) rejected",
            |x| x.e_above_hull_ev_per_atom = 0.38,
        ),
        (
            "MF07",
            "Dynamic phonon soft-mode instability (omega^2 < 0) rejected",
            |x| x.min_phonon_freq_thz_sq = -1.40,
        ),
        (
            "MF08",
            "Distorted non-perovskite Goldschmidt tolerance (t < 0.80) caught",
            |x| x.goldschmidt_r_a_pm = 42.0,
        ),
        (
            "MF09",
            "Unconverged Gamma-only DFT k-point sampling rejected",
            |x| x.dft_kpoint_mesh_converged = false,
        ),
        (
            "MF10",
            "Sub-ignition D-T Lawson triple product (< 3e21) rejected",
            |x| x.confinement_tau_e_s = 0.55,
        ),
        (
            "MF11",
            "NIF-style target Q_sci=1.54 wall-plug Q_eng=0.009 < 1 caught",
            |x| {
                x.q_sci = 1.54;
                x.eta_driver = 0.008;
            },
        ),
        (
            "MF12",
            "Tokamak Greenwald density disruption limit (f_G > 1.0) caught",
            |x| x.density_n20_m3 = 1.65,
        ),
        (
            "MF13",
            "Tokamak Troyon MHD beta collapse (beta_N = 4.6 > 3.5) caught",
            |x| x.troyon_beta_n = 4.60,
        ),
        (
            "MF14",
            "Sub-unity D-T tritium breeding deficit (TBR = 0.82) rejected",
            |x| x.tritium_breeding_ratio = 0.82,
        ),
        (
            "MF15",
            "Faraday stoichiometry violation (245 > 169.9 mAh/g LFP) caught",
            |x| x.battery_claimed_active_mah_per_g = 245.0,
        ),
        (
            "MF16",
            "Missing pack inactive mass (<35%) or non-peaceful breach caught",
            |x| {
                x.battery_inactive_mass_fraction = 0.05;
                x.peaceful_civilian_only = false;
            },
        ),
    ];

    let mut traps = Vec::with_capacity(cases.len());
    let mut killed = 0usize;
    for (trap_id, description, mutate) in cases {
        let mut bad = base.clone();
        mutate(&mut bad);
        let res = audit_materials_fusion(&bad);
        let is_killed = !res.passed;
        if is_killed {
            killed += 1;
        }
        traps.push(MaterialsFusionTrapOutcome {
            trap_id,
            description,
            killed: is_killed,
        });
    }
    let total = traps.len();
    let all_ok = positive_control.passed && killed == total;
    let mayo_severity = (killed as f64) / (total as f64);
    let receipt_sha256 = sha256_hex(
        format!(
            "lx8.materials-fusion.v1|{}|{killed}/{total}|{}",
            all_ok, positive_control.audit_sha256
        )
        .as_bytes(),
    );

    MaterialsFusionBatteryReport {
        all_ok,
        positive_control,
        traps,
        mutants_killed: killed,
        mutants_total: total,
        mayo_severity,
        canonical_brand: "Lx8 Labs",
        open_cmi_solved_by_lx8: 0,
        open_questions_closed: 0,
        software_certifies_safety: false,
        outbound_transmitted: false,
        receipt_sha256,
    }
}

pub fn materials_fusion_report_to_json(rep: &MaterialsFusionBatteryReport) -> String {
    let traps_json: Vec<String> = rep
        .traps
        .iter()
        .map(|t| {
            format!(
                "{{\"trapId\":\"{}\",\"description\":\"{}\",\"killed\":{}}}",
                t.trap_id, t.description, t.killed
            )
        })
        .collect();
    format!(
        "{{\"ok\":{},\"schema\":\"lx8.materials-fusion-falsifier.v1\",\"allOk\":{},\"mutantsKilled\":{},\"mutantsTotal\":{},\"mayoSeverity\":{:.4},\"canonicalBrand\":\"{}\",\"openCmiSolvedByLx8\":{},\"openQuestionsClosed\":{},\"softwareCertifiesSafety\":{},\"outboundTransmitted\":{},\"positiveControl\":{{\"passed\":{},\"bcsGapRatio\":{:.4},\"goldschmidtT\":{:.4},\"lawsonTripleE21\":{:.4},\"greenwaldFraction\":{:.4},\"qEngineering\":{:.4},\"faradayCeilingMahPerG\":{:.2},\"peacefulCivilianOnly\":{},\"simulationNotLabProof\":{},\"auditSha256\":\"{}\"}},\"traps\":[{}],\"receiptSha256\":\"{}\"}}",
        rep.all_ok,
        rep.all_ok,
        rep.mutants_killed,
        rep.mutants_total,
        rep.mayo_severity,
        rep.canonical_brand,
        rep.open_cmi_solved_by_lx8,
        rep.open_questions_closed,
        rep.software_certifies_safety,
        rep.outbound_transmitted,
        rep.positive_control.passed,
        rep.positive_control.bcs_gap_ratio,
        rep.positive_control.goldschmidt_t,
        rep.positive_control.lawson_triple_e21,
        rep.positive_control.greenwald_fraction,
        rep.positive_control.q_engineering,
        rep.positive_control.faraday_ceiling_mah_per_g,
        rep.positive_control.peaceful_civilian_only,
        rep.positive_control.simulation_not_lab_proof,
        rep.positive_control.audit_sha256,
        traps_json.join(","),
        rep.receipt_sha256
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_fusion_kills_all_16_traps_and_verifies_exact_scalars() {
        let rep = run_materials_fusion_severe_testing_battery();
        assert!(rep.all_ok, "positive control findings: {:?}", rep.positive_control.findings);
        assert_eq!(rep.mutants_killed, 16);
        assert_eq!(rep.mutants_total, 16);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.positive_control.bcs_gap_ratio > 4.0);
        assert!((rep.positive_control.goldschmidt_t - 1.0016).abs() < 0.002);
        assert!((rep.positive_control.lawson_triple_e21 - 3.96).abs() < 1.0e-9);
        assert!((rep.positive_control.q_engineering - 4.32).abs() < 1.0e-9);
        assert!((rep.positive_control.faraday_ceiling_mah_per_g - 169.89).abs() < 0.05);
        assert!(!rep.software_certifies_safety);
        assert!(!rep.outbound_transmitted);

        // Exact scalar checks (including NIF-style Q_sci=1.54 wall-plug rejection)
        let nif_q_eng = fusion_q_engineering_scalar(1.54, 1.15, 0.40, 0.008);
        assert!(nif_q_eng > 0.0 && nif_q_eng < 0.01);
        assert!(fusion_q_engineering_scalar(10.0, 1.15, 0.90, 0.45).is_nan());
        let lco = faraday_capacity_mah_per_g_scalar(1.0, 97.87);
        assert!((lco - 273.85).abs() < 0.1);
        assert!(faraday_capacity_mah_per_g_scalar(0.0, 97.87).is_nan());

        let js = materials_fusion_report_to_json(&rep);
        assert!(js.contains("\"schema\":\"lx8.materials-fusion-falsifier.v1\""));
        assert!(js.contains("\"mutantsKilled\":16"));
    }
}
