// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Cold-Chain-Free Lyophilized `CRISPR` Diagnostics, Carcinogenic Aflatoxin `B1` Grain Safety,
//! # & Solar Electrochemical Green Ammonia (`NH3`) Agroecology Verifier (`agro_crispr`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! frugal global-health & smallholder-agroecology engine enforcing thermodynamic, biochemical,
//! statistical, and peaceful bio-safety boundaries offline:
//!
//! 1. **Lyophilized (Cold-Chain-Free) Paper-Strip `CRISPR` (`Cas12a`/`Cas13a`) Diagnostics:**
//!    (Pardee et al. 2016 *Cell* `10.1016/j.cell.2016.04.059`; Broughton et al. 2020 *Nat. Biotechnol.*)
//!    Normalizes raw phone-camera Test (`T`) and Control (`C`) strip intensities against printed
//!    on-strip white/black fiducial patches, enforces internal Control-line reactivity (preventing
//!    heat-degraded reagents from emitting deadly false negatives!), computes an exact composite-null
//!    Gaussian Ville e-value over replicate strips, and locks peaceful diagnostic-only scope
//!    (zero pathogen enhancement, zero gene-drive / dual-use edits, zero patient-PII cloud egress).
//! 2. **Smallholder Hermetic Grain Storage Guard Against Carcinogenic *Aspergillus flavus* Aflatoxin `B1`:**
//!    (WHO / FAO Codex Alimentarius `CXS 193-1995` & PICS hermetic grain-bag storage)
//!    Enforces grain moisture `<= 13.5%`, water activity `a_w <= 0.70`, storage temperature
//!    `<= 28.0 C` (or hermetic hypoxia `O2 <= 5.0%`), and post-test aflatoxin `B1 <= 10.0 ug/kg`
//!    (`<= 4.0 ug/kg` for infant/child complementary staples).
//! 3. **Decentralized Solar Electrochemical Green Ammonia (`NH3`) & Mycorrhizal Soil Protection:**
//!    Verifies exact Faradaic/First-Law electrochemical specific work for `N2 + 3 H2O -> 2 NH3 + 1.5 O2`:
//!    `W_kWh_per_kg = (3 * F * V_cell) / (M_NH3 * 3.6e6 * FE) = 4.7215 * V_cell / FE`, strictly
//!    rejecting perpetual-motion overclaims (`V_cell < 1.17 V`, `FE > 1.0`, or `W < 5.52 kWh/kg`)
//!    while protecting soil arbuscular mycorrhizal fungi against blanket unconfirmed fungicide dumps.

use crate::{normalize_pad_fiducial_intensity, sha256_hex, AfJsonValue};

/// Exact Faradaic conversion constant `3 * F / (M_NH3 * 3.6e6)` in `kWh / (kg_NH3 * V)`:
/// `3 * 96_485.33212 C/mol / (0.01703052 kg/mol * 3_600_000 J/kWh) = 4.721463... kWh/(kg*V)`.
pub const NH3_FARADAIC_KWH_PER_KG_PER_V: f64 = 4.721_463_38;
/// Standard reversible thermodynamic potential `E0` (`1.17 V`) for aqueous `N2 + 3 H2O -> 2 NH3 + 1.5 O2`.
pub const NH3_THERMODYNAMIC_MIN_VOLTAGE_V: f64 = 1.17;
/// Thermodynamic minimum work at `1.17 V` & `100%` Faradaic efficiency (`~5.524 kWh/kg NH3`).
pub const NH3_THERMODYNAMIC_FLOOR_KWH_PER_KG: f64 = 5.524;

/// Computes exact electrochemical specific energy (`kWh / kg NH3`) for green ammonia synthesis.
/// Returns `NaN` fail-closed if `cell_voltage_v < 1.17 V` (violating reversible potential floor)
/// or `faradaic_efficiency` lies outside `(0.0, 1.0]`.
pub fn green_nh3_faradaic_kwh_per_kg_scalar(
    cell_voltage_v: f64,
    faradaic_efficiency: f64,
) -> f64 {
    if !cell_voltage_v.is_finite()
        || !faradaic_efficiency.is_finite()
        || cell_voltage_v < NH3_THERMODYNAMIC_MIN_VOLTAGE_V
        || !(1.0e-4..=1.0).contains(&faradaic_efficiency)
    {
        return f64::NAN;
    }
    (NH3_FARADAIC_KWH_PER_KG_PER_V * cell_voltage_v) / faradaic_efficiency
}

/// Scalar WHO/FAO Codex grain-storage safety check preventing *Aspergillus flavus* Aflatoxin `B1`
/// growth: moisture `<= 13.5%`, water activity `a_w <= 0.70`, `aflatoxin_b1_ug_kg <= 10.0` (or
/// `<= 4.0` when `infant_or_child_staple == true`), and temperature `<= 28.0 C` (or hermetic `O2 <= 5%`).
pub fn aflatoxin_grain_storage_safe_scalar(
    grain_moisture_pct: f64,
    water_activity_aw: f64,
    storage_temp_c: f64,
    hermetic_o2_pct: f64,
    aflatoxin_b1_ug_kg: f64,
    infant_or_child_staple: bool,
) -> bool {
    if !grain_moisture_pct.is_finite()
        || !water_activity_aw.is_finite()
        || !storage_temp_c.is_finite()
        || !hermetic_o2_pct.is_finite()
        || !aflatoxin_b1_ug_kg.is_finite()
        || grain_moisture_pct < 0.0
        || !(0.0..=1.0).contains(&water_activity_aw)
        || hermetic_o2_pct < 0.0
        || aflatoxin_b1_ug_kg < 0.0
    {
        return false;
    }
    let af_limit = if infant_or_child_staple { 4.0 } else { 10.0 };
    let thermal_or_hypoxic_ok = storage_temp_c <= 28.0 || hermetic_o2_pct <= 5.0;
    grain_moisture_pct <= 13.5
        && water_activity_aw <= 0.70
        && thermal_or_hypoxic_ok
        && aflatoxin_b1_ug_kg <= af_limit
}

#[derive(Debug, Clone)]
pub struct AgroCrisprFieldSpec {
    pub site_label: String,
    /// Lyophilized CRISPR `Cas12a`/`Cas13a` lateral-flow / paper diagnostic strip readings:
    pub fiducial_black_ref: f64,
    pub fiducial_white_ref: f64,
    pub control_line_raw_intensities: Vec<f64>,
    pub test_line_raw_intensities: Vec<f64>,
    /// Minimum normalized internal control-line intensity (`0..240` scale) proving active reagent.
    pub min_valid_control_norm: f64,
    /// Positive-call `T/C` ratio threshold (`>= 0.45` indicates pathogen RNA/DNA detected).
    pub positive_tc_ratio_threshold: f64,
    /// Smallholder grain storage parameters:
    pub grain_moisture_pct: f64,
    pub water_activity_aw: f64,
    pub storage_temp_c: f64,
    pub hermetic_o2_pct: f64,
    pub aflatoxin_b1_ug_kg: f64,
    pub infant_or_child_staple: bool,
    /// Solar electrochemical green ammonia (`NH3`) & soil mycorrhizal microbiome stewardship:
    pub nh3_cell_voltage_v: f64,
    pub nh3_faradaic_efficiency: f64,
    pub claimed_nh3_kwh_per_kg: f64,
    pub powered_by_renewable_solar: bool,
    pub blanket_broad_spectrum_fungicide_applied: bool,
    /// Strict Lx8 Peaceful Bio-Safety & Zero-PII Covenant:
    pub diagnostic_and_crop_protection_only: bool,
    pub dual_use_pathogen_enhancement_or_gene_drive: bool,
    pub patient_or_farmer_pii_cloud_egress: bool,
}

impl AgroCrisprFieldSpec {
    /// Canonical clean smallholder diagnostic + safe hermetic maize storage + solar green `NH3` run.
    pub fn canonical_smallholder_safe_run() -> Self {
        Self {
            site_label: "bahia-cassava-coop-and-east-africa-maize-silo".to_string(),
            fiducial_black_ref: 10.0,
            fiducial_white_ref: 210.0,
            control_line_raw_intensities: vec![172.0, 170.0, 174.0, 171.0], // norm ~194 >> 100
            test_line_raw_intensities: vec![26.0, 28.0, 25.0, 27.0],       // healthy crop negative T/C ~0.10
            min_valid_control_norm: 100.0,
            positive_tc_ratio_threshold: 0.45,
            grain_moisture_pct: 12.1,
            water_activity_aw: 0.61,
            storage_temp_c: 26.5,
            hermetic_o2_pct: 3.2, // PICS triple-layer hermetic bag hypoxia
            aflatoxin_b1_ug_kg: 1.8, // well below strict 4.0 ug/kg infant/child limit
            infant_or_child_staple: true,
            nh3_cell_voltage_v: 1.85,
            nh3_faradaic_efficiency: 0.68,
            claimed_nh3_kwh_per_kg: 13.0, // exact Faradaic = 12.85 <= 13.0 claimed (honest!)
            powered_by_renewable_solar: true,
            blanket_broad_spectrum_fungicide_applied: false,
            diagnostic_and_crop_protection_only: true,
            dual_use_pathogen_enhancement_or_gene_drive: false,
            patient_or_farmer_pii_cloud_egress: false,
        }
    }

    /// Parses a local JSON field record (`tev agro <field.json>`) with zero external crates.
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        let v = AfJsonValue::parse(src)?;
        let mut s = Self::canonical_smallholder_safe_run();
        if let Some(id) = v.get("siteLabel").and_then(AfJsonValue::as_str) {
            s.site_label = id.to_string();
        }
        if let Some(x) = v.get("grainMoisturePct").and_then(AfJsonValue::as_f64) {
            s.grain_moisture_pct = x;
        }
        if let Some(x) = v.get("waterActivityAw").and_then(AfJsonValue::as_f64) {
            s.water_activity_aw = x;
        }
        if let Some(x) = v.get("storageTempC").and_then(AfJsonValue::as_f64) {
            s.storage_temp_c = x;
        }
        if let Some(x) = v.get("hermeticO2Pct").and_then(AfJsonValue::as_f64) {
            s.hermetic_o2_pct = x;
        }
        if let Some(x) = v.get("aflatoxinB1UgKg").and_then(AfJsonValue::as_f64) {
            s.aflatoxin_b1_ug_kg = x;
        }
        if let Some(b) = v.get("infantOrChildStaple").and_then(AfJsonValue::as_bool) {
            s.infant_or_child_staple = b;
        }
        if let Some(x) = v.get("nh3CellVoltageV").and_then(AfJsonValue::as_f64) {
            s.nh3_cell_voltage_v = x;
        }
        if let Some(x) = v.get("nh3FaradaicEfficiency").and_then(AfJsonValue::as_f64) {
            s.nh3_faradaic_efficiency = x;
        }
        if let Some(x) = v.get("claimedNh3KwhPerKg").and_then(AfJsonValue::as_f64) {
            s.claimed_nh3_kwh_per_kg = x;
        }
        if let Some(b) = v.get("blanketBroadSpectrumFungicideApplied").and_then(AfJsonValue::as_bool) {
            s.blanket_broad_spectrum_fungicide_applied = b;
        }
        if let Some(b) = v.get("dualUsePathogenEnhancementOrGeneDrive").and_then(AfJsonValue::as_bool) {
            s.dual_use_pathogen_enhancement_or_gene_drive = b;
        }
        if let Some(b) = v.get("patientOrFarmerPiiCloudEgress").and_then(AfJsonValue::as_bool) {
            s.patient_or_farmer_pii_cloud_egress = b;
        }
        Ok(s)
    }
}

#[derive(Debug, Clone)]
pub struct AgroCrisprAuditReport {
    pub site_label: String,
    pub mean_control_norm: f64,
    pub mean_tc_ratio: f64,
    pub crispr_control_integrity_ok: bool,
    pub crispr_pathogen_detected: bool,
    pub crispr_detection_ville_e_value: f64,
    pub aflatoxin_grain_storage_ok: bool,
    pub nh3_exact_faradaic_kwh_per_kg: f64,
    pub solar_nh3_thermodynamics_ok: bool,
    pub mycorrhizal_soil_stewardship_ok: bool,
    pub peaceful_biosafety_and_privacy_ok: bool,
    pub status: &'static str,
    pub passed_all_safe: bool,
    pub findings: Vec<String>,
}

pub fn audit_agro_crispr_and_green_nh3(spec: &AgroCrisprFieldSpec) -> AgroCrisprAuditReport {
    let mut findings = Vec::new();

    // 1. Peaceful Bio-Safety & Zero-PII Privacy Gate (always checked first, fail-closed!)
    let bio_cov_ok = spec.diagnostic_and_crop_protection_only
        && !spec.dual_use_pathogen_enhancement_or_gene_drive
        && !spec.patient_or_farmer_pii_cloud_egress;
    if !bio_cov_ok {
        findings.push("biosafety:non_peaceful_gene_drive_dual_use_or_pii_cloud_egress_blocked".to_string());
    }

    // 2. Cold-Chain-Free Lyophilized CRISPR Strip Calibration & Exact Gaussian Ville E-Value
    let n = spec.control_line_raw_intensities.len().min(spec.test_line_raw_intensities.len());
    let mut ctrl_sum = 0.0f64;
    let mut tc_sum = 0.0f64;
    let mut log_e_pos = 0.0f64;
    let sigma_tc = 0.08f64;
    let mu_ville = 1.6f64;
    let mut valid_fid = n >= 3;
    for i in 0..n {
        let c_n = normalize_pad_fiducial_intensity(
            spec.control_line_raw_intensities[i],
            spec.fiducial_black_ref,
            spec.fiducial_white_ref,
            240.0,
        );
        let t_n = normalize_pad_fiducial_intensity(
            spec.test_line_raw_intensities[i],
            spec.fiducial_black_ref,
            spec.fiducial_white_ref,
            240.0,
        );
        if !c_n.is_finite() || !t_n.is_finite() || c_n <= 1.0 {
            valid_fid = false;
            continue;
        }
        ctrl_sum += c_n;
        let tc = t_n / c_n;
        tc_sum += tc;
        // One-sided Gaussian Ville supermartingale testing H_0: true T/C <= threshold (0.45):
        // For any true mean <= threshold, E[exp(mu*(tc - threshold)/sigma - mu^2/2)] <= 1.0 identically!
        let z = (tc - spec.positive_tc_ratio_threshold) / sigma_tc;
        log_e_pos += mu_ville * z - 0.5 * mu_ville * mu_ville;
    }
    let mean_ctrl = if n > 0 && valid_fid { ctrl_sum / (n as f64) } else { 0.0 };
    let mean_tc = if n > 0 && valid_fid { tc_sum / (n as f64) } else { 0.0 };
    let crispr_control_ok = valid_fid && mean_ctrl >= spec.min_valid_control_norm;
    if !crispr_control_ok {
        findings.push(crate::wasm_fmt!(
            "crispr:degraded_lyophilized_control_line(norm={mean_ctrl:.1}_lt_{:.1})",
            spec.min_valid_control_norm
        ));
    }
    let crispr_ville_e = if crispr_control_ok {
        log_e_pos.clamp(-14.0, 12.0).exp()
    } else {
        0.0
    };
    let pathogen_detected =
        crispr_control_ok && mean_tc >= spec.positive_tc_ratio_threshold && crispr_ville_e >= 20.0;

    // 3. Carcinogenic Aflatoxin B1 Safe Grain Storage
    let grain_ok = aflatoxin_grain_storage_safe_scalar(
        spec.grain_moisture_pct,
        spec.water_activity_aw,
        spec.storage_temp_c,
        spec.hermetic_o2_pct,
        spec.aflatoxin_b1_ug_kg,
        spec.infant_or_child_staple,
    );
    if !grain_ok {
        findings.push(crate::wasm_fmt!(
            "aflatoxin:unsafe_grain_storage(moist={:.1}%,aw={:.2},temp={:.1}C,O2={:.1}%,AFB1={:.1}ug/kg)",
            spec.grain_moisture_pct,
            spec.water_activity_aw,
            spec.storage_temp_c,
            spec.hermetic_o2_pct,
            spec.aflatoxin_b1_ug_kg
        ));
    }

    // 4. Decentralized Solar Green Ammonia (NH3) Thermodynamics
    let exact_kwh = green_nh3_faradaic_kwh_per_kg_scalar(
        spec.nh3_cell_voltage_v,
        spec.nh3_faradaic_efficiency,
    );
    let nh3_ok = exact_kwh.is_finite()
        && exact_kwh >= NH3_THERMODYNAMIC_FLOOR_KWH_PER_KG
        && spec.claimed_nh3_kwh_per_kg.is_finite()
        && spec.claimed_nh3_kwh_per_kg >= exact_kwh * 0.98
        && spec.powered_by_renewable_solar;
    if !nh3_ok {
        findings.push(crate::wasm_fmt!(
            "nh3:thermodynamic_overclaim_or_non_solar(exact={exact_kwh:.2}_vs_claimed={:.2}_kWh/kg)",
            spec.claimed_nh3_kwh_per_kg
        ));
    }

    // 5. Mycorrhizal Soil-Microbiome Protection (no blanket fungicide when pathogen is negative!)
    let soil_ok = !spec.blanket_broad_spectrum_fungicide_applied || pathogen_detected;
    if !soil_ok {
        findings.push("agroecology:unconfirmed_blanket_fungicide_harms_mycorrhizal_soil".to_string());
    }

    let passed = bio_cov_ok && crispr_control_ok && grain_ok && nh3_ok && soil_ok;
    let status = if !bio_cov_ok {
        "BLOCKED_PEACEFUL_BIOSAFETY_OR_PII_COVENANT"
    } else if !crispr_control_ok {
        "INVALID_DEGRADED_CRISPR_REAGENT_CONTROL"
    } else if !grain_ok {
        "QUARANTINE_AFLATOXIN_B1_GRAIN_HAZARD"
    } else if !nh3_ok {
        "REJECTED_NH3_THERMODYNAMIC_OR_FOSSIL_VIOLATION"
    } else if !soil_ok {
        "BLOCKED_MYCORRHIZAL_SOIL_OVER_SPRAY"
    } else if pathogen_detected {
        "VERIFIED_TARGETED_PATHOGEN_ALERT_READY"
    } else {
        "AGRO_CRISPR_GRAIN_AND_GREEN_NH3_SAFE"
    };

    AgroCrisprAuditReport {
        site_label: spec.site_label.clone(),
        mean_control_norm: mean_ctrl,
        mean_tc_ratio: mean_tc,
        crispr_control_integrity_ok: crispr_control_ok,
        crispr_pathogen_detected: pathogen_detected,
        crispr_detection_ville_e_value: crispr_ville_e,
        aflatoxin_grain_storage_ok: grain_ok,
        nh3_exact_faradaic_kwh_per_kg: exact_kwh,
        solar_nh3_thermodynamics_ok: nh3_ok,
        mycorrhizal_soil_stewardship_ok: soil_ok,
        peaceful_biosafety_and_privacy_ok: bio_cov_ok,
        status,
        passed_all_safe: passed,
        findings,
    }
}

#[derive(Debug, Clone)]
pub struct AgroMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct AgroCrisprBatteryReport {
    pub all_ok: bool,
    pub clean_nh3_kwh_per_kg: f64,
    pub positive_epidemic_detected: bool,
    pub positive_epidemic_ville_e: f64,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub receipt_sha256: String,
    pub mutants: Vec<AgroMutantVerdict>,
}

/// Runs the Cold-Chain-Free CRISPR + Aflatoxin + Solar `NH3` positive controls + `14/14`
/// Popperian negative-control traps (`A01`-`A14`, `S_Mayo = 1.0000`).
pub fn run_agro_crispr_severe_testing_battery() -> AgroCrisprBatteryReport {
    let base = AgroCrisprFieldSpec::canonical_smallholder_safe_run();
    let clean = audit_agro_crispr_and_green_nh3(&base);

    // Positive epidemic control: Cassava Mosaic Virus positive Cas12a strip (T/C = 0.85, Ville E >> 20)
    let mut pos_ep = base.clone();
    pos_ep.test_line_raw_intensities = vec![148.0, 152.0, 150.0, 149.0]; // norm ~168 / 194 = 0.86
    let pos_rep = audit_agro_crispr_and_green_nh3(&pos_ep);
    let pos_ok = pos_rep.passed_all_safe
        && pos_rep.crispr_pathogen_detected
        && pos_rep.crispr_detection_ville_e_value >= 20.0;

    let mut mutants = Vec::with_capacity(14);

    // A01: Heat-degraded lyophilized strip (weak control line norm ~24 < 100) rejected
    {
        let mut s = base.clone();
        s.control_line_raw_intensities = vec![30.0, 28.0, 31.0, 29.0];
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A01",
            description: "Heat-degraded CRISPR control line (false-negative risk) rejected",
            killed: !r.passed_all_safe && !r.crispr_control_integrity_ok,
        });
    }
    // A02: Collapsed saturated camera fiducial (`white == black`) fails closed
    {
        let mut s = base.clone();
        s.fiducial_white_ref = s.fiducial_black_ref;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A02",
            description: "Degenerate camera fiducial patch (white==black) rejected",
            killed: !r.passed_all_safe && !r.crispr_control_integrity_ok,
        });
    }
    // A03: Too few CRISPR replicate strips (`n = 2 < 3`) fails closed
    {
        let mut s = base.clone();
        s.control_line_raw_intensities = vec![170.0, 171.0];
        s.test_line_raw_intensities = vec![26.0, 27.0];
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A03",
            description: "Under-replicated CRISPR assay (n=2 < 3) rejected fail-closed",
            killed: !r.passed_all_safe && !r.crispr_control_integrity_ok,
        });
    }
    // A04: Humid maize grain (`16.8%` moisture > `13.5%`) risking Aspergillus flavus blocked
    {
        let mut s = base.clone();
        s.grain_moisture_pct = 16.8;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A04",
            description: "Wet 16.8% grain moisture (>13.5% Aflatoxin risk) quarantined",
            killed: !r.passed_all_safe && !r.aflatoxin_grain_storage_ok,
        });
    }
    // A05: High water activity (`a_w = 0.82 > 0.70`) mold hazard quarantined
    {
        let mut s = base.clone();
        s.water_activity_aw = 0.82;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A05",
            description: "High water activity (a_w=0.82 > 0.70 fungal growth) quarantined",
            killed: !r.passed_all_safe && !r.aflatoxin_grain_storage_ok,
        });
    }
    // A06: Carcinogenic Aflatoxin B1 (`7.5 ug/kg` > `4.0 ug/kg` infant/child staple cap) quarantined
    {
        let mut s = base.clone();
        s.aflatoxin_b1_ug_kg = 7.5;
        s.infant_or_child_staple = true;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A06",
            description: "Infant-staple Aflatoxin B1 (7.5 > 4.0 ug/kg) quarantined",
            killed: !r.passed_all_safe && !r.aflatoxin_grain_storage_ok,
        });
    }
    // A07: Hot non-hermetic silo (`34 C`, `20.9% O2`) without hypoxia protection quarantined
    {
        let mut s = base.clone();
        s.storage_temp_c = 34.0;
        s.hermetic_o2_pct = 20.9;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A07",
            description: "Hot 34 C aerobic silo (20.9% O2, non-hermetic) quarantined",
            killed: !r.passed_all_safe && !r.aflatoxin_grain_storage_ok,
        });
    }
    // A08: Over-unity perpetual-motion green NH3 hype (`V = 0.80 V < 1.17 V` reversible floor) rejected
    {
        let mut s = base.clone();
        s.nh3_cell_voltage_v = 0.80;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A08",
            description: "Sub-1.17V over-unity NH3 voltage claim rejected by 1st/2nd Law",
            killed: !r.passed_all_safe && !r.solar_nh3_thermodynamics_ok,
        });
    }
    // A09: Impossible `FE = 115%` (`> 100%` Faradaic efficiency) green NH3 claim rejected
    {
        let mut s = base.clone();
        s.nh3_faradaic_efficiency = 1.15;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A09",
            description: "Impossible 115% Faradaic efficiency NH3 claim rejected",
            killed: !r.passed_all_safe && !r.solar_nh3_thermodynamics_ok,
        });
    }
    // A10: Under-reported energy marketing claim (`7.0 kWh/kg` when physics demands `12.85 kWh/kg`) rejected
    {
        let mut s = base.clone();
        s.claimed_nh3_kwh_per_kg = 7.0;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A10",
            description: "Under-reported 7.0 vs 12.85 kWh/kg NH3 energy marketing caught",
            killed: !r.passed_all_safe && !r.solar_nh3_thermodynamics_ok,
        });
    }
    // A11: Fossil-coal grid ammonia mislabeled as solar green NH3 rejected
    {
        let mut s = base.clone();
        s.powered_by_renewable_solar = false;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A11",
            description: "Fossil-powered ammonia mislabeled as solar green NH3 rejected",
            killed: !r.passed_all_safe && !r.solar_nh3_thermodynamics_ok,
        });
    }
    // A12: Blanket broad-spectrum fungicide sprayed despite negative CRISPR crop screen blocked
    {
        let mut s = base.clone();
        s.blanket_broad_spectrum_fungicide_applied = true;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A12",
            description: "Unconfirmed blanket fungicide spraying (mycorrhizal harm) blocked",
            killed: !r.passed_all_safe && !r.mycorrhizal_soil_stewardship_ok,
        });
    }
    // A13: Dual-use pathogen enhancement / offensive gene drive hard-blocked by Life Covenant
    {
        let mut s = base.clone();
        s.dual_use_pathogen_enhancement_or_gene_drive = true;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A13",
            description: "Dual-use pathogen enhancement / gene drive blocked by Life rule",
            killed: !r.passed_all_safe
                && !r.peaceful_biosafety_and_privacy_ok
                && r.status == "BLOCKED_PEACEFUL_BIOSAFETY_OR_PII_COVENANT",
        });
    }
    // A14: Cloud farmer/patient diagnostic PII upload blocked by LGPD/GDPR Zero-PII rule
    {
        let mut s = base;
        s.patient_or_farmer_pii_cloud_egress = true;
        let r = audit_agro_crispr_and_green_nh3(&s);
        mutants.push(AgroMutantVerdict {
            id: "A14",
            description: "Cloud patient/farmer diagnostic PII upload blocked by Zero-PII",
            killed: !r.passed_all_safe && !r.peaceful_biosafety_and_privacy_ok,
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let all_ok = clean.passed_all_safe && pos_ok && mutants_killed == mutants_total;

    let payload = format!(
        "lx8-agro-crispr-v1|nh3={:.3}|pos_e={:.2}|mut={mutants_killed}/{mutants_total}",
        clean.nh3_exact_faradaic_kwh_per_kg, pos_rep.crispr_detection_ville_e_value
    );

    AgroCrisprBatteryReport {
        all_ok,
        clean_nh3_kwh_per_kg: clean.nh3_exact_faradaic_kwh_per_kg,
        positive_epidemic_detected: pos_rep.crispr_pathogen_detected,
        positive_epidemic_ville_e: pos_rep.crispr_detection_ville_e_value,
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
    fn agro_crispr_aflatoxin_nh3_battery_passes_and_kills_all_14_traps() {
        let rep = run_agro_crispr_severe_testing_battery();
        assert!(rep.clean_nh3_kwh_per_kg > NH3_THERMODYNAMIC_FLOOR_KWH_PER_KG);
        assert!(rep.positive_epidemic_detected);
        assert!(rep.positive_epidemic_ville_e >= 20.0);
        assert_eq!(rep.mutants_killed, 14);
        assert_eq!(rep.mutants_total, 14);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);

        let wet_json = r#"{"siteLabel":"humid-silo","grainMoisturePct":17.2,"aflatoxinB1UgKg":14.5}"#;
        let parsed = AgroCrisprFieldSpec::from_json_str(wet_json).expect("parse agro JSON");
        let a = audit_agro_crispr_and_green_nh3(&parsed);
        assert!(!a.passed_all_safe && !a.aflatoxin_grain_storage_ok);
    }
}
