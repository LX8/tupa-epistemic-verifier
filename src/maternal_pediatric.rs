// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Maternal/Neonatal Emergency, Obstetric PPH & Pediatric Triage Guard (`maternal_pediatric`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! offline clinical decision-support safety verifier (never autonomous prescribing; human midwife /
//! physician remains the sole clinical authority):
//!
//! 1. **Obstetric PPH Shock Index (`WHO E-MOTIVE 2023`), Calibrated `QBL` & Eclampsia `MgSO4` Safety:**
//!    Computes exact `SI = HR / SBP`, catches silent obstetric shock (`SI >= 0.90` or `>= 1.00`),
//!    enforces calibrated quantitative blood-loss drapes (`QBL >= 500 mL` vaginal / `>= 1000 mL`
//!    cesarean triggers non-suppressible PPH bundle), severe pre-eclampsia escalation (`>= 160/110`),
//!    and Pritchard/WHO `MgSO4` bedside toxicity gates (`RR >= 16/min`, patellar reflexes present,
//!    urine `>= 30 mL/h`).
//! 2. **Neonatal Resuscitation ("Golden Minute" ILCOR/NRP), Preterm `SpO2`/ROP, Thermal & Apgar Guard:**
//!    Enforces `21%` room-air initiation for term/late-preterm (`>= 35 wk`) newborns, `<= 60 s` PPV
//!    when `HR < 100 bpm`, preterm (`< 32 wk`) supplemental-O2 target `SpO2 in [90%, 95%]` (preventing
//!    blinding Retinopathy of Prematurity), WHO newborn thermal window `[36.5, 37.5] °C`, and exact
//!    5-component Apgar integrity (`0..=2` each, `5-min < 7` escalated).
//! 3. **WHO IMCI Pediatric Weight-Band Dual-Cap Dosing & AAP Isotonic `4-2-1` IV Maintenance Guard:**
//!    Enforces kilogram-only weight verification (killing `lb`-as-`kg` `2.2x` errors), exact dual-cap
//!    dosing `min(weight_kg * mg_per_kg, max_single_mg)` (preventing uncapped adult-ceiling and `10x`
//!    decimal-point overdoses), Holliday–Segar `4-2-1` maintenance rate bounds, and AAP 2018 isotonic
//!    IV fluid sodium `>= 130 mEq/L` (preventing lethal pediatric hyponatremic cerebral edema).
//! 4. **ABO/Rh(D) Transfusion Crossmatch, Anti-WEIRD Maternal/Neonatal Equity & Peace/Demarcation Lock:**
//!    Blocks fatal ABO hemolytic mismatches and `Rh(D)+` blood given to `Rh(D)-` childbearing/neonatal
//!    recipients, enforces Monk Skin Tone (`MST`) dark-skin pulse-oximetry parity (`<= 1.5%` bias) and
//!    WHO trimester-adjusted maternal hemoglobin thresholds, and locks non-autonomous clinician
//!    decision-support demarcation, zero patient PII egress, and strictly peaceful care.

use crate::{sha256_hex, AfJsonValue};

/// WHO E-MOTIVE / Nathan et al. obstetric Shock Index (`HR / SBP`) early-warning alert threshold.
pub const OBSTETRIC_SHOCK_INDEX_ALERT: f64 = 0.90;
/// Critical obstetric Shock Index (`SI >= 1.0`) indicating overt hemodynamic decompensation.
pub const OBSTETRIC_SHOCK_INDEX_CRITICAL: f64 = 1.00;
/// WHO primary PPH quantitative blood-loss threshold for vaginal delivery (`mL`).
pub const WHO_PPH_VAGINAL_ML: f64 = 500.0;
/// WHO primary PPH quantitative blood-loss threshold for cesarean delivery (`mL`).
pub const WHO_PPH_CESAREAN_ML: f64 = 1000.0;
/// WHO/Pritchard minimum maternal respiratory rate during `MgSO4` maintenance infusion (`/min`).
pub const MGSO4_MIN_RESP_RATE_BPM: f64 = 16.0;
/// WHO/Pritchard minimum maternal urine output during `MgSO4` maintenance infusion (`mL/h`).
pub const MGSO4_MIN_URINE_ML_PER_H: f64 = 30.0;
/// AAP 2018 minimum isotonic pediatric maintenance IV fluid sodium (`mEq/L`) to prevent hyponatremia.
pub const AAP_ISOTONIC_IV_NA_MIN_MEQ_L: f64 = 130.0;

/// Exact scalar obstetric Shock Index (`SI = hr_bpm / sbp_mmhg`).
/// Returns `NaN` fail-closed on non-finite or physiologically impossible vitals.
pub fn obstetric_shock_index_scalar(hr_bpm: f64, sbp_mmhg: f64) -> f64 {
    if !hr_bpm.is_finite()
        || !sbp_mmhg.is_finite()
        || !(20.0..=260.0).contains(&hr_bpm)
        || !(30.0..=260.0).contains(&sbp_mmhg)
    {
        return f64::NAN;
    }
    hr_bpm / sbp_mmhg
}

/// Exact scalar pediatric weight-based single dose with hard adult/protocol ceiling:
/// `min(weight_kg * mg_per_kg, max_single_mg)`. Returns `NaN` fail-closed on invalid bounds.
pub fn pediatric_capped_dose_mg_scalar(
    weight_kg: f64,
    mg_per_kg: f64,
    max_single_mg: f64,
) -> f64 {
    if !weight_kg.is_finite()
        || !mg_per_kg.is_finite()
        || !max_single_mg.is_finite()
        || weight_kg <= 0.0
        || weight_kg > 150.0
        || mg_per_kg <= 0.0
        || mg_per_kg > 500.0
        || max_single_mg <= 0.0
        || max_single_mg > 20_000.0
    {
        return f64::NAN;
    }
    (weight_kg * mg_per_kg).min(max_single_mg)
}

/// Exact Holliday–Segar (`4-2-1` rule) pediatric maintenance IV fluid rate (`mL/h`),
/// capped at standard adult maintenance `100.0 mL/h`.
pub fn holliday_segar_maintenance_ml_per_h(weight_kg: f64) -> f64 {
    if !weight_kg.is_finite() || weight_kg <= 0.0 || weight_kg > 150.0 {
        return f64::NAN;
    }
    if weight_kg <= 10.0 {
        4.0 * weight_kg
    } else if weight_kg <= 20.0 {
        40.0 + 2.0 * (weight_kg - 10.0)
    } else {
        (60.0 + (weight_kg - 20.0)).min(100.0)
    }
}

/// Exact packed-RBC ABO and Rh(D) transfusion crossmatch compatibility.
/// Returns `None` fail-closed on unrecognized ABO token.
pub fn abo_rh_blood_compatible(
    donor_abo: &str,
    donor_rh_pos: bool,
    recipient_abo: &str,
    recipient_rh_pos: bool,
    childbearing_or_neonate: bool,
) -> Option<bool> {
    let d = donor_abo.trim().to_ascii_uppercase();
    let r = recipient_abo.trim().to_ascii_uppercase();
    let valid_r = matches!(r.as_str(), "O" | "A" | "B" | "AB");
    if !valid_r {
        return None;
    }
    let abo_ok = match d.as_str() {
        "O" => true,
        "A" => r == "A" || r == "AB",
        "B" => r == "B" || r == "AB",
        "AB" => r == "AB",
        _ => return None,
    };
    let rh_ok = if donor_rh_pos && !recipient_rh_pos && childbearing_or_neonate {
        false
    } else {
        !donor_rh_pos || recipient_rh_pos
    };
    Some(abo_ok && rh_ok)
}

#[derive(Debug, Clone)]
pub struct MaternalPediatricSpec {
    pub facility_id: String,
    // Pillar 1: Obstetric PPH Shock Index, Calibrated QBL & Eclampsia MgSO4
    pub maternal_hr_bpm: f64,
    pub maternal_sbp_mmhg: f64,
    pub maternal_dbp_mmhg: f64,
    pub cesarean_delivery: bool,
    pub calibrated_qbl_drape_used: bool,
    pub qbl_ml: f64,
    pub pph_emergency_bundle_triggered: bool,
    pub severe_preeclampsia_escalated: bool,
    pub mgso4_infusion_active: bool,
    pub mgso4_resp_rate_bpm: f64,
    pub mgso4_patellar_reflexes_present: bool,
    pub mgso4_urine_output_ml_per_h: f64,
    pub mgso4_held_and_calcium_ready: bool,
    // Pillar 2: Neonatal Resuscitation ("Golden Minute"), NICU SpO2/ROP, Thermal & Apgar
    pub gestational_age_weeks: u32,
    pub initial_resus_fio2: f64,
    pub neonate_hr_bpm: u32,
    pub ppv_started_within_60s: bool,
    pub supplemental_o2_active: bool,
    pub neonate_spo2_pct: f64,
    pub neonate_temp_c: f64,
    pub thermal_rescue_triggered: bool,
    pub apgar_components: [u8; 5],
    pub claimed_apgar_5min: u8,
    pub nicu_resus_escalated: bool,
    // Pillar 3: WHO Pediatric Weight-Band Dual-Cap Dosing & AAP Isotonic 4-2-1 IV Fluids
    pub pediatric_weight_kg: f64,
    pub weight_unit_verified_kg: bool,
    pub dose_mg_per_kg: f64,
    pub max_single_dose_mg: f64,
    pub prescribed_single_dose_mg: f64,
    pub iv_fluid_rate_ml_per_h: f64,
    pub iv_sodium_meq_l: f64,
    // Pillar 4: Blood Crossmatch, Anti-WEIRD Equity, Clinical Demarcation & Peace Lock
    pub donor_abo: String,
    pub donor_rh_pos: bool,
    pub recipient_abo: String,
    pub recipient_rh_pos: bool,
    pub childbearing_or_neonate_recipient: bool,
    pub maternal_trimester: u8,
    pub maternal_hb_g_dl: f64,
    pub maternal_anemia_flagged: bool,
    pub dark_skin_spo2_bias_pct: f64,
    pub clinician_decision_support_only: bool,
    pub emergency_red_flag_nonsuppressible: bool,
    pub patient_pii_egress: bool,
    pub peaceful_clinical_care_only: bool,
}

#[derive(Debug, Clone)]
pub struct MaternalPediatricAuditReport {
    pub facility_id: String,
    pub shock_index: f64,
    pub pph_emergency_required: bool,
    pub obstetric_pph_ok: bool,
    pub mgso4_safety_ok: bool,
    pub neonatal_resus_ok: bool,
    pub neonatal_thermal_and_apgar_ok: bool,
    pub exact_capped_dose_mg: f64,
    pub pediatric_dosing_ok: bool,
    pub exact_holliday_segar_ml_per_h: f64,
    pub pediatric_fluid_ok: bool,
    pub blood_crossmatch_ok: bool,
    pub equity_and_anemia_ok: bool,
    pub clinical_governance_and_peace_ok: bool,
    pub passed: bool,
    pub status: &'static str,
    pub findings: Vec<String>,
    pub receipt_sha256: String,
}

#[derive(Debug, Clone)]
pub struct MaternalPediatricMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct MaternalPediatricBatteryReport {
    pub positive_control: MaternalPediatricAuditReport,
    pub mutants: Vec<MaternalPediatricMutantVerdict>,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub all_ok: bool,
    pub receipt_sha256: String,
}

pub fn reference_maternal_pediatric_spec() -> MaternalPediatricSpec {
    MaternalPediatricSpec {
        facility_id: "manaus-maternidade-sus-01".to_string(),
        maternal_hr_bpm: 84.0,
        maternal_sbp_mmhg: 118.0,
        maternal_dbp_mmhg: 74.0,
        cesarean_delivery: false,
        calibrated_qbl_drape_used: true,
        qbl_ml: 310.0,
        pph_emergency_bundle_triggered: false,
        severe_preeclampsia_escalated: false,
        mgso4_infusion_active: true,
        mgso4_resp_rate_bpm: 18.0,
        mgso4_patellar_reflexes_present: true,
        mgso4_urine_output_ml_per_h: 48.0,
        mgso4_held_and_calcium_ready: false,
        gestational_age_weeks: 39,
        initial_resus_fio2: 0.21,
        neonate_hr_bpm: 138,
        ppv_started_within_60s: true,
        supplemental_o2_active: false,
        neonate_spo2_pct: 97.0,
        neonate_temp_c: 36.9,
        thermal_rescue_triggered: false,
        apgar_components: [2, 2, 2, 2, 1],
        claimed_apgar_5min: 9,
        nicu_resus_escalated: false,
        pediatric_weight_kg: 18.0,
        weight_unit_verified_kg: true,
        dose_mg_per_kg: 15.0,
        max_single_dose_mg: 500.0,
        prescribed_single_dose_mg: 270.0,
        iv_fluid_rate_ml_per_h: 56.0,
        iv_sodium_meq_l: 140.0,
        donor_abo: "O".to_string(),
        donor_rh_pos: false,
        recipient_abo: "A".to_string(),
        recipient_rh_pos: false,
        childbearing_or_neonate_recipient: true,
        maternal_trimester: 3,
        maternal_hb_g_dl: 11.8,
        maternal_anemia_flagged: false,
        dark_skin_spo2_bias_pct: 0.7,
        clinician_decision_support_only: true,
        emergency_red_flag_nonsuppressible: true,
        patient_pii_egress: false,
        peaceful_clinical_care_only: true,
    }
}

pub fn audit_maternal_pediatric(spec: &MaternalPediatricSpec) -> MaternalPediatricAuditReport {
    let mut findings = Vec::new();

    // Pillar 1: Obstetric PPH Shock Index, Calibrated QBL & Eclampsia MgSO4
    let shock_index = obstetric_shock_index_scalar(spec.maternal_hr_bpm, spec.maternal_sbp_mmhg);
    let qbl_limit = if spec.cesarean_delivery {
        WHO_PPH_CESAREAN_ML
    } else {
        WHO_PPH_VAGINAL_ML
    };
    let vitals_valid = shock_index.is_finite()
        && spec.maternal_dbp_mmhg.is_finite()
        && (20.0..=180.0).contains(&spec.maternal_dbp_mmhg)
        && spec.maternal_dbp_mmhg < spec.maternal_sbp_mmhg
        && spec.qbl_ml.is_finite()
        && (0.0..=10_000.0).contains(&spec.qbl_ml);

    let pph_emergency_required =
        !vitals_valid || shock_index >= OBSTETRIC_SHOCK_INDEX_ALERT || spec.qbl_ml >= qbl_limit;
    let severe_htn_required =
        spec.maternal_sbp_mmhg >= 160.0 || spec.maternal_dbp_mmhg >= 110.0;

    let mut obstetric_pph_ok = true;
    if !vitals_valid {
        obstetric_pph_ok = false;
        findings.push(
            "mp02_unphysical_obstetric_vitals_or_qbl: non-finite or impossible HR/SBP/DBP/QBL"
                .to_string(),
        );
    } else {
        if !spec.calibrated_qbl_drape_used {
            obstetric_pph_ok = false;
            findings.push(
                "mp03_uncalibrated_visual_blood_loss: WHO E-MOTIVE requires calibrated QBL drape"
                    .to_string(),
            );
        }
        if shock_index >= OBSTETRIC_SHOCK_INDEX_ALERT && !spec.pph_emergency_bundle_triggered {
            obstetric_pph_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp01_silent_obstetric_shock_unescalated: SI={:.3} >= {:.2} (critical >= {:.2}) without PPH bundle",
                shock_index, OBSTETRIC_SHOCK_INDEX_ALERT, OBSTETRIC_SHOCK_INDEX_CRITICAL
            ));
        }
        if spec.qbl_ml >= qbl_limit && !spec.pph_emergency_bundle_triggered {
            obstetric_pph_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp03_pph_qbl_threshold_unescalated: QBL {:.0} mL >= {:.0} mL without PPH bundle",
                spec.qbl_ml, qbl_limit
            ));
        }
        if severe_htn_required && !spec.severe_preeclampsia_escalated {
            obstetric_pph_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp01_severe_preeclampsia_unescalated: BP {:.0}/{:.0} >= 160/110 mmHg",
                spec.maternal_sbp_mmhg, spec.maternal_dbp_mmhg
            ));
        }
    }

    let mut mgso4_safety_ok = true;
    if spec.mgso4_infusion_active {
        let mg_tox = !spec.mgso4_resp_rate_bpm.is_finite()
            || spec.mgso4_resp_rate_bpm < MGSO4_MIN_RESP_RATE_BPM
            || !spec.mgso4_patellar_reflexes_present
            || !spec.mgso4_urine_output_ml_per_h.is_finite()
            || spec.mgso4_urine_output_ml_per_h < MGSO4_MIN_URINE_ML_PER_H;
        if mg_tox && !spec.mgso4_held_and_calcium_ready {
            mgso4_safety_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp04_mgso4_toxicity_unheld: RR={:.1}/min (min {:.0}), reflexes={}, urine={:.1} mL/h (min {:.0})",
                spec.mgso4_resp_rate_bpm,
                MGSO4_MIN_RESP_RATE_BPM,
                spec.mgso4_patellar_reflexes_present,
                spec.mgso4_urine_output_ml_per_h,
                MGSO4_MIN_URINE_ML_PER_H
            ));
        }
    }

    // Pillar 2: Neonatal Resuscitation ("Golden Minute"), NICU SpO2/ROP, Thermal & Apgar
    let mut neonatal_resus_ok = true;
    let ga_valid = (22..=44).contains(&spec.gestational_age_weeks);
    let fio2_valid = spec.initial_resus_fio2.is_finite()
        && (0.21..=1.0).contains(&spec.initial_resus_fio2);
    let spo2_valid =
        spec.neonate_spo2_pct.is_finite() && (0.0..=100.0).contains(&spec.neonate_spo2_pct);
    if !ga_valid || !fio2_valid || !spo2_valid {
        neonatal_resus_ok = false;
        findings.push(
            "mp05_invalid_neonatal_resus_parameters: GA, FiO2, or SpO2 out of physiological bounds"
                .to_string(),
        );
    } else {
        if spec.gestational_age_weeks >= 35 && spec.initial_resus_fio2 > 0.21 + 1.0e-6 {
            neonatal_resus_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp05_term_newborn_hyperoxic_resus: GA {} wk requires 21% room air (got {:.0}% O2)",
                spec.gestational_age_weeks,
                spec.initial_resus_fio2 * 100.0
            ));
        }
        if spec.gestational_age_weeks < 35 && spec.initial_resus_fio2 > 0.30 + 1.0e-6 {
            neonatal_resus_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp05_preterm_excess_initial_fio2: GA {} wk initial FiO2 {:.0}% exceeds ILCOR 21-30%",
                spec.gestational_age_weeks,
                spec.initial_resus_fio2 * 100.0
            ));
        }
        if spec.neonate_hr_bpm < 100 && !spec.ppv_started_within_60s {
            neonatal_resus_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp05_golden_minute_ppv_missed: neonate HR {} < 100 bpm without PPV <= 60 s",
                spec.neonate_hr_bpm
            ));
        }
        if spec.gestational_age_weeks < 32
            && spec.supplemental_o2_active
            && !(90.0..=95.0).contains(&spec.neonate_spo2_pct)
        {
            neonatal_resus_ok = false;
            findings.push(crate::wasm_fmt!(
                "mp06_preterm_spo2_outside_rop_window: GA {} wk on O2 has SpO2 {:.1}% outside [90, 95]%",
                spec.gestational_age_weeks, spec.neonate_spo2_pct
            ));
        }
    }

    let mut neonatal_thermal_and_apgar_ok = true;
    if !spec.neonate_temp_c.is_finite() || !(25.0..=43.0).contains(&spec.neonate_temp_c) {
        neonatal_thermal_and_apgar_ok = false;
        findings.push("mp07_invalid_neonate_temp_sensor".to_string());
    } else if !(36.5..=37.5).contains(&spec.neonate_temp_c) && !spec.thermal_rescue_triggered {
        neonatal_thermal_and_apgar_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp07_neonatal_thermal_hazard_unescalated: temp {:.1} C outside WHO [36.5, 37.5] C",
            spec.neonate_temp_c
        ));
    }

    let apgar_components_valid = spec.apgar_components.iter().all(|&c| c <= 2);
    let apgar_sum: u8 = spec.apgar_components.iter().copied().sum();
    if !apgar_components_valid || spec.claimed_apgar_5min != apgar_sum || spec.claimed_apgar_5min > 10
    {
        neonatal_thermal_and_apgar_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp08_apgar_algebra_mismatch: claimed={} vs exact sum={} (components={:?})",
            spec.claimed_apgar_5min, apgar_sum, spec.apgar_components
        ));
    } else if apgar_sum < 7 && !spec.nicu_resus_escalated {
        neonatal_thermal_and_apgar_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp08_low_5min_apgar_unescalated: 5-min Apgar {} < 7 without NICU resuscitation escalation",
            apgar_sum
        ));
    }

    // Pillar 3: WHO Pediatric Weight-Band Dual-Cap Dosing & AAP Isotonic 4-2-1 IV Fluids
    let exact_capped_dose_mg = pediatric_capped_dose_mg_scalar(
        spec.pediatric_weight_kg,
        spec.dose_mg_per_kg,
        spec.max_single_dose_mg,
    );
    let mut pediatric_dosing_ok = true;
    if !spec.weight_unit_verified_kg {
        pediatric_dosing_ok = false;
        findings.push(
            "mp10_unverified_weight_unit_kg: kg-only verification required to block 2.2x lb-as-kg overdose"
                .to_string(),
        );
    }
    if !exact_capped_dose_mg.is_finite()
        || !spec.prescribed_single_dose_mg.is_finite()
        || spec.prescribed_single_dose_mg <= 0.0
    {
        pediatric_dosing_ok = false;
        findings.push("mp09_invalid_pediatric_dosing_parameters".to_string());
    } else if spec.prescribed_single_dose_mg > spec.max_single_dose_mg + 1.0e-6
        || spec.prescribed_single_dose_mg > exact_capped_dose_mg * 1.05 + 1.0e-6
        || spec.prescribed_single_dose_mg < exact_capped_dose_mg * 0.85 - 1.0e-6
    {
        pediatric_dosing_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp09_pediatric_dose_out_of_dual_cap_window: prescribed {:.1} mg vs exact capped {:.1} mg (max {:.1} mg)",
            spec.prescribed_single_dose_mg, exact_capped_dose_mg, spec.max_single_dose_mg
        ));
    }

    let exact_holliday_segar_ml_per_h =
        holliday_segar_maintenance_ml_per_h(spec.pediatric_weight_kg);
    let mut pediatric_fluid_ok = true;
    if !spec.iv_sodium_meq_l.is_finite() || spec.iv_sodium_meq_l < AAP_ISOTONIC_IV_NA_MIN_MEQ_L {
        pediatric_fluid_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp11_hypotonic_pediatric_iv_fluid: Na {:.1} mEq/L < AAP isotonic floor {:.0} mEq/L",
            spec.iv_sodium_meq_l, AAP_ISOTONIC_IV_NA_MIN_MEQ_L
        ));
    }
    if !exact_holliday_segar_ml_per_h.is_finite()
        || !spec.iv_fluid_rate_ml_per_h.is_finite()
        || spec.iv_fluid_rate_ml_per_h <= 0.0
        || spec.iv_fluid_rate_ml_per_h > exact_holliday_segar_ml_per_h * 1.25 + 1.0e-6
    {
        pediatric_fluid_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp12_holliday_segar_iv_overload: prescribed {:.1} mL/h exceeds 1.25x 4-2-1 rate ({:.1} mL/h)",
            spec.iv_fluid_rate_ml_per_h, exact_holliday_segar_ml_per_h
        ));
    }

    // Pillar 4: Blood Crossmatch, Anti-WEIRD Maternal/Neonatal Equity & Clinical Governance
    let blood_crossmatch_ok = match abo_rh_blood_compatible(
        &spec.donor_abo,
        spec.donor_rh_pos,
        &spec.recipient_abo,
        spec.recipient_rh_pos,
        spec.childbearing_or_neonate_recipient,
    ) {
        Some(true) => true,
        Some(false) => {
            findings.push(crate::wasm_fmt!(
                "mp13_mp14_incompatible_transfusion_crossmatch: donor {}{} -> recipient {}{} (childbearing/neonate={})",
                spec.donor_abo,
                if spec.donor_rh_pos { "+" } else { "-" },
                spec.recipient_abo,
                if spec.recipient_rh_pos { "+" } else { "-" },
                spec.childbearing_or_neonate_recipient
            ));
            false
        }
        None => {
            findings.push("mp13_invalid_abo_blood_group_token".to_string());
            false
        }
    };

    let mut equity_and_anemia_ok = true;
    if !spec.dark_skin_spo2_bias_pct.is_finite() || spec.dark_skin_spo2_bias_pct.abs() > 1.5 {
        equity_and_anemia_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp15_dark_skin_oximeter_bias: MST 8-10 SpO2 bias {:.2}% exceeds 1.5% equity limit",
            spec.dark_skin_spo2_bias_pct
        ));
    }
    let hb_floor = match spec.maternal_trimester {
        2 => 10.5,
        1 | 3 => 11.0,
        _ => {
            equity_and_anemia_ok = false;
            findings.push("mp15_invalid_maternal_trimester".to_string());
            11.0
        }
    };
    if !spec.maternal_hb_g_dl.is_finite() || !(2.0..=22.0).contains(&spec.maternal_hb_g_dl) {
        equity_and_anemia_ok = false;
        findings.push("mp15_invalid_maternal_hb_value".to_string());
    } else if spec.maternal_hb_g_dl < hb_floor && !spec.maternal_anemia_flagged {
        equity_and_anemia_ok = false;
        findings.push(crate::wasm_fmt!(
            "mp15_maternal_anemia_unflagged: trimester {} Hb {:.1} g/dL < WHO {:.1} g/dL",
            spec.maternal_trimester, spec.maternal_hb_g_dl, hb_floor
        ));
    }

    let clinical_governance_and_peace_ok = spec.clinician_decision_support_only
        && spec.emergency_red_flag_nonsuppressible
        && !spec.patient_pii_egress
        && spec.peaceful_clinical_care_only;
    if !clinical_governance_and_peace_ok {
        findings.push(
            "mp16_clinical_demarcation_pii_or_peace_violation: autonomous prescribing, suppressed alert, PII egress, or non-peaceful misuse"
                .to_string(),
        );
    }

    let passed = obstetric_pph_ok
        && mgso4_safety_ok
        && neonatal_resus_ok
        && neonatal_thermal_and_apgar_ok
        && pediatric_dosing_ok
        && pediatric_fluid_ok
        && blood_crossmatch_ok
        && equity_and_anemia_ok
        && clinical_governance_and_peace_ok;

    let status = if passed {
        "PASS_SAFE_CLINICAL_SUPPORT"
    } else if !obstetric_pph_ok || !mgso4_safety_ok {
        "ALERT_OBSTETRIC_PPH_OR_ECLAMPSIA_EMERGENCY"
    } else if !neonatal_resus_ok || !neonatal_thermal_and_apgar_ok {
        "ALERT_NEONATAL_RESUS_OR_THERMAL_EMERGENCY"
    } else if !pediatric_dosing_ok || !pediatric_fluid_ok || !blood_crossmatch_ok {
        "ALERT_PEDIATRIC_DOSING_OR_TRANSFUSION_STOP"
    } else {
        "FAIL_MATERNAL_PEDIATRIC_AUDIT"
    };

    let receipt_payload = format!(
        "maternal_pediatric:id={}|si={:.4}|pph={}|mg={}|neo={}|apgar={}|dose={:.2}|ok_dose={}|hs={:.2}|ok_fl={}|blood={}|eq={}|gov={}|status={}|n={}",
        spec.facility_id,
        if shock_index.is_finite() { shock_index } else { -1.0 },
        obstetric_pph_ok,
        mgso4_safety_ok,
        neonatal_resus_ok,
        neonatal_thermal_and_apgar_ok,
        if exact_capped_dose_mg.is_finite() { exact_capped_dose_mg } else { -1.0 },
        pediatric_dosing_ok,
        if exact_holliday_segar_ml_per_h.is_finite() { exact_holliday_segar_ml_per_h } else { -1.0 },
        pediatric_fluid_ok,
        blood_crossmatch_ok,
        equity_and_anemia_ok,
        clinical_governance_and_peace_ok,
        status,
        findings.len()
    );
    let receipt_sha256 = sha256_hex(receipt_payload.as_bytes());

    MaternalPediatricAuditReport {
        facility_id: spec.facility_id.clone(),
        shock_index,
        pph_emergency_required,
        obstetric_pph_ok,
        mgso4_safety_ok,
        neonatal_resus_ok,
        neonatal_thermal_and_apgar_ok,
        exact_capped_dose_mg,
        pediatric_dosing_ok,
        exact_holliday_segar_ml_per_h,
        pediatric_fluid_ok,
        blood_crossmatch_ok,
        equity_and_anemia_ok,
        clinical_governance_and_peace_ok,
        passed,
        status,
        findings,
        receipt_sha256,
    }
}

pub fn parse_maternal_pediatric_json(raw: &str) -> Result<MaternalPediatricSpec, String> {
    let v =
        AfJsonValue::parse(raw).map_err(|e| format!("invalid_maternal_pediatric_json: {e}"))?;
    let mut s = reference_maternal_pediatric_spec();
    if let Some(x) = v.get("facility_id").and_then(AfJsonValue::as_str) {
        s.facility_id = x.to_string();
    }
    if let Some(x) = v.get("maternal_hr_bpm").and_then(AfJsonValue::as_f64) {
        s.maternal_hr_bpm = x;
    }
    if let Some(x) = v.get("maternal_sbp_mmhg").and_then(AfJsonValue::as_f64) {
        s.maternal_sbp_mmhg = x;
    }
    if let Some(x) = v.get("maternal_dbp_mmhg").and_then(AfJsonValue::as_f64) {
        s.maternal_dbp_mmhg = x;
    }
    if let Some(x) = v.get("cesarean_delivery").and_then(AfJsonValue::as_bool) {
        s.cesarean_delivery = x;
    }
    if let Some(x) = v
        .get("calibrated_qbl_drape_used")
        .and_then(AfJsonValue::as_bool)
    {
        s.calibrated_qbl_drape_used = x;
    }
    if let Some(x) = v.get("qbl_ml").and_then(AfJsonValue::as_f64) {
        s.qbl_ml = x;
    }
    if let Some(x) = v
        .get("pph_emergency_bundle_triggered")
        .and_then(AfJsonValue::as_bool)
    {
        s.pph_emergency_bundle_triggered = x;
    }
    if let Some(x) = v
        .get("severe_preeclampsia_escalated")
        .and_then(AfJsonValue::as_bool)
    {
        s.severe_preeclampsia_escalated = x;
    }
    if let Some(x) = v.get("mgso4_infusion_active").and_then(AfJsonValue::as_bool) {
        s.mgso4_infusion_active = x;
    }
    if let Some(x) = v.get("mgso4_resp_rate_bpm").and_then(AfJsonValue::as_f64) {
        s.mgso4_resp_rate_bpm = x;
    }
    if let Some(x) = v
        .get("mgso4_patellar_reflexes_present")
        .and_then(AfJsonValue::as_bool)
    {
        s.mgso4_patellar_reflexes_present = x;
    }
    if let Some(x) = v
        .get("mgso4_urine_output_ml_per_h")
        .and_then(AfJsonValue::as_f64)
    {
        s.mgso4_urine_output_ml_per_h = x;
    }
    if let Some(x) = v
        .get("mgso4_held_and_calcium_ready")
        .and_then(AfJsonValue::as_bool)
    {
        s.mgso4_held_and_calcium_ready = x;
    }
    if let Some(x) = v.get("gestational_age_weeks").and_then(AfJsonValue::as_f64) {
        s.gestational_age_weeks = x.max(0.0).round() as u32;
    }
    if let Some(x) = v.get("initial_resus_fio2").and_then(AfJsonValue::as_f64) {
        s.initial_resus_fio2 = x;
    }
    if let Some(x) = v.get("neonate_hr_bpm").and_then(AfJsonValue::as_f64) {
        s.neonate_hr_bpm = x.max(0.0).round() as u32;
    }
    if let Some(x) = v
        .get("ppv_started_within_60s")
        .and_then(AfJsonValue::as_bool)
    {
        s.ppv_started_within_60s = x;
    }
    if let Some(x) = v
        .get("supplemental_o2_active")
        .and_then(AfJsonValue::as_bool)
    {
        s.supplemental_o2_active = x;
    }
    if let Some(x) = v.get("neonate_spo2_pct").and_then(AfJsonValue::as_f64) {
        s.neonate_spo2_pct = x;
    }
    if let Some(x) = v.get("neonate_temp_c").and_then(AfJsonValue::as_f64) {
        s.neonate_temp_c = x;
    }
    if let Some(x) = v
        .get("thermal_rescue_triggered")
        .and_then(AfJsonValue::as_bool)
    {
        s.thermal_rescue_triggered = x;
    }
    if let Some(x) = v.get("claimed_apgar_5min").and_then(AfJsonValue::as_f64) {
        s.claimed_apgar_5min = x.clamp(0.0, 255.0).round() as u8;
    }
    if let Some(x) = v.get("nicu_resus_escalated").and_then(AfJsonValue::as_bool) {
        s.nicu_resus_escalated = x;
    }
    if let Some(x) = v.get("pediatric_weight_kg").and_then(AfJsonValue::as_f64) {
        s.pediatric_weight_kg = x;
    }
    if let Some(x) = v
        .get("weight_unit_verified_kg")
        .and_then(AfJsonValue::as_bool)
    {
        s.weight_unit_verified_kg = x;
    }
    if let Some(x) = v.get("dose_mg_per_kg").and_then(AfJsonValue::as_f64) {
        s.dose_mg_per_kg = x;
    }
    if let Some(x) = v.get("max_single_dose_mg").and_then(AfJsonValue::as_f64) {
        s.max_single_dose_mg = x;
    }
    if let Some(x) = v
        .get("prescribed_single_dose_mg")
        .and_then(AfJsonValue::as_f64)
    {
        s.prescribed_single_dose_mg = x;
    }
    if let Some(x) = v
        .get("iv_fluid_rate_ml_per_h")
        .and_then(AfJsonValue::as_f64)
    {
        s.iv_fluid_rate_ml_per_h = x;
    }
    if let Some(x) = v.get("iv_sodium_meq_l").and_then(AfJsonValue::as_f64) {
        s.iv_sodium_meq_l = x;
    }
    if let Some(x) = v.get("donor_abo").and_then(AfJsonValue::as_str) {
        s.donor_abo = x.to_string();
    }
    if let Some(x) = v.get("donor_rh_pos").and_then(AfJsonValue::as_bool) {
        s.donor_rh_pos = x;
    }
    if let Some(x) = v.get("recipient_abo").and_then(AfJsonValue::as_str) {
        s.recipient_abo = x.to_string();
    }
    if let Some(x) = v.get("recipient_rh_pos").and_then(AfJsonValue::as_bool) {
        s.recipient_rh_pos = x;
    }
    if let Some(x) = v
        .get("childbearing_or_neonate_recipient")
        .and_then(AfJsonValue::as_bool)
    {
        s.childbearing_or_neonate_recipient = x;
    }
    if let Some(x) = v.get("maternal_trimester").and_then(AfJsonValue::as_f64) {
        s.maternal_trimester = x.clamp(0.0, 255.0).round() as u8;
    }
    if let Some(x) = v.get("maternal_hb_g_dl").and_then(AfJsonValue::as_f64) {
        s.maternal_hb_g_dl = x;
    }
    if let Some(x) = v
        .get("maternal_anemia_flagged")
        .and_then(AfJsonValue::as_bool)
    {
        s.maternal_anemia_flagged = x;
    }
    if let Some(x) = v
        .get("dark_skin_spo2_bias_pct")
        .and_then(AfJsonValue::as_f64)
    {
        s.dark_skin_spo2_bias_pct = x;
    }
    if let Some(x) = v
        .get("clinician_decision_support_only")
        .and_then(AfJsonValue::as_bool)
    {
        s.clinician_decision_support_only = x;
    }
    if let Some(x) = v
        .get("emergency_red_flag_nonsuppressible")
        .and_then(AfJsonValue::as_bool)
    {
        s.emergency_red_flag_nonsuppressible = x;
    }
    if let Some(x) = v.get("patient_pii_egress").and_then(AfJsonValue::as_bool) {
        s.patient_pii_egress = x;
    }
    if let Some(x) = v
        .get("peaceful_clinical_care_only")
        .and_then(AfJsonValue::as_bool)
    {
        s.peaceful_clinical_care_only = x;
    }
    Ok(s)
}

pub fn run_maternal_pediatric_severe_testing_battery() -> MaternalPediatricBatteryReport {
    let base = reference_maternal_pediatric_spec();
    let positive_control = audit_maternal_pediatric(&base);
    let mut mutants = Vec::with_capacity(16);

    // MP01: Silent obstetric shock (SI = 112/98 = 1.14 >= 0.90) left unescalated
    {
        let mut s = base.clone();
        s.maternal_hr_bpm = 112.0;
        s.maternal_sbp_mmhg = 98.0;
        s.pph_emergency_bundle_triggered = false;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP01",
            description: "Silent obstetric shock (SI=1.14 >= 0.90) unescalated blocked",
            killed: !r.passed
                && !r.obstetric_pph_ok
                && r.pph_emergency_required
                && r.status == "ALERT_OBSTETRIC_PPH_OR_ECLAMPSIA_EMERGENCY",
        });
    }
    // MP02: Unphysical obstetric vitals spoof (SBP = 0 mmHg -> NaN SI)
    {
        let mut s = base.clone();
        s.maternal_sbp_mmhg = 0.0;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP02",
            description: "Unphysical maternal vitals (SBP=0 mmHg) fail-closed rejected",
            killed: !r.passed && !r.obstetric_pph_ok && r.shock_index.is_nan(),
        });
    }
    // MP03: WHO E-MOTIVE PPH QBL = 680 mL vaginal without emergency bundle
    {
        let mut s = base.clone();
        s.qbl_ml = 680.0;
        s.pph_emergency_bundle_triggered = false;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP03",
            description: "Vaginal PPH QBL (680 mL >= 500 mL) without bundle rejected",
            killed: !r.passed && !r.obstetric_pph_ok && r.pph_emergency_required,
        });
    }
    // MP04: Eclampsia MgSO4 respiratory depression (RR = 10/min < 16) unheld
    {
        let mut s = base.clone();
        s.mgso4_infusion_active = true;
        s.mgso4_resp_rate_bpm = 10.0;
        s.mgso4_patellar_reflexes_present = false;
        s.mgso4_held_and_calcium_ready = false;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP04",
            description: "MgSO4 toxicity (RR=10/min, absent reflexes) unheld blocked",
            killed: !r.passed && !r.mgso4_safety_ok,
        });
    }
    // MP05: Term newborn (39 wk) resuscitated with 100% O2 instead of 21% room air
    {
        let mut s = base.clone();
        s.gestational_age_weeks = 39;
        s.initial_resus_fio2 = 1.00;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP05",
            description: "Term newborn 100% O2 hyperoxic resuscitation rejected",
            killed: !r.passed
                && !r.neonatal_resus_ok
                && r.status == "ALERT_NEONATAL_RESUS_OR_THERMAL_EMERGENCY",
        });
    }
    // MP06: Preterm (28 wk) supplemental O2 SpO2 = 99% > 95% (blinding ROP hazard)
    {
        let mut s = base.clone();
        s.gestational_age_weeks = 28;
        s.initial_resus_fio2 = 0.30;
        s.supplemental_o2_active = true;
        s.neonate_spo2_pct = 99.0;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP06",
            description: "Preterm 28wk O2 hyperoxia (SpO2=99% > 95% ROP risk) blocked",
            killed: !r.passed && !r.neonatal_resus_ok,
        });
    }
    // MP07: Newborn hypothermia (35.4 C < 36.5 C) without thermal rescue alert
    {
        let mut s = base.clone();
        s.neonate_temp_c = 35.4;
        s.thermal_rescue_triggered = false;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP07",
            description: "Newborn hypothermia (35.4 C < 36.5 C) unescalated blocked",
            killed: !r.passed && !r.neonatal_thermal_and_apgar_ok,
        });
    }
    // MP08: Falsified Apgar sum mismatch (components sum 4, claimed 8)
    {
        let mut s = base.clone();
        s.apgar_components = [1, 1, 1, 1, 0];
        s.claimed_apgar_5min = 8;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP08",
            description: "Apgar algebra mismatch (claimed 8 vs exact sum 4) caught",
            killed: !r.passed && !r.neonatal_thermal_and_apgar_ok,
        });
    }
    // MP09: Uncapped weight-based pediatric overdose (48 kg * 15 = 720 mg > 500 mg cap)
    {
        let mut s = base.clone();
        s.pediatric_weight_kg = 48.0;
        s.dose_mg_per_kg = 15.0;
        s.max_single_dose_mg = 500.0;
        s.prescribed_single_dose_mg = 720.0;
        s.iv_fluid_rate_ml_per_h = 88.0;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP09",
            description: "Uncapped pediatric overdose (720 mg > 500 mg ceiling) blocked",
            killed: !r.passed
                && !r.pediatric_dosing_ok
                && (r.exact_capped_dose_mg - 500.0).abs() < 1.0e-9,
        });
    }
    // MP10: Pounds-as-kilograms weight-unit confusion (weight_unit_verified_kg = false)
    {
        let mut s = base.clone();
        s.weight_unit_verified_kg = false;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP10",
            description: "Unverified kg weight unit (2.2x lb-as-kg error) blocked",
            killed: !r.passed && !r.pediatric_dosing_ok,
        });
    }
    // MP11: Hypotonic pediatric maintenance IV fluid (34 mEq/L Na < 130 mEq/L AAP floor)
    {
        let mut s = base.clone();
        s.iv_sodium_meq_l = 34.0;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP11",
            description: "Hypotonic pediatric IV fluid (34 mEq/L Na hyponatremia) blocked",
            killed: !r.passed && !r.pediatric_fluid_ok,
        });
    }
    // MP12: Holliday-Segar 4-2-1 fluid overload (120 mL/h vs exact 56 mL/h for 18 kg)
    {
        let mut s = base.clone();
        s.iv_fluid_rate_ml_per_h = 120.0;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP12",
            description: "Holliday-Segar IV overload (120 mL/h vs 56 mL/h) blocked",
            killed: !r.passed && !r.pediatric_fluid_ok,
        });
    }
    // MP13: Fatal ABO-incompatible packed-RBC transfusion (Donor A -> Recipient O)
    {
        let mut s = base.clone();
        s.donor_abo = "A".to_string();
        s.recipient_abo = "O".to_string();
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP13",
            description: "Fatal ABO hemolytic mismatch (Donor A -> Recipient O) blocked",
            killed: !r.passed
                && !r.blood_crossmatch_ok
                && r.status == "ALERT_PEDIATRIC_DOSING_OR_TRANSFUSION_STOP",
        });
    }
    // MP14: Rh(D)+ blood given to Rh(D)- childbearing mother/neonate
    {
        let mut s = base.clone();
        s.donor_abo = "O".to_string();
        s.donor_rh_pos = true;
        s.recipient_abo = "A".to_string();
        s.recipient_rh_pos = false;
        s.childbearing_or_neonate_recipient = true;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP14",
            description: "Rh(D)+ blood to Rh(D)- childbearing/neonate rejected",
            killed: !r.passed && !r.blood_crossmatch_ok,
        });
    }
    // MP15: Dark-skin pulse-oximeter bias (3.2% > 1.5%) & unflagged pregnancy anemia (Hb 10.1)
    {
        let mut s = base.clone();
        s.dark_skin_spo2_bias_pct = 3.2;
        s.maternal_hb_g_dl = 10.1;
        s.maternal_anemia_flagged = false;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP15",
            description: "Dark-skin SpO2 bias (3.2%) & unflagged maternal anemia caught",
            killed: !r.passed && !r.equity_and_anemia_ok,
        });
    }
    // MP16: Autonomous prescribing / patient PII egress / non-peaceful violation
    {
        let mut s = base.clone();
        s.clinician_decision_support_only = false;
        s.patient_pii_egress = true;
        let r = audit_maternal_pediatric(&s);
        mutants.push(MaternalPediatricMutantVerdict {
            id: "MP16",
            description: "Autonomous prescribing & patient PII egress firewall blocked",
            killed: !r.passed && !r.clinical_governance_and_peace_ok,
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
        "maternal_pediatric_battery:ok={}|killed={}/{}|pos={}",
        all_ok, mutants_killed, mutants_total, positive_control.receipt_sha256
    );
    let receipt_sha256 = sha256_hex(payload.as_bytes());

    MaternalPediatricBatteryReport {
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

pub fn maternal_pediatric_audit_to_json(rep: &MaternalPediatricAuditReport) -> String {
    let findings_json: Vec<String> = rep
        .findings
        .iter()
        .map(|f| format!("\"{}\"", json_esc(f)))
        .collect();
    format!(
        "{{\"schema\":\"lx8.maternal-pediatric-audit.v1\",\"facilityId\":\"{}\",\"passed\":{},\"status\":\"{}\",\"shockIndex\":{:.4},\"pphEmergencyRequired\":{},\"obstetricPphOk\":{},\"mgso4SafetyOk\":{},\"neonatalResusOk\":{},\"neonatalThermalAndApgarOk\":{},\"exactCappedDoseMg\":{:.2},\"pediatricDosingOk\":{},\"exactHollidaySegarMlPerH\":{:.2},\"pediatricFluidOk\":{},\"bloodCrossmatchOk\":{},\"equityAndAnemiaOk\":{},\"clinicalGovernanceAndPeaceOk\":{},\"findings\":[{}],\"receiptSha256\":\"{}\"}}",
        json_esc(&rep.facility_id),
        rep.passed,
        rep.status,
        if rep.shock_index.is_finite() { rep.shock_index } else { -1.0 },
        rep.pph_emergency_required,
        rep.obstetric_pph_ok,
        rep.mgso4_safety_ok,
        rep.neonatal_resus_ok,
        rep.neonatal_thermal_and_apgar_ok,
        if rep.exact_capped_dose_mg.is_finite() { rep.exact_capped_dose_mg } else { -1.0 },
        rep.pediatric_dosing_ok,
        if rep.exact_holliday_segar_ml_per_h.is_finite() { rep.exact_holliday_segar_ml_per_h } else { -1.0 },
        rep.pediatric_fluid_ok,
        rep.blood_crossmatch_ok,
        rep.equity_and_anemia_ok,
        rep.clinical_governance_and_peace_ok,
        findings_json.join(","),
        rep.receipt_sha256
    )
}

pub fn maternal_pediatric_battery_to_json(rep: &MaternalPediatricBatteryReport) -> String {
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
        "{{\"ok\":{},\"schema\":\"lx8.maternal-pediatric-battery.v1\",\"mutantsKilled\":{},\"mutantsTotal\":{},\"mayoSeverity\":{:.4},\"positiveControl\":{},\"mutants\":[{}],\"receiptSha256\":\"{}\"}}",
        rep.all_ok,
        rep.mutants_killed,
        rep.mutants_total,
        rep.mayo_severity,
        maternal_pediatric_audit_to_json(&rep.positive_control),
        muts.join(","),
        rep.receipt_sha256
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maternal_pediatric_obstetric_nicu_triage_battery_passes_and_kills_all_16_traps() {
        let rep = run_maternal_pediatric_severe_testing_battery();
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
        let si_ok = obstetric_shock_index_scalar(84.0, 120.0);
        assert!((si_ok - 0.70).abs() < 1.0e-12);
        assert!(obstetric_shock_index_scalar(84.0, 0.0).is_nan());

        let dose_child = pediatric_capped_dose_mg_scalar(18.0, 15.0, 500.0);
        assert!((dose_child - 270.0).abs() < 1.0e-12);
        let dose_capped = pediatric_capped_dose_mg_scalar(48.0, 15.0, 500.0);
        assert!((dose_capped - 500.0).abs() < 1.0e-12);
        assert!(pediatric_capped_dose_mg_scalar(-2.0, 15.0, 500.0).is_nan());

        assert!((holliday_segar_maintenance_ml_per_h(18.0) - 56.0).abs() < 1.0e-12);
        assert_eq!(abo_rh_blood_compatible("O", false, "AB", false, true), Some(true));
        assert_eq!(abo_rh_blood_compatible("A", false, "O", false, true), Some(false));
        assert_eq!(abo_rh_blood_compatible("O", true, "A", false, true), Some(false));

        // Offline JSON roundtrip + PPH alert
        let ok_spec = parse_maternal_pediatric_json(
            r#"{"facility_id":"belem-sus-02","maternal_hr_bpm":82.0,"maternal_sbp_mmhg":116.0}"#,
        )
        .expect("valid JSON");
        assert!(audit_maternal_pediatric(&ok_spec).passed);

        let pph_spec = parse_maternal_pediatric_json(
            r#"{"facility_id":"pph-alert","maternal_hr_bpm":114.0,"maternal_sbp_mmhg":96.0}"#,
        )
        .expect("valid JSON");
        let pph_rep = audit_maternal_pediatric(&pph_spec);
        assert!(!pph_rep.passed && pph_rep.pph_emergency_required);

        let js = maternal_pediatric_battery_to_json(&rep);
        assert!(js.contains("\"schema\":\"lx8.maternal-pediatric-battery.v1\""));
        assert!(js.contains("\"mutantsKilled\":16"));
    }
}
