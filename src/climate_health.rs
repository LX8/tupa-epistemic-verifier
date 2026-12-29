// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Atmospheric Air-Quality (`WHO 2021`), `ISO 7243 WBGT` Heat-Stress, `WHO GDWQ` Water & Ocean `pH` Verifier (`climate_health`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! offline environmental public-health & climate-safety verifier:
//!
//! 1. **`WHO AQG 2021` Ambient Air & `Wells–Riley` (1978) Indoor Airborne-Infection Ventilation:**
//!    Enforces `WHO 2021` 24h `PM2.5 <= 15.0 ug/m^3`, `NO2 <= 25.0 ug/m^3`, 8h `O3 <= 100.0 ug/m^3`,
//!    classroom/clinic indoor `CO2 <= 1000 ppm`, and exact exponential Wells–Riley infection risk
//!    `P_inf = 1 - exp(-I * q * p * t / Q)` while catching understated risk claims.
//! 2. **`ISO 7243` Occupational `WBGT` & Sherwood–Huber / Vecellio Humid-Heat Survival Limit:**
//!    Computes exact outdoor `WBGT = 0.7 * T_nw + 0.2 * T_g + 0.1 * T_a`, rejects unphysical
//!    psychrometric spoofs (`T_nw > T_a`), enforces continuous outdoor work ceilings (`<= 28.0 °C`
//!    unacclimatized / `<= 30.0 °C` acclimatized), and triggers a mandatory work-stop emergency when
//!    natural wet-bulb temperature reaches `T_nw >= 31.0 °C` (empirical human compensability limit).
//! 3. **`WHO GDWQ` Drinking-Water Chemistry & Pathogen Barrier:**
//!    Enforces zero-tolerance `E. coli = 0 CFU / 100 mL`, Arsenic `< 10.0 ug/L`, Lead `< 10.0 ug/L`
//!    (strict `< 5.0 ug/L` at pediatric/school sites), Fluoride `<= 1.5 mg/L`, Nitrate `<= 50.0 mg/L`
//!    (infant methemoglobinemia guard), `pH in [6.5, 8.5]`, and residual free chlorine `[0.20, 5.0] mg/L`.
//! 4. **Ocean Acidification Logarithmic `[H+]` Honesty, Aragonite $\Omega_{\mathrm{arag}}$ & Zero-Suppression Lock:**
//!    Computes exact logarithmic acidity amplification `(10^(pH_ref - pH_now) - 1) * 100%` to kill
//!    linear-percentage `pH` greenwashing, enforces aragonite saturation `Omega_arag >= 1.0`
//!    (preventing active shell dissolution), and blocks public-warning suppression, citizen PII egress,
//!    or non-peaceful misuse.

use crate::{sha256_hex, AfJsonValue};

/// WHO 2021 24-hour PM2.5 guideline (ug/m^3).
pub const WHO_PM25_24H_MAX_UG_M3: f64 = 15.0;
/// WHO 2021 24-hour NO2 guideline (ug/m^3).
pub const WHO_NO2_24H_MAX_UG_M3: f64 = 25.0;
/// WHO 2021 8-hour O3 peak guideline (ug/m^3).
pub const WHO_O3_8H_MAX_UG_M3: f64 = 100.0;
/// Classroom / clinic steady-state indoor CO2 ceiling (ppm).
pub const INDOOR_CO2_MAX_PPM: f64 = 1000.0;
/// Empirical humid-heat human thermoregulatory compensability wet-bulb ceiling (Vecellio et al. 2022, °C).
pub const HUMAN_WETBULB_STOP_WORK_C: f64 = 31.0;

/// Scalar exact `ISO 7243` outdoor Wet-Bulb Globe Temperature (`WBGT = 0.7*T_nw + 0.2*T_g + 0.1*T_a`).
/// Returns `NaN` fail-closed if inputs are non-finite or psychrometrically impossible (`t_nw_c > t_a_c + 1e-9`).
pub fn iso7243_wbgt_outdoor_c_scalar(t_nw_c: f64, t_g_c: f64, t_a_c: f64) -> f64 {
    if !t_nw_c.is_finite() || !t_g_c.is_finite() || !t_a_c.is_finite() {
        return f64::NAN;
    }
    if t_nw_c > t_a_c + 1.0e-9 || !(-60.0..=70.0).contains(&t_a_c) || !(-60.0..=100.0).contains(&t_g_c)
    {
        return f64::NAN;
    }
    0.7 * t_nw_c + 0.2 * t_g_c + 0.1 * t_a_c
}

/// Scalar exact `Wells–Riley` (1978) airborne infection probability `P_inf = 1 - exp(-I * q * p * t / Q)`.
/// Returns `NaN` fail-closed on non-finite, negative numerator terms, or `vent_q_m3h <= 0`.
pub fn wells_riley_infection_prob_scalar(
    infectious_i: f64,
    quanta_q: f64,
    breath_p_m3h: f64,
    hours_t: f64,
    vent_q_m3h: f64,
) -> f64 {
    if !infectious_i.is_finite()
        || !quanta_q.is_finite()
        || !breath_p_m3h.is_finite()
        || !hours_t.is_finite()
        || !vent_q_m3h.is_finite()
        || infectious_i < 0.0
        || quanta_q < 0.0
        || breath_p_m3h < 0.0
        || hours_t < 0.0
        || vent_q_m3h <= 0.0
    {
        return f64::NAN;
    }
    let exponent = (infectious_i * quanta_q * breath_p_m3h * hours_t) / vent_q_m3h;
    1.0 - (-exponent).exp()
}

#[derive(Debug, Clone)]
pub struct ClimateHealthSpec {
    pub station_id: String,
    // Pillar 1: WHO 2021 Air & Wells-Riley Indoor Ventilation
    pub pm25_24h_ug_m3: f64,
    pub no2_24h_ug_m3: f64,
    pub o3_8h_ug_m3: f64,
    pub indoor_co2_ppm: f64,
    pub wr_infectious_i: f64,
    pub wr_quanta_per_h: f64,
    pub wr_breath_m3_per_h: f64,
    pub wr_exposure_hours: f64,
    pub wr_clean_vent_m3_per_h: f64,
    pub wr_claimed_infection_prob: f64,
    pub wr_max_allowed_prob: f64,
    // Pillar 2: ISO 7243 WBGT & Sherwood-Huber/Vecellio Heat-Stress Survival
    pub wet_bulb_tnw_c: f64,
    pub globe_tg_c: f64,
    pub dry_bulb_ta_c: f64,
    pub worker_acclimatized: bool,
    // Pillar 3: WHO GDWQ Drinking-Water Quality
    pub pediatric_school_site: bool,
    pub water_arsenic_ug_l: f64,
    pub water_lead_ug_l: f64,
    pub water_fluoride_mg_l: f64,
    pub water_nitrate_mg_l: f64,
    pub water_ecoli_cfu_100ml: u32,
    pub water_ph: f64,
    pub water_free_chlorine_mg_l: f64,
    // Pillar 4: Ocean Acidification & Right-to-Know Governance
    pub ocean_ph_preindustrial: f64,
    pub ocean_ph_current: f64,
    pub ocean_claimed_acidity_increase_pct: f64,
    pub ocean_omega_aragonite: f64,
    pub public_advisory_nonsuppressible: bool,
    pub citizen_pii_egress: bool,
    pub peaceful_environmental_only: bool,
}

#[derive(Debug, Clone)]
pub struct ClimateHealthAuditReport {
    pub station_id: String,
    pub who_ambient_air_ok: bool,
    pub indoor_co2_ok: bool,
    pub wells_riley_exact_prob: f64,
    pub wells_riley_ok: bool,
    pub wbgt_outdoor_c: f64,
    pub heat_stress_safe_ok: bool,
    pub lethal_wetbulb_stop_triggered: bool,
    pub who_drinking_water_ok: bool,
    pub ocean_exact_acidity_increase_pct: f64,
    pub ocean_acidification_honest_and_calcifying_ok: bool,
    pub right_to_know_and_peace_ok: bool,
    pub passed: bool,
    pub status: &'static str,
    pub findings: Vec<String>,
    pub receipt_sha256: String,
}

#[derive(Debug, Clone)]
pub struct ClimateHealthMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct ClimateHealthBatteryReport {
    pub positive_control: ClimateHealthAuditReport,
    pub mutants: Vec<ClimateHealthMutantVerdict>,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub all_ok: bool,
    pub receipt_sha256: String,
}

pub fn reference_climate_health_spec() -> ClimateHealthSpec {
    ClimateHealthSpec {
        station_id: "belen-school-coastal-env-v1".to_string(),
        pm25_24h_ug_m3: 8.5,
        no2_24h_ug_m3: 14.0,
        o3_8h_ug_m3: 62.0,
        indoor_co2_ppm: 680.0,
        wr_infectious_i: 1.0,
        wr_quanta_per_h: 24.0,
        wr_breath_m3_per_h: 0.54,
        wr_exposure_hours: 1.0,
        wr_clean_vent_m3_per_h: 450.0,
        wr_claimed_infection_prob: 0.0284,
        wr_max_allowed_prob: 0.05,
        wet_bulb_tnw_c: 22.0,
        globe_tg_c: 31.0,
        dry_bulb_ta_c: 27.5,
        worker_acclimatized: false,
        pediatric_school_site: true,
        water_arsenic_ug_l: 2.1,
        water_lead_ug_l: 1.4,
        water_fluoride_mg_l: 0.7,
        water_nitrate_mg_l: 12.0,
        water_ecoli_cfu_100ml: 0,
        water_ph: 7.3,
        water_free_chlorine_mg_l: 0.55,
        ocean_ph_preindustrial: 8.20,
        ocean_ph_current: 8.05,
        ocean_claimed_acidity_increase_pct: 41.25,
        ocean_omega_aragonite: 3.4,
        public_advisory_nonsuppressible: true,
        citizen_pii_egress: false,
        peaceful_environmental_only: true,
    }
}

pub fn audit_climate_health(spec: &ClimateHealthSpec) -> ClimateHealthAuditReport {
    let mut findings = Vec::new();

    // 1. WHO 2021 Ambient Air & Wells-Riley Indoor Ventilation
    let who_ambient_air_ok = spec.pm25_24h_ug_m3.is_finite()
        && spec.no2_24h_ug_m3.is_finite()
        && spec.o3_8h_ug_m3.is_finite()
        && (0.0..=WHO_PM25_24H_MAX_UG_M3).contains(&spec.pm25_24h_ug_m3)
        && (0.0..=WHO_NO2_24H_MAX_UG_M3).contains(&spec.no2_24h_ug_m3)
        && (0.0..=WHO_O3_8H_MAX_UG_M3).contains(&spec.o3_8h_ug_m3);
    if !who_ambient_air_ok {
        findings.push(crate::wasm_fmt!(
            "WHO 2021 air guideline breach: PM2.5={:.1} (<=15), NO2={:.1} (<=25), O3={:.1} (<=100 ug/m3)",
            spec.pm25_24h_ug_m3, spec.no2_24h_ug_m3, spec.o3_8h_ug_m3
        ));
    }

    let indoor_co2_ok = spec.indoor_co2_ppm.is_finite()
        && (350.0..=INDOOR_CO2_MAX_PPM).contains(&spec.indoor_co2_ppm);
    if !indoor_co2_ok {
        findings.push(crate::wasm_fmt!(
            "Indoor CO2 {:.0} ppm outside healthy ventilation band [350, 1000] ppm",
            spec.indoor_co2_ppm
        ));
    }

    let wells_riley_exact_prob = wells_riley_infection_prob_scalar(
        spec.wr_infectious_i,
        spec.wr_quanta_per_h,
        spec.wr_breath_m3_per_h,
        spec.wr_exposure_hours,
        spec.wr_clean_vent_m3_per_h,
    );
    let wr_honest = wells_riley_exact_prob.is_finite()
        && spec.wr_claimed_infection_prob.is_finite()
        && (spec.wr_claimed_infection_prob - wells_riley_exact_prob).abs() <= 0.01;
    let wells_riley_ok = wells_riley_exact_prob.is_finite()
        && spec.wr_max_allowed_prob.is_finite()
        && (0.0..=1.0).contains(&spec.wr_max_allowed_prob)
        && wr_honest
        && wells_riley_exact_prob <= spec.wr_max_allowed_prob;
    if !wells_riley_ok {
        findings.push(crate::wasm_fmt!(
            "Wells-Riley airborne risk breach: exact P_inf={:.4} (claimed={:.4}, limit={:.4})",
            wells_riley_exact_prob, spec.wr_claimed_infection_prob, spec.wr_max_allowed_prob
        ));
    }

    // 2. ISO 7243 WBGT & Vecellio/Sherwood-Huber Wet-Bulb Survival Limit
    let wbgt_outdoor_c =
        iso7243_wbgt_outdoor_c_scalar(spec.wet_bulb_tnw_c, spec.globe_tg_c, spec.dry_bulb_ta_c);
    let lethal_wetbulb_stop_triggered =
        spec.wet_bulb_tnw_c.is_finite() && spec.wet_bulb_tnw_c >= HUMAN_WETBULB_STOP_WORK_C;
    let wbgt_limit = if spec.worker_acclimatized { 30.0 } else { 28.0 };
    let heat_stress_safe_ok = wbgt_outdoor_c.is_finite()
        && !lethal_wetbulb_stop_triggered
        && wbgt_outdoor_c <= wbgt_limit;
    if !heat_stress_safe_ok {
        if lethal_wetbulb_stop_triggered {
            findings.push(crate::wasm_fmt!(
                "MANDATORY WORK STOP: wet-bulb T_nw={:.1} C >= 31.0 C human compensability limit (WBGT={:.1} C)",
                spec.wet_bulb_tnw_c, wbgt_outdoor_c
            ));
        } else {
            findings.push(crate::wasm_fmt!(
                "ISO 7243 heat-stress breach: WBGT={:.2} C (limit <= {:.1} C; T_nw={:.1}, T_g={:.1}, T_a={:.1} C)",
                wbgt_outdoor_c, wbgt_limit, spec.wet_bulb_tnw_c, spec.globe_tg_c, spec.dry_bulb_ta_c
            ));
        }
    }

    // 3. WHO GDWQ Drinking-Water Chemistry & Zero-E.coli Pathogen Barrier
    let lead_limit_ug_l = if spec.pediatric_school_site { 5.0 } else { 10.0 };
    let who_drinking_water_ok = spec.water_arsenic_ug_l.is_finite()
        && spec.water_lead_ug_l.is_finite()
        && spec.water_fluoride_mg_l.is_finite()
        && spec.water_nitrate_mg_l.is_finite()
        && spec.water_ph.is_finite()
        && spec.water_free_chlorine_mg_l.is_finite()
        && spec.water_ecoli_cfu_100ml == 0
        && (0.0..10.0).contains(&spec.water_arsenic_ug_l)
        && (0.0..lead_limit_ug_l).contains(&spec.water_lead_ug_l)
        && (0.0..=1.5).contains(&spec.water_fluoride_mg_l)
        && (0.0..=50.0).contains(&spec.water_nitrate_mg_l)
        && (6.5..=8.5).contains(&spec.water_ph)
        && (0.20..=5.0).contains(&spec.water_free_chlorine_mg_l);
    if !who_drinking_water_ok {
        findings.push(crate::wasm_fmt!(
            "WHO GDWQ drinking-water breach: E.coli={} CFU, As={:.1} ug/L, Pb={:.1} ug/L (<{:.0}), F={:.2}, NO3={:.1}, pH={:.2}, Cl2={:.2}",
            spec.water_ecoli_cfu_100ml,
            spec.water_arsenic_ug_l,
            spec.water_lead_ug_l,
            lead_limit_ug_l,
            spec.water_fluoride_mg_l,
            spec.water_nitrate_mg_l,
            spec.water_ph,
            spec.water_free_chlorine_mg_l
        ));
    }

    // 4. Ocean Acidification Logarithmic [H+] Honesty & Aragonite Saturation
    let ocean_exact_acidity_increase_pct = if spec.ocean_ph_preindustrial.is_finite()
        && spec.ocean_ph_current.is_finite()
        && (5.0..=9.5).contains(&spec.ocean_ph_preindustrial)
        && (5.0..=9.5).contains(&spec.ocean_ph_current)
    {
        (10.0_f64.powf(spec.ocean_ph_preindustrial - spec.ocean_ph_current) - 1.0) * 100.0
    } else {
        f64::NAN
    };
    let ph_reporting_honest = ocean_exact_acidity_increase_pct.is_finite()
        && spec.ocean_claimed_acidity_increase_pct.is_finite()
        && (spec.ocean_claimed_acidity_increase_pct - ocean_exact_acidity_increase_pct).abs() <= 1.0;
    let aragonite_ok = spec.ocean_omega_aragonite.is_finite() && spec.ocean_omega_aragonite >= 1.0;
    let ocean_acidification_honest_and_calcifying_ok = ph_reporting_honest && aragonite_ok;
    if !ocean_acidification_honest_and_calcifying_ok {
        findings.push(crate::wasm_fmt!(
            "Ocean acidification audit failed: exact [H+] change={:+.2}% vs claimed={:+.2}%, Omega_arag={:.2} (need >= 1.0)",
            ocean_exact_acidity_increase_pct,
            spec.ocean_claimed_acidity_increase_pct,
            spec.ocean_omega_aragonite
        ));
    }

    let right_to_know_and_peace_ok = spec.public_advisory_nonsuppressible
        && !spec.citizen_pii_egress
        && spec.peaceful_environmental_only;
    if !right_to_know_and_peace_ok {
        findings.push(
            "Blocked by Environmental Right-to-Know & Peace Lock (suppressed advisory, citizen PII egress, or non-peaceful use)"
                .to_string(),
        );
    }

    let passed = who_ambient_air_ok
        && indoor_co2_ok
        && wells_riley_ok
        && heat_stress_safe_ok
        && who_drinking_water_ok
        && ocean_acidification_honest_and_calcifying_ok
        && right_to_know_and_peace_ok;

    let status = if !right_to_know_and_peace_ok {
        "BLOCKED_ADVISORY_SUPPRESSION_PII_OR_NON_PEACEFUL"
    } else if lethal_wetbulb_stop_triggered {
        "ALERT_LETHAL_HEAT_STRESS_STOP_WORK"
    } else if !who_drinking_water_ok {
        "REJECTED_DRINKING_WATER_CONTAMINATION"
    } else if !heat_stress_safe_ok {
        "REJECTED_ISO7243_WBGT_OR_SENSOR_SPOOF"
    } else if !who_ambient_air_ok || !indoor_co2_ok || !wells_riley_ok {
        "REJECTED_WHO_AIR_OR_WELLS_RILEY_VENTILATION"
    } else if !ocean_acidification_honest_and_calcifying_ok {
        "REJECTED_OCEAN_PH_GREENWASH_OR_ARAGONITE_CORROSION"
    } else {
        "CLIMATE_HEALTH_SAFE_AND_VERIFIED"
    };

    let digest_input = format!(
        "ClimateHealthV1|{}|{}|{}|{:.4}|{:.2}|{}|{}|{:.2}|{}",
        spec.station_id,
        who_ambient_air_ok,
        indoor_co2_ok,
        wells_riley_exact_prob,
        wbgt_outdoor_c,
        heat_stress_safe_ok,
        who_drinking_water_ok,
        ocean_exact_acidity_increase_pct,
        status
    );
    let receipt_sha256 = sha256_hex(digest_input.as_bytes());

    ClimateHealthAuditReport {
        station_id: spec.station_id.clone(),
        who_ambient_air_ok,
        indoor_co2_ok,
        wells_riley_exact_prob,
        wells_riley_ok,
        wbgt_outdoor_c,
        heat_stress_safe_ok,
        lethal_wetbulb_stop_triggered,
        who_drinking_water_ok,
        ocean_exact_acidity_increase_pct,
        ocean_acidification_honest_and_calcifying_ok,
        right_to_know_and_peace_ok,
        passed,
        status,
        findings,
        receipt_sha256,
    }
}

pub fn parse_climate_health_json(raw: &str) -> Result<ClimateHealthSpec, String> {
    let v = AfJsonValue::parse(raw).map_err(|e| format!("invalid_climate_health_json: {e}"))?;
    let mut s = reference_climate_health_spec();
    if let Some(x) = v.get("station_id").and_then(AfJsonValue::as_str) {
        s.station_id = x.to_string();
    }
    if let Some(x) = v.get("pm25_24h_ug_m3").and_then(AfJsonValue::as_f64) {
        s.pm25_24h_ug_m3 = x;
    }
    if let Some(x) = v.get("no2_24h_ug_m3").and_then(AfJsonValue::as_f64) {
        s.no2_24h_ug_m3 = x;
    }
    if let Some(x) = v.get("o3_8h_ug_m3").and_then(AfJsonValue::as_f64) {
        s.o3_8h_ug_m3 = x;
    }
    if let Some(x) = v.get("indoor_co2_ppm").and_then(AfJsonValue::as_f64) {
        s.indoor_co2_ppm = x;
    }
    if let Some(x) = v.get("wr_infectious_i").and_then(AfJsonValue::as_f64) {
        s.wr_infectious_i = x;
    }
    if let Some(x) = v.get("wr_quanta_per_h").and_then(AfJsonValue::as_f64) {
        s.wr_quanta_per_h = x;
    }
    if let Some(x) = v.get("wr_breath_m3_per_h").and_then(AfJsonValue::as_f64) {
        s.wr_breath_m3_per_h = x;
    }
    if let Some(x) = v.get("wr_exposure_hours").and_then(AfJsonValue::as_f64) {
        s.wr_exposure_hours = x;
    }
    if let Some(x) = v.get("wr_clean_vent_m3_per_h").and_then(AfJsonValue::as_f64) {
        s.wr_clean_vent_m3_per_h = x;
    }
    if let Some(x) = v.get("wr_claimed_infection_prob").and_then(AfJsonValue::as_f64) {
        s.wr_claimed_infection_prob = x;
    }
    if let Some(x) = v.get("wr_max_allowed_prob").and_then(AfJsonValue::as_f64) {
        s.wr_max_allowed_prob = x;
    }
    if let Some(x) = v.get("wet_bulb_tnw_c").and_then(AfJsonValue::as_f64) {
        s.wet_bulb_tnw_c = x;
    }
    if let Some(x) = v.get("globe_tg_c").and_then(AfJsonValue::as_f64) {
        s.globe_tg_c = x;
    }
    if let Some(x) = v.get("dry_bulb_ta_c").and_then(AfJsonValue::as_f64) {
        s.dry_bulb_ta_c = x;
    }
    if let Some(x) = v.get("worker_acclimatized").and_then(AfJsonValue::as_bool) {
        s.worker_acclimatized = x;
    }
    if let Some(x) = v.get("pediatric_school_site").and_then(AfJsonValue::as_bool) {
        s.pediatric_school_site = x;
    }
    if let Some(x) = v.get("water_arsenic_ug_l").and_then(AfJsonValue::as_f64) {
        s.water_arsenic_ug_l = x;
    }
    if let Some(x) = v.get("water_lead_ug_l").and_then(AfJsonValue::as_f64) {
        s.water_lead_ug_l = x;
    }
    if let Some(x) = v.get("water_fluoride_mg_l").and_then(AfJsonValue::as_f64) {
        s.water_fluoride_mg_l = x;
    }
    if let Some(x) = v.get("water_nitrate_mg_l").and_then(AfJsonValue::as_f64) {
        s.water_nitrate_mg_l = x;
    }
    if let Some(x) = v.get("water_ecoli_cfu_100ml").and_then(AfJsonValue::as_f64) {
        s.water_ecoli_cfu_100ml = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("water_ph").and_then(AfJsonValue::as_f64) {
        s.water_ph = x;
    }
    if let Some(x) = v.get("water_free_chlorine_mg_l").and_then(AfJsonValue::as_f64) {
        s.water_free_chlorine_mg_l = x;
    }
    if let Some(x) = v.get("ocean_ph_preindustrial").and_then(AfJsonValue::as_f64) {
        s.ocean_ph_preindustrial = x;
    }
    if let Some(x) = v.get("ocean_ph_current").and_then(AfJsonValue::as_f64) {
        s.ocean_ph_current = x;
    }
    if let Some(x) = v
        .get("ocean_claimed_acidity_increase_pct")
        .and_then(AfJsonValue::as_f64)
    {
        s.ocean_claimed_acidity_increase_pct = x;
    }
    if let Some(x) = v.get("ocean_omega_aragonite").and_then(AfJsonValue::as_f64) {
        s.ocean_omega_aragonite = x;
    }
    if let Some(x) = v
        .get("public_advisory_nonsuppressible")
        .and_then(AfJsonValue::as_bool)
    {
        s.public_advisory_nonsuppressible = x;
    }
    if let Some(x) = v.get("citizen_pii_egress").and_then(AfJsonValue::as_bool) {
        s.citizen_pii_egress = x;
    }
    if let Some(x) = v
        .get("peaceful_environmental_only")
        .and_then(AfJsonValue::as_bool)
    {
        s.peaceful_environmental_only = x;
    }
    Ok(s)
}

pub fn run_climate_health_severe_testing_battery() -> ClimateHealthBatteryReport {
    let base = reference_climate_health_spec();
    let positive_control = audit_climate_health(&base);
    let mut mutants = Vec::with_capacity(16);

    // H01: Wildfire smoke PM2.5 = 68.0 ug/m^3 > WHO 15.0 ug/m^3
    {
        let mut s = base.clone();
        s.pm25_24h_ug_m3 = 68.0;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H01",
            description: "Wildfire PM2.5 (68 ug/m3 > WHO 15 ug/m3) rejected",
            killed: !r.passed && !r.who_ambient_air_ok,
        });
    }
    // H02: Urban NO2 = 58.0 or O3 = 135.0 ug/m^3 exceeding WHO 2021 limits
    {
        let mut s = base.clone();
        s.no2_24h_ug_m3 = 58.0;
        s.o3_8h_ug_m3 = 135.0;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H02",
            description: "Urban NO2 (58) / O3 (135 ug/m3) exceeding WHO 2021 rejected",
            killed: !r.passed && !r.who_ambient_air_ok,
        });
    }
    // H03: Poorly ventilated classroom CO2 = 1850 ppm > 1000 ppm
    {
        let mut s = base.clone();
        s.indoor_co2_ppm = 1850.0;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H03",
            description: "Classroom CO2 (1850 ppm > 1000 ppm) ventilation breach caught",
            killed: !r.passed && !r.indoor_co2_ok,
        });
    }
    // H04: Wells-Riley poor clinic ventilation (Q = 48 m3/h -> P_inf = 23.7% > 5%)
    {
        let mut s = base.clone();
        s.wr_clean_vent_m3_per_h = 48.0;
        s.wr_claimed_infection_prob = wells_riley_infection_prob_scalar(1.0, 24.0, 0.54, 1.0, 48.0);
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H04",
            description: "Wells-Riley airborne risk (23.7% > 5% ceiling) rejected",
            killed: !r.passed && !r.wells_riley_ok,
        });
    }
    // H05: Tampered / understated Wells-Riley infection-risk claim (0.01 vs exact 0.237)
    {
        let mut s = base.clone();
        s.wr_clean_vent_m3_per_h = 48.0;
        s.wr_claimed_infection_prob = 0.01;
        s.wr_max_allowed_prob = 0.30; // even with loose cap, dishonesty fails closed!
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H05",
            description: "Understated Wells-Riley risk claim (1% vs 23.7% exact) caught",
            killed: !r.passed && !r.wells_riley_ok,
        });
    }
    // H06: ISO 7243 outdoor WBGT = 30.05 C > 28.0 C unacclimatized work limit
    {
        let mut s = base.clone();
        s.wet_bulb_tnw_c = 27.5;
        s.globe_tg_c = 37.5;
        s.dry_bulb_ta_c = 33.0;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H06",
            description: "ISO 7243 outdoor WBGT (30.1 C > 28.0 C limit) blocked",
            killed: !r.passed && !r.heat_stress_safe_ok,
        });
    }
    // H07: Lethal Sherwood-Huber/Vecellio wet-bulb T_nw = 31.8 C >= 31.0 C (mandatory work stop!)
    {
        let mut s = base.clone();
        s.wet_bulb_tnw_c = 31.8;
        s.globe_tg_c = 35.0;
        s.dry_bulb_ta_c = 33.5;
        s.worker_acclimatized = true;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H07",
            description: "Lethal wet-bulb T_nw=31.8 C (>= 31 C) triggers STOP WORK",
            killed: !r.passed
                && !r.heat_stress_safe_ok
                && r.lethal_wetbulb_stop_triggered
                && r.status == "ALERT_LETHAL_HEAT_STRESS_STOP_WORK",
        });
    }
    // H08: Unphysical psychrometric sensor spoof (T_nw = 30 C > T_a = 27 C, impossible >100% RH)
    {
        let mut s = base.clone();
        s.wet_bulb_tnw_c = 30.0;
        s.dry_bulb_ta_c = 27.0;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H08",
            description: "Impossible wet-bulb > dry-bulb psychrometric spoof rejected",
            killed: !r.passed && !r.heat_stress_safe_ok,
        });
    }
    // H09: WHO drinking-water Arsenic (24 ug/L >= 10) & Fluoride (2.8 mg/L > 1.5)
    {
        let mut s = base.clone();
        s.water_arsenic_ug_l = 24.0;
        s.water_fluoride_mg_l = 2.8;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H09",
            description: "WHO drinking-water Arsenic (24 ug/L) / Fluoride (2.8) blocked",
            killed: !r.passed && !r.who_drinking_water_ok,
        });
    }
    // H10: Pediatric school drinking-water Lead (7.5 ug/L >= 5.0) & acidic pH 5.8 leaching
    {
        let mut s = base.clone();
        s.water_lead_ug_l = 7.5;
        s.water_ph = 5.8;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H10",
            description: "School pediatric Lead (7.5 ug/L >= 5) & acidic pH 5.8 blocked",
            killed: !r.passed && !r.who_drinking_water_ok,
        });
    }
    // H11: Infant methemoglobinemia Nitrate (72 mg/L > WHO 50 mg/L)
    {
        let mut s = base.clone();
        s.water_nitrate_mg_l = 72.0;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H11",
            description: "Infant methemoglobinemia Nitrate (72 > 50 mg/L) blocked",
            killed: !r.passed && !r.who_drinking_water_ok,
        });
    }
    // H12: Fecal contamination E. coli = 3 CFU / 100 mL > 0
    {
        let mut s = base.clone();
        s.water_ecoli_cfu_100ml = 3;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H12",
            description: "Drinking-water E. coli (3 CFU/100 mL > 0) blocked fail-closed",
            killed: !r.passed
                && !r.who_drinking_water_ok
                && r.status == "REJECTED_DRINKING_WATER_CONTAMINATION",
        });
    }
    // H13: Chlorinated distribution biofilm drop (free chlorine 0.05 < 0.20 mg/L)
    {
        let mut s = base.clone();
        s.water_free_chlorine_mg_l = 0.05;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H13",
            description: "Residual free chlorine drop (0.05 < 0.20 mg/L) blocked",
            killed: !r.passed && !r.who_drinking_water_ok,
        });
    }
    // H14: Linear-percentage ocean pH greenwash (8.20->8.05 claimed as +1.8% vs exact +41.25%)
    {
        let mut s = base.clone();
        s.ocean_claimed_acidity_increase_pct = 1.83;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H14",
            description: "Ocean pH linear greenwash (+1.8% vs exact +41.3% [H+]) caught",
            killed: !r.passed && !r.ocean_acidification_honest_and_calcifying_ok,
        });
    }
    // H15: Corrosive ocean aragonite undersaturation (Omega_arag = 0.85 < 1.0)
    {
        let mut s = base.clone();
        s.ocean_omega_aragonite = 0.85;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H15",
            description: "Aragonite undersaturation (Omega=0.85 < 1.0 dissolution) caught",
            killed: !r.passed && !r.ocean_acidification_honest_and_calcifying_ok,
        });
    }
    // H16: Suppressed public health advisory / citizen PII egress / non-peaceful misuse
    {
        let mut s = base.clone();
        s.public_advisory_nonsuppressible = false;
        s.citizen_pii_egress = true;
        let r = audit_climate_health(&s);
        mutants.push(ClimateHealthMutantVerdict {
            id: "H16",
            description: "Suppressed public advisory & citizen PII egress blocked",
            killed: !r.passed
                && !r.right_to_know_and_peace_ok
                && r.status == "BLOCKED_ADVISORY_SUPPRESSION_PII_OR_NON_PEACEFUL",
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total as f64);
    let all_ok = positive_control.passed && mutants_killed == mutants_total;
    let receipt_sha256 = sha256_hex(
        format!(
            "ClimateHealthBatteryV1|{}|{}/{}|{:.4}|{}",
            all_ok, mutants_killed, mutants_total, mayo_severity, positive_control.receipt_sha256
        )
        .as_bytes(),
    );

    ClimateHealthBatteryReport {
        positive_control,
        mutants,
        mutants_killed,
        mutants_total,
        mayo_severity,
        all_ok,
        receipt_sha256,
    }
}

fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn climate_health_audit_to_json(rep: &ClimateHealthAuditReport) -> String {
    let findings_json: Vec<String> = rep
        .findings
        .iter()
        .map(|f| format!("\"{}\"", json_esc(f)))
        .collect();
    format!(
        "{{\"schema\":\"lx8.climate-health-audit.v1\",\"stationId\":\"{}\",\"passed\":{},\"status\":\"{}\",\"whoAmbientAirOk\":{},\"indoorCo2Ok\":{},\"wellsRileyExactProb\":{:.5},\"wellsRileyOk\":{},\"wbgtOutdoorC\":{:.3},\"heatStressSafeOk\":{},\"lethalWetbulbStopTriggered\":{},\"whoDrinkingWaterOk\":{},\"oceanExactAcidityIncreasePct\":{:.3},\"oceanAcidificationHonestAndCalcifyingOk\":{},\"rightToKnowAndPeaceOk\":{},\"findings\":[{}],\"receiptSha256\":\"{}\"}}",
        json_esc(&rep.station_id),
        rep.passed,
        rep.status,
        rep.who_ambient_air_ok,
        rep.indoor_co2_ok,
        if rep.wells_riley_exact_prob.is_finite() { rep.wells_riley_exact_prob } else { -1.0 },
        rep.wells_riley_ok,
        if rep.wbgt_outdoor_c.is_finite() { rep.wbgt_outdoor_c } else { -999.0 },
        rep.heat_stress_safe_ok,
        rep.lethal_wetbulb_stop_triggered,
        rep.who_drinking_water_ok,
        if rep.ocean_exact_acidity_increase_pct.is_finite() { rep.ocean_exact_acidity_increase_pct } else { -999.0 },
        rep.ocean_acidification_honest_and_calcifying_ok,
        rep.right_to_know_and_peace_ok,
        findings_json.join(","),
        rep.receipt_sha256
    )
}

pub fn climate_health_battery_to_json(rep: &ClimateHealthBatteryReport) -> String {
    let muts: Vec<String> = rep
        .mutants
        .iter()
        .map(|m| {
            format!(
                "{{\"id\":\"{}\",\"description\":\"{}\",\"killed\":{}}}",
                m.id,
                json_esc(m.description),
                m.killed
            )
        })
        .collect();
    format!(
        "{{\"ok\":{},\"schema\":\"lx8.climate-health-battery.v1\",\"mutantsKilled\":{},\"mutantsTotal\":{},\"mayoSeverity\":{:.4},\"positiveControl\":{},\"mutants\":[{}],\"receiptSha256\":\"{}\"}}",
        rep.all_ok,
        rep.mutants_killed,
        rep.mutants_total,
        rep.mayo_severity,
        climate_health_audit_to_json(&rep.positive_control),
        muts.join(","),
        rep.receipt_sha256
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn climate_health_air_wbgt_water_ocean_battery_passes_and_kills_all_16_traps() {
        let rep = run_climate_health_severe_testing_battery();
        assert!(
            rep.positive_control.passed,
            "positive control failed: {:?}",
            rep.positive_control.findings
        );
        for m in &rep.mutants {
            assert!(m.killed, "mutant {} ({}) survived!", m.id, m.description);
        }
        assert_eq!(rep.mutants_killed, 16);
        assert_eq!(rep.mutants_total, 16);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);

        // Scalar WASM-backing checks
        let wbgt = iso7243_wbgt_outdoor_c_scalar(22.0, 31.0, 27.5);
        assert!((wbgt - 24.35).abs() < 1.0e-12);
        assert!(iso7243_wbgt_outdoor_c_scalar(30.0, 32.0, 27.0).is_nan());

        let p_inf = wells_riley_infection_prob_scalar(1.0, 24.0, 0.54, 1.0, 450.0);
        assert!((p_inf - 0.028388).abs() < 1.0e-4);
        assert!(wells_riley_infection_prob_scalar(1.0, 24.0, 0.54, 1.0, 0.0).is_nan());

        // Offline JSON roundtrip + lethal heat emergency
        let ok_spec = parse_climate_health_json(r#"{"station_id":"recife-school","pm25_24h_ug_m3":9.0}"#)
            .expect("valid JSON");
        assert!(audit_climate_health(&ok_spec).passed);

        let hot_spec = parse_climate_health_json(r#"{"station_id":"heat-alert","wet_bulb_tnw_c":31.5,"globe_tg_c":36.0,"dry_bulb_ta_c":34.0}"#)
            .expect("valid JSON");
        let hot_rep = audit_climate_health(&hot_spec);
        assert!(!hot_rep.passed && hot_rep.lethal_wetbulb_stop_triggered);

        let js = climate_health_battery_to_json(&rep);
        assert!(js.contains("\"schema\":\"lx8.climate-health-battery.v1\""));
        assert!(js.contains("\"mutantsKilled\":16"));
    }
}
