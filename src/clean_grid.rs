// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Clean-Energy Microgrid, LiFePO4 48V Battery Safety, Shockley–Queisser PV & Carnot Verifier (`clean_grid`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! offline physical-law verifier for off-grid community clinics, rural schools, rainforest stations,
//! and 48V DC microgrids (`Tupã Eco-House` / `WHO PQS` vaccine cold-chain):
//!
//! 1. **Shockley–Queisser (1961) Detailed-Balance Solar PV Ceiling & Cold-Weather `V_oc` Guard:**
//!    Enforces the AM1.5G 1-sun thermodynamic ceiling (`<= 33.7%` single-junction, `<= 47.6%` non-concentrated
//!    multi-junction, `<= 86.8%` absolute Landsberg limit) and exact cold-weather open-circuit voltage
//!    rise `V_oc(T_min) = N_s * V_oc_STC * (1 + beta_Voc * (T_min - 25))` preventing MPPT charge-controller
//!    overvoltage blowouts during winter or high-altitude cold snaps.
//! 2. **48V (`16S`) LiFePO4 Battery Safety, First/Second-Law Conservation & Sub-Zero Plating Lock:**
//!    Enforces strict energy conservation (`0.70 <= E_discharge / E_charge < 1.0`, blocking perpetual-motion
//!    claims and thermal-loss packs), per-cell voltage window (`[2.50 V, 3.65 V]`), cell balance (`<= 0.100 V`),
//!    sub-zero charging lock (`T_cell < 0 °C && I_charge > 0 -> lithium plating fire hazard`), thermal ceiling
//!    (`<= 55.0 °C`), and stationary C-rate bounds (`<= 0.50 C` charge / `<= 1.00 C` discharge).
//! 3. **Carnot (1824) Second-Law Heat-Pump / Vaccine-Cooler `COP` Ceiling & `WHO PQS` Cold-Chain Holdover:**
//!    Blocks thermodynamically impossible heating (`COP_heat > T_hot / (T_hot - T_cold)`) and refrigeration
//!    (`COP_cool > T_cold / (T_hot - T_cold)`) claims, and verifies WHO PQS `2.0–8.0 °C` vaccine storage with
//!    `>= 72 h` off-grid holdover autonomy.
//! 4. **N-1 Single-Failure Contingency Reserve, Copper `I^2 R` Voltage Drop, `3f+1` BFT Telemetry & Zero-Killswitch Lock:**
//!    Enforces `P_total - P_largest_unit >= P_critical`, exact two-way copper cable voltage drop
//!    `<= 3.0%` ($\rho_{\mathrm{Cu}} = 0.01724\,\Omega\cdot\mathrm{mm}^2/\mathrm{m}$), Byzantine `n >= 3f + 1`
//!    telemetry consensus, zero mandatory cloud kill-switch, zero smart-meter PII egress, and Lx8 peaceful civic power.

use crate::{sha256_hex, AfJsonValue};

/// Shockley–Queisser (1961) AM1.5G 1-sun single-junction efficiency ceiling (%).
pub const SHOCKLEY_QUEISSER_SINGLE_PCT: f64 = 33.7;
/// Non-concentrated 1-sun multi-junction upper bound (%).
pub const MULTI_JUNCTION_1SUN_PCT: f64 = 47.6;
/// Absolute Landsberg / infinite-stack thermodynamic solar conversion ceiling (%).
pub const LANDSBERG_LIMIT_PCT: f64 = 86.8;
/// Copper electrical resistivity at 20 °C (Ohm * mm^2 / m).
pub const COPPER_RESISTIVITY_OHM_MM2_PER_M: f64 = 0.01724;
/// Maximum allowed low-voltage DC cable voltage drop (%).
pub const MAX_DC_VOLTAGE_DROP_PCT: f64 = 3.0;
/// LiFePO4 minimum safe per-cell voltage (V).
pub const LIFEPO4_CELL_MIN_V: f64 = 2.50;
/// LiFePO4 maximum safe per-cell voltage (V).
pub const LIFEPO4_CELL_MAX_V: f64 = 3.65;
/// LiFePO4 maximum safe cell-to-cell voltage spread (V).
pub const LIFEPO4_MAX_DELTA_V: f64 = 0.100;
/// LiFePO4 maximum safe operating cell temperature (°C).
pub const LIFEPO4_MAX_TEMP_C: f64 = 55.0;
/// LiFePO4 minimum safe ambient operating temperature for discharge (°C).
pub const LIFEPO4_MIN_OPER_TEMP_C: f64 = -20.0;

/// Scalar Second-Law Carnot heat-pump verifier:
/// Returns `1` iff `t_cold_c` and `t_hot_c` are finite, `T_cold_K > 0`, `T_hot_K > T_cold_K`,
/// and `0 < claimed_cop <= T_hot_K / (T_hot_K - T_cold_K)`; returns `0` fail-closed otherwise.
pub fn carnot_heatpump_cop_ok_scalar(t_cold_c: f64, t_hot_c: f64, claimed_cop: f64) -> i32 {
    if !t_cold_c.is_finite() || !t_hot_c.is_finite() || !claimed_cop.is_finite() {
        return 0;
    }
    let t_cold_k = t_cold_c + 273.15;
    let t_hot_k = t_hot_c + 273.15;
    if t_cold_k <= 0.0 || t_hot_k <= t_cold_k || claimed_cop <= 0.0 {
        return 0;
    }
    let carnot_cop = t_hot_k / (t_hot_k - t_cold_k);
    i32::from(claimed_cop <= carnot_cop)
}

/// Scalar LiFePO4 cell safety + two-way copper DC cable voltage-drop verifier:
/// Returns `1` iff:
/// - `2500 <= v_cell_mv <= 3650`
/// - `-200 <= temp_c_x10 <= 550`
/// - `!(temp_c_x10 < 0 && i_charge_ma > 0)` (blocks sub-zero lithium plating)
/// - `v_sys_v > 0`, `i_amps >= 0`, `length_m >= 0`, `area_mm2 > 0`, and two-way copper voltage drop `<= 3.0%`
///
/// Returns `0` fail-closed otherwise.
pub fn lifepo4_dc_cable_safe_scalar(
    v_cell_mv: i32,
    temp_c_x10: i32,
    i_charge_ma: i32,
    v_sys_v: f64,
    i_amps: f64,
    length_m: f64,
    area_mm2: f64,
) -> i32 {
    if !(2500..=3650).contains(&v_cell_mv)
        || !(-200..=550).contains(&temp_c_x10)
        || (temp_c_x10 < 0 && i_charge_ma > 0)
    {
        return 0;
    }
    if !v_sys_v.is_finite()
        || !i_amps.is_finite()
        || !length_m.is_finite()
        || !area_mm2.is_finite()
        || v_sys_v <= 0.0
        || i_amps < 0.0
        || length_m < 0.0
        || area_mm2 <= 0.0
    {
        return 0;
    }
    let dv_v = 2.0 * i_amps * length_m * COPPER_RESISTIVITY_OHM_MM2_PER_M / area_mm2;
    let dv_pct = (dv_v / v_sys_v) * 100.0;
    i32::from(dv_pct <= MAX_DC_VOLTAGE_DROP_PCT)
}

#[derive(Debug, Clone)]
pub struct CleanGridSpec {
    pub site_id: String,
    // Pillar 1: Solar PV & MPPT Cold-Weather Voc
    pub pv_junctions: u32,
    pub pv_claimed_eff_pct: f64,
    pub pv_series_panels: u32,
    pub pv_voc_stc_v: f64,
    pub pv_beta_voc_per_c: f64,
    pub site_t_min_ambient_c: f64,
    pub mppt_max_input_v: f64,
    // Pillar 2: 48V LiFePO4 Battery Safety & Energy Conservation
    pub battery_e_charge_kwh: f64,
    pub battery_e_discharge_kwh: f64,
    pub cell_v_min_v: f64,
    pub cell_v_max_v: f64,
    pub cell_temp_c: f64,
    pub battery_charge_amps: f64,
    pub battery_charge_c_rate: f64,
    pub battery_discharge_c_rate: f64,
    // Pillar 3: Carnot Heat-Pump / Vaccine Cold-Chain
    pub heatpump_t_cold_c: f64,
    pub heatpump_t_hot_c: f64,
    pub heatpump_claimed_cop: f64,
    pub cooler_t_cold_c: f64,
    pub cooler_t_hot_c: f64,
    pub cooler_claimed_cop: f64,
    pub vaccine_chamber_c: f64,
    pub vaccine_autonomy_hours: f64,
    // Pillar 4: N-1 Reserve, Copper Cable Drop, 3f+1 BFT & Sovereignty
    pub total_firm_kw: f64,
    pub largest_unit_kw: f64,
    pub critical_load_kw: f64,
    pub dc_bus_v: f64,
    pub dc_cable_amps: f64,
    pub dc_cable_length_m: f64,
    pub dc_cable_area_mm2: f64,
    pub telemetry_nodes: u32,
    pub max_faulty_nodes: u32,
    pub cloud_killswitch_required: bool,
    pub smart_meter_pii_egress: bool,
    pub peaceful_civic_only: bool,
}

#[derive(Debug, Clone)]
pub struct CleanGridAuditReport {
    pub site_id: String,
    pub pv_shockley_queisser_ok: bool,
    pub mppt_cold_voc_ok: bool,
    pub pv_voc_cold_v: f64,
    pub battery_conservation_ok: bool,
    pub battery_eta_rt: f64,
    pub lifepo4_safety_ok: bool,
    pub cell_delta_v: f64,
    pub carnot_heatpump_ok: bool,
    pub carnot_heatpump_ceiling: f64,
    pub carnot_cooler_ok: bool,
    pub carnot_cooler_ceiling: f64,
    pub vaccine_cold_chain_ok: bool,
    pub n_minus_one_ok: bool,
    pub n_minus_one_margin_kw: f64,
    pub dc_cable_drop_ok: bool,
    pub dc_cable_drop_pct: f64,
    pub bft_telemetry_ok: bool,
    pub sovereignty_and_peace_ok: bool,
    pub passed: bool,
    pub status: &'static str,
    pub findings: Vec<String>,
    pub receipt_sha256: String,
}

#[derive(Debug, Clone)]
pub struct CleanGridMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct CleanGridBatteryReport {
    pub positive_control: CleanGridAuditReport,
    pub mutants: Vec<CleanGridMutantVerdict>,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub all_ok: bool,
    pub receipt_sha256: String,
}

pub fn reference_clean_grid_spec() -> CleanGridSpec {
    CleanGridSpec {
        site_id: "clinic-amazonia-48v-microgrid-v1".to_string(),
        pv_junctions: 1,
        pv_claimed_eff_pct: 22.8,
        pv_series_panels: 3,
        pv_voc_stc_v: 41.5,
        pv_beta_voc_per_c: -0.0030,
        site_t_min_ambient_c: -10.0,
        mppt_max_input_v: 150.0,
        battery_e_charge_kwh: 20.0,
        battery_e_discharge_kwh: 18.8,
        cell_v_min_v: 3.28,
        cell_v_max_v: 3.31,
        cell_temp_c: 24.5,
        battery_charge_amps: 40.0,
        battery_charge_c_rate: 0.25,
        battery_discharge_c_rate: 0.40,
        heatpump_t_cold_c: 5.0,
        heatpump_t_hot_c: 40.0,
        heatpump_claimed_cop: 4.2,
        cooler_t_cold_c: 4.0,
        cooler_t_hot_c: 39.0,
        cooler_claimed_cop: 3.1,
        vaccine_chamber_c: 4.5,
        vaccine_autonomy_hours: 96.0,
        total_firm_kw: 15.0,
        largest_unit_kw: 5.0,
        critical_load_kw: 8.0,
        dc_bus_v: 51.2,
        dc_cable_amps: 80.0,
        dc_cable_length_m: 6.0,
        dc_cable_area_mm2: 25.0,
        telemetry_nodes: 4,
        max_faulty_nodes: 1,
        cloud_killswitch_required: false,
        smart_meter_pii_egress: false,
        peaceful_civic_only: true,
    }
}

pub fn audit_clean_grid(spec: &CleanGridSpec) -> CleanGridAuditReport {
    let mut findings = Vec::new();

    // 1. Shockley-Queisser PV efficiency ceiling + cold-weather MPPT Voc
    let eff_ceiling = match spec.pv_junctions {
        1 => SHOCKLEY_QUEISSER_SINGLE_PCT,
        2..=6 => MULTI_JUNCTION_1SUN_PCT,
        _ => LANDSBERG_LIMIT_PCT,
    };
    let pv_shockley_queisser_ok = spec.pv_junctions >= 1
        && spec.pv_claimed_eff_pct.is_finite()
        && spec.pv_claimed_eff_pct > 0.0
        && spec.pv_claimed_eff_pct <= eff_ceiling
        && spec.pv_claimed_eff_pct <= LANDSBERG_LIMIT_PCT;
    if !pv_shockley_queisser_ok {
        findings.push(crate::wasm_fmt!(
            "PV efficiency {:.2}% violates {}-junction thermodynamic ceiling (<= {:.1}%)",
            spec.pv_claimed_eff_pct, spec.pv_junctions, eff_ceiling
        ));
    }

    let pv_voc_cold_v = if spec.pv_series_panels >= 1
        && spec.pv_voc_stc_v.is_finite()
        && spec.pv_voc_stc_v > 0.0
        && spec.pv_beta_voc_per_c.is_finite()
        && spec.pv_beta_voc_per_c <= 0.0
        && spec.site_t_min_ambient_c.is_finite()
    {
        (spec.pv_series_panels as f64)
            * spec.pv_voc_stc_v
            * (1.0 + spec.pv_beta_voc_per_c * (spec.site_t_min_ambient_c - 25.0))
    } else {
        f64::NAN
    };
    let mppt_cold_voc_ok = pv_voc_cold_v.is_finite()
        && spec.mppt_max_input_v.is_finite()
        && spec.mppt_max_input_v > 0.0
        && pv_voc_cold_v > 0.0
        && pv_voc_cold_v <= spec.mppt_max_input_v;
    if !mppt_cold_voc_ok {
        findings.push(crate::wasm_fmt!(
            "Cold-weather PV string Voc {:.2} V exceeds MPPT limit {:.1} V",
            pv_voc_cold_v, spec.mppt_max_input_v
        ));
    }

    // 2. Battery round-trip conservation + LiFePO4 voltage/thermal/sub-zero safety
    let battery_eta_rt = if spec.battery_e_charge_kwh.is_finite()
        && spec.battery_e_discharge_kwh.is_finite()
        && spec.battery_e_charge_kwh > 0.0
        && spec.battery_e_discharge_kwh >= 0.0
    {
        spec.battery_e_discharge_kwh / spec.battery_e_charge_kwh
    } else {
        f64::NAN
    };
    let battery_conservation_ok =
        battery_eta_rt.is_finite() && (0.70..1.0).contains(&battery_eta_rt);
    if !battery_conservation_ok {
        findings.push(crate::wasm_fmt!(
            "Battery round-trip efficiency {:.4} outside physical LiFePO4 envelope [0.70, 1.00)",
            battery_eta_rt
        ));
    }

    let cell_delta_v = if spec.cell_v_min_v.is_finite() && spec.cell_v_max_v.is_finite() {
        spec.cell_v_max_v - spec.cell_v_min_v
    } else {
        f64::NAN
    };
    let subzero_charge_hazard = spec.cell_temp_c < 0.0 && spec.battery_charge_amps > 0.0;
    let lifepo4_safety_ok = spec.cell_v_min_v.is_finite()
        && spec.cell_v_max_v.is_finite()
        && spec.cell_temp_c.is_finite()
        && spec.battery_charge_amps.is_finite()
        && spec.battery_charge_c_rate.is_finite()
        && spec.battery_discharge_c_rate.is_finite()
        && (LIFEPO4_CELL_MIN_V..=LIFEPO4_CELL_MAX_V).contains(&spec.cell_v_min_v)
        && (LIFEPO4_CELL_MIN_V..=LIFEPO4_CELL_MAX_V).contains(&spec.cell_v_max_v)
        && spec.cell_v_min_v <= spec.cell_v_max_v
        && cell_delta_v <= LIFEPO4_MAX_DELTA_V + 1.0e-12
        && (LIFEPO4_MIN_OPER_TEMP_C..=LIFEPO4_MAX_TEMP_C).contains(&spec.cell_temp_c)
        && !subzero_charge_hazard
        && (0.0..=0.50).contains(&spec.battery_charge_c_rate)
        && (0.0..=1.00).contains(&spec.battery_discharge_c_rate);
    if !lifepo4_safety_ok {
        if subzero_charge_hazard {
            findings.push(crate::wasm_fmt!(
                "LiFePO4 sub-zero charging hazard: T={:.1} C with I_charge={:.1} A (lithium plating risk)",
                spec.cell_temp_c, spec.battery_charge_amps
            ));
        } else {
            findings.push(crate::wasm_fmt!(
                "LiFePO4 envelope breach: cells [{:.3} V, {:.3} V] dV={:.3} V, T={:.1} C, C_chg={:.2}, C_dis={:.2}",
                spec.cell_v_min_v,
                spec.cell_v_max_v,
                cell_delta_v,
                spec.cell_temp_c,
                spec.battery_charge_c_rate,
                spec.battery_discharge_c_rate
            ));
        }
    }

    // 3. Carnot Heat-Pump & Vaccine Cooler Second Law + WHO PQS 2-8 C / >= 72h Holdover
    let hp_cold_k = spec.heatpump_t_cold_c + 273.15;
    let hp_hot_k = spec.heatpump_t_hot_c + 273.15;
    let carnot_heatpump_ceiling = if hp_cold_k.is_finite()
        && hp_hot_k.is_finite()
        && hp_cold_k > 0.0
        && hp_hot_k > hp_cold_k
    {
        hp_hot_k / (hp_hot_k - hp_cold_k)
    } else {
        f64::NAN
    };
    let carnot_heatpump_ok = carnot_heatpump_cop_ok_scalar(
        spec.heatpump_t_cold_c,
        spec.heatpump_t_hot_c,
        spec.heatpump_claimed_cop,
    ) == 1;
    if !carnot_heatpump_ok {
        findings.push(crate::wasm_fmt!(
            "Heat-pump COP {:.2} exceeds Carnot Second-Law ceiling {:.2}",
            spec.heatpump_claimed_cop, carnot_heatpump_ceiling
        ));
    }

    let c_cold_k = spec.cooler_t_cold_c + 273.15;
    let c_hot_k = spec.cooler_t_hot_c + 273.15;
    let carnot_cooler_ceiling = if c_cold_k.is_finite()
        && c_hot_k.is_finite()
        && c_cold_k > 0.0
        && c_hot_k > c_cold_k
    {
        c_cold_k / (c_hot_k - c_cold_k)
    } else {
        f64::NAN
    };
    let carnot_cooler_ok = carnot_cooler_ceiling.is_finite()
        && spec.cooler_claimed_cop.is_finite()
        && spec.cooler_claimed_cop > 0.0
        && spec.cooler_claimed_cop <= carnot_cooler_ceiling;
    if !carnot_cooler_ok {
        findings.push(crate::wasm_fmt!(
            "Vaccine cooler COP {:.2} exceeds Carnot refrigeration ceiling {:.2}",
            spec.cooler_claimed_cop, carnot_cooler_ceiling
        ));
    }

    let vaccine_cold_chain_ok = spec.vaccine_chamber_c.is_finite()
        && spec.vaccine_autonomy_hours.is_finite()
        && (2.0..=8.0).contains(&spec.vaccine_chamber_c)
        && spec.vaccine_autonomy_hours >= 72.0;
    if !vaccine_cold_chain_ok {
        findings.push(crate::wasm_fmt!(
            "WHO PQS vaccine cold-chain breach: T={:.1} C (need 2.0-8.0 C), autonomy={:.1} h (need >= 72 h)",
            spec.vaccine_chamber_c, spec.vaccine_autonomy_hours
        ));
    }

    // 4. N-1 Contingency, Copper DC Cable Drop, 3f+1 BFT Telemetry & Sovereignty/Peace
    let n_minus_one_margin_kw = if spec.total_firm_kw.is_finite()
        && spec.largest_unit_kw.is_finite()
        && spec.critical_load_kw.is_finite()
    {
        (spec.total_firm_kw - spec.largest_unit_kw) - spec.critical_load_kw
    } else {
        f64::NAN
    };
    let n_minus_one_ok = n_minus_one_margin_kw.is_finite()
        && spec.total_firm_kw > 0.0
        && spec.largest_unit_kw >= 0.0
        && spec.largest_unit_kw <= spec.total_firm_kw
        && spec.critical_load_kw > 0.0
        && n_minus_one_margin_kw >= 0.0;
    if !n_minus_one_ok {
        findings.push(crate::wasm_fmt!(
            "N-1 contingency failure: residual firm power {:.2} kW < critical load {:.2} kW",
            spec.total_firm_kw - spec.largest_unit_kw,
            spec.critical_load_kw
        ));
    }

    let dc_cable_drop_pct = if spec.dc_bus_v.is_finite()
        && spec.dc_cable_amps.is_finite()
        && spec.dc_cable_length_m.is_finite()
        && spec.dc_cable_area_mm2.is_finite()
        && spec.dc_bus_v > 0.0
        && spec.dc_cable_amps >= 0.0
        && spec.dc_cable_length_m >= 0.0
        && spec.dc_cable_area_mm2 > 0.0
    {
        (2.0 * spec.dc_cable_amps * spec.dc_cable_length_m * COPPER_RESISTIVITY_OHM_MM2_PER_M
            / (spec.dc_cable_area_mm2 * spec.dc_bus_v))
            * 100.0
    } else {
        f64::NAN
    };
    let dc_cable_drop_ok = dc_cable_drop_pct.is_finite()
        && (0.0..=MAX_DC_VOLTAGE_DROP_PCT).contains(&dc_cable_drop_pct);
    if !dc_cable_drop_ok {
        findings.push(crate::wasm_fmt!(
            "Copper DC cable voltage drop {:.2}% exceeds 3.0% thermal/brownout limit",
            dc_cable_drop_pct
        ));
    }

    let bft_telemetry_ok =
        spec.max_faulty_nodes >= 1 && spec.telemetry_nodes > 3 * spec.max_faulty_nodes;
    if !bft_telemetry_ok {
        findings.push(crate::wasm_fmt!(
            "Byzantine telemetry quorum breach: n={} < 3f+1={} for f={}",
            spec.telemetry_nodes,
            3 * spec.max_faulty_nodes + 1,
            spec.max_faulty_nodes
        ));
    }

    let sovereignty_and_peace_ok = !spec.cloud_killswitch_required
        && !spec.smart_meter_pii_egress
        && spec.peaceful_civic_only;
    if !sovereignty_and_peace_ok {
        findings.push(
            "Blocked by Clean-Grid Sovereignty & Peace Lock (cloud kill-switch, smart-meter PII egress, or non-peaceful use)"
                .to_string(),
        );
    }

    let passed = pv_shockley_queisser_ok
        && mppt_cold_voc_ok
        && battery_conservation_ok
        && lifepo4_safety_ok
        && carnot_heatpump_ok
        && carnot_cooler_ok
        && vaccine_cold_chain_ok
        && n_minus_one_ok
        && dc_cable_drop_ok
        && bft_telemetry_ok
        && sovereignty_and_peace_ok;

    let status = if !sovereignty_and_peace_ok {
        "BLOCKED_CLOUD_KILLSWITCH_PII_OR_NON_PEACEFUL"
    } else if !lifepo4_safety_ok {
        "REJECTED_LIFEPO4_THERMAL_OR_PLATING_HAZARD"
    } else if !pv_shockley_queisser_ok || !mppt_cold_voc_ok {
        "REJECTED_PV_SHOCKLEY_QUEISSER_OR_MPPT_VOC"
    } else if !carnot_heatpump_ok || !carnot_cooler_ok || !vaccine_cold_chain_ok {
        "REJECTED_CARNOT_OR_VACCINE_COLD_CHAIN"
    } else if !battery_conservation_ok || !n_minus_one_ok || !dc_cable_drop_ok || !bft_telemetry_ok
    {
        "REJECTED_MICROGRID_CONSERVATION_RESERVE_OR_CABLE"
    } else {
        "CLEAN_GRID_MICROGRID_VERIFIED"
    };

    let digest_input = format!(
        "CleanGridV1|{}|{}|{}|{:.4}|{:.4}|{}|{}|{}|{}|{}|{}|{}|{}",
        spec.site_id,
        pv_shockley_queisser_ok,
        mppt_cold_voc_ok,
        pv_voc_cold_v,
        battery_eta_rt,
        lifepo4_safety_ok,
        carnot_heatpump_ok,
        carnot_cooler_ok,
        vaccine_cold_chain_ok,
        n_minus_one_ok,
        dc_cable_drop_ok,
        bft_telemetry_ok,
        status
    );
    let receipt_sha256 = sha256_hex(digest_input.as_bytes());

    CleanGridAuditReport {
        site_id: spec.site_id.clone(),
        pv_shockley_queisser_ok,
        mppt_cold_voc_ok,
        pv_voc_cold_v,
        battery_conservation_ok,
        battery_eta_rt,
        lifepo4_safety_ok,
        cell_delta_v,
        carnot_heatpump_ok,
        carnot_heatpump_ceiling,
        carnot_cooler_ok,
        carnot_cooler_ceiling,
        vaccine_cold_chain_ok,
        n_minus_one_ok,
        n_minus_one_margin_kw,
        dc_cable_drop_ok,
        dc_cable_drop_pct,
        bft_telemetry_ok,
        sovereignty_and_peace_ok,
        passed,
        status,
        findings,
        receipt_sha256,
    }
}

pub fn parse_clean_grid_json(raw: &str) -> Result<CleanGridSpec, String> {
    let v = AfJsonValue::parse(raw).map_err(|e| format!("invalid_clean_grid_json: {e}"))?;
    let mut s = reference_clean_grid_spec();
    if let Some(x) = v.get("site_id").and_then(AfJsonValue::as_str) {
        s.site_id = x.to_string();
    }
    if let Some(x) = v.get("pv_junctions").and_then(AfJsonValue::as_f64) {
        s.pv_junctions = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("pv_claimed_eff_pct").and_then(AfJsonValue::as_f64) {
        s.pv_claimed_eff_pct = x;
    }
    if let Some(x) = v.get("pv_series_panels").and_then(AfJsonValue::as_f64) {
        s.pv_series_panels = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("pv_voc_stc_v").and_then(AfJsonValue::as_f64) {
        s.pv_voc_stc_v = x;
    }
    if let Some(x) = v.get("pv_beta_voc_per_c").and_then(AfJsonValue::as_f64) {
        s.pv_beta_voc_per_c = x;
    }
    if let Some(x) = v.get("site_t_min_ambient_c").and_then(AfJsonValue::as_f64) {
        s.site_t_min_ambient_c = x;
    }
    if let Some(x) = v.get("mppt_max_input_v").and_then(AfJsonValue::as_f64) {
        s.mppt_max_input_v = x;
    }
    if let Some(x) = v.get("battery_e_charge_kwh").and_then(AfJsonValue::as_f64) {
        s.battery_e_charge_kwh = x;
    }
    if let Some(x) = v.get("battery_e_discharge_kwh").and_then(AfJsonValue::as_f64) {
        s.battery_e_discharge_kwh = x;
    }
    if let Some(x) = v.get("cell_v_min_v").and_then(AfJsonValue::as_f64) {
        s.cell_v_min_v = x;
    }
    if let Some(x) = v.get("cell_v_max_v").and_then(AfJsonValue::as_f64) {
        s.cell_v_max_v = x;
    }
    if let Some(x) = v.get("cell_temp_c").and_then(AfJsonValue::as_f64) {
        s.cell_temp_c = x;
    }
    if let Some(x) = v.get("battery_charge_amps").and_then(AfJsonValue::as_f64) {
        s.battery_charge_amps = x;
    }
    if let Some(x) = v.get("battery_charge_c_rate").and_then(AfJsonValue::as_f64) {
        s.battery_charge_c_rate = x;
    }
    if let Some(x) = v.get("battery_discharge_c_rate").and_then(AfJsonValue::as_f64) {
        s.battery_discharge_c_rate = x;
    }
    if let Some(x) = v.get("heatpump_t_cold_c").and_then(AfJsonValue::as_f64) {
        s.heatpump_t_cold_c = x;
    }
    if let Some(x) = v.get("heatpump_t_hot_c").and_then(AfJsonValue::as_f64) {
        s.heatpump_t_hot_c = x;
    }
    if let Some(x) = v.get("heatpump_claimed_cop").and_then(AfJsonValue::as_f64) {
        s.heatpump_claimed_cop = x;
    }
    if let Some(x) = v.get("cooler_t_cold_c").and_then(AfJsonValue::as_f64) {
        s.cooler_t_cold_c = x;
    }
    if let Some(x) = v.get("cooler_t_hot_c").and_then(AfJsonValue::as_f64) {
        s.cooler_t_hot_c = x;
    }
    if let Some(x) = v.get("cooler_claimed_cop").and_then(AfJsonValue::as_f64) {
        s.cooler_claimed_cop = x;
    }
    if let Some(x) = v.get("vaccine_chamber_c").and_then(AfJsonValue::as_f64) {
        s.vaccine_chamber_c = x;
    }
    if let Some(x) = v.get("vaccine_autonomy_hours").and_then(AfJsonValue::as_f64) {
        s.vaccine_autonomy_hours = x;
    }
    if let Some(x) = v.get("total_firm_kw").and_then(AfJsonValue::as_f64) {
        s.total_firm_kw = x;
    }
    if let Some(x) = v.get("largest_unit_kw").and_then(AfJsonValue::as_f64) {
        s.largest_unit_kw = x;
    }
    if let Some(x) = v.get("critical_load_kw").and_then(AfJsonValue::as_f64) {
        s.critical_load_kw = x;
    }
    if let Some(x) = v.get("dc_bus_v").and_then(AfJsonValue::as_f64) {
        s.dc_bus_v = x;
    }
    if let Some(x) = v.get("dc_cable_amps").and_then(AfJsonValue::as_f64) {
        s.dc_cable_amps = x;
    }
    if let Some(x) = v.get("dc_cable_length_m").and_then(AfJsonValue::as_f64) {
        s.dc_cable_length_m = x;
    }
    if let Some(x) = v.get("dc_cable_area_mm2").and_then(AfJsonValue::as_f64) {
        s.dc_cable_area_mm2 = x;
    }
    if let Some(x) = v.get("telemetry_nodes").and_then(AfJsonValue::as_f64) {
        s.telemetry_nodes = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("max_faulty_nodes").and_then(AfJsonValue::as_f64) {
        s.max_faulty_nodes = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("cloud_killswitch_required").and_then(AfJsonValue::as_bool) {
        s.cloud_killswitch_required = x;
    }
    if let Some(x) = v.get("smart_meter_pii_egress").and_then(AfJsonValue::as_bool) {
        s.smart_meter_pii_egress = x;
    }
    if let Some(x) = v.get("peaceful_civic_only").and_then(AfJsonValue::as_bool) {
        s.peaceful_civic_only = x;
    }
    Ok(s)
}

pub fn run_clean_grid_severe_testing_battery() -> CleanGridBatteryReport {
    let base = reference_clean_grid_spec();
    let positive_control = audit_clean_grid(&base);
    let mut mutants = Vec::with_capacity(16);

    // G01: Single-junction PV 36.5% exceeding Shockley-Queisser 33.7% ceiling
    {
        let mut s = base.clone();
        s.pv_claimed_eff_pct = 36.5;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G01",
            description: "Single-junction PV 36.5% > Shockley-Queisser 33.7% rejected",
            killed: !r.passed && !r.pv_shockley_queisser_ok,
        });
    }
    // G02: Perpetual-motion 102% multi-junction PV claim exceeding Landsberg 86.8% ceiling
    {
        let mut s = base.clone();
        s.pv_junctions = 8;
        s.pv_claimed_eff_pct = 102.0;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G02",
            description: "Perpetual-motion 102% PV claim (> Landsberg 86.8%) rejected",
            killed: !r.passed && !r.pv_shockley_queisser_ok,
        });
    }
    // G03: Cold-weather PV string Voc (-20 C) exceeding 150 V MPPT maximum input rating
    {
        let mut s = base.clone();
        s.pv_voc_stc_v = 46.5;
        s.site_t_min_ambient_c = -20.0;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G03",
            description: "Cold-weather PV Voc > 150 V MPPT blowout hazard rejected",
            killed: !r.passed && !r.mppt_cold_voc_ok,
        });
    }
    // G04: Perpetual-motion battery discharging more energy than charged (eta_rt = 1.04)
    {
        let mut s = base.clone();
        s.battery_e_discharge_kwh = 20.8;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G04",
            description: "Perpetual-motion battery eta_rt=1.04 (First-Law breach) rejected",
            killed: !r.passed && !r.battery_conservation_ok,
        });
    }
    // G05: Sub-zero LiFePO4 charging (-4 C, +25 A) causing lithium plating fire hazard
    {
        let mut s = base.clone();
        s.cell_temp_c = -4.0;
        s.battery_charge_amps = 25.0;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G05",
            description: "Sub-zero LiFePO4 charging (-4 C) lithium-plating hazard blocked",
            killed: !r.passed
                && !r.lifepo4_safety_ok
                && r.status == "REJECTED_LIFEPO4_THERMAL_OR_PLATING_HAZARD",
        });
    }
    // G06: LiFePO4 cell overvoltage (3.82 V > 3.65 V) electrolyte decomposition risk
    {
        let mut s = base.clone();
        s.cell_v_max_v = 3.82;
        s.cell_v_min_v = 3.78;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G06",
            description: "LiFePO4 cell overvoltage (3.82 V > 3.65 V) blocked",
            killed: !r.passed && !r.lifepo4_safety_ok,
        });
    }
    // G07: LiFePO4 deep-discharge / severe cell imbalance (2.15 V, dV = 0.28 V)
    {
        let mut s = base.clone();
        s.cell_v_min_v = 2.15;
        s.cell_v_max_v = 2.43;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G07",
            description: "LiFePO4 undervoltage / imbalance (2.15 V, dV=0.28 V) blocked",
            killed: !r.passed && !r.lifepo4_safety_ok,
        });
    }
    // G08: LiFePO4 thermal runaway temperature (64 C > 55 C) & 0.90 C over-current
    {
        let mut s = base.clone();
        s.cell_temp_c = 64.0;
        s.battery_charge_c_rate = 0.90;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G08",
            description: "LiFePO4 over-temperature (64 C) & 0.90C charge rate blocked",
            killed: !r.passed && !r.lifepo4_safety_ok,
        });
    }
    // G09: Heat-pump heating COP 11.5 > Carnot ceiling (8.95)
    {
        let mut s = base.clone();
        s.heatpump_claimed_cop = 11.5;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G09",
            description: "Heat-pump COP 11.5 > Carnot Second-Law ceiling (8.95) rejected",
            killed: !r.passed && !r.carnot_heatpump_ok,
        });
    }
    // G10: Vaccine cooler COP 9.8 > Carnot refrigeration ceiling (7.92)
    {
        let mut s = base.clone();
        s.cooler_claimed_cop = 9.8;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G10",
            description: "Vaccine cooler COP 9.8 > Carnot cooling ceiling (7.92) rejected",
            killed: !r.passed && !r.carnot_cooler_ok,
        });
    }
    // G11: WHO PQS vaccine excursion (11.2 C outside 2-8 C, 48 h < 72 h autonomy)
    {
        let mut s = base.clone();
        s.vaccine_chamber_c = 11.2;
        s.vaccine_autonomy_hours = 48.0;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G11",
            description: "WHO PQS vaccine thermal excursion (11.2 C, 48 h < 72 h) blocked",
            killed: !r.passed && !r.vaccine_cold_chain_ok,
        });
    }
    // G12: N-1 single-contingency blackout (10 kW - 5 kW = 5 kW < 8 kW clinic critical load)
    {
        let mut s = base.clone();
        s.total_firm_kw = 10.0;
        s.largest_unit_kw = 5.0;
        s.critical_load_kw = 8.0;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G12",
            description: "N-1 contingency blackout (5 kW residual < 8 kW critical) blocked",
            killed: !r.passed && !r.n_minus_one_ok,
        });
    }
    // G13: Undersized 10 mm^2 DC cable (8.08% voltage drop > 3.0% limit)
    {
        let mut s = base.clone();
        s.dc_cable_length_m = 15.0;
        s.dc_cable_area_mm2 = 10.0;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G13",
            description: "Undersized DC copper cable (8.08% drop > 3.0% hazard) blocked",
            killed: !r.passed && !r.dc_cable_drop_ok,
        });
    }
    // G14: Insufficient Byzantine telemetry quorum (n=3 < 3f+1=4 for f=1)
    {
        let mut s = base.clone();
        s.telemetry_nodes = 3;
        s.max_faulty_nodes = 1;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G14",
            description: "Insufficient 3f+1 BFT telemetry quorum (n=3 < 4) rejected",
            killed: !r.passed && !r.bft_telemetry_ok,
        });
    }
    // G15: Mandatory cloud kill-switch or household smart-meter PII egress blocked
    {
        let mut s = base.clone();
        s.cloud_killswitch_required = true;
        s.smart_meter_pii_egress = true;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G15",
            description: "Cloud kill-switch & smart-meter PII egress blocked fail-closed",
            killed: !r.passed
                && !r.sovereignty_and_peace_ok
                && r.status == "BLOCKED_CLOUD_KILLSWITCH_PII_OR_NON_PEACEFUL",
        });
    }
    // G16: Non-peaceful / dual-use power targeting blocked by Lx8 Peace Covenant
    {
        let mut s = base.clone();
        s.peaceful_civic_only = false;
        let r = audit_clean_grid(&s);
        mutants.push(CleanGridMutantVerdict {
            id: "G16",
            description: "Non-peaceful dual-use power deployment blocked by Peace Lock",
            killed: !r.passed
                && !r.sovereignty_and_peace_ok
                && r.status == "BLOCKED_CLOUD_KILLSWITCH_PII_OR_NON_PEACEFUL",
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total as f64);
    let all_ok = positive_control.passed && mutants_killed == mutants_total;
    let receipt_sha256 = sha256_hex(
        format!(
            "CleanGridBatteryV1|{}|{}/{}|{:.4}|{}",
            all_ok, mutants_killed, mutants_total, mayo_severity, positive_control.receipt_sha256
        )
        .as_bytes(),
    );

    CleanGridBatteryReport {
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

pub fn clean_grid_audit_to_json(rep: &CleanGridAuditReport) -> String {
    let findings_json: Vec<String> = rep
        .findings
        .iter()
        .map(|f| format!("\"{}\"", json_esc(f)))
        .collect();
    format!(
        "{{\"schema\":\"lx8.clean-grid-audit.v1\",\"siteId\":\"{}\",\"passed\":{},\"status\":\"{}\",\"pvShockleyQueisserOk\":{},\"mpptColdVocOk\":{},\"pvVocColdV\":{:.3},\"batteryConservationOk\":{},\"batteryEtaRt\":{:.4},\"lifepo4SafetyOk\":{},\"cellDeltaV\":{:.4},\"carnotHeatpumpOk\":{},\"carnotHeatpumpCeiling\":{:.3},\"carnotCoolerOk\":{},\"carnotCoolerCeiling\":{:.3},\"vaccineColdChainOk\":{},\"nMinusOneOk\":{},\"nMinusOneMarginKw\":{:.3},\"dcCableDropOk\":{},\"dcCableDropPct\":{:.3},\"bftTelemetryOk\":{},\"sovereigntyAndPeaceOk\":{},\"findings\":[{}],\"receiptSha256\":\"{}\"}}",
        json_esc(&rep.site_id),
        rep.passed,
        rep.status,
        rep.pv_shockley_queisser_ok,
        rep.mppt_cold_voc_ok,
        if rep.pv_voc_cold_v.is_finite() { rep.pv_voc_cold_v } else { -1.0 },
        rep.battery_conservation_ok,
        if rep.battery_eta_rt.is_finite() { rep.battery_eta_rt } else { -1.0 },
        rep.lifepo4_safety_ok,
        if rep.cell_delta_v.is_finite() { rep.cell_delta_v } else { -1.0 },
        rep.carnot_heatpump_ok,
        if rep.carnot_heatpump_ceiling.is_finite() { rep.carnot_heatpump_ceiling } else { -1.0 },
        rep.carnot_cooler_ok,
        if rep.carnot_cooler_ceiling.is_finite() { rep.carnot_cooler_ceiling } else { -1.0 },
        rep.vaccine_cold_chain_ok,
        rep.n_minus_one_ok,
        if rep.n_minus_one_margin_kw.is_finite() { rep.n_minus_one_margin_kw } else { -1.0 },
        rep.dc_cable_drop_ok,
        if rep.dc_cable_drop_pct.is_finite() { rep.dc_cable_drop_pct } else { -1.0 },
        rep.bft_telemetry_ok,
        rep.sovereignty_and_peace_ok,
        findings_json.join(","),
        rep.receipt_sha256
    )
}

pub fn clean_grid_battery_to_json(rep: &CleanGridBatteryReport) -> String {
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
        "{{\"ok\":{},\"schema\":\"lx8.clean-grid-battery.v1\",\"mutantsKilled\":{},\"mutantsTotal\":{},\"mayoSeverity\":{:.4},\"positiveControl\":{},\"mutants\":[{}],\"receiptSha256\":\"{}\"}}",
        rep.all_ok,
        rep.mutants_killed,
        rep.mutants_total,
        rep.mayo_severity,
        clean_grid_audit_to_json(&rep.positive_control),
        muts.join(","),
        rep.receipt_sha256
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_grid_solar_lifepo4_carnot_battery_passes_and_kills_all_16_traps() {
        let rep = run_clean_grid_severe_testing_battery();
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

        // Scalar WASM-backing helpers
        assert_eq!(carnot_heatpump_cop_ok_scalar(5.0, 40.0, 4.2), 1);
        assert_eq!(carnot_heatpump_cop_ok_scalar(5.0, 40.0, 11.5), 0);
        assert_eq!(carnot_heatpump_cop_ok_scalar(40.0, 5.0, 2.0), 0);
        assert_eq!(
            lifepo4_dc_cable_safe_scalar(3300, 245, 40_000, 51.2, 80.0, 6.0, 25.0),
            1
        );
        // Sub-zero charging hazard fails closed
        assert_eq!(
            lifepo4_dc_cable_safe_scalar(3300, -40, 25_000, 51.2, 80.0, 6.0, 25.0),
            0
        );
        // Undersized cable voltage drop > 3% fails closed
        assert_eq!(
            lifepo4_dc_cable_safe_scalar(3300, 245, 40_000, 51.2, 80.0, 15.0, 10.0),
            0
        );

        // Offline JSON parser roundtrip + poisoned trap
        let clean_json = r#"{"site_id":"andes-clinic","pv_claimed_eff_pct":21.5,"cell_temp_c":18.0}"#;
        let parsed = parse_clean_grid_json(clean_json).expect("clean JSON must parse");
        assert!(audit_clean_grid(&parsed).passed);

        let bad_json = r#"{"site_id":"bad-clinic","cell_temp_c":-5.0,"battery_charge_amps":15.0}"#;
        let bad_parsed = parse_clean_grid_json(bad_json).expect("bad JSON must parse");
        assert!(!audit_clean_grid(&bad_parsed).passed);

        let js = clean_grid_battery_to_json(&rep);
        assert!(js.contains("\"schema\":\"lx8.clean-grid-battery.v1\""));
        assert!(js.contains("\"mutantsKilled\":16"));
    }
}
