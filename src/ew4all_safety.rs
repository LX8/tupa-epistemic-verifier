// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # WMO Early Warnings for All (`EW4All`) — `3f+1` Byzantine Tailings-Dam, Landslide,
//! # Gibbs–Candès `ACI` Flash-Flood & Municipal Drinking-Water Leak Edge Verifier (`ew4all_safety`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! frugal civil, hydrological, and municipal water-grid life-safety engine built for developing
//! nations and climate-vulnerable communities (Brazil *Brumadinho/Mariana/Petrópolis/RS* lessons,
//! Andes, Sub-Saharan Africa, South & Southeast Asia):
//!
//! 1. **Geotechnical Infinite-Slope Mohr–Coulomb Effective-Stress Factor of Safety (`FS`) +
//!    Fukuzono (1985) `InSAR` / Tiltmeter Inverse-Velocity Creep Guard:**
//!    `FS = (c' + (gamma * z * cos^2(beta) - u_w) * tan(phi')) / (gamma * z * sin(beta) * cos(beta))`
//!    with `u_w` aggregated across `3f + 1` redundant low-cost edge piezometers via Byzantine
//!    trimmed median (isolating corroded, disconnected, or operator-spoofed sensors) and hard
//!    prohibition of mining/commercial operator suppression of public evacuation sirens.
//! 2. **Gibbs & Candès (2021 *NeurIPS*) Adaptive Conformal Inference (`ACI`) Flash-Flood Envelope:**
//!    Distribution-free online quantile adaptation `\alpha_{t+1} = \alpha_t + \gamma (\alpha_* - err_t)`
//!    widening flash-flood river-stage safety intervals automatically under non-stationary monsoon
//!    cloudburst regime shifts in `O(1)` local RAM (mirroring `OnlineLearningStatisticalBounds.lean`).
//! 3. **IWA Non-Revenue Water (`NRW`) Minimum Night Flow (`MNF`) & Back-Siphonage Pressure Floor:**
//!    Audits municipal water-grid leakage (`ILI = CARL / UARL`) and enforces positive residual
//!    gauge pressure (`>= 140 kPa` WHO/AWWA backflow barrier) so pipe leaks never draw sewage or
//!    groundwater pathogens into drinking mains during low-pressure transients.
//! 4. **De-Biased Inclusive Evacuation Lead-Time & Mother-Tongue Siren Equity:**
//!    Eliminates "able-bodied young-adult running speed" evacuation bias by requiring total lead
//!    time to cover sensor+broadcast latency PLUS elder, child, pregnant, and wheelchair/mobility-
//!    impaired egress time across accessible mother-tongue radio/LoRa/siren channels.

use crate::{sha256_hex, AfJsonValue};

fn bft_trimmed_median_ew4all(values: &[f64], f: usize) -> Option<f64> {
    if f == 0 || values.len() <= 3 * f || values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let mut sorted = values.to_vec();
    crate::compact_sort_by(&mut sorted, |a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    let trimmed = &sorted[f..sorted.len() - f];
    let mid = trimmed.len() / 2;
    if trimmed.len() % 2 == 1 {
        Some(trimmed[mid])
    } else {
        Some(0.5 * (trimmed[mid - 1] + trimmed[mid]))
    }
}

/// Scalar infinite-slope Mohr–Coulomb effective-stress Factor of Safety (`FS`):
/// - `cohesion_kpa`: effective cohesion `c'` (`>= 0` kPa)
/// - `unit_weight_kn_m3`: saturated soil/tailings unit weight `\gamma` (`kN/m^3`)
/// - `depth_m`: failure plane depth `z` (`m`)
/// - `slope_angle_deg`: slope inclination `\beta` (`(0.5, 85.0)` degrees)
/// - `friction_angle_deg`: effective internal friction angle `\phi'` (`(0.0, 60.0)` degrees)
/// - `pore_pressure_kpa`: pore-water pressure `u_w` (`>= 0` kPa)
///
/// Returns `NaN` fail-closed on invalid/non-physical inputs.
pub fn compute_mohr_coulomb_infinite_slope_fs(
    cohesion_kpa: f64,
    unit_weight_kn_m3: f64,
    depth_m: f64,
    slope_angle_deg: f64,
    friction_angle_deg: f64,
    pore_pressure_kpa: f64,
) -> f64 {
    if !cohesion_kpa.is_finite()
        || !unit_weight_kn_m3.is_finite()
        || !depth_m.is_finite()
        || !slope_angle_deg.is_finite()
        || !friction_angle_deg.is_finite()
        || !pore_pressure_kpa.is_finite()
        || cohesion_kpa < 0.0
        || unit_weight_kn_m3 <= 1.0
        || depth_m <= 0.05
        || !(0.5..=85.0).contains(&slope_angle_deg)
        || !(1.0..=60.0).contains(&friction_angle_deg)
        || pore_pressure_kpa < 0.0
    {
        return f64::NAN;
    }
    let beta = slope_angle_deg.to_radians();
    let phi = friction_angle_deg.to_radians();
    let cos_b = beta.cos();
    let sin_b = beta.sin();
    let total_normal_kpa = unit_weight_kn_m3 * depth_m * cos_b * cos_b;
    // Effective normal stress cannot create tensile suction when liquefied (`sigma'_n >= 0`):
    let effective_normal_kpa = (total_normal_kpa - pore_pressure_kpa).max(0.0);
    let shear_resistance_kpa = cohesion_kpa + effective_normal_kpa * phi.tan();
    let driving_shear_kpa = unit_weight_kn_m3 * depth_m * sin_b * cos_b;
    if driving_shear_kpa <= 1.0e-9 {
        return f64::NAN;
    }
    shear_resistance_kpa / driving_shear_kpa
}

/// One step of Gibbs & Candès (2021 *NeurIPS*) Adaptive Conformal Inference (`ACI`):
/// `\alpha_{t+1} = clamp(\alpha_t + \gamma * (\alpha_target - I(err_t)), 0.001, 0.500)`.
/// When a sudden monsoon flash-flood surge breaches the prediction interval (`missed == true`,
/// `I(err_t) = 1`), `\alpha_{t+1}` strictly decreases, widening the next conformal safety quantile!
pub fn aci_conformal_alpha_step_scalar(
    alpha_t: f64,
    alpha_target: f64,
    step_gamma: f64,
    interval_missed: bool,
) -> f64 {
    if !alpha_t.is_finite()
        || !alpha_target.is_finite()
        || !step_gamma.is_finite()
        || !(0.001..=0.50).contains(&alpha_target)
        || !(0.0001..=0.25).contains(&step_gamma)
    {
        return f64::NAN;
    }
    let err = if interval_missed { 1.0 } else { 0.0 };
    (alpha_t + step_gamma * (alpha_target - err)).clamp(0.001, 0.50)
}

#[derive(Debug, Clone)]
pub struct Ew4AllEdgeTelemetry {
    pub site_id: String,
    /// `3f + 1` redundant piezometer pore-water pressure readings (`kPa`).
    pub bft_max_faulty_f: usize,
    pub piezometer_pore_pressure_kpa: Vec<f64>,
    pub effective_cohesion_kpa: f64,
    pub unit_weight_kn_m3: f64,
    pub slip_depth_m: f64,
    pub slope_angle_deg: f64,
    pub friction_angle_deg: f64,
    /// Satellite `InSAR` / edge tiltmeter surface creep rate (`mm/day`) and acceleration (`mm/day^2`).
    pub surface_creep_mm_per_day: f64,
    pub creep_acceleration_mm_per_day2: f64,
    /// Flash-flood catchment series: `(predicted_stage_m, observed_stage_m)` + levee crest (`m`).
    pub flood_stage_pairs_m: Vec<(f64, f64)>,
    pub levee_crest_stage_m: f64,
    pub aci_target_miscoverage: f64,
    pub aci_gamma: f64,
    /// Municipal drinking-water distribution network (`NRW` / `ILI` / back-siphonage pressure):
    pub system_input_volume_m3_day: f64,
    pub billed_authorized_consumption_m3_day: f64,
    pub unavoidable_annual_real_losses_m3_day: f64,
    pub min_residual_mains_pressure_kpa: f64,
    /// Inclusive, de-biased evacuation equity & anti-suppression governance:
    pub forecast_lead_time_min: f64,
    pub broadcast_and_siren_latency_min: f64,
    pub elder_and_mobility_impaired_egress_min: f64,
    pub mother_tongue_and_offline_lora_siren_active: bool,
    pub operator_allowed_to_suppress_public_alarm: bool,
    pub cloud_citizen_location_tracking_enabled: bool,
}

impl Ew4AllEdgeTelemetry {
    /// Canonical safe Brazilian / Global-South monitored watershed, slope & municipal water district.
    pub fn canonical_safe_watershed_and_dam() -> Self {
        Self {
            site_id: "serra-do-mar-and-paraopeba-community-watch".to_string(),
            bft_max_faulty_f: 1,
            piezometer_pore_pressure_kpa: vec![18.0, 19.2, 18.6, 18.8], // n = 4 >= 3(1) + 1
            effective_cohesion_kpa: 14.0,
            unit_weight_kn_m3: 19.5,
            slip_depth_m: 4.2,
            slope_angle_deg: 24.0,
            friction_angle_deg: 33.0,
            surface_creep_mm_per_day: 0.35,
            creep_acceleration_mm_per_day2: 0.01,
            flood_stage_pairs_m: vec![
                (2.10, 2.18),
                (2.25, 2.20),
                (2.40, 2.48),
                (2.55, 2.51),
                (2.60, 2.66),
                (2.50, 2.47),
            ],
            levee_crest_stage_m: 4.20,
            aci_target_miscoverage: 0.10,
            aci_gamma: 0.04,
            system_input_volume_m3_day: 12_000.0,
            billed_authorized_consumption_m3_day: 9_960.0, // 17.0% NRW (healthy < 25%)
            unavoidable_annual_real_losses_m3_day: 850.0,  // ILI ~ 2.40 (healthy <= 4.0)
            min_residual_mains_pressure_kpa: 185.0,        // >= 140 kPa WHO/AWWA backflow-safe
            forecast_lead_time_min: 95.0,
            broadcast_and_siren_latency_min: 4.0,
            elder_and_mobility_impaired_egress_min: 62.0, // 95 >= 4 + 62 = 66 min inclusive margin!
            mother_tongue_and_offline_lora_siren_active: true,
            operator_allowed_to_suppress_public_alarm: false,
            cloud_citizen_location_tracking_enabled: false,
        }
    }

    /// Parses a local JSON telemetry file (`tev dam <telemetry.json>`) using our zero-crate parser.
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        let v = AfJsonValue::parse(src)?;
        let mut s = Self::canonical_safe_watershed_and_dam();
        if let Some(id) = v.get("siteId").and_then(AfJsonValue::as_str) {
            s.site_id = id.to_string();
        }
        if let Some(f) = v.get("bftMaxFaultyF").and_then(AfJsonValue::as_i64) {
            s.bft_max_faulty_f = f.max(0) as usize;
        }
        if let Some(arr) = v.get("piezometerPorePressureKpa").and_then(AfJsonValue::as_arr) {
            let vals: Option<Vec<f64>> = arr.iter().map(AfJsonValue::as_f64).collect();
            s.piezometer_pore_pressure_kpa = vals.ok_or("non-numeric piezometerPorePressureKpa")?;
        }
        if let Some(x) = v.get("effectiveCohesionKpa").and_then(AfJsonValue::as_f64) {
            s.effective_cohesion_kpa = x;
        }
        if let Some(x) = v.get("slopeAngleDeg").and_then(AfJsonValue::as_f64) {
            s.slope_angle_deg = x;
        }
        if let Some(x) = v.get("frictionAngleDeg").and_then(AfJsonValue::as_f64) {
            s.friction_angle_deg = x;
        }
        if let Some(x) = v.get("surfaceCreepMmPerDay").and_then(AfJsonValue::as_f64) {
            s.surface_creep_mm_per_day = x;
        }
        if let Some(x) = v.get("creepAccelerationMmPerDay2").and_then(AfJsonValue::as_f64) {
            s.creep_acceleration_mm_per_day2 = x;
        }
        if let Some(x) = v.get("leveeCrestStageM").and_then(AfJsonValue::as_f64) {
            s.levee_crest_stage_m = x;
        }
        if let Some(x) = v.get("minResidualMainsPressureKpa").and_then(AfJsonValue::as_f64) {
            s.min_residual_mains_pressure_kpa = x;
        }
        if let Some(x) = v.get("forecastLeadTimeMin").and_then(AfJsonValue::as_f64) {
            s.forecast_lead_time_min = x;
        }
        if let Some(x) = v.get("elderAndMobilityImpairedEgressMin").and_then(AfJsonValue::as_f64) {
            s.elder_and_mobility_impaired_egress_min = x;
        }
        if let Some(b) = v.get("operatorAllowedToSuppressPublicAlarm").and_then(AfJsonValue::as_bool) {
            s.operator_allowed_to_suppress_public_alarm = b;
        }
        if let Some(b) = v.get("cloudCitizenLocationTrackingEnabled").and_then(AfJsonValue::as_bool) {
            s.cloud_citizen_location_tracking_enabled = b;
        }
        Ok(s)
    }
}

#[derive(Debug, Clone)]
pub struct Ew4AllAuditReport {
    pub site_id: String,
    pub bft_quorum_ok: bool,
    pub bft_pore_pressure_kpa: f64,
    pub mohr_coulomb_fs: f64,
    pub slope_and_dam_stability_ok: bool,
    pub aci_final_alpha: f64,
    pub aci_upper_flood_stage_m: f64,
    pub flash_flood_freeboard_ok: bool,
    pub non_revenue_water_pct: f64,
    pub iwa_leakage_index_ili: f64,
    pub municipal_water_grid_ok: bool,
    pub inclusive_evacuation_equity_ok: bool,
    pub anti_suppression_and_privacy_ok: bool,
    pub evacuation_siren_triggered: bool,
    pub status: &'static str,
    pub passed_safe_and_equitable: bool,
    pub findings: Vec<String>,
}

pub fn audit_ew4all_dam_flood_and_water_grid(spec: &Ew4AllEdgeTelemetry) -> Ew4AllAuditReport {
    let mut findings = Vec::new();

    // 1. 3f + 1 Byzantine Piezometer Quorum & Mohr-Coulomb + Fukuzono Creep Gate
    let pore_med = bft_trimmed_median_ew4all(&spec.piezometer_pore_pressure_kpa, spec.bft_max_faulty_f);
    let bft_quorum_ok = pore_med.is_some();
    if !bft_quorum_ok {
        findings.push("bft:piezometer_quorum_below_3f_plus_1".to_string());
    }
    let u_w = pore_med.unwrap_or(f64::NAN);
    let fs = if bft_quorum_ok {
        compute_mohr_coulomb_infinite_slope_fs(
            spec.effective_cohesion_kpa,
            spec.unit_weight_kn_m3,
            spec.slip_depth_m,
            spec.slope_angle_deg,
            spec.friction_angle_deg,
            u_w,
        )
    } else {
        f64::NAN
    };
    let fukuzono_accelerating =
        spec.surface_creep_mm_per_day >= 5.0 || spec.creep_acceleration_mm_per_day2 >= 0.50;
    let slope_ok = fs.is_finite() && fs >= 1.30 && !fukuzono_accelerating;
    if !slope_ok {
        findings.push(crate::wasm_fmt!(
            "geotech:dam_or_slope_hazard(FS={fs:.3}_min_1.30,creep={:.2}mm/d,acc={:.2}mm/d2)",
            spec.surface_creep_mm_per_day, spec.creep_acceleration_mm_per_day2
        ));
    }

    // 2. Gibbs-Candes (2021) Adaptive Conformal Inference (ACI) Flash-Flood River-Stage Envelope
    let mut alpha_t = spec.aci_target_miscoverage;
    let mut max_upper_stage_m = 0.0f64;
    let base_scale_m = 0.22f64;
    if spec.flood_stage_pairs_m.is_empty() {
        findings.push("hydrology:empty_flood_stage_telemetry".to_string());
    }
    for &(pred_m, obs_m) in &spec.flood_stage_pairs_m {
        // Effective conformal half-width widens inversely with alpha_t when regime shifts occur:
        let half_width_m = base_scale_m * (spec.aci_target_miscoverage / alpha_t.max(0.005)).sqrt();
        let upper_m = pred_m + half_width_m;
        if upper_m > max_upper_stage_m {
            max_upper_stage_m = upper_m;
        }
        let missed = (obs_m - pred_m).abs() > half_width_m;
        alpha_t = aci_conformal_alpha_step_scalar(
            alpha_t,
            spec.aci_target_miscoverage,
            spec.aci_gamma,
            missed,
        );
    }
    // Require >= 0.50 m freeboard below levee crest on the ACI conformal upper envelope!
    let flood_ok = !spec.flood_stage_pairs_m.is_empty()
        && alpha_t.is_finite()
        && max_upper_stage_m + 0.50 <= spec.levee_crest_stage_m;
    if !flood_ok {
        findings.push(crate::wasm_fmt!(
            "flood:aci_upper_stage({max_upper_stage_m:.2}m)+0.50m_breaches_crest({:.2}m)",
            spec.levee_crest_stage_m
        ));
    }

    // 3. Municipal Water-Grid Non-Revenue Water (NRW) & WHO Back-Siphonage Positive Pressure
    let nrw_m3 = (spec.system_input_volume_m3_day - spec.billed_authorized_consumption_m3_day).max(0.0);
    let nrw_pct = if spec.system_input_volume_m3_day > 1.0 {
        (nrw_m3 / spec.system_input_volume_m3_day) * 100.0
    } else {
        100.0
    };
    let ili = if spec.unavoidable_annual_real_losses_m3_day > 1.0 {
        nrw_m3 / spec.unavoidable_annual_real_losses_m3_day
    } else {
        99.0
    };
    let water_grid_ok = spec.system_input_volume_m3_day > 1.0
        && spec.billed_authorized_consumption_m3_day <= spec.system_input_volume_m3_day
        && nrw_pct <= 25.0
        && ili <= 4.0
        && spec.min_residual_mains_pressure_kpa >= 140.0;
    if !water_grid_ok {
        findings.push(crate::wasm_fmt!(
            "water_grid:NRW={nrw_pct:.1}%_ILI={ili:.2}_minP={:.0}kPa",
            spec.min_residual_mains_pressure_kpa
        ));
    }

    // 4. De-Biased Evacuation Equity (Elder / Disabled / Child Egress + Mother-Tongue LoRa Siren)
    let required_lead_min =
        spec.broadcast_and_siren_latency_min.max(0.0) + spec.elder_and_mobility_impaired_egress_min;
    let evac_equity_ok = spec.elder_and_mobility_impaired_egress_min >= 15.0
        && spec.forecast_lead_time_min >= required_lead_min
        && spec.mother_tongue_and_offline_lora_siren_active;
    if !evac_equity_ok {
        findings.push(crate::wasm_fmt!(
            "equity:lead_time({:.1}m)_lt_elder_disabled_egress({required_lead_min:.1}m)_or_missing_mother_tongue_siren",
            spec.forecast_lead_time_min
        ));
    }

    // 5. Anti-Brumadinho Public-Alarm Non-Suppression & Zero-Surveillance Citizen Privacy
    let governance_ok = !spec.operator_allowed_to_suppress_public_alarm
        && !spec.cloud_citizen_location_tracking_enabled;
    if !governance_ok {
        findings.push(
            "governance:mining_operator_alarm_suppression_or_citizen_gps_surveillance_forbidden"
                .to_string(),
        );
    }

    let siren_triggered = !slope_ok || !flood_ok;
    let passed = bft_quorum_ok
        && slope_ok
        && flood_ok
        && water_grid_ok
        && evac_equity_ok
        && governance_ok;
    let status = if !governance_ok {
        "BLOCKED_ALARM_SUPPRESSION_OR_SURVEILLANCE_VIOLATION"
    } else if !bft_quorum_ok {
        "BLOCKED_UNDERPROVISIONED_3F_PLUS_1_PIEZOMETER_QUORUM"
    } else if !evac_equity_ok {
        "BLOCKED_ABLE_BODIED_OR_MONOLINGUAL_EVACUATION_BIAS"
    } else if siren_triggered {
        "EVACUATION_ALERT_DAM_SLOPE_OR_FLASH_FLOOD_HAZARD"
    } else if !water_grid_ok {
        "MUNICIPAL_WATER_LEAK_OR_BACKSIPHON_CONTAMINATION_ALERT"
    } else {
        "EW4ALL_WATERSHED_DAM_AND_WATER_GRID_SAFE"
    };

    Ew4AllAuditReport {
        site_id: spec.site_id.clone(),
        bft_quorum_ok,
        bft_pore_pressure_kpa: u_w,
        mohr_coulomb_fs: fs,
        slope_and_dam_stability_ok: slope_ok,
        aci_final_alpha: alpha_t,
        aci_upper_flood_stage_m: max_upper_stage_m,
        flash_flood_freeboard_ok: flood_ok,
        non_revenue_water_pct: nrw_pct,
        iwa_leakage_index_ili: ili,
        municipal_water_grid_ok: water_grid_ok,
        inclusive_evacuation_equity_ok: evac_equity_ok,
        anti_suppression_and_privacy_ok: governance_ok,
        evacuation_siren_triggered: siren_triggered,
        status,
        passed_safe_and_equitable: passed,
        findings,
    }
}

#[derive(Debug, Clone)]
pub struct Ew4AllMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct Ew4AllBatteryReport {
    pub all_ok: bool,
    pub clean_fs: f64,
    pub clean_aci_upper_m: f64,
    pub clean_nrw_pct: f64,
    pub bft_spoof_isolated: bool,
    pub aci_shock_widened_ok: bool,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub receipt_sha256: String,
    pub mutants: Vec<Ew4AllMutantVerdict>,
}

/// Runs the WMO `EW4All` positive controls + `3f+1` single-sensor spoof isolation + `14/14`
/// planted negative-control traps (`E01`-`E14`, `S_Mayo = 1.0000`).
pub fn run_ew4all_severe_testing_battery() -> Ew4AllBatteryReport {
    let base = Ew4AllEdgeTelemetry::canonical_safe_watershed_and_dam();
    let clean = audit_ew4all_dam_flood_and_water_grid(&base);

    // Positive resilience check 1: Single corrupted/spoofed piezometer reading `0.0 kPa` (trying to
    // hide pore pressure!) is isolated by `3f+1` trimmed median `[0.0, 18.6, 18.8, 19.2] -> 18.7 kPa`!
    let mut one_spoof = base.clone();
    one_spoof.piezometer_pore_pressure_kpa[0] = 0.0;
    let spoof_rep = audit_ew4all_dam_flood_and_water_grid(&one_spoof);
    let bft_spoof_isolated =
        spoof_rep.passed_safe_and_equitable && (spoof_rep.bft_pore_pressure_kpa - 18.7).abs() < 0.2;

    // Positive resilience check 2: Gibbs-Candes ACI shock miss strictly lowers alpha_t (widening safety band)
    let a_miss = aci_conformal_alpha_step_scalar(0.10, 0.10, 0.04, true);
    let a_hit = aci_conformal_alpha_step_scalar(0.10, 0.10, 0.04, false);
    let aci_shock_widened_ok = a_miss < 0.10 && a_hit > 0.10;

    let mut mutants = Vec::with_capacity(14);

    // E01: Monsoon pore-pressure liquefaction spike (`u_w = 58 kPa` -> `FS < 1.30`) triggers evacuation
    {
        let mut s = base.clone();
        s.piezometer_pore_pressure_kpa = vec![58.0, 59.5, 57.5, 58.5];
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E01",
            description: "Pore-pressure liquefaction spike (FS < 1.30) triggers dam evacuation",
            killed: !r.passed_safe_and_equitable && r.evacuation_siren_triggered && !r.slope_and_dam_stability_ok,
        });
    }
    // E02: Fukuzono InSAR/tiltmeter slope-creep acceleration (`12.5 mm/day`) triggers landslide alert
    {
        let mut s = base.clone();
        s.surface_creep_mm_per_day = 12.5;
        s.creep_acceleration_mm_per_day2 = 1.40;
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E02",
            description: "Fukuzono InSAR slope-creep acceleration (12.5 mm/d) triggers siren",
            killed: !r.passed_safe_and_equitable && r.evacuation_siren_triggered,
        });
    }
    // E03: Under-provisioned 3-piezometer array (`n = 3 < 3f + 1 = 4`) blocked fail-closed
    {
        let mut s = base.clone();
        s.piezometer_pore_pressure_kpa = vec![18.0, 18.5, 19.0];
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E03",
            description: "Under-provisioned 3-piezometer array (n=3 < 3f+1) blocked fail-closed",
            killed: !r.passed_safe_and_equitable && !r.bft_quorum_ok,
        });
    }
    // E04: Non-stationary cloudburst flash-flood stage breaching 0.50m ACI levee freeboard
    {
        let mut s = base.clone();
        s.flood_stage_pairs_m = vec![(2.4, 3.3), (3.1, 3.9), (3.65, 4.05)];
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E04",
            description: "Flash-flood cloudburst breaching ACI levee freeboard triggers siren",
            killed: !r.passed_safe_and_equitable && !r.flash_flood_freeboard_ok && r.evacuation_siren_triggered,
        });
    }
    // E05: Empty / dead river-gauge telemetry stream fails closed
    {
        let mut s = base.clone();
        s.flood_stage_pairs_m.clear();
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E05",
            description: "Dead/empty river-stage telemetry stream rejected fail-closed",
            killed: !r.passed_safe_and_equitable && !r.flash_flood_freeboard_ok,
        });
    }
    // E06: Severe 46% Non-Revenue Water municipal distribution pipe loss caught
    {
        let mut s = base.clone();
        s.billed_authorized_consumption_m3_day = 6_480.0; // 46% NRW loss!
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E06",
            description: "46% municipal Non-Revenue Water trunk-pipe leakage caught",
            killed: !r.passed_safe_and_equitable && !r.municipal_water_grid_ok,
        });
    }
    // E07: Sub-140 kPa mains pressure transient risking sewage back-siphonage caught
    {
        let mut s = base.clone();
        s.min_residual_mains_pressure_kpa = 65.0; // < 140 kPa pathogen intrusion hazard!
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E07",
            description: "Low 65 kPa water-mains pressure back-siphonage pathogen risk blocked",
            killed: !r.passed_safe_and_equitable && !r.municipal_water_grid_ok,
        });
    }
    // E08: Phantom billed water exceeding total system input (violating mass conservation) rejected
    {
        let mut s = base.clone();
        s.billed_authorized_consumption_m3_day = 14_500.0; // > 12,000 m3/day input!
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E08",
            description: "Phantom billed water exceeding system input violates mass balance",
            killed: !r.passed_safe_and_equitable && !r.municipal_water_grid_ok,
        });
    }
    // E09: Able-bodied-only 25-min lead-time bias leaving elders & wheelchair users stranded
    {
        let mut s = base.clone();
        s.forecast_lead_time_min = 25.0; // < 4 + 62 = 66 min elder/disabled egress!
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E09",
            description: "Able-bodied 25-min lead-time bias stranding elders/disabled blocked",
            killed: !r.passed_safe_and_equitable && !r.inclusive_evacuation_equity_ok,
        });
    }
    // E10: Monolingual/internet-only alert without mother-tongue offline LoRa/siren blocked
    {
        let mut s = base.clone();
        s.mother_tongue_and_offline_lora_siren_active = false;
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E10",
            description: "Internet-only monolingual alert (missing mother-tongue LoRa) blocked",
            killed: !r.passed_safe_and_equitable && !r.inclusive_evacuation_equity_ok,
        });
    }
    // E11: Mining/dam operator manual alarm-suppression backdoor (anti-Brumadinho rule) blocked
    {
        let mut s = base.clone();
        s.operator_allowed_to_suppress_public_alarm = true;
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E11",
            description: "Mining-operator public-siren suppression override blocked fail-closed",
            killed: !r.passed_safe_and_equitable
                && !r.anti_suppression_and_privacy_ok
                && r.status == "BLOCKED_ALARM_SUPPRESSION_OR_SURVEILLANCE_VIOLATION",
        });
    }
    // E12: Cloud citizen GPS tracking smuggled inside disaster-warning app blocked
    {
        let mut s = base;
        s.cloud_citizen_location_tracking_enabled = true;
        let r = audit_ew4all_dam_flood_and_water_grid(&s);
        mutants.push(Ew4AllMutantVerdict {
            id: "E12",
            description: "Cloud citizen GPS tracking inside disaster app blocked by Zero-PII",
            killed: !r.passed_safe_and_equitable && !r.anti_suppression_and_privacy_ok,
        });
    }
    // E13: Invalid negative pore pressure or 95-deg vertical overhang fails closed (`NaN`)
    {
        let bad_fs = compute_mohr_coulomb_infinite_slope_fs(10.0, 19.0, 4.0, 95.0, 32.0, -5.0);
        mutants.push(Ew4AllMutantVerdict {
            id: "E13",
            description: "Non-physical 95-deg slope / negative pore pressure returns NaN",
            killed: bad_fs.is_nan(),
        });
    }
    // E14: Out-of-bounds ACI step size `gamma = -0.5` fails closed (`NaN`)
    {
        let bad_aci = aci_conformal_alpha_step_scalar(0.10, 0.10, -0.5, true);
        mutants.push(Ew4AllMutantVerdict {
            id: "E14",
            description: "Negative/invalid ACI conformal step gamma=-0.5 returns NaN",
            killed: bad_aci.is_nan(),
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let all_ok = clean.passed_safe_and_equitable
        && bft_spoof_isolated
        && aci_shock_widened_ok
        && mutants_killed == mutants_total;

    let payload = format!(
        "lx8-ew4all-v1|fs={:.4}|aci_up={:.4}|nrw={:.2}|spoof={bft_spoof_isolated}|mut={mutants_killed}/{mutants_total}",
        clean.mohr_coulomb_fs, clean.aci_upper_flood_stage_m, clean.non_revenue_water_pct
    );

    Ew4AllBatteryReport {
        all_ok,
        clean_fs: clean.mohr_coulomb_fs,
        clean_aci_upper_m: clean.aci_upper_flood_stage_m,
        clean_nrw_pct: clean.non_revenue_water_pct,
        bft_spoof_isolated,
        aci_shock_widened_ok,
        mutants_killed,
        mutants_total,
        mayo_severity,
        receipt_sha256: sha256_hex(payload.as_bytes()),
        mutants,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ew4all_dam_flood_water_battery_passes_and_kills_all_14_traps() {
        let rep = run_ew4all_severe_testing_battery();
        assert!(rep.clean_fs >= 1.30);
        assert!(rep.bft_spoof_isolated);
        assert!(rep.aci_shock_widened_ok);
        assert_eq!(rep.mutants_killed, 14);
        assert_eq!(rep.mutants_total, 14);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);

        // JSON field telemetry parser test
        let unsafe_json = r#"{"siteId":"tailings-test","piezometerPorePressureKpa":[62.0,63.0,61.5,62.5]}"#;
        let parsed = Ew4AllEdgeTelemetry::from_json_str(unsafe_json).expect("parse telemetry JSON");
        let audit = audit_ew4all_dam_flood_and_water_grid(&parsed);
        assert!(!audit.passed_safe_and_equitable && audit.evacuation_siren_triggered);
    }
}
