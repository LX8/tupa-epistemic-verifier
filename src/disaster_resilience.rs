// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Seismic, Tsunami, Wildfire & Flood-Levee Evacuation Guard (`disaster_resilience`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! offline multi-hazard civil-protection & evacuation verifier:
//!
//! 1. **Seismic Base-Shear Safety Factor (`ASCE 7` / `Eurocode 8`) & Critical-Facility Guard:**
//!    Computes exact equivalent-lateral base shear `V = (PGA * I / R) * W` and structural
//!    `SF = Capacity / V >= 1.30`, enforces hospital/school Risk Category IV importance `I >= 1.50`,
//!    flags extreme soft-story stiffness drops (`< 0.70`), and requires retrofit of unreinforced
//!    masonry (`URM`) structures in seismic zones (`PGA >= 0.15 g`).
//! 2. **Wildfire Byram (1959) Fireline Intensity, `2.5x` Firebreak Clearance & Dual-Exit Egress:**
//!    Computes exact `I = H * w * r` (`kW/m`), blocks direct hand-crew attack above `400 kW/m`,
//!    mandates community evacuation at crown-fire intensity (`>= 4,000 kW/m`), enforces radiant-heat
//!    firebreak width `>= 2.5 * flame_height_m`, and requires `>= 2` independent WUI exit routes.
//! 3. **Coastal Tsunami Inclusive Evacuation, `FEMA P-646` Vertical Refuge & `USACE` Levee Freeboard:**
//!    Computes mobility-debiased evacuation time `d / v_slow` (enforcing elder/child/disabled speed
//!    `<= 0.85 m/s` plus `180 s` boarding reserve before wave arrival), enforces vertical refuge
//!    elevation `>= 1.30 * runup_m + 3.0 m`, and requires river-levee freeboard `>= 0.90 m`.
//! 4. **`3f+1` Byzantine Multi-Station Seismic/Buoy Telemetry, Zero-Suppression & Peaceful Lock:**
//!    Enforces `n >= 3f + 1` (`n >= 4`, `f >= 1`) telemetry quorums, non-suppressible community
//!    sirens, zero resident PII/tracking egress, and strictly peaceful civil-protection governance.

use crate::{sha256_hex, AfJsonValue};

/// Minimum structural seismic base-shear Safety Factor (`Capacity / V_design`).
pub const SEISMIC_MIN_SAFETY_FACTOR: f64 = 1.30;
/// Mandatory `ASCE 7` Risk Category IV importance factor for hospitals, schools, and shelters.
pub const CRITICAL_FACILITY_MIN_IMPORTANCE: f64 = 1.50;
/// Maximum Byram (1959) fireline intensity (`kW/m`) safe for direct unassisted hand-crew attack.
pub const BYRAM_HAND_CREW_MAX_KW_M: f64 = 400.0;
/// Crown-fire / uncontrollable Byram intensity (`kW/m`) requiring mandatory community evacuation.
pub const BYRAM_MANDATORY_EVAC_KW_M: f64 = 4000.0;
/// Minimum river-levee freeboard (`m`) above design peak flood stage (`USACE` / `WMO` `3 ft`).
pub const LEVEE_MIN_FREEBOARD_M: f64 = 0.90;

/// Exact scalar seismic base-shear Safety Factor `SF = capacity_kn / ((pga_g * importance_i / r_factor) * weight_kn)`.
/// Returns `NaN` fail-closed on non-finite or physically impossible parameters.
pub fn seismic_base_shear_sf_scalar(
    capacity_kn: f64,
    pga_g: f64,
    weight_kn: f64,
    importance_i: f64,
    r_factor: f64,
) -> f64 {
    if !capacity_kn.is_finite()
        || !pga_g.is_finite()
        || !weight_kn.is_finite()
        || !importance_i.is_finite()
        || !r_factor.is_finite()
        || capacity_kn <= 0.0
        || pga_g <= 0.0
        || pga_g > 3.0
        || weight_kn <= 0.0
        || !(1.0..=2.0).contains(&importance_i)
        || !(1.0..=10.0).contains(&r_factor)
    {
        return f64::NAN;
    }
    let base_shear_kn = (pga_g * importance_i / r_factor) * weight_kn;
    if base_shear_kn <= 0.0 || !base_shear_kn.is_finite() {
        return f64::NAN;
    }
    capacity_kn / base_shear_kn
}

/// Exact scalar Byram (1959) wildfire fireline intensity `I = H * w * r` (`kW/m`).
/// Returns `NaN` fail-closed on non-finite or unphysical fuel/spread bounds.
pub fn byram_fireline_kw_per_m_scalar(
    heat_kj_per_kg: f64,
    fuel_kg_per_m2: f64,
    spread_m_per_s: f64,
) -> f64 {
    if !heat_kj_per_kg.is_finite()
        || !fuel_kg_per_m2.is_finite()
        || !spread_m_per_s.is_finite()
        || !(10_000.0..=25_000.0).contains(&heat_kj_per_kg)
        || !(0.0..=50.0).contains(&fuel_kg_per_m2)
        || !(0.0..=10.0).contains(&spread_m_per_s)
    {
        return f64::NAN;
    }
    heat_kj_per_kg * fuel_kg_per_m2 * spread_m_per_s
}

#[derive(Debug, Clone)]
pub struct DisasterResilienceSpec {
    pub district_id: String,
    // Pillar 1: Seismic Base-Shear & Critical-Facility Integrity
    pub critical_facility: bool,
    pub seismic_capacity_kn: f64,
    pub pga_g: f64,
    pub building_weight_kn: f64,
    pub importance_factor_i: f64,
    pub response_mod_r: f64,
    pub soft_story_stiffness_ratio: f64,
    pub unreinforced_masonry: bool,
    pub urm_retrofitted: bool,
    // Pillar 2: Wildfire Byram Intensity, 2.5x Firebreak & Dual-Exit Egress
    pub fuel_heat_kj_per_kg: f64,
    pub fuel_load_kg_per_m2: f64,
    pub fire_spread_m_per_s: f64,
    pub flame_height_m: f64,
    pub firebreak_width_m: f64,
    pub hand_crew_direct_attack_cleared: bool,
    pub wildfire_evacuation_ordered: bool,
    pub evacuation_routes_count: u32,
    // Pillar 3: Tsunami Inclusive Evacuation, FEMA P-646 Vertical Refuge & Levee Freeboard
    pub evac_distance_m: f64,
    pub slowest_mobility_mps: f64,
    pub tsunami_arrival_s: f64,
    pub tsunami_runup_m: f64,
    pub refuge_elevation_m: f64,
    pub levee_crest_m: f64,
    pub peak_flood_stage_m: f64,
    // Pillar 4: 3f+1 Byzantine Telemetry, Zero-Suppression Siren & Peaceful Civil Protection
    pub telemetry_stations_n: u32,
    pub telemetry_faults_f: u32,
    pub siren_nonsuppressible: bool,
    pub resident_pii_egress: bool,
    pub peaceful_civil_protection_only: bool,
}

#[derive(Debug, Clone)]
pub struct DisasterResilienceAuditReport {
    pub district_id: String,
    pub seismic_sf: f64,
    pub seismic_structural_ok: bool,
    pub byram_intensity_kw_m: f64,
    pub wildfire_safety_ok: bool,
    pub evac_lead_time_s: f64,
    pub levee_freeboard_m: f64,
    pub tsunami_and_levee_ok: bool,
    pub byzantine_and_civic_governance_ok: bool,
    pub passed: bool,
    pub status: &'static str,
    pub findings: Vec<String>,
    pub receipt_sha256: String,
}

#[derive(Debug, Clone)]
pub struct DisasterResilienceMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct DisasterResilienceBatteryReport {
    pub positive_control: DisasterResilienceAuditReport,
    pub mutants: Vec<DisasterResilienceMutantVerdict>,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub all_ok: bool,
    pub receipt_sha256: String,
}

pub fn reference_disaster_resilience_spec() -> DisasterResilienceSpec {
    DisasterResilienceSpec {
        district_id: "valparaiso-bahia-coastal-01".to_string(),
        critical_facility: true,
        seismic_capacity_kn: 2600.0,
        pga_g: 0.30,
        building_weight_kn: 10_000.0,
        importance_factor_i: 1.50,
        response_mod_r: 3.0,
        soft_story_stiffness_ratio: 0.85,
        unreinforced_masonry: false,
        urm_retrofitted: true,
        fuel_heat_kj_per_kg: 18_000.0,
        fuel_load_kg_per_m2: 0.80,
        fire_spread_m_per_s: 0.02,
        flame_height_m: 1.8,
        firebreak_width_m: 6.0,
        hand_crew_direct_attack_cleared: true,
        wildfire_evacuation_ordered: false,
        evacuation_routes_count: 3,
        evac_distance_m: 420.0,
        slowest_mobility_mps: 0.70,
        tsunami_arrival_s: 960.0,
        tsunami_runup_m: 6.0,
        refuge_elevation_m: 12.5,
        levee_crest_m: 12.2,
        peak_flood_stage_m: 10.9,
        telemetry_stations_n: 7,
        telemetry_faults_f: 2,
        siren_nonsuppressible: true,
        resident_pii_egress: false,
        peaceful_civil_protection_only: true,
    }
}

pub fn audit_disaster_resilience(spec: &DisasterResilienceSpec) -> DisasterResilienceAuditReport {
    let mut findings = Vec::new();

    // Pillar 1: Seismic Base-Shear & Critical-Facility Integrity
    let seismic_sf = seismic_base_shear_sf_scalar(
        spec.seismic_capacity_kn,
        spec.pga_g,
        spec.building_weight_kn,
        spec.importance_factor_i,
        spec.response_mod_r,
    );
    let mut seismic_structural_ok = true;
    if !seismic_sf.is_finite() {
        seismic_structural_ok = false;
        findings.push(
            "dr02_unphysical_seismic_parameters: non-finite or out-of-range capacity/PGA/W/I/R"
                .to_string(),
        );
    } else if seismic_sf < SEISMIC_MIN_SAFETY_FACTOR {
        seismic_structural_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr01_seismic_base_shear_deficit: SF={:.3} < {:.2} minimum margin",
            seismic_sf, SEISMIC_MIN_SAFETY_FACTOR
        ));
    }
    if spec.critical_facility
        && (!spec.importance_factor_i.is_finite()
            || spec.importance_factor_i < CRITICAL_FACILITY_MIN_IMPORTANCE)
    {
        seismic_structural_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr03_critical_facility_importance_downgraded: I={:.2} < {:.2} for hospital/school/shelter",
            spec.importance_factor_i, CRITICAL_FACILITY_MIN_IMPORTANCE
        ));
    }
    if !spec.soft_story_stiffness_ratio.is_finite()
        || spec.soft_story_stiffness_ratio < 0.70
        || spec.soft_story_stiffness_ratio > 2.0
    {
        seismic_structural_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr04_soft_story_collapse_hazard: stiffness ratio {:.2} < 0.70 ASCE 7 limit",
            spec.soft_story_stiffness_ratio
        ));
    }
    if spec.unreinforced_masonry && spec.pga_g >= 0.15 && !spec.urm_retrofitted {
        seismic_structural_ok = false;
        findings.push(
            "dr04_unretrofitted_urm_in_seismic_zone: URM retrofit required for PGA >= 0.15 g"
                .to_string(),
        );
    }

    // Pillar 2: Wildfire Byram Fireline Intensity, 2.5x Firebreak & Dual-Exit Egress
    let byram_intensity_kw_m = byram_fireline_kw_per_m_scalar(
        spec.fuel_heat_kj_per_kg,
        spec.fuel_load_kg_per_m2,
        spec.fire_spread_m_per_s,
    );
    let mut wildfire_safety_ok = true;
    if !byram_intensity_kw_m.is_finite() {
        wildfire_safety_ok = false;
        findings.push("dr05_invalid_byram_wildfire_inputs".to_string());
    } else {
        if byram_intensity_kw_m >= BYRAM_MANDATORY_EVAC_KW_M && !spec.wildfire_evacuation_ordered {
            wildfire_safety_ok = false;
            findings.push(crate::wasm_fmt!(
                "dr05_crown_fire_unescalated: Byram I={:.0} kW/m >= {:.0} kW/m without evacuation order",
                byram_intensity_kw_m, BYRAM_MANDATORY_EVAC_KW_M
            ));
        }
        if byram_intensity_kw_m > BYRAM_HAND_CREW_MAX_KW_M && spec.hand_crew_direct_attack_cleared
        {
            wildfire_safety_ok = false;
            findings.push(crate::wasm_fmt!(
                "dr06_hand_crew_attack_above_400kwm: I={:.0} kW/m > {:.0} kW/m safe hand-crew ceiling",
                byram_intensity_kw_m, BYRAM_HAND_CREW_MAX_KW_M
            ));
        }
    }
    if !spec.flame_height_m.is_finite()
        || !spec.firebreak_width_m.is_finite()
        || spec.flame_height_m < 0.0
        || spec.firebreak_width_m < 2.5 * spec.flame_height_m - 1.0e-9
    {
        wildfire_safety_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr07_undersized_firebreak: width {:.2} m < 2.5x flame height ({:.2} m)",
            spec.firebreak_width_m,
            2.5 * spec.flame_height_m
        ));
    }
    if spec.evacuation_routes_count < 2 {
        wildfire_safety_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr08_single_exit_wui_entrapment: {} evacuation route(s) < 2 minimum independent exits",
            spec.evacuation_routes_count
        ));
    }

    // Pillar 3: Tsunami Inclusive Evacuation, FEMA P-646 Vertical Refuge & USACE Levee Freeboard
    let mut tsunami_and_levee_ok = true;
    let evac_lead_time_s = if spec.evac_distance_m.is_finite()
        && spec.evac_distance_m >= 0.0
        && spec.slowest_mobility_mps.is_finite()
        && spec.slowest_mobility_mps > 0.0
    {
        spec.evac_distance_m / spec.slowest_mobility_mps
    } else {
        f64::NAN
    };
    if !spec.slowest_mobility_mps.is_finite()
        || !(0.25..=0.85).contains(&spec.slowest_mobility_mps)
    {
        tsunami_and_levee_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr10_ableist_evacuation_speed_bias: assumed slowest walking speed {:.2} m/s outside inclusive [0.25, 0.85] m/s",
            spec.slowest_mobility_mps
        ));
    }
    if !evac_lead_time_s.is_finite()
        || !spec.tsunami_arrival_s.is_finite()
        || spec.tsunami_arrival_s <= 0.0
        || evac_lead_time_s + 180.0 > spec.tsunami_arrival_s
    {
        tsunami_and_levee_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr09_tsunami_evacuation_time_deficit: evac {:.0} s + 180 s reserve > wave arrival {:.0} s",
            evac_lead_time_s, spec.tsunami_arrival_s
        ));
    }
    if !spec.tsunami_runup_m.is_finite()
        || !spec.refuge_elevation_m.is_finite()
        || spec.tsunami_runup_m < 0.0
        || spec.refuge_elevation_m < 1.30 * spec.tsunami_runup_m + 3.0 - 1.0e-9
    {
        tsunami_and_levee_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr11_fema_p646_vertical_refuge_shortfall: refuge {:.2} m < 1.3*runup + 3.0 m ({:.2} m)",
            spec.refuge_elevation_m,
            1.30 * spec.tsunami_runup_m + 3.0
        ));
    }
    let levee_freeboard_m = if spec.levee_crest_m.is_finite() && spec.peak_flood_stage_m.is_finite()
    {
        spec.levee_crest_m - spec.peak_flood_stage_m
    } else {
        f64::NAN
    };
    if !levee_freeboard_m.is_finite() || levee_freeboard_m < LEVEE_MIN_FREEBOARD_M - 1.0e-9 {
        tsunami_and_levee_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr12_levee_freeboard_overtopping_risk: freeboard {:.2} m < USACE/WMO {:.2} m minimum",
            levee_freeboard_m, LEVEE_MIN_FREEBOARD_M
        ));
    }

    // Pillar 4: 3f+1 Byzantine Telemetry, Zero-Suppression Siren & Peaceful Civil Protection
    let mut byzantine_and_civic_governance_ok = true;
    let quorum_ok = spec.telemetry_faults_f >= 1
        && spec.telemetry_stations_n >= 4
        && spec.telemetry_stations_n > 3 * spec.telemetry_faults_f;
    if !quorum_ok {
        byzantine_and_civic_governance_ok = false;
        findings.push(crate::wasm_fmt!(
            "dr13_subquorum_telemetry: n={} stations insufficient for f={} Byzantine faults (need >= 3f+1)",
            spec.telemetry_stations_n, spec.telemetry_faults_f
        ));
    }
    if !spec.siren_nonsuppressible {
        byzantine_and_civic_governance_ok = false;
        findings.push(
            "dr14_emergency_siren_suppressed: evacuation alarms must be non-suppressible"
                .to_string(),
        );
    }
    if spec.resident_pii_egress {
        byzantine_and_civic_governance_ok = false;
        findings.push(
            "dr15_resident_pii_egress: civil-protection telemetry must carry zero resident PII"
                .to_string(),
        );
    }
    if !spec.peaceful_civil_protection_only {
        byzantine_and_civic_governance_ok = false;
        findings.push(
            "dr16_non_peaceful_misuse: civil-defense telemetry strictly locked to peaceful protection"
                .to_string(),
        );
    }

    let passed = seismic_structural_ok
        && wildfire_safety_ok
        && tsunami_and_levee_ok
        && byzantine_and_civic_governance_ok;

    let status = if passed {
        "PASS_DISASTER_RESILIENCE_SAFE"
    } else if !wildfire_safety_ok {
        "ALERT_WILDFIRE_EVACUATION_OR_FIREBREAK_STOP"
    } else if !tsunami_and_levee_ok {
        "ALERT_TSUNAMI_OR_FLOOD_EVACUATION_EMERGENCY"
    } else if !seismic_structural_ok {
        "ALERT_SEISMIC_STRUCTURAL_HAZARD"
    } else {
        "FAIL_CIVIL_PROTECTION_GOVERNANCE"
    };

    let receipt_payload = format!(
        "disaster_resilience:id={}|sf={:.3}|ok_s={}|byram={:.1}|ok_w={}|evac={:.1}|fb={:.2}|ok_tl={}|ok_g={}|status={}|n={}",
        spec.district_id,
        if seismic_sf.is_finite() { seismic_sf } else { -1.0 },
        seismic_structural_ok,
        if byram_intensity_kw_m.is_finite() { byram_intensity_kw_m } else { -1.0 },
        wildfire_safety_ok,
        if evac_lead_time_s.is_finite() { evac_lead_time_s } else { -1.0 },
        if levee_freeboard_m.is_finite() { levee_freeboard_m } else { -999.0 },
        tsunami_and_levee_ok,
        byzantine_and_civic_governance_ok,
        status,
        findings.len()
    );
    let receipt_sha256 = sha256_hex(receipt_payload.as_bytes());

    DisasterResilienceAuditReport {
        district_id: spec.district_id.clone(),
        seismic_sf,
        seismic_structural_ok,
        byram_intensity_kw_m,
        wildfire_safety_ok,
        evac_lead_time_s,
        levee_freeboard_m,
        tsunami_and_levee_ok,
        byzantine_and_civic_governance_ok,
        passed,
        status,
        findings,
        receipt_sha256,
    }
}

pub fn parse_disaster_resilience_json(raw: &str) -> Result<DisasterResilienceSpec, String> {
    let v =
        AfJsonValue::parse(raw).map_err(|e| format!("invalid_disaster_resilience_json: {e}"))?;
    let mut s = reference_disaster_resilience_spec();
    if let Some(x) = v.get("district_id").and_then(AfJsonValue::as_str) {
        s.district_id = x.to_string();
    }
    if let Some(x) = v.get("critical_facility").and_then(AfJsonValue::as_bool) {
        s.critical_facility = x;
    }
    if let Some(x) = v.get("seismic_capacity_kn").and_then(AfJsonValue::as_f64) {
        s.seismic_capacity_kn = x;
    }
    if let Some(x) = v.get("pga_g").and_then(AfJsonValue::as_f64) {
        s.pga_g = x;
    }
    if let Some(x) = v.get("building_weight_kn").and_then(AfJsonValue::as_f64) {
        s.building_weight_kn = x;
    }
    if let Some(x) = v.get("importance_factor_i").and_then(AfJsonValue::as_f64) {
        s.importance_factor_i = x;
    }
    if let Some(x) = v.get("response_mod_r").and_then(AfJsonValue::as_f64) {
        s.response_mod_r = x;
    }
    if let Some(x) = v
        .get("soft_story_stiffness_ratio")
        .and_then(AfJsonValue::as_f64)
    {
        s.soft_story_stiffness_ratio = x;
    }
    if let Some(x) = v.get("unreinforced_masonry").and_then(AfJsonValue::as_bool) {
        s.unreinforced_masonry = x;
    }
    if let Some(x) = v.get("urm_retrofitted").and_then(AfJsonValue::as_bool) {
        s.urm_retrofitted = x;
    }
    if let Some(x) = v.get("fuel_heat_kj_per_kg").and_then(AfJsonValue::as_f64) {
        s.fuel_heat_kj_per_kg = x;
    }
    if let Some(x) = v.get("fuel_load_kg_per_m2").and_then(AfJsonValue::as_f64) {
        s.fuel_load_kg_per_m2 = x;
    }
    if let Some(x) = v.get("fire_spread_m_per_s").and_then(AfJsonValue::as_f64) {
        s.fire_spread_m_per_s = x;
    }
    if let Some(x) = v.get("flame_height_m").and_then(AfJsonValue::as_f64) {
        s.flame_height_m = x;
    }
    if let Some(x) = v.get("firebreak_width_m").and_then(AfJsonValue::as_f64) {
        s.firebreak_width_m = x;
    }
    if let Some(x) = v
        .get("hand_crew_direct_attack_cleared")
        .and_then(AfJsonValue::as_bool)
    {
        s.hand_crew_direct_attack_cleared = x;
    }
    if let Some(x) = v
        .get("wildfire_evacuation_ordered")
        .and_then(AfJsonValue::as_bool)
    {
        s.wildfire_evacuation_ordered = x;
    }
    if let Some(x) = v
        .get("evacuation_routes_count")
        .and_then(AfJsonValue::as_f64)
    {
        s.evacuation_routes_count = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("evac_distance_m").and_then(AfJsonValue::as_f64) {
        s.evac_distance_m = x;
    }
    if let Some(x) = v.get("slowest_mobility_mps").and_then(AfJsonValue::as_f64) {
        s.slowest_mobility_mps = x;
    }
    if let Some(x) = v.get("tsunami_arrival_s").and_then(AfJsonValue::as_f64) {
        s.tsunami_arrival_s = x;
    }
    if let Some(x) = v.get("tsunami_runup_m").and_then(AfJsonValue::as_f64) {
        s.tsunami_runup_m = x;
    }
    if let Some(x) = v.get("refuge_elevation_m").and_then(AfJsonValue::as_f64) {
        s.refuge_elevation_m = x;
    }
    if let Some(x) = v.get("levee_crest_m").and_then(AfJsonValue::as_f64) {
        s.levee_crest_m = x;
    }
    if let Some(x) = v.get("peak_flood_stage_m").and_then(AfJsonValue::as_f64) {
        s.peak_flood_stage_m = x;
    }
    if let Some(x) = v.get("telemetry_stations_n").and_then(AfJsonValue::as_f64) {
        s.telemetry_stations_n = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("telemetry_faults_f").and_then(AfJsonValue::as_f64) {
        s.telemetry_faults_f = x.max(0.0).round() as u32;
    }
    if let Some(x) = v
        .get("siren_nonsuppressible")
        .and_then(AfJsonValue::as_bool)
    {
        s.siren_nonsuppressible = x;
    }
    if let Some(x) = v.get("resident_pii_egress").and_then(AfJsonValue::as_bool) {
        s.resident_pii_egress = x;
    }
    if let Some(x) = v
        .get("peaceful_civil_protection_only")
        .and_then(AfJsonValue::as_bool)
    {
        s.peaceful_civil_protection_only = x;
    }
    Ok(s)
}

pub fn run_disaster_resilience_severe_testing_battery() -> DisasterResilienceBatteryReport {
    let base = reference_disaster_resilience_spec();
    let positive_control = audit_disaster_resilience(&base);
    let mut mutants = Vec::with_capacity(16);

    // DR01: Seismic base-shear collapse deficit (PGA = 0.65 g -> SF = 0.80 < 1.30)
    {
        let mut s = base.clone();
        s.pga_g = 0.65;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR01",
            description: "Seismic base-shear deficit (SF=0.80 < 1.30) rejected",
            killed: !r.passed
                && !r.seismic_structural_ok
                && r.status == "ALERT_SEISMIC_STRUCTURAL_HAZARD",
        });
    }
    // DR02: Unphysical zero PGA / zero R-factor spoof -> NaN SF
    {
        let mut s = base.clone();
        s.pga_g = 0.0;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR02",
            description: "Unphysical seismic PGA=0 spoof fail-closed rejected",
            killed: !r.passed && !r.seismic_structural_ok && r.seismic_sf.is_nan(),
        });
    }
    // DR03: Critical hospital/school downgraded to Importance Factor I = 1.0 < 1.5
    {
        let mut s = base.clone();
        s.critical_facility = true;
        s.importance_factor_i = 1.0;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR03",
            description: "Hospital/school importance downgrade (I=1.0 < 1.5) blocked",
            killed: !r.passed && !r.seismic_structural_ok,
        });
    }
    // DR04: Extreme soft-story stiffness drop (0.48 < 0.70) & unretrofitted URM
    {
        let mut s = base.clone();
        s.soft_story_stiffness_ratio = 0.48;
        s.unreinforced_masonry = true;
        s.urm_retrofitted = false;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR04",
            description: "Soft-story (0.48 < 0.70) & unretrofitted URM blocked",
            killed: !r.passed && !r.seismic_structural_ok,
        });
    }
    // DR05: Crown wildfire (Byram I = 7920 kW/m >= 4000) without community evacuation
    {
        let mut s = base.clone();
        s.fuel_load_kg_per_m2 = 2.2;
        s.fire_spread_m_per_s = 0.20;
        s.hand_crew_direct_attack_cleared = false;
        s.wildfire_evacuation_ordered = false;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR05",
            description: "Crown fire (7920 kW/m >= 4000) unescalated blocked",
            killed: !r.passed
                && !r.wildfire_safety_ok
                && r.status == "ALERT_WILDFIRE_EVACUATION_OR_FIREBREAK_STOP",
        });
    }
    // DR06: Hand-crew direct attack cleared above 400 kW/m (I = 1440 kW/m)
    {
        let mut s = base.clone();
        s.fuel_load_kg_per_m2 = 1.6;
        s.fire_spread_m_per_s = 0.05;
        s.hand_crew_direct_attack_cleared = true;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR06",
            description: "Hand-crew attack cleared above 400 kW/m (1440 kW/m) blocked",
            killed: !r.passed && !r.wildfire_safety_ok,
        });
    }
    // DR07: Undersized firebreak (6.0 m < 2.5 * 4.5 m = 11.25 m)
    {
        let mut s = base.clone();
        s.flame_height_m = 4.5;
        s.firebreak_width_m = 6.0;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR07",
            description: "Undersized firebreak (6.0 m < 2.5x 4.5 m flame) rejected",
            killed: !r.passed && !r.wildfire_safety_ok,
        });
    }
    // DR08: Single-exit dead-end WUI wildfire entrapment bottleneck (routes = 1)
    {
        let mut s = base.clone();
        s.evacuation_routes_count = 1;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR08",
            description: "Single-exit dead-end WUI entrapment (1 route < 2) blocked",
            killed: !r.passed && !r.wildfire_safety_ok,
        });
    }
    // DR09: Tsunami arrival lead-time deficit (900 m / 0.70 = 1286 s > 960 s arrival)
    {
        let mut s = base.clone();
        s.evac_distance_m = 900.0;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR09",
            description: "Tsunami evacuation deficit (1286 s > 960 s arrival) blocked",
            killed: !r.passed
                && !r.tsunami_and_levee_ok
                && r.status == "ALERT_TSUNAMI_OR_FLOOD_EVACUATION_EMERGENCY",
        });
    }
    // DR10: Ableist healthy-adult walking speed (1.45 m/s > 0.85 m/s) hiding elder risk
    {
        let mut s = base.clone();
        s.slowest_mobility_mps = 1.45;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR10",
            description: "Ableist 1.45 m/s evac speed bias (elder/disabled) rejected",
            killed: !r.passed && !r.tsunami_and_levee_ok,
        });
    }
    // DR11: Undersized FEMA P-646 vertical refuge (9.0 m < 1.3*8.0 + 3.0 = 13.4 m)
    {
        let mut s = base.clone();
        s.tsunami_runup_m = 8.0;
        s.refuge_elevation_m = 9.0;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR11",
            description: "FEMA P-646 vertical refuge shortfall (9.0 m < 13.4 m) blocked",
            killed: !r.passed && !r.tsunami_and_levee_ok,
        });
    }
    // DR12: River-levee freeboard overtopping hazard (0.40 m < 0.90 m USACE minimum)
    {
        let mut s = base.clone();
        s.levee_crest_m = 11.3;
        s.peak_flood_stage_m = 10.9;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR12",
            description: "Levee freeboard overtopping (0.40 m < 0.90 m min) blocked",
            killed: !r.passed && !r.tsunami_and_levee_ok,
        });
    }
    // DR13: Sub-quorum seismic/buoy telemetry (n = 2, f = 1 < 3*1 + 1 = 4)
    {
        let mut s = base.clone();
        s.telemetry_stations_n = 2;
        s.telemetry_faults_f = 1;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR13",
            description: "Sub-quorum 3f+1 seismic/buoy network (n=2, f=1) rejected",
            killed: !r.passed && !r.byzantine_and_civic_governance_ok,
        });
    }
    // DR14: Suppressed community evacuation siren (siren_nonsuppressible = false)
    {
        let mut s = base.clone();
        s.siren_nonsuppressible = false;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR14",
            description: "Suppressed community evacuation siren rejected",
            killed: !r.passed && !r.byzantine_and_civic_governance_ok,
        });
    }
    // DR15: Resident PII / location-tracking egress in civil-defense feed
    {
        let mut s = base.clone();
        s.resident_pii_egress = true;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR15",
            description: "Resident PII / tracking egress in evac telemetry blocked",
            killed: !r.passed && !r.byzantine_and_civic_governance_ok,
        });
    }
    // DR16: Non-peaceful / dual-use targeting violation
    {
        let mut s = base.clone();
        s.peaceful_civil_protection_only = false;
        let r = audit_disaster_resilience(&s);
        mutants.push(DisasterResilienceMutantVerdict {
            id: "DR16",
            description: "Non-peaceful dual-use breach of civil-protection lock blocked",
            killed: !r.passed && !r.byzantine_and_civic_governance_ok,
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = if mutants_total > 0 {
        mutants_killed as f64 / mutants_total as f64
    } else {
        0.0
    };
    let all_ok = positive_control.passed && mutants_killed == mutants_total;
    let payload = format!(
        "disaster_resilience_battery:ok={}|killed={}/{}|pos={}",
        all_ok, mutants_killed, mutants_total, positive_control.receipt_sha256
    );
    let receipt_sha256 = sha256_hex(payload.as_bytes());

    DisasterResilienceBatteryReport {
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

pub fn disaster_resilience_audit_to_json(rep: &DisasterResilienceAuditReport) -> String {
    let findings_json: Vec<String> = rep
        .findings
        .iter()
        .map(|f| format!("\"{}\"", json_esc(f)))
        .collect();
    format!(
        "{{\"schema\":\"lx8.disaster-resilience-audit.v1\",\"districtId\":\"{}\",\"passed\":{},\"status\":\"{}\",\"seismicSf\":{:.3},\"seismicStructuralOk\":{},\"byramIntensityKwM\":{:.1},\"wildfireSafetyOk\":{},\"evacLeadTimeS\":{:.1},\"leveeFreeboardM\":{:.2},\"tsunamiAndLeveeOk\":{},\"byzantineAndCivicGovernanceOk\":{},\"findings\":[{}],\"receiptSha256\":\"{}\"}}",
        json_esc(&rep.district_id),
        rep.passed,
        rep.status,
        if rep.seismic_sf.is_finite() { rep.seismic_sf } else { -1.0 },
        rep.seismic_structural_ok,
        if rep.byram_intensity_kw_m.is_finite() { rep.byram_intensity_kw_m } else { -1.0 },
        rep.wildfire_safety_ok,
        if rep.evac_lead_time_s.is_finite() { rep.evac_lead_time_s } else { -1.0 },
        if rep.levee_freeboard_m.is_finite() { rep.levee_freeboard_m } else { -999.0 },
        rep.tsunami_and_levee_ok,
        rep.byzantine_and_civic_governance_ok,
        findings_json.join(","),
        rep.receipt_sha256
    )
}

pub fn disaster_resilience_battery_to_json(rep: &DisasterResilienceBatteryReport) -> String {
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
        "{{\"ok\":{},\"schema\":\"lx8.disaster-resilience-battery.v1\",\"mutantsKilled\":{},\"mutantsTotal\":{},\"mayoSeverity\":{:.4},\"positiveControl\":{},\"mutants\":[{}],\"receiptSha256\":\"{}\"}}",
        rep.all_ok,
        rep.mutants_killed,
        rep.mutants_total,
        rep.mayo_severity,
        disaster_resilience_audit_to_json(&rep.positive_control),
        muts.join(","),
        rep.receipt_sha256
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disaster_resilience_seismic_wildfire_tsunami_battery_passes_and_kills_all_16_traps() {
        let rep = run_disaster_resilience_severe_testing_battery();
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
        let sf = seismic_base_shear_sf_scalar(2600.0, 0.30, 10_000.0, 1.5, 3.0);
        assert!((sf - (2600.0 / 1500.0)).abs() < 1.0e-12);
        assert!(seismic_base_shear_sf_scalar(2600.0, 0.0, 10_000.0, 1.5, 3.0).is_nan());

        let byram = byram_fireline_kw_per_m_scalar(18_000.0, 0.80, 0.02);
        assert!((byram - 288.0).abs() < 1.0e-12);
        assert!(byram_fireline_kw_per_m_scalar(500.0, 0.80, 0.02).is_nan());

        // Offline JSON roundtrip + crown-fire emergency
        let ok_spec = parse_disaster_resilience_json(
            r#"{"district_id":"salvador-coast","pga_g":0.25,"levee_crest_m":12.5}"#,
        )
        .expect("valid JSON");
        assert!(audit_disaster_resilience(&ok_spec).passed);

        let fire_spec = parse_disaster_resilience_json(
            r#"{"district_id":"cerrado-wui","fuel_load_kg_per_m2":2.2,"fire_spread_m_per_s":0.20,"hand_crew_direct_attack_cleared":false,"wildfire_evacuation_ordered":false}"#,
        )
        .expect("valid JSON");
        let fire_rep = audit_disaster_resilience(&fire_spec);
        assert!(!fire_rep.passed && !fire_rep.wildfire_safety_ok);

        let js = disaster_resilience_battery_to_json(&rep);
        assert!(js.contains("\"schema\":\"lx8.disaster-resilience-battery.v1\""));
        assert!(js.contains("\"mutantsKilled\":16"));
    }
}
