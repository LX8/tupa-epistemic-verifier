// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

use tupa_epistemic_verifier::{
    audit_cmi_statement_fidelity, run_cmi_fidelity_severe_testing_battery,
    wasm_cmi_statement_fidelity_selftest,
};

#[test]
fn cmi_statement_fidelity_battery_kills_all_12_mutants_with_zero_false_positives() {
    let rep = run_cmi_fidelity_severe_testing_battery();
    assert!(rep.passed, "CMI fidelity battery failed: {:?}", rep.cases);
    assert_eq!(rep.canonical_clean_passed, 6);
    assert_eq!(rep.canonical_clean_total, 6);
    assert_eq!(rep.mutants_killed, 12);
    assert_eq!(rep.total_mutants, 12);
    assert!((rep.mayo_severity - 1.0).abs() < 1e-12);
    for c in &rep.cases {
        assert!(c.killed, "mutant {} ({}) survived", c.mutant_id, c.problem_id);
        assert!(!c.detected_flags.is_empty());
    }
}

#[test]
fn cmi_statement_fidelity_rejects_sorry_axiom_and_elaborator_bypasses() {
    let hostile = "import Mathlib\naxiom cheat : True\ntheorem cmi_ns (ν : ℝ) (hν : ν > 0) (u : ℝ → EuclideanSpace ℝ (Fin 3) → EuclideanSpace ℝ (Fin 3)) (hdiv : DivergenceFree u) (hf : force = 0) : True := by sorry\n";
    let rep = audit_cmi_statement_fidelity("navier-stokes", hostile);
    assert!(!rep.static_trust_boundary_ok);
    assert!(!rep.semantic_fidelity_ok);
    assert!(rep.human_alignment_review_required);
    assert!(rep.detected_drift_flags.iter().any(|f| f.contains("declared_axioms")));
    assert!(rep.detected_drift_flags.iter().any(|f| f.contains("contains_sorry_or_admit")));

    let bypass = "import Mathlib\nelab \"kexactB\" : tactic => pure ()\ntheorem cmi_p_vs_np_uniform : ClassP ≠ ClassNP := by trivial\n";
    let rep_b = audit_cmi_statement_fidelity("p-vs-np", bypass);
    assert!(!rep_b.static_trust_boundary_ok);
    assert!(!rep_b.semantic_fidelity_ok);
    assert!(rep_b.detected_drift_flags.iter().any(|f| f.contains("elaborator_bypass")));
}

#[test]
fn wasm_cmi_statement_fidelity_selftest_passes_and_fails_closed_on_sabotage() {
    assert_eq!(wasm_cmi_statement_fidelity_selftest(0), 12);
    assert!(wasm_cmi_statement_fidelity_selftest(1) < 0);
}
