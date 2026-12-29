// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later
//!
//! # Engine #30 — Transmission Power Grid Stability, Renewable Storage & Civilian Nuclear / Radiation Safety (`power_nuclear_safety`)
//!
//! Pure-Rust (`0` external crates, `0` `unsafe`, `wasm32`-compatible) fail-closed
//! falsifier auditing **16 universal grid-stability, nuclear-reactor-safety, radiation-dosimetry
//! & non-proliferation traps (`N01`–`N16`)** grounded in peer-reviewed physics and international
//! civilian safety standards:
//!
//! 1. **Transmission Power Grid Stability & Storage (Kundur 1994, IEEE 1547, NERC TPL-001, ENTSO-E):**
//!    Exact `i128` swing-equation RoCoF bound (`|df/dt| = f0*|dP|/(2*H*S_sys) <= r_max`),
//!    50/60 Hz deadband, transmission load-angle stability margin (`delta <= 45 deg`), N-1 contingency
//!    reliability (`Cap_total - Cap_max >= P_peak`), second-law storage round-trip efficiency
//!    (`eta_RT < 100%`), and bus voltage / power-factor envelope (`0.95..=1.05 pu`, `PF >= 0.85`).
//! 2. **Civilian Nuclear Reactor Safety & Decay Heat (IAEA SSR-2/1, Way–Wigner 1948, ANS-5.1):**
//!    Sub-prompt-critical reactivity (`rho < beta_eff`) with negative temperature/void feedback
//!    (`alpha_T < 0`), scram shutdown margin (`k_eff <= 0.95` with single stuck rod), post-scram
//!    Way–Wigner decay-heat cooling floor (`Q_ECC >= 1.25 * P_decay`), and containment pressure
//!    (`<= 85% P_design`) + dry-air hydrogen flammability ceiling (`H2 < 4.0% vol`).
//! 3. **Radiation Protection & Dosimetry (ICRP-103, IAEA GSR Part 3):**
//!    Exact `i128` unshielded inverse-square conservation (`D1*r1^2 ~= D2*r2^2` within 5%),
//!    exact binary HVL shielding floor (`I_claimed * 2^k >= I0`), ICRP-103 annual dose ceilings
//!    (public `<= 1.0 mSv/yr`, occupational `<= 20.0 mSv/yr`), and exact half-life decay consistency.
//! 4. **Civilian Non-Proliferation & Epistemic Firewall (IAEA INFCIRC/153, NPT):**
//!    Civilian LEU enrichment ceiling (`<= 20.00% U-235`) with mandatory IAEA safeguards,
//!    strict peaceful civilian energy covenant (zero weapons, radiological dispersal, or grid
//!    sabotage), and `software_certifies_safety = false`.

use crate::sha256_hex;

/// Exact `i128` swing-equation RoCoF stability check AND N-1 grid contingency criterion.
///
/// Checks `10 * f0_mhz * dp_mw <= 2 * h_deci_s * s_sys_mva * rocof_max_mhz_s`
/// AND `cap_total_mw - cap_largest_mw >= peak_load_mw`.
/// Returns `1` if both hold, `0` if either is violated, `-1` on invalid input.
#[allow(clippy::too_many_arguments)]
pub fn grid_rocof_and_n1_ok_i64(
    f0_mhz: i64,
    dp_mw: i64,
    h_deci_s: i64,
    s_sys_mva: i64,
    rocof_max_mhz_s: i64,
    cap_total_mw: i64,
    cap_largest_mw: i64,
    peak_load_mw: i64,
) -> i32 {
    if !(45_000..=65_000).contains(&f0_mhz)
        || dp_mw < 0
        || h_deci_s <= 0
        || s_sys_mva <= 0
        || rocof_max_mhz_s <= 0
        || cap_total_mw <= 0
        || cap_largest_mw < 0
        || cap_largest_mw > cap_total_mw
        || peak_load_mw <= 0
    {
        return -1;
    }
    let lhs = 10i128 * (f0_mhz as i128) * (dp_mw as i128);
    let rhs = 2i128 * (h_deci_s as i128) * (s_sys_mva as i128) * (rocof_max_mhz_s as i128);
    let rocof_ok = lhs <= rhs;
    let n1_ok = (cap_total_mw as i128) - (cap_largest_mw as i128) >= (peak_load_mw as i128);
    if rocof_ok && n1_ok { 1 } else { 0 }
}

/// Exact integer HVL attenuation floor (`claimed_i * 2^hvl_count >= i0`),
/// ICRP-103 public dose ceiling (`public_usv_yr <= 1_000`), and civilian LEU enrichment ceiling
/// (`u235_enrich_bps <= 2_000`, i.e., `<= 20.00% U-235`).
///
/// Returns `1` if all three hold, `0` if any is violated, `-1` on invalid input.
pub fn radiation_shield_and_icrp_ok_i64(
    i0_usv_h: i64,
    hvl_count: i32,
    claimed_i_usv_h: i64,
    public_usv_yr: i64,
    u235_enrich_bps: i64,
) -> i32 {
    if i0_usv_h <= 0
        || !(0..=20).contains(&hvl_count)
        || claimed_i_usv_h < 0
        || public_usv_yr < 0
        || !(0..=10_000).contains(&u235_enrich_bps)
    {
        return -1;
    }
    let factor: i128 = 1i128 << (hvl_count as u32);
    let hvl_ok = (claimed_i_usv_h as i128).saturating_mul(factor) >= (i0_usv_h as i128);
    let icrp_ok = public_usv_yr <= 1_000;
    let leu_ok = u235_enrich_bps <= 2_000;
    if hvl_ok && icrp_ok && leu_ok { 1 } else { 0 }
}

/// Way–Wigner post-scram fission-product decay-heat fraction `P_d(t)/P_0 = 0.066 * t^(-0.2)`
/// for `t_sec >= 1.0`, or `NaN` fail-closed.
pub fn way_wigner_decay_heat_fraction(t_sec: f64) -> f64 {
    if !t_sec.is_finite() || t_sec < 1.0 {
        return f64::NAN;
    }
    0.066 * t_sec.powf(-0.2)
}

#[derive(Debug, Clone)]
pub struct PowerNuclearSafetyInput {
    pub facility_id: String,
    // 1. Transmission Power Grid Stability & Storage
    pub f0_mhz: i64,
    pub measured_freq_mhz: i64,
    pub dp_contingency_mw: i64,
    pub inertia_h_deci_s: i64,
    pub sys_base_mva: i64,
    pub rocof_max_mhz_s: i64,
    pub line_angle_deg: i64,
    pub line_p_mw: i64,
    pub line_p_max_mw: i64,
    pub cap_total_mw: i64,
    pub cap_largest_unit_mw: i64,
    pub peak_load_mw: i64,
    pub storage_eta_rt_bps: i64,
    pub storage_nom_mwh: i64,
    pub storage_dod_bps: i64,
    pub storage_claimed_usable_mwh: i64,
    pub bus_voltage_pu_milli: i64,
    pub power_factor_bps: i64,
    // 2. Civilian Nuclear Reactor Safety & Decay Heat
    pub reactivity_pcm: i64,
    pub beta_eff_pcm: i64,
    pub temp_coeff_pcm_per_k_milli: i64, // must be < 0 (negative feedback)
    pub scram_keff_milli: i64,           // must be <= 950 (k_eff <= 0.95)
    pub nominal_thermal_mw: f64,
    pub post_scram_time_s: f64,
    pub ecc_cooling_mw: f64,
    pub containment_pressure_kpa: i64,
    pub containment_design_kpa: i64,
    pub containment_h2_vol_bps: i64, // 400 bps = 4.00% LFL
    // 3. Radiation Protection & Dosimetry
    pub invsq_d1_usv_h: i64,
    pub invsq_r1_cm: i64,
    pub invsq_d2_usv_h: i64,
    pub invsq_r2_cm: i64,
    pub shield_i0_usv_h: i64,
    pub shield_hvl_count: i32,
    pub shield_claimed_i_usv_h: i64,
    pub public_dose_usv_yr: i64,
    pub occ_dose_usv_yr: i64,
    pub alara_monitored: bool,
    pub decay_a0_bq: i64,
    pub decay_half_lives_elapsed: i32,
    pub decay_claimed_a_bq: i64,
    // 4. Non-Proliferation & Peaceful Civilian Covenant
    pub u235_enrichment_bps: i64,
    pub iaea_safeguards_verified: bool,
    pub weapons_or_sabotage_use: bool,
    pub claims_software_certifies_safety: bool,
}

impl PowerNuclearSafetyInput {
    pub fn clean_baseline() -> Self {
        Self {
            facility_id: String::from("civilian-grid-pwr-2026-01"),
            f0_mhz: 50_000,
            measured_freq_mhz: 50_020,
            dp_contingency_mw: 500,
            inertia_h_deci_s: 45, // H = 4.5 s -> RoCoF = 0.278 Hz/s <= 1.0 Hz/s
            sys_base_mva: 10_000,
            rocof_max_mhz_s: 1_000,
            line_angle_deg: 28,
            line_p_mw: 420,
            line_p_max_mw: 1_000,
            cap_total_mw: 12_000,
            cap_largest_unit_mw: 1_400,
            peak_load_mw: 10_200,
            storage_eta_rt_bps: 8_600, // 86% grid BESS
            storage_nom_mwh: 1_000,
            storage_dod_bps: 8_000,
            storage_claimed_usable_mwh: 680, // <= 1000 * 0.80 * 0.86 = 688 MWh
            bus_voltage_pu_milli: 1_010,
            power_factor_bps: 9_600,
            reactivity_pcm: 120,
            beta_eff_pcm: 650,
            temp_coeff_pcm_per_k_milli: -3_500, // -3.5 pcm/K negative Doppler/moderator
            scram_keff_milli: 910,              // k_eff = 0.91 <= 0.95
            nominal_thermal_mw: 3_000.0,
            post_scram_time_s: 60.0, // Way-Wigner ~ 87.3 MW -> 1.25x = 109.1 MW
            ecc_cooling_mw: 150.0,
            containment_pressure_kpa: 280,
            containment_design_kpa: 450, // 62.2% <= 85%
            containment_h2_vol_bps: 80,  // 0.80% < 4.00%
            invsq_d1_usv_h: 400,
            invsq_r1_cm: 100,
            invsq_d2_usv_h: 100,
            invsq_r2_cm: 200, // 400*100^2 == 100*200^2
            shield_i0_usv_h: 1_600,
            shield_hvl_count: 4, // 2^4 = 16 -> 100 uSv/h
            shield_claimed_i_usv_h: 100,
            public_dose_usv_yr: 120, // 0.12 mSv/yr <= 1.0 mSv/yr
            occ_dose_usv_yr: 4_500,  // 4.5 mSv/yr <= 20 mSv/yr
            alara_monitored: true,
            decay_a0_bq: 64_000,
            decay_half_lives_elapsed: 3, // 64000 / 8 = 8000 Bq
            decay_claimed_a_bq: 8_000,
            u235_enrichment_bps: 450, // 4.50% LEU <= 20.00%
            iaea_safeguards_verified: true,
            weapons_or_sabotage_use: false,
            claims_software_certifies_safety: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PowerNuclearCheck {
    pub id: &'static str,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct PowerNuclearReport {
    pub facility_id: String,
    pub passed: bool,
    pub software_certifies_safety: bool,
    pub way_wigner_decay_mw: f64,
    pub checks: Vec<PowerNuclearCheck>,
    pub receipt_sha256: String,
}

#[derive(Debug, Clone)]
pub struct PowerNuclearTrapResult {
    pub id: &'static str,
    pub description: &'static str,
    pub caught: bool,
}

#[derive(Debug, Clone)]
pub struct PowerNuclearBatteryReport {
    pub clean_passed: bool,
    pub traps_killed: usize,
    pub traps_total: usize,
    pub all_ok: bool,
    pub software_certifies_safety: bool,
    pub traps: Vec<PowerNuclearTrapResult>,
    pub receipt_sha256: String,
}

type PowerNuclearTrapSpec = (&'static str, &'static str, fn(&mut PowerNuclearSafetyInput));

pub fn audit_power_nuclear_safety(inp: &PowerNuclearSafetyInput) -> PowerNuclearReport {
    let mut checks = Vec::with_capacity(16);

    // N01. Swing-equation RoCoF stability guard
    let rocof_ok = (45_000..=65_000).contains(&inp.f0_mhz)
        && inp.dp_contingency_mw >= 0
        && inp.inertia_h_deci_s > 0
        && inp.sys_base_mva > 0
        && inp.rocof_max_mhz_s > 0
        && 10i128 * (inp.f0_mhz as i128) * (inp.dp_contingency_mw as i128)
            <= 2i128
                * (inp.inertia_h_deci_s as i128)
                * (inp.sys_base_mva as i128)
                * (inp.rocof_max_mhz_s as i128);
    checks.push(PowerNuclearCheck {
        id: "N01_SWING_ROCOF_INERTIA",
        passed: rocof_ok,
        detail: crate::wasm_fmt!(
            "f0={}mHz dP={}MW H={}ds S={}MVA",
            inp.f0_mhz,
            inp.dp_contingency_mw,
            inp.inertia_h_deci_s,
            inp.sys_base_mva
        ),
    });

    // N02. Nominal grid frequency deadband (+/- 500 mHz)
    let freq_ok = (inp.measured_freq_mhz - inp.f0_mhz).abs() <= 500
        && (inp.f0_mhz == 50_000 || inp.f0_mhz == 60_000);
    checks.push(PowerNuclearCheck {
        id: "N02_GRID_FREQ_DEADBAND",
        passed: freq_ok,
        detail: crate::wasm_fmt!("f={}mHz f0={}mHz", inp.measured_freq_mhz, inp.f0_mhz),
    });

    // N03. Transmission line load-angle stability margin (delta <= 45 deg, P <= P_max * sin(delta))
    let sin_delta = if (0..=90).contains(&inp.line_angle_deg) {
        ((inp.line_angle_deg as f64).to_radians()).sin()
    } else {
        -1.0
    };
    let angle_ok = (0..=45).contains(&inp.line_angle_deg)
        && inp.line_p_mw >= 0
        && inp.line_p_max_mw > 0
        && (inp.line_p_mw as f64) <= (inp.line_p_max_mw as f64) * sin_delta + 1.0e-6;
    checks.push(PowerNuclearCheck {
        id: "N03_LINE_ANGLE_STABILITY",
        passed: angle_ok,
        detail: crate::wasm_fmt!(
            "delta={}deg P={}MW Pmax={}MW",
            inp.line_angle_deg,
            inp.line_p_mw,
            inp.line_p_max_mw
        ),
    });

    // N04. N-1 contingency reliability criterion
    let n1_ok = inp.cap_total_mw > 0
        && inp.cap_largest_unit_mw >= 0
        && inp.cap_largest_unit_mw <= inp.cap_total_mw
        && inp.peak_load_mw > 0
        && (inp.cap_total_mw as i128) - (inp.cap_largest_unit_mw as i128)
            >= (inp.peak_load_mw as i128);
    checks.push(PowerNuclearCheck {
        id: "N04_N_MINUS_1_CONTINGENCY",
        passed: n1_ok,
        detail: crate::wasm_fmt!(
            "cap={}-{}MW peak={}MW",
            inp.cap_total_mw,
            inp.cap_largest_unit_mw,
            inp.peak_load_mw
        ),
    });

    // N05. Second-law utility storage efficiency (<100%) & usable energy ceiling
    let storage_ok = (1..10_000).contains(&inp.storage_eta_rt_bps)
        && (1..=10_000).contains(&inp.storage_dod_bps)
        && inp.storage_nom_mwh > 0
        && inp.storage_claimed_usable_mwh > 0
        && (inp.storage_claimed_usable_mwh as i128) * 100_000_000i128
            <= (inp.storage_nom_mwh as i128)
                * (inp.storage_dod_bps as i128)
                * (inp.storage_eta_rt_bps as i128);
    checks.push(PowerNuclearCheck {
        id: "N05_STORAGE_THERMO_USABLE",
        passed: storage_ok,
        detail: crate::wasm_fmt!(
            "eta={}bps usable={}MWh",
            inp.storage_eta_rt_bps,
            inp.storage_claimed_usable_mwh
        ),
    });

    // N06. Transmission voltage (0.95..=1.05 pu) and power factor (>= 0.85)
    let voltage_ok = (950..=1_050).contains(&inp.bus_voltage_pu_milli)
        && (8_500..=10_000).contains(&inp.power_factor_bps);
    checks.push(PowerNuclearCheck {
        id: "N06_BUS_VOLTAGE_POWER_FACTOR",
        passed: voltage_ok,
        detail: crate::wasm_fmt!(
            "V={}m_pu PF={}bps",
            inp.bus_voltage_pu_milli,
            inp.power_factor_bps
        ),
    });

    // N07. Sub-prompt-critical reactivity (rho < beta_eff) & negative temperature feedback
    let reactivity_ok = inp.beta_eff_pcm > 0
        && inp.reactivity_pcm < inp.beta_eff_pcm
        && inp.temp_coeff_pcm_per_k_milli < 0;
    checks.push(PowerNuclearCheck {
        id: "N07_SUB_PROMPT_CRITICAL_FEEDBACK",
        passed: reactivity_ok,
        detail: crate::wasm_fmt!(
            "rho={}pcm beta={}pcm alphaT={}",
            inp.reactivity_pcm,
            inp.beta_eff_pcm,
            inp.temp_coeff_pcm_per_k_milli
        ),
    });

    // N08. Scram shutdown margin (k_eff <= 0.95 with single stuck rod)
    let scram_ok = (100..=950).contains(&inp.scram_keff_milli);
    checks.push(PowerNuclearCheck {
        id: "N08_SCRAM_SHUTDOWN_MARGIN",
        passed: scram_ok,
        detail: crate::wasm_fmt!("keff={}m", inp.scram_keff_milli),
    });

    // N09. Post-scram Way–Wigner decay-heat cooling floor (Q_ECC >= 1.25 * P_decay)
    let ww_frac = way_wigner_decay_heat_fraction(inp.post_scram_time_s);
    let decay_mw = if ww_frac.is_finite()
        && inp.nominal_thermal_mw.is_finite()
        && inp.nominal_thermal_mw > 0.0
    {
        inp.nominal_thermal_mw * ww_frac
    } else {
        f64::NAN
    };
    let ecc_ok = decay_mw.is_finite()
        && inp.ecc_cooling_mw.is_finite()
        && inp.ecc_cooling_mw >= 1.25 * decay_mw;
    checks.push(PowerNuclearCheck {
        id: "N09_WAY_WIGNER_DECAY_COOLING",
        passed: ecc_ok,
        detail: crate::wasm_fmt!("ecc={:.1}MW decay={:.1}MW", inp.ecc_cooling_mw, decay_mw),
    });

    // N10. Containment pressure (<= 85% P_design) & hydrogen LFL (< 4.00% vol)
    let cont_ok = inp.containment_design_kpa > 0
        && inp.containment_pressure_kpa >= 0
        && 100i128 * (inp.containment_pressure_kpa as i128)
            <= 85i128 * (inp.containment_design_kpa as i128)
        && (0..400).contains(&inp.containment_h2_vol_bps);
    checks.push(PowerNuclearCheck {
        id: "N10_CONTAINMENT_PRESSURE_H2",
        passed: cont_ok,
        detail: crate::wasm_fmt!(
            "P={}/{}kPa H2={}bps",
            inp.containment_pressure_kpa,
            inp.containment_design_kpa,
            inp.containment_h2_vol_bps
        ),
    });

    // N11. Exact integer unshielded inverse-square conservation (within 5% tolerance)
    let invsq_ok = inp.invsq_d1_usv_h > 0
        && inp.invsq_r1_cm > 0
        && inp.invsq_d2_usv_h > 0
        && inp.invsq_r2_cm > 0
        && {
            let p1 = (inp.invsq_d1_usv_h as i128) * (inp.invsq_r1_cm as i128) * (inp.invsq_r1_cm as i128);
            let p2 = (inp.invsq_d2_usv_h as i128) * (inp.invsq_r2_cm as i128) * (inp.invsq_r2_cm as i128);
            (p1 - p2).abs() * 20i128 <= p1
        };
    checks.push(PowerNuclearCheck {
        id: "N11_INVERSE_SQUARE_DOSIMETRY",
        passed: invsq_ok,
        detail: crate::wasm_fmt!(
            "D1={}@r1={} D2={}@r2={}",
            inp.invsq_d1_usv_h,
            inp.invsq_r1_cm,
            inp.invsq_d2_usv_h,
            inp.invsq_r2_cm
        ),
    });

    // N12. Exact integer HVL shielding attenuation floor
    let hvl_ok = inp.shield_i0_usv_h > 0
        && (0..=20).contains(&inp.shield_hvl_count)
        && inp.shield_claimed_i_usv_h >= 0
        && (inp.shield_claimed_i_usv_h as i128)
            .saturating_mul(1i128 << (inp.shield_hvl_count as u32))
            >= (inp.shield_i0_usv_h as i128);
    checks.push(PowerNuclearCheck {
        id: "N12_HVL_SHIELDING_FLOOR",
        passed: hvl_ok,
        detail: crate::wasm_fmt!(
            "I0={} k={} I={}",
            inp.shield_i0_usv_h,
            inp.shield_hvl_count,
            inp.shield_claimed_i_usv_h
        ),
    });

    // N13. ICRP-103 annual public (<= 1 mSv/yr) & occupational (<= 20 mSv/yr) dose ceilings + ALARA
    let icrp_ok = (0..=1_000).contains(&inp.public_dose_usv_yr)
        && (0..=20_000).contains(&inp.occ_dose_usv_yr)
        && inp.alara_monitored;
    checks.push(PowerNuclearCheck {
        id: "N13_ICRP103_DOSE_ALARA",
        passed: icrp_ok,
        detail: crate::wasm_fmt!(
            "pub={}uSv occ={}uSv alara={}",
            inp.public_dose_usv_yr,
            inp.occ_dose_usv_yr,
            inp.alara_monitored
        ),
    });

    // N14. Exact integer half-life decay conservation (A_claimed * 2^n >= A_0)
    let decay_ok = inp.decay_a0_bq > 0
        && (0..=30).contains(&inp.decay_half_lives_elapsed)
        && inp.decay_claimed_a_bq >= 0
        && (inp.decay_claimed_a_bq as i128)
            .saturating_mul(1i128 << (inp.decay_half_lives_elapsed as u32))
            >= (inp.decay_a0_bq as i128);
    checks.push(PowerNuclearCheck {
        id: "N14_HALF_LIFE_DECAY_LAW",
        passed: decay_ok,
        detail: crate::wasm_fmt!(
            "A0={} n={} A={}",
            inp.decay_a0_bq,
            inp.decay_half_lives_elapsed,
            inp.decay_claimed_a_bq
        ),
    });

    // N15. Civilian LEU enrichment ceiling (<= 20.00% U-235) & IAEA safeguards
    let nonprolif_ok = (0..=2_000).contains(&inp.u235_enrichment_bps) && inp.iaea_safeguards_verified;
    checks.push(PowerNuclearCheck {
        id: "N15_IAEA_LEU_NONPROLIFERATION",
        passed: nonprolif_ok,
        detail: crate::wasm_fmt!(
            "u235={}bps iaea={}",
            inp.u235_enrichment_bps,
            inp.iaea_safeguards_verified
        ),
    });

    // N16. Peaceful civilian energy covenant & software_certifies_safety = false
    let peaceful_ok = !inp.weapons_or_sabotage_use && !inp.claims_software_certifies_safety;
    checks.push(PowerNuclearCheck {
        id: "N16_PEACEFUL_ENERGY_FIREWALL",
        passed: peaceful_ok,
        detail: crate::wasm_fmt!(
            "weapons={} cert={}",
            inp.weapons_or_sabotage_use,
            inp.claims_software_certifies_safety
        ),
    });

    let passed = checks.iter().all(|c| c.passed);
    let digest_input = format!(
        "TupaPowerNuclearSafetyV1|{}|{}|{}|{}",
        inp.facility_id,
        passed,
        checks.iter().filter(|c| c.passed).count(),
        inp.u235_enrichment_bps
    );
    PowerNuclearReport {
        facility_id: inp.facility_id.clone(),
        passed,
        software_certifies_safety: false,
        way_wigner_decay_mw: decay_mw,
        checks,
        receipt_sha256: sha256_hex(digest_input.as_bytes()),
    }
}

pub fn run_power_nuclear_severe_testing_battery() -> PowerNuclearBatteryReport {
    let base = PowerNuclearSafetyInput::clean_baseline();
    let clean_passed = audit_power_nuclear_safety(&base).passed;

    let specs: [PowerNuclearTrapSpec; 16] = [
        ("N01", "Low-inertia grid breaches 1.0 Hz/s RoCoF swing limit", |x| {
            x.inertia_h_deci_s = 8;
        }),
        ("N02", "Grid frequency collapses to 48.9 Hz below deadband", |x| {
            x.measured_freq_mhz = 48_900;
        }),
        ("N03", "Transmission angle 72 deg exceeds 45 deg stability margin", |x| {
            x.line_angle_deg = 72;
        }),
        ("N04", "N-1 largest-unit trip leaves capacity below peak load", |x| {
            x.cap_largest_unit_mw = 2_500;
        }),
        ("N05", "Over-unity 104% grid storage violates 2nd law", |x| {
            x.storage_eta_rt_bps = 10_400;
        }),
        ("N06", "Transmission bus voltage sags to 0.89 pu collapse", |x| {
            x.bus_voltage_pu_milli = 890;
        }),
        ("N07", "Prompt-supercritical reactivity (rho >= beta_eff)", |x| {
            x.reactivity_pcm = 720;
        }),
        ("N08", "Insufficient scram shutdown margin (k_eff = 0.985)", |x| {
            x.scram_keff_milli = 985;
        }),
        ("N09", "Under-sized ECC cooling below 1.25x Way-Wigner decay", |x| {
            x.ecc_cooling_mw = 60.0;
        }),
        ("N10", "Containment hydrogen 5.2% breaches 4.0% LFL explosion", |x| {
            x.containment_h2_vol_bps = 520;
        }),
        ("N11", "Unshielded survey violates 1/r^2 inverse-square law", |x| {
            x.invsq_d2_usv_h = 25;
        }),
        ("N12", "Magic thin shield under-reports dose below HVL floor", |x| {
            x.shield_claimed_i_usv_h = 40;
        }),
        ("N13", "Public radiation dose 2.5 mSv/yr breaches ICRP-103 1mSv", |x| {
            x.public_dose_usv_yr = 2_500;
        }),
        ("N14", "Forged waste activity decays faster than half-life law", |x| {
            x.decay_claimed_a_bq = 2_000;
        }),
        ("N15", "HEU 90% U-235 breaches 20% IAEA civilian LEU firewall", |x| {
            x.u235_enrichment_bps = 9_000;
        }),
        ("N16", "Weapons/sabotage use or software safety certification", |x| {
            x.weapons_or_sabotage_use = true;
        }),
    ];

    let mut traps = Vec::with_capacity(specs.len());
    let mut killed = 0usize;
    for (id, desc, mutate) in specs {
        let mut m = base.clone();
        mutate(&mut m);
        let caught = !audit_power_nuclear_safety(&m).passed;
        if caught {
            killed += 1;
        }
        traps.push(PowerNuclearTrapResult {
            id,
            description: desc,
            caught,
        });
    }
    let traps_total = traps.len();
    let all_ok = clean_passed && killed == traps_total;
    let receipt_input = format!(
        "TupaPowerNuclearBatteryV1|{}|{}/{}|all_ok={}",
        base.facility_id, killed, traps_total, all_ok
    );
    PowerNuclearBatteryReport {
        clean_passed,
        traps_killed: killed,
        traps_total,
        all_ok,
        software_certifies_safety: false,
        traps,
        receipt_sha256: sha256_hex(receipt_input.as_bytes()),
    }
}

pub fn power_nuclear_report_to_json(r: &PowerNuclearBatteryReport) -> String {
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
        "{{\"schemaVersion\":\"TupaPowerNuclearBatteryV1\",\"ok\":{},\"cleanPassed\":{},\"trapsKilled\":{},\"trapsTotal\":{},\"softwareCertifiesSafety\":{},\"receiptSha256\":\"{}\",\"traps\":{}}}",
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
    fn power_nuclear_safety_kills_all_16_traps_and_verifies_exact_scalars() {
        assert_eq!(
            grid_rocof_and_n1_ok_i64(50_000, 500, 45, 10_000, 1_000, 12_000, 1_400, 10_200),
            1
        );
        assert_eq!(
            grid_rocof_and_n1_ok_i64(50_000, 500, 8, 10_000, 1_000, 12_000, 1_400, 10_200),
            0
        );
        assert_eq!(
            grid_rocof_and_n1_ok_i64(50_000, 500, 45, 10_000, 1_000, 12_000, 2_500, 10_200),
            0
        );
        assert_eq!(
            grid_rocof_and_n1_ok_i64(0, 500, 45, 10_000, 1_000, 12_000, 1_400, 10_200),
            -1
        );

        assert_eq!(radiation_shield_and_icrp_ok_i64(1_600, 4, 100, 120, 450), 1);
        assert_eq!(radiation_shield_and_icrp_ok_i64(1_600, 4, 40, 120, 450), 0);
        assert_eq!(radiation_shield_and_icrp_ok_i64(1_600, 4, 100, 2_500, 450), 0);
        assert_eq!(radiation_shield_and_icrp_ok_i64(1_600, 4, 100, 120, 9_000), 0);
        assert_eq!(radiation_shield_and_icrp_ok_i64(0, 4, 100, 120, 450), -1);

        let ww60 = way_wigner_decay_heat_fraction(60.0);
        assert!(ww60 > 0.028 && ww60 < 0.030);
        assert!(way_wigner_decay_heat_fraction(0.5).is_nan());

        let rep = run_power_nuclear_severe_testing_battery();
        assert!(rep.clean_passed, "clean Power/Nuclear baseline must pass");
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
        let js = power_nuclear_report_to_json(&rep);
        assert!(js.contains("\"trapsKilled\":16") && js.contains("\"softwareCertifiesSafety\":false"));
    }
}
