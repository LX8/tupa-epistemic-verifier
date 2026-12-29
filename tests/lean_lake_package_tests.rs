// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;
use std::path::PathBuf;
use tupa_epistemic_verifier::{
    audit_lean4_statement_surface, discover_lean_toolchain,
    generate_humanity_environment_lean4_source, parse_lean_toolchain_semver,
    scan_lean4_solution_source, sha256_hex,
};

fn lean_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lean")
}

#[test]
fn test_lean4_lake_package_files_receipts_and_trust_boundaries() {
    let dir = lean_dir();
    let lake_receipt = fs::read_to_string(dir.join("LAKE_BUILD_RECEIPT.json"))
        .expect("lean/LAKE_BUILD_RECEIPT.json must exist");
    let toolchain = fs::read_to_string(dir.join("lean-toolchain"))
        .expect("lean/lean-toolchain must exist")
        .trim()
        .to_string();

    assert_eq!(toolchain, "leanprover/lean4:v4.34.1");
    assert_eq!(parse_lean_toolchain_semver(&toolchain), Some((4, 34, 1)));
    assert!(lake_receipt.contains("\"exit_code\": 0"));
    assert!(lake_receipt.contains("\"sorry_warnings\": 0"));
    assert!(lake_receipt.contains("\"total_modules\": 9"));
    assert!(lake_receipt.contains("\"total_declarations\": 300"));
    assert!(lake_receipt.contains("\"mathlib_dependency\": false"));

    let modules = [
        ("HumanityEnvironmentInvariants.lean", "KERNEL_RECEIPT.json"),
        ("TupaFamilyCoreInvariants.lean", "FAMILY_KERNEL_RECEIPT.json"),
        (
            "TupaEpistemicCoreInvariants.lean",
            "EPISTEMIC_CORE_KERNEL_RECEIPT.json",
        ),
        (
            "MillenniumFrontierSublemmas.lean",
            "MILLENNIUM_FRONTIER_KERNEL_RECEIPT.json",
        ),
        (
            "OpenQuestionsPhysicsAndNature.lean",
            "OPENQ_PHYSICS_NATURE_KERNEL_RECEIPT.json",
        ),
        (
            "OnlineLearningStatisticalBounds.lean",
            "ONLINE_LEARNING_KERNEL_RECEIPT.json",
        ),
        (
            "SovereignSystemsContainment.lean",
            "SOVEREIGN_SYSTEMS_KERNEL_RECEIPT.json",
        ),
        (
            "AlphaFoldCofoldingInvariants.lean",
            "ALPHAFOLD_COFOLDING_KERNEL_RECEIPT.json",
        ),
        (
            "UniversalKnowledgeAndHumanity.lean",
            "UNIVERSAL_KNOWLEDGE_KERNEL_RECEIPT.json",
        ),
    ];

    for (file, receipt_file) in modules {
        let path = dir.join(file);
        let bytes = fs::read(&path).expect("lean source must exist");
        let src = String::from_utf8(bytes.clone()).expect("lean source must be UTF-8");
        let digest = sha256_hex(&bytes);
        let module_receipt =
            fs::read_to_string(dir.join(receipt_file)).expect("module kernel receipt must exist");

        assert!(
            lake_receipt.contains(&digest),
            "LAKE_BUILD_RECEIPT.json digest drift for {} (expected {})",
            file,
            digest
        );
        assert!(
            module_receipt.contains(&digest),
            "{} digest drift for {} (expected {})",
            receipt_file,
            file,
            digest
        );
        assert!(
            module_receipt.contains("\"sorry_warnings\": 0"),
            "{} must record 0 sorry_warnings",
            receipt_file
        );
        assert!(
            module_receipt.contains("\"custom_axioms\": []"),
            "{} must record empty custom_axioms",
            receipt_file
        );

        if file == "HumanityEnvironmentInvariants.lean" {
            // Exported Rust source must match the kernel-checked file byte-for-byte
            assert_eq!(
                src,
                generate_humanity_environment_lean4_source(),
                "lean/HumanityEnvironmentInvariants.lean drifted from Rust exporter"
            );
        }

        let detected = discover_lean_toolchain(&path);
        assert_eq!(detected.as_deref(), Some("leanprover/lean4:v4.34.1"));

        let scan = scan_lean4_solution_source(&src);
        assert!(
            scan.unsound_or_placeholder_tokens.is_empty(),
            "{} had unsound tokens: {:?}",
            file,
            scan.unsound_or_placeholder_tokens
        );
        assert!(
            scan.elaborator_bypass_sites.is_empty(),
            "{} had elaborator bypasses: {:?}",
            file,
            scan.elaborator_bypass_sites
        );
    }

    // Attribution & catalog documentation must exist alongside the Lean modules
    for doc in [
        "OPEN_QUESTIONS_AND_SOLUTIONS_CATALOG.md",
        "RESEARCH_ATTRIBUTIONS.md",
        "research_attributions.bib",
        "UPSTREAM_ECOSYSTEM_CONTRIBUTION_GUIDE.md",
    ] {
        assert!(
            dir.join(doc).is_file(),
            "missing lean attribution/catalog doc: {}",
            doc
        );
    }
}

#[test]
fn test_lean4_lake_package_negative_control_rejects_sorry_and_axiom() {
    let dir = lean_dir();
    let src = fs::read_to_string(dir.join("TupaFamilyCoreInvariants.lean"))
        .expect("TupaFamilyCoreInvariants.lean must exist");
    let mutant = format!("{}\ntheorem bad_mutant : False := by sorry\n", src);
    let scan = scan_lean4_solution_source(&mutant);
    assert!(
        scan.unsound_or_placeholder_tokens
            .iter()
            .any(|t| t == "sorry"),
        "negative control mutant with `sorry` must be killed"
    );
}

#[test]
fn test_upstream_contribution_packs_and_adversarial_suite() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("upstream-contributions");

    // 1. All 3 clean upstream Lean 4.34.1 PR candidate modules must pass static trust scan
    //    and auto-discover lean-toolchain 4.34.1.
    for rel in [
        "leanprover-lean4/CleanControl.lean",
        "physlib/Lx8PhysicsContributions.lean",
        "mathlib4/SafeTestingOnlineBounds.lean",
    ] {
        let p = root.join(rel);
        let src = fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {}", rel, e));
        let tc = discover_lean_toolchain(&p);
        assert_eq!(
            tc.as_deref(),
            Some("leanprover/lean4:v4.34.1"),
            "toolchain auto-discovery failed for {}",
            rel
        );
        let scan = scan_lean4_solution_source(&src);
        assert!(
            scan.unsound_or_placeholder_tokens.is_empty(),
            "{} had unsound tokens: {:?}",
            rel,
            scan.unsound_or_placeholder_tokens
        );
        assert!(
            scan.elaborator_bypass_sites.is_empty(),
            "{} had elaborator bypasses: {:?}",
            rel,
            scan.elaborator_bypass_sites
        );
    }

    // 2. All 9 trust-boundary adversarial fixtures (M01-M09) must be caught fail-closed.
    for fixture in [
        "M01_sorry_escape.lean",
        "M02_admit_escape.lean",
        "M03_custom_axiom.lean",
        "M04_native_decide_compiler_trust.lean",
        "M05_extern_ffi_escape.lean",
        "M06_unsafe_bypass.lean",
        "M07_elaborator_mvar_assign.lean",
        "M08_nested_comment_evasion.lean",
        "M09_skip_kernel_tc.lean",
    ] {
        let p = root
            .join("leanprover-lean4/adversarial-fixtures")
            .join(fixture);
        let src = fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {}", fixture, e));
        let scan = scan_lean4_solution_source(&src);
        assert!(
            !scan.unsound_or_placeholder_tokens.is_empty()
                || !scan.elaborator_bypass_sites.is_empty(),
            "adversarial fixture {} escaped static trust-boundary scanner!",
            fixture
        );
    }

    // 3. M10 vacuous-hypothesis statement drift must alter statement SHA-256 vs CleanControl.
    let clean_surf = audit_lean4_statement_surface(
        &fs::read_to_string(root.join("leanprover-lean4/CleanControl.lean")).unwrap(),
    );
    let m10_surf = audit_lean4_statement_surface(
        &fs::read_to_string(
            root.join("leanprover-lean4/adversarial-fixtures/M10_statement_drift_vacuous_hyp.lean"),
        )
        .unwrap(),
    );
    assert_ne!(
        clean_surf.statement_sha256, m10_surf.statement_sha256,
        "M10 statement drift must produce a distinct SHA-256"
    );
    assert!(
        m10_surf
            .theorems
            .iter()
            .any(|t| t == "clean_bft_quorum_control"),
        "M10 must surface rewritten theorem name for alignment review"
    );

    // 4. Proposals, multi-ITP spec, and clearly marked draft cross-prover templates must exist.
    for doc in [
        "README.md",
        "leanprover-lean4/RFC_LAKE_CHECK_ADVERSARIAL_AND_RECEIPT_JSON.md",
        "leanprover-lean4/run_adversarial_suite.sh",
        "physlib/PROPOSAL_PHYSLIB_QEC_AND_EXACT_PHYSICS.md",
        "mathlib4/PROPOSAL_MATHLIB4_ONLINE_LEARNING_SAFE_TESTING.md",
        "cross-prover/MULTI_ITP_VERIFICATION_SPEC.md",
        "cross-prover/Lx8SafeTestingAndQuantumCore.v",
        "cross-prover/Lx8_Safe_Testing_Core.thy",
        "cross-prover/Lx8ConstructiveCore.agda",
    ] {
        assert!(
            root.join(doc).is_file(),
            "missing upstream contribution artifact: {}",
            doc
        );
    }
}
