// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::process::Command;
use tupa_epistemic_verifier::build_ideal_alpha_helix_backbone;

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_tupa-epistemic-verifier")
}

fn format_complex_cif(id: &str, lig_offset_radial: f64) -> String {
    let prot = build_ideal_alpha_helix_backbone(24, 94.0);
    let ax = [
        prot[23].ca[0] - prot[0].ca[0],
        prot[23].ca[1] - prot[0].ca[1],
        prot[23].ca[2] - prot[0].ca[2],
    ];
    let ax_n = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
    let u = [ax[0] / ax_n, ax[1] / ax_n, ax[2] / ax_n];
    let mid = prot[12].ca;
    let rel = [mid[0] - prot[0].ca[0], mid[1] - prot[0].ca[1], mid[2] - prot[0].ca[2]];
    let proj = rel[0] * u[0] + rel[1] * u[1] + rel[2] * u[2];
    let rad = [
        mid[0] - (prot[0].ca[0] + proj * u[0]),
        mid[1] - (prot[0].ca[1] + proj * u[1]),
        mid[2] - (prot[0].ca[2] + proj * u[2]),
    ];
    let rn = (rad[0] * rad[0] + rad[1] * rad[1] + rad[2] * rad[2]).sqrt();
    let r_hat = [rad[0] / rn, rad[1] / rn, rad[2] / rn];

    let mut s = format!(
        "data_{id}\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.type_symbol\n_atom_site.pdbx_PDB_model_num\n"
    );
    for r in &prot {
        if let Some(n) = r.n {
            s.push_str(&format!(
                "ATOM N . ALA A {} {:.3} {:.3} {:.3} {:.2} {} A N 1\n",
                r.seq_id, n[0], n[1], n[2], r.plddt, r.seq_id
            ));
        }
        s.push_str(&format!(
            "ATOM CA . ALA A {} {:.3} {:.3} {:.3} {:.2} {} A C 1\n",
            r.seq_id, r.ca[0], r.ca[1], r.ca[2], r.plddt, r.seq_id
        ));
        if let Some(c) = r.c {
            s.push_str(&format!(
                "ATOM C . ALA A {} {:.3} {:.3} {:.3} {:.2} {} A C 1\n",
                r.seq_id, c[0], c[1], c[2], r.plddt, r.seq_id
            ));
        }
    }
    let c0 = [
        mid[0] + lig_offset_radial * r_hat[0],
        mid[1] + lig_offset_radial * r_hat[1],
        mid[2] + lig_offset_radial * r_hat[2],
    ];
    let c1 = [c0[0] + 1.40 * u[0], c0[1] + 1.40 * u[1], c0[2] + 1.40 * u[2]];
    s.push_str(&format!(
        "HETATM C1 . LIG A . {:.3} {:.3} {:.3} 20.0 99 A C 1\n",
        c0[0], c0[1], c0[2]
    ));
    s.push_str(&format!(
        "HETATM O1 . LIG A . {:.3} {:.3} {:.3} 20.0 99 A O 1\n#\n",
        c1[0], c1[1], c1[2]
    ));
    s
}

#[test]
fn test_cli_help_selftest_and_benchmarks() {
    let help = Command::new(bin_path()).arg("--help").output().expect("help");
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains(env!("CARGO_PKG_VERSION")));
    assert!(help_out.contains("audit-complex"));
    assert!(help_out.contains("audit-shard"));
    assert!(help_out.contains("bench-spatial"));
    assert!(help_out.contains("bench-parallel"));

    let st = Command::new(bin_path()).arg("structural-selftest").output().expect("selftest");
    assert!(st.status.success(), "stderr: {}", String::from_utf8_lossy(&st.stderr));
    let st_out = String::from_utf8_lossy(&st.stdout);
    assert!(st_out.contains("25/25 mutants killed (S_Mayo = 1.0000)"), "got: {}", st_out);

    let bs = Command::new(bin_path())
        .args(["bench-spatial", "--residues", "128"])
        .output()
        .expect("bench-spatial");
    assert!(bs.status.success());
    assert!(String::from_utf8_lossy(&bs.stdout).contains("|diff|=0.00e0"));

    let bp = Command::new(bin_path())
        .args(["bench-parallel", "--entries", "8", "--residues", "128", "--threads", "2"])
        .output()
        .expect("bench-parallel");
    assert!(bp.status.success());
    assert!(String::from_utf8_lossy(&bp.stdout).contains("parity_ok=true · max |Delta lDDT-Ca|=0.00e0"));
}

#[test]
fn test_cli_audit_complex_and_audit_shard_fail_closed() {
    let dir = std::env::temp_dir().join(format!("tupa_cli_test_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");
    let ref_path = dir.join("ref.cif");
    let ok_path = dir.join("ok.cif");
    let bad_path = dir.join("clash.cif");
    let shard_ok_path = dir.join("shard_ok.cif");
    let shard_bad_path = dir.join("shard_bad.cif");

    let ref_cif = format_complex_cif("TEST_OK", 4.3);
    let clash_cif = format_complex_cif("TEST_OK", 1.1);
    fs::write(&ref_path, &ref_cif).expect("write ref");
    fs::write(&ok_path, &ref_cif).expect("write ok");
    fs::write(&bad_path, &clash_cif).expect("write clash");

    let ok_cmd = Command::new(bin_path())
        .args(["audit-complex", ok_path.to_str().unwrap(), "--ref", ref_path.to_str().unwrap(), "--ligand", "LIG", "--chain", "A"])
        .output()
        .expect("audit-complex ok");
    assert!(ok_cmd.status.success(), "out={} err={}", String::from_utf8_lossy(&ok_cmd.stdout), String::from_utf8_lossy(&ok_cmd.stderr));
    let ok_out = String::from_utf8_lossy(&ok_cmd.stdout);
    assert!(ok_out.contains("CASP16 lDDT-PLI : 1.0000"));
    assert!(ok_out.contains("pb_valid=true"));

    let bad_cmd = Command::new(bin_path())
        .args(["audit-complex", bad_path.to_str().unwrap(), "--ref", ref_path.to_str().unwrap(), "--ligand", "LIG", "--chain", "A"])
        .output()
        .expect("audit-complex clash");
    assert_eq!(bad_cmd.status.code(), Some(2), "clashing complex must fail closed with exit code 2");

    let shard_ok = format!("{}{}", format_complex_cif("SHARD_A", 4.3), format_complex_cif("SHARD_B", 4.3));
    let shard_bad = format!("{}data_BROKEN\nloop_\n_atom_site.group_PDB\nATOM BAD\n#\n", shard_ok);
    fs::write(&shard_ok_path, &shard_ok).expect("write shard_ok");
    fs::write(&shard_bad_path, &shard_bad).expect("write shard_bad");

    let s_ok = Command::new(bin_path())
        .args(["audit-shard", shard_ok_path.to_str().unwrap(), "--ref", shard_ok_path.to_str().unwrap(), "--chain", "A", "--threads", "2"])
        .output()
        .expect("audit-shard ok");
    assert!(s_ok.status.success());
    assert!(String::from_utf8_lossy(&s_ok.stdout).contains("2 verified · 0 quarantined"));

    let s_bad = Command::new(bin_path())
        .args(["audit-shard", shard_bad_path.to_str().unwrap(), "--ref", shard_ok_path.to_str().unwrap(), "--chain", "A", "--threads", "2"])
        .output()
        .expect("audit-shard bad");
    assert_eq!(s_bad.status.code(), Some(2), "corrupt shard entry must fail closed with exit code 2");

    let _ = fs::remove_dir_all(&dir);
}
