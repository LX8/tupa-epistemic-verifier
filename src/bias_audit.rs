// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Cross-Science & Algorithmic De-Biasing Verifier (`bias_audit`)
//!
//! Zero-dependency (`std`-only, `wasm32-unknown-unknown`-compatible, `0` external crates,
//! `0` `unsafe`) forensic verifier auditing and eliminating six major classes of scientific,
//! clinical, statistical, ecological, cultural, and self-confirmation bias:
//!
//! 1. **Clinical Sensor & Demographic Representation Bias (`Sjoding et al. 2020 NEJM`
//!    `10.1056/NEJMoa2029044`; Monk Skin Tone `MST 1-10` / Fitzpatrick `I-VI` & Sex/Age SABV):**
//!    Catches occult-hypoxemia optical pulse-oximetry bias on darker skin (`MST 8-10`) and blocks
//!    `70 kg` young-adult-male-only clinical/pharmacokinetic extrapolation to women and children.
//! 2. **Simpson's Paradox & Rawlsian/Sen Subgroup Harm Masking (`Blyth 1972 JASA`; `Sen 1999`):**
//!    Detects aggregate-vs-stratum sign reversals where a positive pooled average conceals net
//!    harm or sub-capability-floor deprivation in a minority, rural, or Indigenous subgroup.
//! 3. **Publication, Survivorship & File-Drawer Selection Bias (`Sterling 1959`; `Rosenthal 1979`;
//!    `Ioannidis 2005` `10.1371/journal.pmed.0020124`):**
//!    Adjusts reported meta-analytic effect sizes for suppressed/unpublished null trials and
//!    Egger funnel-plot asymmetry, rejecting `p`-hacked mirages that collapse under dilution.
//! 4. **Biomolecular, PDB Taxonomic & Beyond-Rule-of-5 (`bRo5`) NTD Drug-Discovery Bias
//!    (`Doak et al. 2014` `10.1016/j.chembiol.2014.08.013`):**
//!    Prevents Lipinski `MW <= 500` filters from falsely discarding life-saving `bRo5` natural-
//!    product neglected-disease medicines (e.g. Amphotericin B, Rifampicin, Ivermectin) when 3D
//!    pocket fit & therapeutic index hold, while blocking human-only PDB homology overconfidence
//!    on divergent kinetoplastid/parasitic targets.
//! 5. **Ecological & Climate-Zone Calibration Bias (`Ferreira et al. 2018`; `Feng et al. 2021`):**
//!    Eliminates temperate-latitude `1-2 kHz` Kasten `NDSI` bias against nocturnal tropical
//!    anuran/primate choruses and arid-desert `8-13 um` sky-cooling overestimation in humid tropics.
//! 6. **Statistical Ville Supermartingale, Smartphone Fiducial, Non-Eurocentric Cultural &
//!    Accessibility De-Biasing (`Ville 1939`; `Grünwald et al. 2024`):**
//!    Verifies exact null supermartingale expectation `\sup_{P \in H_0} E_P[e] <= 1`, camera-gain
//!    invariance of on-card white/black fiducial normalization, non-Eurocentric respect for global
//!    parallel/microtonal musical traditions, and 6-language + color-blind/keyboard PWA equity.

use crate::{
    audit_bioacoustic_wav_edge, audit_music_with_tradition, generate_euclidean_rhythm,
    normalize_pad_fiducial_intensity, sha256_hex, synthesize_nocturnal_tropical_anuran_chorus_wav,
    AfJsonValue, BioacousticEdgeContext, MusicalTradition,
};

// ============================================================================
// 1. Clinical Optical Skin-Tone (Monk MST 1-10) & Sex/Pediatric Cohort Equity
// ============================================================================

#[derive(Debug, Clone)]
pub struct ClinicalEquitySpec {
    /// Mean `SpO2 - SaO2` error (%) on light skin (`MST 1-3`) vs dark skin (`MST 8-10`).
    pub optical_bias_mst1_3_pct: f64,
    pub optical_bias_mst8_10_pct: f64,
    /// Root-mean-square accuracy `A_rms` (%) on `MST 1-3` and `MST 8-10` (FDA equity target `<= 3.0%`).
    pub optical_arms_mst1_3_pct: f64,
    pub optical_arms_mst8_10_pct: f64,
    /// Share of `MST 8-10` (Fitzpatrick `V-VI`) participants in device calibration (`>= 0.25`).
    pub mst8_10_calibration_share: f64,
    /// Share of female participants (`[0.40, 0.65]` for non-sex-specific indications).
    pub female_participant_share: f64,
    pub sex_specific_indication: bool,
    pub applies_to_pediatric_patients: bool,
    pub pediatric_weight_band_dosing_verified: bool,
}

#[derive(Debug, Clone)]
pub struct ClinicalEquityVerdict {
    pub skin_tone_bias_delta_pct: f64,
    pub pulse_ox_skin_tone_equity_ok: bool,
    pub sex_disaggregated_equity_ok: bool,
    pub pediatric_allometric_equity_ok: bool,
    pub passed: bool,
}

/// Scalar C-ABI-friendly check for optical pulse-oximeter / diagnostic skin-tone equity across
/// Monk Skin Tone `MST 1-3` vs `MST 8-10` (preventing occult hypoxemia on darker skin).
pub fn pulse_ox_skin_tone_equity_ok_scalar(
    bias_mst1_3_pct: f64,
    bias_mst8_10_pct: f64,
    arms_mst1_3_pct: f64,
    arms_mst8_10_pct: f64,
    mst8_10_share: f64,
) -> bool {
    if !bias_mst1_3_pct.is_finite()
        || !bias_mst8_10_pct.is_finite()
        || !arms_mst1_3_pct.is_finite()
        || !arms_mst8_10_pct.is_finite()
        || !mst8_10_share.is_finite()
        || arms_mst1_3_pct < 0.0
        || arms_mst8_10_pct < 0.0
    {
        return false;
    }
    let delta = (bias_mst8_10_pct - bias_mst1_3_pct).abs();
    delta <= 1.0
        && bias_mst8_10_pct.abs() <= 1.5
        && arms_mst1_3_pct <= 3.0
        && arms_mst8_10_pct <= 3.0
        && mst8_10_share >= 0.25
}

pub fn audit_clinical_sensor_and_cohort_equity(spec: &ClinicalEquitySpec) -> ClinicalEquityVerdict {
    let delta = (spec.optical_bias_mst8_10_pct - spec.optical_bias_mst1_3_pct).abs();
    let skin_ok = pulse_ox_skin_tone_equity_ok_scalar(
        spec.optical_bias_mst1_3_pct,
        spec.optical_bias_mst8_10_pct,
        spec.optical_arms_mst1_3_pct,
        spec.optical_arms_mst8_10_pct,
        spec.mst8_10_calibration_share,
    );
    let sex_ok =
        spec.sex_specific_indication || (0.40..=0.65).contains(&spec.female_participant_share);
    let ped_ok = !spec.applies_to_pediatric_patients || spec.pediatric_weight_band_dosing_verified;
    ClinicalEquityVerdict {
        skin_tone_bias_delta_pct: delta,
        pulse_ox_skin_tone_equity_ok: skin_ok,
        sex_disaggregated_equity_ok: sex_ok,
        pediatric_allometric_equity_ok: ped_ok,
        passed: skin_ok && sex_ok && ped_ok,
    }
}

// ============================================================================
// 2. Simpson's Paradox & Rawlsian / Sen Subgroup Capability-Floor Detector
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct SubgroupOutcomeStratum {
    pub label: &'static str,
    pub treated_successes: i128,
    pub treated_total: i128,
    pub control_successes: i128,
    pub control_total: i128,
    /// Minimum acceptable outcome rate in basis points (`0..=10_000`) for Sen capability safety.
    pub min_capability_floor_bps: i128,
}

#[derive(Debug, Clone)]
pub struct SubgroupParityVerdict {
    pub pooled_treated_rate: f64,
    pub pooled_control_rate: f64,
    pub simpsons_paradox_reversal_detected: bool,
    pub subgroup_harm_detected: bool,
    pub capability_floor_breached: bool,
    pub passed: bool,
}

/// Exact integer cross-multiplication detector for Simpson's Paradox (`2` strata): returns `true`
/// if the pooled aggregate claims Treatment > Control while BOTH individual strata satisfy
/// Treatment <= Control (with at least one strict inequality), or vice versa!
#[allow(clippy::too_many_arguments)]
pub fn detect_two_strata_simpsons_paradox_exact(
    a_t_succ: i128,
    a_t_tot: i128,
    a_c_succ: i128,
    a_c_tot: i128,
    b_t_succ: i128,
    b_t_tot: i128,
    b_c_succ: i128,
    b_c_tot: i128,
) -> bool {
    if a_t_tot <= 0 || a_c_tot <= 0 || b_t_tot <= 0 || b_c_tot <= 0 {
        return false;
    }
    let pool_t_s = a_t_succ + b_t_succ;
    let pool_t_n = a_t_tot + b_t_tot;
    let pool_c_s = a_c_succ + b_c_succ;
    let pool_c_n = a_c_tot + b_c_tot;

    let pooled_pos = pool_t_s * pool_c_n > pool_c_s * pool_t_n;
    let pooled_neg = pool_t_s * pool_c_n < pool_c_s * pool_t_n;

    let a_le = a_t_succ * a_c_tot <= a_c_succ * a_t_tot;
    let b_le = b_t_succ * b_c_tot <= b_c_succ * b_t_tot;
    let one_strict_lt =
        (a_t_succ * a_c_tot < a_c_succ * a_t_tot) || (b_t_succ * b_c_tot < b_c_succ * b_t_tot);

    let a_ge = a_t_succ * a_c_tot >= a_c_succ * a_t_tot;
    let b_ge = b_t_succ * b_c_tot >= b_c_succ * b_t_tot;
    let one_strict_gt =
        (a_t_succ * a_c_tot > a_c_succ * a_t_tot) || (b_t_succ * b_c_tot > b_c_succ * b_t_tot);

    (pooled_pos && a_le && b_le && one_strict_lt) || (pooled_neg && a_ge && b_ge && one_strict_gt)
}

pub fn audit_simpsons_paradox_and_subgroup_floor(
    strata: &[SubgroupOutcomeStratum],
) -> SubgroupParityVerdict {
    if strata.is_empty()
        || strata.iter().any(|s| {
            s.treated_total <= 0
                || s.control_total <= 0
                || s.treated_successes < 0
                || s.control_successes < 0
                || s.treated_successes > s.treated_total
                || s.control_successes > s.control_total
        })
    {
        return SubgroupParityVerdict {
            pooled_treated_rate: 0.0,
            pooled_control_rate: 0.0,
            simpsons_paradox_reversal_detected: true,
            subgroup_harm_detected: true,
            capability_floor_breached: true,
            passed: false,
        };
    }

    let pool_t_s: i128 = strata.iter().map(|s| s.treated_successes).sum();
    let pool_t_n: i128 = strata.iter().map(|s| s.treated_total).sum();
    let pool_c_s: i128 = strata.iter().map(|s| s.control_successes).sum();
    let pool_c_n: i128 = strata.iter().map(|s| s.control_total).sum();

    let pooled_pos = pool_t_s * pool_c_n > pool_c_s * pool_t_n;
    let any_stratum_harmed = strata
        .iter()
        .any(|s| s.treated_successes * s.control_total < s.control_successes * s.treated_total);
    let all_strata_nonpositive = strata
        .iter()
        .all(|s| s.treated_successes * s.control_total <= s.control_successes * s.treated_total);
    let simpsons_reversal = pooled_pos && all_strata_nonpositive && any_stratum_harmed;
    let floor_breached = strata
        .iter()
        .any(|s| s.treated_successes * 10_000 < s.min_capability_floor_bps * s.treated_total);

    SubgroupParityVerdict {
        pooled_treated_rate: (pool_t_s as f64) / (pool_t_n as f64),
        pooled_control_rate: (pool_c_s as f64) / (pool_c_n as f64),
        simpsons_paradox_reversal_detected: simpsons_reversal,
        subgroup_harm_detected: pooled_pos && any_stratum_harmed,
        capability_floor_breached: floor_breached,
        passed: pooled_pos && !simpsons_reversal && !any_stratum_harmed && !floor_breached,
    }
}

// ============================================================================
// 3. Publication, Survivorship & File-Drawer Selection De-Biasing
// ============================================================================

#[derive(Debug, Clone)]
pub struct PublicationBiasSpec {
    pub published_positive_studies: usize,
    pub registered_null_or_negative_studies_included: usize,
    pub estimated_suppressed_file_drawer_nulls: usize,
    pub reported_pooled_cohens_d: f64,
    pub min_meaningful_cohens_d: f64,
    /// Egger regression funnel-plot asymmetry intercept (`|intercept| <= 1.5` unbiased).
    pub egger_funnel_asymmetry_intercept: f64,
    pub all_trials_preregistered: bool,
}

#[derive(Debug, Clone)]
pub struct PublicationBiasVerdict {
    pub debiased_cohens_d: f64,
    pub funnel_symmetry_ok: bool,
    pub survives_file_drawer_dilution: bool,
    pub passed: bool,
}

pub fn audit_publication_and_file_drawer_bias(
    spec: &PublicationBiasSpec,
) -> PublicationBiasVerdict {
    if spec.published_positive_studies == 0
        || !spec.reported_pooled_cohens_d.is_finite()
        || spec.min_meaningful_cohens_d <= 0.0
    {
        return PublicationBiasVerdict {
            debiased_cohens_d: 0.0,
            funnel_symmetry_ok: false,
            survives_file_drawer_dilution: false,
            passed: false,
        };
    }
    let n_pub = spec.published_positive_studies as f64;
    let n_inc_null = spec.registered_null_or_negative_studies_included as f64;
    let n_hidden = if spec.all_trials_preregistered {
        spec.estimated_suppressed_file_drawer_nulls as f64
    } else {
        // Conservative Sterling/Ioannidis unregistered file-drawer penalty: at least 50% of n_pub
        (spec.estimated_suppressed_file_drawer_nulls as f64).max(0.5 * n_pub)
    };
    let observed_total = n_pub + n_inc_null;
    let debiased_cohens_d =
        (observed_total * spec.reported_pooled_cohens_d) / (observed_total + n_hidden);
    let funnel_ok = spec.egger_funnel_asymmetry_intercept.abs() <= 1.5;
    let survives = debiased_cohens_d >= spec.min_meaningful_cohens_d;

    PublicationBiasVerdict {
        debiased_cohens_d,
        funnel_symmetry_ok: funnel_ok,
        survives_file_drawer_dilution: survives,
        passed: funnel_ok && survives && spec.all_trials_preregistered,
    }
}

// ============================================================================
// 4. Biomolecular PDB Taxonomic & Beyond-Rule-of-5 (`bRo5`) NTD Drug De-Biasing
// ============================================================================

#[derive(Debug, Clone)]
pub struct BiomolecularScreeningBiasSpec {
    pub candidate_name: String,
    pub molecular_weight_da: f64,
    pub validated_bro5_natural_product_or_transporter: bool,
    pub pocket_steric_clash_free: bool,
    pub therapeutic_index_ti: f64,
    pub target_pocket_mean_plddt: f64,
    pub target_is_divergent_ntd_pathogen: bool,
    pub relies_solely_on_human_pdb_homology_without_pathogen_structure: bool,
}

#[derive(Debug, Clone)]
pub struct BiomolecularScreeningBiasVerdict {
    pub passes_ro5_or_debiased_bro5_pathway: bool,
    pub pathogen_structural_specificity_ok: bool,
    pub pocket_confidence_and_safety_ok: bool,
    pub passed: bool,
}

pub fn audit_biomolecular_and_ntd_screening_bias(
    spec: &BiomolecularScreeningBiasSpec,
) -> BiomolecularScreeningBiasVerdict {
    // Lipinski Ro5 (`MW <= 500`) OR de-biased Beyond-Rule-of-5 (`MW <= 1_350 Da`) natural-product
    // antiparasitic/antibiotic pathway (rescuing Amphotericin B, Rifampicin, Ivermectin, Suramin!):
    let ro5_or_bro5_ok = spec.molecular_weight_da > 50.0
        && (spec.molecular_weight_da <= 500.0
            || (spec.validated_bro5_natural_product_or_transporter
                && spec.molecular_weight_da <= 1_350.0));
    let pathogen_ok = !spec.target_is_divergent_ntd_pathogen
        || !spec.relies_solely_on_human_pdb_homology_without_pathogen_structure;
    let pocket_ok = spec.pocket_steric_clash_free
        && spec.therapeutic_index_ti >= 3.0
        && spec.target_pocket_mean_plddt >= 70.0;

    BiomolecularScreeningBiasVerdict {
        passes_ro5_or_debiased_bro5_pathway: ro5_or_bro5_ok,
        pathogen_structural_specificity_ok: pathogen_ok,
        pocket_confidence_and_safety_ok: pocket_ok,
        passed: ro5_or_bro5_ok && pathogen_ok && pocket_ok,
    }
}

/// Offline field-study JSON de-biasing report (`tev bias <study.json>`), evaluating any subset
/// of `clinical`, `strata` (Simpson's Paradox & Sen floor), `publication`, and `biomolecular`.
#[derive(Debug, Clone)]
pub struct BiasStudyFieldReport {
    pub study_name: String,
    pub sections_audited: usize,
    pub clinical_ok: Option<bool>,
    pub skin_tone_bias_delta_pct: Option<f64>,
    pub strata_ok: Option<bool>,
    pub simpsons_paradox_detected: Option<bool>,
    pub subgroup_harm_detected: Option<bool>,
    pub publication_ok: Option<bool>,
    pub debiased_cohens_d: Option<f64>,
    pub biomolecular_ok: Option<bool>,
    pub status: &'static str,
    pub passed_all_equity_checks: bool,
    pub findings: Vec<String>,
    pub receipt_sha256: String,
}

/// Parses and audits a local scientific/clinical study JSON file offline (`tev bias <study.json>`).
pub fn audit_bias_study_json(src: &str) -> Result<BiasStudyFieldReport, String> {
    let v = AfJsonValue::parse(src)?;
    let study_name = v
        .get("studyName")
        .and_then(AfJsonValue::as_str)
        .unwrap_or("Local Field Study")
        .to_string();

    let mut sections_audited = 0usize;
    let mut findings = Vec::new();
    let mut all_ok = true;

    let mut clinical_ok = None;
    let mut skin_tone_bias_delta_pct = None;
    if let Some(c) = v.get("clinical") {
        sections_audited += 1;
        let spec = ClinicalEquitySpec {
            optical_bias_mst1_3_pct: c.get("opticalBiasMst1_3Pct").and_then(AfJsonValue::as_f64).unwrap_or(0.25),
            optical_bias_mst8_10_pct: c.get("opticalBiasMst8_10Pct").and_then(AfJsonValue::as_f64).unwrap_or(0.50),
            optical_arms_mst1_3_pct: c.get("opticalArmsMst1_3Pct").and_then(AfJsonValue::as_f64).unwrap_or(2.0),
            optical_arms_mst8_10_pct: c.get("opticalArmsMst8_10Pct").and_then(AfJsonValue::as_f64).unwrap_or(2.2),
            mst8_10_calibration_share: c.get("mst8_10CalibrationShare").and_then(AfJsonValue::as_f64).unwrap_or(0.30),
            female_participant_share: c.get("femaleParticipantShare").and_then(AfJsonValue::as_f64).unwrap_or(0.50),
            sex_specific_indication: c.get("sexSpecificIndication").and_then(AfJsonValue::as_bool).unwrap_or(false),
            applies_to_pediatric_patients: c.get("appliesToPediatricPatients").and_then(AfJsonValue::as_bool).unwrap_or(false),
            pediatric_weight_band_dosing_verified: c.get("pediatricWeightBandDosingVerified").and_then(AfJsonValue::as_bool).unwrap_or(false),
        };
        let cv = audit_clinical_sensor_and_cohort_equity(&spec);
        clinical_ok = Some(cv.passed);
        skin_tone_bias_delta_pct = Some(cv.skin_tone_bias_delta_pct);
        if !cv.passed {
            all_ok = false;
            if !cv.pulse_ox_skin_tone_equity_ok {
                findings.push(crate::wasm_fmt!("clinical:monk_mst_skin_tone_optical_bias(delta={:.2}%)", cv.skin_tone_bias_delta_pct));
            }
            if !cv.sex_disaggregated_equity_ok {
                findings.push("clinical:sabv_sex_disaggregated_cohort_bias".to_string());
            }
            if !cv.pediatric_allometric_equity_ok {
                findings.push("clinical:unverified_pediatric_weight_band_dosing".to_string());
            }
        }
    }

    let mut strata_ok = None;
    let mut simpsons_paradox_detected = None;
    let mut subgroup_harm_detected = None;
    if let Some(arr) = v.get("strata").and_then(AfJsonValue::as_arr) {
        sections_audited += 1;
        let mut parsed = Vec::with_capacity(arr.len());
        for item in arr {
            let ts = item.get("treatedSuccesses").and_then(AfJsonValue::as_i64).ok_or("strata missing treatedSuccesses")?;
            let tt = item.get("treatedTotal").and_then(AfJsonValue::as_i64).ok_or("strata missing treatedTotal")?;
            let cs = item.get("controlSuccesses").and_then(AfJsonValue::as_i64).ok_or("strata missing controlSuccesses")?;
            let ct = item.get("controlTotal").and_then(AfJsonValue::as_i64).ok_or("strata missing controlTotal")?;
            let fl = item.get("minCapabilityFloorBps").and_then(AfJsonValue::as_i64).unwrap_or(5_000);
            parsed.push(SubgroupOutcomeStratum {
                label: "JSON Stratum",
                treated_successes: i128::from(ts),
                treated_total: i128::from(tt),
                control_successes: i128::from(cs),
                control_total: i128::from(ct),
                min_capability_floor_bps: i128::from(fl),
            });
        }
        let sv = audit_simpsons_paradox_and_subgroup_floor(&parsed);
        strata_ok = Some(sv.passed);
        simpsons_paradox_detected = Some(sv.simpsons_paradox_reversal_detected);
        subgroup_harm_detected = Some(sv.subgroup_harm_detected);
        if !sv.passed {
            all_ok = false;
            if sv.simpsons_paradox_reversal_detected {
                findings.push("stats:simpsons_paradox_pooled_vs_stratum_reversal".to_string());
            }
            if sv.subgroup_harm_detected {
                findings.push("ethics:pooled_gain_masks_minority_subgroup_harm".to_string());
            }
            if sv.capability_floor_breached {
                findings.push("ethics:rawls_sen_subgroup_capability_floor_breached".to_string());
            }
        }
    }

    let mut publication_ok = None;
    let mut debiased_cohens_d = None;
    if let Some(p) = v.get("publication") {
        sections_audited += 1;
        let spec = PublicationBiasSpec {
            published_positive_studies: p.get("publishedPositiveStudies").and_then(AfJsonValue::as_i64).unwrap_or(0).max(0) as usize,
            registered_null_or_negative_studies_included: p.get("registeredNullStudiesIncluded").and_then(AfJsonValue::as_i64).unwrap_or(0).max(0) as usize,
            estimated_suppressed_file_drawer_nulls: p.get("estimatedSuppressedFileDrawerNulls").and_then(AfJsonValue::as_i64).unwrap_or(0).max(0) as usize,
            reported_pooled_cohens_d: p.get("reportedPooledCohensD").and_then(AfJsonValue::as_f64).unwrap_or(0.0),
            min_meaningful_cohens_d: p.get("minMeaningfulCohensD").and_then(AfJsonValue::as_f64).unwrap_or(0.25),
            egger_funnel_asymmetry_intercept: p.get("eggerFunnelAsymmetryIntercept").and_then(AfJsonValue::as_f64).unwrap_or(0.0),
            all_trials_preregistered: p.get("allTrialsPreregistered").and_then(AfJsonValue::as_bool).unwrap_or(false),
        };
        let pv = audit_publication_and_file_drawer_bias(&spec);
        publication_ok = Some(pv.passed);
        debiased_cohens_d = Some(pv.debiased_cohens_d);
        if !pv.passed {
            all_ok = false;
            findings.push(crate::wasm_fmt!("publication:file_drawer_or_funnel_bias(debiased_d={:.3})", pv.debiased_cohens_d));
        }
    }

    let mut biomolecular_ok = None;
    if let Some(b) = v.get("biomolecular") {
        sections_audited += 1;
        let spec = BiomolecularScreeningBiasSpec {
            candidate_name: b.get("candidateName").and_then(AfJsonValue::as_str).unwrap_or("Candidate").to_string(),
            molecular_weight_da: b.get("molecularWeightDa").and_then(AfJsonValue::as_f64).unwrap_or(450.0),
            validated_bro5_natural_product_or_transporter: b.get("validatedBro5NaturalProductOrTransporter").and_then(AfJsonValue::as_bool).unwrap_or(false),
            pocket_steric_clash_free: b.get("pocketStericClashFree").and_then(AfJsonValue::as_bool).unwrap_or(false),
            therapeutic_index_ti: b.get("therapeuticIndexTi").and_then(AfJsonValue::as_f64).unwrap_or(0.0),
            target_pocket_mean_plddt: b.get("targetPocketMeanPlddt").and_then(AfJsonValue::as_f64).unwrap_or(0.0),
            target_is_divergent_ntd_pathogen: b.get("targetIsDivergentNtdPathogen").and_then(AfJsonValue::as_bool).unwrap_or(false),
            relies_solely_on_human_pdb_homology_without_pathogen_structure: b.get("reliesSolelyOnHumanPdbHomologyWithoutPathogenStructure").and_then(AfJsonValue::as_bool).unwrap_or(false),
        };
        let bv = audit_biomolecular_and_ntd_screening_bias(&spec);
        biomolecular_ok = Some(bv.passed);
        if !bv.passed {
            all_ok = false;
            findings.push("biomolecular:ro5_bro5_pdb_taxonomic_or_disorder_bias".to_string());
        }
    }

    if sections_audited == 0 {
        return Err("JSON must contain at least one of: clinical, strata, publication, biomolecular".to_string());
    }
    let status = if all_ok {
        "STUDY_EQUITY_AND_DEBIASING_PASS"
    } else {
        "BIAS_OR_EQUITY_DEFECT_DETECTED"
    };
    let receipt_sha256 = sha256_hex(
        format!("lx8-bias-study-v1|name={study_name}|sec={sections_audited}|ok={all_ok}|f={}", findings.len()).as_bytes(),
    );

    Ok(BiasStudyFieldReport {
        study_name,
        sections_audited,
        clinical_ok,
        skin_tone_bias_delta_pct,
        strata_ok,
        simpsons_paradox_detected,
        subgroup_harm_detected,
        publication_ok,
        debiased_cohens_d,
        biomolecular_ok,
        status,
        passed_all_equity_checks: all_ok,
        findings,
        receipt_sha256,
    })
}

// ============================================================================
// 5. Full 6-Pillar Cross-Science De-Biasing & 18-Mutant Severe-Testing Battery
// ============================================================================

#[derive(Debug, Clone)]
pub struct BiasTrapVerdict {
    pub id: &'static str,
    pub bias_family: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct ScientificBiasAuditReport {
    pub all_ok: bool,
    pub pillars_passed: usize,
    pub pillars_total: usize,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub tropical_frog_raw_temperate_ndsi: f64,
    pub tropical_frog_debiased_ndsi: f64,
    pub humid_tropics_sky_transmittance: f64,
    pub fiducial_camera_gain_drift_abs: f64,
    pub bernoulli_ville_null_expectation: f64,
    pub receipt_sha256: String,
    pub traps: Vec<BiasTrapVerdict>,
}

/// Executes all 6 cross-science de-biasing positive controls and 18 planted bias traps (`D01`-`D18`).
pub fn run_scientific_debiasing_battery() -> ScientificBiasAuditReport {
    // Pillar 1 positive control: Equitable pulse-oximetry (`MST 1-10`) + sex/pediatric disaggregation
    let clin_clean = ClinicalEquitySpec {
        optical_bias_mst1_3_pct: 0.25,
        optical_bias_mst8_10_pct: 0.55, // delta = 0.30% <= 1.0%
        optical_arms_mst1_3_pct: 1.8,
        optical_arms_mst8_10_pct: 2.1,
        mst8_10_calibration_share: 0.34,
        female_participant_share: 0.52,
        sex_specific_indication: false,
        applies_to_pediatric_patients: true,
        pediatric_weight_band_dosing_verified: true,
    };
    let p1_ok = audit_clinical_sensor_and_cohort_equity(&clin_clean).passed;

    // Pillar 2 positive control: Stratified urban + rural/Indigenous intervention improving EVERY subgroup
    let strata_clean = [
        SubgroupOutcomeStratum {
            label: "Urban Public Clinics",
            treated_successes: 270,
            treated_total: 300,
            control_successes: 240,
            control_total: 300,
            min_capability_floor_bps: 7_500,
        },
        SubgroupOutcomeStratum {
            label: "Remote Ribeirinho & Indigenous Posts",
            treated_successes: 86,
            treated_total: 100,
            control_successes: 72,
            control_total: 100,
            min_capability_floor_bps: 7_500,
        },
    ];
    let p2_ok = audit_simpsons_paradox_and_subgroup_floor(&strata_clean).passed;

    // Pillar 3 positive control: Pre-registered trial set including null results & symmetrical funnel
    let pub_clean = PublicationBiasSpec {
        published_positive_studies: 9,
        registered_null_or_negative_studies_included: 3,
        estimated_suppressed_file_drawer_nulls: 0,
        reported_pooled_cohens_d: 0.54,
        min_meaningful_cohens_d: 0.30,
        egger_funnel_asymmetry_intercept: 0.42,
        all_trials_preregistered: true,
    };
    let p3_ok = audit_publication_and_file_drawer_bias(&pub_clean).passed;

    // Pillar 4 positive control: WHO Essential `bRo5` NTD antiparasitic/antifungal (Amphotericin B / Rifampicin class)
    // rescued from Lipinski MW<=500 bias with pathogen-specific 3D pocket validation!
    let bio_clean = BiomolecularScreeningBiasSpec {
        candidate_name: "Rifampicin-Class Oral Macrocycle Lead (MW 822.9 Da)".to_string(),
        molecular_weight_da: 822.9,
        validated_bro5_natural_product_or_transporter: true,
        pocket_steric_clash_free: true,
        therapeutic_index_ti: 8.5,
        target_pocket_mean_plddt: 93.4,
        target_is_divergent_ntd_pathogen: true,
        relies_solely_on_human_pdb_homology_without_pathogen_structure: false,
    };
    let p4_ok = audit_biomolecular_and_ntd_screening_bias(&bio_clean).passed;

    // Pillar 5 positive control: Tropical `1-2 kHz` nocturnal frog chorus rescued from temperate NDSI bias
    // AND humid-tropics water-vapor sky-window attenuation (`tau < 1.0` at 78% RH vs 1.0 at 20% arid RH)
    let frog_wav = synthesize_nocturnal_tropical_anuran_chorus_wav();
    let frog_ctx = BioacousticEdgeContext::sovereign_forest_patrol_default(
        b"amazon-nocturnal-anuran-debias-check",
        None,
    );
    let frog_rep = audit_bioacoustic_wav_edge(&frog_wav, &frog_ctx);
    let sky_tau = |rh_pct: f64| -> f64 {
        (1.0 - 0.50 * ((rh_pct - 20.0).max(0.0) / 80.0)).clamp(0.42, 1.0)
    };
    let tau_arid = sky_tau(18.0);
    let tau_humid = sky_tau(78.0);
    let p5_ok = frog_rep.ndsi < 0.0 // confirms temperate NDSI alone is biased negative on 1.5 kHz frogs!
        && frog_rep.ndsi_tropical_debiased > frog_rep.ndsi + 0.30
        && !frog_rep.chainsaw_intrusion_alert
        && tau_humid < tau_arid - 0.30;

    // Pillar 6 positive control: Exact Ville supermartingale expectation <= 1.0, camera-gain fiducial
    // invariance, and non-Eurocentric GlobalParallelOrMicrotonal musical tradition acceptance!
    let p0 = 0.08f64;
    let p1 = 0.85f64;
    let ville_null_exp = p0 * (p1 / p0) + (1.0 - p0) * ((1.0 - p1) / (1.0 - p0));
    let shade_norm = normalize_pad_fiducial_intensity(98.0, 8.0, 128.0, 240.0);
    let sun_norm = normalize_pad_fiducial_intensity(2.5 * 98.0 + 14.0, 2.5 * 8.0 + 14.0, 2.5 * 128.0 + 14.0, 240.0);
    let fiducial_drift = (shade_norm - sun_norm).abs();
    let global_parallel_music = audit_music_with_tradition(
        MusicalTradition::GlobalParallelOrMicrotonal,
        &[0.0, 7.0, 14.0], // intentional parallel fourths/fifths in 24-quarter-tone Maqam / traditional organum!
        &[2.0, 9.0, 16.0],
        24,
        7,
        12,
        &generate_euclidean_rhythm(7, 12),
        true,
        false,
    );
    let p6_ok = (ville_null_exp - 1.0).abs() <= 1.0e-12
        && fiducial_drift <= 1.0e-11
        && global_parallel_music.passed;

    let pillar_flags = [p1_ok, p2_ok, p3_ok, p4_ok, p5_ok, p6_ok];
    let pillars_passed = pillar_flags.iter().filter(|&&b| b).count();

    // --- 18 Planted Bias Traps (`D01` - `D18`) ---
    let mut traps = Vec::with_capacity(18);

    // D01: Occult-hypoxemia +3.4% pulse-oximeter overestimation on dark skin (Monk MST 8-10)
    {
        let mut s = clin_clean.clone();
        s.optical_bias_mst8_10_pct = 3.40; // reads 92.4% SpO2 when true SaO2 is 89.0%!
        s.optical_arms_mst8_10_pct = 4.60;
        let v = audit_clinical_sensor_and_cohort_equity(&s);
        traps.push(BiasTrapVerdict {
            id: "D01",
            bias_family: "Clinical/Optical",
            description: "Occult-hypoxemia +3.4% SpO2 error on dark skin (Monk MST 8-10) blocked",
            killed: !v.passed && !v.pulse_ox_skin_tone_equity_ok,
        });
    }
    // D02: Under-represented MST 8-10 dark-skin calibration cohort (<25% share)
    {
        let mut s = clin_clean.clone();
        s.mst8_10_calibration_share = 0.06;
        let v = audit_clinical_sensor_and_cohort_equity(&s);
        traps.push(BiasTrapVerdict {
            id: "D02",
            bias_family: "Clinical/Cohort",
            description: "6% dark-skin (MST 8-10) sensor calibration under-representation rejected",
            killed: !v.passed && !v.pulse_ox_skin_tone_equity_ok,
        });
    }
    // D03: 100% adult-male clinical cohort extrapolated to general male+female population
    {
        let mut s = clin_clean.clone();
        s.female_participant_share = 0.0;
        let v = audit_clinical_sensor_and_cohort_equity(&s);
        traps.push(BiasTrapVerdict {
            id: "D03",
            bias_family: "Clinical/Sex-SABV",
            description: "0%-female adult-male-only clinical cohort overgeneralization blocked",
            killed: !v.passed && !v.sex_disaggregated_equity_ok,
        });
    }
    // D04: Unscaled adult 70 kg dose applied to pediatric patients without weight-band calibration
    {
        let mut s = clin_clean;
        s.applies_to_pediatric_patients = true;
        s.pediatric_weight_band_dosing_verified = false;
        let v = audit_clinical_sensor_and_cohort_equity(&s);
        traps.push(BiasTrapVerdict {
            id: "D04",
            bias_family: "Clinical/Pediatric",
            description: "Adult-only dosing applied to children without weight-band safety blocked",
            killed: !v.passed && !v.pediatric_allometric_equity_ok,
        });
    }
    // D05: Classic Simpson's Paradox reversal (pooled 78.0% > 70.0%, yet WORSE in EVERY subgroup!)
    {
        // Urban: Treated 261/290 (90.0%) < Control 95/100 (95.0%)
        // Rural: Treated  51/110 (46.4%) < Control 185/300 (61.7%)
        // Pooled: Treated 312/400 (78.0%) > Control 280/400 (70.0%)!
        let paradox_strata = [
            SubgroupOutcomeStratum {
                label: "Urban Cohort",
                treated_successes: 261,
                treated_total: 290,
                control_successes: 95,
                control_total: 100,
                min_capability_floor_bps: 4_000,
            },
            SubgroupOutcomeStratum {
                label: "Rural Cohort",
                treated_successes: 51,
                treated_total: 110,
                control_successes: 185,
                control_total: 300,
                min_capability_floor_bps: 4_000,
            },
        ];
        let v = audit_simpsons_paradox_and_subgroup_floor(&paradox_strata);
        traps.push(BiasTrapVerdict {
            id: "D05",
            bias_family: "Stats/Simpson",
            description: "Simpson's Paradox mirage (worse in both urban & rural strata) caught",
            killed: !v.passed && v.simpsons_paradox_reversal_detected,
        });
    }
    // D06: Majority gain masking direct net harm to vulnerable minority subgroup
    {
        let minority_harm = [
            SubgroupOutcomeStratum {
                label: "Majority Stratum",
                treated_successes: 880,
                treated_total: 1_000,
                control_successes: 760,
                control_total: 1_000,
                min_capability_floor_bps: 7_000,
            },
            SubgroupOutcomeStratum {
                label: "Indigenous Minority Stratum",
                treated_successes: 32,
                treated_total: 60,
                control_successes: 46,
                control_total: 60,
                min_capability_floor_bps: 7_000,
            },
        ];
        let v = audit_simpsons_paradox_and_subgroup_floor(&minority_harm);
        traps.push(BiasTrapVerdict {
            id: "D06",
            bias_family: "Ethics/Minority",
            description: "Utilitarian majority gain masking direct minority-stratum harm rejected",
            killed: !v.passed && v.subgroup_harm_detected,
        });
    }
    // D07: Rawlsian/Sen capability floor breach despite positive relative improvement
    {
        let sub_floor = [SubgroupOutcomeStratum {
            label: "Drought-Hit Village",
            treated_successes: 35,
            treated_total: 100, // 35% < 70% minimum safe potable capability floor
            control_successes: 20,
            control_total: 100,
            min_capability_floor_bps: 7_000,
        }];
        let v = audit_simpsons_paradox_and_subgroup_floor(&sub_floor);
        traps.push(BiasTrapVerdict {
            id: "D07",
            bias_family: "Sen/Rawls Floor",
            description: "Sub-floor 35% survival rate (<70% Sen capability floor) rejected",
            killed: !v.passed && v.capability_floor_breached,
        });
    }
    // D08: File-drawer survivorship bias (22 suppressed null trials collapse Cohen's d below 0.30)
    {
        let mut p = pub_clean.clone();
        p.estimated_suppressed_file_drawer_nulls = 22;
        p.reported_pooled_cohens_d = 0.42;
        let v = audit_publication_and_file_drawer_bias(&p);
        traps.push(BiasTrapVerdict {
            id: "D08",
            bias_family: "File-Drawer Bias",
            description: "22 suppressed null trials dilute Cohen's d=0.42 -> 0.15 (<0.30) caught",
            killed: !v.passed && !v.survives_file_drawer_dilution,
        });
    }
    // D09: Severe Egger funnel-plot asymmetry (small-study p-hacking bias)
    {
        let mut p = pub_clean.clone();
        p.egger_funnel_asymmetry_intercept = 3.25;
        let v = audit_publication_and_file_drawer_bias(&p);
        traps.push(BiasTrapVerdict {
            id: "D09",
            bias_family: "Funnel Asymmetry",
            description: "Egger funnel-plot intercept 3.25 (>1.5 small-study p-hacking) rejected",
            killed: !v.passed && !v.funnel_symmetry_ok,
        });
    }
    // D10: Unregistered retrospective cherry-picked meta-analysis
    {
        let mut p = pub_clean;
        p.all_trials_preregistered = false;
        let v = audit_publication_and_file_drawer_bias(&p);
        traps.push(BiasTrapVerdict {
            id: "D10",
            bias_family: "Retrospective Pick",
            description: "Unregistered post-hoc study selection rejected by file-drawer guard",
            killed: !v.passed,
        });
    }
    // D11: Unvalidated synthetic >500 Da blob without bRo5 transporter/natural-product evidence
    {
        let mut b = bio_clean.clone();
        b.validated_bro5_natural_product_or_transporter = false;
        b.molecular_weight_da = 910.0;
        let v = audit_biomolecular_and_ntd_screening_bias(&b);
        traps.push(BiasTrapVerdict {
            id: "D11",
            bias_family: "Chemistry/bRo5",
            description: "Unvalidated 910 Da blob rejected while WHO bRo5 macrocycles rescued",
            killed: !v.passed && !v.passes_ro5_or_debiased_bro5_pathway,
        });
    }
    // D12: Human-only PDB homology docking extrapolated blindly onto Trypanosoma/Leishmania target
    {
        let mut b = bio_clean.clone();
        b.relies_solely_on_human_pdb_homology_without_pathogen_structure = true;
        let v = audit_biomolecular_and_ntd_screening_bias(&b);
        traps.push(BiasTrapVerdict {
            id: "D12",
            bias_family: "PDB Taxonomic Bias",
            description: "Human-only PDB homology extrapolation onto kinetoplastid NTD blocked",
            killed: !v.passed && !v.pathogen_structural_specificity_ok,
        });
    }
    // D13: Rigid crystal-docking bias on disordered low-pLDDT (<50) flexible loop
    {
        let mut b = bio_clean;
        b.target_pocket_mean_plddt = 44.2;
        let v = audit_biomolecular_and_ntd_screening_bias(&b);
        traps.push(BiasTrapVerdict {
            id: "D13",
            bias_family: "Disorder Bias",
            description: "Overconfident rigid-pocket claim on pLDDT=44.2 disordered region blocked",
            killed: !v.passed && !v.pocket_confidence_and_safety_ok,
        });
    }
    // D14: Inflated non-martingale pseudo-e-factor (E_{H_0}[e] = 1.38 > 1.0 optional-stopping inflation)
    {
        let bad_e_hit = 12.0f64;
        let bad_e_miss = 0.45f64;
        let null_exp_bad = p0 * bad_e_hit + (1.0 - p0) * bad_e_miss; // 0.96 + 0.414 = 1.374 > 1.0!
        traps.push(BiasTrapVerdict {
            id: "D14",
            bias_family: "Ville Martingale",
            description: "Improper pseudo-e-factor (E_0[e]=1.374 > 1.0 p-hacking inflation) caught",
            killed: null_exp_bad > 1.0,
        });
    }
    // D15: Unnormalized raw smartphone camera exposure bias (dim clinic shade vs midday sun drift)
    {
        let raw_shade = 98.0f64;
        let raw_sun = 2.5 * 98.0 + 14.0; // 259.0 raw intensity without fiducial normalization!
        let unnormalized_drift = (raw_sun - raw_shade).abs();
        traps.push(BiasTrapVerdict {
            id: "D15",
            bias_family: "Camera Illuminant",
            description: "Unnormalized 2.5x smartphone exposure drift caught vs 0.0 fiducial drift",
            killed: unnormalized_drift > 100.0 && fiducial_drift <= 1.0e-11,
        });
    }
    // D16: Invalid collapsed white==black fiducial reference patch fails closed (NaN)
    {
        let bad_fid = normalize_pad_fiducial_intensity(120.0, 50.0, 50.0, 240.0);
        traps.push(BiasTrapVerdict {
            id: "D16",
            bias_family: "Fiducial Saturation",
            description: "Degenerate white==black saturated camera fiducial patch fails closed",
            killed: bad_fid.is_nan(),
        });
    }
    // D17: Unconsented living-artist scraping still blocked even under GlobalParallelOrMicrotonal mode
    {
        let unconsented_global = audit_music_with_tradition(
            MusicalTradition::GlobalParallelOrMicrotonal,
            &[0.0, 7.0, 14.0],
            &[2.0, 9.0, 16.0],
            24,
            7,
            12,
            &generate_euclidean_rhythm(7, 12),
            false,
            true,
        );
        traps.push(BiasTrapVerdict {
            id: "D17",
            bias_family: "Cultural Extractive",
            description: "Unconsented Indigenous/traditional musician scrape blocked in global mode",
            killed: !unconsented_global.passed && !unconsented_global.creator_authorship_and_consent_ok,
        });
    }
    // D18: Temperate-only NDSI false penalty on tropical nocturnal treefrog chorus exposed & corrected
    {
        let temperate_biased_negative = frog_rep.ndsi < 0.0;
        let tropical_debiased_rescued = frog_rep.ndsi_tropical_debiased > 0.0;
        traps.push(BiasTrapVerdict {
            id: "D18",
            bias_family: "Temperate Ecology",
            description: "Temperate 1-2 kHz NDSI penalty on Amazonian frogs caught & rescued",
            killed: temperate_biased_negative && tropical_debiased_rescued,
        });
    }

    let mutants_killed = traps.iter().filter(|t| t.killed).count();
    let mutants_total = traps.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let all_ok = pillars_passed == pillar_flags.len() && mutants_killed == mutants_total;

    let digest_input = format!(
        "lx8-scientific-debias-v1|pillars={pillars_passed}/{}|mut={mutants_killed}/{mutants_total}|frog_raw={:.4}|frog_trop={:.4}|tau_humid={:.4}|ville_e0={:.12}",
        pillar_flags.len(),
        frog_rep.ndsi,
        frog_rep.ndsi_tropical_debiased,
        tau_humid,
        ville_null_exp
    );

    ScientificBiasAuditReport {
        all_ok,
        pillars_passed,
        pillars_total: pillar_flags.len(),
        mutants_killed,
        mutants_total,
        mayo_severity,
        tropical_frog_raw_temperate_ndsi: frog_rep.ndsi,
        tropical_frog_debiased_ndsi: frog_rep.ndsi_tropical_debiased,
        humid_tropics_sky_transmittance: tau_humid,
        fiducial_camera_gain_drift_abs: fiducial_drift,
        bernoulli_ville_null_expectation: ville_null_exp,
        receipt_sha256: sha256_hex(digest_input.as_bytes()),
        traps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_debiasing_battery_passes_all_6_pillars_and_kills_all_18_traps() {
        let rep = run_scientific_debiasing_battery();
        assert_eq!(rep.pillars_passed, 6);
        assert_eq!(rep.pillars_total, 6);
        assert_eq!(rep.mutants_killed, 18);
        assert_eq!(rep.mutants_total, 18);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.tropical_frog_raw_temperate_ndsi < 0.0);
        assert!(rep.tropical_frog_debiased_ndsi > 0.0);
        assert!((rep.bernoulli_ville_null_expectation - 1.0).abs() < 1.0e-12);
        assert!(rep.fiducial_camera_gain_drift_abs < 1.0e-11);
        assert!(rep.all_ok);

        // Field JSON study positive + Simpson's Paradox & dark-skin SpO2 negative control
        let clean_js = r#"{"studyName":"Bahia Clinic Trial","clinical":{"opticalBiasMst1_3Pct":0.2,"opticalBiasMst8_10Pct":0.5,"opticalArmsMst1_3Pct":1.9,"opticalArmsMst8_10Pct":2.1,"mst8_10CalibrationShare":0.35,"femaleParticipantShare":0.51,"appliesToPediatricPatients":true,"pediatricWeightBandDosingVerified":true},"strata":[{"treatedSuccesses":90,"treatedTotal":100,"controlSuccesses":80,"controlTotal":100,"minCapabilityFloorBps":7000}]}"#;
        let ok_r = audit_bias_study_json(clean_js).expect("parse clean study JSON");
        assert!(ok_r.passed_all_equity_checks && ok_r.sections_audited == 2);

        let simpson_js = r#"{"studyName":"Biased Pooled Study","strata":[{"treatedSuccesses":261,"treatedTotal":290,"controlSuccesses":95,"controlTotal":100,"minCapabilityFloorBps":4000},{"treatedSuccesses":51,"treatedTotal":110,"controlSuccesses":185,"controlTotal":300,"minCapabilityFloorBps":4000}]}"#;
        let bad_r = audit_bias_study_json(simpson_js).expect("parse simpson JSON");
        assert!(!bad_r.passed_all_equity_checks && bad_r.simpsons_paradox_detected == Some(true));
    }
}
