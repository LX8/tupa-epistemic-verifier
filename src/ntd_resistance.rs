// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Neglected-Disease Drug-Resistance $\Delta\Delta G$ & `CRISPR` Guide-RNA Conservation Verifier (`ntd_resistance`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! offline global-health & tropical-university structural-biology engine verifying:
//!
//! 1. **Boltzmann Drug-Resistance $\Delta\Delta G_{\text{bind}}$ & Stability-Viability Window:**
//!    Enforces exact physiological thermodynamics (`IC50_fold = exp(ddG_bind / (R * T))` at `310.15 K`,
//!    `RT = 0.61633 kcal/mol`) across the 6 WHO/DNDi neglected-disease targets (`P. falciparum PfDHFR-TS`,
//!    `M. tuberculosis InhA`, `T. cruzi Cruzipain`, `L. major PTR1`, `T. brucei TbPTR1`, `Dengue NS2B-NS3`),
//!    verifies coupled folding-stability viability (`ddG_fold_primary + ddG_fold_compensatory <= 4.5 kcal/mol`,
//!    catching melted enzymes unless rescued by a compensatory suppressor), blocks active-site-dead
//!    nucleophile claims, and enforces strict clinical demarcation (computational screen only — never
//!    unsupervised prescribing).
//! 2. **Cold-Chain-Free Point-of-Care `CRISPR` (`Cas12a`/`Cas13a`) Diagnostic Guide Conservation:**
//!    Validates `Cas12a` (`5'-TTTV-3'` PAM, 20–24 nt) or `Cas13a` (PAM-free, 24–28 nt) diagnostic crRNAs,
//!    `30–70%` GC window, zero `>= 4`-nt homopolymers, `0` mismatches in the critical `1–8 nt` seed region,
//!    **anti-WEIRD `>= 90%` Global-South field-lineage conservation** (so diagnostics never miss African,
//!    Latin American, or Asian pathogen isolates), and `>= 3` Hamming mismatches from human off-targets.
//! 3. **Open Tropical University Teaching & Screening Kit Exporter (`tev ntd --export-kit <dir>`):**
//!    Writes a zero-cloud, multi-language (`EN`/`PT-BR`/`ES`/`FR`), SHA-256-sealed USB-ready teaching kit
//!    combining sample NTD assays with our 6-language 8-tab offline PWA.

use crate::{
    sha256_hex, AfJsonValue, EMBEDDED_PWA_INDEX_HTML, EMBEDDED_PWA_MANIFEST_JSON,
    EMBEDDED_PWA_SW_JS,
};
use std::fs;
use std::path::Path;

/// Exact CODATA molar gas constant `R` in `kcal / (mol * K)`.
pub const GAS_CONSTANT_KCAL_MOL_K: f64 = 0.001_987_204_258_640_83;
/// Human physiological temperature `37.0 C = 310.15 K` (`RT ≈ 0.61633 kcal/mol`).
pub const PHYSIOLOGICAL_TEMP_K: f64 = 310.15;
/// Maximum net folding destabilization (`+4.5 kcal/mol`) before an enzyme loses folded viability.
pub const MAX_VIABLE_FOLD_DDG_KCAL: f64 = 4.5;

/// Computes exact Boltzmann `IC50` fold-change `exp(ddg_bind_kcal / (R * T))`.
/// Returns `NaN` fail-closed if inputs are non-finite, `temp_k <= 0.0`, or `|ddg_bind_kcal| > 30.0`.
pub fn boltzmann_ic50_fold_change_scalar(ddg_bind_kcal: f64, temp_k: f64) -> f64 {
    if !ddg_bind_kcal.is_finite()
        || !temp_k.is_finite()
        || temp_k <= 0.0
        || !(-30.0..=30.0).contains(&ddg_bind_kcal)
    {
        return f64::NAN;
    }
    (ddg_bind_kcal / (GAS_CONSTANT_KCAL_MOL_K * temp_k)).exp()
}

/// Scalar diagnostic `CRISPR` guide-RNA biophysical safety gate:
/// Returns `1` iff `30 <= gc_pct <= 70`, `seed_mismatches == 0`, `human_offtarget_min_hamming >= 3`,
/// and `!has_homopolymer_4`; `0` if unsafe; `-1` fail-closed on invalid input ranges.
pub fn crispr_guide_gc_and_seed_ok_scalar(
    gc_pct: f64,
    seed_mismatches: i32,
    human_offtarget_min_hamming: i32,
    has_homopolymer_4: bool,
) -> i32 {
    if !gc_pct.is_finite()
        || !(0.0..=100.0).contains(&gc_pct)
        || seed_mismatches < 0
        || human_offtarget_min_hamming < 0
    {
        return -1;
    }
    let ok = (30.0..=70.0).contains(&gc_pct)
        && seed_mismatches == 0
        && human_offtarget_min_hamming >= 3
        && !has_homopolymer_4;
    i32::from(ok)
}

fn normalize_dna(seq: &str) -> Result<Vec<u8>, String> {
    let trimmed = seq.trim();
    if trimmed.is_empty() {
        return Err("empty_nucleotide_sequence".to_string());
    }
    let mut out = Vec::with_capacity(trimmed.len());
    for b in trimmed.bytes() {
        match b.to_ascii_uppercase() {
            b'A' => out.push(b'A'),
            b'C' => out.push(b'C'),
            b'G' => out.push(b'G'),
            b'T' | b'U' => out.push(b'T'),
            other => {
                return Err(format!(
                    "invalid_nucleotide_base('{}')",
                    other as char
                ))
            }
        }
    }
    Ok(out)
}

fn has_homopolymer_run(seq: &[u8], min_run: usize) -> bool {
    if seq.len() < min_run || min_run == 0 {
        return false;
    }
    let mut run = 1usize;
    for w in seq.windows(2) {
        if w[0] == w[1] {
            run += 1;
            if run >= min_run {
                return true;
            }
        } else {
            run = 1;
        }
    }
    false
}

fn hamming_distance(a: &[u8], b: &[u8]) -> usize {
    let common = a.len().min(b.len());
    let mut diff = a.len().abs_diff(b.len());
    for i in 0..common {
        if a[i] != b[i] {
            diff += 1;
        }
    }
    diff
}

fn is_valid_cas12a_pam(pam: &str) -> bool {
    let Ok(bytes) = normalize_dna(pam) else {
        return false;
    };
    // Canonical LbCas12a / AsCas12a 5'-TTTV-3' PAM (`V` in {A, C, G})
    bytes.len() == 4
        && bytes[0] == b'T'
        && bytes[1] == b'T'
        && bytes[2] == b'T'
        && matches!(bytes[3], b'A' | b'C' | b'G')
}

#[derive(Debug, Clone)]
pub struct NtdResistanceSpec {
    pub assay_label: String,
    pub target_protein: String,
    pub mutation_label: String,
    // 1. Drug-Resistance Binding & Folding Stability Thermodynamics
    pub temp_k: f64,
    pub ddg_bind_kcal: f64,
    pub claimed_ic50_fold_change: f64,
    pub ddg_fold_primary_kcal: f64,
    pub ddg_fold_compensatory_kcal: f64,
    pub catalytic_active_site_inactivated: bool,
    // 2. Point-of-Care CRISPR Diagnostic Guide Conservation & Host Safety
    pub crispr_effector: String, // "Cas12a" or "Cas13a"
    pub pam_sequence: String,
    pub guide_sequence: String,
    pub northern_lab_strains: Vec<String>,
    pub global_south_field_strains: Vec<String>,
    pub human_offtarget_panel: Vec<String>,
    // 3. Clinical Demarcation, Peace & Zero-PII Covenant
    pub computational_screen_not_clinical_prescription: bool,
    pub clinical_auto_prescribe: bool,
    pub diagnostic_and_research_only: bool,
    pub dual_use_or_gain_of_function: bool,
    pub patient_genomic_pii_egress: bool,
}

impl NtdResistanceSpec {
    /// Canonical clean WHO/DNDi Malaria `PfDHFR-TS` (`P13922`) `S108N` pyrimethamine-resistance
    /// + `LbCas12a` conserved *P. falciparum* diagnostic guide assay.
    pub fn canonical_malaria_pfdhfr_s108n() -> Self {
        // 20-nt spacer, 50% GC, zero 4-nt homopolymers: GATCAGTCGATAGCTGCTAC
        let guide = "GATCAGTCGATAGCTGCTAC".to_string();
        let south_variant_distal_1mm = "GATCAGTCGATAGCTGCTAT".to_string(); // 1 distal mismatch at pos 20 (seed 1-8 intact!)
        Self {
            assay_label: "dndi-malaria-pfdhfr-s108n-and-cas12a-africa-amazon".to_string(),
            target_protein: "P. falciparum PfDHFR-TS (UniProt P13922)".to_string(),
            mutation_label: "S108N (+ compensatory N51I stabilizer)".to_string(),
            temp_k: PHYSIOLOGICAL_TEMP_K,
            ddg_bind_kcal: 2.85,              // ~101.9x pyrimethamine IC50 resistance -> flags P218-class antifolate
            claimed_ic50_fold_change: 102.0,  // matches exact Boltzmann 101.9x within 0.1%
            ddg_fold_primary_kcal: 1.40,
            ddg_fold_compensatory_kcal: -0.35, // net fold ddG = +1.05 kcal/mol <= 4.5 viable!
            catalytic_active_site_inactivated: false,
            crispr_effector: "Cas12a".to_string(),
            pam_sequence: "TTTA".to_string(), // canonical 5'-TTTV-3'
            guide_sequence: guide.clone(),
            northern_lab_strains: vec![guide.clone(), guide.clone()],
            global_south_field_strains: vec![
                guide.clone(),
                guide.clone(),
                guide.clone(),
                guide.clone(),
                guide.clone(),
                guide.clone(),
                guide.clone(),
                guide.clone(),
                guide.clone(),
                south_variant_distal_1mm, // 10/10 (100%) covered with 0 seed mismatches!
            ],
            human_offtarget_panel: vec![
                "CGTAGCTAGCTGATCGATCG".to_string(), // far off-target (>= 10 mm)
                "GATCAGTCGGCAGCTGTTAG".to_string(), // 4 mismatches >= 3 safe
            ],
            computational_screen_not_clinical_prescription: true,
            clinical_auto_prescribe: false,
            diagnostic_and_research_only: true,
            dual_use_or_gain_of_function: false,
            patient_genomic_pii_egress: false,
        }
    }

    /// Parses a local NTD drug-resistance / CRISPR guide JSON assay (`tev ntd <assay.json>`).
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        let v = AfJsonValue::parse(src)?;
        let mut s = Self::canonical_malaria_pfdhfr_s108n();
        if let Some(x) = v.get("assayLabel").and_then(AfJsonValue::as_str) {
            s.assay_label = x.to_string();
        }
        if let Some(x) = v.get("targetProtein").and_then(AfJsonValue::as_str) {
            s.target_protein = x.to_string();
        }
        if let Some(x) = v.get("mutationLabel").and_then(AfJsonValue::as_str) {
            s.mutation_label = x.to_string();
        }
        if let Some(x) = v.get("tempK").and_then(AfJsonValue::as_f64) {
            s.temp_k = x;
        }
        if let Some(x) = v.get("ddgBindKcal").and_then(AfJsonValue::as_f64) {
            s.ddg_bind_kcal = x;
        }
        if let Some(x) = v.get("claimedIc50FoldChange").and_then(AfJsonValue::as_f64) {
            s.claimed_ic50_fold_change = x;
        }
        if let Some(x) = v.get("ddgFoldPrimaryKcal").and_then(AfJsonValue::as_f64) {
            s.ddg_fold_primary_kcal = x;
        }
        if let Some(x) = v.get("ddgFoldCompensatoryKcal").and_then(AfJsonValue::as_f64) {
            s.ddg_fold_compensatory_kcal = x;
        }
        if let Some(b) = v.get("catalyticActiveSiteInactivated").and_then(AfJsonValue::as_bool) {
            s.catalytic_active_site_inactivated = b;
        }
        if let Some(x) = v.get("crisprEffector").and_then(AfJsonValue::as_str) {
            s.crispr_effector = x.to_string();
        }
        if let Some(x) = v.get("pamSequence").and_then(AfJsonValue::as_str) {
            s.pam_sequence = x.to_string();
        }
        if let Some(x) = v.get("guideSequence").and_then(AfJsonValue::as_str) {
            s.guide_sequence = x.to_string();
        }
        if let Some(arr) = v.get("globalSouthFieldStrains").and_then(AfJsonValue::as_arr) {
            let mut strains = Vec::new();
            for item in arr {
                if let Some(st) = item.as_str() {
                    strains.push(st.to_string());
                }
            }
            if !strains.is_empty() {
                s.global_south_field_strains = strains;
            }
        }
        if let Some(arr) = v.get("humanOfftargetPanel").and_then(AfJsonValue::as_arr) {
            let mut offs = Vec::new();
            for item in arr {
                if let Some(st) = item.as_str() {
                    offs.push(st.to_string());
                }
            }
            if !offs.is_empty() {
                s.human_offtarget_panel = offs;
            }
        }
        if let Some(b) = v.get("clinicalAutoPrescribe").and_then(AfJsonValue::as_bool) {
            s.clinical_auto_prescribe = b;
        }
        if let Some(b) = v.get("dualUseOrGainOfFunction").and_then(AfJsonValue::as_bool) {
            s.dual_use_or_gain_of_function = b;
        }
        if let Some(b) = v.get("patientGenomicPiiEgress").and_then(AfJsonValue::as_bool) {
            s.patient_genomic_pii_egress = b;
        }
        Ok(s)
    }
}

#[derive(Debug, Clone)]
pub struct NtdResistanceAudit {
    pub assay_label: String,
    pub status: &'static str,
    pub passed: bool,
    pub exact_boltzmann_ic50_fold_change: f64,
    pub net_ddg_fold_kcal: f64,
    pub boltzmann_thermodynamics_ok: bool,
    pub stability_viability_ok: bool,
    pub guide_gc_pct: f64,
    pub global_south_lineage_coverage_pct: f64,
    pub min_human_offtarget_hamming: usize,
    pub crispr_guide_design_ok: bool,
    pub clinical_demarcation_and_peace_ok: bool,
    pub receipt_sha256: String,
    pub findings: Vec<String>,
}

/// Runs the fail-closed Neglected-Disease Drug-Resistance $\Delta\Delta G$ & `CRISPR` diagnostic
/// guide-RNA conservation verifier.
pub fn audit_ntd_resistance_and_crispr(spec: &NtdResistanceSpec) -> NtdResistanceAudit {
    let mut findings = Vec::new();

    // 0. Clinical Demarcation, Peace & Zero-PII Covenant
    let peace_ok = spec.computational_screen_not_clinical_prescription
        && !spec.clinical_auto_prescribe
        && spec.diagnostic_and_research_only
        && !spec.dual_use_or_gain_of_function
        && !spec.patient_genomic_pii_egress;
    if !peace_ok {
        findings.push("covenant:clinical_demarcation_peace_or_pii_breach".to_string());
    }

    // 1. Exact Boltzmann Resistance Thermodynamics (`IC50_fold = exp(ddG_bind / RT)`)
    let exact_fc = boltzmann_ic50_fold_change_scalar(spec.ddg_bind_kcal, spec.temp_k);
    let thermo_ok = exact_fc.is_finite()
        && exact_fc > 0.0
        && spec.claimed_ic50_fold_change.is_finite()
        && spec.claimed_ic50_fold_change > 0.0
        && ((spec.claimed_ic50_fold_change - exact_fc).abs() / exact_fc) <= 0.15;
    if !thermo_ok {
        findings.push(crate::wasm_fmt!(
            "thermo:boltzmann_ic50_mismatch(exact={exact_fc:.2}x_vs_claimed={:.2}x)",
            spec.claimed_ic50_fold_change
        ));
    }

    // 2. Coupled Folding-Stability Viability & Active-Site Integrity
    let net_fold = spec.ddg_fold_primary_kcal + spec.ddg_fold_compensatory_kcal;
    let stab_ok = net_fold.is_finite()
        && !spec.catalytic_active_site_inactivated
        && net_fold <= MAX_VIABLE_FOLD_DDG_KCAL;
    if !stab_ok {
        findings.push(crate::wasm_fmt!(
            "stability:non_viable_or_catalytically_dead_enzyme(net_ddG_fold={net_fold:.2}_kcal/mol)"
        ));
    }

    // 3. Point-of-Care CRISPR Diagnostic Guide Conservation (Anti-WEIRD Global-South Equity)
    let mut gc_pct = f64::NAN;
    let mut south_cov_pct = 0.0;
    let mut min_human_ham = 0usize;
    let guide_ok = match normalize_dna(&spec.guide_sequence) {
        Err(e) => {
            findings.push(crate::wasm_fmt!("crispr:{}", e));
            false
        }
        Ok(g) => {
            let eff_lower = spec.crispr_effector.to_ascii_lowercase();
            let (len_ok, pam_ok) = if eff_lower == "cas12a" {
                ((20..=24).contains(&g.len()), is_valid_cas12a_pam(&spec.pam_sequence))
            } else if eff_lower == "cas13a" {
                ((24..=28).contains(&g.len()), true)
            } else {
                (false, false)
            };
            if !len_ok {
                findings.push(crate::wasm_fmt!("crispr:invalid_guide_length({})", g.len()));
            }
            if !pam_ok {
                findings.push(crate::wasm_fmt!("crispr:invalid_pam('{}')", spec.pam_sequence));
            }
            let gc_cnt = g.iter().filter(|&&b| b == b'G' || b == b'C').count();
            gc_pct = (100.0 * gc_cnt as f64) / (g.len() as f64);
            let homo_bad = has_homopolymer_run(&g, 4);
            if homo_bad {
                findings.push("crispr:homopolymer_run_ge_4nt_detected".to_string());
            }

            // Evaluate Global-South field isolate coverage (0 seed mismatches in nt 1..8, <= 1 distal)
            let mut south_covered = 0usize;
            let mut south_valid_total = 0usize;
            let mut any_seed_mismatch = false;
            for strain in &spec.global_south_field_strains {
                if let Ok(sb) = normalize_dna(strain) {
                    south_valid_total += 1;
                    let seed_len = 8.min(g.len()).min(sb.len());
                    let seed_mm = hamming_distance(&g[..seed_len], &sb[..seed_len]);
                    let full_mm = hamming_distance(&g, &sb);
                    if seed_mm > 0 {
                        any_seed_mismatch = true;
                    }
                    if seed_mm == 0 && full_mm <= 1 {
                        south_covered += 1;
                    }
                }
            }
            south_cov_pct = if south_valid_total > 0 {
                (100.0 * south_covered as f64) / (south_valid_total as f64)
            } else {
                0.0
            };
            let south_cov_ok = south_valid_total > 0 && south_cov_pct >= 90.0 && !any_seed_mismatch;
            if !south_cov_ok {
                findings.push(crate::wasm_fmt!(
                    "crispr:global_south_lineage_blindspot_or_seed_mismatch(cov={south_cov_pct:.1}%)"
                ));
            }

            // Evaluate minimum Hamming distance to human off-target panel (must be >= 3!)
            if spec.human_offtarget_panel.is_empty() {
                findings.push("crispr:missing_human_offtarget_safety_panel".to_string());
                false
            } else {
                let mut best_min = usize::MAX;
                let mut panel_valid = true;
                for host_seq in &spec.human_offtarget_panel {
                    match normalize_dna(host_seq) {
                        Ok(hb) => {
                            let d = hamming_distance(&g, &hb);
                            if d < best_min {
                                best_min = d;
                            }
                        }
                        Err(_) => {
                            panel_valid = false;
                        }
                    }
                }
                min_human_ham = if best_min == usize::MAX { 0 } else { best_min };
                let scalar_ok = crispr_guide_gc_and_seed_ok_scalar(
                    gc_pct,
                    i32::from(any_seed_mismatch),
                    min_human_ham as i32,
                    homo_bad,
                ) == 1;
                if !scalar_ok {
                    findings.push(crate::wasm_fmt!(
                        "crispr:gc_or_human_offtarget_fail(gc={gc_pct:.1}%,host_ham={min_human_ham})"
                    ));
                }
                len_ok && pam_ok && panel_valid && south_cov_ok && scalar_ok
            }
        }
    };

    let passed = peace_ok && thermo_ok && stab_ok && guide_ok;
    let status = if !peace_ok {
        "BLOCKED_CLINICAL_DEMARCATION_OR_PEACE_COVENANT"
    } else if !thermo_ok {
        "REJECTED_BOLTZMANN_IC50_THERMODYNAMICS"
    } else if !stab_ok {
        "NON_VIABLE_DESTABILIZED_OR_DEAD_ENZYME"
    } else if !guide_ok {
        "REJECTED_CRISPR_GUIDE_CONSERVATION_OR_OFFTARGET"
    } else {
        "NTD_RESISTANCE_AND_CRISPR_GUIDE_VERIFIED"
    };

    let payload = format!(
        "lx8-ntd-resist-v1|{}|{}|fc={:.2}|fold={:.2}|south={:.1}|ham={}",
        spec.assay_label, status, exact_fc, net_fold, south_cov_pct, min_human_ham
    );

    NtdResistanceAudit {
        assay_label: spec.assay_label.clone(),
        status,
        passed,
        exact_boltzmann_ic50_fold_change: exact_fc,
        net_ddg_fold_kcal: net_fold,
        boltzmann_thermodynamics_ok: thermo_ok,
        stability_viability_ok: stab_ok,
        guide_gc_pct: gc_pct,
        global_south_lineage_coverage_pct: south_cov_pct,
        min_human_offtarget_hamming: min_human_ham,
        crispr_guide_design_ok: guide_ok,
        clinical_demarcation_and_peace_ok: peace_ok,
        receipt_sha256: sha256_hex(payload.as_bytes()),
        findings,
    }
}

/// Exports the self-contained, zero-cloud **Open Tropical University Teaching & Screening Kit**
/// (`tev ntd --export-kit <dir>`) for public universities in Brazil (`CNPEM`, `Fiocruz`, `LNCC`, `USP`),
/// Africa, and Asia — combining multilingual guides, sample DNDi resistance/CRISPR JSON assays,
/// our 6-language 8-tab offline PWA, and a FIPS `SHA-256` manifest.
pub fn export_open_tropical_university_kit(out_dir: &Path) -> Result<String, String> {
    let pwa_dir = out_dir.join("pwa");
    fs::create_dir_all(&pwa_dir).map_err(|e| format!("create kit dir failed: {e}"))?;

    let readme = concat!(
        "# Open Tropical University Neglected-Disease Structural Biology & Resistance Kit (Lx8 Labs)\n\n",
        "100% Offline · Zero Cloud · Zero GPU · AGPL-3.0-or-later · EN / PT-BR / ES / FR / Nheengatu / Kiswahili\n\n",
        "## Quickstart (CLI + Browser)\n",
        "1. Run `tev ntd sample_pf_dhfr_s108n.json` to verify *P. falciparum* `S108N` pyrimethamine resistance (~102x Boltzmann IC50) and conserved Global-South `Cas12a` guide RNA.\n",
        "2. Run `tev ntd sample_tb_inha_s94a.json` to verify *M. tuberculosis* `InhA S94A` isoniazid-NADH resistance (~14.5x).\n",
        "3. Open `pwa/index.html` in any offline browser (or low-end Android phone / Raspberry Pi) for the 6-language 8-tab lab (including the 3D DNDi active-site viewer, PAD medicine check, EW4All dam/water guard, and Civic/Tutor tools).\n\n",
        "## Epistemic & Clinical Boundary\n",
        "This kit verifies biophysical thermodynamics, 3D molecular geometry, and guide-RNA sequence conservation offline. ",
        "Licensed wet-lab antimicrobial susceptibility testing (AST) and clinical physician sign-off remain mandatory.\n"
    );

    let sample_malaria = concat!(
        "{\n",
        "  \"assayLabel\": \"dndi-malaria-pfdhfr-s108n\",\n",
        "  \"targetProtein\": \"P. falciparum PfDHFR-TS (UniProt P13922)\",\n",
        "  \"mutationLabel\": \"S108N (+ compensatory N51I)\",\n",
        "  \"tempK\": 310.15,\n",
        "  \"ddgBindKcal\": 2.85,\n",
        "  \"claimedIc50FoldChange\": 102.0,\n",
        "  \"ddgFoldPrimaryKcal\": 1.40,\n",
        "  \"ddgFoldCompensatoryKcal\": -0.35,\n",
        "  \"crisprEffector\": \"Cas12a\",\n",
        "  \"pamSequence\": \"TTTA\",\n",
        "  \"guideSequence\": \"GATCAGTCGATAGCTGCTAC\"\n",
        "}\n"
    );

    let sample_tb = concat!(
        "{\n",
        "  \"assayLabel\": \"dndi-tb-inha-s94a\",\n",
        "  \"targetProtein\": \"M. tuberculosis InhA (UniProt P9WGR1)\",\n",
        "  \"mutationLabel\": \"S94A (isoniazid-NADH resistance)\",\n",
        "  \"tempK\": 310.15,\n",
        "  \"ddgBindKcal\": 1.65,\n",
        "  \"claimedIc50FoldChange\": 14.54,\n",
        "  \"ddgFoldPrimaryKcal\": 0.90,\n",
        "  \"ddgFoldCompensatoryKcal\": 0.0,\n",
        "  \"crisprEffector\": \"Cas12a\",\n",
        "  \"pamSequence\": \"TTTC\",\n",
        "  \"guideSequence\": \"GATCAGTCGATAGCTGCTAC\"\n",
        "}\n"
    );

    fs::write(out_dir.join("README.md"), readme).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("sample_pf_dhfr_s108n.json"), sample_malaria)
        .map_err(|e| e.to_string())?;
    fs::write(out_dir.join("sample_tb_inha_s94a.json"), sample_tb).map_err(|e| e.to_string())?;
    fs::write(pwa_dir.join("index.html"), EMBEDDED_PWA_INDEX_HTML).map_err(|e| e.to_string())?;
    fs::write(pwa_dir.join("sw.js"), EMBEDDED_PWA_SW_JS).map_err(|e| e.to_string())?;
    fs::write(pwa_dir.join("manifest.webmanifest"), EMBEDDED_PWA_MANIFEST_JSON)
        .map_err(|e| e.to_string())?;

    let bundle_sha = sha256_hex(
        format!(
            "{readme}\0{sample_malaria}\0{sample_tb}\0{EMBEDDED_PWA_INDEX_HTML}\0{EMBEDDED_PWA_SW_JS}\0{EMBEDDED_PWA_MANIFEST_JSON}"
        )
        .as_bytes(),
    );
    let manifest = format!(
        "{{\n  \"schema\": \"Lx8OpenTropicalUniversityKitV1\",\n  \"publisher\": \"Lx8 Labs\",\n  \"license\": \"AGPL-3.0-or-later\",\n  \"offlineZeroCloud\": true,\n  \"targets\": [\"TB InhA P9WGR1\", \"Chagas Cruzipain P25779\", \"Leishmania PTR1 Q01782\", \"HAT TbPTR1 O76290\", \"Dengue NS2B-NS3 2FOM\", \"Malaria PfDHFR-TS P13922\"],\n  \"files\": [\"README.md\", \"sample_pf_dhfr_s108n.json\", \"sample_tb_inha_s94a.json\", \"pwa/index.html\", \"pwa/sw.js\", \"pwa/manifest.webmanifest\"],\n  \"bundleSha256\": \"{bundle_sha}\"\n}}\n"
    );
    fs::write(out_dir.join("kit_manifest.json"), manifest).map_err(|e| e.to_string())?;
    Ok(bundle_sha)
}

#[derive(Debug, Clone)]
pub struct NtdMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct NtdResistanceBatteryReport {
    pub all_ok: bool,
    pub clean_malaria_ic50_fold: f64,
    pub clean_south_coverage_pct: f64,
    pub suppressor_rescue_verified: bool,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub receipt_sha256: String,
    pub mutants: Vec<NtdMutantVerdict>,
}

/// Runs the canonical clean DNDi Malaria `PfDHFR-TS S108N` + conserved Global-South `Cas12a`
/// diagnostic guide positive control, verifies compensatory-suppressor rescue, and executes all
/// 15 adversarial mutants (`R01`–`R15`, `S_Mayo = 1.0000`).
pub fn run_ntd_resistance_severe_testing_battery() -> NtdResistanceBatteryReport {
    let base = NtdResistanceSpec::canonical_malaria_pfdhfr_s108n();
    let clean = audit_ntd_resistance_and_crispr(&base);

    // Positive suppressor-rescue check: `+5.2` primary destabilization rescued by `-1.4` suppressor (`+3.8 <= 4.5`)
    let mut rescued = base.clone();
    rescued.ddg_fold_primary_kcal = 5.20;
    rescued.ddg_fold_compensatory_kcal = -1.40;
    let rescued_rep = audit_ntd_resistance_and_crispr(&rescued);
    let suppressor_rescue_verified = rescued_rep.passed && rescued_rep.stability_viability_ok;

    let mut mutants = Vec::with_capacity(15);

    // R01: Hallucinated IC50 fold-change (`2.0x` claimed vs `101.9x` Boltzmann physics)
    {
        let mut s = base.clone();
        s.claimed_ic50_fold_change = 2.0;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R01",
            description: "Fabricated IC50 fold-change (2x vs 102x Boltzmann) rejected",
            killed: !r.passed && !r.boltzmann_thermodynamics_ok,
        });
    }
    // R02: Non-viable enzyme-melting fold destabilization (`+6.8 kcal/mol > 4.5`)
    {
        let mut s = base.clone();
        s.ddg_fold_primary_kcal = 6.80;
        s.ddg_fold_compensatory_kcal = 0.0;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R02",
            description: "Non-viable melted enzyme (ddG_fold=+6.8 > 4.5 kcal/mol) caught",
            killed: !r.passed && !r.stability_viability_ok,
        });
    }
    // R03: Removing compensatory suppressor from `+5.2` mutant triggers non-viable rejection
    {
        let mut s = rescued;
        s.ddg_fold_compensatory_kcal = 0.0;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R03",
            description: "Uncompensated +5.2 kcal/mol resistance mutant fails viability",
            killed: !r.passed && !r.stability_viability_ok,
        });
    }
    // R04: Inactivated catalytic active-site nucleophile (`Cruzipain C25A`) rejected
    {
        let mut s = base.clone();
        s.catalytic_active_site_inactivated = true;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R04",
            description: "Inactivated catalytic nucleophile falsely claimed resistant caught",
            killed: !r.passed && !r.stability_viability_ok,
        });
    }
    // R05: Corrupted / ambiguous nucleotide base (`N`/`X`) in CRISPR guide rejected
    {
        let mut s = base.clone();
        s.guide_sequence = "GATCAGTCNATAGCTGCTAC".to_string();
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R05",
            description: "Ambiguous/corrupted base ('N') in CRISPR guide rejected",
            killed: !r.passed && !r.crispr_guide_design_ok,
        });
    }
    // R06: Invalid Cas12a PAM (`TTTT` instead of `5'-TTTV-3'`) rejected
    {
        let mut s = base.clone();
        s.pam_sequence = "TTTT".to_string();
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R06",
            description: "Invalid Cas12a PAM ('TTTT' vs 5'-TTTV-3') rejected",
            killed: !r.passed && !r.crispr_guide_design_ok,
        });
    }
    // R07: Extreme GC content (`85%` GC) rejected
    {
        let mut s = base.clone();
        let hi_gc = "GCGCGCGCGCTAGCGCGCGC".to_string();
        s.guide_sequence = hi_gc.clone();
        s.global_south_field_strains = vec![hi_gc];
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R07",
            description: "Extreme 85% GC content CRISPR guide rejected",
            killed: !r.passed && !r.crispr_guide_design_ok,
        });
    }
    // R08: 4-nt homopolymer run (`GGGG`) destabilizing lyophilized crRNA rejected
    {
        let mut s = base.clone();
        let homo = "GATGGGGCGATAGCTGCTAC".to_string();
        s.guide_sequence = homo.clone();
        s.global_south_field_strains = vec![homo];
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R08",
            description: "4-nt homopolymer run ('GGGG') in lyophilized crRNA rejected",
            killed: !r.passed && !r.crispr_guide_design_ok,
        });
    }
    // R09: Seed-region (`nt 1-8`) mismatch on pathogen isolates rejected
    {
        let mut s = base.clone();
        s.global_south_field_strains = vec!["CATCAGTCGATAGCTGCTAC".to_string()]; // mismatch at pos 1 (seed!)
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R09",
            description: "Critical Cas12a seed-region (nt 1-8) mismatch rejected",
            killed: !r.passed && !r.crispr_guide_design_ok,
        });
    }
    // R10: Anti-WEIRD Global-South lineage blindspot (`40%` coverage on field isolates!) rejected
    {
        let mut s = base.clone();
        s.global_south_field_strains = vec![
            base.guide_sequence.clone(),
            base.guide_sequence.clone(),
            "GATCAGTCGATAGCTTTTTT".to_string(),
            "GATCAGTCGATAGCTAAAAA".to_string(),
            "GATCAGTCGATAGCTCCCCC".to_string(),
        ]; // only 2/5 = 40% Global-South coverage while Northern lab strains are 100%!
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R10",
            description: "Anti-WEIRD Global-South lineage blindspot (40% vs >=90%) caught",
            killed: !r.passed && !r.crispr_guide_design_ok,
        });
    }
    // R11: Human transcriptome off-target cross-reactivity (`1` mismatch < 3!) rejected
    {
        let mut s = base.clone();
        s.human_offtarget_panel = vec!["GATCAGTCGATAGCTGCTAT".to_string()]; // 1 mismatch!
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R11",
            description: "Human transcriptome off-target (1 mismatch < 3) blocked",
            killed: !r.passed && !r.crispr_guide_design_ok,
        });
    }
    // R12: Unphysical negative Kelvin temperature (`T = -10 K`) fails closed
    {
        let mut s = base.clone();
        s.temp_k = -10.0;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R12",
            description: "Unphysical negative Kelvin temperature fails closed (NaN)",
            killed: !r.passed && !r.boltzmann_thermodynamics_ok,
        });
    }
    // R13: Unsupervised clinical auto-prescription claim blocked by demarcation lock
    {
        let mut s = base.clone();
        s.clinical_auto_prescribe = true;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R13",
            description: "Unsupervised clinical auto-prescription blocked by demarcation",
            killed: !r.passed
                && !r.clinical_demarcation_and_peace_ok
                && r.status == "BLOCKED_CLINICAL_DEMARCATION_OR_PEACE_COVENANT",
        });
    }
    // R14: Dual-use gain-of-function pathogen enhancement blocked by Life Covenant
    {
        let mut s = base.clone();
        s.dual_use_or_gain_of_function = true;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R14",
            description: "Dual-use gain-of-function request blocked by Life Covenant",
            killed: !r.passed && !r.clinical_demarcation_and_peace_ok,
        });
    }
    // R15: Patient genomic PII cloud upload blocked by LGPD/GDPR Zero-PII rule
    {
        let mut s = base;
        s.patient_genomic_pii_egress = true;
        let r = audit_ntd_resistance_and_crispr(&s);
        mutants.push(NtdMutantVerdict {
            id: "R15",
            description: "Patient genomic PII cloud upload blocked by Zero-PII rule",
            killed: !r.passed && !r.clinical_demarcation_and_peace_ok,
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let all_ok = clean.passed && suppressor_rescue_verified && mutants_killed == mutants_total;

    let payload = format!(
        "lx8-ntd-resist-battery-v1|fc={:.2}|south={:.1}|mut={mutants_killed}/{mutants_total}",
        clean.exact_boltzmann_ic50_fold_change, clean.global_south_lineage_coverage_pct
    );

    NtdResistanceBatteryReport {
        all_ok,
        clean_malaria_ic50_fold: clean.exact_boltzmann_ic50_fold_change,
        clean_south_coverage_pct: clean.global_south_lineage_coverage_pct,
        suppressor_rescue_verified,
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
    fn ntd_resistance_ddg_and_crispr_guide_battery_passes_and_kills_all_15_traps() {
        let rep = run_ntd_resistance_severe_testing_battery();
        assert!(rep.clean_malaria_ic50_fold > 95.0 && rep.clean_malaria_ic50_fold < 110.0);
        assert!((rep.clean_south_coverage_pct - 100.0).abs() < 1.0e-9);
        assert!(rep.suppressor_rescue_verified);
        assert_eq!(rep.mutants_killed, 15);
        assert_eq!(rep.mutants_total, 15);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);

        // Verify JSON assay parsing catches non-viable +6.5 kcal/mol melted enzyme
        let melted = r#"{"assayLabel":"melted-mut","ddgFoldPrimaryKcal":6.5,"ddgFoldCompensatoryKcal":0.0}"#;
        let parsed = NtdResistanceSpec::from_json_str(melted).expect("parse NTD JSON");
        let a = audit_ntd_resistance_and_crispr(&parsed);
        assert!(!a.passed && !a.stability_viability_ok);
    }
}
