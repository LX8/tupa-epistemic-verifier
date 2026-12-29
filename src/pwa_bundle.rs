// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Offline 6-Language WebAssembly Science & Mother-Tongue Verifier PWA Auditor (`pwa_bundle`)
//!
//! Embeds and severely tests the self-contained `<500 KB` Offline Progressive Web App
//! (`pwa/index.html`, `pwa/sw.js`, `pwa/manifest.webmanifest`) so rural classrooms, community
//! pharmacies, and forest guardians on low-end Android phones or Raspberry Pi hubs can run
//! deterministic offline verification in **English (`en`)**, **Português-Brasil (`pt`)**,
//! **Español (`es`)**, **Nheengatu / Tupi-Guarani (`yrl`)**, **Français (`fr`)**, and
//! **Kiswahili (`sw`)** with zero CDN calls, zero cloud telemetry, and strict `connect-src 'self'` CSP.

use crate::sha256_hex;

pub const EMBEDDED_PWA_INDEX_HTML: &str = include_str!("../pwa/index.html");
pub const EMBEDDED_PWA_SW_JS: &str = include_str!("../pwa/sw.js");
pub const EMBEDDED_PWA_MANIFEST_JSON: &str = include_str!("../pwa/manifest.webmanifest");

#[derive(Debug, Clone)]
pub struct PwaSecurityAndOfflineAudit {
    pub total_text_bundle_bytes: usize,
    pub under_500kb_mobile_budget_ok: bool,
    pub strict_self_csp_ok: bool,
    pub zero_external_cdn_or_telemetry_urls_ok: bool,
    pub all_six_mother_tongue_locales_ok: bool,
    pub service_worker_cache_first_and_origin_guard_ok: bool,
    pub all_five_humanitarian_tools_wired_ok: bool,
    pub lx8_epistemic_and_peace_covenant_displayed_ok: bool,
    pub bundle_sha256: String,
    pub passed: bool,
    pub findings: Vec<String>,
}

/// Audits a `(index_html, sw_js, manifest_json)` offline PWA bundle against Lx8 Labs's
/// zero-CDN, zero-cloud, `<500 KB` mobile budget, 6-language mother-tongue inclusivity, and
/// epistemic/peaceful-science display invariants.
pub fn audit_offline_pwa_bundle(
    index_html: &str,
    sw_js: &str,
    manifest_json: &str,
) -> PwaSecurityAndOfflineAudit {
    let mut findings = Vec::new();
    let total_bytes = index_html.len() + sw_js.len() + manifest_json.len();
    // Reserve >= 400 KB headroom so HTML+JS+Manifest (<100 KB) + compiled WASM (<400 KB) stay < 500 KB!
    let budget_ok = total_bytes > 1_024 && total_bytes <= 100 * 1_024;
    if !budget_ok {
        findings.push(format!("pwa:bundle_size_out_of_100kb_text_budget({total_bytes})"));
    }

    let csp_ok = index_html.contains("Content-Security-Policy")
        && index_html.contains("default-src 'self'")
        && index_html.contains("connect-src 'self'")
        && index_html.contains("object-src 'none'");
    if !csp_ok {
        findings.push("pwa:missing_strict_connect_src_self_CSP".to_string());
    }

    let combined_lower = format!("{index_html}\n{sw_js}\n{manifest_json}").to_ascii_lowercase();
    let has_external_url = combined_lower.contains("https://")
        || combined_lower.contains("http://")
        || combined_lower.contains("//cdn.")
        || combined_lower.contains("googleapis.com")
        || combined_lower.contains("googletagmanager")
        || combined_lower.contains("analytics");
    let zero_external_ok = !has_external_url;
    if !zero_external_ok {
        findings.push("pwa:external_http_cdn_or_telemetry_url_detected".to_string());
    }

    let locales_ok = ["en:", "pt:", "es:", "yrl:", "fr:", "sw:"]
        .iter()
        .all(|k| index_html.contains(k))
        && index_html.contains("Nheengatu / Tupi-Guarani")
        && index_html.contains("Kiswahili");
    if !locales_ok {
        findings.push("pwa:missing_required_6_language_mother_tongue_pack".to_string());
    }

    let sw_ok = sw_js.contains("caches.open")
        && sw_js.contains("caches.match")
        && sw_js.contains("url.origin !== self.location.origin")
        && manifest_json.contains("\"display\": \"standalone\"");
    if !sw_ok {
        findings.push("pwa:service_worker_missing_cache_first_or_cross_origin_403_block".to_string());
    }

    let tools_ok = index_html.contains("wasm_all_knowledge_covenant_selftest")
        && index_html.contains("wasm_scientific_debiasing_selftest")
        && index_html.contains("wasm_ew4all_dam_flood_selftest")
        && index_html.contains("wasm_agro_crispr_selftest")
        && index_html.contains("wasm_civic_tutor_selftest")
        && index_html.contains("wasm_mes_minority_affordable")
        && index_html.contains("wasm_exact_rational_add_eq")
        && index_html.contains("wasm_ntd_resistance_selftest")
        && index_html.contains("wasm_boltzmann_ic50_fold_change")
        && index_html.contains("wasm_crispr_guide_gc_and_seed_ok")
        && index_html.contains("wasm_pqc_civic_crypto_selftest")
        && index_html.contains("wasm_mlkem_lwe_margin_ok")
        && index_html.contains("wasm_shamir_m31_recover_3of5")
        && index_html.contains("wasm_clean_grid_selftest")
        && index_html.contains("wasm_carnot_heatpump_cop_ok")
        && index_html.contains("wasm_lifepo4_dc_cable_safe")
        && index_html.contains("wasm_climate_health_selftest")
        && index_html.contains("wasm_iso7243_wbgt_outdoor_c")
        && index_html.contains("wasm_wells_riley_infection_prob")
        && index_html.contains("wasm_maternal_pediatric_selftest")
        && index_html.contains("wasm_obstetric_shock_index")
        && index_html.contains("wasm_pediatric_capped_dose_mg")
        && index_html.contains("wasm_disaster_resilience_selftest")
        && index_html.contains("wasm_seismic_base_shear_sf")
        && index_html.contains("wasm_byram_fireline_kw_per_m")
        && index_html.contains("wasm_frontier_math_certifier_selftest")
        && index_html.contains("wasm_kissing_pair_i128_ok")
        && index_html.contains("wasm_golomb_ruler_5_ok")
        && index_html.contains("wasm_materials_fusion_selftest")
        && index_html.contains("wasm_fusion_q_engineering")
        && index_html.contains("wasm_faraday_capacity_mah_per_g")
        && index_html.contains("wasm_quantum_computing_selftest")
        && index_html.contains("wasm_quantum_singleton_ok")
        && index_html.contains("wasm_bravyi_kitaev_15to1_p_out")
        && index_html.contains("wasm_clinical_stats_selftest")
        && index_html.contains("wasm_grim_mean_consistent")
        && index_html.contains("wasm_bayes_ppv_bps")
        && index_html.contains("wasm_orbital_astro_selftest")
        && index_html.contains("wasm_kepler_third_law_ok")
        && index_html.contains("wasm_roche_limit_safe_ok")
        && index_html.contains("wasm_info_ai_safety_selftest")
        && index_html.contains("wasm_kraft_prefix_code_ok")
        && index_html.contains("wasm_dp_laplace_and_fairness_ok")
        && index_html.contains("wasm_power_nuclear_selftest")
        && index_html.contains("wasm_grid_rocof_and_n1_ok")
        && index_html.contains("wasm_radiation_shield_and_icrp_ok")
        && index_html.contains("wasm_mohr_coulomb_slope_fs")
        && index_html.contains("wasm_aflatoxin_grain_storage_safe")
        && index_html.contains("wasm_green_nh3_faradaic_kwh_per_kg")
        && index_html.contains("wasm_pad_medicine_api_pct")
        && index_html.contains("wasm_ndsi_bioacoustic_index")
        && index_html.contains("wasm_euclidean_rhythm_even_ok")
        && index_html.contains("wasm_pocket_druggability_score")
        && index_html.contains("mol3d-canvas")
        && index_html.contains("role=\"img\"")
        && index_html.contains("ArrowLeft")
        && index_html.contains("tupa_epistemic_verifier.wasm");
    if !tools_ok {
        findings.push("pwa:missing_wasm_c_abi_debias_or_accessible_3d_dndi_canvas_bindings".to_string());
    }

    let covenant_ok = index_html.contains("0/6")
        && index_html.contains("0/155")
        && index_html.contains("0.5/11")
        && index_html.contains("27/27")
        && index_html.contains("Lx8 Labs");
    if !covenant_ok {
        findings.push("pwa:missing_epistemic_honesty_or_lx8_covenant_banner".to_string());
    }

    let digest = sha256_hex(format!("{index_html}\0{sw_js}\0{manifest_json}").as_bytes());
    let passed = budget_ok
        && csp_ok
        && zero_external_ok
        && locales_ok
        && sw_ok
        && tools_ok
        && covenant_ok;

    PwaSecurityAndOfflineAudit {
        total_text_bundle_bytes: total_bytes,
        under_500kb_mobile_budget_ok: budget_ok,
        strict_self_csp_ok: csp_ok,
        zero_external_cdn_or_telemetry_urls_ok: zero_external_ok,
        all_six_mother_tongue_locales_ok: locales_ok,
        service_worker_cache_first_and_origin_guard_ok: sw_ok,
        all_five_humanitarian_tools_wired_ok: tools_ok,
        lx8_epistemic_and_peace_covenant_displayed_ok: covenant_ok,
        bundle_sha256: digest,
        passed,
        findings,
    }
}

#[derive(Debug, Clone)]
pub struct PwaBatteryReport {
    pub all_ok: bool,
    pub audit: PwaSecurityAndOfflineAudit,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
}

/// Audits the embedded canonical PWA bundle and runs 7 planted security/offline/epistemic mutants.
pub fn run_offline_pwa_severe_testing_battery() -> PwaBatteryReport {
    let clean = audit_offline_pwa_bundle(
        EMBEDDED_PWA_INDEX_HTML,
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );

    let mut killed = 0usize;
    let total = 18usize;

    // M1: External CDN script injection
    let m1 = audit_offline_pwa_bundle(
        &format!("{EMBEDDED_PWA_INDEX_HTML}<script src=\"https://cdn.example.com/x.js\"></script>"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m1.passed && !m1.zero_external_cdn_or_telemetry_urls_ok {
        killed += 1;
    }

    // M2: Weakened CSP allowing arbitrary connect-src *
    let m2 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("connect-src 'self'", "connect-src *"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m2.passed && !m2.strict_self_csp_ok {
        killed += 1;
    }

    // M3: Dropping Indigenous Nheengatu / Tupi-Guarani mother-tongue pack
    let m3 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("yrl:", "dropped_locale:"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m3.passed && !m3.all_six_mother_tongue_locales_ok {
        killed += 1;
    }

    // M4: Removing Service Worker cross-origin 403 block
    let m4 = audit_offline_pwa_bundle(
        EMBEDDED_PWA_INDEX_HTML,
        &EMBEDDED_PWA_SW_JS.replace("url.origin !== self.location.origin", "false"),
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m4.passed && !m4.service_worker_cache_first_and_origin_guard_ok {
        killed += 1;
    }

    // M5: Bloated >100 KB JS bundle blowing mobile low-RAM budget
    let bloated = format!("{EMBEDDED_PWA_INDEX_HTML}{}", " ".repeat(110 * 1024));
    let m5 = audit_offline_pwa_bundle(&bloated, EMBEDDED_PWA_SW_JS, EMBEDDED_PWA_MANIFEST_JSON);
    if !m5.passed && !m5.under_500kb_mobile_budget_ok {
        killed += 1;
    }

    // M6: Unwiring WASM C-ABI bindings
    let m6 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_pad_medicine_api_pct", "unused_stub"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m6.passed && !m6.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M7: Stripping 0/6 & 0/155 epistemic honesty disclosure
    let m7 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("0/6", "6/6"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m7.passed && !m7.lx8_epistemic_and_peace_covenant_displayed_ok {
        killed += 1;
    }

    // M8: Stripping offline 3D DNDi Neglected-Disease `<canvas>` molecule inspector
    let m8 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("mol3d-canvas", "removed-viewer"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m8.passed && !m8.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M9: Stripping keyboard / screen-reader ARIA accessibility (`role="img"` + `ArrowLeft`) from 3D canvas
    let m9 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("role=\"img\"", "data-inaccessible=\"1\""),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m9.passed && !m9.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M10: Unwiring Tab 8 Civic MES Participatory Budget & UNESCO SLM-Tutor WASM bindings
    let m10 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_mes_minority_affordable", "removed_civic"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m10.passed && !m10.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M11: Unwiring Tab 6 NTD Drug-Resistance ddG & CRISPR Guide-RNA WASM bindings
    let m11 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_boltzmann_ic50_fold_change", "removed_ntd"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m11.passed && !m11.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M12: Unwiring Tab 8 Post-Quantum NIST FIPS 203 ML-KEM & Shamir M31 WASM bindings
    let m12 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_mlkem_lwe_margin_ok", "removed_pqc"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m12.passed && !m12.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M13: Unwiring Tab 5 Clean-Energy Microgrid (Carnot COP & LiFePO4 48V / DC Cable) WASM bindings
    let m13 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_carnot_heatpump_cop_ok", "removed_grid"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m13.passed && !m13.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M14: Unwiring Tab 7 Climate-Health (ISO 7243 WBGT & Wells-Riley Airborne Risk) WASM bindings
    let m14 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_iso7243_wbgt_outdoor_c", "removed_climate"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m14.passed && !m14.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M15: Unwiring Tab 7 Maternal/Neonatal PPH Shock Index & Pediatric Dual-Cap Dosing WASM bindings
    let m15 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_obstetric_shock_index", "removed_maternal"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m15.passed && !m15.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M16: Unwiring Tab 7 Disaster-Resilience Seismic SF & Byram Wildfire WASM bindings
    let m16 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_byram_fireline_kw_per_m", "removed_disaster"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m16.passed && !m16.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M17: Unwiring Exact-i128 Frontier Math Certifier (Kissing & Golomb Ruler) WASM bindings
    let m17 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_golomb_ruler_5_ok", "removed_math_cert"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m17.passed && !m17.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    // M18: Unwiring Materials/Superconductivity/DFT/D-T Fusion/Battery WASM bindings
    let m18 = audit_offline_pwa_bundle(
        &EMBEDDED_PWA_INDEX_HTML.replace("wasm_fusion_q_engineering", "removed_mat_fusion"),
        EMBEDDED_PWA_SW_JS,
        EMBEDDED_PWA_MANIFEST_JSON,
    );
    if !m18.passed && !m18.all_five_humanitarian_tools_wired_ok {
        killed += 1;
    }

    let mayo_severity = (killed as f64) / (total as f64);
    PwaBatteryReport {
        all_ok: clean.passed && killed == total,
        audit: clean,
        mutants_killed: killed,
        mutants_total: total,
        mayo_severity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_offline_6_language_pwa_passes_and_kills_all_18_mutants() {
        let rep = run_offline_pwa_severe_testing_battery();
        assert!(
            rep.audit.passed,
            "PWA audit findings: {:?}",
            rep.audit.findings
        );
        assert_eq!(rep.mutants_killed, 18);
        assert_eq!(rep.mutants_total, 18);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);
    }
}
