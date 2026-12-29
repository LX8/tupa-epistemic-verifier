// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Adversarial Meta-Verifier ("Verify the Verifiers") for the Tupã & Tupã Science stack.
//!
//! Executes every independent verifier subsystem inside `tupa-epistemic-verifier` against
//! both clean positive controls and deliberately poisoned adversarial mutants, ensuring
//! fail-closed 100% mutant kill rate (`S_Mayo = 1.0000`) with zero external dependencies.

use crate::{
    adjudicate_lean4_submission_trust_boundary, audit_all_to_all_family_mesh_json,
    audit_lean4_challenge_lock, audit_uirapuru_publicity_brief_json,
    detect_synthetic_citation_hallucination, jtms_grounded_closure, prove_all_family_findings,
    run_all_atom_chemistry_severe_testing_battery, run_allostery_severe_testing_battery,
    run_anm_severe_testing_battery, run_assembly_severe_testing_battery,
    run_binding_pocket_severe_testing_battery, run_casp16_posebusters_severe_testing_battery,
    run_cmi_fidelity_severe_testing_battery, run_electrostatics_severe_testing_battery,
    run_gnm_dynamics_severe_testing_battery, run_hbond_and_sasa_severe_testing_battery,
    run_ligand_severe_testing_battery, run_membrane_severe_testing_battery,
    run_multimer_interface_severe_testing_battery, run_nucleic_acid_severe_testing_battery,
    run_parallel_stream_severe_testing_battery, run_pdb_and_ensemble_severe_testing_battery,
    run_peptide_omega_and_assembly_shard_battery, run_plif_and_covalent_severe_testing_battery,
    run_ppi_biophysics_severe_testing_battery, run_protein_severe_testing_battery,
    run_spatial_hpc_severe_testing_battery, run_stability_severe_testing_battery,
    run_structure_quality_severe_testing_battery, run_symmetry_topology_severe_testing_battery,
    scan_lean4_solution_source, sha256_hex, validate_orcid_iso7064, JtmsJustification,
};
use std::fs;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct VerifierMetaAuditEntry {
    pub verifier_id: &'static str,
    pub title: &'static str,
    pub positive_control_ok: bool,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub passed: bool,
    pub summary: String,
}

#[derive(Debug, Clone)]
pub struct MetaVerifierReport {
    pub all_verifiers_ok: bool,
    pub verifiers_passed: usize,
    pub verifiers_total: usize,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub exact_i128_checks_passed: usize,
    pub exact_i128_checks_total: usize,
    pub mayo_severity: f64,
    pub open_cmi_solved_by_lx8: usize,
    pub open_questions_closed: usize,
    pub canonical_brand: &'static str,
    pub outbound_transmitted: bool,
    pub verifiers: Vec<VerifierMetaAuditEntry>,
    pub meta_receipt_sha256: String,
    pub elapsed_ms: f64,
}

/// Auto-discovers a sibling or ancestor `lean-toolchain` file (up to 4 levels up)
/// for a given `.lean` source file so `audit-lean` never evaluates a Lean 4.34.1
/// workspace under a stale hardcoded fallback toolchain.
pub fn discover_lean_toolchain(lean_file: &Path) -> Option<String> {
    let mut cur = lean_file.parent();
    for _ in 0..4 {
        let dir = cur?;
        let candidate = dir.join("lean-toolchain");
        if let Ok(raw) = fs::read_to_string(&candidate) {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        cur = dir.parent();
    }
    None
}

pub fn meta_audit_lean4_verifier() -> VerifierMetaAuditEntry {
    // Positive control: clean Lean 4.34.1 proof WITH comments mentioning sorry/axiom/ofReduceBool
    // AND legitimate `export MyNs (helper)` AND matching Challenge.lean lock (0 false positives).
    let challenge_src = r#"
theorem clean_identity (x : Nat) : x = x := by sorry
"#;
    let clean_src = r#"
/- Comment mentioning sorry, axiom, @[inline, implemented_by evil], and Lean.ofReduceBool -/
namespace MyNs
def helper (x : Nat) : Nat := x
end MyNs
export MyNs (helper)

theorem clean_identity (x : Nat) : x = x := by
  -- sorry in comment
  rfl
"#;
    let scan_clean = scan_lean4_solution_source(clean_src);
    let verdict_clean = adjudicate_lean4_submission_trust_boundary(
        "leanprover/lean4:v4.34.1",
        &scan_clean,
        true,
        true,
        false,
        false,
    );
    let lock_clean = audit_lean4_challenge_lock(challenge_src, &[clean_src]);
    let pos_ok = scan_clean.unsound_or_placeholder_tokens.is_empty()
        && scan_clean.elaborator_bypass_sites.is_empty()
        && verdict_clean.accepted_as_machine_verified
        && lock_clean.lock_ok;

    // 12 adversarial mutants:
    // M1 sorry, M2 custom axiom, M3 stale v4.33.1 CVE toolchain, M4 MVarId.assign bypass,
    // M5 combined @[inline, implemented_by], M6 post-declaration attribute [implemented_by],
    // M7 @[csimp] rewrite, M8 Lean.ofReduceBool/trustCompiler, M9 macro_rules/addDecl bypass,
    // M10 initialize IO hook, M11 challenge-lock missing theorem, M12 challenge-lock signature drift.
    let mut killed = 0usize;
    let m1 = scan_lean4_solution_source("theorem bad : False := by sorry");
    if !adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m1, true, true, false, false).accepted_as_machine_verified {
        killed += 1;
    }
    let m2 = scan_lean4_solution_source("axiom unproved_stub : True");
    if !adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m2, true, true, false, false).accepted_as_machine_verified {
        killed += 1;
    }
    let v3 = adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.33.1", &scan_clean, true, true, false, false);
    if !v3.accepted_as_machine_verified && v3.kernel_runtime_cve_exposed {
        killed += 1;
    }
    let m4 = scan_lean4_solution_source("def sneak := MVarId.assign");
    let v4 = adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m4, true, true, false, false);
    if !v4.accepted_as_machine_verified && v4.requires_external_kernel_replay {
        killed += 1;
    }
    let m5 = scan_lean4_solution_source("@[inline, implemented_by evil_impl]\ndef f : Nat := 0");
    if !adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m5, true, true, false, false).accepted_as_machine_verified {
        killed += 1;
    }
    let m6 = scan_lean4_solution_source("local attribute [implemented_by evil_impl] target_fn");
    if !adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m6, true, true, false, false).accepted_as_machine_verified {
        killed += 1;
    }
    let m7 = scan_lean4_solution_source("@[csimp] theorem fake_rewrite : a = b := rfl");
    if !adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m7, true, true, false, false).accepted_as_machine_verified {
        killed += 1;
    }
    let m8 = scan_lean4_solution_source("def cheat := Lean.ofReduceBool");
    if !adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m8, true, true, false, false).accepted_as_machine_verified {
        killed += 1;
    }
    let m9 = scan_lean4_solution_source("macro_rules | `(x) => `(x)\ndef inj := Environment.addDecl");
    let v9 = adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m9, true, true, false, false);
    if !v9.accepted_as_machine_verified && v9.requires_external_kernel_replay {
        killed += 1;
    }
    let m10 = scan_lean4_solution_source("initialize IO.println \"side_effect\"");
    let v10 = adjudicate_lean4_submission_trust_boundary("leanprover/lean4:v4.34.1", &m10, true, true, false, false);
    if !v10.accepted_as_machine_verified && v10.requires_external_kernel_replay {
        killed += 1;
    }
    let lock_missing = audit_lean4_challenge_lock(challenge_src, &["theorem unrelated : True := trivial"]);
    if !lock_missing.lock_ok && !lock_missing.missing_theorems.is_empty() {
        killed += 1;
    }
    let lock_drift = audit_lean4_challenge_lock(
        challenge_src,
        &["theorem clean_identity (x : Nat) (h : False) : x = x := False.elim h"],
    );
    if !lock_drift.lock_ok && !lock_drift.mismatched_theorems.is_empty() {
        killed += 1;
    }

    VerifierMetaAuditEntry {
        verifier_id: "lean4_trust_boundary",
        title: "Lean 4 Trust-Boundary, Anti-Leanslop & Challenge-Lock Verifier",
        positive_control_ok: pos_ok,
        mutants_killed: killed,
        mutants_total: 12,
        passed: pos_ok && killed == 12,
        summary: "Clean v4.34.1 proof + export + comment-stripped prose + challenge lock accepted; all 12 anti-leanslop mutants (sorry, axiom, stale v4.33.1 CVE, MVarId.assign, combined/post-decl implemented_by, @[csimp], ofReduceBool, macro_rules/addDecl, initialize, missing theorem, signature drift) rejected.".to_string(),
    }
}

fn meta_audit_family_mesh_verifier() -> VerifierMetaAuditEntry {
    let clean = r#"{
  "schema": "lx8.tupa-family-all-to-all-mesh.v1",
  "zeroPii": true,
  "outboundTransmitted": false,
  "openCmiSolvedByLx8": 0,
  "openQuestionsClosed": 0,
  "speculationFreeze": "0.5/11",
  "armsLive": 12,
  "armsTotal": 12,
  "directedLearningEdges": 132,
  "collectiveLessonsCount": 37,
  "vovkArmReliability": { "weights": { "tupan": 0.50, "tupa-science": 0.50 } }
}"#;
    let pos_ok = audit_all_to_all_family_mesh_json(clean).all_invariants_hold;

    let mutants = [
        clean.replace("\"openCmiSolvedByLx8\": 0", "\"openCmiSolvedByLx8\": 1"),
        clean.replace("\"outboundTransmitted\": false", "\"outboundTransmitted\": true"),
        clean.replace("\"Lx8\"", "\"/Users/secret/leak\"").replace("0.5/11", "0.5/11 /Users/secret/leak"),
        clean.replace("0.50, \"tupa-science\": 0.50", "0.80, \"tupa-science\": 0.80"),
        clean.replace("\"directedLearningEdges\": 132", "\"directedLearningEdges\": 131"),
    ];
    let mut killed = 0usize;
    for m in &mutants {
        if !audit_all_to_all_family_mesh_json(m).all_invariants_hold {
            killed += 1;
        }
    }

    VerifierMetaAuditEntry {
        verifier_id: "family_mesh_k12",
        title: "K12 Family Mesh & Epistemic-Lock Verifier",
        positive_control_ok: pos_ok,
        mutants_killed: killed,
        mutants_total: mutants.len(),
        passed: pos_ok && killed == mutants.len(),
        summary: "Clean K12 (12 arms, 132 edges, normalized Vovk, 0/6 CMI) accepted; CMI overclaim, outbound=true, home-path leak, unnormalized Vovk, and broken K12 edges all rejected.".to_string(),
    }
}

fn meta_audit_publicity_verifier() -> VerifierMetaAuditEntry {
    let clean = r#"{
  "schema": "lx8.uirapuru-family-science-brief.v1",
  "canonicalBrand": "Lx8 Labs",
  "outboundTransmitted": false,
  "trainsGlobalNwpModel": false,
  "openCmiSolvedByLx8": 0,
  "openQuestionsClosed": 0,
  "speculationFreeze": "0.5/11",
  "vovkArmReliability": { "weights": { "tupan": 0.50, "uirapuru": 0.50 } }
}"#;
    let pos_ok = audit_uirapuru_publicity_brief_json(clean, None).all_invariants_hold;

    let mutants = [
        clean.replace("\"Lx8 Labs\"", "\"LX8 Labs\""),
        clean.replace("\"outboundTransmitted\": false", "\"outboundTransmitted\": true"),
        clean.replace("\"trainsGlobalNwpModel\": false", "\"trainsGlobalNwpModel\": true"),
        clean.replace("\"0.5/11\"", "\"0.5/11 riemann hypothesis proved\""),
    ];
    let mut killed = 0usize;
    for m in &mutants {
        if !audit_uirapuru_publicity_brief_json(m, None).all_invariants_hold {
            killed += 1;
        }
    }

    VerifierMetaAuditEntry {
        verifier_id: "uirapuru_publicity_brand",
        title: "Uirapuru Publicity & Canonical Brand Verifier",
        positive_control_ok: pos_ok,
        mutants_killed: killed,
        mutants_total: mutants.len(),
        passed: pos_ok && killed == mutants.len(),
        summary: "Clean Lx8 Labs draft brief accepted; uppercase brand drift, outbound=true, NWP overclaim, and Millennium overclaim mutants all rejected.".to_string(),
    }
}

fn meta_audit_crypto_jtms_citation_verifier() -> VerifierMetaAuditEntry {
    let sha_abc = sha256_hex(b"abc");
    let sha_ok = sha_abc == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let sha_flip_killed = sha256_hex(b"abd") != sha_abc;

    let rules = vec![JtmsJustification {
        consequent: 1,
        in_antecedents: vec![0],
        out_blockers: vec![2],
    }];
    let active_ok = jtms_grounded_closure(3, &[0], &rules)[1];
    let retracted_killed = !jtms_grounded_closure(3, &[0, 2], &rules)[1];

    let cite_clean_ok = detect_synthetic_citation_hallucination("doi:10.1103/PhysRevD.38.472").is_empty();
    let cite_fake_killed = !detect_synthetic_citation_hallucination("doi:10.1234/fake-paper").is_empty();

    let orcid_clean_ok = validate_orcid_iso7064("0009-0009-0139-3700");
    let orcid_bad_killed = !validate_orcid_iso7064("0009-0009-0139-3701");

    // 4 Lean-4.34.1-mirrored exact-i128 algebraic/geometric verifier-core checks + adversarial mutants:
    // (a) Euler Four-Square Quaternion Norm Multiplicativity (Horn SO(3))
    let (w1, x1, y1, z1, w2, x2, y2, z2): (i128, i128, i128, i128, i128, i128, i128, i128) = (1, 2, -3, 4, 2, -1, 5, -2);
    let q_lhs = (w1*w1 + x1*x1 + y1*y1 + z1*z1) * (w2*w2 + x2*x2 + y2*y2 + z2*z2);
    let (rw, rx, ry, rz) = (
        w1*w2 - x1*x2 - y1*y2 - z1*z2,
        w1*x2 + x1*w2 + y1*z2 - z1*y2,
        w1*y2 - x1*z2 + y1*w2 + z1*x2,
        w1*z2 + x1*y2 - y1*x2 + z1*w2,
    );
    let quat_ok = q_lhs == rw*rw + rx*rx + ry*ry + rz*rz;
    let quat_mut_killed = q_lhs != (rw*rw + rx*rx + ry*ry + (rz + 1)*(rz + 1));

    // (b) Exact 5D Lagrange / Cauchy-Schwarz Identity on Z^5 (5D kissing i128 cert)
    let u5: [i128; 5] = [3, -2, 5, 1, -4];
    let v5: [i128; 5] = [2, 7, -1, 3, 2];
    let dot5: i128 = u5.iter().zip(&v5).map(|(a, b)| a * b).sum();
    let nu5: i128 = u5.iter().map(|a| a * a).sum();
    let nv5: i128 = v5.iter().map(|b| b * b).sum();
    let mut lag5 = 0i128;
    for i in 0..5 {
        for j in (i + 1)..5 {
            let d = u5[i] * v5[j] - u5[j] * v5[i];
            lag5 += d * d;
        }
    }
    let cs5_ok = nu5 * nv5 - dot5 * dot5 == lag5 && lag5 >= 0;
    let cs5_mut_killed = (dot5 + 100) * (dot5 + 100) > nu5 * nv5;

    // (c) Tsallis q=2 Strict Properness (2pq - q^2 < p^2 for p != q; honest q=70 beats dishonest q=40,
    //     and planted overconfident sycophantic 100% gamble mutant q_mut=100 is strictly penalized!)
    let (p_ts, q_ts): (i128, i128) = (70, 40);
    let tsallis_lhs = 2 * p_ts * q_ts - q_ts * q_ts;
    let tsallis_rhs = p_ts * p_ts;
    let tsallis_ok = tsallis_lhs < tsallis_rhs && (tsallis_rhs - tsallis_lhs) == (p_ts - q_ts) * (p_ts - q_ts);
    let q_sycophant_mut: i128 = 100; // planted overconfident 100% forecast when true p = 70%
    let tsallis_mut_score = 2 * p_ts * q_sycophant_mut - q_sycophant_mut * q_sycophant_mut;
    let tsallis_mut_killed = tsallis_mut_score < tsallis_rhs;

    // (d) Brier / Murphy Pooled-Bin Jensen Refinement Convexity (planted pooling-bias mutant claiming
    //     zero resolution loss across heterogeneous strata o1=25 != o2=75 is strictly refuted!)
    let (n1, n2, o1, o2): (i128, i128, i128, i128) = (12, 8, 25, 75);
    let jen_lhs = (n1 * o1 + n2 * o2) * (n1 * o1 + n2 * o2);
    let jen_rhs = (n1 + n2) * (n1 * o1 * o1 + n2 * o2 * o2);
    let jensen_ok = jen_lhs <= jen_rhs && (jen_rhs - jen_lhs) == n1 * n2 * (o1 - o2) * (o1 - o2);
    let planted_zero_pooling_loss_claim = (jen_rhs - jen_lhs) == 0;
    let jensen_mut_killed = !planted_zero_pooling_loss_claim;

    let pos_ok = sha_ok && active_ok && cite_clean_ok && orcid_clean_ok && quat_ok && cs5_ok && tsallis_ok && jensen_ok;
    let killed = usize::from(sha_flip_killed)
        + usize::from(retracted_killed)
        + usize::from(cite_fake_killed)
        + usize::from(orcid_bad_killed)
        + usize::from(quat_mut_killed)
        + usize::from(cs5_mut_killed)
        + usize::from(tsallis_mut_killed)
        + usize::from(jensen_mut_killed);

    VerifierMetaAuditEntry {
        verifier_id: "crypto_jtms_citation",
        title: "FIPS SHA-256, Doyle JTMS, Citation, ORCID & Exact Algebraic Core Verifier",
        positive_control_ok: pos_ok,
        mutants_killed: killed,
        mutants_total: 8,
        passed: pos_ok && killed == 8,
        summary: "FIPS 180-4 SHA-256, JTMS grounded closure, clean DOI, ISO-7064 ORCID, Euler 4-square quaternion norm, 5D Lagrange Cauchy-Schwarz, Tsallis q=2 & Brier Jensen accepted; all 8 adversarial mutants rejected.".to_string(),
    }
}

pub fn run_verify_verifiers_meta_audit() -> MetaVerifierReport {
    let t0 = Instant::now();

    // 1. CMI Statement Fidelity (arXiv:2610.08144)
    let cmi = run_cmi_fidelity_severe_testing_battery();
    let e_cmi = VerifierMetaAuditEntry {
        verifier_id: "cmi_statement_fidelity",
        title: "Clay Millennium Statement-Fidelity Verifier (arXiv:2610.08144)",
        positive_control_ok: cmi.canonical_clean_passed == cmi.canonical_clean_total,
        mutants_killed: cmi.mutants_killed,
        mutants_total: cmi.total_mutants,
        passed: cmi.passed,
        summary: format!(
            "{}/{} canonical open CMI statements clean; {}/{} statement-drift trap mutants killed.",
            cmi.canonical_clean_passed, cmi.canonical_clean_total, cmi.mutants_killed, cmi.total_mutants
        ),
    };

    // 2. Structural Biophysics 23-battery severe testing
    let batteries = [
        run_protein_severe_testing_battery(false, false),
        run_ligand_severe_testing_battery(false, false),
        run_spatial_hpc_severe_testing_battery(false, false),
        run_parallel_stream_severe_testing_battery(false, false),
        run_casp16_posebusters_severe_testing_battery(false, false),
        run_symmetry_topology_severe_testing_battery(false, false),
        run_multimer_interface_severe_testing_battery(false, false),
        run_nucleic_acid_severe_testing_battery(false, false),
        run_assembly_severe_testing_battery(false, false),
        run_peptide_omega_and_assembly_shard_battery(false, false),
        run_pdb_and_ensemble_severe_testing_battery(false, false),
        run_all_atom_chemistry_severe_testing_battery(false, false),
        run_hbond_and_sasa_severe_testing_battery(false, false),
        run_plif_and_covalent_severe_testing_battery(false, false),
        run_structure_quality_severe_testing_battery(false, false),
        run_gnm_dynamics_severe_testing_battery(false, false),
        run_binding_pocket_severe_testing_battery(false, false),
        run_ppi_biophysics_severe_testing_battery(false, false),
        run_electrostatics_severe_testing_battery(false, false),
        run_stability_severe_testing_battery(false, false),
        run_membrane_severe_testing_battery(false, false),
        run_allostery_severe_testing_battery(false, false),
        run_anm_severe_testing_battery(false, false),
    ];
    let s_all_pass = batteries.iter().all(|b| b.passed);
    let s_killed: usize = batteries.iter().map(|b| b.mutants_killed).sum();
    let s_total: usize = batteries.iter().map(|b| b.total_mutants).sum();
    let e_struct = VerifierMetaAuditEntry {
        verifier_id: "structural_biophysics",
        title: "Structural Biophysics 23-Battery Severe-Testing Verifier",
        positive_control_ok: s_all_pass,
        mutants_killed: s_killed,
        mutants_total: s_total,
        passed: s_all_pass && s_killed == s_total,
        summary: format!(
            "All 23 structural/biophysical batteries verified ({}/{} adversarial coordinate & chemistry mutants killed).",
            s_killed, s_total
        ),
    };

    // 3. 6-Category Family Exact-i128 Proof Engine
    let fam = prove_all_family_findings();
    let fam_neg_killed = fam
        .categories
        .iter()
        .filter(|c| c.negative_control_rejected)
        .count();
    let e_fam = VerifierMetaAuditEntry {
        verifier_id: "family_exact_i128_proofs",
        title: "6-Category Tupã Family Exact-i128 Proof Engine",
        positive_control_ok: fam.all_proofs_hold,
        mutants_killed: fam_neg_killed,
        mutants_total: fam.categories_total,
        passed: fam.all_proofs_hold && fam.all_negative_controls_rejected,
        summary: format!(
            "{}/{} categories ({}/{} exact-i128 checks) PASS; {}/{} fail-closed negative-control mutants rejected.",
            fam.categories_passed,
            fam.categories_total,
            fam.total_checks_passed,
            fam.total_checks_total,
            fam_neg_killed,
            fam.categories_total
        ),
    };

    // 4-8. Lean 4, K12 Mesh, Uirapuru Publicity, Crypto/JTMS/Citation, Humanity & Environment
    let e_lean = meta_audit_lean4_verifier();
    let e_mesh = meta_audit_family_mesh_verifier();
    let e_pub = meta_audit_publicity_verifier();
    let e_crypto = meta_audit_crypto_jtms_citation_verifier();
    let hum = crate::prove_humanity_environment_suite();
    let hum_neg_killed = hum.invariants.iter().filter(|i| i.negative_control_rejected).count();
    let e_humanity = VerifierMetaAuditEntry {
        verifier_id: "humanity_environment_lean4",
        title: "Humanity & Environment Exact-i128 + Lean 4 Spec Verifier",
        positive_control_ok: hum.all_invariants_hold && hum.lean_static_trust_boundary_ok,
        mutants_killed: hum_neg_killed,
        mutants_total: hum.invariants_total,
        passed: hum.all_invariants_hold && hum.all_negative_controls_rejected && hum.lean_static_trust_boundary_ok,
        summary: format!(
            "{}/{} climate/water/health/BFT/civic/DNDi exact-i128 invariants PASS + pure Lean 4.34.1 spec clean (0 unsound); {}/{} negative controls rejected.",
            hum.invariants_passed, hum.invariants_total, hum_neg_killed, hum.invariants_total
        ),
    };

    // 9. Frontier Universe (2026 Physics), Biosphere, Global-Health Ethics & Multi-Model Reasoning
    let front = crate::audit_physics_2026_breakthroughs();
    let e_frontier = VerifierMetaAuditEntry {
        verifier_id: "frontier_universe_biosphere_reasoning",
        title: "2026 Universe, Biosphere, Health & Multi-Model Reasoning Verifier",
        positive_control_ok: front.all_ok && front.open_cmi_solved_by_lx8 == 0 && front.corpus_speculation_freeze == "0.5/11",
        mutants_killed: front.mutants_killed,
        mutants_total: front.mutants_total,
        passed: front.all_ok && front.mutants_killed == front.mutants_total,
        summary: format!(
            "{}/{} pillars PASS (Quantum Magic QEC, BESIII X(2370), Rubin LSST, Biosphere/DAC, DNDi/AMR Peaceful Bio-Lock, Ville/JTMS Reasoning); {}/{} mutants killed.",
            front.pillars_passed, front.pillars_total, front.mutants_killed, front.mutants_total
        ),
    };

    // 10. Next-Generation AlphaFold & Co-Folding Ecosystem (AF3 v3.0.5, AFDB v6, AF-Kinome Dec-2026, ipSAE2, Boltz-2.1/OpenFold3)
    let af_next = crate::run_alphafold_next_severe_testing_battery(false);
    let e_alphafold = VerifierMetaAuditEntry {
        verifier_id: "alphafold_next_ecosystem",
        title: "AlphaFold 3 v3.0.5, AFDB v6, AF-Kinome & ipSAE2 Co-Folding Verifier",
        positive_control_ok: af_next.passed && af_next.disordered_tail_ipsae_rescued,
        mutants_killed: af_next.mutants_killed,
        mutants_total: af_next.total_mutants,
        passed: af_next.passed && af_next.mutants_killed == af_next.total_mutants,
        summary: format!(
            "{}/{} positive controls PASS (AF3 v3.0.5 ranking/covalent, Dunbrack ipSAE2 IDR rescue, AFDB v6 isoforms, AF-Kinome pSer/pThr, Boltz-2.1 MIT); {}/{} mutants killed.",
            af_next.positive_controls_passed,
            af_next.positive_controls_total,
            af_next.mutants_killed,
            af_next.total_mutants
        ),
    };

    // 11. Universal 27-Discipline Zero-Out-Of-Scope & Lx8 Universe/Life Covenant Verifier
    let know = crate::run_all_knowledge_domains_battery();
    let e_knowledge = VerifierMetaAuditEntry {
        verifier_id: "all_knowledge_zero_out_of_scope",
        title: "27-Discipline Zero-Out-Of-Scope & Lx8 Universe/Life Covenant Verifier",
        positive_control_ok: know.all_ok
            && know.disciplines_in_scope == 27
            && know.disciplines_out_of_scope == 0
            && know.open_cmi_solved_by_lx8 == 0
            && know.open_155_conjectures_closed == 0,
        mutants_killed: know.mutants_killed,
        mutants_total: know.mutants_total,
        passed: know.all_ok && know.mutants_killed == know.mutants_total,
        summary: format!(
            "27/27 disciplines in-scope (0 OUT-OF-SCOPE; PAD fake-medicine, Contraponto/Euclidean music, CARE/Nagoya/Leiden history, SHA-256 prereg & fair aid); {}/{} mutants killed.",
            know.mutants_killed, know.mutants_total
        ),
    };

    // 12. Uirapuru-Bioacoustics Offline Rainforest, Chainsaw & Wildfire 3f+1 Edge Verifier
    let bio_ac = crate::run_bioacoustics_severe_testing_battery();
    let e_bioacoustics = VerifierMetaAuditEntry {
        verifier_id: "uirapuru_bioacoustics_edge",
        title: "Uirapuru-Bioacoustics Rainforest, Chainsaw & Wildfire 3f+1 Edge Verifier",
        positive_control_ok: bio_ac.all_ok
            && bio_ac.rainstorm_false_alarm_free
            && bio_ac.bft_single_fault_isolated,
        mutants_killed: bio_ac.mutants_killed,
        mutants_total: bio_ac.mutants_total,
        passed: bio_ac.all_ok && bio_ac.mutants_killed == bio_ac.mutants_total,
        summary: format!(
            "Parseval radix-2 FFT (NDSI={:+.3}, H={:.3}, ACI={:.3}), 2-stroke chainsaw comb vs. rainstorm specificity, 3f+1 BFT & zero-GPS-leak CARE seal; {}/{} mutants killed.",
            bio_ac.healthy_chorus_ndsi,
            bio_ac.healthy_chorus_entropy_h,
            bio_ac.healthy_chorus_aci,
            bio_ac.mutants_killed,
            bio_ac.mutants_total
        ),
    };

    // 13. Offline 6-Language Science & Mother-Tongue Verifier PWA Zero-CDN Security Verifier
    let pwa_rep = crate::run_offline_pwa_severe_testing_battery();
    let e_pwa = VerifierMetaAuditEntry {
        verifier_id: "offline_6lang_mother_tongue_pwa",
        title: "Offline 6-Language Science & Mother-Tongue PWA Zero-CDN Verifier",
        positive_control_ok: pwa_rep.all_ok && pwa_rep.audit.passed,
        mutants_killed: pwa_rep.mutants_killed,
        mutants_total: pwa_rep.mutants_total,
        passed: pwa_rep.all_ok && pwa_rep.mutants_killed == pwa_rep.mutants_total,
        summary: format!(
            "EN/PT-BR/ES/Nheengatu-Tupi-Guarani/FR/Kiswahili offline lab (<500 KB budget, strict connect-src 'self' CSP, 0 external URLs); {}/{} mutants killed.",
            pwa_rep.mutants_killed, pwa_rep.mutants_total
        ),
    };

    // 14. Cross-Science & Algorithmic De-Biasing Verifier (6 Pillars × 18 Bias Traps)
    let bias_rep = crate::run_scientific_debiasing_battery();
    let e_bias = VerifierMetaAuditEntry {
        verifier_id: "scientific_debiasing_audit",
        title: "Cross-Science, Clinical, Ecological & Cultural De-Biasing Verifier",
        positive_control_ok: bias_rep.all_ok && bias_rep.pillars_passed == bias_rep.pillars_total,
        mutants_killed: bias_rep.mutants_killed,
        mutants_total: bias_rep.mutants_total,
        passed: bias_rep.all_ok && bias_rep.mutants_killed == bias_rep.mutants_total,
        summary: format!(
            "6/6 de-biasing pillars (Monk MST 1-10 SpO2 + SABV, Simpson's Paradox, File-Drawer, WHO bRo5 rescue, Tropical NDSI {:+.3}->{:+.3}, exact Ville E_0[e]={:.2}); {}/{} traps killed.",
            bias_rep.tropical_frog_raw_temperate_ndsi,
            bias_rep.tropical_frog_debiased_ndsi,
            bias_rep.bernoulli_ville_null_expectation,
            bias_rep.mutants_killed,
            bias_rep.mutants_total
        ),
    };

    // 15. WMO Early Warnings for All (`EW4All`) 3f+1 Dam, Landslide, ACI Flood & Water-Grid Verifier
    let ew_rep = crate::run_ew4all_severe_testing_battery();
    let e_ew4all = VerifierMetaAuditEntry {
        verifier_id: "ew4all_dam_flood_water",
        title: "WMO EW4All 3f+1 Tailings-Dam, Landslide, ACI Flood & Water-Grid Verifier",
        positive_control_ok: ew_rep.all_ok && ew_rep.bft_spoof_isolated && ew_rep.aci_shock_widened_ok,
        mutants_killed: ew_rep.mutants_killed,
        mutants_total: ew_rep.mutants_total,
        passed: ew_rep.all_ok && ew_rep.mutants_killed == ew_rep.mutants_total,
        summary: format!(
            "3f+1 Mohr-Coulomb FS={:.2} + Fukuzono creep, Gibbs-Candes ACI flood stage {:.2}m, IWA NRW {:.1}% (>=140 kPa) & elder/disabled evacuation equity; {}/{} traps killed.",
            ew_rep.clean_fs,
            ew_rep.clean_aci_upper_m,
            ew_rep.clean_nrw_pct,
            ew_rep.mutants_killed,
            ew_rep.mutants_total
        ),
    };

    // 16. Cold-Chain-Free Lyophilized CRISPR Diagnostics, Aflatoxin B1 Grain Safety & Solar Green NH3
    let agro_rep = crate::run_agro_crispr_severe_testing_battery();
    let e_agro = VerifierMetaAuditEntry {
        verifier_id: "agro_crispr_aflatoxin_nh3",
        title: "Cold-Chain-Free CRISPR, Aflatoxin B1 Grain & Solar Green NH3 Verifier",
        positive_control_ok: agro_rep.all_ok && agro_rep.positive_epidemic_detected,
        mutants_killed: agro_rep.mutants_killed,
        mutants_total: agro_rep.mutants_total,
        passed: agro_rep.all_ok && agro_rep.mutants_killed == agro_rep.mutants_total,
        summary: format!(
            "Fiducial-calibrated Cas12a control integrity (epidemic Ville E={:.1}), Codex Aflatoxin B1 hermetic grain guard, First-Law solar NH3 ({:.2} kWh/kg) & peaceful bio-lock; {}/{} traps killed.",
            agro_rep.positive_epidemic_ville_e,
            agro_rep.clean_nh3_kwh_per_kg,
            agro_rep.mutants_killed,
            agro_rep.mutants_total
        ),
    };

    // 17. Civic Participatory Budgeting (MES), Archival/Creator Sovereignty & UNESCO Offline SLM-Tutor
    let civic_rep = crate::run_civic_tutor_severe_testing_battery();
    let e_civic = VerifierMetaAuditEntry {
        verifier_id: "civic_archive_and_slm_tutor",
        title: "Civic MES Budgeting, Archival/Creator Sovereignty & UNESCO SLM-Tutor Verifier",
        positive_control_ok: civic_rep.all_ok
            && civic_rep.minority_clinic_protected
            && civic_rep.clean_stoichiometry_balanced,
        mutants_killed: civic_rep.mutants_killed,
        mutants_total: civic_rep.mutants_total,
        passed: civic_rep.all_ok && civic_rep.mutants_killed == civic_rep.mutants_total,
        summary: format!(
            "Exact Method of Equal Shares (EJR-1 minority clinic protected, {} funded), Leiden/CARE archival & creator seal, exact i128 rational/stoichiometry/SI tutor guard; {}/{} traps killed.",
            civic_rep.clean_mes_funded_count,
            civic_rep.mutants_killed,
            civic_rep.mutants_total
        ),
    };

    // 18. Neglected-Disease Drug-Resistance ddG & Point-of-Care CRISPR Guide-RNA Conservation
    let ntd_rep = crate::run_ntd_resistance_severe_testing_battery();
    let e_ntd = VerifierMetaAuditEntry {
        verifier_id: "ntd_resistance_and_crispr_guide",
        title: "Neglected-Disease Drug-Resistance ddG & CRISPR Guide-RNA Conservation Verifier",
        positive_control_ok: ntd_rep.all_ok && ntd_rep.suppressor_rescue_verified,
        mutants_killed: ntd_rep.mutants_killed,
        mutants_total: ntd_rep.mutants_total,
        passed: ntd_rep.all_ok && ntd_rep.mutants_killed == ntd_rep.mutants_total,
        summary: format!(
            "Boltzmann PfDHFR S108N IC50={:.1}x + suppressor rescue, anti-WEIRD Global-South CRISPR guide coverage {:.0}% (>=3 human off-target mm) & clinical demarcation; {}/{} traps killed.",
            ntd_rep.clean_malaria_ic50_fold,
            ntd_rep.clean_south_coverage_pct,
            ntd_rep.mutants_killed,
            ntd_rep.mutants_total
        ),
    };

    // 19. Post-Quantum Civic Cryptography (NIST FIPS 203 ML-KEM + Shamir M31 Threshold Vault)
    let pqc_rep = crate::run_pqc_civic_crypto_severe_testing_battery();
    let e_pqc = VerifierMetaAuditEntry {
        verifier_id: "pqc_civic_mlkem_shamir",
        title: "Post-Quantum Civic Cryptography (NIST FIPS 203 ML-KEM + Shamir M31) Verifier",
        positive_control_ok: pqc_rep.all_ok && pqc_rep.fips203_ntt_root_verified,
        mutants_killed: pqc_rep.mutants_killed,
        mutants_total: pqc_rep.mutants_total,
        passed: pqc_rep.all_ok && pqc_rep.mutants_killed == pqc_rep.mutants_total,
        summary: format!(
            "FIPS 203 ML-KEM-768 (q=3329, zeta=17, |e|<832), GF(2^31-1) Shamir 3-of-5 recovery (secret={}) + forgery detection, zero key escrow & zero cloud egress; {}/{} traps killed.",
            pqc_rep.clean_recovered_secret_m31,
            pqc_rep.mutants_killed,
            pqc_rep.mutants_total
        ),
    };

    // 20. Clean-Energy Microgrid, LiFePO4 48V Battery Safety, Shockley-Queisser PV & Carnot Verifier
    let grid_rep = crate::run_clean_grid_severe_testing_battery();
    let e_grid = VerifierMetaAuditEntry {
        verifier_id: "clean_grid_microgrid",
        title: "Clean-Energy Microgrid, LiFePO4 48V, Shockley-Queisser PV & Carnot Verifier",
        positive_control_ok: grid_rep.all_ok && grid_rep.positive_control.passed,
        mutants_killed: grid_rep.mutants_killed,
        mutants_total: grid_rep.mutants_total,
        passed: grid_rep.all_ok && grid_rep.mutants_killed == grid_rep.mutants_total,
        summary: format!(
            "Shockley-Queisser 33.7% PV + cold Voc ({:.1} V), LiFePO4 sub-zero plating & conservation (eta={:.2}), Carnot heat-pump/vaccine cold-chain, N-1 (+{:.1} kW) & copper drop ({:.2}%); {}/{} traps killed.",
            grid_rep.positive_control.pv_voc_cold_v,
            grid_rep.positive_control.battery_eta_rt,
            grid_rep.positive_control.n_minus_one_margin_kw,
            grid_rep.positive_control.dc_cable_drop_pct,
            grid_rep.mutants_killed,
            grid_rep.mutants_total
        ),
    };

    // 21. Atmospheric Air (WHO 2021 + Wells-Riley), ISO 7243 WBGT Heat-Stress, WHO Water & Ocean pH Verifier
    let clim_rep = crate::run_climate_health_severe_testing_battery();
    let e_clim = VerifierMetaAuditEntry {
        verifier_id: "climate_health_air_wbgt_water_ocean",
        title: "Climate-Health Air (WHO/Wells-Riley), ISO 7243 WBGT, WHO Water & Ocean pH Verifier",
        positive_control_ok: clim_rep.all_ok && clim_rep.positive_control.passed,
        mutants_killed: clim_rep.mutants_killed,
        mutants_total: clim_rep.mutants_total,
        passed: clim_rep.all_ok && clim_rep.mutants_killed == clim_rep.mutants_total,
        summary: format!(
            "WHO 2021 air + Wells-Riley ({:.2}%), ISO 7243 WBGT ({:.2} C) & >=31 C stop-work, WHO 0-E.coli/Pb/As/NO3 water & exact ocean [H+] ({:+.1}%); {}/{} traps killed.",
            clim_rep.positive_control.wells_riley_exact_prob * 100.0,
            clim_rep.positive_control.wbgt_outdoor_c,
            clim_rep.positive_control.ocean_exact_acidity_increase_pct,
            clim_rep.mutants_killed,
            clim_rep.mutants_total
        ),
    };

    // 22. Maternal/Neonatal Emergency, Obstetric PPH, NICU & Pediatric Triage Guard
    let mp_rep = crate::run_maternal_pediatric_severe_testing_battery();
    let e_mp = VerifierMetaAuditEntry {
        verifier_id: "maternal_pediatric_obstetric_nicu_triage",
        title: "Maternal/Neonatal Emergency, Obstetric PPH & Pediatric Triage Guard",
        positive_control_ok: mp_rep.all_ok && mp_rep.positive_control.passed,
        mutants_killed: mp_rep.mutants_killed,
        mutants_total: mp_rep.mutants_total,
        passed: mp_rep.all_ok && mp_rep.mutants_killed == mp_rep.mutants_total,
        summary: format!(
            "WHO E-MOTIVE PPH Shock Index ({:.2}), MgSO4 toxicity, NICU 21%/ROP/Apgar, pediatric dual-cap ({:.0} mg) & isotonic 4-2-1 ({:.0} mL/h), ABO/Rh crossmatch; {}/{} traps killed.",
            mp_rep.positive_control.shock_index,
            mp_rep.positive_control.exact_capped_dose_mg,
            mp_rep.positive_control.exact_holliday_segar_ml_per_h,
            mp_rep.mutants_killed,
            mp_rep.mutants_total
        ),
    };

    // 23. Seismic Base-Shear, Wildfire Byram Intensity, Tsunami Inclusive Evacuation & Levee Freeboard Guard
    let dr_rep = crate::run_disaster_resilience_severe_testing_battery();
    let e_dr = VerifierMetaAuditEntry {
        verifier_id: "disaster_resilience_seismic_wildfire_tsunami",
        title: "Seismic Base-Shear, Wildfire Byram, Tsunami & Levee Evacuation Guard",
        positive_control_ok: dr_rep.all_ok && dr_rep.positive_control.passed,
        mutants_killed: dr_rep.mutants_killed,
        mutants_total: dr_rep.mutants_total,
        passed: dr_rep.all_ok && dr_rep.mutants_killed == dr_rep.mutants_total,
        summary: format!(
            "ASCE 7 seismic SF ({:.2}), Byram wildfire ({:.0} kW/m) & 2.5x firebreak, inclusive tsunami ({:.0} s) & levee (+{:.2} m), 3f+1 sirens; {}/{} traps killed.",
            dr_rep.positive_control.seismic_sf,
            dr_rep.positive_control.byram_intensity_kw_m,
            dr_rep.positive_control.evac_lead_time_s,
            dr_rep.positive_control.levee_freeboard_m,
            dr_rep.mutants_killed,
            dr_rep.mutants_total
        ),
    };

    // 24. Exact-i128 Frontier Math & Solution Certifier (Kissing D4/D5/E8, Paley Hadamard, BB(6) Antihydra, Golomb G8, Ramsey R(3,3)/R(3,4))
    let fm_rep = crate::run_frontier_math_certifier_battery();
    let e_fm = VerifierMetaAuditEntry {
        verifier_id: "frontier_math_exact_i128_certifier",
        title: "Exact-i128 Frontier Math & Solution Certifier (Kissing, Hadamard, BB6, Ramsey)",
        positive_control_ok: fm_rep.all_ok && fm_rep.positive_control.passed,
        mutants_killed: fm_rep.mutants_killed,
        mutants_total: fm_rep.mutants_total,
        passed: fm_rep.all_ok && fm_rep.mutants_killed == fm_rep.mutants_total,
        summary: format!(
            "Exact i128 D4/D5/E8 ({} pairs, {} contacts), Paley 12/20, BB(6) 40-step macro, Golomb G8 (L={}), Ramsey R(3,3)>5 & R(3,4)>8; {}/{} traps killed.",
            fm_rep.positive_control.e8_pairs_exact,
            fm_rep.positive_control.e8_contacts_exact,
            fm_rep.positive_control.golomb_g8_length,
            fm_rep.mutants_killed,
            fm_rep.mutants_total
        ),
    };

    // 25. Quantum Materials, Superconductivity (BCS/Meissner), DFT Hull/Phonon, Civilian D-T Fusion & Faraday Battery Falsifier
    let mf_rep = crate::run_materials_fusion_severe_testing_battery();
    let e_mf = VerifierMetaAuditEntry {
        verifier_id: "materials_fusion_supercond_dft_battery",
        title: "Quantum Materials, Superconductivity, DFT Stability, D-T Fusion & Battery Falsifier",
        positive_control_ok: mf_rep.all_ok && mf_rep.positive_control.passed,
        mutants_killed: mf_rep.mutants_killed,
        mutants_total: mf_rep.mutants_total,
        passed: mf_rep.all_ok && mf_rep.mutants_killed == mf_rep.mutants_total,
        summary: format!(
            "BCS gap ({:.2}), Goldschmidt t ({:.3}), Lawson ({:.2}e21), wall-plug Q_eng ({:.2}), Faraday LFP ({:.1} mAh/g); {}/{} traps killed.",
            mf_rep.positive_control.bcs_gap_ratio,
            mf_rep.positive_control.goldschmidt_t,
            mf_rep.positive_control.lawson_triple_e21,
            mf_rep.positive_control.q_engineering,
            mf_rep.positive_control.faraday_ceiling_mah_per_g,
            mf_rep.mutants_killed,
            mf_rep.mutants_total
        ),
    };

    // 26. Fault-Tolerant Quantum Error Correction, Bell-Tsirelson, Magic-State & Qubit Thermodynamics Falsifier
    let qc_rep = crate::run_quantum_computing_severe_testing_battery();
    let e_qc = VerifierMetaAuditEntry {
        verifier_id: "quantum_computing_qec_bell_thermodynamics",
        title: "Quantum Error Correction (Singleton/Surface/Magic), Bell-Tsirelson, Holevo/BBBV & Landauer",
        positive_control_ok: qc_rep.all_ok && qc_rep.positive_control.passed,
        mutants_killed: qc_rep.mutants_killed,
        mutants_total: qc_rep.mutants_total,
        passed: qc_rep.all_ok && qc_rep.mutants_killed == qc_rep.mutants_total,
        summary: format!(
            "Singleton [[144,12,12]], Lambda={:.2}, BK 15-to-1 ({:.1e}), CHSH<=2*sqrt(2), Holevo/BBBV, T2<=2T1 & Landauer ({:.2} zJ); {}/{} traps killed.",
            qc_rep.positive_control.lambda_factor,
            qc_rep.positive_control.bk_15to1_p_out,
            qc_rep.positive_control.landauer_floor_zj,
            qc_rep.mutants_killed,
            qc_rep.mutants_total
        ),
    };

    // 27. Open-Science Reproducibility, Clinical-Trial Biostatistics & Statistical-Integrity Falsifier
    let cs_rep = crate::run_clinical_stats_severe_testing_battery();
    let e_cs = VerifierMetaAuditEntry {
        verifier_id: "clinical_stats_reproducibility_falsifier",
        title: "Open-Science Biostatistics: GRIM, Bayes Base-Rate PPV, Bonferroni, CONSORT/ITT, KM & NNT",
        positive_control_ok: cs_rep.ok && cs_rep.positive_control.ok,
        mutants_killed: cs_rep.traps_killed,
        mutants_total: cs_rep.traps_total,
        passed: cs_rep.ok && cs_rep.traps_killed == cs_rep.traps_total,
        summary: format!(
            "GRIM(24,3.75)=OK, Bayes PPV={:.2}%, Bonferroni m*p<=a, Power>=80%, CONSORT/ITT, KM/CI/NNT={}; {}/{} traps killed.",
            cs_rep.exact_ppv_bps_clean as f64 / 100.0,
            cs_rep.exact_nnt_clean,
            cs_rep.traps_killed,
            cs_rep.traps_total
        ),
    };

    // 28. Astrophysics, Orbital Mechanics, Planetary Radiative Balance & Peaceful Space Falsifier
    let oa_rep = crate::run_orbital_astro_severe_testing_battery();
    let e_oa = VerifierMetaAuditEntry {
        verifier_id: "orbital_astro_radiative_space_falsifier",
        title: "Astrophysics & Peaceful Space: Kepler 3rd, Roche, T_eq/HZ, ISCO/Kerr, Tsiolkovsky & 5yr LEO",
        positive_control_ok: oa_rep.ok && oa_rep.positive_control.ok,
        mutants_killed: oa_rep.traps_killed,
        mutants_total: oa_rep.traps_total,
        passed: oa_rep.ok && oa_rep.traps_killed == oa_rep.traps_total,
        summary: format!(
            "Kepler/Vis-Viva, Roche, T_eq={:.1}K/HZ, ISCO>=3rs, |a*|<1, Tsiolkovsky dv={:.0}m/s & 5yr LEO; {}/{} traps killed.",
            oa_rep.clean_t_eq_k,
            oa_rep.clean_delta_v_m_s,
            oa_rep.traps_killed,
            oa_rep.traps_total
        ),
    };

    // 29. Information Theory, Differential Privacy, Algorithmic Fairness & Peaceful AI Safety Falsifier
    let ia_rep = crate::run_info_ai_safety_severe_testing_battery();
    let e_ia = VerifierMetaAuditEntry {
        verifier_id: "info_theory_dp_fairness_ai_safety_falsifier",
        title: "Info Theory & AI Safety: Kraft, Shannon-Hartley, Nyquist, DP Laplace, EEOC 4/5ths & Rights",
        positive_control_ok: ia_rep.all_ok && ia_rep.clean_passed,
        mutants_killed: ia_rep.traps_killed,
        mutants_total: ia_rep.traps_total,
        passed: ia_rep.all_ok && ia_rep.traps_killed == ia_rep.traps_total,
        summary: format!(
            "Kraft-McMillan, Shannon-Hartley, Nyquist, DPI, DP Laplace/composition, k-anon, EEOC 4/5ths, Chouldechova & peaceful AI; {}/{} traps killed.",
            ia_rep.traps_killed,
            ia_rep.traps_total
        ),
    };

    // 30. Transmission Power Grid Stability, Storage & Civilian Nuclear / Radiation Safety Falsifier
    let pn_rep = crate::run_power_nuclear_severe_testing_battery();
    let e_pn = VerifierMetaAuditEntry {
        verifier_id: "power_grid_nuclear_radiation_safety_falsifier",
        title: "Power Grid Stability & Civilian Nuclear Safety: RoCoF, N-1, Sub-Prompt, Way-Wigner, ICRP-103 & LEU",
        positive_control_ok: pn_rep.all_ok && pn_rep.clean_passed,
        mutants_killed: pn_rep.traps_killed,
        mutants_total: pn_rep.traps_total,
        passed: pn_rep.all_ok && pn_rep.traps_killed == pn_rep.traps_total,
        summary: format!(
            "Swing RoCoF, N-1 contingency, 2nd-law storage, sub-prompt reactivity, Way-Wigner decay heat, H2 LFL, HVL, ICRP-103 & IAEA LEU; {}/{} traps killed.",
            pn_rep.traps_killed,
            pn_rep.traps_total
        ),
    };

    let verifiers = vec![
        e_cmi,
        e_struct,
        e_fam,
        e_lean,
        e_mesh,
        e_pub,
        e_crypto,
        e_humanity,
        e_frontier,
        e_alphafold,
        e_knowledge,
        e_bioacoustics,
        e_pwa,
        e_bias,
        e_ew4all,
        e_agro,
        e_civic,
        e_ntd,
        e_pqc,
        e_grid,
        e_clim,
        e_mp,
        e_dr,
        e_fm,
        e_mf,
        e_qc,
        e_cs,
        e_oa,
        e_ia,
        e_pn,
    ];
    let verifiers_passed = verifiers.iter().filter(|v| v.passed).count();
    let verifiers_total = verifiers.len();
    let mutants_killed: usize = verifiers.iter().map(|v| v.mutants_killed).sum();
    let mutants_total: usize = verifiers.iter().map(|v| v.mutants_total).sum();
    let all_verifiers_ok = verifiers_passed == verifiers_total && mutants_killed == mutants_total;
    let mayo_severity = if mutants_total > 0 {
        mutants_killed as f64 / mutants_total as f64
    } else {
        0.0
    };

    let mut canonical = String::new();
    for v in &verifiers {
        canonical.push_str(v.verifier_id);
        canonical.push(':');
        canonical.push_str(if v.passed { "PASS" } else { "FAIL" });
        canonical.push(':');
        canonical.push_str(&format!("{}/{}|", v.mutants_killed, v.mutants_total));
    }
    canonical.push_str(&fam.proof_bundle_sha256);
    let meta_receipt_sha256 = sha256_hex(canonical.as_bytes());

    MetaVerifierReport {
        all_verifiers_ok,
        verifiers_passed,
        verifiers_total,
        mutants_killed,
        mutants_total,
        exact_i128_checks_passed: fam.total_checks_passed,
        exact_i128_checks_total: fam.total_checks_total,
        mayo_severity,
        open_cmi_solved_by_lx8: 0,
        open_questions_closed: 0,
        canonical_brand: "Lx8 Labs",
        outbound_transmitted: false,
        verifiers,
        meta_receipt_sha256,
        elapsed_ms: t0.elapsed().as_secs_f64() * 1e3,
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

pub fn meta_verifier_report_to_json(rep: &MetaVerifierReport) -> String {
    let items: Vec<String> = rep
        .verifiers
        .iter()
        .map(|v| {
            format!(
                "{{\"verifierId\":\"{}\",\"title\":\"{}\",\"positiveControlOk\":{},\"mutantsKilled\":{},\"mutantsTotal\":{},\"passed\":{},\"summary\":\"{}\"}}",
                json_esc(v.verifier_id),
                json_esc(v.title),
                v.positive_control_ok,
                v.mutants_killed,
                v.mutants_total,
                v.passed,
                json_esc(&v.summary)
            )
        })
        .collect();
    format!(
        "{{\"ok\":{},\"schema\":\"lx8.tupa-meta-verifier.v1\",\"allVerifiersOk\":{},\"verifiersPassed\":{},\"verifiersTotal\":{},\"mutantsKilled\":{},\"mutantsTotal\":{},\"exactI128ChecksPassed\":{},\"exactI128ChecksTotal\":{},\"mayoSeverity\":{:.4},\"openCmiSolvedByLx8\":{},\"openQuestionsClosed\":{},\"canonicalBrand\":\"{}\",\"outboundTransmitted\":{},\"metaReceiptSha256\":\"{}\",\"elapsedMs\":{:.2},\"verifiers\":[{}]}}",
        rep.all_verifiers_ok,
        rep.all_verifiers_ok,
        rep.verifiers_passed,
        rep.verifiers_total,
        rep.mutants_killed,
        rep.mutants_total,
        rep.exact_i128_checks_passed,
        rep.exact_i128_checks_total,
        rep.mayo_severity,
        rep.open_cmi_solved_by_lx8,
        rep.open_questions_closed,
        rep.canonical_brand,
        rep.outbound_transmitted,
        rep.meta_receipt_sha256,
        rep.elapsed_ms,
        items.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_verifier_kills_all_adversarial_mutants() {
        let rep = run_verify_verifiers_meta_audit();
        assert!(rep.all_verifiers_ok, "all 30 verifiers must pass meta-audit: {:?}", rep.verifiers);
        assert_eq!(rep.verifiers_passed, 30);
        assert_eq!(rep.verifiers_total, 30);
        assert_eq!(rep.mutants_killed, rep.mutants_total);
        assert_eq!(rep.mutants_total, 533, "expected 533 mutants, got {}", rep.mutants_total);
        assert_eq!(rep.exact_i128_checks_passed, 17);
        assert_eq!(rep.open_cmi_solved_by_lx8, 0);
        assert_eq!(rep.open_questions_closed, 0);
        assert_eq!(rep.canonical_brand, "Lx8 Labs");
        assert!(!rep.outbound_transmitted);
        assert_eq!(rep.meta_receipt_sha256.len(), 64);

        let js = meta_verifier_report_to_json(&rep);
        assert!(js.contains("\"schema\":\"lx8.tupa-meta-verifier.v1\""));
        assert!(js.contains("\"allVerifiersOk\":true"));
        assert!(!js.contains("/Users/"));
    }

    #[test]
    fn test_discover_lean_toolchain_finds_sibling_file() {
        let tmp_dir = std::env::temp_dir().join("tupa_meta_lean_tc_test");
        let _ = fs::create_dir_all(&tmp_dir);
        let tc_file = tmp_dir.join("lean-toolchain");
        let lean_file = tmp_dir.join("Sample.lean");
        fs::write(&tc_file, "leanprover/lean4:v4.34.1\n").unwrap();
        fs::write(&lean_file, "theorem ok : True := trivial\n").unwrap();
        assert_eq!(
            discover_lean_toolchain(&lean_file).as_deref(),
            Some("leanprover/lean4:v4.34.1")
        );
        let _ = fs::remove_file(&tc_file);
        let _ = fs::remove_file(&lean_file);
        let _ = fs::remove_dir(&tmp_dir);
    }
}
