// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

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
    assert!(help_out.contains("audit-interface"));
    assert!(help_out.contains("audit-nucleic"));
    assert!(help_out.contains("inspect-mmcif"));
    assert!(help_out.contains("audit-assembly"));
    assert!(help_out.contains("audit-ensemble"));
    assert!(help_out.contains("audit-chemistry"));
    assert!(help_out.contains("audit-hbond"));
    assert!(help_out.contains("audit-interactions"));
    assert!(help_out.contains("audit-quality"));
    assert!(help_out.contains("audit-dynamics"));
    assert!(help_out.contains("audit-pocket"));
    assert!(help_out.contains("audit-ppi"));
    assert!(help_out.contains("audit-electrostatics"));
    assert!(help_out.contains("audit-stability"));
    assert!(help_out.contains("audit-membrane"));
    assert!(help_out.contains("audit-allostery"));
    assert!(help_out.contains("ro-crate"));
    assert!(help_out.contains("audit-shard"));
    assert!(help_out.contains("bench-spatial"));
    assert!(help_out.contains("bench-parallel"));

    let st = Command::new(bin_path()).arg("structural-selftest").output().expect("selftest");
    assert!(st.status.success(), "stderr: {}", String::from_utf8_lossy(&st.stderr));
    let st_out = String::from_utf8_lossy(&st.stdout);
    assert!(st_out.contains("115/115 mutants killed (S_Mayo = 1.0000)"), "got: {}", st_out);

    let st_json = Command::new(bin_path()).args(["structural-selftest", "--json"]).output().expect("selftest json");
    assert!(st_json.status.success());
    let sj = String::from_utf8_lossy(&st_json.stdout);
    assert!(sj.contains("\"schema\":\"tupa.audit-receipt.v1\"") && sj.contains("\"mutants_killed\":115"), "got: {}", sj);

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

#[test]
fn test_cli_audit_complex_auto_ring_warp_and_symmetry_bisyrmsd() {
    let dir = std::env::temp_dir().join(format!("tupa_cli_ring_test_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");

    let build_benzene_complex = |id: &str, phase_shift: usize, buckle0: f64, reverse_rows: bool| -> String {
        let prot = build_ideal_alpha_helix_backbone(36, 94.0);
        let ax = [
            prot[35].ca[0] - prot[0].ca[0],
            prot[35].ca[1] - prot[0].ca[1],
            prot[35].ca[2] - prot[0].ca[2],
        ];
        let ax_n = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
        let u = [ax[0] / ax_n, ax[1] / ax_n, ax[2] / ax_n];
        let mid = prot[18].ca;
        let rel = [mid[0] - prot[0].ca[0], mid[1] - prot[0].ca[1], mid[2] - prot[0].ca[2]];
        let proj = rel[0] * u[0] + rel[1] * u[1] + rel[2] * u[2];
        let rad = [
            mid[0] - (prot[0].ca[0] + proj * u[0]),
            mid[1] - (prot[0].ca[1] + proj * u[1]),
            mid[2] - (prot[0].ca[2] + proj * u[2]),
        ];
        let rn = (rad[0] * rad[0] + rad[1] * rad[1] + rad[2] * rad[2]).sqrt();
        let r_hat = [rad[0] / rn, rad[1] / rn, rad[2] / rn];
        let t_hat = [
            u[1] * r_hat[2] - u[2] * r_hat[1],
            u[2] * r_hat[0] - u[0] * r_hat[2],
            u[0] * r_hat[1] - u[1] * r_hat[0],
        ];
        let center = [
            mid[0] + 4.3 * r_hat[0],
            mid[1] + 4.3 * r_hat[1],
            mid[2] + 4.3 * r_hat[2],
        ];

        let mut s = format!(
            "data_{id}\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.type_symbol\n_atom_site.pdbx_PDB_model_num\n"
        );
        for r in &prot {
            if let Some(n) = r.n {
                s.push_str(&format!("ATOM N . ALA A {} {:.3} {:.3} {:.3} {:.2} {} A N 1\n", r.seq_id, n[0], n[1], n[2], r.plddt, r.seq_id));
            }
            s.push_str(&format!("ATOM CA . ALA A {} {:.3} {:.3} {:.3} {:.2} {} A C 1\n", r.seq_id, r.ca[0], r.ca[1], r.ca[2], r.plddt, r.seq_id));
            if let Some(c) = r.c {
                s.push_str(&format!("ATOM C . ALA A {} {:.3} {:.3} {:.3} {:.2} {} A C 1\n", r.seq_id, c[0], c[1], c[2], r.plddt, r.seq_id));
            }
        }
        let mut rows = Vec::new();
        for k in 0..6 {
            let slot = (k + phase_shift) % 6;
            let (sa, ca) = ((slot as f64) * core::f64::consts::FRAC_PI_3).sin_cos();
            let b = if k == 0 { buckle0 } else { 0.0 };
            let p = [
                center[0] + 1.40 * (ca * u[0] + sa * t_hat[0]) + b * r_hat[0],
                center[1] + 1.40 * (ca * u[1] + sa * t_hat[1]) + b * r_hat[1],
                center[2] + 1.40 * (ca * u[2] + sa * t_hat[2]) + b * r_hat[2],
            ];
            rows.push(format!("HETATM C{} . BNZ A . {:.3} {:.3} {:.3} 20.0 99 A C 1\n", k + 1, p[0], p[1], p[2]));
        }
        if reverse_rows {
            rows.reverse();
        }
        for row in rows {
            s.push_str(&row);
        }
        s.push_str("#\n");
        s
    };

    let ref_p = dir.join("bnz_ref.cif");
    let sym_p = dir.join("bnz_rot180_shuffled.cif");
    let warp_p = dir.join("bnz_warped.cif");
    fs::write(&ref_p, build_benzene_complex("BNZ_REF", 0, 0.0, false)).expect("write ref");
    fs::write(&sym_p, build_benzene_complex("BNZ_SYM", 3, 0.0, true)).expect("write sym");
    fs::write(&warp_p, build_benzene_complex("BNZ_WARP", 0, 0.65, false)).expect("write warp");

    // 1. Positive symmetry + shuffled-row control: 180-deg rotated & reversed benzene passes exit 0 with BiSyRMSD=0.000 A
    let sym_cmd = Command::new(bin_path())
        .args(["audit-complex", sym_p.to_str().unwrap(), "--ref", ref_p.to_str().unwrap(), "--ligand", "BNZ", "--chain", "A"])
        .output()
        .expect("audit-complex sym");
    let sym_out = String::from_utf8_lossy(&sym_cmd.stdout);
    assert!(sym_cmd.status.success(), "180-deg rotated benzene must pass via BiSyRMSD: out={} err={}", sym_out, String::from_utf8_lossy(&sym_cmd.stderr));
    assert!(sym_out.contains("CASP16 lDDT-PLI : 1.0000"), "got: {}", sym_out);
    assert!(sym_out.contains("BiSyRMSD=0.000 A"), "got: {}", sym_out);
    assert!(sym_out.contains("planar_rings=1"), "got: {}", sym_out);
    assert!(sym_out.contains("pb_valid=true"), "got: {}", sym_out);

    // 2. Negative control: warped aromatic ring in raw mmCIF (no manual bond/ring flags) MUST fail closed with exit 2
    let warp_cmd = Command::new(bin_path())
        .args(["audit-complex", warp_p.to_str().unwrap(), "--ref", ref_p.to_str().unwrap(), "--ligand", "BNZ", "--chain", "A"])
        .output()
        .expect("audit-complex warp");
    let warp_out = String::from_utf8_lossy(&warp_cmd.stdout);
    assert_eq!(warp_cmd.status.code(), Some(2), "warped benzene ring in raw mmCIF must fail closed exit 2: out={}", warp_out);
    assert!(warp_out.contains("planar_rings=1"), "got: {}", warp_out);
    assert!(warp_out.contains("ok=false"), "got: {}", warp_out);
    assert!(warp_out.contains("pb_valid=false"), "got: {}", warp_out);

    // 3. Single-structure audit-ligand MUST infer Cordero covalent bonds (0 false internal clashes) & catch warped rings
    let lig_ok = Command::new(bin_path())
        .args(["audit-ligand", ref_p.to_str().unwrap(), "--ligand", "BNZ", "--chain", "A"])
        .output()
        .expect("audit-ligand ok");
    let lig_ok_out = String::from_utf8_lossy(&lig_ok.stdout);
    assert!(lig_ok.status.success(), "valid aromatic ligand must pass audit-ligand: out={} err={}", lig_ok_out, String::from_utf8_lossy(&lig_ok.stderr));
    assert!(lig_ok_out.contains("bonds=6 (bad=0)"), "got: {}", lig_ok_out);
    assert!(lig_ok_out.contains("planar_rings=1"), "got: {}", lig_ok_out);
    assert!(lig_ok_out.contains("internal=0 · pb_valid=true"), "got: {}", lig_ok_out);

    let lig_warp = Command::new(bin_path())
        .args(["audit-ligand", warp_p.to_str().unwrap(), "--ligand", "BNZ", "--chain", "A"])
        .output()
        .expect("audit-ligand warp");
    let lig_warp_out = String::from_utf8_lossy(&lig_warp.stdout);
    assert_eq!(lig_warp.status.code(), Some(2), "warped aromatic ligand must fail closed in audit-ligand: out={}", lig_warp_out);
    assert!(lig_warp_out.contains("ok=false"), "got: {}", lig_warp_out);
    assert!(lig_warp_out.contains("pb_valid=false"), "got: {}", lig_warp_out);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_audit_interface_dockq_qs_and_json_receipts() {
    let dir = std::env::temp_dir().join(format!("tupa_cli_iface_test_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");

    let build_dimer = |id: &str, shift_b_r: f64, swap_chain_labels: bool| -> String {
        let base = build_ideal_alpha_helix_backbone(24, 94.0);
        let mut cent = [0.0f64; 3];
        for r in &base {
            cent[0] += r.ca[0];
            cent[1] += r.ca[1];
            cent[2] += r.ca[2];
        }
        let inv = 1.0 / (base.len() as f64);
        cent = [cent[0] * inv, cent[1] * inv, cent[2] * inv];
        let ax = [base[23].ca[0] - base[0].ca[0], base[23].ca[1] - base[0].ca[1], base[23].ca[2] - base[0].ca[2]];
        let ax_n = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
        let u = [ax[0] / ax_n, ax[1] / ax_n, ax[2] / ax_n];
        let seed = if u[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
        let rr = [u[1] * seed[2] - u[2] * seed[1], u[2] * seed[0] - u[0] * seed[2], u[0] * seed[1] - u[1] * seed[0]];
        let rn = (rr[0] * rr[0] + rr[1] * rr[1] + rr[2] * rr[2]).sqrt();
        let r_hat = [rr[0] / rn, rr[1] / rn, rr[2] / rn];
        let t_hat = [u[1] * r_hat[2] - u[2] * r_hat[1], u[2] * r_hat[0] - u[0] * r_hat[2], u[0] * r_hat[1] - u[1] * r_hat[0]];
        let sep = 10.0 + shift_b_r;
        let bx = |p: [f64; 3]| -> [f64; 3] {
            let d = [p[0] - cent[0], p[1] - cent[1], p[2] - cent[2]];
            let du = d[0] * u[0] + d[1] * u[1] + d[2] * u[2];
            let dr = d[0] * r_hat[0] + d[1] * r_hat[1] + d[2] * r_hat[2];
            let dt = d[0] * t_hat[0] + d[1] * t_hat[1] + d[2] * t_hat[2];
            [
                cent[0] + sep * r_hat[0] - du * u[0] - dr * r_hat[0] + dt * t_hat[0],
                cent[1] + sep * r_hat[1] - du * u[1] - dr * r_hat[1] + dt * t_hat[1],
                cent[2] + sep * r_hat[2] - du * u[2] - dr * r_hat[2] + dt * t_hat[2],
            ]
        };
        let (ch1, ch2) = if swap_chain_labels { ("B", "A") } else { ("A", "B") };
        let mut s = format!(
            "data_{id}\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.type_symbol\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n"
        );
        for r in &base {
            if let Some(n) = r.n {
                s.push_str(&format!("ATOM N . ALA {ch1} {} {:.3} {:.3} {:.3} N {ch1} 1\n", r.seq_id, n[0], n[1], n[2]));
            }
            s.push_str(&format!("ATOM CA . ALA {ch1} {} {:.3} {:.3} {:.3} C {ch1} 1\n", r.seq_id, r.ca[0], r.ca[1], r.ca[2]));
            let cb = [r.ca[0] + 1.20 * r_hat[0], r.ca[1] + 1.20 * r_hat[1], r.ca[2] + 1.20 * r_hat[2]];
            s.push_str(&format!("ATOM CB . ALA {ch1} {} {:.3} {:.3} {:.3} C {ch1} 1\n", r.seq_id, cb[0], cb[1], cb[2]));
            if let Some(c) = r.c {
                s.push_str(&format!("ATOM C . ALA {ch1} {} {:.3} {:.3} {:.3} C {ch1} 1\n", r.seq_id, c[0], c[1], c[2]));
            }
        }
        for r in &base {
            if let Some(n) = r.n.map(&bx) {
                s.push_str(&format!("ATOM N . ALA {ch2} {} {:.3} {:.3} {:.3} N {ch2} 1\n", r.seq_id, n[0], n[1], n[2]));
            }
            let ca = bx(r.ca);
            s.push_str(&format!("ATOM CA . ALA {ch2} {} {:.3} {:.3} {:.3} C {ch2} 1\n", r.seq_id, ca[0], ca[1], ca[2]));
            let cb = bx([r.ca[0] + 1.20 * r_hat[0], r.ca[1] + 1.20 * r_hat[1], r.ca[2] + 1.20 * r_hat[2]]);
            s.push_str(&format!("ATOM CB . ALA {ch2} {} {:.3} {:.3} {:.3} C {ch2} 1\n", r.seq_id, cb[0], cb[1], cb[2]));
            if let Some(c) = r.c.map(&bx) {
                s.push_str(&format!("ATOM C . ALA {ch2} {} {:.3} {:.3} {:.3} C {ch2} 1\n", r.seq_id, c[0], c[1], c[2]));
            }
        }
        s.push_str("#\n");
        s
    };

    let ref_p = dir.join("dimer_ref.cif");
    let swap_p = dir.join("dimer_swap.cif");
    let shift_p = dir.join("dimer_shift.cif");
    let clash_p = dir.join("dimer_clash.cif");
    fs::write(&ref_p, build_dimer("D_REF", 0.0, false)).expect("write ref");
    fs::write(&swap_p, build_dimer("D_SWAP", 0.0, true)).expect("write swap");
    fs::write(&shift_p, build_dimer("D_SHIFT", 10.0, false)).expect("write shift");
    fs::write(&clash_p, build_dimer("D_CLASH", -5.0, false)).expect("write clash");

    // 1. Positive control + JSON receipt verification
    let ok_json = Command::new(bin_path())
        .args(["audit-interface", swap_p.to_str().unwrap(), "--ref", ref_p.to_str().unwrap(), "--chains", "A,B", "--json"])
        .output()
        .expect("audit-interface swap json");
    let ok_out = String::from_utf8_lossy(&ok_json.stdout);
    assert!(ok_json.status.success(), "swapped homodimer must pass exit 0: out={} err={}", ok_out, String::from_utf8_lossy(&ok_json.stderr));
    assert!(ok_out.contains("\"schema\":\"tupa.audit-receipt.v1\""), "got: {}", ok_out);
    assert!(ok_out.contains("\"command\":\"audit-interface\""), "got: {}", ok_out);
    assert!(ok_out.contains("\"dockq\":1.0000"), "got: {}", ok_out);
    assert!(ok_out.contains("\"capri_quality\":\"High\""), "got: {}", ok_out);
    assert!(ok_out.contains("\"qs_score\":1.0000"), "got: {}", ok_out);
    assert!(ok_out.contains("\"passed\":true"), "got: {}", ok_out);

    // 2. Negative control: 10 A rigid interface shift MUST fail closed exit 2
    let shift_cmd = Command::new(bin_path())
        .args(["audit-interface", shift_p.to_str().unwrap(), "--ref", ref_p.to_str().unwrap()])
        .output()
        .expect("audit-interface shift");
    let shift_out = String::from_utf8_lossy(&shift_cmd.stdout);
    assert_eq!(shift_cmd.status.code(), Some(2), "10 A shifted dimer must fail closed exit 2: out={}", shift_out);
    assert!(shift_out.contains("(Incorrect)"), "got: {}", shift_out);

    // 3. Negative control: inter-chain steric interpenetration MUST fail closed exit 2
    let clash_cmd = Command::new(bin_path())
        .args(["audit-interface", clash_p.to_str().unwrap(), "--ref", ref_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-interface clash");
    let clash_out = String::from_utf8_lossy(&clash_cmd.stdout);
    assert_eq!(clash_cmd.status.code(), Some(2), "clashing dimer must fail closed exit 2: out={}", clash_out);
    assert!(clash_out.contains("\"passed\":false"), "got: {}", clash_out);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_audit_nucleic_and_ro_crate_fail_closed() {
    let dir = std::env::temp_dir().join(format!("tupa_cli_na_test_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");

    let build_rna = |id: &str, break_bond: bool| -> String {
        let mut s = format!(
            "data_{id}\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.type_symbol\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n"
        );
        let bases = ["G", "C", "A", "U", "G", "C"];
        let comps = ["C", "G", "U", "A", "C", "G"];
        let rise = 2.81f64;
        let twist = 32.7f64.to_radians();
        for (idx, b) in bases.iter().enumerate() {
            let ang = (idx as f64) * twist;
            let z = (idx as f64) * rise;
            let (sa, ca) = ang.sin_cos();
            let p = [8.8 * ca, 8.8 * sa, z];
            let c4 = [7.8 * ca, 7.8 * sa, z];
            let c3 = [7.2 * ca, 7.2 * sa, z];
            let c1 = [5.3 * ca, 5.3 * sa, z];
            let bn = [3.9 * ca, 3.9 * sa, z];
            let bn_name = if *b == "G" || *b == "A" { "N9" } else { "N1" };
            let seq = idx + 1;
            s.push_str(&format!("ATOM P . {b} R {seq} {:.3} {:.3} {:.3} 92.0 P R 1\n", p[0], p[1], p[2]));
            if idx + 1 < bases.len() {
                let n_ang = ((idx + 1) as f64) * twist;
                let (ns, nc) = n_ang.sin_cos();
                let np = [8.8 * nc, 8.8 * ns, ((idx + 1) as f64) * rise];
                let d = [c3[0] - np[0], c3[1] - np[1], c3[2] - np[2]];
                let dn = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let dist = if break_bond && idx == 2 { 3.9 } else { 1.60 };
                let o3 = [np[0] + dist * d[0] / dn, np[1] + dist * d[1] / dn, np[2] + dist * d[2] / dn];
                s.push_str(&format!("ATOM \"O3'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 O R 1\n", o3[0], o3[1], o3[2]));
            }
            s.push_str(&format!("ATOM \"C4'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 C R 1\n", c4[0], c4[1], c4[2]));
            s.push_str(&format!("ATOM \"C3'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 C R 1\n", c3[0], c3[1], c3[2]));
            s.push_str(&format!("ATOM \"C1'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 C R 1\n", c1[0], c1[1], c1[2]));
            s.push_str(&format!("ATOM {bn_name} . {b} R {seq} {:.3} {:.3} {:.3} 92.0 N R 1\n", bn[0], bn[1], bn[2]));
        }
        for step in 0..comps.len() {
            let k = comps.len() - 1 - step;
            let b = comps[k];
            let ang = (k as f64) * twist + core::f64::consts::PI;
            let z = (k as f64) * rise;
            let (sa, ca) = ang.sin_cos();
            let p = [8.8 * ca, 8.8 * sa, z];
            let c4 = [7.8 * ca, 7.8 * sa, z];
            let c3 = [7.2 * ca, 7.2 * sa, z];
            let c1 = [5.3 * ca, 5.3 * sa, z];
            let bn = [3.9 * ca, 3.9 * sa, z];
            let bn_name = if b == "G" || b == "A" { "N9" } else { "N1" };
            let seq = 21 + step;
            s.push_str(&format!("ATOM P . {b} R {seq} {:.3} {:.3} {:.3} 92.0 P R 1\n", p[0], p[1], p[2]));
            s.push_str(&format!("ATOM \"C4'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 C R 1\n", c4[0], c4[1], c4[2]));
            s.push_str(&format!("ATOM \"C3'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 C R 1\n", c3[0], c3[1], c3[2]));
            s.push_str(&format!("ATOM \"C1'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 C R 1\n", c1[0], c1[1], c1[2]));
            s.push_str(&format!("ATOM {bn_name} . {b} R {seq} {:.3} {:.3} {:.3} 92.0 N R 1\n", bn[0], bn[1], bn[2]));
        }
        s.push_str("#\n");
        s
    };

    let ok_p = dir.join("rna_ok.cif");
    let bad_p = dir.join("rna_broken.cif");
    let crate_p = dir.join("ro-crate-metadata.json");
    fs::write(&ok_p, build_rna("RNA_OK", false)).expect("write ok");
    fs::write(&bad_p, build_rna("RNA_BAD", true)).expect("write bad");

    let ok_cmd = Command::new(bin_path())
        .args(["audit-nucleic", ok_p.to_str().unwrap(), "--ref", ok_p.to_str().unwrap(), "--chain", "R", "--json"])
        .output()
        .expect("audit-nucleic ok");
    let ok_out = String::from_utf8_lossy(&ok_cmd.stdout);
    assert!(ok_cmd.status.success(), "valid RNA duplex must pass: out={} err={}", ok_out, String::from_utf8_lossy(&ok_cmd.stderr));
    assert!(ok_out.contains("\"command\":\"audit-nucleic\""), "got: {}", ok_out);
    assert!(ok_out.contains("\"watson_crick_pairs\":6"), "got: {}", ok_out);
    assert!(ok_out.contains("\"lddt_rna\":1.0000"), "got: {}", ok_out);
    assert!(ok_out.contains("\"passed\":true"), "got: {}", ok_out);

    let bad_cmd = Command::new(bin_path())
        .args(["audit-nucleic", bad_p.to_str().unwrap(), "--chain", "R"])
        .output()
        .expect("audit-nucleic broken");
    assert_eq!(bad_cmd.status.code(), Some(2), "severed phosphodiester bond must fail closed exit 2");

    // W3C RO-Crate 1.1 positive + corrupted ORCID negative control
    let rc_ok = Command::new(bin_path())
        .args(["ro-crate", ok_p.to_str().unwrap(), "--out", crate_p.to_str().unwrap()])
        .output()
        .expect("ro-crate ok");
    assert!(rc_ok.status.success(), "ro-crate failed: {}", String::from_utf8_lossy(&rc_ok.stderr));
    let crate_txt = fs::read_to_string(&crate_p).expect("read ro-crate");
    assert!(crate_txt.contains("https://w3id.org/ro/crate/1.1/context"));
    assert!(crate_txt.contains("rna_ok.cif"));

    let rc_bad = Command::new(bin_path())
        .args(["ro-crate", ok_p.to_str().unwrap(), "--orcid", "0009-0009-0139-3701"])
        .output()
        .expect("ro-crate bad orcid");
    assert_eq!(rc_bad.status.code(), Some(2), "invalid ORCID must fail closed exit 2");

    // Wave 64 inspect-mmcif + audit-assembly zero-flag CLI checks (pass + fail-closed)
    let insp = Command::new(bin_path())
        .args(["inspect-mmcif", ok_p.to_str().unwrap(), "--json"])
        .output()
        .expect("inspect-mmcif");
    assert!(insp.status.success());
    let insp_out = String::from_utf8_lossy(&insp.stdout);
    assert!(insp_out.contains("\"command\":\"inspect-mmcif\"") && insp_out.contains("\"nucleotides\":12"), "got: {}", insp_out);

    let asm_rc_p = dir.join("assembly-ro-crate.json");
    let asm_ok = Command::new(bin_path())
        .args(["audit-assembly", ok_p.to_str().unwrap(), "--ref", ok_p.to_str().unwrap(), "--ro-crate", asm_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-assembly ok");
    let asm_ok_out = String::from_utf8_lossy(&asm_ok.stdout);
    assert!(asm_ok.status.success(), "assembly ok failed: out={} err={}", asm_ok_out, String::from_utf8_lossy(&asm_ok.stderr));
    assert!(asm_ok_out.contains("\"schema\":\"tupa.assembly-receipt.v1\"") && asm_ok_out.contains("\"heavy_clashscore\":0.000") && asm_ok_out.contains("\"passed\":true"), "got: {}", asm_ok_out);
    assert!(fs::read_to_string(&asm_rc_p).expect("read assembly ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let asm_bad = Command::new(bin_path())
        .args(["audit-assembly", bad_p.to_str().unwrap()])
        .output()
        .expect("audit-assembly bad");
    assert_eq!(asm_bad.status.code(), Some(2), "broken RNA inside audit-assembly must fail closed exit 2");

    // Wave 65 de-novo parallel multi-entity assembly shard (pass + quarantine fail-closed)
    let shard_ok_p = dir.join("asm_shard_ok.cif");
    let shard_bad_p = dir.join("asm_shard_bad.cif");
    fs::write(&shard_ok_p, format!("{}{}", build_rna("A1", false), build_rna("A2", false))).expect("write asm shard ok");
    fs::write(&shard_bad_p, format!("{}{}", build_rna("A1", false), build_rna("A2", true))).expect("write asm shard bad");

    let as_ok = Command::new(bin_path())
        .args(["audit-shard", shard_ok_p.to_str().unwrap(), "--assembly", "--threads", "2", "--json"])
        .output()
        .expect("audit-shard assembly ok");
    let as_ok_out = String::from_utf8_lossy(&as_ok.stdout);
    assert!(as_ok.status.success(), "assembly shard ok failed: out={} err={}", as_ok_out, String::from_utf8_lossy(&as_ok.stderr));
    assert!(as_ok_out.contains("\"schema\":\"tupa.assembly-shard-receipt.v1\"") && as_ok_out.contains("\"verified\":2,\"quarantined\":0,\"passed\":true"), "got: {}", as_ok_out);

    let as_bad = Command::new(bin_path())
        .args(["audit-shard", shard_bad_p.to_str().unwrap(), "--assembly", "--threads", "2", "--json"])
        .output()
        .expect("audit-shard assembly bad");
    let as_bad_out = String::from_utf8_lossy(&as_bad.stdout);
    assert_eq!(as_bad.status.code(), Some(2), "corrupt assembly shard entry must quarantine exit 2: out={}", as_bad_out);
    assert!(as_bad_out.contains("\"verified\":1,\"quarantined\":1,\"passed\":false"), "got: {}", as_bad_out);

    // Wave 66 legacy PDB v3.3 auto-parsing + multi-model audit-ensemble (pass + mode-collapse exit 2)
    let build_pdb_ens = |identical: bool| -> String {
        let base = build_ideal_alpha_helix_backbone(24, 94.0);
        let ax = [base[23].ca[0] - base[0].ca[0], base[23].ca[1] - base[0].ca[1], base[23].ca[2] - base[0].ca[2]];
        let ax_n = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt().max(1.0e-9);
        let u = [ax[0] / ax_n, ax[1] / ax_n, ax[2] / ax_n];
        let seed = if u[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
        let kr = [u[1] * seed[2] - u[2] * seed[1], u[2] * seed[0] - u[0] * seed[2], u[0] * seed[1] - u[1] * seed[0]];
        let kn = (kr[0] * kr[0] + kr[1] * kr[1] + kr[2] * kr[2]).sqrt().max(1.0e-9);
        let k = [kr[0] / kn, kr[1] / kn, kr[2] / kn];
        let pivot = base[15].ca;
        let mut s = String::new();
        for m in 0..3 {
            s.push_str(&format!("MODEL     {:>4}\n", m + 1));
            let angle = if identical { 0.0 } else { (-60.0 + (m as f64) * 45.0).to_radians() };
            let (sa, ca) = angle.sin_cos();
            let rot = |p: [f64; 3], do_rot: bool| -> [f64; 3] {
                if !do_rot { return p; }
                let d = [p[0] - pivot[0], p[1] - pivot[1], p[2] - pivot[2]];
                let kxd = [k[1] * d[2] - k[2] * d[1], k[2] * d[0] - k[0] * d[2], k[0] * d[1] - k[1] * d[0]];
                let kdd = k[0] * d[0] + k[1] * d[1] + k[2] * d[2];
                let omc = 1.0 - ca;
                [
                    pivot[0] + d[0] * ca + kxd[0] * sa + k[0] * kdd * omc,
                    pivot[1] + d[1] * ca + kxd[1] * sa + k[1] * kdd * omc,
                    pivot[2] + d[2] * ca + kxd[2] * sa + k[2] * kdd * omc,
                ]
            };
            let mut serial = 1usize;
            for (i, r) in base.iter().enumerate() {
                let tail = i >= 16;
                if let Some(n) = r.n.map(|p| rot(p, tail)) {
                    s.push_str(&format!("ATOM  {:>5}  N   ALA A{:>4}    {:>8.3}{:>8.3}{:>8.3}  1.00 94.00           N\n", serial, r.seq_id, n[0], n[1], n[2]));
                    serial += 1;
                }
                let cp = rot(r.ca, tail);
                s.push_str(&format!("ATOM  {:>5}  CA  ALA A{:>4}    {:>8.3}{:>8.3}{:>8.3}  1.00 94.00           C\n", serial, r.seq_id, cp[0], cp[1], cp[2]));
                serial += 1;
                if let Some(c) = r.c.map(|p| rot(p, tail)) {
                    s.push_str(&format!("ATOM  {:>5}  C   ALA A{:>4}    {:>8.3}{:>8.3}{:>8.3}  1.00 94.00           C\n", serial, r.seq_id, c[0], c[1], c[2]));
                    serial += 1;
                }
            }
            s.push_str("ENDMDL\n");
        }
        s.push_str("END\n");
        s
    };
    let pdb_ok = dir.join("ens_ok.pdb");
    let pdb_col = dir.join("ens_collapse.pdb");
    let ens_rc = dir.join("ens-ro-crate.json");
    fs::write(&pdb_ok, build_pdb_ens(false)).expect("write pdb ok");
    fs::write(&pdb_col, build_pdb_ens(true)).expect("write pdb collapse");

    let e_ok = Command::new(bin_path())
        .args(["audit-ensemble", pdb_ok.to_str().unwrap(), "--ro-crate", ens_rc.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-ensemble ok");
    let e_ok_out = String::from_utf8_lossy(&e_ok.stdout);
    assert!(e_ok.status.success(), "ensemble ok failed: out={} err={}", e_ok_out, String::from_utf8_lossy(&e_ok.stderr));
    assert!(e_ok_out.contains("\"schema\":\"tupa.ensemble-receipt.v1\"") && e_ok_out.contains("\"n_models\":3") && e_ok_out.contains("\"mode_collapse_detected\":false") && e_ok_out.contains("\"passed\":true"), "got: {}", e_ok_out);
    assert!(fs::read_to_string(&ens_rc).expect("read ens ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let e_col = Command::new(bin_path())
        .args(["audit-ensemble", pdb_col.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-ensemble collapse");
    let e_col_out = String::from_utf8_lossy(&e_col.stdout);
    assert_eq!(e_col.status.code(), Some(2), "mode-collapsed clone ensemble must fail closed exit 2: out={}", e_col_out);
    assert!(e_col_out.contains("\"mode_collapse_detected\":true") && e_col_out.contains("\"passed\":false"), "got: {}", e_col_out);

    // Wave 67 audit-chemistry CLI positive (tetrahedral ZN + canonical disulfide) + fail-closed floating ZN
    let chem_ok_p = dir.join("chem_ok.cif");
    let chem_bad_p = dir.join("chem_bad.cif");
    let chem_rc_p = dir.join("chem-ro-crate.json");
    let build_chem_cif = |float_zn: bool| -> String {
        let zn_x = if float_zn { 30.0 } else { 10.0 };
        let s3 = 2.08 / 3.0f64.sqrt();
        format!(
            "data_CHEM\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n\
             HETATM ZN  . ZN  Z 1 {zn_x:.3} 0.000 0.000 ZN 1 Z 1\n\
             ATOM   NE2 . HIS A 1 {:.3} {:.3} {:.3} N 1 A 1\n\
             ATOM   NE2 . HIS A 2 {:.3} {:.3} {:.3} N 2 A 1\n\
             ATOM   NE2 . HIS A 3 {:.3} {:.3} {:.3} N 3 A 1\n\
             HETATM O   . HOH W 4 {:.3} {:.3} {:.3} O 4 W 1\n#\n",
            10.0 + s3, s3, s3,
            10.0 + s3, -s3, -s3,
            10.0 - s3, s3, -s3,
            10.0 - s3, -s3, s3,
        )
    };
    fs::write(&chem_ok_p, build_chem_cif(false)).expect("write chem ok");
    fs::write(&chem_bad_p, build_chem_cif(true)).expect("write chem bad");

    let c_ok = Command::new(bin_path())
        .args(["audit-chemistry", chem_ok_p.to_str().unwrap(), "--ro-crate", chem_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-chemistry ok");
    let c_ok_out = String::from_utf8_lossy(&c_ok.stdout);
    assert!(c_ok.status.success(), "chemistry ok failed: out={} err={}", c_ok_out, String::from_utf8_lossy(&c_ok.stderr));
    assert!(c_ok_out.contains("\"schema\":\"tupa.chemistry-receipt.v1\"") && c_ok_out.contains("\"metals_audited\":1,\"metals_valid\":1") && c_ok_out.contains("\"passed\":true"), "got: {}", c_ok_out);
    assert!(fs::read_to_string(&chem_rc_p).expect("read chem ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let c_bad = Command::new(bin_path())
        .args(["audit-chemistry", chem_bad_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-chemistry bad");
    let c_bad_out = String::from_utf8_lossy(&c_bad.stdout);
    assert_eq!(c_bad.status.code(), Some(2), "floating ZN must fail closed exit 2: out={}", c_bad_out);
    assert!(c_bad_out.contains("\"metal_under_coordinated\":1") && c_bad_out.contains("\"passed\":false"), "got: {}", c_bad_out);

    // Wave 68 audit-hbond CLI positive (canonical helix + salt bridge) + fail-closed like-charge clash
    let hb_ok_p = dir.join("hb_ok.cif");
    let hb_bad_p = dir.join("hb_bad.cif");
    let hb_rc_p = dir.join("hb-ro-crate.json");
    let build_hb_cif = |like_clash: bool| -> String {
        let h = build_ideal_alpha_helix_backbone(16, 94.0);
        let mut s = String::from(
            "data_HB\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        for i in 0..h.len() {
            let n = h[i].n.unwrap();
            let ca = h[i].ca;
            let c = h[i].c.unwrap();
            let o = if i + 1 < h.len() {
                let nn = h[i + 1].n.unwrap();
                let u1 = [ca[0] - c[0], ca[1] - c[1], ca[2] - c[2]];
                let l1 = (u1[0]*u1[0] + u1[1]*u1[1] + u1[2]*u1[2]).sqrt();
                let u2 = [nn[0] - c[0], nn[1] - c[1], nn[2] - c[2]];
                let l2 = (u2[0]*u2[0] + u2[1]*u2[1] + u2[2]*u2[2]).sqrt();
                let b = [u1[0]/l1 + u2[0]/l2, u1[1]/l1 + u2[1]/l2, u1[2]/l1 + u2[2]/l2];
                let lb = (b[0]*b[0] + b[1]*b[1] + b[2]*b[2]).sqrt();
                [c[0] - 1.231*b[0]/lb, c[1] - 1.231*b[1]/lb, c[2] - 1.231*b[2]/lb]
            } else {
                [c[0] + 1.231, c[1], c[2]]
            };
            let seq = i + 1;
            s.push_str(&format!(
                "ATOM N  . ALA A {seq} {:.3} {:.3} {:.3} N {seq} A 1\n\
                 ATOM CA . ALA A {seq} {:.3} {:.3} {:.3} C {seq} A 1\n\
                 ATOM C  . ALA A {seq} {:.3} {:.3} {:.3} C {seq} A 1\n\
                 ATOM O  . ALA A {seq} {:.3} {:.3} {:.3} O {seq} A 1\n",
                n[0], n[1], n[2], ca[0], ca[1], ca[2], c[0], c[1], c[2], o[0], o[1], o[2]
            ));
        }
        if like_clash {
            s.push_str("ATOM OD1 . ASP A 3 40.000 0.000 0.000 O 3 A 1\nATOM OE1 . GLU A 7 42.000 0.000 0.000 O 7 A 1\n");
        } else {
            s.push_str("ATOM OD1 . ASP A 3 40.000 0.000 0.000 O 3 A 1\nATOM NZ  . LYS A 7 43.000 0.000 0.000 N 7 A 1\n");
        }
        s.push_str("#\n");
        s
    };
    fs::write(&hb_ok_p, build_hb_cif(false)).expect("write hb ok");
    fs::write(&hb_bad_p, build_hb_cif(true)).expect("write hb bad");

    let h_ok = Command::new(bin_path())
        .args(["audit-hbond", hb_ok_p.to_str().unwrap(), "--ref", hb_ok_p.to_str().unwrap(), "--ro-crate", hb_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-hbond ok");
    let h_ok_out = String::from_utf8_lossy(&h_ok.stdout);
    assert!(h_ok.status.success(), "hbond ok failed: out={} err={}", h_ok_out, String::from_utf8_lossy(&h_ok.stderr));
    assert!(h_ok_out.contains("\"schema\":\"tupa.hbond-sasa-receipt.v1\"") && h_ok_out.contains("\"salt_bridges\":1") && h_ok_out.contains("\"passed\":true"), "got: {}", h_ok_out);
    assert!(fs::read_to_string(&hb_rc_p).expect("read hb ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let h_bad = Command::new(bin_path())
        .args(["audit-hbond", hb_bad_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-hbond bad");
    let h_bad_out = String::from_utf8_lossy(&h_bad.stdout);
    assert_eq!(h_bad.status.code(), Some(2), "like-charge clash must fail closed exit 2: out={}", h_bad_out);
    assert!(h_bad_out.contains("\"like_charge_clashes\":1") && h_bad_out.contains("\"passed\":false"), "got: {}", h_bad_out);

    // Wave 69 audit-interactions CLI positive (covalent + H-bond + hydrophobic + BSA) + fail-closed floating decoy
    let pl_ok_p = dir.join("plif_ok.cif");
    let pl_bad_p = dir.join("plif_decoy.cif");
    let pl_rc_p = dir.join("plif-ro-crate.json");
    let build_pl_cif = |shift_z: f64| -> String {
        let z0 = 3.8 + shift_z;
        let mut s = String::from(
            "data_PLIF\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n\
             ATOM OD1 . ASP A 20 5.550 0.000 3.800 O 20 A 1\n\
             ATOM CD1 . LEU A 30 0.000 6.700 3.800 C 30 A 1\n\
             ATOM CD2 . LEU A 30 0.000 -4.800 3.800 C 30 A 1\n\
             ATOM CG1 . VAL A 31 3.000 3.600 2.000 C 31 A 1\n\
             ATOM CG2 . VAL A 31 -3.000 -3.600 2.000 C 31 A 1\n\
             ATOM CB  . VAL A 31 3.000 -3.600 5.600 C 31 A 1\n\
             ATOM CG1 . ILE A 32 -3.000 3.600 5.600 C 32 A 1\n\
             ATOM SG  . CYS A 12 0.000 3.200 5.620 S 12 A 1\n",
        );
        for k in 0..6 {
            let a = (k as f64) * std::f64::consts::FRAC_PI_3;
            s.push_str(&format!("HETATM C{} . DRG Z 100 {:.3} {:.3} {:.3} C 100 Z 1\n", k + 1, 1.39 * a.cos(), 1.39 * a.sin(), z0));
        }
        s.push_str(&format!(
            "HETATM O1 . DRG Z 100 2.750 0.000 {:.3} O 100 Z 1\n\
             HETATM C7 . DRG Z 100 0.000 3.200 {:.3} C 100 Z 1\n#\n",
            z0, z0
        ));
        s
    };
    fs::write(&pl_ok_p, build_pl_cif(0.0)).expect("write plif ok");
    fs::write(&pl_bad_p, build_pl_cif(20.0)).expect("write plif decoy");

    let p_ok = Command::new(bin_path())
        .args(["audit-interactions", pl_ok_p.to_str().unwrap(), "--ligand", "DRG", "--ref", pl_ok_p.to_str().unwrap(), "--ro-crate", pl_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-interactions ok");
    let p_ok_out = String::from_utf8_lossy(&p_ok.stdout);
    assert!(p_ok.status.success(), "plif ok failed: out={} err={}", p_ok_out, String::from_utf8_lossy(&p_ok.stderr));
    assert!(p_ok_out.contains("\"schema\":\"tupa.plif-receipt.v1\"") && p_ok_out.contains("\"covalent_warheads\":1") && p_ok_out.contains("\"passed\":true"), "got: {}", p_ok_out);
    assert!(fs::read_to_string(&pl_rc_p).expect("read plif ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let p_bad = Command::new(bin_path())
        .args(["audit-interactions", pl_bad_p.to_str().unwrap(), "--ligand", "DRG", "--ref", pl_ok_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-interactions decoy");
    let p_bad_out = String::from_utf8_lossy(&p_bad.stdout);
    assert_eq!(p_bad.status.code(), Some(2), "floating decoy must fail closed exit 2: out={}", p_bad_out);
    assert!(p_bad_out.contains("\"passed\":false"), "got: {}", p_bad_out);

    // Wave 70 audit-quality CLI positive (globular hairpin + RO-Crate) + fail-closed zero-B decoy
    let q_ok_p = dir.join("qual_ok.cif");
    let q_bad_p = dir.join("qual_bad_b0.cif");
    let q_rc_p = dir.join("qual-ro-crate.json");
    let build_q_cif = |zero_b: bool| -> String {
        let mut s = String::from(
            "data_QUAL\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let mut pts: Vec<(i32, [f64; 3], [f64; 3])> = Vec::new();
        for i in 0..10 {
            let a = (i as f64) * 1.745329;
            let ca = [1.8 * a.cos(), 1.8 * a.sin(), (i as f64) * 1.50];
            pts.push((i + 1, ca, [ca[0] + 1.45, ca[1], ca[2]]));
        }
        let pe = pts[9].1;
        let ps2 = [8.8, 0.0, 13.5];
        for t in 1..=4 {
            let f = (t as f64) / 5.0;
            let ca = [
                pe[0] + f * (ps2[0] - pe[0]),
                pe[1] + f * (ps2[1] - pe[1]) + 2.0 * (f * std::f64::consts::PI).sin(),
                pe[2] + f * (ps2[2] - pe[2]) + 2.2 * (f * std::f64::consts::PI).sin(),
            ];
            pts.push((10 + t, ca, [ca[0], ca[1] + 1.45, ca[2]]));
        }
        for i in 0..10 {
            let a = (i as f64) * 1.745329;
            let ca = [7.0 + 1.8 * a.cos(), 1.8 * a.sin(), 13.5 - (i as f64) * 1.50];
            pts.push((15 + i, ca, [ca[0] - 1.45, ca[1], ca[2]]));
        }
        for (idx, &(seq, ca, cb)) in pts.iter().enumerate() {
            let b = if zero_b { 0.0 } else { 18.0 + ((idx as i32 - 12).abs() as f64) * 2.1 };
            s.push_str(&format!(
                "ATOM CA . ALA A {seq} {:.3} {:.3} {:.3} 1.00 {:.2} C {seq} A 1\n\
                 ATOM CB . ALA A {seq} {:.3} {:.3} {:.3} 1.00 {:.2} C {seq} A 1\n",
                ca[0], ca[1], ca[2], b, cb[0], cb[1], cb[2], b
            ));
        }
        s.push_str("#\n");
        s
    };
    fs::write(&q_ok_p, build_q_cif(false)).expect("write q ok");
    fs::write(&q_bad_p, build_q_cif(true)).expect("write q bad");

    let q_ok = Command::new(bin_path())
        .args(["audit-quality", q_ok_p.to_str().unwrap(), "--ro-crate", q_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-quality ok");
    let q_ok_out = String::from_utf8_lossy(&q_ok.stdout);
    assert!(q_ok.status.success(), "quality ok failed: out={} err={}", q_ok_out, String::from_utf8_lossy(&q_ok.stderr));
    assert!(q_ok_out.contains("\"schema\":\"tupa.quality-receipt.v1\"") && q_ok_out.contains("\"b_variance_ok\":true") && q_ok_out.contains("\"passed\":true"), "got: {}", q_ok_out);
    assert!(fs::read_to_string(&q_rc_p).expect("read qual ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let q_bad = Command::new(bin_path())
        .args(["audit-quality", q_bad_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-quality zero b");
    let q_bad_out = String::from_utf8_lossy(&q_bad.stdout);
    assert_eq!(q_bad.status.code(), Some(2), "zero-B decoy must fail closed exit 2: out={}", q_bad_out);
    assert!(q_bad_out.contains("\"b_variance_ok\":false") && q_bad_out.contains("\"passed\":false"), "got: {}", q_bad_out);

    // Wave 71 audit-dynamics CLI positive (3-helix globular bundle + RO-Crate) + fail-closed detached helix
    let d_ok_p = dir.join("dyn_ok.cif");
    let d_bad_p = dir.join("dyn_detach.cif");
    let d_rc_p = dir.join("dyn-ro-crate.json");
    let build_dyn_cif = |detach: bool| -> String {
        let mut s = String::from(
            "data_DYN\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let centers = [[0.0f64, 0.0], [5.8, 0.0], [2.9, 5.02]];
        let mut pts = Vec::new();
        for (h, &[cx, cy]) in centers.iter().enumerate() {
            let sx = if detach && h == 2 { 25.0 } else { 0.0 };
            for k in 0..12usize {
                let a = (k as f64) * 1.745329;
                let z = if h % 2 == 0 { (k as f64) * 1.48 } else { ((11 - k) as f64) * 1.48 };
                pts.push([cx + sx + 1.85 * a.cos(), cy + 1.85 * a.sin(), z]);
            }
        }
        let mut c = [0.0f64; 3];
        for p in &pts { c[0] += p[0]; c[1] += p[1]; c[2] += p[2]; }
        c = [c[0] / 36.0, c[1] / 36.0, c[2] / 36.0];
        for (i, p) in pts.iter().enumerate() {
            let rc = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt();
            let b = 12.0 + 3.5 * rc;
            let seq = i + 1;
            s.push_str(&format!(
                "ATOM CA . ALA A {seq} {:.3} {:.3} {:.3} 1.00 {:.2} C {seq} A 1\n",
                p[0], p[1], p[2], b
            ));
        }
        s.push_str("#\n");
        s
    };
    fs::write(&d_ok_p, build_dyn_cif(false)).expect("write dyn ok");
    fs::write(&d_bad_p, build_dyn_cif(true)).expect("write dyn detach");

    let d_ok = Command::new(bin_path())
        .args(["audit-dynamics", d_ok_p.to_str().unwrap(), "--ro-crate", d_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-dynamics ok");
    let d_ok_out = String::from_utf8_lossy(&d_ok.stdout);
    assert!(d_ok.status.success(), "dynamics ok failed: out={} err={}", d_ok_out, String::from_utf8_lossy(&d_ok.stderr));
    assert!(d_ok_out.contains("\"schema\":\"tupa.dynamics-receipt.v1\"") && d_ok_out.contains("\"components\":1") && d_ok_out.contains("\"passed\":true"), "got: {}", d_ok_out);
    assert!(fs::read_to_string(&d_rc_p).expect("read dyn ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let d_bad = Command::new(bin_path())
        .args(["audit-dynamics", d_bad_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-dynamics detach");
    let d_bad_out = String::from_utf8_lossy(&d_bad.stdout);
    assert_eq!(d_bad.status.code(), Some(2), "detached helix must fail closed exit 2: out={}", d_bad_out);
    assert!(d_bad_out.contains("\"components\":2") && d_bad_out.contains("\"passed\":false"), "got: {}", d_bad_out);

    // Wave 72 audit-pocket CLI positive (open druggable cup + blind DRG recovery + RO-Crate) + fail-closed hollow sealed void
    let pk_ok_p = dir.join("pocket_ok.cif");
    let pk_bad_p = dir.join("pocket_hollow.cif");
    let pk_rc_p = dir.join("pocket-ro-crate.json");
    let build_pk_cif = |seal_hollow: bool| -> String {
        let mut s = String::from(
            "data_PKT\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let golden = std::f64::consts::PI * (3.0 - 5.0f64.sqrt());
        let radii = if seal_hollow { [7.8f64, 9.6] } else { [7.2, 9.0] };
        let n_pts = if seal_hollow { 180 } else { 140 };
        let mut seq = 1usize;
        for &rad in &radii {
            for k in 0..n_pts {
                let zu = 1.0 - (2.0 * (k as f64) + 1.0) / (n_pts as f64);
                if !seal_hollow && zu > 0.62 { continue; }
                let rxy = (1.0 - zu * zu).max(0.0).sqrt();
                let th = golden * (k as f64);
                let (aid, comp, el) = if k % 3 == 0 { ("OG", "SER", "O") } else { ("CB", "LEU", "C") };
                s.push_str(&format!(
                    "ATOM {aid} . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 {el} {seq} A 1\n",
                    rad * rxy * th.cos(), rad * rxy * th.sin(), rad * zu
                ));
                seq += 1;
            }
        }
        for k in 0..6 {
            let a = (k as f64) * std::f64::consts::FRAC_PI_3;
            s.push_str(&format!("HETATM C{} . DRG Z 500 {:.3} {:.3} 0.000 1.00 20.0 C 500 Z 1\n", k + 1, 1.40 * a.cos(), 1.40 * a.sin()));
        }
        s.push_str("#\n");
        s
    };
    fs::write(&pk_ok_p, build_pk_cif(false)).expect("write pk ok");
    fs::write(&pk_bad_p, build_pk_cif(true)).expect("write pk hollow");

    let pk_ok = Command::new(bin_path())
        .args(["audit-pocket", pk_ok_p.to_str().unwrap(), "--ligand", "DRG", "--require-druggable", "--ro-crate", pk_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-pocket ok");
    let pk_ok_out = String::from_utf8_lossy(&pk_ok.stdout);
    assert!(pk_ok.status.success(), "pocket ok failed: out={} err={}", pk_ok_out, String::from_utf8_lossy(&pk_ok.stderr));
    assert!(pk_ok_out.contains("\"schema\":\"tupa.pocket-receipt.v1\"") && pk_ok_out.contains("\"druggable_pockets\":1") && pk_ok_out.contains("\"passed\":true"), "got: {}", pk_ok_out);
    assert!(fs::read_to_string(&pk_rc_p).expect("read pk ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let pk_bad = Command::new(bin_path())
        .args(["audit-pocket", pk_bad_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-pocket hollow");
    let pk_bad_out = String::from_utf8_lossy(&pk_bad.stdout);
    assert_eq!(pk_bad.status.code(), Some(2), "hollow sealed void must fail closed exit 2: out={}", pk_bad_out);
    assert!(pk_bad_out.contains("\"sealed_voids\":1") && pk_bad_out.contains("\"passed\":false"), "got: {}", pk_bad_out);

    // Wave 73 audit-ppi CLI positive (lock-and-key corrugated dimer + RO-Crate) + fail-closed interpenetration clash
    let ppi_ok_p = dir.join("ppi_ok.cif");
    let ppi_bad_p = dir.join("ppi_clash.cif");
    let ppi_rc_p = dir.join("ppi_ro_crate.json");
    let build_ppi_cif = |z_sep: f64| -> String {
        let mut s = String::from(
            "data_W73_CLI\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let mut seq = 1i32;
        for ix in 0..4 {
            for iy in 0..5 {
                let x = (ix as f64) * 3.6;
                let y = (iy as f64) * 3.6;
                let zc = 1.35 * (0.55 * x).sin() * (0.55 * y).cos();
                let za = zc - 0.5 * z_sep;
                let zb = zc + 0.5 * z_sep;
                s.push_str(&format!("ATOM CD1 . LEU A {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} A 1\n", x, y, za));
                s.push_str(&format!("ATOM CD2 . LEU A {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} A 1\n", x + 1.30, y + 0.90, za - 0.40));
                s.push_str(&format!("ATOM CG . LEU A {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} A 1\n", x, y, za - 1.50));
                s.push_str(&format!("ATOM CB . LEU A {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} A 1\n", x - 1.25, y - 0.80, za - 2.35));
                s.push_str(&format!("ATOM CD1 . VAL B {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} B 1\n", x + 0.15, y + 0.15, zb));
                s.push_str(&format!("ATOM CD2 . VAL B {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} B 1\n", x - 1.25, y - 0.85, zb + 0.40));
                s.push_str(&format!("ATOM CG . VAL B {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} B 1\n", x, y, zb + 1.50));
                s.push_str(&format!("ATOM CB . VAL B {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} B 1\n", x + 1.25, y + 0.85, zb + 2.35));
                seq += 1;
            }
        }
        s.push_str("#\n");
        s
    };
    fs::write(&ppi_ok_p, build_ppi_cif(3.55)).expect("write ppi ok");
    fs::write(&ppi_bad_p, build_ppi_cif(1.60)).expect("write ppi bad");

    let ppi_ok = Command::new(bin_path())
        .args(["audit-ppi", ppi_ok_p.to_str().unwrap(), "--ro-crate", ppi_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-ppi ok");
    let ppi_ok_out = String::from_utf8_lossy(&ppi_ok.stdout);
    assert!(ppi_ok.status.success(), "ppi ok failed: out={} err={}", ppi_ok_out, String::from_utf8_lossy(&ppi_ok.stderr));
    assert!(ppi_ok_out.contains("\"schema\":\"tupa.ppi-receipt.v1\"") && ppi_ok_out.contains("\"plausible_interfaces\":1") && ppi_ok_out.contains("\"passed\":true"), "got: {}", ppi_ok_out);
    assert!(fs::read_to_string(&ppi_rc_p).expect("read ppi ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let ppi_bad = Command::new(bin_path())
        .args(["audit-ppi", ppi_bad_p.to_str().unwrap(), "--chains", "A:B", "--json"])
        .output()
        .expect("audit-ppi bad");
    let ppi_bad_out = String::from_utf8_lossy(&ppi_bad.stdout);
    assert_eq!(ppi_bad.status.code(), Some(2), "clashing PPI must fail closed exit 2: out={}", ppi_bad_out);
    assert!(ppi_bad_out.contains("\"plausible_interfaces\":0") && ppi_bad_out.contains("\"passed\":false"), "got: {}", ppi_bad_out);

    // Wave 74 audit-electrostatics CLI positive (soluble globular mini-protein + RO-Crate) + fail-closed inside-out hydrophobic inversion
    let el_ok_p = dir.join("elec_ok.cif");
    let el_bad_p = dir.join("elec_inv.cif");
    let el_rc_p = dir.join("elec_ro_crate.json");
    let build_el_cif = |invert: bool| -> String {
        let mut s = String::from(
            "data_W74_CLI\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let ga = core::f64::consts::PI * (3.0 - 5.0f64.sqrt());
        let mut seq = 1i32;
        for (n_pts, rad, is_core) in [(16usize, 3.2f64, true), (32usize, 7.6f64, false)] {
            for k in 0..n_pts {
                let z = 1.0 - (2.0 * (k as f64) + 1.0) / (n_pts as f64);
                let rxy = (1.0 - z * z).max(0.0).sqrt();
                let (st, ct) = (ga * (k as f64)).sin_cos();
                let u = [rxy * ct, rxy * st, z];
                let comp = if is_core {
                    if invert { ["LYS", "ASP", "ARG", "GLU"][k % 4] } else { ["LEU", "ILE", "PHE", "LEU"][k % 4] }
                } else if invert {
                    ["PHE", "TRP", "ILE", "LEU"][k % 4]
                } else {
                    ["SER", "LYS", "THR", "ASP", "GLN", "ARG", "ASN", "GLU"][k % 8]
                };
                let ca = [u[0] * rad, u[1] * rad, u[2] * rad];
                let cb = [u[0] * (rad + 1.52), u[1] * (rad + 1.52), u[2] * (rad + 1.52)];
                let cg = [u[0] * (rad + 2.85), u[1] * (rad + 2.85), u[2] * (rad + 2.85)];
                s.push_str(&format!("ATOM N . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", ca[0] - 1.0, ca[1], ca[2]));
                s.push_str(&format!("ATOM CA . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", ca[0], ca[1], ca[2]));
                s.push_str(&format!("ATOM CB . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cb[0], cb[1], cb[2]));
                match comp {
                    "LYS" | "ARG" => s.push_str(&format!("ATOM NZ . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", cg[0], cg[1], cg[2])),
                    "ASP" | "GLU" => s.push_str(&format!("ATOM OD1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0], cg[1], cg[2])),
                    "PHE" | "TRP" | "ILE" | "LEU" => {
                        s.push_str(&format!("ATOM CG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                        s.push_str(&format!("ATOM CD1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.2 * u[0], cg[1] + 1.2 * u[1], cg[2] + 1.2 * u[2]));
                    }
                    _ => s.push_str(&format!("ATOM OG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0], cg[1], cg[2])),
                }
                seq += 1;
            }
        }
        s.push_str("#\n");
        s
    };
    fs::write(&el_ok_p, build_el_cif(false)).expect("write elec ok");
    fs::write(&el_bad_p, build_el_cif(true)).expect("write elec bad");

    let el_ok = Command::new(bin_path())
        .args(["audit-electrostatics", el_ok_p.to_str().unwrap(), "--chain", "A", "--ro-crate", el_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-electrostatics ok");
    let el_ok_out = String::from_utf8_lossy(&el_ok.stdout);
    assert!(el_ok.status.success(), "elec ok failed: out={} err={}", el_ok_out, String::from_utf8_lossy(&el_ok.stderr));
    assert!(el_ok_out.contains("\"schema\":\"tupa.electrostatics-receipt.v1\"") && el_ok_out.contains("\"passed\":true"), "got: {}", el_ok_out);
    assert!(fs::read_to_string(&el_rc_p).expect("read elec ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let el_bad = Command::new(bin_path())
        .args(["audit-electrostatics", el_bad_p.to_str().unwrap(), "--chain", "A", "--json"])
        .output()
        .expect("audit-electrostatics bad");
    let el_bad_out = String::from_utf8_lossy(&el_bad.stdout);
    assert_eq!(el_bad.status.code(), Some(2), "inside-out hydrophobic inversion must fail closed exit 2: out={}", el_bad_out);
    assert!(el_bad_out.contains("\"passed\":false"), "got: {}", el_bad_out);

    // Wave 75 audit-stability CLI positive (alanine scan + neutral surface mutation + RO-Crate) + fail-closed destabilizing core mutation gate
    let st_rc_p = dir.join("stab_ro_crate.json");
    let st_ok = Command::new(bin_path())
        .args(["audit-stability", el_ok_p.to_str().unwrap(), "--chain", "A", "--mutation", "A:S17A", "--gate-destabilizing", "--ro-crate", st_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-stability ok");
    let st_ok_out = String::from_utf8_lossy(&st_ok.stdout);
    assert!(st_ok.status.success(), "stability ok failed: out={} err={}", st_ok_out, String::from_utf8_lossy(&st_ok.stderr));
    assert!(st_ok_out.contains("\"schema\":\"tupa.stability-receipt.v1\"") && st_ok_out.contains("\"folding_funnel_ok\":true") && st_ok_out.contains("\"passed\":true"), "got: {}", st_ok_out);
    assert!(fs::read_to_string(&st_rc_p).expect("read stab ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let st_bad = Command::new(bin_path())
        .args(["audit-stability", el_ok_p.to_str().unwrap(), "--chain", "A", "--mutation", "A:L1A", "--gate-destabilizing", "--json"])
        .output()
        .expect("audit-stability destab");
    let st_bad_out = String::from_utf8_lossy(&st_bad.stdout);
    assert_eq!(st_bad.status.code(), Some(2), "highly destabilizing core mutation must fail closed exit 2: out={}", st_bad_out);
    assert!(st_bad_out.contains("HIGHLY_DESTABILIZING") && st_bad_out.contains("\"passed\":false"), "got: {}", st_bad_out);

    // Wave 76 audit-membrane CLI positive (soluble protein passes general mode + RO-Crate) + fail-closed --require-transmembrane rejection (exit 2)
    let mem_rc_p = dir.join("mem_ro_crate.json");
    let mem_ok = Command::new(bin_path())
        .args(["audit-membrane", el_ok_p.to_str().unwrap(), "--chain", "A", "--ro-crate", mem_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-membrane ok");
    let mem_ok_out = String::from_utf8_lossy(&mem_ok.stdout);
    assert!(mem_ok.status.success(), "membrane soluble ok failed: out={} err={}", mem_ok_out, String::from_utf8_lossy(&mem_ok.stderr));
    assert!(mem_ok_out.contains("\"schema\":\"tupa.membrane-receipt.v1\"") && mem_ok_out.contains("\"membrane_class\":\"SOLUBLE\"") && mem_ok_out.contains("\"passed\":true"), "got: {}", mem_ok_out);
    assert!(fs::read_to_string(&mem_rc_p).expect("read mem ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let mem_req = Command::new(bin_path())
        .args(["audit-membrane", el_ok_p.to_str().unwrap(), "--chain", "A", "--require-transmembrane", "--json"])
        .output()
        .expect("audit-membrane require-tm");
    let mem_req_out = String::from_utf8_lossy(&mem_req.stdout);
    assert_eq!(mem_req.status.code(), Some(2), "soluble protein under --require-transmembrane must fail closed exit 2: out={}", mem_req_out);
    assert!(mem_req_out.contains("\"membrane_class\":\"SOLUBLE\"") && mem_req_out.contains("\"passed\":false"), "got: {}", mem_req_out);

    // Wave 77 audit-allostery CLI positive (small-world RIN + Sethi pathway + RO-Crate) + fail-closed invalid target endpoint (exit 2)
    let al_rc_p = dir.join("allo_ro_crate.json");
    let al_ok = Command::new(bin_path())
        .args(["audit-allostery", el_ok_p.to_str().unwrap(), "--chain", "A", "--source", "A:1", "--target", "A:40", "--ro-crate", al_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-allostery ok");
    let al_ok_out = String::from_utf8_lossy(&al_ok.stdout);
    assert!(al_ok.status.success(), "allostery ok failed: out={} err={}", al_ok_out, String::from_utf8_lossy(&al_ok.stderr));
    assert!(al_ok_out.contains("\"schema\":\"tupa.allostery-receipt.v1\"") && al_ok_out.contains("\"small_world_ok\":true") && al_ok_out.contains("\"passed\":true"), "got: {}", al_ok_out);
    assert!(fs::read_to_string(&al_rc_p).expect("read allo ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let al_bad = Command::new(bin_path())
        .args(["audit-allostery", el_ok_p.to_str().unwrap(), "--chain", "A", "--source", "A:1", "--target", "A:999", "--json"])
        .output()
        .expect("audit-allostery bad target");
    let al_bad_out = String::from_utf8_lossy(&al_bad.stdout);
    assert_eq!(al_bad.status.code(), Some(2), "missing allosteric endpoint must fail closed exit 2: out={}", al_bad_out);
    assert!(al_bad_out.contains("\"passed\":false"), "got: {}", al_bad_out);

    // Wave 78 audit-anm CLI positive (exact 6 zero modes + Brüschweiler collectivity + RO-Crate) + fail-closed --min-co10 self-identical zero-displacement gate (exit 2)
    let anm_rc_p = dir.join("anm_ro_crate.json");
    let anm_ok = Command::new(bin_path())
        .args(["audit-anm", el_ok_p.to_str().unwrap(), "--chain", "A", "--ro-crate", anm_rc_p.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-anm ok");
    let anm_ok_out = String::from_utf8_lossy(&anm_ok.stdout);
    assert!(anm_ok.status.success(), "anm ok failed: out={} err={}", anm_ok_out, String::from_utf8_lossy(&anm_ok.stderr));
    assert!(anm_ok_out.contains("\"schema\":\"tupa.anm-receipt.v1\"") && anm_ok_out.contains("\"zero_modes\":6") && anm_ok_out.contains("\"passed\":true"), "got: {}", anm_ok_out);
    assert!(fs::read_to_string(&anm_rc_p).expect("read anm ro-crate").contains("https://w3id.org/ro/crate/1.1/context"));

    let anm_bad = Command::new(bin_path())
        .args(["audit-anm", el_ok_p.to_str().unwrap(), "--chain", "A", "--target", el_ok_p.to_str().unwrap(), "--min-co10", "0.50", "--json"])
        .output()
        .expect("audit-anm min-co10 fail");
    let anm_bad_out = String::from_utf8_lossy(&anm_bad.stdout);
    assert_eq!(anm_bad.status.code(), Some(2), "zero-displacement transition under --min-co10 0.50 must fail closed exit 2: out={}", anm_bad_out);
    assert!(anm_bad_out.contains("\"transition_overlap_ok\":false") && anm_bad_out.contains("\"passed\":false"), "got: {}", anm_bad_out);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_audit_lean_project_passes_clean_lake_pkg_and_kills_leanslop_and_drift() {
    let lean_pkg = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lean");
    let ok = Command::new(bin_path())
        .args(["audit-lean-project", lean_pkg.to_str().unwrap(), "--json"])
        .output()
        .expect("audit-lean-project on repo lean/");
    let ok_out = String::from_utf8_lossy(&ok.stdout);
    assert!(ok.status.success(), "repo lean/ audit failed: out={} err={}", ok_out, String::from_utf8_lossy(&ok.stderr));
    assert!(ok_out.contains("\"schemaVersion\":\"TupaLeanProjectAuditV1\""), "got: {}", ok_out);
    assert!(ok_out.contains("\"filesScanned\":9"), "got: {}", ok_out);
    assert!(ok_out.contains("\"acceptedAsMachineVerified\":true"), "got: {}", ok_out);
    assert!(!ok_out.contains("/Users/"), "PII path leaked in JSON: {}", ok_out);

    // Negative controls: combined attribute bypass & Challenge.lean signature drift must fail closed exit 2
    let dir = std::env::temp_dir().join("tupa_cli_lean_project_neg_test");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("lean-toolchain"), "leanprover/lean4:v4.34.1\n").unwrap();
    fs::write(dir.join("Challenge.lean"), "theorem goal_id (n : Nat) : n = n := by sorry\n").unwrap();
    fs::write(dir.join("src/Sol.lean"), "theorem goal_id (n : Nat) : n = n := rfl\n").unwrap();

    let lock_pass = Command::new(bin_path())
        .args([
            "audit-lean-project",
            dir.to_str().unwrap(),
            "--challenge",
            dir.join("Challenge.lean").to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("challenge lock pass");
    let lock_pass_out = String::from_utf8_lossy(&lock_pass.stdout);
    assert!(lock_pass.status.success(), "expected pass: {}", lock_pass_out);
    assert!(lock_pass_out.contains("\"lockOk\":true"), "got: {}", lock_pass_out);

    // Mutant A: combined @[inline, implemented_by evil] bypass
    fs::write(
        dir.join("src/Sol.lean"),
        "@[inline, implemented_by evil_fn]\ndef sneak : Nat := 0\ntheorem goal_id (n : Nat) : n = n := rfl\n",
    )
    .unwrap();
    let bad_attr = Command::new(bin_path())
        .args([
            "audit-lean-project",
            dir.to_str().unwrap(),
            "--challenge",
            dir.join("Challenge.lean").to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("combined attr mutant");
    let bad_attr_out = String::from_utf8_lossy(&bad_attr.stdout);
    assert_eq!(bad_attr.status.code(), Some(2), "combined implemented_by must fail closed exit 2: {}", bad_attr_out);
    assert!(bad_attr_out.contains("@[implemented_by]"), "got: {}", bad_attr_out);

    // Mutant B: weakened hypothesis signature drift against Challenge.lean
    fs::write(
        dir.join("src/Sol.lean"),
        "theorem goal_id (n : Nat) (h : False) : n = n := False.elim h\n",
    )
    .unwrap();
    let bad_lock = Command::new(bin_path())
        .args([
            "audit-lean-project",
            dir.to_str().unwrap(),
            "--challenge",
            dir.join("Challenge.lean").to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("challenge drift mutant");
    let bad_lock_out = String::from_utf8_lossy(&bad_lock.stdout);
    assert_eq!(bad_lock.status.code(), Some(2), "challenge signature drift must fail closed exit 2: {}", bad_lock_out);
    assert!(bad_lock_out.contains("\"status\":\"REJECTED_CHALLENGE_LOCK_MISMATCH\""), "got: {}", bad_lock_out);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_short_tev_binary_aliases_flags_and_autodetect() {
    let tev = env!("CARGO_BIN_EXE_tev");

    // 1. Version & Help via 3-letter `tev` binary
    let ver = Command::new(tev).arg("-V").output().expect("tev -V");
    assert!(ver.status.success());
    let ver_out = String::from_utf8_lossy(&ver.stdout);
    assert!(ver_out.contains(env!("CARGO_PKG_VERSION")), "got: {}", ver_out);
    assert!(ver_out.contains("tev"), "got: {}", ver_out);

    let help = Command::new(tev).arg("--help").output().expect("tev --help");
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains("tev check"), "got: {}", help_out);

    // 2. `tev check -j` == `verify-verifiers --json` (30/30 engines, 537/537 mutants)
    let chk = Command::new(tev).args(["check", "-j"]).output().expect("tev check -j");
    assert!(chk.status.success(), "tev check -j failed: {}", String::from_utf8_lossy(&chk.stderr));
    let chk_out = String::from_utf8_lossy(&chk.stdout);
    assert!(chk_out.contains("\"allVerifiersOk\":true"), "got: {}", chk_out);
    assert!(chk_out.contains("\"verifiersPassed\":30"), "got: {}", chk_out);
    assert!(chk_out.contains("\"mutantsKilled\":537"), "got: {}", chk_out);

    // 3. `tev earth -j` == `prove-humanity --json`
    let earth = Command::new(tev).args(["earth", "-j"]).output().expect("tev earth -j");
    assert!(earth.status.success());
    let earth_out = String::from_utf8_lossy(&earth.stdout);
    assert!(earth_out.contains("\"invariantsPassed\":18"), "got: {}", earth_out);

    // 4. Smart directory & .lean auto-detection + short `-c` / `-j` flags
    let dir = std::env::temp_dir().join(format!("tev_short_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("lean-toolchain"), "leanprover/lean4:v4.34.1\n").unwrap();
    fs::write(dir.join("Challenge.lean"), "theorem ok_id (n : Nat) : n = n := sorry\n").unwrap();
    fs::write(dir.join("src/Main.lean"), "theorem ok_id (n : Nat) : n = n := rfl\n").unwrap();

    // Auto-detect directory (no subcommand!) + `-c` + `-j`
    let dir_auto = Command::new(tev)
        .args([dir.to_str().unwrap(), "-c", dir.join("Challenge.lean").to_str().unwrap(), "-j"])
        .output()
        .expect("tev <dir> -c -j");
    assert!(dir_auto.status.success(), "auto dir failed: {}", String::from_utf8_lossy(&dir_auto.stdout));
    let dir_auto_out = String::from_utf8_lossy(&dir_auto.stdout);
    assert!(dir_auto_out.contains("\"ok\":true"), "got: {}", dir_auto_out);

    // `tev lean <dir> -c <Challenge.lean> -j`
    let lean_dir = Command::new(tev)
        .args(["lean", dir.to_str().unwrap(), "-c", dir.join("Challenge.lean").to_str().unwrap(), "-j"])
        .output()
        .expect("tev lean <dir>");
    assert!(lean_dir.status.success());

    // Auto-detect `.lean` file with planted cheat -> fails closed exit 2
    let bad_lean = dir.join("Cheat.lean");
    fs::write(&bad_lean, "@[inline, implemented_by evil]\ntheorem sneak : True := trivial\n").unwrap();
    let lean_auto = Command::new(tev)
        .args([bad_lean.to_str().unwrap(), "-j"])
        .output()
        .expect("tev <file.lean> -j");
    assert_eq!(lean_auto.status.code(), Some(2), "planted .lean cheat must fail closed exit 2");

    // 5. Smart `.cif` auto-detect and `tev bio` alias
    let cif_path = dir.join("mini.cif");
    fs::write(&cif_path, format_complex_cif("mini", 6.2)).unwrap();
    let bio_auto = Command::new(tev)
        .args([cif_path.to_str().unwrap(), "-j"])
        .output()
        .expect("tev <file.cif> -j");
    assert!(bio_auto.status.success(), "auto cif failed: {}", String::from_utf8_lossy(&bio_auto.stdout));
    let bio_alias = Command::new(tev)
        .args(["bio", cif_path.to_str().unwrap(), "-j"])
        .output()
        .expect("tev bio <file.cif> -j");
    assert!(bio_alias.status.success(), "tev bio failed: {}", String::from_utf8_lossy(&bio_alias.stdout));

    // 6. `tev pulse -j` == `audit-physics-2026 --json` (6 pillars, 18/18 mutants, 0/6 CMI lock) + `tev status -j`
    let pulse = Command::new(tev).args(["pulse", "-j"]).output().expect("tev pulse -j");
    assert!(pulse.status.success(), "tev pulse -j failed: {}", String::from_utf8_lossy(&pulse.stderr));
    let pulse_out = String::from_utf8_lossy(&pulse.stdout);
    assert!(pulse_out.contains("\"allOk\":true"), "got: {}", pulse_out);
    assert!(pulse_out.contains("\"pillarsPassed\":6"), "got: {}", pulse_out);
    assert!(pulse_out.contains("\"mutantsKilled\":18"), "got: {}", pulse_out);
    assert!(pulse_out.contains("2607.12047"), "got: {}", pulse_out);
    assert!(pulse_out.contains("2609.01342"), "got: {}", pulse_out);
    assert!(pulse_out.contains("2603.23786"), "got: {}", pulse_out);

    let st = Command::new(tev).args(["status", "-j"]).output().expect("tev status -j");
    assert!(st.status.success(), "tev status -j failed: {}", String::from_utf8_lossy(&st.stderr));
    let st_out = String::from_utf8_lossy(&st.stdout);
    assert!(st_out.contains("\"enginesPassed\":30") && st_out.contains("\"mutantsKilled\":537"), "got: {}", st_out);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_contraponto_ascii_banner_and_tev_why() {
    let tev = env!("CARGO_BIN_EXE_tev");

    // 1. `tev why` renders the 180-deg symmetric Contraponto emblem + plain-English guide without truncations
    let why = Command::new(tev).arg("why").output().expect("tev why");
    assert!(why.status.success(), "tev why failed: {}", String::from_utf8_lossy(&why.stderr));
    let why_out = String::from_utf8_lossy(&why.stdout);
    assert!(why_out.contains("▄▄█▀▀▀▀"), "missing Contraponto upper ribbon: {}", why_out);
    assert!(why_out.contains("▄▄▄▄█▀▀"), "missing Contraponto 180-deg lower ribbon: {}", why_out);
    assert!(why_out.contains("▀█▄▄  ▄██▀▀"), "missing Contraponto central waist: {}", why_out);
    assert!(why_out.contains("5 REASONS PEOPLE TRUST & ENJOY USING `tev`"), "got: {}", why_out);
    assert!(why_out.contains("HOW OPEN DISCOVERY, ADVERSARIAL TESTING & PLAIN-ENGLISH PROOFS WORK"), "got: {}", why_out);
    assert!(why_out.contains("537/537 Fake Cheats Caught"), "got: {}", why_out);
    assert!(!why_out.contains('…'), "unexpected truncation in tev why:\n{}", why_out);

    // 2. `--no-banner` suppresses the Contraponto ASCII emblem cleanly while keeping the report card
    let why_nobanner = Command::new(tev)
        .args(["about", "--no-banner"])
        .output()
        .expect("tev about --no-banner");
    assert!(why_nobanner.status.success());
    let nb_out = String::from_utf8_lossy(&why_nobanner.stdout);
    assert!(!nb_out.contains("▄▄█▀▀▀▀"), "banner should be hidden with --no-banner: {}", nb_out);
    assert!(nb_out.contains("5 REASONS PEOPLE TRUST & ENJOY USING `tev`"), "got: {}", nb_out);

    // 3. `tev why -j` emits clean machine-readable JSON without any ASCII banner pollution
    let why_json = Command::new(tev).args(["why", "-j"]).output().expect("tev why -j");
    assert!(why_json.status.success());
    let wj_out = String::from_utf8_lossy(&why_json.stdout);
    assert!(wj_out.trim_start().starts_with('{'), "JSON polluted by banner: {}", wj_out);
    assert!(wj_out.contains("\"schema\":\"TupaWhyGoodAndSynergyV1\""), "got: {}", wj_out);
    assert!(wj_out.contains("\"brandEmblem\":\"Contraponto-180deg-Mobius\""), "got: {}", wj_out);
    assert!(wj_out.contains("\"enginesPassed\":30"), "got: {}", wj_out);
    assert!(wj_out.contains("\"mutantsKilled\":537"), "got: {}", wj_out);
    assert!(wj_out.contains("\"wasmExports\":82"), "got: {}", wj_out);
    assert!(wj_out.contains("\"lean4ZeroMathlibTheorems\":300"), "got: {}", wj_out);
    assert!(wj_out.contains("\"externalCrates\":0"), "got: {}", wj_out);
    assert!(wj_out.contains("\"peacefulOnly\":true"), "got: {}", wj_out);
}

#[test]
fn test_tev_af3_kinome_afdb_v6_and_ipsae2_bundle_cli() {
    let tev = env!("CARGO_BIN_EXE_tev");

    // 1. Default `tev af3` human & JSON ecosystem audit (16/16 mutants, zero truncations)
    let af_human = Command::new(tev).arg("af3").output().expect("tev af3");
    assert!(af_human.status.success(), "tev af3 failed: {}", String::from_utf8_lossy(&af_human.stderr));
    let af_h_out = String::from_utf8_lossy(&af_human.stdout);
    assert!(af_h_out.contains("AlphaFold 3 v3.0.5"), "got: {}", af_h_out);
    assert!(af_h_out.contains("AlphaFold Kinome"), "got: {}", af_h_out);
    assert!(af_h_out.contains("16/16 cheats caught"), "got: {}", af_h_out);
    assert!(!af_h_out.contains('…'), "unexpected truncation in tev af3:\n{}", af_h_out);

    let af_json = Command::new(tev).args(["af3", "-j"]).output().expect("tev af3 -j");
    assert!(af_json.status.success());
    let af_j_out = String::from_utf8_lossy(&af_json.stdout);
    assert!(af_j_out.contains("\"schema\":\"TupaAlphaFoldNextEcosystemV1\""), "got: {}", af_j_out);
    assert!(af_j_out.contains("\"mutantsKilled\":16"), "got: {}", af_j_out);
    assert!(af_j_out.contains("\"disorderedTailIpsaeRescued\":true"), "got: {}", af_j_out);

    // 2. Real file bundle audit: 3D covalent `.cif` + AF3 input JSON + summary JSON + PAE JSON + AF-Kinome JSON
    let dir = std::env::temp_dir().join(format!("tev_af3_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let cif_p = dir.join("cov_model.cif");
    let in_p = dir.join("fold_input.json");
    let sum_p = dir.join("summary.json");
    let pae_p = dir.join("confidences.json");
    let kin_p = dir.join("kinome_site.json");
    let tyr_p = dir.join("kinome_tyr_bad.json");

    fs::write(
        &cif_p,
        "data_COV\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.type_symbol\n_atom_site.pdbx_PDB_model_num\nATOM CA A 1 0.0 0.0 0.0 C 1\nATOM SG A 2 3.8 1.8 0.0 S 1\nHETATM C1 L 1 3.8 3.6 0.0 C 1\n#\n",
    )
    .unwrap();
    fs::write(
        &in_p,
        r#"{"name":"Test_AF3","dialect":"alphafold3","version":2,"sequences":[{"protein":{"id":"A","sequence":"MC"}},{"ligand":{"id":"L","smiles":"C=CC(=O)N"}}],"bondedAtomPairs":[[["A",2,"SG"],["L",1,"C1"]]]}"#,
    )
    .unwrap();
    fs::write(
        &sum_p,
        r#"{"ptm":0.85,"iptm":0.80,"fraction_disordered":0.10,"has_clash":false,"ranking_score":0.86}"#,
    )
    .unwrap();
    fs::write(
        &pae_p,
        r#"{"token_chain_ids":["A","A","L"],"ligand_chain_ids":["L"],"pae":[[0.2,0.8,1.4],[0.8,0.2,1.1],[1.3,1.0,0.2]]}"#,
    )
    .unwrap();
    fs::write(
        &kin_p,
        r#"{"organism":"human","uniprot_id":"O00267","site_1idx":2,"residue":"S","sequence":"MS","p_top1":0.88,"etd10":0.93,"confidence_tier":"very high"}"#,
    )
    .unwrap();
    fs::write(
        &tyr_p,
        r#"{"organism":"human","uniprot_id":"O00267","site_1idx":2,"residue":"Y","sequence":"MY","p_top1":0.88,"etd10":0.93,"confidence_tier":"very high"}"#,
    )
    .unwrap();

    let bundle_ok = Command::new(tev)
        .args([
            "af3",
            cif_p.to_str().unwrap(),
            "-i",
            in_p.to_str().unwrap(),
            "--summary",
            sum_p.to_str().unwrap(),
            "-p",
            pae_p.to_str().unwrap(),
            "-k",
            kin_p.to_str().unwrap(),
            "-j",
        ])
        .output()
        .expect("tev af3 bundle ok");
    assert!(bundle_ok.status.success(), "bundle failed: {}", String::from_utf8_lossy(&bundle_ok.stdout));
    let b_out = String::from_utf8_lossy(&bundle_ok.stdout);
    assert!(b_out.contains("\"passed\":true"), "got: {}", b_out);
    assert!(b_out.contains("\"verifiedCovalentBonds\":1"), "got: {}", b_out);

    // Commercial firewall must reject AF3 non-commercial input with exit code 2
    let comm_bad = Command::new(tev)
        .args(["af3", in_p.to_str().unwrap(), "--commercial", "-j"])
        .output()
        .expect("commercial firewall");
    assert_eq!(comm_bad.status.code(), Some(2), "commercial AF3 must fail closed exit 2");

    // `tev kinome` auto-detects Kinome JSON and rejects pTyr (`Y`) with exit code 2
    let tyr_bad = Command::new(tev)
        .args(["kinome", tyr_p.to_str().unwrap(), "-j"])
        .output()
        .expect("kinome pTyr abstain");
    assert_eq!(tyr_bad.status.code(), Some(2), "AlphaFold Kinome pTyr must fail closed exit 2");

    // 3. `tev explain` zero-flag sibling auto-discovery + biological & 3D biophysics dossier (human & JSON)
    let sub = dir.join("afdb_auto");
    fs::create_dir_all(&sub).unwrap();
    let auto_cif = sub.join("AF-P9WGR1-F1-model_v6.cif");
    let auto_meta = sub.join("AF-P9WGR1-F1-metadata.json");
    let auto_pae = sub.join("AF-P9WGR1-F1-predicted_aligned_error_v6.json");

    let mut helix_cif = String::from(
        "data_AF-P9WGR1-F1\n_entry.id AF-P9WGR1-F1\n_ma_qa_metric_global.metric_value 94.19\nloop_\n\
         _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
         _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
         _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
         _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
         _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
    );
    for k in 0..24usize {
        let a = (k as f64) * 1.745329;
        let z = (k as f64) * 1.50;
        let ca = [2.30 * a.cos(), 2.30 * a.sin(), z];
        let n = [2.15 * (a - 0.45).cos(), 2.15 * (a - 0.45).sin(), z - 0.55];
        let c = [2.15 * (a + 0.45).cos(), 2.15 * (a + 0.45).sin(), z + 0.55];
        let o = [2.35 * (a + 0.55).cos(), 2.35 * (a + 0.55).sin(), z + 1.65];
        let seq = k + 1;
        helix_cif.push_str(&format!(
            "ATOM N  . ALA A {seq} {:.3} {:.3} {:.3} 1.00 94.50 N {seq} A 1\n\
             ATOM CA . ALA A {seq} {:.3} {:.3} {:.3} 1.00 94.50 C {seq} A 1\n\
             ATOM C  . ALA A {seq} {:.3} {:.3} {:.3} 1.00 94.50 C {seq} A 1\n\
             ATOM O  . ALA A {seq} {:.3} {:.3} {:.3} 1.00 94.50 O {seq} A 1\n",
            n[0], n[1], n[2], ca[0], ca[1], ca[2], c[0], c[1], c[2], o[0], o[1], o[2]
        ));
    }
    helix_cif.push_str("#\n");
    fs::write(&auto_cif, helix_cif).unwrap();
    fs::write(
        &auto_meta,
        r#"{"modelEntityId":"AF-P9WGR1-F1","latestVersion":6,"sequenceStart":1,"sequenceEnd":24,"globalMetricValue":94.19,"fractionPlddtVeryHigh":0.836,"fractionPlddtConfident":0.13,"fractionPlddtLow":0.033,"fractionPlddtVeryLow":0.0,"isUniProtReviewed":true,"gene":"inhA","uniprotAccession":"P9WGR1","uniprotId":"INHA_MYCTU","uniprotDescription":"Enoyl-[acyl-carrier-protein] reductase [NADH]","taxId":83332,"organismScientificName":"Mycobacterium tuberculosis"}"#,
    )
    .unwrap();
    let mut pae_rows = Vec::new();
    for r in 0..24 {
        let mut cells = Vec::new();
        for c in 0..24 {
            cells.push(if r == c { "0.2" } else { "0.65" });
        }
        pae_rows.push(format!("[{}]", cells.join(",")));
    }
    fs::write(
        &auto_pae,
        format!("[{{\"predicted_aligned_error\":[{}]}}]", pae_rows.join(",")),
    )
    .unwrap();

    let exp_h = Command::new(tev)
        .args(["explain", auto_cif.to_str().unwrap()])
        .output()
        .expect("tev explain human");
    let exp_h_out = String::from_utf8_lossy(&exp_h.stdout);
    assert!(
        exp_h.status.success(),
        "tev explain failed: out={} err={}",
        exp_h_out,
        String::from_utf8_lossy(&exp_h.stderr)
    );
    assert!(exp_h_out.contains("1. BIOLOGICAL IDENTITY & ROLE"), "got:\n{}", exp_h_out);
    assert!(exp_h_out.contains("Enoyl-[acyl-carrier-protein] reductase [NADH]"), "got:\n{}", exp_h_out);
    assert!(exp_h_out.contains("inhA") && exp_h_out.contains("P9WGR1"), "got:\n{}", exp_h_out);
    assert!(exp_h_out.contains("2. ALPHAFOLD CONFIDENCE (pLDDT) & PAE / ipSAE2 RIGIDITY"), "got:\n{}", exp_h_out);
    assert!(exp_h_out.contains("PAE Rigid Domains") && exp_h_out.contains("D1 A:1-24"), "got:\n{}", exp_h_out);
    assert!(exp_h_out.contains("3. 3D FOLD, DRUGGABLE POCKETS & ALLOSTERIC HOTSPOTS"), "got:\n{}", exp_h_out);
    assert!(exp_h_out.contains("4. PLAIN-ENGLISH TAKEAWAY"), "got:\n{}", exp_h_out);
    assert!(!exp_h_out.contains('…'), "unexpected truncation in tev explain:\n{}", exp_h_out);

    let exp_j = Command::new(tev)
        .args(["dossier", auto_cif.to_str().unwrap(), "-j"])
        .output()
        .expect("tev dossier -j");
    assert!(exp_j.status.success());
    let exp_j_out = String::from_utf8_lossy(&exp_j.stdout);
    assert!(exp_j_out.contains("\"uniprotAccession\":\"P9WGR1\""), "got: {}", exp_j_out);
    assert!(exp_j_out.contains("\"gene\":\"inhA\""), "got: {}", exp_j_out);
    assert!(exp_j_out.contains("\"paeRigidDomains\":[{\"domainIdx\":1,\"chain\":\"A\",\"start1Idx\":1,\"end1Idx\":24,"), "got: {}", exp_j_out);
    assert!(exp_j_out.contains("\"disulfideBonds\":[]") && exp_j_out.contains("\"catalyticMotifs3d\":[]"), "got: {}", exp_j_out);
    assert!(exp_j_out.contains("\"autoSiblingsLoaded\":[\"AF-P9WGR1-F1-metadata.json\",\"AF-P9WGR1-F1-predicted_aligned_error_v6.json\"]"), "got: {}", exp_j_out);
    assert!(exp_j_out.contains("\"biophysicsDossier\":{"), "got: {}", exp_j_out);

    // 4. Two-domain PAE hinge partitioning + disulfide bridge & 3D Cys-His-Asn catalytic triad detection
    let dom2_dir = dir.join("afdb_2dom");
    fs::create_dir_all(&dom2_dir).unwrap();
    let dom2_cif = dom2_dir.join("AF-TEST2D-F1-model_v6.cif");
    let dom2_pae = dom2_dir.join("AF-TEST2D-F1-predicted_aligned_error_v6.json");
    let mut c2 = String::from(
        "data_AF-TEST2D-F1\n_entry.id AF-TEST2D-F1\n_ma_qa_metric_global.metric_value 92.40\nloop_\n\
         _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_comp_id\n\
         _atom_site.label_asym_id\n_atom_site.label_seq_id\n\
         _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
         _atom_site.B_iso_or_equiv\n_atom_site.type_symbol\n_atom_site.pdbx_PDB_model_num\n",
    );
    // Pack 50 compact CA residues within 10 A sphere around origin so active site is buried (>= 12 CA neighbors)
    for k in 0..50usize {
        let seq = k + 1;
        let gx = ((k % 5) as f64 - 2.0) * 3.85;
        let gy = (((k / 5) % 5) as f64 - 2.0) * 3.85;
        let gz = ((k / 25) as f64) * 3.85 - 2.0;
        let comp = match seq {
            6 => "CYS",
            14 => "CYS",
            22 => "CYS",
            31 => "HIS",
            40 => "ASN",
            _ => "ALA",
        };
        c2.push_str(&format!(
            "ATOM CA {comp} A {seq} {:.3} {:.3} {:.3} 93.0 C 1\n",
            gx, gy, gz
        ));
    }
    // Add disulfide pair CYS6(SG) <-> CYS14(SG) at 2.04 A, plus catalytic triad CYS22(SG) - HIS31(ND1/NE2) - ASN40(OD1)
    c2.push_str(
        "ATOM SG  CYS A 6  12.000  0.000  0.000 94.0 S 1\n\
         ATOM SG  CYS A 14 14.040  0.000  0.000 94.0 S 1\n\
         ATOM SG  CYS A 22  0.000 12.000  0.000 95.0 S 1\n\
         ATOM ND1 HIS A 31  0.000 15.300  0.000 95.0 N 1\n\
         ATOM NE2 HIS A 31  0.000 17.400  0.000 95.0 N 1\n\
         ATOM OD1 ASN A 40  0.000 20.250  0.000 95.0 O 1\n#\n",
    );
    fs::write(&dom2_cif, c2).unwrap();

    // 50x50 PAE with Domain 1 = 1..22 (PAE 1.2 A), flexible hinge = 23..28 (PAE 22 A), Domain 2 = 29..50 (PAE 1.3 A)
    let mut rows2 = Vec::new();
    for r in 0..50usize {
        let mut cells = Vec::new();
        for c in 0..50usize {
            let v = if r == c {
                0.2
            } else if r < 22 && c < 22 {
                0.60
            } else if r >= 28 && c >= 28 {
                0.65
            } else {
                22.0
            };
            cells.push(format!("{v:.2}"));
        }
        rows2.push(format!("[{}]", cells.join(",")));
    }
    fs::write(
        &dom2_pae,
        format!("[{{\"predicted_aligned_error\":[{}]}}]", rows2.join(",")),
    )
    .unwrap();

    let exp2 = Command::new(tev)
        .args(["explain", dom2_cif.to_str().unwrap(), "-j"])
        .output()
        .expect("tev explain 2dom json");
    let exp2_out = String::from_utf8_lossy(&exp2.stdout);
    assert!(exp2.status.success(), "2dom explain failed: {}", exp2_out);
    assert!(
        exp2_out.contains("\"domainIdx\":1,\"chain\":\"A\",\"start1Idx\":1,\"end1Idx\":22")
            && exp2_out.contains("\"domainIdx\":2,\"chain\":\"A\",\"start1Idx\":29,\"end1Idx\":50"),
        "expected 2 PAE rigid domains, got: {}",
        exp2_out
    );
    assert!(
        exp2_out.contains("\"A:CYS6-CYS14 (2.04 A)\""),
        "expected disulfide CYS6-CYS14, got: {}",
        exp2_out
    );
    assert!(
        exp2_out.contains("Cys-protease triad A:CYS22-HIS31-ASN40 (3.30/2.85 A)"),
        "expected 3D Cys-His-Asn triad without false positive on disulfide CYS6/14, got: {}",
        exp2_out
    );

    // 5. `--crop D1` / `--crop A:29-50 --write-cropped <out.cif>` domain slicer + altLoc co-conformer hygiene
    let cropped_out = dom2_dir.join("cropped_d2.cif");
    let crop_cmd = Command::new(tev)
        .args([
            "explain",
            dom2_cif.to_str().unwrap(),
            "--crop",
            "D2",
            "--write-cropped",
            cropped_out.to_str().unwrap(),
            "-j",
        ])
        .output()
        .expect("tev explain --crop D2");
    let crop_stdout = String::from_utf8_lossy(&crop_cmd.stdout);
    assert!(crop_cmd.status.success(), "--crop D2 failed: {}", crop_stdout);
    assert!(
        crop_stdout.contains("\"residuesInspected\":22")
            && crop_stdout.contains("\"paeTokens\":22")
            && crop_stdout.contains("\"cropApplied\":\"D2(A:29-50) (22/50 residues)\""),
        "unexpected --crop D2 receipt: {}",
        crop_stdout
    );
    assert!(cropped_out.exists(), "expected --write-cropped file to be created");

    // Mutually exclusive crystallographic altLoc A vs altLoc B must NOT trigger false SILENT_3D_STERIC_CLASH
    let altloc_cif = dom2_dir.join("altloc_clean.cif");
    fs::write(
        &altloc_cif,
        "data_ALTLOC\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.type_symbol\n_atom_site.pdbx_PDB_model_num\n\
         ATOM CA  . LEU A 1 0.000 0.000 0.000 20.0 C 1\n\
         ATOM CD1 A LEU A 1 1.500 0.000 0.000 20.0 C 1\n\
         ATOM CD1 B LEU A 1 0.000 1.500 0.000 20.0 C 1\n\
         ATOM CA  . TYR A 5 4.500 0.000 0.000 20.0 C 1\n\
         ATOM OH  B TYR A 5 2.400 0.100 0.000 20.0 O 1\n\
         HETATM O . HOH A 99 0.200 1.550 0.000 30.0 O 1\n#\n",
    )
    .unwrap();
    let alt_ok = Command::new(tev)
        .args(["explain", altloc_cif.to_str().unwrap(), "-j"])
        .output()
        .expect("altloc explain");
    let alt_out = String::from_utf8_lossy(&alt_ok.stdout);
    assert!(
        alt_ok.status.success()
            && alt_out.contains("\"nonbondedSevereClashes\":0")
            && alt_out.contains("\"residuesInspected\":2"),
        "expected altLoc A vs B + HOH to pass cleanly with 2 polymer residues, got: {}",
        alt_out
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_cli_knowledge_zero_out_of_scope_and_20_covenant_mutants() {
    let tev = bin_path();
    let human = Command::new(tev)
        .args(["knowledge", "--no-color"])
        .output()
        .expect("tev knowledge");
    let h_out = String::from_utf8_lossy(&human.stdout);
    assert!(human.status.success(), "tev knowledge failed: {}", h_out);
    assert!(
        h_out.contains("27/27 disciplines in-scope · 0 OUT-OF-SCOPE"),
        "got:\n{}",
        h_out
    );
    assert!(
        h_out.contains("20/20 traps (S_Mayo=1.0000)"),
        "got:\n{}",
        h_out
    );
    assert!(
        !h_out.contains('…'),
        "unexpected ellipsis truncation in tev knowledge:\n{}",
        h_out
    );

    let js = Command::new(tev)
        .args(["omni", "-j"])
        .output()
        .expect("tev omni -j");
    let j_out = String::from_utf8_lossy(&js.stdout);
    assert!(js.status.success(), "tev omni -j failed: {}", j_out);
    assert!(
        j_out.contains("\"schema\":\"TupaAllKnowledgeAtlasReceiptV1\"")
            && j_out.contains("\"zeroDisciplinesOutOfScope\":true")
            && j_out.contains("\"disciplinesInScope\":27")
            && j_out.contains("\"disciplinesOutOfScope\":0")
            && j_out.contains("\"mutantsKilled\":20")
            && j_out.contains("\"openCmiSolvedByLx8\":0")
            && j_out.contains("\"open155ConjecturesClosed\":0"),
        "unexpected JSON receipt: {}",
        j_out
    );
}

#[test]
fn test_cli_bioacoustics_wav_autodetect_and_offline_6lang_pwa_export() {
    let tev = bin_path();
    let dir = std::env::temp_dir().join(format!("tupa_cli_bio_pwa_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");

    // 1. Uirapuru-Bioacoustics 12-mutant severe-testing battery
    let forest = Command::new(tev)
        .args(["forest", "--no-color"])
        .output()
        .expect("tev forest");
    let f_out = String::from_utf8_lossy(&forest.stdout);
    assert!(forest.status.success(), "tev forest failed:\n{}", f_out);
    assert!(
        f_out.contains("12/12 traps (S_Mayo=1.0000)")
            && f_out.contains("rain_false_alarm_free=true")
            && !f_out.contains('…'),
        "unexpected tev forest output:\n{}",
        f_out
    );

    // 2. Direct `.wav` file auto-detection: healthy dawn chorus passes exit 0; 2-stroke chainsaw fails closed exit 2
    let chorus_wav = dir.join("uirapuru_chorus.wav");
    let saw_wav = dir.join("illegal_chainsaw.wav");
    fs::write(
        &chorus_wav,
        tupa_epistemic_verifier::synthesize_healthy_uirapuru_dawn_chorus_wav(),
    )
    .unwrap();
    fs::write(
        &saw_wav,
        tupa_epistemic_verifier::synthesize_chainsaw_intrusion_wav(),
    )
    .unwrap();

    let ok_wav = Command::new(tev)
        .args([chorus_wav.to_str().unwrap(), "-j"])
        .output()
        .expect("tev chorus.wav -j");
    let ok_wav_out = String::from_utf8_lossy(&ok_wav.stdout);
    assert!(ok_wav.status.success(), "healthy wav failed: {}", ok_wav_out);
    assert!(
        ok_wav_out.contains("\"classification\":\"HEALTHY_BIOPHONY_SOUNDSCAPE\"")
            && ok_wav_out.contains("\"chainsawAlert\":false"),
        "got: {}",
        ok_wav_out
    );

    let bad_wav = Command::new(tev)
        .args([saw_wav.to_str().unwrap(), "-j"])
        .output()
        .expect("tev chainsaw.wav -j");
    let bad_wav_out = String::from_utf8_lossy(&bad_wav.stdout);
    assert_eq!(
        bad_wav.status.code(),
        Some(2),
        "chainsaw intrusion wav must exit 2: {}",
        bad_wav_out
    );
    assert!(
        bad_wav_out.contains("\"classification\":\"ILLEGAL_LOGGING_CHAINSAW_ALERT\"")
            && bad_wav_out.contains("\"chainsawAlert\":true"),
        "got: {}",
        bad_wav_out
    );

    // 3. Offline 6-Language Science & Mother-Tongue PWA audit + `--export`
    let pwa_out_dir = dir.join("pwa_school_pack");
    let pwa_cmd = Command::new(tev)
        .args(["pwa", "--export", pwa_out_dir.to_str().unwrap(), "--no-color"])
        .output()
        .expect("tev pwa --export");
    let pwa_txt = String::from_utf8_lossy(&pwa_cmd.stdout);
    assert!(pwa_cmd.status.success(), "tev pwa failed:\n{}", pwa_txt);
    assert!(
        pwa_txt.contains("18/18 traps (S_Mayo=1.0000)")
            && pwa_txt.contains("Nheengatu/Tupi-Guarani")
            && !pwa_txt.contains('…'),
        "unexpected tev pwa output:\n{}",
        pwa_txt
    );
    assert!(pwa_out_dir.join("index.html").exists());
    assert!(pwa_out_dir.join("sw.js").exists());
    assert!(pwa_out_dir.join("manifest.webmanifest").exists());

    // 4. Cross-Science & Algorithmic De-Biasing CLI (`tev bias` & `tev bias -j`)
    let bias_cmd = Command::new(tev)
        .args(["bias", "--no-color"])
        .output()
        .expect("tev bias");
    let bias_txt = String::from_utf8_lossy(&bias_cmd.stdout);
    assert!(bias_cmd.status.success(), "tev bias failed:\n{}", bias_txt);
    assert!(
        bias_txt.contains("6/6 pillars · 18/18 traps")
            && !bias_txt.contains('…'),
        "unexpected tev bias output:\n{}",
        bias_txt
    );

    // 5. WMO EW4All 3f+1 Dam, Landslide, ACI Flash-Flood & NRW Water-Grid CLI + CARE/Nagoya RO-Crate
    let dam_cmd = Command::new(tev)
        .args(["dam", "--no-color"])
        .output()
        .expect("tev dam");
    let dam_txt = String::from_utf8_lossy(&dam_cmd.stdout);
    assert!(dam_cmd.status.success(), "tev dam failed:\n{}", dam_txt);
    assert!(
        dam_txt.contains("14/14 traps") && !dam_txt.contains('…'),
        "unexpected tev dam output:\n{}",
        dam_txt
    );

    let sample_dsi = dir.join("tapajos_flora.json");
    fs::write(&sample_dsi, "{\"taxon\":\"Carapa guianensis\"}\n").unwrap();
    let bad_roc = Command::new(tev)
        .args(["ro-crate", sample_dsi.to_str().unwrap(), "--indigenous-dsi"])
        .output()
        .expect("ro-crate fail-closed");
    assert_eq!(bad_roc.status.code(), Some(2), "missing CARE/Nagoya must exit 2");

    let ok_roc = Command::new(tev)
        .args([
            "ro-crate",
            sample_dsi.to_str().unwrap(),
            "--indigenous-dsi",
            "--care-authority",
            "Tapajos Community Council",
            "--tk-label",
            "TK-Attribution",
            "--nagoya-pic-mat",
            "SISGEN-2026-0041",
        ])
        .output()
        .expect("ro-crate CARE/Nagoya pass");
    assert!(ok_roc.status.success());
    assert!(String::from_utf8_lossy(&ok_roc.stdout).contains("#care-nagoya-sovereignty-covenant"));

    // 6. Cold-Chain-Free CRISPR, Aflatoxin B1 Grain Storage & Solar Green NH3 (`tev agro`) + Field JSON CLI (`tev agro/bias/pad <file.json>`)
    let agro_cmd = Command::new(tev)
        .args(["agro", "--no-color"])
        .output()
        .expect("tev agro");
    let agro_txt = String::from_utf8_lossy(&agro_cmd.stdout);
    assert!(agro_cmd.status.success(), "tev agro failed:\n{}", agro_txt);
    assert!(
        agro_txt.contains("14/14 traps") && !agro_txt.contains('…'),
        "unexpected tev agro output:\n{}",
        agro_txt
    );

    let wet_silo = dir.join("wet_maize_silo.json");
    fs::write(&wet_silo, r#"{"siteLabel":"wet-silo","grainMoisturePct":17.5,"aflatoxinB1UgKg":14.0}"#).unwrap();
    let bad_agro = Command::new(tev)
        .args(["agro", wet_silo.to_str().unwrap(), "-j"])
        .output()
        .expect("tev agro wet_silo.json");
    assert_eq!(bad_agro.status.code(), Some(2), "wet Aflatoxin silo must exit 2");
    assert!(String::from_utf8_lossy(&bad_agro.stdout).contains("QUARANTINE_AFLATOXIN_B1_GRAIN_HAZARD"));

    let simpson_study = dir.join("simpson_study.json");
    fs::write(&simpson_study, r#"{"studyName":"Pooled Paradox","strata":[{"treatedSuccesses":261,"treatedTotal":290,"controlSuccesses":95,"controlTotal":100,"minCapabilityFloorBps":4000},{"treatedSuccesses":51,"treatedTotal":110,"controlSuccesses":185,"controlTotal":300,"minCapabilityFloorBps":4000}]}"#).unwrap();
    let bad_bias = Command::new(tev)
        .args(["bias", simpson_study.to_str().unwrap(), "-j"])
        .output()
        .expect("tev bias simpson_study.json");
    assert_eq!(bad_bias.status.code(), Some(2), "Simpson's Paradox JSON study must exit 2");
    assert!(String::from_utf8_lossy(&bad_bias.stdout).contains("\"simpsonsParadoxDetected\":true"));

    // Authentic PAD medicine card normalized from 2.5x bright sun camera exposure via black/white fiducial patches!
    let pad_ok = dir.join("pad_artemether_ok.json");
    fs::write(&pad_ok, r#"{"medicineName":"Artemether-Lumefantrine","statedDoseMg":120,"calibrationIntercept":8.0,"calibrationSlopePerMg":1.5,"fiducialBlackRef":20,"fiducialWhiteRef":260,"replicateIntensities":[208,209,207,208],"barcodeLaneCosine":0.985}"#).unwrap();
    let pad_ok_cmd = Command::new(tev)
        .args(["pad", pad_ok.to_str().unwrap(), "-j"])
        .output()
        .expect("tev pad ok");
    let pad_ok_out = String::from_utf8_lossy(&pad_ok_cmd.stdout);
    assert!(pad_ok_cmd.status.success(), "authentic fiducial PAD failed: {}", pad_ok_out);
    assert!(pad_ok_out.contains("\"classification\":\"AUTHENTIC_USP_90_110_PASS\""), "got: {}", pad_ok_out);

    let pad_fake = dir.join("pad_fake_chalk.json");
    fs::write(&pad_fake, r#"{"medicineName":"Counterfeit Chalk","statedDoseMg":120,"replicateIntensities":[14,15,13],"barcodeLaneCosine":0.34}"#).unwrap();
    let pad_bad_cmd = Command::new(tev)
        .args(["pad", pad_fake.to_str().unwrap(), "-j"])
        .output()
        .expect("tev pad fake");
    assert_eq!(pad_bad_cmd.status.code(), Some(2), "falsified PAD medicine card must exit 2");
    assert!(String::from_utf8_lossy(&pad_bad_cmd.stdout).contains("FALSIFIED_WRONG_OR_ZERO_API"));

    // 7. Civic Participatory Budgeting (MES), Archival/Creator Seal & UNESCO Offline SLM-Tutor CLI (`tev civic`, `tev tutor`, `tev archive`)
    let civic_cmd = Command::new(tev)
        .args(["civic", "--no-color"])
        .output()
        .expect("tev civic");
    let civic_txt = String::from_utf8_lossy(&civic_cmd.stdout);
    assert!(civic_cmd.status.success(), "tev civic failed:\n{}", civic_txt);
    assert!(
        civic_txt.contains("16/16 traps") && !civic_txt.contains('…'),
        "unexpected tev civic output:\n{}",
        civic_txt
    );

    let bad_tutor = dir.join("hallucinated_tutor_lesson.json");
    fs::write(&bad_tutor, r#"{"recordLabel":"rural-pi","mathClaimedNum":2,"mathClaimedDen":9,"chemEquation":"H2 + O2 -> H2O"}"#).unwrap();
    let bad_tutor_cmd = Command::new(tev)
        .args(["tutor", bad_tutor.to_str().unwrap(), "-j"])
        .output()
        .expect("tev tutor hallucinated");
    assert_eq!(bad_tutor_cmd.status.code(), Some(2), "hallucinated SLM tutor lesson must exit 2");
    assert!(String::from_utf8_lossy(&bad_tutor_cmd.stdout).contains("REJECTED_SLM_TUTOR_HALLUCINATION_OR_TELEMETRY"));

    let bad_archive = dir.join("smoothed_archive.json");
    fs::write(&bad_archive, r#"{"recordLabel":"oral-history","leidenLacunaPreserved":false,"noUnconsentedAiTrainingScrape":false}"#).unwrap();
    let bad_arch_cmd = Command::new(tev)
        .args(["archive", bad_archive.to_str().unwrap(), "-j"])
        .output()
        .expect("tev archive smoothed");
    assert_eq!(bad_arch_cmd.status.code(), Some(2), "smoothed/unconsented archive must exit 2");
    assert!(String::from_utf8_lossy(&bad_arch_cmd.stdout).contains("REJECTED_ARCHIVE_OR_CREATOR_SOVEREIGNTY_BREACH"));

    // 8. Neglected-Disease Drug-Resistance ddG, CRISPR Guide Conservation & Open Tropical University Kit (`tev ntd`)
    let ntd_cmd = Command::new(tev)
        .args(["ntd", "--no-color"])
        .output()
        .expect("tev ntd");
    let ntd_txt = String::from_utf8_lossy(&ntd_cmd.stdout);
    assert!(ntd_cmd.status.success(), "tev ntd failed:\n{}", ntd_txt);
    assert!(
        ntd_txt.contains("15/15 traps") && !ntd_txt.contains('…'),
        "unexpected tev ntd output:\n{}",
        ntd_txt
    );

    let kit_dir = dir.join("open_tropical_university_kit");
    let kit_cmd = Command::new(tev)
        .args(["ntd", "--export-kit", kit_dir.to_str().unwrap(), "-j"])
        .output()
        .expect("tev ntd --export-kit");
    let kit_out = String::from_utf8_lossy(&kit_cmd.stdout);
    assert!(kit_cmd.status.success(), "kit export failed: {}", kit_out);
    assert!(kit_out.contains("Lx8OpenTropicalUniversityKitExportReceiptV1"));
    assert!(kit_dir.join("kit_manifest.json").exists());
    assert!(kit_dir.join("sample_pf_dhfr_s108n.json").exists());
    assert!(kit_dir.join("pwa/index.html").exists());

    // Verify exported Malaria S108N sample assay passes cleanly via `tev ntd <file.json>`
    let ok_assay = Command::new(tev)
        .args(["ntd", kit_dir.join("sample_pf_dhfr_s108n.json").to_str().unwrap(), "-j"])
        .output()
        .expect("tev ntd sample_pf_dhfr_s108n.json");
    assert!(ok_assay.status.success(), "sample Malaria assay failed: {}", String::from_utf8_lossy(&ok_assay.stdout));
    assert!(String::from_utf8_lossy(&ok_assay.stdout).contains("NTD_RESISTANCE_AND_CRISPR_GUIDE_VERIFIED"));

    // Verify melted enzyme assay fails closed with exit 2
    let melted_assay = dir.join("melted_enzyme.json");
    fs::write(&melted_assay, r#"{"assayLabel":"melted","ddgFoldPrimaryKcal":6.5,"ddgFoldCompensatoryKcal":0.0}"#).unwrap();
    let bad_ntd = Command::new(tev)
        .args(["ntd", melted_assay.to_str().unwrap(), "-j"])
        .output()
        .expect("tev ntd melted");
    assert_eq!(bad_ntd.status.code(), Some(2), "melted enzyme must exit 2");
    assert!(String::from_utf8_lossy(&bad_ntd.stdout).contains("NON_VIABLE_DESTABILIZED_OR_DEAD_ENZYME"));

    // 9. Post-Quantum NIST FIPS 203 ML-KEM & Shamir M31 Civic Cryptography (`tev pqc` / `tev shamir`)
    let pqc_cmd = Command::new(tev)
        .args(["pqc", "--no-color"])
        .output()
        .expect("tev pqc");
    let pqc_txt = String::from_utf8_lossy(&pqc_cmd.stdout);
    assert!(pqc_cmd.status.success(), "tev pqc failed:\n{}", pqc_txt);
    assert!(
        pqc_txt.contains("16/16 traps") && !pqc_txt.contains('…'),
        "unexpected tev pqc output:\n{}",
        pqc_txt
    );

    let escrowed_vault = dir.join("escrowed_vault.json");
    fs::write(&escrowed_vault, r#"{"vaultLabel":"bad-escrow","lweNoiseAbs":950,"centralKeyEscrow":true}"#).unwrap();
    let bad_pqc = Command::new(tev)
        .args(["shamir", escrowed_vault.to_str().unwrap(), "-j"])
        .output()
        .expect("tev shamir escrowed");
    assert_eq!(bad_pqc.status.code(), Some(2), "escrowed/noisy PQC vault must exit 2");
    assert!(String::from_utf8_lossy(&bad_pqc.stdout).contains("BLOCKED_KEY_ESCROW_CLOUD_OR_SURVEILLANCE"));

    // 10. Clean-Energy 48V Microgrid, LiFePO4, Shockley-Queisser PV & Carnot (`tev grid` / `tev solar`)
    let grid_cmd = Command::new(tev)
        .args(["grid", "--no-color"])
        .output()
        .expect("tev grid");
    let grid_txt = String::from_utf8_lossy(&grid_cmd.stdout);
    assert!(grid_cmd.status.success(), "tev grid failed:\n{}", grid_txt);
    assert!(
        grid_txt.contains("16/16 traps") && !grid_txt.contains('…'),
        "unexpected tev grid output:\n{}",
        grid_txt
    );

    let subzero_grid = dir.join("subzero_lifepo4_grid.json");
    fs::write(&subzero_grid, r#"{"site_id":"andes-winter","cell_temp_c":-5.0,"battery_charge_amps":20.0}"#).unwrap();
    let bad_grid = Command::new(tev)
        .args(["solar", subzero_grid.to_str().unwrap(), "-j"])
        .output()
        .expect("tev solar subzero");
    assert_eq!(bad_grid.status.code(), Some(2), "sub-zero LiFePO4 charging must exit 2");
    assert!(String::from_utf8_lossy(&bad_grid.stdout).contains("REJECTED_LIFEPO4_THERMAL_OR_PLATING_HAZARD"));

    // 11. Climate-Health WHO Air/Water, ISO 7243 WBGT Heat & Ocean pH (`tev climate` / `tev wbgt`)
    let clim_cmd = Command::new(tev)
        .args(["climate", "--no-color"])
        .output()
        .expect("tev climate");
    let clim_txt = String::from_utf8_lossy(&clim_cmd.stdout);
    assert!(clim_cmd.status.success(), "tev climate failed:\n{}", clim_txt);
    assert!(
        clim_txt.contains("16/16 traps") && !clim_txt.contains('…'),
        "unexpected tev climate output:\n{}",
        clim_txt
    );

    let lethal_heat = dir.join("lethal_wbgt_alert.json");
    fs::write(&lethal_heat, r#"{"station_id":"tropics-noon","wet_bulb_tnw_c":31.6,"globe_tg_c":36.0,"dry_bulb_ta_c":34.0}"#).unwrap();
    let bad_clim = Command::new(tev)
        .args(["wbgt", lethal_heat.to_str().unwrap(), "-j"])
        .output()
        .expect("tev wbgt lethal");
    assert_eq!(bad_clim.status.code(), Some(2), "lethal wet-bulb >= 31 C must exit 2");
    assert!(String::from_utf8_lossy(&bad_clim.stdout).contains("ALERT_LETHAL_HEAT_STRESS_STOP_WORK"));

    // 12. Maternal/Neonatal Emergency, Obstetric PPH & Pediatric Triage (`tev maternal` / `tev pph`)
    let mat_cmd = Command::new(tev)
        .args(["maternal", "--no-color"])
        .output()
        .expect("tev maternal");
    let mat_txt = String::from_utf8_lossy(&mat_cmd.stdout);
    assert!(mat_cmd.status.success(), "tev maternal failed:\n{}", mat_txt);
    assert!(
        mat_txt.contains("16/16 traps") && !mat_txt.contains('…'),
        "unexpected tev maternal output:\n{}",
        mat_txt
    );

    let pph_case = dir.join("silent_pph_shock.json");
    fs::write(&pph_case, r#"{"facility_id":"belem-obgyn","maternal_hr_bpm":112.0,"maternal_sbp_mmhg":98.0}"#).unwrap();
    let bad_mat = Command::new(tev)
        .args(["pph", pph_case.to_str().unwrap(), "-j"])
        .output()
        .expect("tev pph shock");
    assert_eq!(bad_mat.status.code(), Some(2), "silent obstetric shock SI>=0.90 must exit 2");
    assert!(String::from_utf8_lossy(&bad_mat.stdout).contains("ALERT_OBSTETRIC_PPH_OR_ECLAMPSIA_EMERGENCY"));

    // 13. Seismic, Wildfire Byram, Tsunami Inclusive Evac & Levee Freeboard (`tev quake` / `tev wildfire`)
    let dis_cmd = Command::new(tev)
        .args(["quake", "--no-color"])
        .output()
        .expect("tev quake");
    let dis_txt = String::from_utf8_lossy(&dis_cmd.stdout);
    assert!(dis_cmd.status.success(), "tev quake failed:\n{}", dis_txt);
    assert!(
        dis_txt.contains("16/16 traps") && !dis_txt.contains('…'),
        "unexpected tev quake output:\n{}",
        dis_txt
    );

    let crown_fire = dir.join("crown_wildfire.json");
    fs::write(&crown_fire, r#"{"district_id":"cerrado-wui","fuel_load_kg_per_m2":2.2,"fire_spread_m_per_s":0.20,"hand_crew_direct_attack_cleared":false,"wildfire_evacuation_ordered":false}"#).unwrap();
    let bad_dis = Command::new(tev)
        .args(["wildfire", crown_fire.to_str().unwrap(), "-j"])
        .output()
        .expect("tev wildfire crown");
    assert_eq!(bad_dis.status.code(), Some(2), "unescalated crown fire >= 4000 kW/m must exit 2");
    assert!(String::from_utf8_lossy(&bad_dis.stdout).contains("ALERT_WILDFIRE_EVACUATION_OR_FIREBREAK_STOP"));

    // 14. Exact-i128 Frontier Math & Solution Certifier (`tev kissing` / `tev audit-math -j`)
    let fm_cmd = Command::new(tev)
        .args(["kissing", "--no-color"])
        .output()
        .expect("tev kissing");
    let fm_txt = String::from_utf8_lossy(&fm_cmd.stdout);
    assert!(fm_cmd.status.success(), "tev kissing failed:\n{}", fm_txt);
    assert!(
        fm_txt.contains("16/16 traps") && !fm_txt.contains('…'),
        "unexpected tev kissing output:\n{}",
        fm_txt
    );
    let fm_json = Command::new(tev)
        .args(["audit-math", "-j"])
        .output()
        .expect("tev audit-math -j");
    assert!(fm_json.status.success());
    let fm_jout = String::from_utf8_lossy(&fm_json.stdout);
    assert!(
        fm_jout.contains("\"ok\":true")
            && fm_jout.contains("\"mutantsKilled\":16")
            && fm_jout.contains("\"e8PairsExact\":28680")
            && fm_jout.contains("\"golombG8Length\":34"),
        "got: {}",
        fm_jout
    );

    // 15. Quantum Materials, BCS/Meissner, DFT Stability, Civilian D-T Fusion & Faraday Battery (`tev fusion` / `tev audit-materials -j`)
    let mf_cmd = Command::new(tev)
        .args(["fusion", "--no-color"])
        .output()
        .expect("tev fusion");
    let mf_txt = String::from_utf8_lossy(&mf_cmd.stdout);
    assert!(mf_cmd.status.success(), "tev fusion failed:\n{}", mf_txt);
    assert!(
        mf_txt.contains("16/16 traps") && !mf_txt.contains('…'),
        "unexpected tev fusion output:\n{}",
        mf_txt
    );
    let mf_json = Command::new(tev)
        .args(["audit-materials", "-j"])
        .output()
        .expect("tev audit-materials -j");
    assert!(mf_json.status.success());
    let mf_jout = String::from_utf8_lossy(&mf_json.stdout);
    assert!(
        mf_jout.contains("\"ok\":true")
            && mf_jout.contains("\"mutantsKilled\":16")
            && mf_jout.contains("\"qEngineering\":4.3200")
            && mf_jout.contains("\"faradayCeilingMahPerG\":169.89"),
        "got: {}",
        mf_jout
    );

    // 16. Quantum Computing QEC Singleton, Surface Threshold, 15-to-1 Magic State, Bell-Tsirelson & Landauer (`tev quantum` / `tev audit-quantum -j`)
    let qc_cmd = Command::new(tev)
        .args(["quantum", "--no-color"])
        .output()
        .expect("tev quantum");
    let qc_txt = String::from_utf8_lossy(&qc_cmd.stdout);
    assert!(qc_cmd.status.success(), "tev quantum failed:\n{}", qc_txt);
    assert!(
        qc_txt.contains("16/16 traps") && !qc_txt.contains('…'),
        "unexpected tev quantum output:\n{}",
        qc_txt
    );
    let qc_json = Command::new(tev)
        .args(["audit-quantum", "-j"])
        .output()
        .expect("tev audit-quantum -j");
    assert!(qc_json.status.success());
    let qc_jout = String::from_utf8_lossy(&qc_json.stdout);
    assert!(
        qc_jout.contains("\"ok\":true")
            && qc_jout.contains("\"mutantsKilled\":16")
            && qc_jout.contains("\"singletonOk\":true")
            && qc_jout.contains("\"bellTsirelsonOk\":true"),
        "got: {}",
        qc_jout
    );

    // 17. Open-Science Biostatistics & Reproducibility (`tev stats` / `tev audit-stats -j`)
    let cs_cmd = Command::new(tev)
        .args(["stats", "--no-color"])
        .output()
        .expect("tev stats");
    let cs_txt = String::from_utf8_lossy(&cs_cmd.stdout);
    assert!(cs_cmd.status.success(), "tev stats failed:\n{}", cs_txt);
    assert!(
        cs_txt.contains("16/16 traps") && !cs_txt.contains('…'),
        "unexpected tev stats output:\n{}",
        cs_txt
    );
    let cs_json = Command::new(tev)
        .args(["audit-stats", "-j"])
        .output()
        .expect("tev audit-stats -j");
    assert!(cs_json.status.success());
    let cs_jout = String::from_utf8_lossy(&cs_json.stdout);
    assert!(
        cs_jout.contains("\"ok\": true")
            && cs_jout.contains("\"trapsKilled\": 16")
            && cs_jout.contains("\"exactPpvBpsClean\": 9406")
            && cs_jout.contains("\"exactNntClean\": 20")
            && cs_jout.contains("\"softwareCertifiesSafety\": false"),
        "got: {}",
        cs_jout
    );

    // 18. Astrophysics, Orbital Mechanics & Peaceful Space (`tev orbit` / `tev audit-orbit -j`)
    let oa_cmd = Command::new(tev)
        .args(["orbit", "--no-color"])
        .output()
        .expect("tev orbit");
    let oa_txt = String::from_utf8_lossy(&oa_cmd.stdout);
    assert!(oa_cmd.status.success(), "tev orbit failed:\n{}", oa_txt);
    assert!(
        oa_txt.contains("16/16 traps") && !oa_txt.contains('…'),
        "unexpected tev orbit output:\n{}",
        oa_txt
    );
    let oa_json = Command::new(tev)
        .args(["audit-orbit", "-j"])
        .output()
        .expect("tev audit-orbit -j");
    assert!(oa_json.status.success());
    let oa_jout = String::from_utf8_lossy(&oa_json.stdout);
    assert!(
        oa_jout.contains("\"ok\": true")
            && oa_jout.contains("\"trapsKilled\": 16")
            && oa_jout.contains("\"cleanTEqK\": 254.")
            && oa_jout.contains("\"softwareCertifiesSafety\": false"),
        "got: {}",
        oa_jout
    );

    // 19. Information Theory, Differential Privacy & Peaceful AI Safety (`tev ai` / `tev audit-ai-safety -j`)
    let ia_cmd = Command::new(tev)
        .args(["ai", "--no-color"])
        .output()
        .expect("tev ai");
    let ia_txt = String::from_utf8_lossy(&ia_cmd.stdout);
    assert!(ia_cmd.status.success(), "tev ai failed:\n{}", ia_txt);
    assert!(
        ia_txt.contains("16/16 traps") && !ia_txt.contains('…'),
        "unexpected tev ai output:\n{}",
        ia_txt
    );
    let ia_json = Command::new(tev)
        .args(["audit-ai-safety", "-j"])
        .output()
        .expect("tev audit-ai-safety -j");
    assert!(ia_json.status.success());
    let ia_jout = String::from_utf8_lossy(&ia_json.stdout);
    assert!(
        ia_jout.contains("\"ok\":true")
            && ia_jout.contains("\"trapsKilled\":16")
            && ia_jout.contains("\"softwareCertifiesSafety\":false"),
        "got: {}",
        ia_jout
    );

    // 20. Power Grid Stability, Renewable Storage & Civilian Nuclear Safety (`tev nuclear` / `tev manifest`)
    let pn_cmd = Command::new(tev)
        .args(["nuclear", "--no-color"])
        .output()
        .expect("tev nuclear");
    let pn_txt = String::from_utf8_lossy(&pn_cmd.stdout);
    assert!(pn_cmd.status.success(), "tev nuclear failed:\n{}", pn_txt);
    assert!(
        pn_txt.contains("16/16 traps") && !pn_txt.contains('…'),
        "unexpected tev nuclear output:\n{}",
        pn_txt
    );
    let pn_json = Command::new(tev)
        .args(["audit-nuclear", "-j"])
        .output()
        .expect("tev audit-nuclear -j");
    assert!(pn_json.status.success());
    let pn_jout = String::from_utf8_lossy(&pn_json.stdout);
    assert!(
        pn_jout.contains("\"ok\":true")
            && pn_jout.contains("\"trapsKilled\":16")
            && pn_jout.contains("\"softwareCertifiesSafety\":false"),
        "got: {}",
        pn_jout
    );
    let ssot_cmd = Command::new(tev)
        .args(["manifest"])
        .output()
        .expect("tev manifest");
    assert!(ssot_cmd.status.success());
    let ssot_out = String::from_utf8_lossy(&ssot_cmd.stdout);
    assert!(
        ssot_out.contains("\"schema\":\"TupaEpistemicSsotManifestV1\"")
            && ssot_out.contains("\"enginesTotal\":30")
            && ssot_out.contains("\"mutantsTotal\":537")
            && ssot_out.contains("\"wasmExports\":82")
            && ssot_out.contains("\"lean4ZeroMathlibTheorems\":300"),
        "unexpected SSOT manifest:\n{}",
        ssot_out
    );

    let _ = fs::remove_dir_all(&dir);
}
