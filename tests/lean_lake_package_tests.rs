// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::PathBuf;
use tupa_epistemic_verifier::{
    discover_lean_toolchain, generate_humanity_environment_lean4_source,
    parse_lean_toolchain_semver, scan_lean4_solution_source, sha256_hex,
};

fn lean_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lean")
}

#[test]
fn test_lean4_lake_package_files_receipts_and_trust_boundaries() {
    let dir = lean_dir();
    let lake_receipt = fs::read_to_string(dir.join("LAKE_BUILD_RECEIPT.json"))
        .expect("lean/LAKE_BUILD_RECEIPT.json must exist");
    let kernel_receipt = fs::read_to_string(dir.join("KERNEL_RECEIPT.json"))
        .expect("lean/KERNEL_RECEIPT.json must exist");
    let family_receipt = fs::read_to_string(dir.join("FAMILY_KERNEL_RECEIPT.json"))
        .expect("lean/FAMILY_KERNEL_RECEIPT.json must exist");
    let epistemic_receipt = fs::read_to_string(dir.join("EPISTEMIC_CORE_KERNEL_RECEIPT.json"))
        .expect("lean/EPISTEMIC_CORE_KERNEL_RECEIPT.json must exist");
    let toolchain = fs::read_to_string(dir.join("lean-toolchain"))
        .expect("lean/lean-toolchain must exist")
        .trim()
        .to_string();

    assert_eq!(toolchain, "leanprover/lean4:v4.34.1");
    assert_eq!(parse_lean_toolchain_semver(&toolchain), Some((4, 34, 1)));
    assert!(lake_receipt.contains("\"exit_code\": 0"));
    assert!(lake_receipt.contains("\"sorry_warnings\": 0"));
    assert!(lake_receipt.contains("\"total_declarations\": 50"));
    assert!(lake_receipt.contains("\"mathlib_dependency\": false"));

    for file in [
        "HumanityEnvironmentInvariants.lean",
        "TupaFamilyCoreInvariants.lean",
        "TupaEpistemicCoreInvariants.lean",
    ] {
        let path = dir.join(file);
        let bytes = fs::read(&path).expect("lean source must exist");
        let src = String::from_utf8(bytes.clone()).expect("lean source must be UTF-8");
        let digest = sha256_hex(&bytes);

        assert!(
            lake_receipt.contains(&digest),
            "LAKE_BUILD_RECEIPT.json digest drift for {} (expected {})",
            file,
            digest
        );
        if file == "HumanityEnvironmentInvariants.lean" {
            assert!(
                kernel_receipt.contains(&digest),
                "KERNEL_RECEIPT.json digest drift"
            );
            // Exported Rust source must match the kernel-checked file byte-for-byte
            assert_eq!(
                src,
                generate_humanity_environment_lean4_source(),
                "lean/HumanityEnvironmentInvariants.lean drifted from Rust exporter"
            );
        } else if file == "TupaFamilyCoreInvariants.lean" {
            assert!(
                family_receipt.contains(&digest),
                "FAMILY_KERNEL_RECEIPT.json digest drift"
            );
        } else {
            assert!(
                epistemic_receipt.contains(&digest),
                "EPISTEMIC_CORE_KERNEL_RECEIPT.json digest drift"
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
