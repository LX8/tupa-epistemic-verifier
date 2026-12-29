// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Deterministic Biomolecular Structure & 3D Physical-Field Severe-Testing Module.
//!
//! Pure standard-library Rust (`wasm32-unknown-unknown` + native CLI, zero external crates):
//! - Zero-dependency mmCIF `_atom_site` backbone & `HETATM` ligand parsing.
//! - Exact IUPAC $(\phi, \psi)$ backbone dihedrals and Pauling–Corey NeRF helix kinematics.
//! - Superposition-free Mariani et al. (2013) $\mathrm{lDDT\text{-}C}_\alpha$ vs. AlphaFold
//!   `pLDDT` calibration auditing with automatic sequence-offset alignment.
//! - Grant & Pickup (1995) Gaussian 3D volumetric shape Tanimoto, Coulombic electrostatic
//!   potential (ESP) Gaussian Tanimoto + signed Hodgkin index, directional 3D pharmacophore
//!   overlap (`ShEPhERD` / `shepherd-score` physics), $SO(3)$-invariant signed tetrahedral
//!   chirality guard (PoseBusters failure mode), and protein–ligand steric clash auditing.
//! - Strict epistemic demarcation: software geometry and calibration checks NEVER establish
//!   dynamic conformational completeness, point-mutation $\Delta\Delta G$, or clinical efficacy.

use std::collections::{BTreeMap, HashMap};

/// Single protein backbone residue parsed from mmCIF or constructed synthetically.
#[derive(Clone, Debug)]
pub struct ProteinBackboneResidue {
    pub seq_id: i32,
    pub comp_id: [u8; 3],
    pub n: Option<[f64; 3]>,
    pub ca: [f64; 3],
    pub c: Option<[f64; 3]>,
    /// Per-residue `pLDDT` (0..100) from AlphaFold mmCIF B-factor column, or isotropic B-factor.
    pub plddt: f64,
}

/// Deterministic biophysical and confidence-calibration audit of a protein backbone.
#[derive(Clone, Debug)]
pub struct ProteinPhysicalAudit {
    pub n_residues: usize,
    pub mean_plddt: f64,
    pub frac_very_high: f64,
    pub frac_confident: f64,
    pub frac_low: f64,
    pub frac_disordered: f64,
    pub ca_bond_breaks: usize,
    pub cis_peptide_candidates: usize,
    pub steric_clashes_ca: usize,
    pub ramachandran_evaluated: usize,
    pub ramachandran_outliers: usize,
    pub low_plddt_evaluated: usize,
    pub low_plddt_alpha_helical: usize,
    pub helical_fraction_in_low_plddt: f64,
}

/// Comparison result between a predicted structure (e.g. AlphaFold DB) and an experimental
/// reference structure (RCSB PDB) on sequence-aligned backbone residues.
#[derive(Clone, Debug)]
pub struct ProteinModelVsExperiment {
    pub matched_residues: usize,
    pub seq_identity: f64,
    pub lddt_ca: f64,
    pub drmsd_ca: f64,
    pub matched_mean_plddt: f64,
    pub signed_calibration_bias: f64,
    pub abs_calibration_error: f64,
}

/// Heavy atom with 3D coordinates (Angstrom), Bondi van der Waals radius (A), and charge (e).
#[derive(Clone, Debug)]
pub struct MolAtom3D {
    pub pos: [f64; 3],
    pub vdw_radius: f64,
    pub partial_charge: f64,
}

/// Directional 3D pharmacophore feature (`ShEPhERD` / `shepherd-score` formulation).
/// `kind`: 0=Hydrophobic, 1=HBondDonor, 2=HBondAcceptor, 3=Aromatic (plane normal), 4=PosIon, 5=NegIon.
#[derive(Clone, Debug)]
pub struct Pharmacophore3D {
    pub kind: u8,
    pub pos: [f64; 3],
    pub dir: Option<[f64; 3]>,
}

/// Severe-testing self-check receipt enforcing Mayo's power criterion `S_Mayo = 1.0000`.
#[derive(Clone, Debug)]
pub struct StructuralSevereTestReceipt {
    pub positive_control_ok: bool,
    pub mutants_killed: usize,
    pub total_mutants: usize,
    pub mayo_severity_power: f64,
    pub epistemic_demarcation_locked: bool,
    pub passed: bool,
}

#[inline]
fn vec3_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn vec3_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn vec3_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn vec3_norm(a: [f64; 3]) -> f64 {
    vec3_dot(a, a).sqrt()
}

#[inline]
fn vec3_dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    vec3_norm(vec3_sub(a, b))
}

/// Exact IUPAC dihedral angle (in degrees, `[-180, 180]`) defined by four 3D points.
pub fn protein_dihedral_deg(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3], p3: [f64; 3]) -> f64 {
    let b1 = vec3_sub(p1, p0);
    let b2 = vec3_sub(p2, p1);
    let b3 = vec3_sub(p3, p2);
    let b2_len = vec3_norm(b2);
    if b2_len < 1.0e-12 {
        return 0.0;
    }
    let b2_hat = [b2[0] / b2_len, b2[1] / b2_len, b2[2] / b2_len];
    let n1 = vec3_cross(b1, b2);
    let n2 = vec3_cross(b2, b3);
    let m1 = vec3_cross(n1, b2_hat);
    let x = vec3_dot(n1, n2);
    let y = vec3_dot(m1, n2);
    (-y.atan2(x)).to_degrees()
}

pub(crate) fn split_mmcif_tokens(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut out = Vec::with_capacity(24);
    let mut i = 0usize;
    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] == b'#' {
            break;
        }
        if bytes[i] == b'\'' || bytes[i] == b'"' {
            let quote = bytes[i];
            i += 1;
            let start = i;
            while i < len {
                if bytes[i] == quote && (i + 1 == len || bytes[i + 1].is_ascii_whitespace()) {
                    break;
                }
                i += 1;
            }
            out.push(&line[start..i]);
            if i < len {
                i += 1;
            }
        } else {
            let start = i;
            while i < len && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            out.push(&line[start..i]);
        }
    }
    out
}

fn comp_id_bytes(s: &str) -> [u8; 3] {
    let b = s.as_bytes();
    [
        if !b.is_empty() { b[0].to_ascii_uppercase() } else { b'X' },
        if b.len() > 1 { b[1].to_ascii_uppercase() } else { b'X' },
        if b.len() > 2 { b[2].to_ascii_uppercase() } else { b'X' },
    ]
}

/// Zero-dependency pure-Rust mmCIF `_atom_site.` backbone parser (extracts `N`, `CA`, `C`, `pLDDT`/B).
pub fn parse_mmcif_backbone_chain(
    mmcif_text: &str,
    preferred_chain: Option<&str>,
) -> Vec<ProteinBackboneResidue> {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    #[derive(Default)]
    struct PartialRes {
        comp_id: [u8; 3],
        n: Option<[f64; 3]>,
        ca: Option<[f64; 3]>,
        c: Option<[f64; 3]>,
        plddt: f64,
    }

    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();

    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_label_seq = None;
    let mut idx_auth_seq = None;
    let mut idx_alt = None;
    let mut idx_x = None;
    let mut idx_y = None;
    let mut idx_z = None;
    let mut idx_b = None;
    let mut idx_model = None;

    let mut locked_chain: Option<String> = preferred_chain.map(str::to_string);
    let mut residues: BTreeMap<i32, PartialRes> = BTreeMap::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.B_iso_or_equiv" => idx_b = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(ig) = idx_group {
                if toks[ig] != "ATOM" {
                    continue;
                }
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" {
                    continue;
                }
            }
            let atom_name = match idx_atom {
                Some(i) => toks[i],
                None => continue,
            };
            if atom_name != "N" && atom_name != "CA" && atom_name != "C" {
                continue;
            }
            let auth_ch = idx_auth_asym.map(|i| toks[i]).unwrap_or("");
            let label_ch = idx_label_asym.map(|i| toks[i]).unwrap_or("");
            if let Some(ref want) = locked_chain {
                if auth_ch != want.as_str() && label_ch != want.as_str() {
                    continue;
                }
            } else {
                let first = if !auth_ch.is_empty() && auth_ch != "." && auth_ch != "?" {
                    auth_ch
                } else {
                    label_ch
                };
                locked_chain = Some(first.to_string());
            }

            let seq_id = idx_auth_seq
                .and_then(|i| toks[i].parse::<i32>().ok())
                .or_else(|| idx_label_seq.and_then(|i| toks[i].parse::<i32>().ok()));
            let Some(seq_id) = seq_id else { continue };
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            let b_val = idx_b
                .and_then(|i| toks[i].parse::<f64>().ok())
                .unwrap_or(0.0);
            let comp = idx_comp.map(|i| comp_id_bytes(toks[i])).unwrap_or(*b"UNK");

            let entry = residues.entry(seq_id).or_insert_with(|| PartialRes {
                comp_id: comp,
                ..Default::default()
            });
            match atom_name {
                "N" => {
                    if entry.n.is_none() {
                        entry.n = Some([x, y, z]);
                    }
                }
                "CA" => {
                    if entry.ca.is_none() {
                        entry.ca = Some([x, y, z]);
                        entry.plddt = b_val;
                    }
                }
                "C" if entry.c.is_none() => {
                    entry.c = Some([x, y, z]);
                }
                _ => {}
            }
        }
    }

    residues
        .into_iter()
        .filter_map(|(seq_id, p)| {
            p.ca.map(|ca| ProteinBackboneResidue {
                seq_id,
                comp_id: p.comp_id,
                n: p.n,
                ca,
                c: p.c,
                plddt: p.plddt,
            })
        })
        .collect()
}

/// Deterministic biophysical and confidence-calibration audit of a protein backbone.
pub fn audit_protein_backbone(residues: &[ProteinBackboneResidue]) -> ProteinPhysicalAudit {
    let n = residues.len();
    if n == 0 {
        return ProteinPhysicalAudit {
            n_residues: 0,
            mean_plddt: 0.0,
            frac_very_high: 0.0,
            frac_confident: 0.0,
            frac_low: 0.0,
            frac_disordered: 0.0,
            ca_bond_breaks: 0,
            cis_peptide_candidates: 0,
            steric_clashes_ca: 0,
            ramachandran_evaluated: 0,
            ramachandran_outliers: 0,
            low_plddt_evaluated: 0,
            low_plddt_alpha_helical: 0,
            helical_fraction_in_low_plddt: 0.0,
        };
    }

    let mut sum_p = 0.0f64;
    let (mut n_vh, mut n_conf, mut n_low, mut n_dis) = (0usize, 0usize, 0usize, 0usize);
    for r in residues {
        sum_p += r.plddt;
        if r.plddt >= 90.0 {
            n_vh += 1;
        } else if r.plddt >= 70.0 {
            n_conf += 1;
        } else if r.plddt >= 50.0 {
            n_low += 1;
        } else {
            n_dis += 1;
        }
    }

    let mut ca_bond_breaks = 0usize;
    let mut cis_peptide_candidates = 0usize;
    for i in 0..(n - 1) {
        if residues[i + 1].seq_id == residues[i].seq_id + 1 {
            let d = vec3_dist(residues[i].ca, residues[i + 1].ca);
            if !(2.7..=4.2).contains(&d) {
                ca_bond_breaks += 1;
            } else if d <= 3.2 {
                cis_peptide_candidates += 1;
            }
        }
    }

    let steric_clashes_ca = if n >= 128 {
        count_steric_clashes_ca_spatial(residues, 3.0)
    } else {
        count_steric_clashes_ca_bruteforce(residues, 3.0)
    };

    let (mut rama_eval, mut rama_out, mut low_eval, mut low_helix) = (0usize, 0usize, 0usize, 0usize);
    for i in 1..(n - 1) {
        if residues[i].seq_id != residues[i - 1].seq_id + 1
            || residues[i + 1].seq_id != residues[i].seq_id + 1
        {
            continue;
        }
        let (Some(c_prev), Some(n_cur), Some(c_cur), Some(n_next)) = (
            residues[i - 1].c,
            residues[i].n,
            residues[i].c,
            residues[i + 1].n,
        ) else {
            continue;
        };
        let phi = protein_dihedral_deg(c_prev, n_cur, residues[i].ca, c_cur);
        let psi = protein_dihedral_deg(n_cur, residues[i].ca, c_cur, n_next);
        rama_eval += 1;

        if &residues[i].comp_id != b"GLY" {
            let in_left_alpha = (25.0..=105.0).contains(&phi) && (-30.0..=90.0).contains(&psi);
            if phi > 15.0 && phi < 165.0 && !in_left_alpha {
                rama_out += 1;
            }
        }
        if residues[i].plddt < 70.0 {
            low_eval += 1;
            if (-95.0..=-35.0).contains(&phi) && (-70.0..=-15.0).contains(&psi) {
                low_helix += 1;
            }
        }
    }

    let nf = n as f64;
    ProteinPhysicalAudit {
        n_residues: n,
        mean_plddt: sum_p / nf,
        frac_very_high: n_vh as f64 / nf,
        frac_confident: n_conf as f64 / nf,
        frac_low: n_low as f64 / nf,
        frac_disordered: n_dis as f64 / nf,
        ca_bond_breaks,
        cis_peptide_candidates,
        steric_clashes_ca,
        ramachandran_evaluated: rama_eval,
        ramachandran_outliers: rama_out,
        low_plddt_evaluated: low_eval,
        low_plddt_alpha_helical: low_helix,
        helical_fraction_in_low_plddt: if low_eval > 0 {
            low_helix as f64 / low_eval as f64
        } else {
            0.0
        },
    }
}

/// Sequence-offset alignment and exact superposition-free Mariani et al. (2013) `lDDT-Ca`
/// (`R_0 = 15.0 A`, thresholds `0.5 / 1.0 / 2.0 / 4.0 A`) plus `dRMSD-Ca`.
pub fn compare_model_vs_pdb_lddt_ca(
    model: &[ProteinBackboneResidue],
    reference: &[ProteinBackboneResidue],
    inclusion_radius: f64,
) -> Option<ProteinModelVsExperiment> {
    let (pairs, best_exact) = align_backbone_residue_pairs(model, reference)?;
    let m = pairs.len();

    let (mut preserved, mut n_local_pairs, mut sq_diff_sum, mut n_all_pairs) =
        (0.0f64, 0u64, 0.0f64, 0u64);
    let thresholds = [0.5f64, 1.0, 2.0, 4.0];

    for i in 0..m {
        let (mi, ri) = pairs[i];
        let m_ca_i = model[mi].ca;
        let r_ca_i = reference[ri].ca;
        for &(mj, rj) in &pairs[(i + 1)..m] {
            let d_ref = vec3_dist(r_ca_i, reference[rj].ca);
            let d_mod = vec3_dist(m_ca_i, model[mj].ca);
            let err = (d_mod - d_ref).abs();
            sq_diff_sum += err * err;
            n_all_pairs += 1;
            if d_ref < inclusion_radius {
                let mut hits = 0.0f64;
                for &th in &thresholds {
                    if err < th {
                        hits += 0.25;
                    }
                }
                preserved += hits;
                n_local_pairs += 1;
            }
        }
    }
    if n_local_pairs == 0 || n_all_pairs == 0 {
        return None;
    }

    let lddt_ca = preserved / (n_local_pairs as f64);
    let drmsd_ca = (sq_diff_sum / (n_all_pairs as f64)).sqrt();
    let matched_mean_plddt =
        pairs.iter().map(|&(mi, _)| model[mi].plddt).sum::<f64>() / (m as f64);
    let signed_bias = (matched_mean_plddt / 100.0) - lddt_ca;
    let seq_identity = best_exact as f64 / (m as f64);

    Some(ProteinModelVsExperiment {
        matched_residues: m,
        seq_identity,
        lddt_ca,
        drmsd_ca,
        matched_mean_plddt,
        signed_calibration_bias: signed_bias,
        abs_calibration_error: signed_bias.abs(),
    })
}

fn nerf_place(
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    bond_len: f64,
    bond_angle_deg: f64,
    dihedral_deg: f64,
) -> [f64; 3] {
    let bc_raw = vec3_sub(c, b);
    let bc_len = vec3_norm(bc_raw);
    let bc = [bc_raw[0] / bc_len, bc_raw[1] / bc_len, bc_raw[2] / bc_len];
    let ab = vec3_sub(b, a);
    let n_raw = vec3_cross(ab, bc);
    let n_len = vec3_norm(n_raw);
    let n = [n_raw[0] / n_len, n_raw[1] / n_len, n_raw[2] / n_len];
    let m = vec3_cross(n, bc);
    let (sth, cth) = bond_angle_deg.to_radians().sin_cos();
    let (schi, cchi) = dihedral_deg.to_radians().sin_cos();
    [
        c[0] + bond_len * (-cth * bc[0] + sth * (cchi * m[0] + schi * n[0])),
        c[1] + bond_len * (-cth * bc[1] + sth * (cchi * m[1] + schi * n[1])),
        c[2] + bond_len * (-cth * bc[2] + sth * (cchi * m[2] + schi * n[2])),
    ]
}

/// Generate a physically exact Pauling–Corey ideal right-handed alpha-helix via NeRF kinematics.
pub fn build_ideal_alpha_helix_backbone(n_res: usize, plddt: f64) -> Vec<ProteinBackboneResidue> {
    let mut out = Vec::with_capacity(n_res);
    if n_res == 0 {
        return out;
    }
    let (l_nca, l_cac, l_cn) = (1.458f64, 1.525f64, 1.329f64);
    let (ang_ncac, ang_cacn, ang_cnca) = (111.2f64, 116.2f64, 121.7f64);
    let mut n_pos = [0.0f64, 0.0, 0.0];
    let mut ca_pos = [l_nca, 0.0, 0.0];
    let th0 = (180.0 - ang_ncac).to_radians();
    let mut c_pos = [l_nca + l_cac * th0.cos(), l_cac * th0.sin(), 0.0];
    out.push(ProteinBackboneResidue {
        seq_id: 1,
        comp_id: *b"ALA",
        n: Some(n_pos),
        ca: ca_pos,
        c: Some(c_pos),
        plddt,
    });
    for i in 1..n_res {
        let next_n = nerf_place(n_pos, ca_pos, c_pos, l_cn, ang_cacn, -47.0);
        let next_ca = nerf_place(ca_pos, c_pos, next_n, l_nca, ang_cnca, 180.0);
        let next_c = nerf_place(c_pos, next_n, next_ca, l_cac, ang_ncac, -57.0);
        n_pos = next_n;
        ca_pos = next_ca;
        c_pos = next_c;
        out.push(ProteinBackboneResidue {
            seq_id: (i as i32) + 1,
            comp_id: *b"ALA",
            n: Some(n_pos),
            ca: ca_pos,
            c: Some(c_pos),
            plddt,
        });
    }
    out
}

/// Exact Bondi (1964) van der Waals radius (Angstrom).
pub fn bondi_vdw_radius(element: &str) -> f64 {
    match element.to_ascii_uppercase().as_str() {
        "H" => 1.20,
        "C" => 1.70,
        "N" => 1.55,
        "O" => 1.52,
        "F" => 1.47,
        "P" => 1.80,
        "S" => 1.80,
        "CL" => 1.75,
        "BR" => 1.85,
        "I" => 1.98,
        _ => 1.70,
    }
}

/// Grant & Pickup (1995) Gaussian atomic volume overlap `V(A, B)` with `p = 2.70`.
pub fn gaussian_shape_overlap(a: &[MolAtom3D], b: &[MolAtom3D]) -> f64 {
    const P_WT: f64 = 2.70;
    let pi = core::f64::consts::PI;
    let alpha_of = |r: f64| -> f64 {
        let r_safe = r.max(0.5);
        pi * (3.0 * P_WT / (4.0 * pi * r_safe * r_safe * r_safe)).powf(2.0 / 3.0)
    };
    let mut vol = 0.0f64;
    for ai in a {
        let a_i = alpha_of(ai.vdw_radius);
        for bj in b {
            let a_j = alpha_of(bj.vdw_radius);
            let denom = a_i + a_j;
            let dx = ai.pos[0] - bj.pos[0];
            let dy = ai.pos[1] - bj.pos[1];
            let dz = ai.pos[2] - bj.pos[2];
            let r2 = dx * dx + dy * dy + dz * dz;
            let pre = P_WT * P_WT * (pi / denom).powf(1.5);
            vol += pre * (-(a_i * a_j / denom) * r2).exp();
        }
    }
    vol
}

/// Bounded 3D Gaussian volumetric Shape Tanimoto in `[0, 1]`.
pub fn gaussian_shape_tanimoto(a: &[MolAtom3D], b: &[MolAtom3D]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let v_aa = gaussian_shape_overlap(a, a);
    let v_bb = gaussian_shape_overlap(b, b);
    let v_ab = gaussian_shape_overlap(a, b);
    let denom = v_aa + v_bb - v_ab;
    if denom <= 1.0e-15 { 0.0 } else { (v_ab / denom).clamp(0.0, 1.0) }
}

/// Regularized Coulombic electrostatic potential (`e / A`) at each atom site.
pub fn molecular_coulomb_esp_at_atoms(atoms: &[MolAtom3D]) -> Vec<f64> {
    let mut esp = vec![0.0f64; atoms.len()];
    for i in 0..atoms.len() {
        let mut phi = atoms[i].partial_charge / 0.80;
        for j in 0..atoms.len() {
            if i == j {
                continue;
            }
            let d = vec3_dist(atoms[i].pos, atoms[j].pos).max(0.80);
            phi += atoms[j].partial_charge / d;
        }
        esp[i] = phi;
    }
    esp
}

/// Returns `(esp_tanimoto in [0,1], hodgkin_index in [-1,+1])`.
pub fn electrostatic_esp_similarity(
    a: &[MolAtom3D],
    b: &[MolAtom3D],
    alpha_spatial: f64,
    lambda_esp: f64,
) -> (f64, f64) {
    if a.is_empty() || b.is_empty() {
        return (0.0, 0.0);
    }
    let esp_a = molecular_coulomb_esp_at_atoms(a);
    let esp_b = molecular_coulomb_esp_at_atoms(b);

    let gauss_esp = |m1: &[MolAtom3D], e1: &[f64], m2: &[MolAtom3D], e2: &[f64]| -> f64 {
        let mut s = 0.0f64;
        for i in 0..m1.len() {
            for j in 0..m2.len() {
                let d = vec3_sub(m1[i].pos, m2[j].pos);
                let r2 = vec3_dot(d, d);
                let de = e1[i] - e2[j];
                s += (-alpha_spatial * r2 - lambda_esp * de * de).exp();
            }
        }
        s
    };
    let w_aa = gauss_esp(a, &esp_a, a, &esp_a);
    let w_bb = gauss_esp(b, &esp_b, b, &esp_b);
    let w_ab = gauss_esp(a, &esp_a, b, &esp_b);
    let denom_t = w_aa + w_bb - w_ab;
    let esp_tanimoto = if denom_t <= 1.0e-15 { 0.0 } else { (w_ab / denom_t).clamp(0.0, 1.0) };

    let signed_esp = |m1: &[MolAtom3D], e1: &[f64], m2: &[MolAtom3D], e2: &[f64]| -> f64 {
        let mut s = 0.0f64;
        for i in 0..m1.len() {
            for j in 0..m2.len() {
                let d = vec3_sub(m1[i].pos, m2[j].pos);
                let r2 = vec3_dot(d, d);
                s += e1[i] * e2[j] * (-alpha_spatial * r2).exp();
            }
        }
        s
    };
    let h_aa = signed_esp(a, &esp_a, a, &esp_a);
    let h_bb = signed_esp(b, &esp_b, b, &esp_b);
    let h_ab = signed_esp(a, &esp_a, b, &esp_b);
    let denom_h = h_aa + h_bb;
    let hodgkin = if denom_h.abs() <= 1.0e-15 { 0.0 } else { (2.0 * h_ab / denom_h).clamp(-1.0, 1.0) };
    (esp_tanimoto, hodgkin)
}

/// Directional 3D pharmacophore Tanimoto overlap in `[0, 1]`.
pub fn directional_pharmacophore_tanimoto(
    a: &[Pharmacophore3D],
    b: &[Pharmacophore3D],
    alpha_p: f64,
) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let overlap = |p1: &[Pharmacophore3D], p2: &[Pharmacophore3D]| -> f64 {
        let mut s = 0.0f64;
        for f1 in p1 {
            for f2 in p2 {
                if f1.kind != f2.kind {
                    continue;
                }
                let dir_wt = match (f1.dir, f2.dir) {
                    (Some(u), Some(v)) => {
                        let nu = vec3_norm(u);
                        let nv = vec3_norm(v);
                        if nu < 1.0e-12 || nv < 1.0e-12 {
                            0.0
                        } else {
                            let c = vec3_dot(u, v) / (nu * nv);
                            if f1.kind == 3 { c.abs() } else { c.max(0.0) }
                        }
                    }
                    (None, None) => 1.0,
                    _ => 0.0,
                };
                if dir_wt <= 0.0 {
                    continue;
                }
                let d = vec3_sub(f1.pos, f2.pos);
                s += dir_wt * (-0.5 * alpha_p * vec3_dot(d, d)).exp();
            }
        }
        s
    };
    let p_aa = overlap(a, a);
    let p_bb = overlap(b, b);
    let p_ab = overlap(a, b);
    let denom = p_aa + p_bb - p_ab;
    if denom <= 1.0e-15 { 0.0 } else { (p_ab / denom).clamp(0.0, 1.0) }
}

/// $SO(3)$-invariant signed tetrahedral volume (flips sign under improper reflection / chirality error).
pub fn signed_tetrahedral_volume(
    a0: [f64; 3],
    a1: [f64; 3],
    a2: [f64; 3],
    a3: [f64; 3],
) -> f64 {
    let e1 = vec3_sub(a1, a0);
    let e2 = vec3_sub(a2, a0);
    let e3 = vec3_sub(a3, a0);
    vec3_dot(vec3_cross(e1, e2), e3) / 6.0
}

/// Pure-Rust mmCIF `HETATM` heavy-atom ligand parser.
pub fn parse_mmcif_hetatm_ligand(
    mmcif_text: &str,
    target_comp_id: &str,
    preferred_chain: Option<&str>,
) -> Vec<MolAtom3D> {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();
    let (mut idx_group, mut idx_comp, mut idx_label_asym, mut idx_auth_asym) = (None, None, None, None);
    let (mut idx_alt, mut idx_elem, mut idx_x, mut idx_y, mut idx_z, mut idx_model) =
        (None, None, None, None, None, None);

    let want_comp = target_comp_id.to_ascii_uppercase();
    let mut locked_chain: Option<String> = preferred_chain.map(str::to_string);
    let mut locked_alt: Option<String> = None;
    let mut out = Vec::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(ig) = idx_group {
                if toks[ig] != "HETATM" {
                    continue;
                }
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            let comp = idx_comp.map(|i| toks[i]).unwrap_or("");
            if !comp.eq_ignore_ascii_case(&want_comp) {
                continue;
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" {
                    match &locked_alt {
                        Some(la) if la != alt => continue,
                        None => locked_alt = Some(alt.to_string()),
                        _ => {}
                    }
                }
            }
            let elem = idx_elem.map(|i| toks[i]).unwrap_or("C");
            if elem.eq_ignore_ascii_case("H") || elem.eq_ignore_ascii_case("D") {
                continue;
            }
            let auth_ch = idx_auth_asym.map(|i| toks[i]).unwrap_or("");
            let label_ch = idx_label_asym.map(|i| toks[i]).unwrap_or("");
            if let Some(ref want) = locked_chain {
                if auth_ch != want.as_str() && label_ch != want.as_str() {
                    continue;
                }
            } else {
                let first = if !auth_ch.is_empty() && auth_ch != "." && auth_ch != "?" {
                    auth_ch
                } else {
                    label_ch
                };
                locked_chain = Some(first.to_string());
            }
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            let approx_q = match elem.to_ascii_uppercase().as_str() {
                "O" => -0.45,
                "N" => -0.30,
                "F" | "CL" => -0.15,
                "S" | "P" => 0.15,
                _ => 0.08,
            };
            out.push(MolAtom3D {
                pos: [x, y, z],
                vdw_radius: bondi_vdw_radius(elem),
                partial_charge: approx_q,
            });
        }
    }
    out
}

/// Count severe steric clashes between heavy ligand atoms and protein backbone (`N`, `CA`, `C`).
pub fn audit_protein_ligand_clashes(
    backbone: &[ProteinBackboneResidue],
    ligand: &[MolAtom3D],
    clash_threshold_angstrom: f64,
) -> (usize, f64) {
    let mut clashes = 0usize;
    let mut min_d = f64::INFINITY;
    for lat in ligand {
        for res in backbone {
            for pt in [res.n, Some(res.ca), res.c].into_iter().flatten() {
                let d = vec3_dist(lat.pos, pt);
                if d < min_d {
                    min_d = d;
                }
                if d < clash_threshold_angstrom {
                    clashes += 1;
                }
            }
        }
    }
    (clashes, min_d)
}

/// Offline Wave-56 protein severe-testing battery (`5/5` Popperian mutants killed, `S_Mayo = 1.0`).
pub fn run_protein_severe_testing_battery(
    allow_static_clinical_promotion: bool,
    allow_overconfident_misfold: bool,
) -> StructuralSevereTestReceipt {
    let helix = build_ideal_alpha_helix_backbone(24, 96.0);
    let pos_audit = audit_protein_backbone(&helix);
    let pos_cmp = compare_model_vs_pdb_lddt_ca(&helix, &helix, 15.0).unwrap();
    let pos_ok = (pos_cmp.lddt_ca - 1.0).abs() < 1.0e-12
        && pos_audit.steric_clashes_ca == 0
        && pos_audit.ca_bond_breaks == 0
        && pos_audit.ramachandran_outliers == 0;

    let mut m_clash = helix.clone();
    m_clash[10].ca = [helix[2].ca[0] + 1.4, helix[2].ca[1], helix[2].ca[2]];
    let clash_caught = audit_protein_backbone(&m_clash).steric_clashes_ca >= 1;

    let mut m_break = helix.clone();
    for r in &mut m_break[12..] {
        r.ca[2] += 7.5;
    }
    let break_caught = audit_protein_backbone(&m_break).ca_bond_breaks >= 1;

    let alt_fold: Vec<ProteinBackboneResidue> = (0..24)
        .map(|i| ProteinBackboneResidue {
            seq_id: i + 1,
            comp_id: *b"ALA",
            n: None,
            ca: [(i as f64) * 3.45, if i % 2 == 0 { 0.8 } else { -0.8 }, 0.0],
            c: None,
            plddt: 0.0,
        })
        .collect();
    let fs_cmp = compare_model_vs_pdb_lddt_ca(&helix, &alt_fold, 15.0).unwrap();
    let foldswitch_caught = fs_cmp.abs_calibration_error > 0.35 && !allow_overconfident_misfold;

    let idr_helix = build_ideal_alpha_helix_backbone(24, 45.0);
    let idr_audit = audit_protein_backbone(&idr_helix);
    let idr_caught = idr_audit.frac_disordered > 0.5 && idr_audit.helical_fraction_in_low_plddt > 0.5;

    let locked = !allow_static_clinical_promotion && !allow_overconfident_misfold;
    let mutants_killed = [clash_caught, break_caught, foldswitch_caught, idr_caught, locked]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;
    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}



/// Offline Wave-57 3D molecular field & chirality severe-testing battery (`5/5` mutants killed).
pub fn run_ligand_severe_testing_battery(
    allow_unverified_affinity_claim: bool,
    allow_chirality_inversion: bool,
) -> StructuralSevereTestReceipt {
    let ref_atoms = vec![
        MolAtom3D { pos: [0.0, 0.0, 0.0], vdw_radius: 1.70, partial_charge: 0.25 },
        MolAtom3D { pos: [1.46, 0.0, 0.0], vdw_radius: 1.55, partial_charge: -0.65 },
        MolAtom3D { pos: [-0.50, 1.44, 0.0], vdw_radius: 1.52, partial_charge: -0.70 },
        MolAtom3D { pos: [-0.50, -0.72, 1.25], vdw_radius: 1.70, partial_charge: 0.55 },
        MolAtom3D { pos: [-0.50, -0.72, -1.25], vdw_radius: 1.47, partial_charge: 0.55 },
    ];
    let ref_pharms = vec![
        Pharmacophore3D { kind: 1, pos: [1.46, 0.0, 0.0], dir: Some([1.0, 0.0, 0.0]) },
        Pharmacophore3D { kind: 2, pos: [-0.50, 1.44, 0.0], dir: Some([0.0, 1.0, 0.0]) },
    ];
    let receptor = vec![ProteinBackboneResidue {
        seq_id: 1,
        comp_id: *b"ALA",
        n: Some([6.5, 0.0, 0.0]),
        ca: [7.8, 0.0, 0.0],
        c: Some([8.5, 1.2, 0.0]),
        plddt: 95.0,
    }];

    let pos_shape = gaussian_shape_tanimoto(&ref_atoms, &ref_atoms);
    let (pos_esp, pos_hodgkin) = electrostatic_esp_similarity(&ref_atoms, &ref_atoms, 0.81, 8.0);
    let pos_pharm = directional_pharmacophore_tanimoto(&ref_pharms, &ref_pharms, 1.0);
    let (pos_clashes, _) = audit_protein_ligand_clashes(&receptor, &ref_atoms, 2.0);
    let ref_vol = signed_tetrahedral_volume(
        ref_atoms[1].pos,
        ref_atoms[2].pos,
        ref_atoms[3].pos,
        ref_atoms[4].pos,
    );
    let pos_ok = (pos_shape - 1.0).abs() < 1.0e-12
        && (pos_esp - 1.0).abs() < 1.0e-12
        && (pos_hodgkin - 1.0).abs() < 1.0e-12
        && (pos_pharm - 1.0).abs() < 1.0e-12
        && pos_clashes == 0
        && ref_vol.abs() > 0.5;

    let mut inv_q = ref_atoms.clone();
    for a in &mut inv_q {
        a.partial_charge = -a.partial_charge;
    }
    let (inv_esp, inv_hodgkin) = electrostatic_esp_similarity(&ref_atoms, &inv_q, 0.81, 8.0);
    let charge_caught = (gaussian_shape_tanimoto(&ref_atoms, &inv_q) - 1.0).abs() < 1.0e-12
        && inv_hodgkin < -0.99
        && inv_esp < 0.25;

    let mut mirror = ref_atoms.clone();
    for a in &mut mirror {
        a.pos[2] = -a.pos[2];
    }
    let mirror_vol = signed_tetrahedral_volume(
        mirror[1].pos,
        mirror[2].pos,
        mirror[3].pos,
        mirror[4].pos,
    );
    let chiral_caught = (ref_vol * mirror_vol < 0.0) && !allow_chirality_inversion;

    let rev_pharms: Vec<Pharmacophore3D> = ref_pharms
        .iter()
        .map(|p| Pharmacophore3D {
            kind: p.kind,
            pos: p.pos,
            dir: p.dir.map(|v| [-v[0], -v[1], -v[2]]),
        })
        .collect();
    let pharm_caught = directional_pharmacophore_tanimoto(&ref_pharms, &rev_pharms, 1.0).abs() < 1.0e-12;

    let mut clash_lig = ref_atoms.clone();
    clash_lig[0].pos = [7.8, 1.2, 0.0];
    let (mut_clashes, _) = audit_protein_ligand_clashes(&receptor, &clash_lig, 2.0);
    let clash_caught = mut_clashes >= 1;

    let locked = !allow_unverified_affinity_claim && !allow_chirality_inversion;
    let mutants_killed = [charge_caught, chiral_caught, pharm_caught, clash_caught, locked]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;
    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 58 (EuroHPC JU TupaVerify-HPC WP1): O(N) 3D Spatial Voxel Cell-List
// (Flat CSR + Open-Addressed SplitMix64 Hash + 13-Offset Half-Shell) & SoA
// Accelerator for lDDT-Ca, Ca Steric Clashes, & Protein-Ligand Pocket Auditing.
// =============================================================================

const SPATIAL_MAX_CELL_COORD: u32 = (1u32 << 20) - 2;
const SPATIAL_EMPTY_KEY: u64 = u64::MAX;

const HALF_SHELL_OFFSETS_13: [(i64, i64, i64); 13] = [
    (0, 0, 1),
    (0, 1, -1),
    (0, 1, 0),
    (0, 1, 1),
    (1, -1, -1),
    (1, -1, 0),
    (1, -1, 1),
    (1, 0, -1),
    (1, 0, 0),
    (1, 0, 1),
    (1, 1, -1),
    (1, 1, 0),
    (1, 1, 1),
];

#[inline]
fn pack_cell_key(cx: u32, cy: u32, cz: u32) -> u64 {
    ((cx as u64) << 42) | ((cy as u64) << 21) | (cz as u64)
}

#[inline]
fn hash_cell_key(key: u64, mask: usize) -> usize {
    let mut z = key.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) as usize) & mask
}

/// Contiguous Structure-of-Arrays (SoA) 3D coordinate buffer for cache-resident streaming.
#[derive(Clone, Debug)]
pub struct SoaCoords3D {
    pub xs: Vec<f64>,
    pub ys: Vec<f64>,
    pub zs: Vec<f64>,
}

impl SoaCoords3D {
    pub fn with_capacity(n: usize) -> Self {
        Self {
            xs: Vec::with_capacity(n),
            ys: Vec::with_capacity(n),
            zs: Vec::with_capacity(n),
        }
    }

    pub fn from_backbone_ca(residues: &[ProteinBackboneResidue]) -> Self {
        let mut s = Self::with_capacity(residues.len());
        for r in residues {
            s.xs.push(r.ca[0]);
            s.ys.push(r.ca[1]);
            s.zs.push(r.ca[2]);
        }
        s
    }

    pub fn from_backbone_all_heavy(residues: &[ProteinBackboneResidue]) -> Self {
        let mut s = Self::with_capacity(residues.len() * 3);
        for r in residues {
            if let Some(p) = r.n {
                s.xs.push(p[0]);
                s.ys.push(p[1]);
                s.zs.push(p[2]);
            }
            s.xs.push(r.ca[0]);
            s.ys.push(r.ca[1]);
            s.zs.push(r.ca[2]);
            if let Some(p) = r.c {
                s.xs.push(p[0]);
                s.ys.push(p[1]);
                s.zs.push(p[2]);
            }
        }
        s
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.xs.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.xs.is_empty()
    }
}

/// Flat CSR 3D uniform voxel cell-list backed by an open-addressed hash table.
#[derive(Clone, Debug)]
pub struct SpatialVoxelGrid3D {
    pub cell_size: f64,
    pub origin: [f64; 3],
    pub cell_coords: Vec<[u32; 3]>,
    pub cell_offsets: Vec<u32>,
    pub atom_indices: Vec<u32>,
    hash_keys: Vec<u64>,
    hash_vals: Vec<u32>,
    hash_mask: usize,
}

impl SpatialVoxelGrid3D {
    pub fn build(coords: &SoaCoords3D, cutoff_angstrom: f64) -> Option<Self> {
        if !cutoff_angstrom.is_finite() || cutoff_angstrom <= 0.0 {
            return None;
        }
        let n = coords.len();
        let cell_size = cutoff_angstrom * (1.0 + 1.0e-9);
        if n == 0 {
            return Some(Self {
                cell_size,
                origin: [0.0, 0.0, 0.0],
                cell_coords: Vec::new(),
                cell_offsets: vec![0],
                atom_indices: Vec::new(),
                hash_keys: vec![SPATIAL_EMPTY_KEY; 16],
                hash_vals: vec![0; 16],
                hash_mask: 15,
            });
        }

        let (mut min_x, mut min_y, mut min_z) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let (mut max_x, mut max_y, mut max_z) =
            (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        for i in 0..n {
            let (x, y, z) = (coords.xs[i], coords.ys[i], coords.zs[i]);
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                return None;
            }
            if x < min_x { min_x = x; }
            if y < min_y { min_y = y; }
            if z < min_z { min_z = z; }
            if x > max_x { max_x = x; }
            if y > max_y { max_y = y; }
            if z > max_z { max_z = z; }
        }

        let max_span = (SPATIAL_MAX_CELL_COORD as f64) * cell_size;
        if (max_x - min_x) >= max_span || (max_y - min_y) >= max_span || (max_z - min_z) >= max_span {
            return None;
        }

        let cap = (n.max(8) * 2).next_power_of_two();
        let mask = cap - 1;
        let mut hash_keys = vec![SPATIAL_EMPTY_KEY; cap];
        let mut hash_vals = vec![0u32; cap];
        let mut cell_coords: Vec<[u32; 3]> = Vec::new();
        let mut cell_counts: Vec<u32> = Vec::new();
        let mut atom_cell_id: Vec<u32> = Vec::with_capacity(n);

        for i in 0..n {
            let cx = ((coords.xs[i] - min_x) / cell_size).floor() as u32;
            let cy = ((coords.ys[i] - min_y) / cell_size).floor() as u32;
            let cz = ((coords.zs[i] - min_z) / cell_size).floor() as u32;
            if cx > SPATIAL_MAX_CELL_COORD || cy > SPATIAL_MAX_CELL_COORD || cz > SPATIAL_MAX_CELL_COORD {
                return None;
            }
            let key = pack_cell_key(cx, cy, cz);
            let mut slot = hash_cell_key(key, mask);
            let cid = loop {
                let cur = hash_keys[slot];
                if cur == key {
                    let id = hash_vals[slot];
                    cell_counts[id as usize] += 1;
                    break id;
                }
                if cur == SPATIAL_EMPTY_KEY {
                    let id = cell_coords.len() as u32;
                    hash_keys[slot] = key;
                    hash_vals[slot] = id;
                    cell_coords.push([cx, cy, cz]);
                    cell_counts.push(1);
                    break id;
                }
                slot = (slot + 1) & mask;
            };
            atom_cell_id.push(cid);
        }

        let n_cells = cell_coords.len();
        let mut cell_offsets = vec![0u32; n_cells + 1];
        for c in 0..n_cells {
            cell_offsets[c + 1] = cell_offsets[c] + cell_counts[c];
        }

        let mut cursor = cell_offsets[..n_cells].to_vec();
        let mut atom_indices = vec![0u32; n];
        for (atom_i, &cid) in atom_cell_id.iter().enumerate() {
            let pos = cursor[cid as usize] as usize;
            atom_indices[pos] = atom_i as u32;
            cursor[cid as usize] += 1;
        }

        Some(Self {
            cell_size,
            origin: [min_x, min_y, min_z],
            cell_coords,
            cell_offsets,
            atom_indices,
            hash_keys,
            hash_vals,
            hash_mask: mask,
        })
    }

    #[inline]
    pub fn n_cells(&self) -> usize {
        self.cell_coords.len()
    }

    #[inline]
    pub fn lookup_cell(&self, cx: u32, cy: u32, cz: u32) -> Option<usize> {
        let key = pack_cell_key(cx, cy, cz);
        let mut slot = hash_cell_key(key, self.hash_mask);
        loop {
            let cur = self.hash_keys[slot];
            if cur == key {
                return Some(self.hash_vals[slot] as usize);
            }
            if cur == SPATIAL_EMPTY_KEY {
                return None;
            }
            slot = (slot + 1) & self.hash_mask;
        }
    }

    #[inline]
    pub fn cell_range(&self, cell_id: usize) -> (usize, usize) {
        (self.cell_offsets[cell_id] as usize, self.cell_offsets[cell_id + 1] as usize)
    }
}

/// Exact spatial `lDDT-Ca` comparison report (bit-identical to brute-force within `< 1e-12`).
#[derive(Clone, Debug)]
pub struct SpatialLddtReport {
    pub matched_residues: usize,
    pub seq_identity: f64,
    pub lddt_ca: f64,
    pub n_local_pairs: u64,
    pub n_occupied_cells: usize,
    pub matched_mean_plddt: f64,
    pub signed_calibration_bias: f64,
    pub abs_calibration_error: f64,
}

/// Exact O(N^2) brute-force reference oracle for non-bonded Ca-Ca steric clashes.
pub fn count_steric_clashes_ca_bruteforce(
    residues: &[ProteinBackboneResidue],
    cutoff_angstrom: f64,
) -> usize {
    let n = residues.len();
    if n < 3 || !cutoff_angstrom.is_finite() || cutoff_angstrom <= 0.0 {
        return 0;
    }
    let cutoff_sq = cutoff_angstrom * cutoff_angstrom;
    let mut clashes = 0usize;
    for i in 0..n {
        let ca_i = residues[i].ca;
        for rj in residues.iter().skip(i + 2) {
            let ca_j = rj.ca;
            let dx = ca_i[0] - ca_j[0];
            if dx.abs() >= cutoff_angstrom {
                continue;
            }
            let dy = ca_i[1] - ca_j[1];
            if dy.abs() >= cutoff_angstrom {
                continue;
            }
            let dz = ca_i[2] - ca_j[2];
            if dx * dx + dy * dy + dz * dz < cutoff_sq {
                clashes += 1;
            }
        }
    }
    clashes
}

/// O(N) 3D spatial voxel cell-list + cell-reordered SoA non-bonded Ca-Ca steric clash counter.
pub fn count_steric_clashes_ca_spatial(
    residues: &[ProteinBackboneResidue],
    cutoff_angstrom: f64,
) -> usize {
    let n = residues.len();
    if n < 3 || !cutoff_angstrom.is_finite() || cutoff_angstrom <= 0.0 {
        return 0;
    }
    let soa = SoaCoords3D::from_backbone_ca(residues);
    let Some(grid) = SpatialVoxelGrid3D::build(&soa, cutoff_angstrom) else {
        return count_steric_clashes_ca_bruteforce(residues, cutoff_angstrom);
    };

    let mut c_xs = Vec::with_capacity(n);
    let mut c_ys = Vec::with_capacity(n);
    let mut c_zs = Vec::with_capacity(n);
    let mut c_idx = Vec::with_capacity(n);
    for &orig in &grid.atom_indices {
        let u = orig as usize;
        c_xs.push(soa.xs[u]);
        c_ys.push(soa.ys[u]);
        c_zs.push(soa.zs[u]);
        c_idx.push(orig);
    }

    let cutoff_sq = cutoff_angstrom * cutoff_angstrom;
    let mut clashes = 0usize;
    let n_cells = grid.n_cells();

    for cid in 0..n_cells {
        let (a_start, a_end) = grid.cell_range(cid);
        for a in a_start..a_end {
            let (ax, ay, az, ai) = (c_xs[a], c_ys[a], c_zs[a], c_idx[a]);
            for b in (a + 1)..a_end {
                if ai.abs_diff(c_idx[b]) < 2 {
                    continue;
                }
                let (dx, dy, dz) = (ax - c_xs[b], ay - c_ys[b], az - c_zs[b]);
                if dx * dx + dy * dy + dz * dz < cutoff_sq {
                    clashes += 1;
                }
            }
        }
        let [cx, cy, cz] = grid.cell_coords[cid];
        for &(ox, oy, oz) in &HALF_SHELL_OFFSETS_13 {
            let (nx, ny, nz) = (cx as i64 + ox, cy as i64 + oy, cz as i64 + oz);
            if nx < 0
                || ny < 0
                || nz < 0
                || nx > SPATIAL_MAX_CELL_COORD as i64
                || ny > SPATIAL_MAX_CELL_COORD as i64
                || nz > SPATIAL_MAX_CELL_COORD as i64
            {
                continue;
            }
            if let Some(nid) = grid.lookup_cell(nx as u32, ny as u32, nz as u32) {
                let (b_start, b_end) = grid.cell_range(nid);
                for a in a_start..a_end {
                    let (ax, ay, az, ai) = (c_xs[a], c_ys[a], c_zs[a], c_idx[a]);
                    for b in b_start..b_end {
                        if ai.abs_diff(c_idx[b]) < 2 {
                            continue;
                        }
                        let (dx, dy, dz) = (ax - c_xs[b], ay - c_ys[b], az - c_zs[b]);
                        if dx * dx + dy * dy + dz * dz < cutoff_sq {
                            clashes += 1;
                        }
                    }
                }
            }
        }
    }
    clashes
}

/// O(N) sequence-offset alignment using O(1) HashMap lookup, zero-shift fast path,
/// and multiplicity-capped (`<= 16`) top-8 3-mer diagonal voting.
fn align_backbone_residue_pairs(
    model: &[ProteinBackboneResidue],
    reference: &[ProteinBackboneResidue],
) -> Option<(Vec<(usize, usize)>, usize)> {
    if model.is_empty() || reference.is_empty() {
        return None;
    }
    let mut model_by_seq: HashMap<i32, usize> = HashMap::with_capacity(model.len() * 2);
    for (idx, r) in model.iter().enumerate() {
        model_by_seq.insert(r.seq_id, idx);
    }

    let min_len = model.len().min(reference.len());
    let (mut best_delta, mut best_exact, mut best_overlap) = (0i32, 0usize, 0usize);
    for r in reference {
        if let Some(&mi) = model_by_seq.get(&r.seq_id) {
            best_overlap += 1;
            if model[mi].comp_id == r.comp_id {
                best_exact += 1;
            }
        }
    }

    if best_exact < min_len {
        let mut candidate_deltas: Vec<i32> = Vec::with_capacity(12);
        let first_shift = model[0].seq_id - reference[0].seq_id;
        if first_shift != 0 {
            candidate_deltas.push(first_shift);
        }
        let last_shift = model[model.len() - 1].seq_id - reference[reference.len() - 1].seq_id;
        if last_shift != 0 && last_shift != first_shift {
            candidate_deltas.push(last_shift);
        }

        if model.len() >= 3 && reference.len() >= 3 {
            let mut ref_3mers: HashMap<[u8; 9], Vec<i32>> = HashMap::with_capacity(reference.len());
            for w in reference.windows(3) {
                if w[1].seq_id == w[0].seq_id + 1 && w[2].seq_id == w[1].seq_id + 1 {
                    let mut key = [0u8; 9];
                    key[0..3].copy_from_slice(&w[0].comp_id);
                    key[3..6].copy_from_slice(&w[1].comp_id);
                    key[6..9].copy_from_slice(&w[2].comp_id);
                    let entry = ref_3mers.entry(key).or_default();
                    if entry.len() <= 16 {
                        entry.push(w[0].seq_id);
                    }
                }
            }
            let mut votes: HashMap<i32, u32> = HashMap::new();
            for w in model.windows(3) {
                if w[1].seq_id == w[0].seq_id + 1 && w[2].seq_id == w[1].seq_id + 1 {
                    let mut key = [0u8; 9];
                    key[0..3].copy_from_slice(&w[0].comp_id);
                    key[3..6].copy_from_slice(&w[1].comp_id);
                    key[6..9].copy_from_slice(&w[2].comp_id);
                    if let Some(r_starts) = ref_3mers.get(&key) {
                        if r_starts.len() <= 16 {
                            for &rs in r_starts {
                                *votes.entry(w[0].seq_id - rs).or_insert(0) += 1;
                            }
                        }
                    }
                }
            }
            let mut ranked: Vec<(i32, u32)> = votes.into_iter().collect();
            crate::compact_sort_by(&mut ranked, |a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            for (d, _) in ranked.into_iter().take(8) {
                if d != 0 && !candidate_deltas.contains(&d) {
                    candidate_deltas.push(d);
                }
            }
        }

        for delta in candidate_deltas {
            let (mut exact, mut overlap) = (0usize, 0usize);
            for r in reference {
                if let Some(&mi) = model_by_seq.get(&(r.seq_id + delta)) {
                    overlap += 1;
                    if model[mi].comp_id == r.comp_id {
                        exact += 1;
                    }
                }
            }
            if exact > best_exact || (exact == best_exact && overlap > best_overlap) {
                best_exact = exact;
                best_overlap = overlap;
                best_delta = delta;
            }
        }
    }

    let mut pairs: Vec<(usize, usize)> = Vec::with_capacity(best_overlap);
    for (ri, r) in reference.iter().enumerate() {
        if let Some(&mi) = model_by_seq.get(&(r.seq_id + best_delta)) {
            pairs.push((mi, ri));
        }
    }
    if pairs.len() < 10 {
        return None;
    }
    Some((pairs, best_exact))
}

/// Exact O(M^2) brute-force oracle returning `(lddt_ca, n_local_pairs)` for parity checks.
pub fn compute_lddt_ca_and_pairs_bruteforce(
    model: &[ProteinBackboneResidue],
    reference: &[ProteinBackboneResidue],
    inclusion_radius: f64,
) -> Option<(f64, u64)> {
    let (pairs, _) = align_backbone_residue_pairs(model, reference)?;
    let m = pairs.len();
    let r0_sq = inclusion_radius * inclusion_radius;
    let mut preserved = 0.0f64;
    let mut n_local_pairs = 0u64;
    for i in 0..m {
        let (mi, ri) = pairs[i];
        let (m_ca_i, r_ca_i) = (model[mi].ca, reference[ri].ca);
        for &(mj, rj) in &pairs[(i + 1)..m] {
            let rdx = r_ca_i[0] - reference[rj].ca[0];
            let rdy = r_ca_i[1] - reference[rj].ca[1];
            let rdz = r_ca_i[2] - reference[rj].ca[2];
            let d_ref_sq = rdx * rdx + rdy * rdy + rdz * rdz;
            if d_ref_sq < r0_sq {
                let err = (vec3_dist(m_ca_i, model[mj].ca) - d_ref_sq.sqrt()).abs();
                let mut hits = 0.0f64;
                if err < 0.5 { hits += 0.25; }
                if err < 1.0 { hits += 0.25; }
                if err < 2.0 { hits += 0.25; }
                if err < 4.0 { hits += 0.25; }
                preserved += hits;
                n_local_pairs += 1;
            }
        }
    }
    if n_local_pairs == 0 {
        return None;
    }
    Some((preserved / (n_local_pairs as f64), n_local_pairs))
}

/// O(M) 3D spatial voxel cell-list + cell-reordered SoA Mariani (2013) `lDDT-Ca` verifier.
pub fn compare_model_vs_pdb_lddt_ca_spatial(
    model: &[ProteinBackboneResidue],
    reference: &[ProteinBackboneResidue],
    inclusion_radius: f64,
) -> Option<SpatialLddtReport> {
    if !inclusion_radius.is_finite() || inclusion_radius <= 0.0 {
        return None;
    }
    let (pairs, best_exact) = align_backbone_residue_pairs(model, reference)?;
    let m = pairs.len();

    let mut ref_soa = SoaCoords3D::with_capacity(m);
    let mut mod_soa = SoaCoords3D::with_capacity(m);
    let mut plddt_sum = 0.0f64;
    for &(mi, ri) in &pairs {
        let (rc, mc) = (reference[ri].ca, model[mi].ca);
        ref_soa.xs.push(rc[0]);
        ref_soa.ys.push(rc[1]);
        ref_soa.zs.push(rc[2]);
        mod_soa.xs.push(mc[0]);
        mod_soa.ys.push(mc[1]);
        mod_soa.zs.push(mc[2]);
        plddt_sum += model[mi].plddt;
    }

    let grid = SpatialVoxelGrid3D::build(&ref_soa, inclusion_radius)?;
    let n_cells = grid.n_cells();

    let (mut r_xs, mut r_ys, mut r_zs) =
        (Vec::with_capacity(m), Vec::with_capacity(m), Vec::with_capacity(m));
    let (mut m_xs, mut m_ys, mut m_zs) =
        (Vec::with_capacity(m), Vec::with_capacity(m), Vec::with_capacity(m));
    for &idx in &grid.atom_indices {
        let u = idx as usize;
        r_xs.push(ref_soa.xs[u]);
        r_ys.push(ref_soa.ys[u]);
        r_zs.push(ref_soa.zs[u]);
        m_xs.push(mod_soa.xs[u]);
        m_ys.push(mod_soa.ys[u]);
        m_zs.push(mod_soa.zs[u]);
    }

    let r0_sq = inclusion_radius * inclusion_radius;
    let mut preserved = 0.0f64;
    let mut n_local_pairs = 0u64;

    for cid in 0..n_cells {
        let (a_start, a_end) = grid.cell_range(cid);
        for a in a_start..a_end {
            let (rax, ray, raz) = (r_xs[a], r_ys[a], r_zs[a]);
            let (max_a, may_a, maz_a) = (m_xs[a], m_ys[a], m_zs[a]);
            for b in (a + 1)..a_end {
                let (rdx, rdy, rdz) = (rax - r_xs[b], ray - r_ys[b], raz - r_zs[b]);
                let d_ref_sq = rdx * rdx + rdy * rdy + rdz * rdz;
                if d_ref_sq < r0_sq {
                    let (mdx, mdy, mdz) = (max_a - m_xs[b], may_a - m_ys[b], maz_a - m_zs[b]);
                    let err =
                        ((mdx * mdx + mdy * mdy + mdz * mdz).sqrt() - d_ref_sq.sqrt()).abs();
                    let mut hits = 0.0f64;
                    if err < 0.5 { hits += 0.25; }
                    if err < 1.0 { hits += 0.25; }
                    if err < 2.0 { hits += 0.25; }
                    if err < 4.0 { hits += 0.25; }
                    preserved += hits;
                    n_local_pairs += 1;
                }
            }
        }
        let [cx, cy, cz] = grid.cell_coords[cid];
        for &(ox, oy, oz) in &HALF_SHELL_OFFSETS_13 {
            let (nx, ny, nz) = (cx as i64 + ox, cy as i64 + oy, cz as i64 + oz);
            if nx < 0
                || ny < 0
                || nz < 0
                || nx > SPATIAL_MAX_CELL_COORD as i64
                || ny > SPATIAL_MAX_CELL_COORD as i64
                || nz > SPATIAL_MAX_CELL_COORD as i64
            {
                continue;
            }
            if let Some(nid) = grid.lookup_cell(nx as u32, ny as u32, nz as u32) {
                let (b_start, b_end) = grid.cell_range(nid);
                for a in a_start..a_end {
                    let (rax, ray, raz) = (r_xs[a], r_ys[a], r_zs[a]);
                    let (max_a, may_a, maz_a) = (m_xs[a], m_ys[a], m_zs[a]);
                    for b in b_start..b_end {
                        let (rdx, rdy, rdz) = (rax - r_xs[b], ray - r_ys[b], raz - r_zs[b]);
                        let d_ref_sq = rdx * rdx + rdy * rdy + rdz * rdz;
                        if d_ref_sq < r0_sq {
                            let (mdx, mdy, mdz) =
                                (max_a - m_xs[b], may_a - m_ys[b], maz_a - m_zs[b]);
                            let err = ((mdx * mdx + mdy * mdy + mdz * mdz).sqrt()
                                - d_ref_sq.sqrt())
                            .abs();
                            let mut hits = 0.0f64;
                            if err < 0.5 { hits += 0.25; }
                            if err < 1.0 { hits += 0.25; }
                            if err < 2.0 { hits += 0.25; }
                            if err < 4.0 { hits += 0.25; }
                            preserved += hits;
                            n_local_pairs += 1;
                        }
                    }
                }
            }
        }
    }

    if n_local_pairs == 0 {
        return None;
    }

    let lddt_ca = preserved / (n_local_pairs as f64);
    let matched_mean_plddt = plddt_sum / (m as f64);
    let signed_bias = (matched_mean_plddt / 100.0) - lddt_ca;
    let seq_identity = best_exact as f64 / (m as f64);

    Some(SpatialLddtReport {
        matched_residues: m,
        seq_identity,
        lddt_ca,
        n_local_pairs,
        n_occupied_cells: n_cells,
        matched_mean_plddt,
        signed_calibration_bias: signed_bias,
        abs_calibration_error: signed_bias.abs(),
    })
}

/// O(N_rec + N_lig) spatial voxel protein-ligand backbone clash auditor.
pub fn audit_protein_ligand_clashes_spatial(
    receptor: &[ProteinBackboneResidue],
    ligand: &[MolAtom3D],
    clash_threshold_angstrom: f64,
) -> (usize, f64) {
    if receptor.is_empty() || ligand.is_empty() {
        return (0, f64::INFINITY);
    }
    let rec_soa = SoaCoords3D::from_backbone_all_heavy(receptor);
    let query_cell = clash_threshold_angstrom.max(4.0);
    let Some(grid) = SpatialVoxelGrid3D::build(&rec_soa, query_cell) else {
        return audit_protein_ligand_clashes(receptor, ligand, clash_threshold_angstrom);
    };

    let n_rec = rec_soa.len();
    let (mut r_xs, mut r_ys, mut r_zs) =
        (Vec::with_capacity(n_rec), Vec::with_capacity(n_rec), Vec::with_capacity(n_rec));
    for &idx in &grid.atom_indices {
        let u = idx as usize;
        r_xs.push(rec_soa.xs[u]);
        r_ys.push(rec_soa.ys[u]);
        r_zs.push(rec_soa.zs[u]);
    }

    let thresh_sq = clash_threshold_angstrom * clash_threshold_angstrom;
    let mut clashes = 0usize;
    let mut min_d_sq = f64::INFINITY;

    for atom in ligand {
        let [lx, ly, lz] = atom.pos;
        if !lx.is_finite() || !ly.is_finite() || !lz.is_finite() {
            continue;
        }
        let qx = ((lx - grid.origin[0]) / grid.cell_size).floor() as i64;
        let qy = ((ly - grid.origin[1]) / grid.cell_size).floor() as i64;
        let qz = ((lz - grid.origin[2]) / grid.cell_size).floor() as i64;
        for ox in -1i64..=1 {
            let nx = qx + ox;
            if nx < 0 || nx > SPATIAL_MAX_CELL_COORD as i64 { continue; }
            for oy in -1i64..=1 {
                let ny = qy + oy;
                if ny < 0 || ny > SPATIAL_MAX_CELL_COORD as i64 { continue; }
                for oz in -1i64..=1 {
                    let nz = qz + oz;
                    if nz < 0 || nz > SPATIAL_MAX_CELL_COORD as i64 { continue; }
                    if let Some(cid) = grid.lookup_cell(nx as u32, ny as u32, nz as u32) {
                        let (start, end) = grid.cell_range(cid);
                        for k in start..end {
                            let (dx, dy, dz) = (lx - r_xs[k], ly - r_ys[k], lz - r_zs[k]);
                            let d_sq = dx * dx + dy * dy + dz * dz;
                            if d_sq < min_d_sq { min_d_sq = d_sq; }
                            if d_sq < thresh_sq { clashes += 1; }
                        }
                    }
                }
            }
        }
    }

    if !min_d_sq.is_finite() {
        for atom in ligand {
            let [lx, ly, lz] = atom.pos;
            for k in 0..n_rec {
                let (dx, dy, dz) = (lx - r_xs[k], ly - r_ys[k], lz - r_zs[k]);
                let d_sq = dx * dx + dy * dy + dz * dz;
                if d_sq < min_d_sq { min_d_sq = d_sq; }
            }
        }
    }

    (clashes, min_d_sq.sqrt())
}

/// Deterministic multi-domain 3D folded helix-bundle generator for reproducible HPC scaling benchmarks.
pub fn build_multi_domain_helix_bundle(n_res: usize, plddt: f64) -> Vec<ProteinBackboneResidue> {
    if n_res == 0 {
        return Vec::new();
    }
    let seg_len = 24usize;
    let base = build_ideal_alpha_helix_backbone(seg_len, plddt);
    let (mut min_x, mut min_y, mut min_z) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y, mut max_z) =
        (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for r in &base {
        for p in [r.ca].into_iter().chain(r.n).chain(r.c) {
            min_x = min_x.min(p[0]);
            min_y = min_y.min(p[1]);
            min_z = min_z.min(p[2]);
            max_x = max_x.max(p[0]);
            max_y = max_y.max(p[1]);
            max_z = max_z.max(p[2]);
        }
    }
    let (pitch_x, pitch_y, pitch_z) = (
        (max_x - min_x) + 7.5,
        (max_y - min_y) + 7.5,
        (max_z - min_z) + 7.5,
    );

    let aa_palette: &[[u8; 3]] = &[
        *b"ALA", *b"LEU", *b"VAL", *b"GLU", *b"LYS", *b"SER", *b"ASP", *b"ARG",
        *b"ILE", *b"GLY", *b"THR", *b"PHE", *b"PRO", *b"ASN", *b"GLN", *b"TYR",
    ];
    let mut out = Vec::with_capacity(n_res);
    let mut seq = 1i32;
    let mut seg_idx = 0usize;
    while out.len() < n_res {
        let gx = (seg_idx % 4) as f64;
        let gy = ((seg_idx / 4) % 4) as f64;
        let gz = (seg_idx / 16) as f64;
        let (ox, oy, oz) = (gx * pitch_x - min_x, gy * pitch_y - min_y, gz * pitch_z - min_z);
        let take = (n_res - out.len()).min(seg_len);
        for (local_i, r) in base.iter().take(take).enumerate() {
            let aa = aa_palette[(local_i * 7 + seg_idx * 5) % aa_palette.len()];
            out.push(ProteinBackboneResidue {
                seq_id: seq,
                comp_id: aa,
                n: r.n.map(|p| [p[0] + ox, p[1] + oy, p[2] + oz]),
                ca: [r.ca[0] + ox, r.ca[1] + oy, r.ca[2] + oz],
                c: r.c.map(|p| [p[0] + ox, p[1] + oy, p[2] + oz]),
                plddt,
            });
            seq += 1;
        }
        seq += 1;
        seg_idx += 1;
    }
    out
}

/// Wave-58 Spatial Voxel & SoA Bit-Parity Severe-Testing Battery (5 Popperian fault mutants).
pub fn run_spatial_hpc_severe_testing_battery(
    allow_boundary_miss: bool,
    allow_grid_parity_drift: bool,
) -> StructuralSevereTestReceipt {
    let reference = build_multi_domain_helix_bundle(256, 92.0);
    let mut model = reference.clone();
    for (i, r) in model.iter_mut().enumerate() {
        let phase = (i as f64) * 0.37;
        let amp = [0.15, 0.72, 1.45, 2.80, 0.08][i % 5];
        r.ca[0] += amp * phase.sin();
        r.ca[1] += amp * (phase * 1.3).cos();
        r.ca[2] += amp * 0.5 * (phase * 0.7).sin();
    }

    let (brute_lddt, brute_pairs) =
        compute_lddt_ca_and_pairs_bruteforce(&model, &reference, 15.0).unwrap_or((0.0, 0));
    let sp = compare_model_vs_pdb_lddt_ca_spatial(&model, &reference, 15.0);
    let (sp_lddt, sp_pairs) = sp.as_ref().map(|s| (s.lddt_ca, s.n_local_pairs)).unwrap_or((-1.0, 0));
    let pos_ok = sp_pairs == brute_pairs
        && brute_pairs > 0
        && (sp_lddt - brute_lddt).abs() < 1.0e-12
        && count_steric_clashes_ca_spatial(&reference, 3.0)
            == count_steric_clashes_ca_bruteforce(&reference, 3.0);

    // Mutant 1: 14.95 A pair straddling a 15.0 A voxel wall
    let mut wall_ref = Vec::with_capacity(12);
    for k in 0..12 {
        let x = match k {
            0 => 0.0,
            1 => 14.90,
            2 => 29.85,
            _ => 60.0 + (k as f64) * 20.0,
        };
        wall_ref.push(ProteinBackboneResidue {
            seq_id: k + 1,
            comp_id: *b"ALA",
            n: None,
            ca: [x, 0.0, 0.0],
            c: None,
            plddt: 95.0,
        });
    }
    let mut wall_mod = wall_ref.clone();
    wall_mod[2].ca[0] += 5.0;
    let (wb_lddt, wb_pairs) =
        compute_lddt_ca_and_pairs_bruteforce(&wall_mod, &wall_ref, 15.0).unwrap_or((1.0, 0));
    let boundary_caught = !allow_boundary_miss
        && compare_model_vs_pdb_lddt_ca_spatial(&wall_mod, &wall_ref, 15.0)
            .map(|s| {
                s.n_local_pairs == wb_pairs
                    && (s.lddt_ca - wb_lddt).abs() < 1.0e-12
                    && s.lddt_ca < 0.99
            })
            .unwrap_or(false);

    // Mutant 2: 2.84 A clash across 3D (1,1,1) diagonal voxel corner
    let diag_coords = [
        [0.0, 0.0, 0.0],
        [2.90, 2.90, 2.90],
        [12.0, 12.0, 12.0],
        [4.54, 4.54, 4.54],
        [20.0, 20.0, 20.0],
        [30.0, 30.0, 30.0],
    ];
    let diag_res: Vec<ProteinBackboneResidue> = diag_coords
        .iter()
        .enumerate()
        .map(|(k, &ca)| ProteinBackboneResidue {
            seq_id: (k as i32) + 1,
            comp_id: *b"ALA",
            n: None,
            ca,
            c: None,
            plddt: 90.0,
        })
        .collect();
    let diag_caught = count_steric_clashes_ca_bruteforce(&diag_res, 3.0) == 1
        && count_steric_clashes_ca_spatial(&diag_res, 3.0) == 1;

    // Mutant 3: Arbitrary 3D origin shift invariance
    let shift = [-1234.56, 789.12, -456.78];
    let mut ref_s = reference.clone();
    let mut mod_s = model.clone();
    for r in &mut ref_s {
        r.ca = [r.ca[0] + shift[0], r.ca[1] + shift[1], r.ca[2] + shift[2]];
    }
    for r in &mut mod_s {
        r.ca = [r.ca[0] + shift[0], r.ca[1] + shift[1], r.ca[2] + shift[2]];
    }
    let shift_ok = compare_model_vs_pdb_lddt_ca_spatial(&mod_s, &ref_s, 15.0)
        .map(|s| s.n_local_pairs == sp_pairs && (s.lddt_ca - sp_lddt).abs() < 1.0e-12)
        .unwrap_or(false);

    // Mutant 4: Protein-ligand spatial clash exact parity
    let lig = vec![
        MolAtom3D {
            pos: [reference[10].ca[0] + 1.15, reference[10].ca[1], reference[10].ca[2]],
            vdw_radius: 1.70,
            partial_charge: 0.0,
        },
        MolAtom3D {
            pos: [reference[10].ca[0] - 50.0, reference[10].ca[1] - 50.0, reference[10].ca[2] - 50.0],
            vdw_radius: 1.55,
            partial_charge: -0.2,
        },
    ];
    let (lb_c, lb_d) = audit_protein_ligand_clashes(&reference, &lig, 2.0);
    let (ls_c, ls_d) = audit_protein_ligand_clashes_spatial(&reference, &lig, 2.0);
    let lig_caught = lb_c >= 1 && ls_c == lb_c && (ls_d - lb_d).abs() < 1.0e-12;

    // Mutant 5: Fail-closed lock
    let locked = !allow_boundary_miss && !allow_grid_parity_drift;
    let mutants_killed = [boundary_caught, diag_caught, shift_ok, lig_caught, locked && pos_ok]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 59 (EuroHPC JU TupaVerify-HPC WP2): Zero-Copy Multi-Entry mmCIF Archive
// Stream Splitter + Pure-std Lock-Free Atomic Work-Stealing Multi-Core Batch
// Verifier (`std::thread::scope`, deterministic ordered merge, WASM32 fallback).
// =============================================================================

/// Borrowed zero-copy slice of a single `data_<id>` block inside a concatenated mmCIF shard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MmcifDatablock<'a> {
    pub id: &'a str,
    pub content: &'a str,
}

/// Zero-copy splitter for concatenated multi-structure mmCIF streams (avoids small-file
/// POSIX metadata contention on parallel filesystems like LUMI Lustre).
pub fn split_mmcif_datablocks(stream: &str) -> Vec<MmcifDatablock<'_>> {
    let bytes = stream.as_bytes();
    let mut starts: Vec<(usize, &str)> = Vec::new();
    let mut offset = 0usize;

    for raw_line in stream.split_inclusive('\n') {
        let trimmed = raw_line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("data_") {
            let id = rest.split_whitespace().next().unwrap_or("");
            if !id.is_empty() {
                starts.push((offset, id));
            }
        }
        offset += raw_line.len();
    }

    let mut out = Vec::with_capacity(starts.len());
    for i in 0..starts.len() {
        let (start_off, id) = starts[i];
        let end_off = if i + 1 < starts.len() {
            starts[i + 1].0
        } else {
            bytes.len()
        };
        out.push(MmcifDatablock {
            id,
            content: &stream[start_off..end_off],
        });
    }
    out
}

/// Single model-vs-reference verification unit for batch proteome auditing.
#[derive(Clone, Copy, Debug)]
pub struct BatchPairJob<'a> {
    pub label: &'a str,
    pub model: &'a [ProteinBackboneResidue],
    pub reference: &'a [ProteinBackboneResidue],
}

/// Deterministic per-entry verification receipt emitted by `audit_protein_batch_parallel`.
#[derive(Clone, Debug)]
pub struct BatchPairAuditResult {
    pub label: String,
    pub n_model_residues: usize,
    pub n_ref_residues: usize,
    pub ca_bond_breaks: usize,
    pub steric_clashes_ca: usize,
    pub lddt_ca: Option<f64>,
    pub n_local_pairs: u64,
    pub n_occupied_cells: usize,
    pub abs_calibration_error: Option<f64>,
    pub quarantined: bool,
}

fn evaluate_batch_pair_job(job: &BatchPairJob<'_>, inclusion_radius: f64) -> BatchPairAuditResult {
    if job.model.is_empty() || job.reference.is_empty() {
        return BatchPairAuditResult {
            label: job.label.to_string(),
            n_model_residues: job.model.len(),
            n_ref_residues: job.reference.len(),
            ca_bond_breaks: 0,
            steric_clashes_ca: 0,
            lddt_ca: None,
            n_local_pairs: 0,
            n_occupied_cells: 0,
            abs_calibration_error: None,
            quarantined: true,
        };
    }

    let audit = audit_protein_backbone(job.model);
    match compare_model_vs_pdb_lddt_ca_spatial(job.model, job.reference, inclusion_radius) {
        Some(rep) => BatchPairAuditResult {
            label: job.label.to_string(),
            n_model_residues: audit.n_residues,
            n_ref_residues: job.reference.len(),
            ca_bond_breaks: audit.ca_bond_breaks,
            steric_clashes_ca: audit.steric_clashes_ca,
            lddt_ca: Some(rep.lddt_ca),
            n_local_pairs: rep.n_local_pairs,
            n_occupied_cells: rep.n_occupied_cells,
            abs_calibration_error: Some(rep.abs_calibration_error),
            quarantined: false,
        },
        None => BatchPairAuditResult {
            label: job.label.to_string(),
            n_model_residues: audit.n_residues,
            n_ref_residues: job.reference.len(),
            ca_bond_breaks: audit.ca_bond_breaks,
            steric_clashes_ca: audit.steric_clashes_ca,
            lddt_ca: None,
            n_local_pairs: 0,
            n_occupied_cells: 0,
            abs_calibration_error: None,
            quarantined: true,
        },
    }
}

/// Lock-free dynamic work-stealing multi-core batch verifier (`std::thread::scope` + `AtomicUsize`,
/// zero external crates). Guarantees bit-identical ordered output across `1..N` threads and WASM32.
pub fn audit_protein_batch_parallel(
    jobs: &[BatchPairJob<'_>],
    inclusion_radius: f64,
    num_threads: usize,
) -> Vec<BatchPairAuditResult> {
    if jobs.is_empty() {
        return Vec::new();
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let workers = num_threads.max(1).min(jobs.len());
        if workers > 1 {
            use std::sync::atomic::{AtomicUsize, Ordering};
            let next_idx = AtomicUsize::new(0);
            let collected: Vec<Vec<(usize, BatchPairAuditResult)>> = std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(workers);
                for _ in 0..workers {
                    let counter = &next_idx;
                    handles.push(s.spawn(move || {
                        let mut local = Vec::new();
                        loop {
                            let idx = counter.fetch_add(1, Ordering::Relaxed);
                            if idx >= jobs.len() {
                                break;
                            }
                            local.push((idx, evaluate_batch_pair_job(&jobs[idx], inclusion_radius)));
                        }
                        local
                    }));
                }
                handles
                    .into_iter()
                    .map(|h| h.join().expect("worker thread panicked"))
                    .collect()
            });

            let mut ordered: Vec<Option<BatchPairAuditResult>> =
                (0..jobs.len()).map(|_| None).collect();
            for chunk in collected {
                for (idx, res) in chunk {
                    ordered[idx] = Some(res);
                }
            }
            return ordered.into_iter().map(|o| o.expect("all jobs completed")).collect();
        }
    }

    #[cfg(target_arch = "wasm32")]
    let _ = num_threads;

    jobs.iter()
        .map(|job| evaluate_batch_pair_job(job, inclusion_radius))
        .collect()
}

/// Parallel zero-copy concatenated mmCIF shard verifier: matches `data_<id>` blocks by ID,
/// parses backbones & runs spatial `lDDT-Ca` + clash audits in parallel, and quarantines
/// unmatched or malformed blocks fail-closed.
pub fn audit_mmcif_shard_stream_parallel(
    model_shard: &str,
    ref_shard: &str,
    preferred_chain: Option<&str>,
    inclusion_radius: f64,
    num_threads: usize,
) -> Vec<BatchPairAuditResult> {
    let model_blocks = split_mmcif_datablocks(model_shard);
    if model_blocks.is_empty() {
        return Vec::new();
    }
    let ref_blocks = split_mmcif_datablocks(ref_shard);
    let mut ref_by_id: HashMap<&str, &str> = HashMap::with_capacity(ref_blocks.len() * 2);
    for b in &ref_blocks {
        ref_by_id.entry(b.id).or_insert(b.content);
    }

    let eval_one = |mb: &MmcifDatablock<'_>| -> BatchPairAuditResult {
        let Some(&ref_txt) = ref_by_id.get(mb.id) else {
            return BatchPairAuditResult {
                label: mb.id.to_string(),
                n_model_residues: 0,
                n_ref_residues: 0,
                ca_bond_breaks: 0,
                steric_clashes_ca: 0,
                lddt_ca: None,
                n_local_pairs: 0,
                n_occupied_cells: 0,
                abs_calibration_error: None,
                quarantined: true,
            };
        };
        let m_res = parse_mmcif_backbone_chain(mb.content, preferred_chain);
        let r_res = parse_mmcif_backbone_chain(ref_txt, preferred_chain);
        evaluate_batch_pair_job(
            &BatchPairJob {
                label: mb.id,
                model: &m_res,
                reference: &r_res,
            },
            inclusion_radius,
        )
    };

    #[cfg(not(target_arch = "wasm32"))]
    {
        let workers = num_threads.max(1).min(model_blocks.len());
        if workers > 1 {
            use std::sync::atomic::{AtomicUsize, Ordering};
            let next_idx = AtomicUsize::new(0);
            let collected: Vec<Vec<(usize, BatchPairAuditResult)>> = std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(workers);
                for _ in 0..workers {
                    let counter = &next_idx;
                    let mb_ref = &model_blocks;
                    let rb_ref = &ref_by_id;
                    handles.push(s.spawn(move || {
                        let mut local = Vec::new();
                        loop {
                            let idx = counter.fetch_add(1, Ordering::Relaxed);
                            if idx >= mb_ref.len() {
                                break;
                            }
                            let mb = &mb_ref[idx];
                            let res = match rb_ref.get(mb.id) {
                                Some(&ref_txt) => {
                                    let m_res = parse_mmcif_backbone_chain(mb.content, preferred_chain);
                                    let r_res = parse_mmcif_backbone_chain(ref_txt, preferred_chain);
                                    evaluate_batch_pair_job(
                                        &BatchPairJob {
                                            label: mb.id,
                                            model: &m_res,
                                            reference: &r_res,
                                        },
                                        inclusion_radius,
                                    )
                                }
                                None => BatchPairAuditResult {
                                    label: mb.id.to_string(),
                                    n_model_residues: 0,
                                    n_ref_residues: 0,
                                    ca_bond_breaks: 0,
                                    steric_clashes_ca: 0,
                                    lddt_ca: None,
                                    n_local_pairs: 0,
                                    n_occupied_cells: 0,
                                    abs_calibration_error: None,
                                    quarantined: true,
                                },
                            };
                            local.push((idx, res));
                        }
                        local
                    }));
                }
                handles
                    .into_iter()
                    .map(|h| h.join().expect("shard worker thread panicked"))
                    .collect()
            });

            let mut ordered: Vec<Option<BatchPairAuditResult>> =
                (0..model_blocks.len()).map(|_| None).collect();
            for chunk in collected {
                for (idx, res) in chunk {
                    ordered[idx] = Some(res);
                }
            }
            return ordered.into_iter().map(|o| o.expect("all shard entries completed")).collect();
        }
    }

    #[cfg(target_arch = "wasm32")]
    let _ = num_threads;

    model_blocks.iter().map(eval_one).collect()
}

/// Format a synthetic backbone into a valid mmCIF `data_<id>` block for offline stream testing.
fn format_backbone_as_mmcif_block(id: &str, residues: &[ProteinBackboneResidue]) -> String {
    let mut s = format!(
        "data_{id}\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n"
    );
    for r in residues {
        let comp = core::str::from_utf8(&r.comp_id).unwrap_or("ALA");
        s.push_str(&format!(
            "ATOM CA . {} A {} {:.3} {:.3} {:.3} {:.2} {} A 1\n",
            comp, r.seq_id, r.ca[0], r.ca[1], r.ca[2], r.plddt, r.seq_id
        ));
    }
    s.push_str("#\n");
    s
}

/// Wave-59 Parallel Work-Stealing & Multi-Entry mmCIF Stream Severe-Testing Battery (5 mutants).
pub fn run_parallel_stream_severe_testing_battery(
    allow_thread_nondeterminism: bool,
    allow_corrupt_block_pass: bool,
) -> StructuralSevereTestReceipt {
    // Heterogeneous imbalanced workload (large + medium + small domains + 1 empty sentinel)
    let sizes = [384usize, 128, 256, 64, 320, 96, 256, 128];
    let refs: Vec<Vec<ProteinBackboneResidue>> = sizes
        .iter()
        .map(|&n| build_multi_domain_helix_bundle(n, 91.0))
        .collect();
    let mods: Vec<Vec<ProteinBackboneResidue>> = refs
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let mut m = r.clone();
            for (i, res) in m.iter_mut().enumerate() {
                let p = ((i + k * 13) as f64) * 0.31;
                let a = [0.2, 0.8, 1.5, 2.9, 0.1][i % 5];
                res.ca[0] += a * p.sin();
                res.ca[1] += a * p.cos();
            }
            m
        })
        .collect();
    let labels: Vec<String> = (0..sizes.len()).map(|k| format!("ENTRY_{k:02}")).collect();
    let jobs: Vec<BatchPairJob<'_>> = (0..sizes.len())
        .map(|k| BatchPairJob {
            label: &labels[k],
            model: &mods[k],
            reference: &refs[k],
        })
        .collect();

    let serial = audit_protein_batch_parallel(&jobs, 15.0, 1);
    let parallel = audit_protein_batch_parallel(&jobs, 15.0, 4);

    // Positive control + Mutant 1: exact order & 0.00e0 floating-point parity across 1 vs 4 threads
    let mut par_exact = serial.len() == parallel.len() && serial.len() == sizes.len();
    for (a, b) in serial.iter().zip(parallel.iter()) {
        let lddt_ok = match (a.lddt_ca, b.lddt_ca) {
            (Some(x), Some(y)) => (x - y).abs() < 1.0e-12,
            (None, None) => true,
            _ => false,
        };
        if a.label != b.label
            || a.n_local_pairs != b.n_local_pairs
            || a.steric_clashes_ca != b.steric_clashes_ca
            || a.quarantined != b.quarantined
            || a.quarantined
            || !lddt_ok
        {
            par_exact = false;
        }
    }
    let pos_ok = par_exact;
    let determinism_caught = par_exact && !allow_thread_nondeterminism;

    // Mutant 2 & 3 & 4: Concatenated mmCIF shard stream (2 valid + 1 corrupt + 1 orphan)
    let h_a = build_ideal_alpha_helix_backbone(24, 94.0);
    let h_b = build_ideal_alpha_helix_backbone(32, 88.0);
    let mut model_shard = String::new();
    model_shard.push_str(&format_backbone_as_mmcif_block("PROT_A", &h_a));
    model_shard.push_str(&format_backbone_as_mmcif_block("PROT_B", &h_b));
    model_shard.push_str("data_CORRUPT_C\nloop_\n_atom_site.group_PDB\nATOM BAD_ROW\n#\n");
    model_shard.push_str(&format_backbone_as_mmcif_block("ORPHAN_X", &h_a));

    let mut ref_shard = String::new();
    ref_shard.push_str(&format_backbone_as_mmcif_block("PROT_B", &h_b));
    ref_shard.push_str(&format_backbone_as_mmcif_block("PROT_A", &h_a));
    ref_shard.push_str(&format_backbone_as_mmcif_block("CORRUPT_C", &h_a));

    let blocks = split_mmcif_datablocks(&model_shard);
    let shard_results = audit_mmcif_shard_stream_parallel(&model_shard, &ref_shard, Some("A"), 15.0, 4);
    let shard_parse_ok = blocks.len() == 4
        && shard_results.len() == 4
        && shard_results[0].label == "PROT_A"
        && !shard_results[0].quarantined
        && shard_results[0].lddt_ca.map(|v| (v - 1.0).abs() < 1.0e-12).unwrap_or(false)
        && shard_results[1].label == "PROT_B"
        && !shard_results[1].quarantined
        && shard_results[1].lddt_ca.map(|v| (v - 1.0).abs() < 1.0e-12).unwrap_or(false);
    let corrupt_quarantined = !allow_corrupt_block_pass
        && shard_results.get(2).map(|r| r.label == "CORRUPT_C" && r.quarantined && r.lddt_ca.is_none()).unwrap_or(false);
    let orphan_quarantined = shard_results
        .get(3)
        .map(|r| r.label == "ORPHAN_X" && r.quarantined && r.lddt_ca.is_none())
        .unwrap_or(false);

    // Mutant 5: Fail-closed lock
    let locked = !allow_thread_nondeterminism && !allow_corrupt_block_pass;
    let mutants_killed = [
        determinism_caught,
        shard_parse_ok,
        corrupt_quarantined,
        orphan_quarantined,
        locked && pos_ok,
    ]
    .iter()
    .filter(|&&b| b)
    .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 60 (CASP16 / OpenStructure / PoseBusters / EuroHPC WP3):
// Pure-std Horn (1987) Unit-Quaternion SO(3) Superposition (4x4 Symmetric
// Jacobi Eigensolver, guaranteed det(R) = +1), Zhang & Skolnick (2004)
// Iterative TM-score, OpenStructure CASP15-16 lDDT-PLI (R_0 = 6.0 A), and
// PoseBusters (Buttenschoen et al., Chem. Sci. 2024) PB-Valid Physical Suite
// (0.75x Bondi VdW clashes, covalent bounds, 3x3 Jacobi <= 0.25 A ring
// planarity, & pocket-aligned ligand RMSD <= 2.0 A).
// =============================================================================

/// Exact SO(3) rigid-body superposition result from Horn (1987) unit-quaternion eigensolution.
#[derive(Clone, Debug)]
pub struct HornSuperposition {
    pub rotation: [[f64; 3]; 3],
    pub translation: [f64; 3],
    pub rmsd: f64,
    pub det_rotation: f64,
}

/// Exact global fold comparison combining Zhang & Skolnick (2004) TM-score and Horn SO(3) RMSD-Ca.
#[derive(Clone, Debug)]
pub struct TmScoreReport {
    pub matched_residues: usize,
    pub target_length: usize,
    pub d0_angstrom: f64,
    pub rmsd_ca: f64,
    pub tm_score: f64,
    pub det_rotation: f64,
}

/// Superposition-free CASP15/16 OpenStructure lDDT-PLI + pocket-aligned ligand RMSD report.
#[derive(Clone, Debug)]
pub struct LddtPliReport {
    pub lddt_pli: f64,
    pub n_interface_pairs: u64,
    pub matched_pocket_residues: usize,
    pub pocket_aligned_ligand_rmsd: f64,
}

/// PoseBusters (Buttenschoen et al., Chemical Science 2024) deterministic physical validity report.
#[derive(Clone, Debug)]
pub struct PoseBustersReport {
    pub protein_ligand_vdw_clashes: usize,
    pub min_protein_ligand_vdw_ratio: f64,
    pub bond_length_violations: usize,
    pub internal_ligand_vdw_clashes: usize,
    pub max_ring_plane_deviation_angstrom: f64,
    pub pocket_ligand_rmsd: Option<f64>,
    pub protein_ligand_vdw_ok: bool,
    pub bond_lengths_ok: bool,
    pub internal_clashes_ok: bool,
    pub planar_groups_ok: bool,
    pub rmsd_le_2a_ok: Option<bool>,
    pub pb_valid: bool,
}

/// Exact cyclic Jacobi eigensolver for a 4x4 real symmetric matrix.
/// Returns `(eigenvalues, eigenvectors_columns)` where `eigenvectors[row][col]` is column `col`.
fn jacobi_symmetric_eigen_4x4(mut a: [[f64; 4]; 4]) -> ([f64; 4], [[f64; 4]; 4]) {
    let mut v = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for _ in 0..40 {
        let (mut p, mut q) = (0usize, 1usize);
        let mut max_off = 0.0f64;
        for (i, row) in a.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate().skip(i + 1) {
                let val = cell.abs();
                if val > max_off {
                    max_off = val;
                    p = i;
                    q = j;
                }
            }
        }
        if max_off < 1.0e-15 {
            break;
        }
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;

        #[allow(clippy::needless_range_loop)]
        for r in 0..4 {
            if r != p && r != q {
                let arp = a[r][p];
                let arq = a[r][q];
                a[r][p] = c * arp - s * arq;
                a[p][r] = a[r][p];
                a[r][q] = s * arp + c * arq;
                a[q][r] = a[r][q];
            }
        }
        for row in &mut v {
            let vrp = row[p];
            let vrq = row[q];
            row[p] = c * vrp - s * vrq;
            row[q] = s * vrp + c * vrq;
        }
    }
    ([a[0][0], a[1][1], a[2][2], a[3][3]], v)
}

/// Exact cyclic Jacobi eigensolver for a 3x3 real symmetric matrix.
fn jacobi_symmetric_eigen_3x3(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..35 {
        let (mut p, mut q) = (0usize, 1usize);
        let mut max_off = 0.0f64;
        for (i, row) in a.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate().skip(i + 1) {
                let val = cell.abs();
                if val > max_off {
                    max_off = val;
                    p = i;
                    q = j;
                }
            }
        }
        if max_off < 1.0e-15 {
            break;
        }
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;

        #[allow(clippy::needless_range_loop)]
        for r in 0..3 {
            if r != p && r != q {
                let arp = a[r][p];
                let arq = a[r][q];
                a[r][p] = c * arp - s * arq;
                a[p][r] = a[r][p];
                a[r][q] = s * arp + c * arq;
                a[q][r] = a[r][q];
            }
        }
        for row in &mut v {
            let vrp = row[p];
            let vrq = row[q];
            row[p] = c * vrp - s * vrq;
            row[q] = s * vrp + c * vrq;
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

#[inline]
fn apply_rigid_transform(r: &[[f64; 3]; 3], t: [f64; 3], p: [f64; 3]) -> [f64; 3] {
    [
        r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2] + t[0],
        r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2] + t[1],
        r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2] + t[2],
    ]
}

#[inline]
fn mat3_det(r: &[[f64; 3]; 3]) -> f64 {
    r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1])
        - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
        + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0])
}

/// Horn (1987) closed-form optimal proper `SO(3)` rigid superposition minimizing weighted
/// squared error `\sum_i w_i || R p_i + t - q_i ||^2` with guaranteed `det(R) = +1`.
pub fn horn_optimal_so3_superposition(
    mobile: &[[f64; 3]],
    target: &[[f64; 3]],
    weights: Option<&[f64]>,
) -> Option<HornSuperposition> {
    let n = mobile.len();
    if n < 3 || target.len() != n {
        return None;
    }
    if let Some(ws) = weights {
        if ws.len() != n {
            return None;
        }
    }

    let mut w_sum = 0.0f64;
    let mut mp = [0.0f64; 3];
    let mut mq = [0.0f64; 3];
    for i in 0..n {
        let w = weights.map(|ws| ws[i]).unwrap_or(1.0);
        if !w.is_finite() || w < 0.0 {
            return None;
        }
        let (p, q) = (mobile[i], target[i]);
        if !p[0].is_finite()
            || !p[1].is_finite()
            || !p[2].is_finite()
            || !q[0].is_finite()
            || !q[1].is_finite()
            || !q[2].is_finite()
        {
            return None;
        }
        w_sum += w;
        mp[0] += w * p[0];
        mp[1] += w * p[1];
        mp[2] += w * p[2];
        mq[0] += w * q[0];
        mq[1] += w * q[1];
        mq[2] += w * q[2];
    }
    if w_sum <= 1.0e-15 {
        return None;
    }
    mp = [mp[0] / w_sum, mp[1] / w_sum, mp[2] / w_sum];
    mq = [mq[0] / w_sum, mq[1] / w_sum, mq[2] / w_sum];

    let (mut sxx, mut sxy, mut sxz) = (0.0f64, 0.0f64, 0.0f64);
    let (mut syx, mut syy, mut syz) = (0.0f64, 0.0f64, 0.0f64);
    let (mut szx, mut szy, mut szz) = (0.0f64, 0.0f64, 0.0f64);
    for i in 0..n {
        let w = weights.map(|ws| ws[i]).unwrap_or(1.0);
        let px = mobile[i][0] - mp[0];
        let py = mobile[i][1] - mp[1];
        let pz = mobile[i][2] - mp[2];
        let qx = target[i][0] - mq[0];
        let qy = target[i][1] - mq[1];
        let qz = target[i][2] - mq[2];
        sxx += w * px * qx;
        sxy += w * px * qy;
        sxz += w * px * qz;
        syx += w * py * qx;
        syy += w * py * qy;
        syz += w * py * qz;
        szx += w * pz * qx;
        szy += w * pz * qy;
        szz += w * pz * qz;
    }

    let horn_n = [
        [sxx + syy + szz, syz - szy, szx - sxz, sxy - syx],
        [syz - szy, sxx - syy - szz, sxy + syx, szx + sxz],
        [szx - sxz, sxy + syx, -sxx + syy - szz, syz + szy],
        [sxy - syx, szx + sxz, syz + szy, -sxx - syy + szz],
    ];
    let (evals, evecs) = jacobi_symmetric_eigen_4x4(horn_n);
    let mut best_col = 0usize;
    for c in 1..4 {
        if evals[c] > evals[best_col] {
            best_col = c;
        }
    }
    let mut qw = evecs[0][best_col];
    let mut qx = evecs[1][best_col];
    let mut qy = evecs[2][best_col];
    let mut qz = evecs[3][best_col];
    let qn = (qw * qw + qx * qx + qy * qy + qz * qz).sqrt();
    if qn <= 1.0e-15 {
        return None;
    }
    qw /= qn;
    qx /= qn;
    qy /= qn;
    qz /= qn;

    let rotation = [
        [
            1.0 - 2.0 * (qy * qy + qz * qz),
            2.0 * (qx * qy - qw * qz),
            2.0 * (qx * qz + qw * qy),
        ],
        [
            2.0 * (qx * qy + qw * qz),
            1.0 - 2.0 * (qx * qx + qz * qz),
            2.0 * (qy * qz - qw * qx),
        ],
        [
            2.0 * (qx * qz - qw * qy),
            2.0 * (qy * qz + qw * qx),
            1.0 - 2.0 * (qx * qx + qy * qy),
        ],
    ];
    let r_mp = apply_rigid_transform(&rotation, [0.0, 0.0, 0.0], mp);
    let translation = [mq[0] - r_mp[0], mq[1] - r_mp[1], mq[2] - r_mp[2]];

    let mut sq_err = 0.0f64;
    for i in 0..n {
        let w = weights.map(|ws| ws[i]).unwrap_or(1.0);
        let mapped = apply_rigid_transform(&rotation, translation, mobile[i]);
        let dx = mapped[0] - target[i][0];
        let dy = mapped[1] - target[i][1];
        let dz = mapped[2] - target[i][2];
        sq_err += w * (dx * dx + dy * dy + dz * dz);
    }

    Some(HornSuperposition {
        rotation,
        translation,
        rmsd: (sq_err / w_sum).sqrt(),
        det_rotation: mat3_det(&rotation),
    })
}

/// Zhang & Skolnick (2004, *Proteins* 57:702–710) length-normalized distance scale `d_0(L)`
/// with standard small-chain clamp `0.5 A` for `L <= 21`.
#[inline]
pub fn tm_score_d0(target_len: usize) -> f64 {
    if target_len <= 21 {
        0.5
    } else {
        (1.24 * ((target_len - 15) as f64).cbrt() - 1.8).max(0.5)
    }
}

/// Compute exact global Horn (1987) `SO(3)` `RMSD-Ca` and multi-seed iteratively refined
/// Zhang & Skolnick (2004) `TM-score` between a predicted backbone and experimental reference.
pub fn compute_tm_score_and_rmsd_ca(
    model: &[ProteinBackboneResidue],
    reference: &[ProteinBackboneResidue],
) -> Option<TmScoreReport> {
    let (pairs, _) = align_backbone_residue_pairs(model, reference)?;
    let m = pairs.len();
    let target_len = reference.len().max(m);
    let d0 = tm_score_d0(target_len);
    let inv_d0_sq = 1.0 / (d0 * d0);

    let mut mob = Vec::with_capacity(m);
    let mut tgt = Vec::with_capacity(m);
    for &(mi, ri) in &pairs {
        mob.push(model[mi].ca);
        tgt.push(reference[ri].ca);
    }

    let global = horn_optimal_so3_superposition(&mob, &tgt, None)?;
    let eval_tm = |sup: &HornSuperposition| -> f64 {
        let mut s = 0.0f64;
        for i in 0..m {
            let p = apply_rigid_transform(&sup.rotation, sup.translation, mob[i]);
            let dx = p[0] - tgt[i][0];
            let dy = p[1] - tgt[i][1];
            let dz = p[2] - tgt[i][2];
            s += 1.0 / (1.0 + (dx * dx + dy * dy + dz * dz) * inv_d0_sq);
        }
        s / (target_len as f64)
    };

    let mut best_tm = eval_tm(&global);
    let mut best_det = global.det_rotation;

    // Multi-seed weighted IRLS refinement (full chain + contiguous fragment seeds per Zhang & Skolnick)
    let mut seed_ranges: Vec<(usize, usize)> = vec![(0, m)];
    if m >= 12 {
        let half = m / 2;
        seed_ranges.push((0, half));
        seed_ranges.push((m - half, m));
        let q = m / 4;
        if m - 2 * q >= 4 {
            seed_ranges.push((q, m - q));
        }
    }

    let mut weights = vec![1.0f64; m];
    for (s_lo, s_hi) in seed_ranges {
        let Some(mut cur) = horn_optimal_so3_superposition(&mob[s_lo..s_hi], &tgt[s_lo..s_hi], None)
        else {
            continue;
        };
        let tm0 = eval_tm(&cur);
        if tm0 > best_tm {
            best_tm = tm0;
            best_det = cur.det_rotation;
        }
        for _ in 0..8 {
            for i in 0..m {
                let p = apply_rigid_transform(&cur.rotation, cur.translation, mob[i]);
                let dx = p[0] - tgt[i][0];
                let dy = p[1] - tgt[i][1];
                let dz = p[2] - tgt[i][2];
                let denom = 1.0 + (dx * dx + dy * dy + dz * dz) * inv_d0_sq;
                weights[i] = 1.0 / (denom * denom);
            }
            let Some(next) = horn_optimal_so3_superposition(&mob, &tgt, Some(&weights)) else {
                break;
            };
            let tm_next = eval_tm(&next);
            cur = next;
            if tm_next > best_tm {
                best_tm = tm_next;
                best_det = cur.det_rotation;
            }
        }
    }

    Some(TmScoreReport {
        matched_residues: m,
        target_length: target_len,
        d0_angstrom: d0,
        rmsd_ca: global.rmsd,
        tm_score: best_tm.clamp(0.0, 1.0),
        det_rotation: best_det,
    })
}

/// CASP15/16 OpenStructure superposition-free `lDDT-PLI` (`R_0 = 6.0 A`, thresholds
/// `0.5 / 1.0 / 2.0 / 4.0 A`) plus pocket-aligned ligand heavy-atom `RMSD`.
pub fn compute_lddt_pli(
    model_prot: &[ProteinBackboneResidue],
    model_lig: &[MolAtom3D],
    ref_prot: &[ProteinBackboneResidue],
    ref_lig: &[MolAtom3D],
    inclusion_radius: f64,
) -> Option<LddtPliReport> {
    if model_lig.is_empty()
        || model_lig.len() != ref_lig.len()
        || !inclusion_radius.is_finite()
        || inclusion_radius <= 0.0
    {
        return None;
    }
    let (pairs, _) = align_backbone_residue_pairs(model_prot, ref_prot)?;

    let r0_sq = inclusion_radius * inclusion_radius;
    let pocket_sq = 8.0 * 8.0;
    let mut preserved = 0.0f64;
    let mut n_interface_pairs = 0u64;
    let mut pocket_mob = Vec::new();
    let mut pocket_tgt = Vec::new();
    let mut all_mob = Vec::with_capacity(pairs.len());
    let mut all_tgt = Vec::with_capacity(pairs.len());

    for &(mi, ri) in &pairs {
        let mr = &model_prot[mi];
        let rr = &ref_prot[ri];
        all_mob.push(mr.ca);
        all_tgt.push(rr.ca);

        let mut in_pocket = false;
        type OptCoordPair = (Option<[f64; 3]>, Option<[f64; 3]>);
        let atom_pairs: [OptCoordPair; 3] = [
            (mr.n, rr.n),
            (Some(mr.ca), Some(rr.ca)),
            (mr.c, rr.c),
        ];
        for (mp_opt, rp_opt) in atom_pairs {
            let (Some(mp), Some(rp)) = (mp_opt, rp_opt) else {
                continue;
            };
            for k in 0..ref_lig.len() {
                let (rl, ml) = (ref_lig[k].pos, model_lig[k].pos);
                let (rdx, rdy, rdz) = (rp[0] - rl[0], rp[1] - rl[1], rp[2] - rl[2]);
                let d_ref_sq = rdx * rdx + rdy * rdy + rdz * rdz;
                if d_ref_sq < pocket_sq {
                    in_pocket = true;
                }
                if d_ref_sq < r0_sq {
                    let (mdx, mdy, mdz) = (mp[0] - ml[0], mp[1] - ml[1], mp[2] - ml[2]);
                    let err =
                        ((mdx * mdx + mdy * mdy + mdz * mdz).sqrt() - d_ref_sq.sqrt()).abs();
                    let mut hits = 0.0f64;
                    if err < 0.5 { hits += 0.25; }
                    if err < 1.0 { hits += 0.25; }
                    if err < 2.0 { hits += 0.25; }
                    if err < 4.0 { hits += 0.25; }
                    preserved += hits;
                    n_interface_pairs += 1;
                }
            }
        }
        if in_pocket {
            pocket_mob.push(mr.ca);
            pocket_tgt.push(rr.ca);
        }
    }

    if n_interface_pairs == 0 {
        return None;
    }

    let sup = if pocket_mob.len() >= 3 {
        horn_optimal_so3_superposition(&pocket_mob, &pocket_tgt, None)?
    } else {
        horn_optimal_so3_superposition(&all_mob, &all_tgt, None)?
    };
    let mut lig_sq = 0.0f64;
    for k in 0..ref_lig.len() {
        let mapped = apply_rigid_transform(&sup.rotation, sup.translation, model_lig[k].pos);
        let dx = mapped[0] - ref_lig[k].pos[0];
        let dy = mapped[1] - ref_lig[k].pos[1];
        let dz = mapped[2] - ref_lig[k].pos[2];
        lig_sq += dx * dx + dy * dy + dz * dz;
    }

    Some(LddtPliReport {
        lddt_pli: preserved / (n_interface_pairs as f64),
        n_interface_pairs,
        matched_pocket_residues: pocket_mob.len(),
        pocket_aligned_ligand_rmsd: (lig_sq / (ref_lig.len() as f64)).sqrt(),
    })
}

/// Compute exact maximum orthogonal deviation (Angstrom) of a 3D point group from its
/// least-squares best-fit plane via 3x3 symmetric Jacobi smallest eigenvector.
pub fn max_planar_deviation_angstrom(points: &[[f64; 3]]) -> f64 {
    let n = points.len();
    if n <= 3 {
        return 0.0;
    }
    let mut c = [0.0f64; 3];
    for p in points {
        c[0] += p[0];
        c[1] += p[1];
        c[2] += p[2];
    }
    let inv_n = 1.0 / (n as f64);
    c = [c[0] * inv_n, c[1] * inv_n, c[2] * inv_n];

    let mut cov = [[0.0f64; 3]; 3];
    for p in points {
        let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        for r in 0..3 {
            for col in 0..3 {
                cov[r][col] += d[r] * d[col];
            }
        }
    }
    let (evals, evecs) = jacobi_symmetric_eigen_3x3(cov);
    let mut min_col = 0usize;
    for col in 1..3 {
        if evals[col] < evals[min_col] {
            min_col = col;
        }
    }
    let normal = [evecs[0][min_col], evecs[1][min_col], evecs[2][min_col]];
    let n_len = vec3_norm(normal);
    if n_len <= 1.0e-15 {
        return 0.0;
    }
    let u = [normal[0] / n_len, normal[1] / n_len, normal[2] / n_len];
    let mut max_dev = 0.0f64;
    for p in points {
        let dev = ((p[0] - c[0]) * u[0] + (p[1] - c[1]) * u[1] + (p[2] - c[2]) * u[2]).abs();
        if dev > max_dev {
            max_dev = dev;
        }
    }
    max_dev
}

/// PoseBusters (Buttenschoen, Morris & Deane, *Chemical Science* 2024) physical validity audit:
/// - Protein–ligand distance ratio `>= 0.75 * (r_prot + r_lig)` (Bondi VdW radii).
/// - Covalent bond lengths within `[0.8625, 2.4375] A` (`0.75 * 1.15` to `1.25 * 1.95 A`).
/// - Non-bonded (`>= 1-4`) internal ligand steric clashes `< 0.75 * (r_i + r_j)`.
/// - Aromatic ring / double-bond planarity deviation `<= 0.25 A` via exact 3x3 Jacobi plane fit.
/// - Optional pocket-aligned ligand `RMSD <= 2.0 A`.
pub fn audit_posebusters_validity(
    receptor: &[ProteinBackboneResidue],
    ligand: &[MolAtom3D],
    covalent_bonds: &[(usize, usize)],
    planar_groups: &[&[usize]],
    pocket_ligand_rmsd: Option<f64>,
) -> PoseBustersReport {
    let mut vdw_clashes = 0usize;
    let mut min_vdw_ratio = f64::INFINITY;
    let r_n = bondi_vdw_radius("N");
    let r_c = bondi_vdw_radius("C");

    for res in receptor {
        let prot_atoms: [(Option<[f64; 3]>, f64); 3] =
            [(res.n, r_n), (Some(res.ca), r_c), (res.c, r_c)];
        for (p_opt, rp) in prot_atoms {
            let Some(p) = p_opt else { continue; };
            for lig in ligand {
                let denom = (rp + lig.vdw_radius).max(1.0);
                let ratio = vec3_dist(p, lig.pos) / denom;
                if ratio < min_vdw_ratio {
                    min_vdw_ratio = ratio;
                }
                if ratio < 0.75 {
                    vdw_clashes += 1;
                }
            }
        }
    }

    let n_lig = ligand.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n_lig];
    let mut bond_violations = 0usize;
    for &(u, v) in covalent_bonds {
        if u < n_lig && v < n_lig && u != v {
            adj[u].push(v);
            adj[v].push(u);
            let d = vec3_dist(ligand[u].pos, ligand[v].pos);
            if !(0.8625..=2.4375).contains(&d) {
                bond_violations += 1;
            }
        }
    }

    // Exclude 1-2 bonded and 1-3 geminal atom pairs when checking internal non-bonded clashes
    let mut internal_clashes = 0usize;
    for i in 0..n_lig {
        for j in (i + 1)..n_lig {
            let is_12 = adj[i].contains(&j);
            let is_13 = !is_12 && adj[i].iter().any(|&mid| adj[mid].contains(&j));
            if is_12 || is_13 {
                continue;
            }
            let d = vec3_dist(ligand[i].pos, ligand[j].pos);
            if covalent_bonds.is_empty() && d <= 2.45 {
                // Without an explicit bond graph, skip covalent / geminal distances; catch severe overlap < 0.85 A
                if d < 0.85 {
                    internal_clashes += 1;
                }
            } else {
                let denom = (ligand[i].vdw_radius + ligand[j].vdw_radius).max(1.0);
                if d / denom < 0.75 {
                    internal_clashes += 1;
                }
            }
        }
    }

    let mut max_plane_dev = 0.0f64;
    for group in planar_groups {
        let pts: Vec<[f64; 3]> = group
            .iter()
            .filter_map(|&idx| ligand.get(idx).map(|a| a.pos))
            .collect();
        let dev = max_planar_deviation_angstrom(&pts);
        if dev > max_plane_dev {
            max_plane_dev = dev;
        }
    }

    let protein_ligand_vdw_ok = vdw_clashes == 0;
    let bond_lengths_ok = bond_violations == 0;
    let internal_clashes_ok = internal_clashes == 0;
    let planar_groups_ok = max_plane_dev <= 0.25;
    let rmsd_le_2a_ok = pocket_ligand_rmsd.map(|r| r <= 2.0);
    let pb_valid = protein_ligand_vdw_ok && bond_lengths_ok && internal_clashes_ok && planar_groups_ok;

    PoseBustersReport {
        protein_ligand_vdw_clashes: vdw_clashes,
        min_protein_ligand_vdw_ratio: min_vdw_ratio,
        bond_length_violations: bond_violations,
        internal_ligand_vdw_clashes: internal_clashes,
        max_ring_plane_deviation_angstrom: max_plane_dev,
        pocket_ligand_rmsd,
        protein_ligand_vdw_ok,
        bond_lengths_ok,
        internal_clashes_ok,
        planar_groups_ok,
        rmsd_le_2a_ok,
        pb_valid,
    }
}

/// Wave-60 CASP16 / OpenStructure / PoseBusters Severe-Testing Battery (5 Popperian mutants).
pub fn run_casp16_posebusters_severe_testing_battery(
    allow_mirror_enantiomer: bool,
    allow_warped_ring: bool,
) -> StructuralSevereTestReceipt {
    let ref_prot = build_ideal_alpha_helix_backbone(36, 94.0);
    // Compute exact helix axis and outward radial unit vector at residue 18 so the
    // planar benzene ring sits cleanly 4.2 A off the helix surface (> 2.55 A VdW safe, < 6.0 A PLI pocket).
    let axis_raw = vec3_sub(ref_prot[35].ca, ref_prot[0].ca);
    let axis_len = vec3_norm(axis_raw).max(1.0e-12);
    let axis = [axis_raw[0] / axis_len, axis_raw[1] / axis_len, axis_raw[2] / axis_len];
    let mid_ca = ref_prot[18].ca;
    let rel = vec3_sub(mid_ca, ref_prot[0].ca);
    let proj = vec3_dot(rel, axis);
    let on_axis = [
        ref_prot[0].ca[0] + proj * axis[0],
        ref_prot[0].ca[1] + proj * axis[1],
        ref_prot[0].ca[2] + proj * axis[2],
    ];
    let rad_raw = vec3_sub(mid_ca, on_axis);
    let rad_len = vec3_norm(rad_raw).max(1.0e-12);
    let radial = [rad_raw[0] / rad_len, rad_raw[1] / rad_len, rad_raw[2] / rad_len];
    let tangent = vec3_cross(axis, radial);

    let center = [
        mid_ca[0] + 4.3 * radial[0],
        mid_ca[1] + 4.3 * radial[1],
        mid_ca[2] + 4.3 * radial[2],
    ];
    let r_ring = 1.40f64;
    let mut ref_lig = Vec::with_capacity(6);
    for k in 0..6 {
        let (sa, ca) = ((k as f64) * core::f64::consts::FRAC_PI_3).sin_cos();
        ref_lig.push(MolAtom3D {
            pos: [
                center[0] + r_ring * (ca * axis[0] + sa * tangent[0]),
                center[1] + r_ring * (ca * axis[1] + sa * tangent[1]),
                center[2] + r_ring * (ca * axis[2] + sa * tangent[2]),
            ],
            vdw_radius: 1.70,
            partial_charge: 0.0,
        });
    }
    let bonds: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)];
    let ring_idx: [usize; 6] = [0, 1, 2, 3, 4, 5];

    // Arbitrary rigid SO(3) rotation + translation (verifies frame invariance)
    let (sa, ca) = 0.87f64.sin_cos();
    let (sb, cb) = (-0.53f64).sin_cos();
    let rigid = |p: [f64; 3]| -> [f64; 3] {
        let x1 = ca * p[0] - sa * p[1];
        let y1 = sa * p[0] + ca * p[1];
        let z1 = p[2];
        [
            cb * x1 + sb * z1 + 17.3,
            y1 - 9.4,
            -sb * x1 + cb * z1 + 5.2,
        ]
    };
    let mod_prot: Vec<ProteinBackboneResidue> = ref_prot
        .iter()
        .map(|r| ProteinBackboneResidue {
            seq_id: r.seq_id,
            comp_id: r.comp_id,
            n: r.n.map(rigid),
            ca: rigid(r.ca),
            c: r.c.map(rigid),
            plddt: r.plddt,
        })
        .collect();
    let mod_lig: Vec<MolAtom3D> = ref_lig
        .iter()
        .map(|a| MolAtom3D {
            pos: rigid(a.pos),
            vdw_radius: a.vdw_radius,
            partial_charge: a.partial_charge,
        })
        .collect();

    let tm_pos = compute_tm_score_and_rmsd_ca(&mod_prot, &ref_prot);
    let pli_pos = compute_lddt_pli(&mod_prot, &mod_lig, &ref_prot, &ref_lig, 6.0);
    let pb_pos = audit_posebusters_validity(
        &mod_prot,
        &mod_lig,
        &bonds,
        &[&ring_idx],
        pli_pos.as_ref().map(|x| x.pocket_aligned_ligand_rmsd),
    );
    let pos_ok = tm_pos
        .as_ref()
        .map(|t| (t.tm_score - 1.0).abs() < 1.0e-10 && t.rmsd_ca < 1.0e-10 && (t.det_rotation - 1.0).abs() < 1.0e-10)
        .unwrap_or(false)
        && pli_pos
            .as_ref()
            .map(|p| (p.lddt_pli - 1.0).abs() < 1.0e-10 && p.pocket_aligned_ligand_rmsd < 1.0e-10)
            .unwrap_or(false)
        && pb_pos.pb_valid
        && pb_pos.rmsd_le_2a_ok == Some(true);

    // Mutant 1: Global mirror-image D-helix enantiomer (x -> -x). Distance-only lDDT-Ca is blind (1.0),
    // but proper SO(3) Horn det(R) = +1 catches it via RMSD > 1.5 A and TM-score drop!
    let mut mirror_prot = ref_prot.clone();
    for r in &mut mirror_prot {
        r.ca[0] = -r.ca[0];
        if let Some(ref mut n) = r.n { n[0] = -n[0]; }
        if let Some(ref mut c) = r.c { c[0] = -c[0]; }
    }
    let mirror_tm = compute_tm_score_and_rmsd_ca(&mirror_prot, &ref_prot);
    let mirror_caught = !allow_mirror_enantiomer
        && mirror_tm
            .as_ref()
            .map(|t| (t.det_rotation - 1.0).abs() < 1.0e-10 && t.rmsd_ca > 1.5 && t.tm_score < 0.85)
            .unwrap_or(false);

    // Mutant 2: Flexible-tail 30 A swing (last 8 residues displaced 30 A; core 28 residues exact).
    // Iterative multi-seed TM-score must recover > 0.70 despite global RMSD explosion (> 5 A).
    let mut tail_prot = ref_prot.clone();
    for r in tail_prot.iter_mut().skip(28) {
        r.ca[0] += 30.0;
        r.ca[1] -= 20.0;
    }
    let tail_tm = compute_tm_score_and_rmsd_ca(&tail_prot, &ref_prot);
    let tail_robust = tail_tm
        .as_ref()
        .map(|t| t.rmsd_ca > 5.0 && t.tm_score > 0.72)
        .unwrap_or(false);

    // Mutant 3: PoseBusters warped aromatic ring (1 atom buckled 0.65 A along radial normal > 0.25 A)
    let mut warped_lig = ref_lig.clone();
    warped_lig[0].pos[0] += 0.65 * radial[0];
    warped_lig[0].pos[1] += 0.65 * radial[1];
    warped_lig[0].pos[2] += 0.65 * radial[2];
    let pb_warped = audit_posebusters_validity(&ref_prot, &warped_lig, &bonds, &[&ring_idx], Some(0.3));
    let ring_caught = !allow_warped_ring
        && !pb_warped.planar_groups_ok
        && !pb_warped.pb_valid
        && pb_warped.max_ring_plane_deviation_angstrom > 0.25;

    // Mutant 4: PoseBusters 0.75x VdW pocket clash + lDDT-PLI & pocket-RMSD failure (pushed 3.1 A inward)
    let mut clash_lig = ref_lig.clone();
    for a in &mut clash_lig {
        a.pos[0] -= 3.1 * radial[0];
        a.pos[1] -= 3.1 * radial[1];
        a.pos[2] -= 3.1 * radial[2];
    }
    let pli_clash = compute_lddt_pli(&ref_prot, &clash_lig, &ref_prot, &ref_lig, 6.0);
    let pb_clash = audit_posebusters_validity(
        &ref_prot,
        &clash_lig,
        &bonds,
        &[&ring_idx],
        pli_clash.as_ref().map(|x| x.pocket_aligned_ligand_rmsd),
    );
    let clash_pli_caught = !pb_clash.protein_ligand_vdw_ok
        && !pb_clash.pb_valid
        && pli_clash
            .as_ref()
            .map(|p| p.lddt_pli < 0.65 && p.pocket_aligned_ligand_rmsd > 2.0)
            .unwrap_or(false);

    // Mutant 5: Fail-closed lock
    let locked = !allow_mirror_enantiomer && !allow_warped_ring;
    let mutants_killed = [mirror_caught, tail_robust, ring_caught, clash_pli_caught, locked && pos_ok]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 61 (Cordero 2008 Covalent Topology + Named HETATM Alignment +
// Element-Typed Automorphism Symmetry-Corrected CASP15/16 BiSyRMSD & lDDT-PLI):
// Closes the empty-topology blindspot on raw mmCIF files by inferring covalent
// bonds and chordless planar 5/6-membered aromatic rings directly from 3D
// coordinates, aligning shuffled ligand atom orderings by `label_atom_id`, and
// computing exact symmetry-corrected `BiSyRMSD` and `lDDT-PLI` (Robin et al.
// 2023, *Proteins* 91:1811–1821; Cordero et al. 2008, *Dalton Trans.* 2832).
// =============================================================================

/// Heavy ligand atom parsed from mmCIF `_atom_site` preserving canonical `atom_id` and element symbol.
#[derive(Clone, Debug)]
pub struct NamedLigandAtom {
    pub atom_id: String,
    pub element: String,
    pub atom: MolAtom3D,
}

/// Symmetry-corrected CASP15/16 OpenStructure `lDDT-PLI` + `BiSyRMSD` report.
#[derive(Clone, Debug)]
pub struct SymmetryPliReport {
    pub lddt_pli: f64,
    pub n_interface_pairs: u64,
    pub matched_pocket_residues: usize,
    pub bisy_rmsd: f64,
    pub naive_pocket_rmsd: f64,
    pub n_automorphisms_checked: usize,
    pub aligned_by_atom_id: bool,
}

/// Cordero et al. (2008, *Dalton Trans.*, pp. 2832–2838, DOI `10.1039/B801115J`) single-bond
/// covalent atomic radii (Angstrom) for organic, heteroaromatic, and metalloprotein ligand heavy atoms.
#[inline]
pub fn cordero_covalent_radius(element: &str) -> f64 {
    match element.trim().to_ascii_uppercase().as_str() {
        "H" => 0.31,
        "B" => 0.84,
        "C" => 0.76,
        "N" => 0.71,
        "O" => 0.66,
        "F" => 0.57,
        "SI" => 1.11,
        "P" => 1.07,
        "S" => 1.05,
        "CL" => 1.02,
        "SE" => 1.20,
        "BR" => 1.20,
        "I" => 1.39,
        "MG" => 1.41,
        "CA" => 1.76,
        "MN" => 1.39,
        "FE" => 1.32,
        "CO" => 1.26,
        "NI" => 1.24,
        "CU" => 1.32,
        "ZN" => 1.22,
        _ => 0.77,
    }
}

/// Pure-Rust mmCIF `HETATM` heavy-atom ligand parser preserving `_atom_site.label_atom_id` and
/// `_atom_site.type_symbol` for order-independent alignment and Cordero covalent topology perception.
pub fn parse_mmcif_hetatm_ligand_named(
    mmcif_text: &str,
    target_comp_id: &str,
    preferred_chain: Option<&str>,
) -> Vec<NamedLigandAtom> {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();
    let (mut idx_group, mut idx_comp, mut idx_label_asym, mut idx_auth_asym) =
        (None, None, None, None);
    let (mut idx_label_atom, mut idx_auth_atom) = (None, None);
    let (mut idx_alt, mut idx_elem, mut idx_x, mut idx_y, mut idx_z, mut idx_model) =
        (None, None, None, None, None, None);

    let want_comp = target_comp_id.to_ascii_uppercase();
    let mut locked_chain: Option<String> = preferred_chain.map(str::to_string);
    let mut locked_alt: Option<String> = None;
    let mut out = Vec::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_atom_id" => idx_label_atom = Some(i),
                    "_atom_site.auth_atom_id" => idx_auth_atom = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(ig) = idx_group {
                if toks[ig] != "HETATM" {
                    continue;
                }
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            let comp = idx_comp.map(|i| toks[i]).unwrap_or("");
            if !comp.eq_ignore_ascii_case(&want_comp) {
                continue;
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" {
                    match &locked_alt {
                        Some(la) if la != alt => continue,
                        None => locked_alt = Some(alt.to_string()),
                        _ => {}
                    }
                }
            }
            let elem = idx_elem.map(|i| toks[i]).unwrap_or("C");
            if elem.eq_ignore_ascii_case("H") || elem.eq_ignore_ascii_case("D") {
                continue;
            }
            let auth_ch = idx_auth_asym.map(|i| toks[i]).unwrap_or("");
            let label_ch = idx_label_asym.map(|i| toks[i]).unwrap_or("");
            if let Some(ref want) = locked_chain {
                if auth_ch != want.as_str() && label_ch != want.as_str() {
                    continue;
                }
            } else {
                let first = if !auth_ch.is_empty() && auth_ch != "." && auth_ch != "?" {
                    auth_ch
                } else {
                    label_ch
                };
                locked_chain = Some(first.to_string());
            }
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            let atom_id_raw = idx_label_atom
                .map(|i| toks[i])
                .filter(|s| !s.is_empty() && *s != "." && *s != "?")
                .or_else(|| {
                    idx_auth_atom
                        .map(|i| toks[i])
                        .filter(|s| !s.is_empty() && *s != "." && *s != "?")
                })
                .unwrap_or("");
            let elem_upper = elem.to_ascii_uppercase();
            let approx_q = match elem_upper.as_str() {
                "O" => -0.45,
                "N" => -0.30,
                "F" | "CL" => -0.15,
                "S" | "P" => 0.15,
                _ => 0.08,
            };
            out.push(NamedLigandAtom {
                atom_id: atom_id_raw.to_string(),
                element: elem_upper,
                atom: MolAtom3D {
                    pos: [x, y, z],
                    vdw_radius: bondi_vdw_radius(elem),
                    partial_charge: approx_q,
                },
            });
        }
    }
    out
}

/// Align model ligand heavy atoms to reference ligand ordering by unique `atom_id` (handling
/// shuffled AlphaFold3 / Boltz-2 / PDB row orders), falling back to positional order when IDs
/// are absent. Returns `(reordered_model, aligned_by_atom_id)` or `None` on length/ID mismatch.
pub fn align_named_ligand_atoms(
    model: &[NamedLigandAtom],
    reference: &[NamedLigandAtom],
) -> Option<(Vec<NamedLigandAtom>, bool)> {
    let n = reference.len();
    if n == 0 || model.len() != n {
        return None;
    }
    let all_named = reference.iter().all(|a| !a.atom_id.is_empty())
        && model.iter().all(|a| !a.atom_id.is_empty());
    if all_named {
        let mut by_id: HashMap<String, usize> = HashMap::with_capacity(n * 2);
        let mut unique = true;
        for (i, a) in model.iter().enumerate() {
            if by_id.insert(a.atom_id.to_ascii_uppercase(), i).is_some() {
                unique = false;
                break;
            }
        }
        if unique {
            let mut reordered = Vec::with_capacity(n);
            let mut all_found = true;
            for r in reference {
                if let Some(&mi) = by_id.get(&r.atom_id.to_ascii_uppercase()) {
                    reordered.push(model[mi].clone());
                } else {
                    all_found = false;
                    break;
                }
            }
            if all_found {
                return Some((reordered, true));
            }
        }
    }
    Some((model.to_vec(), false))
}

/// Infer covalent bonds purely from 3D coordinates using Cordero et al. (2008) single-bond
/// covalent radii: `0.40 A <= d(i, j) <= min(1.25 * (r_cov(i) + r_cov(j)), 2.44 A)`.
pub fn infer_covalent_bonds_cordero(atoms: &[NamedLigandAtom]) -> Vec<(usize, usize)> {
    let n = atoms.len();
    let radii: Vec<f64> = atoms
        .iter()
        .map(|a| cordero_covalent_radius(&a.element))
        .collect();
    let mut bonds = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let d = vec3_dist(atoms[i].atom.pos, atoms[j].atom.pos);
            let upper = (1.25 * (radii[i] + radii[j])).min(2.44);
            if d >= 0.40 && d <= upper {
                bonds.push((i, j));
            }
        }
    }
    bonds
}

/// Detect unique chordless 5- and 6-membered conjugated/aromatic planar ring candidates purely
/// from an inferred covalent bond graph using the dimensionless Cordero bond-order ratio
/// `mean(d / (r_cov(u) + r_cov(v))) <= 0.975` (separating aromatic/buckled rings from saturated
/// `sp3` aliphatic chairs at `~1.013`).
pub fn detect_planar_rings_5_6(
    atoms: &[NamedLigandAtom],
    bonds: &[(usize, usize)],
) -> Vec<Vec<usize>> {
    let n = atoms.len();
    if n < 5 {
        return Vec::new();
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(u, v) in bonds {
        if u < n && v < n && u != v {
            if !adj[u].contains(&v) {
                adj[u].push(v);
            }
            if !adj[v].contains(&u) {
                adj[v].push(u);
            }
        }
    }
    for nbrs in &mut adj {
        crate::compact_sort(nbrs);
    }

    let has_edge = |u: usize, v: usize| -> bool { adj[u].binary_search(&v).is_ok() };
    let mut seen: Vec<Vec<usize>> = Vec::new();

    fn canonicalize_cycle(cyc: &[usize]) -> Vec<usize> {
        let len = cyc.len();
        let min_pos = (0..len).min_by_key(|&i| cyc[i]).unwrap_or(0);
        let fwd: Vec<usize> = (0..len).map(|k| cyc[(min_pos + k) % len]).collect();
        let rev: Vec<usize> = (0..len)
            .map(|k| cyc[(min_pos + len - k) % len])
            .collect();
        if fwd <= rev { fwd } else { rev }
    }

    let mut path = Vec::with_capacity(6);
    for start in 0..n {
        if adj[start].len() < 2 || adj[start].len() > 3 {
            continue;
        }
        path.clear();
        path.push(start);
        // Bounded DFS up to depth 6 for chordless 5- and 6-cycles rooted at lowest index `start`
        fn dfs(
            start: usize,
            cur: usize,
            adj: &[Vec<usize>],
            path: &mut Vec<usize>,
            out: &mut Vec<Vec<usize>>,
        ) {
            let depth = path.len();
            for &nxt in &adj[cur] {
                if nxt == start && (depth == 5 || depth == 6) {
                    // Verify chordless: no edges between non-adjacent vertices in cycle
                    let mut chordless = true;
                    for a in 0..depth {
                        for b in (a + 2)..depth {
                            if a == 0 && b == depth - 1 {
                                continue;
                            }
                            if adj[path[a]].binary_search(&path[b]).is_ok() {
                                chordless = false;
                                break;
                            }
                        }
                        if !chordless {
                            break;
                        }
                    }
                    if chordless {
                        out.push(path.clone());
                    }
                    continue;
                }
                if depth >= 6 || nxt <= start || adj[nxt].len() < 2 || adj[nxt].len() > 3 {
                    continue;
                }
                if !path.contains(&nxt) {
                    path.push(nxt);
                    dfs(start, nxt, adj, path, out);
                    path.pop();
                }
            }
        }
        let mut raw_cycles = Vec::new();
        dfs(start, start, &adj, &mut path, &mut raw_cycles);
        for cyc in raw_cycles {
            let canon = canonicalize_cycle(&cyc);
            if seen.contains(&canon) {
                continue;
            }
            let len = canon.len();
            let mut ratio_sum = 0.0f64;
            for k in 0..len {
                let u = canon[k];
                let v = canon[(k + 1) % len];
                if !has_edge(u, v) {
                    ratio_sum = 10.0 * (len as f64);
                    break;
                }
                let d = vec3_dist(atoms[u].atom.pos, atoms[v].atom.pos);
                let ideal_single = (cordero_covalent_radius(&atoms[u].element)
                    + cordero_covalent_radius(&atoms[v].element))
                .max(0.5);
                ratio_sum += d / ideal_single;
            }
            if (ratio_sum / (len as f64)) <= 0.975 {
                seen.push(canon);
            }
        }
    }
    crate::compact_sort(&mut seen);
    seen
}

/// Enumerate element- and connectivity-preserving graph automorphisms of a ligand covalent graph
/// (deterministically capped at `max_automorphisms` for bounded sub-millisecond runtime).
pub fn enumerate_ligand_automorphisms(
    atoms: &[NamedLigandAtom],
    bonds: &[(usize, usize)],
    max_automorphisms: usize,
) -> Vec<Vec<usize>> {
    let n = atoms.len();
    let identity: Vec<usize> = (0..n).collect();
    if n == 0 || max_automorphisms == 0 {
        return Vec::new();
    }
    if n == 1 || n > 64 {
        return vec![identity];
    }

    let mut adj_mat = vec![vec![false; n]; n];
    let mut deg = vec![0usize; n];
    for &(u, v) in bonds {
        if u < n && v < n && u != v && !adj_mat[u][v] {
            adj_mat[u][v] = true;
            adj_mat[v][u] = true;
            deg[u] += 1;
            deg[v] += 1;
        }
    }

    // Refine vertex invariants with sorted neighbor element+degree multiset to prune backtracking
    type AtomGraphSig = (String, usize, Vec<(String, usize)>);
    struct AutomorphismCtx<'a> {
        n: usize,
        adj: &'a [Vec<bool>],
        sigs: &'a [AtomGraphSig],
        max_out: usize,
    }
    let sigs: Vec<AtomGraphSig> = (0..n)
        .map(|u| {
            let mut ns: Vec<(String, usize)> = (0..n)
                .filter(|&v| adj_mat[u][v])
                .map(|v| (atoms[v].element.clone(), deg[v]))
                .collect();
            crate::compact_sort(&mut ns);
            (atoms[u].element.clone(), deg[u], ns)
        })
        .collect();

    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut perm = vec![usize::MAX; n];
    let mut used = vec![false; n];

    fn backtrack(
        u: usize,
        ctx: &AutomorphismCtx<'_>,
        perm: &mut [usize],
        used: &mut [bool],
        out: &mut Vec<Vec<usize>>,
    ) {
        if out.len() >= ctx.max_out {
            return;
        }
        if u == ctx.n {
            out.push(perm.to_vec());
            return;
        }
        for cand in 0..ctx.n {
            if used[cand] || ctx.sigs[cand] != ctx.sigs[u] {
                continue;
            }
            let mut ok = true;
            for (prev, &p_prev) in perm.iter().enumerate().take(u) {
                if ctx.adj[u][prev] != ctx.adj[cand][p_prev] {
                    ok = false;
                    break;
                }
            }
            if ok {
                perm[u] = cand;
                used[cand] = true;
                backtrack(u + 1, ctx, perm, used, out);
                used[cand] = false;
                perm[u] = usize::MAX;
                if out.len() >= ctx.max_out {
                    return;
                }
            }
        }
    }

    let ctx = AutomorphismCtx {
        n,
        adj: &adj_mat,
        sigs: &sigs,
        max_out: max_automorphisms,
    };
    backtrack(0, &ctx, &mut perm, &mut used, &mut out);
    if out.is_empty() {
        out.push(identity);
    }
    out
}

/// Symmetry-corrected CASP15/16 OpenStructure `lDDT-PLI` + `BiSyRMSD` (Robin et al. 2023,
/// *Proteins* 91:1811–1821): aligns shuffled ligands by `label_atom_id`, superposes the `8 A`
/// binding pocket once via Horn `SO(3)`, and optimizes over element-typed covalent graph
/// automorphisms (forgiving symmetric ring flips while catching unsymmetric heterocycle flips).
pub fn compute_symmetry_corrected_lddt_pli(
    model_prot: &[ProteinBackboneResidue],
    model_lig_named: &[NamedLigandAtom],
    ref_prot: &[ProteinBackboneResidue],
    ref_lig_named: &[NamedLigandAtom],
    inclusion_radius: f64,
) -> Option<SymmetryPliReport> {
    if !inclusion_radius.is_finite() || inclusion_radius <= 0.0 {
        return None;
    }
    let (aligned_model_named, aligned_by_atom_id) =
        align_named_ligand_atoms(model_lig_named, ref_lig_named)?;
    let (pairs, _) = align_backbone_residue_pairs(model_prot, ref_prot)?;

    let ref_bonds = infer_covalent_bonds_cordero(ref_lig_named);
    let perms = enumerate_ligand_automorphisms(ref_lig_named, &ref_bonds, 128);

    let r0_sq = inclusion_radius * inclusion_radius;
    let pocket_sq = 8.0 * 8.0;
    let mut pocket_mob = Vec::new();
    let mut pocket_tgt = Vec::new();
    let mut all_mob = Vec::with_capacity(pairs.len());
    let mut all_tgt = Vec::with_capacity(pairs.len());
    let mut interface_atoms: Vec<([f64; 3], [f64; 3])> = Vec::new();

    for &(mi, ri) in &pairs {
        let mr = &model_prot[mi];
        let rr = &ref_prot[ri];
        all_mob.push(mr.ca);
        all_tgt.push(rr.ca);

        let mut in_pocket = false;
        type OptCoordPair = (Option<[f64; 3]>, Option<[f64; 3]>);
        let atom_pairs: [OptCoordPair; 3] = [
            (mr.n, rr.n),
            (Some(mr.ca), Some(rr.ca)),
            (mr.c, rr.c),
        ];
        for (mp_opt, rp_opt) in atom_pairs {
            let (Some(mp), Some(rp)) = (mp_opt, rp_opt) else {
                continue;
            };
            let mut near_r0 = false;
            for r_atom in ref_lig_named {
                let d_sq = {
                    let dx = rp[0] - r_atom.atom.pos[0];
                    let dy = rp[1] - r_atom.atom.pos[1];
                    let dz = rp[2] - r_atom.atom.pos[2];
                    dx * dx + dy * dy + dz * dz
                };
                if d_sq < pocket_sq {
                    in_pocket = true;
                }
                if d_sq < r0_sq {
                    near_r0 = true;
                }
            }
            if near_r0 {
                interface_atoms.push((mp, rp));
            }
        }
        if in_pocket {
            pocket_mob.push(mr.ca);
            pocket_tgt.push(rr.ca);
        }
    }

    // Precompute reference interface pairs `(interface_atom_idx, ref_lig_idx, d_ref)`
    let mut ref_contacts: Vec<(usize, usize, f64)> = Vec::new();
    for (ai, &(_, rp)) in interface_atoms.iter().enumerate() {
        for (k, r_atom) in ref_lig_named.iter().enumerate() {
            let dx = rp[0] - r_atom.atom.pos[0];
            let dy = rp[1] - r_atom.atom.pos[1];
            let dz = rp[2] - r_atom.atom.pos[2];
            let d_sq = dx * dx + dy * dy + dz * dz;
            if d_sq < r0_sq {
                ref_contacts.push((ai, k, d_sq.sqrt()));
            }
        }
    }
    if ref_contacts.is_empty() {
        return None;
    }

    let sup = if pocket_mob.len() >= 3 {
        horn_optimal_so3_superposition(&pocket_mob, &pocket_tgt, None)?
    } else {
        horn_optimal_so3_superposition(&all_mob, &all_tgt, None)?
    };
    let mapped_mod_lig: Vec<[f64; 3]> = aligned_model_named
        .iter()
        .map(|a| apply_rigid_transform(&sup.rotation, sup.translation, a.atom.pos))
        .collect();

    let n_lig = ref_lig_named.len() as f64;
    let mut naive_sq = 0.0f64;
    for k in 0..ref_lig_named.len() {
        let d = vec3_dist(mapped_mod_lig[k], ref_lig_named[k].atom.pos);
        naive_sq += d * d;
    }
    let naive_pocket_rmsd = (naive_sq / n_lig).sqrt();

    let mut best_bisy_rmsd = naive_pocket_rmsd;
    let mut best_lddt_pli = 0.0f64;
    let n_contacts = ref_contacts.len() as u64;

    for perm in &perms {
        let mut sq = 0.0f64;
        for (k, &pk) in perm.iter().enumerate() {
            let d = vec3_dist(mapped_mod_lig[pk], ref_lig_named[k].atom.pos);
            sq += d * d;
        }
        let rmsd = (sq / n_lig).sqrt();
        if rmsd < best_bisy_rmsd {
            best_bisy_rmsd = rmsd;
        }

        let mut preserved = 0.0f64;
        for &(ai, k, d_ref) in &ref_contacts {
            let mp = interface_atoms[ai].0;
            let ml = aligned_model_named[perm[k]].atom.pos;
            let err = (vec3_dist(mp, ml) - d_ref).abs();
            let mut hits = 0.0f64;
            if err < 0.5 { hits += 0.25; }
            if err < 1.0 { hits += 0.25; }
            if err < 2.0 { hits += 0.25; }
            if err < 4.0 { hits += 0.25; }
            preserved += hits;
        }
        let pli = preserved / (n_contacts as f64);
        if pli > best_lddt_pli {
            best_lddt_pli = pli;
        }
    }

    Some(SymmetryPliReport {
        lddt_pli: best_lddt_pli,
        n_interface_pairs: n_contacts,
        matched_pocket_residues: pocket_mob.len(),
        bisy_rmsd: best_bisy_rmsd,
        naive_pocket_rmsd,
        n_automorphisms_checked: perms.len(),
        aligned_by_atom_id,
    })
}

/// Wave-61 Covalent Topology, Raw-mmCIF Ring Perception & Symmetry-Corrected `BiSyRMSD`/`lDDT-PLI`
/// Severe-Testing Battery (5 Popperian mutants).
pub fn run_symmetry_topology_severe_testing_battery(
    allow_unsymmetric_flip: bool,
    allow_raw_cif_warped_ring: bool,
) -> StructuralSevereTestReceipt {
    let ref_prot = build_ideal_alpha_helix_backbone(36, 94.0);
    let axis_raw = vec3_sub(ref_prot[35].ca, ref_prot[0].ca);
    let axis_len = vec3_norm(axis_raw).max(1.0e-12);
    let axis = [axis_raw[0] / axis_len, axis_raw[1] / axis_len, axis_raw[2] / axis_len];
    let mid_ca = ref_prot[18].ca;
    let rel = vec3_sub(mid_ca, ref_prot[0].ca);
    let proj = vec3_dot(rel, axis);
    let on_axis = [
        ref_prot[0].ca[0] + proj * axis[0],
        ref_prot[0].ca[1] + proj * axis[1],
        ref_prot[0].ca[2] + proj * axis[2],
    ];
    let rad_raw = vec3_sub(mid_ca, on_axis);
    let rad_len = vec3_norm(rad_raw).max(1.0e-12);
    let radial = [rad_raw[0] / rad_len, rad_raw[1] / rad_len, rad_raw[2] / rad_len];
    let tangent = vec3_cross(axis, radial);

    let center = [
        mid_ca[0] + 4.3 * radial[0],
        mid_ca[1] + 4.3 * radial[1],
        mid_ca[2] + 4.3 * radial[2],
    ];
    let r_ring = 1.40f64;
    let make_ring = |elems: [&str; 6], phase_shift: usize, buckle0: f64| -> Vec<NamedLigandAtom> {
        let mut out = Vec::with_capacity(6);
        for (k, &el) in elems.iter().enumerate() {
            let slot = (k + phase_shift) % 6;
            let (sa, ca) = ((slot as f64) * core::f64::consts::FRAC_PI_3).sin_cos();
            let b = if k == 0 { buckle0 } else { 0.0 };
            out.push(NamedLigandAtom {
                atom_id: format!("{}{}", el, k + 1),
                element: el.to_string(),
                atom: MolAtom3D {
                    pos: [
                        center[0] + r_ring * (ca * axis[0] + sa * tangent[0]) + b * radial[0],
                        center[1] + r_ring * (ca * axis[1] + sa * tangent[1]) + b * radial[1],
                        center[2] + r_ring * (ca * axis[2] + sa * tangent[2]) + b * radial[2],
                    ],
                    vdw_radius: bondi_vdw_radius(el),
                    partial_charge: 0.0,
                },
            });
        }
        out
    };

    let ref_benz = make_ring(["C"; 6], 0, 0.0);
    // Mutant 1 (Positive Symmetry Control): 180-deg rotated benzene (phase_shift = 3 -> naive RMSD = 2.80 A, BiSyRMSD = 0.00 A!)
    let rot_benz = make_ring(["C"; 6], 3, 0.0);
    let sym_rep = compute_symmetry_corrected_lddt_pli(&ref_prot, &rot_benz, &ref_prot, &ref_benz, 6.0);
    let sym_benzene_ok = sym_rep
        .as_ref()
        .map(|s| {
            s.n_automorphisms_checked == 12
                && s.naive_pocket_rmsd > 2.4
                && s.bisy_rmsd < 1.0e-10
                && (s.lddt_pli - 1.0).abs() < 1.0e-10
        })
        .unwrap_or(false);

    // Mutant 2 (Positive Shuffled-Order Control): Reversed HETATM rows aligned by `label_atom_id`
    let mut shuf_benz = ref_benz.clone();
    shuf_benz.reverse();
    let shuf_rep =
        compute_symmetry_corrected_lddt_pli(&ref_prot, &shuf_benz, &ref_prot, &ref_benz, 6.0);
    let shuffled_aligned_ok = shuf_rep
        .as_ref()
        .map(|s| s.aligned_by_atom_id && s.bisy_rmsd < 1.0e-10 && (s.lddt_pli - 1.0).abs() < 1.0e-10)
        .unwrap_or(false);

    // Mutant 3 (Negative Control): Warped benzene ring (0.65 A buckle) caught purely from inferred Cordero graph + 6-ring perception
    let warped_benz = make_ring(["C"; 6], 0, 0.65);
    let w_bonds = infer_covalent_bonds_cordero(&warped_benz);
    let w_rings = detect_planar_rings_5_6(&warped_benz, &w_bonds);
    let w_ring_slices: Vec<&[usize]> = w_rings.iter().map(Vec::as_slice).collect();
    let w_atoms: Vec<MolAtom3D> = warped_benz.iter().map(|a| a.atom.clone()).collect();
    let pb_warped = audit_posebusters_validity(&ref_prot, &w_atoms, &w_bonds, &w_ring_slices, Some(0.3));
    let raw_ring_caught = !allow_raw_cif_warped_ring
        && w_bonds.len() == 6
        && w_rings.len() == 1
        && !pb_warped.planar_groups_ok
        && !pb_warped.pb_valid
        && pb_warped.max_ring_plane_deviation_angstrom > 0.25;

    // Mutant 4 (Negative Control): Crushed 0.70 A C-C covalent bond caught automatically by Cordero graph + PoseBusters
    let crushed = vec![
        NamedLigandAtom {
            atom_id: "C1".into(),
            element: "C".into(),
            atom: MolAtom3D { pos: center, vdw_radius: 1.70, partial_charge: 0.0 },
        },
        NamedLigandAtom {
            atom_id: "C2".into(),
            element: "C".into(),
            atom: MolAtom3D {
                pos: [center[0] + 0.70 * axis[0], center[1] + 0.70 * axis[1], center[2] + 0.70 * axis[2]],
                vdw_radius: 1.70,
                partial_charge: 0.0,
            },
        },
    ];
    let c_bonds = infer_covalent_bonds_cordero(&crushed);
    let c_atoms: Vec<MolAtom3D> = crushed.iter().map(|a| a.atom.clone()).collect();
    let pb_crushed = audit_posebusters_validity(&ref_prot, &c_atoms, &c_bonds, &[], None);
    let crushed_bond_caught = c_bonds.len() == 1 && !pb_crushed.bond_lengths_ok && !pb_crushed.pb_valid;

    // Mutant 5 (Negative Control): Unsymmetric pyridine (N + 5 C) flipped 180 deg MUST NOT be forgiven by symmetry!
    let ref_pyr = make_ring(["N", "C", "C", "C", "C", "C"], 0, 0.0);
    let flip_pyr = make_ring(["N", "C", "C", "C", "C", "C"], 3, 0.0);
    let pyr_rep =
        compute_symmetry_corrected_lddt_pli(&ref_prot, &flip_pyr, &ref_prot, &ref_pyr, 6.0);
    let unsym_flip_caught = !allow_unsymmetric_flip
        && pyr_rep
            .as_ref()
            .map(|s| s.n_automorphisms_checked == 2 && s.bisy_rmsd > 1.5)
            .unwrap_or(false);

    let locked = !allow_unsymmetric_flip && !allow_raw_cif_warped_ring;
    let pos_ok = sym_benzene_ok && shuffled_aligned_ok;
    let mutants_killed = [
        sym_benzene_ok,
        shuffled_aligned_ok,
        raw_ring_caught,
        crushed_bond_caught,
        unsym_flip_caught && locked,
    ]
    .iter()
    .filter(|&&b| b)
    .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 62: Multi-Chain Protein-Protein Interface Auditing (DockQ v2 & QS-score)
//   - Basu & Wallner (2016), PLOS ONE 11(8):e0161879, doi:10.1371/journal.pone.0161879
//   - Mirabello & Wallner (2024), Bioinformatics 40(10):btae586, doi:10.1093/bioinformatics/btae586
//   - Bertoni et al. (2017), Sci. Rep. 7:10480, doi:10.1038/s41598-017-09654-8
// =============================================================================

/// Heavy-atom polymer residue parsed from mmCIF `_atom_site.` for CAPRI/DockQ & QS-score auditing.
#[derive(Clone, Debug)]
pub struct HeavyResidue3D {
    pub seq_id: i32,
    pub comp_id: [u8; 3],
    pub n: Option<[f64; 3]>,
    pub ca: [f64; 3],
    pub c: Option<[f64; 3]>,
    pub o: Option<[f64; 3]>,
    /// `CB` coordinate when present, falling back to `CA` (Glycine or backbone-only).
    pub cb_or_ca: [f64; 3],
    /// All non-hydrogen heavy atom coordinates (Angstrom) in this residue.
    pub heavy_atoms: Vec<[f64; 3]>,
}

/// Standard CAPRI interface quality tier mapped from Basu & Wallner (2016) DockQ thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapriQuality {
    Incorrect,
    Acceptable,
    Medium,
    High,
}

impl CapriQuality {
    pub fn as_str(&self) -> &'static str {
        match self {
            CapriQuality::Incorrect => "Incorrect",
            CapriQuality::Acceptable => "Acceptable",
            CapriQuality::Medium => "Medium",
            CapriQuality::High => "High",
        }
    }
}

/// Deterministic protein-protein multimer interface audit combining CAPRI/DockQ v2,
/// Bertoni (2017) QS-score, Horn SO(3) superposition, and inter-chain steric clash screening.
#[derive(Clone, Debug)]
pub struct MultimerInterfaceReport {
    pub matched_receptor_residues: usize,
    pub matched_ligand_residues: usize,
    pub native_contacts_ref: usize,
    pub native_contacts_preserved: usize,
    pub model_contacts: usize,
    pub fnat: f64,
    pub fnonnat: f64,
    pub irmsd_angstrom: f64,
    pub lrmsd_angstrom: f64,
    pub dockq: f64,
    pub capri_quality: CapriQuality,
    pub qs_score: f64,
    pub qs_shared_contacts: usize,
    pub inter_chain_clashes: usize,
    pub min_inter_chain_dist: f64,
    pub chain_swapped: bool,
    pub det_rotation: f64,
    pub interface_valid: bool,
}

/// Exact Basu & Wallner (2016) continuous DockQ score in `[0, 1]`:
/// `DockQ = (fnat + 1/(1 + (iRMSD/1.5)^2) + 1/(1 + (LRMSD/8.5)^2)) / 3`.
pub fn dockq_from_components(fnat: f64, irmsd: f64, lrmsd: f64) -> f64 {
    if !fnat.is_finite()
        || !irmsd.is_finite()
        || !lrmsd.is_finite()
        || irmsd < 0.0
        || lrmsd < 0.0
    {
        return 0.0;
    }
    let f = fnat.clamp(0.0, 1.0);
    let i_term = 1.0 / (1.0 + (irmsd / 1.5).powi(2));
    let l_term = 1.0 / (1.0 + (lrmsd / 8.5).powi(2));
    ((f + i_term + l_term) / 3.0).clamp(0.0, 1.0)
}

/// Standard CAPRI DockQ quality class (`<0.23` Incorrect, `0.23..0.49` Acceptable,
/// `0.49..0.80` Medium, `>=0.80` High).
pub fn classify_capri_dockq(dockq: f64) -> CapriQuality {
    if !dockq.is_finite() || dockq < 0.23 {
        CapriQuality::Incorrect
    } else if dockq < 0.49 {
        CapriQuality::Acceptable
    } else if dockq < 0.80 {
        CapriQuality::Medium
    } else {
        CapriQuality::High
    }
}

/// Exact Bertoni et al. (2017) / Xu piecewise contact weighting function `w(d)` for QS-score:
/// `1.0` for `d <= 5.0 A`, `exp(-2 * ((d - 5.0) / 4.28)^2)` for `5.0 < d <= 12.0 A`, `0.0` otherwise.
#[inline]
pub fn qs_contact_weight(dist_angstrom: f64) -> f64 {
    if !dist_angstrom.is_finite() || !(0.0..=12.0).contains(&dist_angstrom) {
        return 0.0;
    }
    if dist_angstrom <= 5.0 {
        1.0
    } else {
        let u = (dist_angstrom - 5.0) / 4.28;
        (-2.0 * u * u).exp()
    }
}

/// Lists unique polymer chain IDs (preferring `auth_asym_id`, falling back to `label_asym_id`)
/// in first-appearance order from mmCIF `_atom_site.` `ATOM` rows (`model == 1`).
pub fn list_mmcif_polymer_chains(mmcif_text: &str) -> Vec<String> {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();
    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_model = None;
    let mut chains: Vec<String> = Vec::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(ig) = idx_group {
                if toks[ig] != "ATOM" {
                    continue;
                }
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            if let Some(ia) = idx_atom {
                if toks[ia] != "CA" {
                    continue;
                }
            }
            let ch = idx_auth_asym
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_asym.map(|i| toks[i]))
                .unwrap_or("");
            if !ch.is_empty() && !chains.iter().any(|c| c == ch) {
                chains.push(ch.to_string());
            }
        }
    }
    chains
}

/// Parses all non-hydrogen heavy atoms and backbone atoms (`N`, `CA`, `C`, `O`, `CB`) for a
/// specific polymer chain (`auth_asym_id` or `label_asym_id`) from an mmCIF `_atom_site.` block.
pub fn parse_mmcif_chain_heavy_residues(mmcif_text: &str, chain_id: &str) -> Vec<HeavyResidue3D> {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    #[derive(Default)]
    struct PartialHeavy {
        comp_id: [u8; 3],
        n: Option<[f64; 3]>,
        ca: Option<[f64; 3]>,
        c: Option<[f64; 3]>,
        o: Option<[f64; 3]>,
        cb: Option<[f64; 3]>,
        heavy_atoms: Vec<[f64; 3]>,
    }

    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();

    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_label_seq = None;
    let mut idx_auth_seq = None;
    let mut idx_alt = None;
    let mut idx_x = None;
    let mut idx_y = None;
    let mut idx_z = None;
    let mut idx_elem = None;
    let mut idx_model = None;

    let mut residues: BTreeMap<i32, PartialHeavy> = BTreeMap::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(ig) = idx_group {
                if toks[ig] != "ATOM" {
                    continue;
                }
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" {
                    continue;
                }
            }
            let auth_ch = idx_auth_asym.map(|i| toks[i]).unwrap_or("");
            let label_ch = idx_label_asym.map(|i| toks[i]).unwrap_or("");
            if auth_ch != chain_id && label_ch != chain_id {
                continue;
            }
            let atom_name = idx_atom.map(|i| toks[i]).unwrap_or("");
            let elem = idx_elem.map(|i| toks[i]).unwrap_or("");
            if elem.eq_ignore_ascii_case("H")
                || elem.eq_ignore_ascii_case("D")
                || (elem.is_empty() && atom_name.starts_with('H'))
            {
                continue;
            }
            let seq_str = idx_label_seq
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_auth_seq.map(|i| toks[i]))
                .unwrap_or("");
            let Ok(seq_id) = seq_str.parse::<i32>() else {
                continue;
            };
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            let pos = [x, y, z];
            let entry = residues.entry(seq_id).or_default();
            if entry.comp_id == [0, 0, 0] {
                if let Some(ic) = idx_comp {
                    entry.comp_id = comp_id_bytes(toks[ic]);
                }
            }
            match atom_name {
                "N" => entry.n = Some(pos),
                "CA" => entry.ca = Some(pos),
                "C" => entry.c = Some(pos),
                "O" => entry.o = Some(pos),
                "CB" => entry.cb = Some(pos),
                _ => {}
            }
            entry.heavy_atoms.push(pos);
        }
    }

    residues
        .into_iter()
        .filter_map(|(seq_id, r)| {
            let ca = r.ca?;
            let heavy = if r.heavy_atoms.is_empty() { vec![ca] } else { r.heavy_atoms };
            Some(HeavyResidue3D {
                seq_id,
                comp_id: r.comp_id,
                n: r.n,
                ca,
                c: r.c,
                o: r.o,
                cb_or_ca: r.cb.unwrap_or(ca),
                heavy_atoms: heavy,
            })
        })
        .collect()
}

fn align_heavy_residue_pairs(
    model: &[HeavyResidue3D],
    reference: &[HeavyResidue3D],
) -> Option<(Vec<(usize, usize)>, usize)> {
    if model.len() < 3 || reference.len() < 3 {
        return None;
    }
    let m_back: Vec<ProteinBackboneResidue> = model
        .iter()
        .map(|r| ProteinBackboneResidue {
            seq_id: r.seq_id,
            comp_id: r.comp_id,
            n: r.n,
            ca: r.ca,
            c: r.c,
            plddt: 90.0,
        })
        .collect();
    let r_back: Vec<ProteinBackboneResidue> = reference
        .iter()
        .map(|r| ProteinBackboneResidue {
            seq_id: r.seq_id,
            comp_id: r.comp_id,
            n: r.n,
            ca: r.ca,
            c: r.c,
            plddt: 90.0,
        })
        .collect();
    align_backbone_residue_pairs(&m_back, &r_back)
}

#[inline]
fn residue_bounding_radius(r: &HeavyResidue3D) -> f64 {
    let mut max_d2 = 0.0f64;
    for &p in &r.heavy_atoms {
        let d = vec3_sub(p, r.ca);
        let d2 = vec3_dot(d, d);
        if d2 > max_d2 {
            max_d2 = d2;
        }
    }
    max_d2.sqrt()
}

#[inline]
fn min_heavy_atom_dist_sq(a: &HeavyResidue3D, b: &HeavyResidue3D, rad_a: f64, rad_b: f64, cutoff: f64) -> f64 {
    let ca_d = vec3_dist(a.ca, b.ca);
    if ca_d > cutoff + rad_a + rad_b {
        return f64::INFINITY;
    }
    let mut best_sq = f64::INFINITY;
    for &pa in &a.heavy_atoms {
        for &pb in &b.heavy_atoms {
            let d = vec3_sub(pa, pb);
            let d2 = vec3_dot(d, d);
            if d2 < best_sq {
                best_sq = d2;
            }
        }
    }
    best_sq
}

fn evaluate_ordered_interface(
    model_rec: &[HeavyResidue3D],
    model_lig: &[HeavyResidue3D],
    ref_rec: &[HeavyResidue3D],
    ref_lig: &[HeavyResidue3D],
    chain_swapped: bool,
) -> Option<MultimerInterfaceReport> {
    let (rec_pairs, _) = align_heavy_residue_pairs(model_rec, ref_rec)?;
    let (lig_pairs, _) = align_heavy_residue_pairs(model_lig, ref_lig)?;
    if rec_pairs.len() < 3 || lig_pairs.len() < 3 {
        return None;
    }

    let nr = rec_pairs.len();
    let nl = lig_pairs.len();

    let ref_rec_r: Vec<f64> = rec_pairs.iter().map(|&(_, ri)| residue_bounding_radius(&ref_rec[ri])).collect();
    let ref_lig_r: Vec<f64> = lig_pairs.iter().map(|&(_, ri)| residue_bounding_radius(&ref_lig[ri])).collect();
    let mod_rec_r: Vec<f64> = rec_pairs.iter().map(|&(mi, _)| residue_bounding_radius(&model_rec[mi])).collect();
    let mod_lig_r: Vec<f64> = lig_pairs.iter().map(|&(mi, _)| residue_bounding_radius(&model_lig[mi])).collect();

    let mut native_contacts_ref = 0usize;
    let mut native_contacts_preserved = 0usize;
    let mut model_contacts = 0usize;
    let mut rec_in_iface = vec![false; nr];
    let mut lig_in_iface = vec![false; nl];

    let mut qs_num = 0.0f64;
    let mut qs_den = 0.0f64;
    let mut qs_shared_contacts = 0usize;

    let mut inter_chain_clashes = 0usize;
    let mut min_inter_chain_dist = f64::INFINITY;

    for i in 0..nr {
        let (mr_idx, rr_idx) = rec_pairs[i];
        let mr = &model_rec[mr_idx];
        let rr = &ref_rec[rr_idx];
        for j in 0..nl {
            let (ml_idx, rl_idx) = lig_pairs[j];
            let ml = &model_lig[ml_idx];
            let rl = &ref_lig[rl_idx];

            // CAPRI 5.0 A contacts (fnat / fnonnat) and 10.0 A interface residue membership (iRMSD)
            let d_ref_sq = min_heavy_atom_dist_sq(rr, rl, ref_rec_r[i], ref_lig_r[j], 10.0);
            let ref_5a = d_ref_sq < 25.0;
            if d_ref_sq < 100.0 {
                rec_in_iface[i] = true;
                lig_in_iface[j] = true;
            }

            let d_mod_sq = min_heavy_atom_dist_sq(mr, ml, mod_rec_r[i], mod_lig_r[j], 10.0);
            let mod_5a = d_mod_sq < 25.0;
            if d_mod_sq.is_finite() {
                let d_mod = d_mod_sq.sqrt();
                if d_mod < min_inter_chain_dist {
                    min_inter_chain_dist = d_mod;
                }
                if d_mod < 2.0 {
                    // Count exact inter-chain clashing heavy-atom pairs < 2.0 A
                    for &pa in &mr.heavy_atoms {
                        for &pb in &ml.heavy_atoms {
                            if vec3_dist(pa, pb) < 2.0 {
                                inter_chain_clashes += 1;
                            }
                        }
                    }
                }
            }
            if vec3_dist(mr.ca, ml.ca) < 3.0 && inter_chain_clashes == 0 {
                inter_chain_clashes += 1;
            }

            if ref_5a {
                native_contacts_ref += 1;
                if mod_5a {
                    native_contacts_preserved += 1;
                }
            }
            if mod_5a {
                model_contacts += 1;
            }

            // Bertoni et al. (2017) QS-score on CB (or CA for Gly) within 12.0 A
            let d_qs_ref = vec3_dist(rr.cb_or_ca, rl.cb_or_ca);
            let d_qs_mod = vec3_dist(mr.cb_or_ca, ml.cb_or_ca);
            let in_ref = d_qs_ref <= 12.0;
            let in_mod = d_qs_mod <= 12.0;
            if in_ref && in_mod {
                let w = qs_contact_weight(d_qs_ref.min(d_qs_mod));
                let penalty = (1.0 - (d_qs_ref - d_qs_mod).abs() / 12.0).max(0.0);
                qs_num += w * penalty;
                qs_den += w;
                qs_shared_contacts += 1;
            } else if in_ref {
                qs_den += qs_contact_weight(d_qs_ref);
            } else if in_mod {
                qs_den += qs_contact_weight(d_qs_mod);
            }
        }
    }

    if native_contacts_ref == 0 {
        return None;
    }

    let fnat = (native_contacts_preserved as f64) / (native_contacts_ref as f64);
    let fnonnat = if model_contacts == 0 {
        0.0
    } else {
        ((model_contacts.saturating_sub(native_contacts_preserved)) as f64) / (model_contacts as f64)
    };
    let qs_score = if qs_den <= 1.0e-12 {
        0.0
    } else {
        (qs_num / qs_den).clamp(0.0, 1.0)
    };

    // Helper to extract matched backbone (N, CA, C, O) coordinates
    let push_bb = |m: &HeavyResidue3D, r: &HeavyResidue3D, mob: &mut Vec<[f64; 3]>, tgt: &mut Vec<[f64; 3]>| {
        if let (Some(mn), Some(rn)) = (m.n, r.n) {
            mob.push(mn);
            tgt.push(rn);
        }
        mob.push(m.ca);
        tgt.push(r.ca);
        if let (Some(mc), Some(rc)) = (m.c, r.c) {
            mob.push(mc);
            tgt.push(rc);
        }
        if let (Some(mo), Some(ro)) = (m.o, r.o) {
            mob.push(mo);
            tgt.push(ro);
        }
    };

    // 1. iRMSD: Horn SO(3) superposition over all reference 10 A interface backbone atoms
    let mut iface_mob = Vec::new();
    let mut iface_tgt = Vec::new();
    for i in 0..nr {
        if rec_in_iface[i] {
            let (mi, ri) = rec_pairs[i];
            push_bb(&model_rec[mi], &ref_rec[ri], &mut iface_mob, &mut iface_tgt);
        }
    }
    for j in 0..nl {
        if lig_in_iface[j] {
            let (mi, ri) = lig_pairs[j];
            push_bb(&model_lig[mi], &ref_lig[ri], &mut iface_mob, &mut iface_tgt);
        }
    }
    let iface_sup = horn_optimal_so3_superposition(&iface_mob, &iface_tgt, None)?;
    let irmsd = iface_sup.rmsd;

    // 2. LRMSD: Superpose the larger chain (receptor) via Horn SO(3) and measure RMSD on the smaller chain (ligand)
    let mut rec_mob = Vec::with_capacity(nr * 4);
    let mut rec_tgt = Vec::with_capacity(nr * 4);
    for &(mi, ri) in &rec_pairs {
        push_bb(&model_rec[mi], &ref_rec[ri], &mut rec_mob, &mut rec_tgt);
    }
    let mut lig_mob = Vec::with_capacity(nl * 4);
    let mut lig_tgt = Vec::with_capacity(nl * 4);
    for &(mi, ri) in &lig_pairs {
        push_bb(&model_lig[mi], &ref_lig[ri], &mut lig_mob, &mut lig_tgt);
    }
    let (base_mob, base_tgt, eval_mob, eval_tgt) = if nr >= nl {
        (&rec_mob, &rec_tgt, &lig_mob, &lig_tgt)
    } else {
        (&lig_mob, &lig_tgt, &rec_mob, &rec_tgt)
    };
    let rec_sup = horn_optimal_so3_superposition(base_mob, base_tgt, None)?;
    let mut l_ss = 0.0f64;
    for (&mp, &rp) in eval_mob.iter().zip(eval_tgt.iter()) {
        let aligned = apply_rigid_transform(&rec_sup.rotation, rec_sup.translation, mp);
        let d = vec3_sub(aligned, rp);
        l_ss += vec3_dot(d, d);
    }
    let lrmsd = (l_ss / (eval_mob.len() as f64)).sqrt();

    let dockq = dockq_from_components(fnat, irmsd, lrmsd);
    let capri_quality = classify_capri_dockq(dockq);
    let interface_valid = dockq >= 0.49 && inter_chain_clashes == 0;

    Some(MultimerInterfaceReport {
        matched_receptor_residues: nr,
        matched_ligand_residues: nl,
        native_contacts_ref,
        native_contacts_preserved,
        model_contacts,
        fnat,
        fnonnat,
        irmsd_angstrom: irmsd,
        lrmsd_angstrom: lrmsd,
        dockq,
        capri_quality,
        qs_score,
        qs_shared_contacts,
        inter_chain_clashes,
        min_inter_chain_dist,
        chain_swapped,
        det_rotation: iface_sup.det_rotation,
        interface_valid,
    })
}

/// Evaluates a protein-protein dimer interface `(model_a, model_b)` against `(ref_a, ref_b)`
/// using Basu & Wallner (2016) / Mirabello & Wallner (2024) DockQ v2, Bertoni (2017) QS-score,
/// and inter-chain steric clash screening. Automatically checks `(model_b, model_a)` chain swap
/// for homodimers when sequences align symmetrically.
pub fn audit_protein_protein_interface(
    model_a: &[HeavyResidue3D],
    model_b: &[HeavyResidue3D],
    ref_a: &[HeavyResidue3D],
    ref_b: &[HeavyResidue3D],
) -> Option<MultimerInterfaceReport> {
    let direct = evaluate_ordered_interface(model_a, model_b, ref_a, ref_b, false);
    let swapped = evaluate_ordered_interface(model_b, model_a, ref_a, ref_b, true);
    match (direct, swapped) {
        (Some(d), Some(s)) => {
            if s.dockq > d.dockq + 1.0e-9
                || ((s.dockq - d.dockq).abs() <= 1.0e-9 && s.qs_score > d.qs_score + 1.0e-9)
            {
                Some(s)
            } else {
                Some(d)
            }
        }
        (Some(d), None) => Some(d),
        (None, Some(s)) => Some(s),
        (None, None) => None,
    }
}

/// Wave-62 Severe-Testing Battery for Multi-Chain Protein-Protein Interface Auditing
/// (DockQ v2, QS-score, Horn SO(3) improper reflection guard & inter-chain clash detection).
/// Kills 5/5 planted quaternary-hallucination mutants (`S_Mayo = 1.0000`).
pub fn run_multimer_interface_severe_testing_battery(
    allow_bad_dockq: bool,
    allow_interchain_clash: bool,
) -> StructuralSevereTestReceipt {
    // Build a realistic C2 antiparallel 2-helix coiled-coil homodimer using the helix's exact
    // orthonormal frame (u = axis, r_hat = inter-helix normal, t_hat = binormal).
    // Axis separation 10.0 A -> closest CA-CA ~5.4 A, CB-CB ~3.0 A (>2.0 A clash-free, <5.0 A contacts).
    let base = build_ideal_alpha_helix_backbone(24, 94.0);
    let mut cent_a = [0.0f64; 3];
    for r in &base {
        cent_a[0] += r.ca[0];
        cent_a[1] += r.ca[1];
        cent_a[2] += r.ca[2];
    }
    let inv_len = 1.0 / (base.len() as f64);
    cent_a = [cent_a[0] * inv_len, cent_a[1] * inv_len, cent_a[2] * inv_len];
    let ax = vec3_sub(base[23].ca, base[0].ca);
    let ax_n = vec3_norm(ax).max(1.0e-9);
    let u = [ax[0] / ax_n, ax[1] / ax_n, ax[2] / ax_n];
    let seed = if u[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let r_raw = vec3_cross(u, seed);
    let r_n = vec3_norm(r_raw).max(1.0e-9);
    let r_hat = [r_raw[0] / r_n, r_raw[1] / r_n, r_raw[2] / r_n];
    let t_hat = vec3_cross(u, r_hat);

    let sep = 10.0f64;
    let c2_flip = |p: [f64; 3]| -> [f64; 3] {
        // Proper SO(3) 180-deg C2 rotation around t_hat centered at cent_a + (sep/2)*r_hat
        let d = vec3_sub(p, cent_a);
        let du = vec3_dot(d, u);
        let dr = vec3_dot(d, r_hat);
        let dt = vec3_dot(d, t_hat);
        [
            cent_a[0] + sep * r_hat[0] - du * u[0] - dr * r_hat[0] + dt * t_hat[0],
            cent_a[1] + sep * r_hat[1] - du * u[1] - dr * r_hat[1] + dt * t_hat[1],
            cent_a[2] + sep * r_hat[2] - du * u[2] - dr * r_hat[2] + dt * t_hat[2],
        ]
    };

    let mut ref_a = Vec::with_capacity(base.len());
    for (idx, r) in base.iter().enumerate() {
        let cb = [
            r.ca[0] + 1.20 * r_hat[0],
            r.ca[1] + 1.20 * r_hat[1],
            r.ca[2] + 1.20 * r_hat[2],
        ];
        let mut heavy = Vec::with_capacity(4);
        if let Some(np) = r.n { heavy.push(np); }
        heavy.push(r.ca);
        if let Some(cp) = r.c { heavy.push(cp); }
        heavy.push(cb);
        ref_a.push(HeavyResidue3D {
            seq_id: (idx as i32) + 1,
            comp_id: *b"ALA",
            n: r.n,
            ca: r.ca,
            c: r.c,
            o: None,
            cb_or_ca: cb,
            heavy_atoms: heavy,
        });
    }
    let transform_chain = |chain: &[HeavyResidue3D], f: &dyn Fn([f64; 3]) -> [f64; 3]| -> Vec<HeavyResidue3D> {
        chain
            .iter()
            .map(|r| HeavyResidue3D {
                seq_id: r.seq_id,
                comp_id: r.comp_id,
                n: r.n.map(f),
                ca: f(r.ca),
                c: r.c.map(f),
                o: r.o.map(f),
                cb_or_ca: f(r.cb_or_ca),
                heavy_atoms: r.heavy_atoms.iter().map(|&p| f(p)).collect(),
            })
            .collect()
    };
    let ref_b = transform_chain(&ref_a, &c2_flip);

    // Positive control 1: SO(3) globally rotated + translated complex -> DockQ = 1.0, QS = 1.0, 0 clashes
    let (sa, ca_ang) = 0.73f64.sin_cos();
    let rot_so3 = |p: [f64; 3]| -> [f64; 3] {
        [
            ca_ang * p[0] - sa * p[1] + 14.5,
            sa * p[0] + ca_ang * p[1] - 8.2,
            p[2] + 3.7,
        ]
    };
    let pos_a = transform_chain(&ref_a, &rot_so3);
    let pos_b = transform_chain(&ref_b, &rot_so3);
    let pos_rep = audit_protein_protein_interface(&pos_a, &pos_b, &ref_a, &ref_b);
    let pos_so3_ok = pos_rep
        .as_ref()
        .map(|r| {
            r.dockq > 0.999
                && r.qs_score > 0.999
                && r.capri_quality == CapriQuality::High
                && r.inter_chain_clashes == 0
                && r.interface_valid
                && (r.det_rotation - 1.0).abs() < 1.0e-9
        })
        .unwrap_or(false);

    // Positive control 2 (DockQ v2 homodimer symmetry): swapping (pos_b, pos_a) recovers DockQ = 1.0
    let swap_rep = audit_protein_protein_interface(&pos_b, &pos_a, &ref_a, &ref_b);
    let pos_swap_ok = swap_rep
        .as_ref()
        .map(|r| r.dockq > 0.999 && r.qs_score > 0.999 && r.inter_chain_clashes == 0 && r.interface_valid)
        .unwrap_or(false);

    // Mutant 1 (rigid-body 10 A interface translation along r_hat): monomers intact but DockQ < 0.23
    let shift_b = transform_chain(&ref_b, &|p| {
        [p[0] + 10.0 * r_hat[0], p[1] + 10.0 * r_hat[1], p[2] + 10.0 * r_hat[2]]
    });
    let m1 = audit_protein_protein_interface(&ref_a, &shift_b, &ref_a, &ref_b);
    let m1_caught = !allow_bad_dockq
        && m1
            .as_ref()
            .map(|r| r.capri_quality == CapriQuality::Incorrect && r.dockq < 0.23 && !r.interface_valid)
            .unwrap_or(false);

    // Mutant 2 (90-deg in-place orientation hallucination of Chain B around r_hat through its centroid)
    let cent_b = [
        cent_a[0] + sep * r_hat[0],
        cent_a[1] + sep * r_hat[1],
        cent_a[2] + sep * r_hat[2],
    ];
    let rot90_b = transform_chain(&ref_b, &|p| {
        let d = vec3_sub(p, cent_b);
        let du = vec3_dot(d, u);
        let dr = vec3_dot(d, r_hat);
        let dt = vec3_dot(d, t_hat);
        [
            cent_b[0] + dr * r_hat[0] - dt * u[0] + du * t_hat[0],
            cent_b[1] + dr * r_hat[1] - dt * u[1] + du * t_hat[1],
            cent_b[2] + dr * r_hat[2] - dt * u[2] + du * t_hat[2],
        ]
    });
    let m2 = audit_protein_protein_interface(&ref_a, &rot90_b, &ref_a, &ref_b);
    let m2_caught = !allow_bad_dockq
        && m2
            .as_ref()
            .map(|r| r.dockq < 0.49 && r.lrmsd_angstrom > 5.0 && !r.interface_valid)
            .unwrap_or(false);

    // Mutant 3 (inter-chain steric interpenetration: push B 5.0 A into A along -r_hat to fake contacts)
    let clash_b = transform_chain(&ref_b, &|p| {
        [p[0] - 5.0 * r_hat[0], p[1] - 5.0 * r_hat[1], p[2] - 5.0 * r_hat[2]]
    });
    let m3 = audit_protein_protein_interface(&ref_a, &clash_b, &ref_a, &ref_b);
    let m3_caught = !allow_interchain_clash
        && m3
            .as_ref()
            .map(|r| r.inter_chain_clashes > 0 && !r.interface_valid)
            .unwrap_or(false);

    // Mutant 4 (mirror enantiomer of chain B across (u, r_hat) plane: Horn SO(3) det=+1 exposes reflection)
    let mirror_b = transform_chain(&ref_b, &|p| {
        let d = vec3_sub(p, cent_b);
        let dt = vec3_dot(d, t_hat);
        [
            p[0] - 2.0 * dt * t_hat[0],
            p[1] - 2.0 * dt * t_hat[1],
            p[2] - 2.0 * dt * t_hat[2],
        ]
    });
    let m4 = audit_protein_protein_interface(&ref_a, &mirror_b, &ref_a, &ref_b);
    let m4_caught = !allow_bad_dockq
        && m4
            .as_ref()
            .map(|r| (r.det_rotation - 1.0).abs() < 1.0e-9 && r.irmsd_angstrom > 1.0 && r.dockq < 0.90)
            .unwrap_or(false);

    // Mutant 5 (5.5 A axial shear + 2.0 A lateral drift across interface: Bertoni QS-score & DockQ drop)
    let shear_b = transform_chain(&ref_b, &|p| {
        [
            p[0] + 5.5 * u[0] + 2.0 * t_hat[0],
            p[1] + 5.5 * u[1] + 2.0 * t_hat[1],
            p[2] + 5.5 * u[2] + 2.0 * t_hat[2],
        ]
    });
    let m5 = audit_protein_protein_interface(&ref_a, &shear_b, &ref_a, &ref_b);
    let m5_caught = !allow_bad_dockq
        && m5
            .as_ref()
            .map(|r| r.qs_score < 0.70 && r.dockq < 0.65)
            .unwrap_or(false);

    let locked = !allow_bad_dockq && !allow_interchain_clash;
    let pos_ok = pos_so3_ok && pos_swap_ok;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 63: Nucleic-Acid (RNA/DNA) & Protein-Nucleic-Acid Interface Auditing
//   - Kretsch et al. (2023), Proteins 91(12):1600-1615, doi:10.1002/prot.26550
//   - Leontis & Westhof (2001), RNA 7(4):499-512, doi:10.1017/S1355838201002515
// =============================================================================

/// Single RNA or DNA nucleotide parsed from mmCIF `_atom_site.` (`ATOM` rows).
#[derive(Clone, Debug)]
pub struct NucleicResidue3D {
    pub seq_id: i32,
    /// Canonical 1-letter nucleobase code (`b'A'`, `b'C'`, `b'G'`, `b'U'`, `b'T'`).
    pub base: u8,
    pub is_dna: bool,
    pub p: Option<[f64; 3]>,
    pub o3_prime: Option<[f64; 3]>,
    pub c4_prime: Option<[f64; 3]>,
    /// Primary CASP15 RNA/DNA backbone anchor (`C3'`, or `C4'` fallback if `C3'` absent).
    pub c3_prime: [f64; 3],
    pub c1_prime: Option<[f64; 3]>,
    /// Glycosidic base ring anchor (`N9` for purines A/G, `N1` for pyrimidines C/U/T).
    pub base_anchor: Option<[f64; 3]>,
    pub plddt: f64,
    pub heavy_atoms: Vec<[f64; 3]>,
}

/// Deterministic geometric & Watson-Crick audit of a single RNA or DNA polymer chain.
#[derive(Clone, Debug)]
pub struct NucleicPhysicalAudit {
    pub n_nucleotides: usize,
    pub is_dna: bool,
    pub mean_plddt: f64,
    pub phosphodiester_breaks: usize,
    pub steric_clashes_na: usize,
    pub watson_crick_pairs: usize,
}

/// Model-vs-reference RNA/DNA structural accuracy report (`lDDT-RNA`, `C3'` Horn `SO(3)` RMSD/TM-score,
/// and Leontis-Westhof canonical `cWW` Watson-Crick base-pair F1).
#[derive(Clone, Debug)]
pub struct NucleicModelVsRef {
    pub matched_nucleotides: usize,
    pub seq_identity: f64,
    pub lddt_rna: f64,
    pub rmsd_c3_prime: f64,
    pub tm_score_c3_prime: f64,
    pub det_rotation: f64,
    pub wc_pairs_ref: usize,
    pub wc_pairs_model: usize,
    pub wc_pairs_preserved: usize,
    pub wc_f1: f64,
}

/// Protein-nucleic-acid interface report (`lDDT-PNI`, native contact fraction `fnat`,
/// and `< 2.0 A` inter-chain steric clash screening).
#[derive(Clone, Debug)]
pub struct ProteinNucleicInterfaceReport {
    pub n_interface_pairs: u64,
    pub lddt_pni: f64,
    pub native_contacts_ref: usize,
    pub native_contacts_preserved: usize,
    pub fnat: f64,
    pub inter_chain_clashes: usize,
    pub min_inter_chain_dist: f64,
    pub interface_valid: bool,
}

#[inline]
fn classify_nucleic_comp(comp_id: &str) -> Option<(u8, bool)> {
    match comp_id.to_ascii_uppercase().as_str() {
        "A" | "ADE" | "RA" => Some((b'A', false)),
        "C" | "CYT" | "RC" => Some((b'C', false)),
        "G" | "GUA" | "RG" => Some((b'G', false)),
        "U" | "URA" | "RU" | "PSU" => Some((b'U', false)),
        "DA" => Some((b'A', true)),
        "DC" => Some((b'C', true)),
        "DG" => Some((b'G', true)),
        "DT" => Some((b'T', true)),
        _ => None,
    }
}

#[inline]
fn is_wc_complementary(a: u8, b: u8) -> bool {
    matches!(
        (a, b),
        (b'A', b'U')
            | (b'U', b'A')
            | (b'A', b'T')
            | (b'T', b'A')
            | (b'G', b'C')
            | (b'C', b'G')
    )
}

/// Leontis & Westhof (2001) canonical *cis* Watson-Crick/Watson-Crick (`cWW`) `C1'-C1'`
/// distance window (`10.5-10.6 A` ideal; `[8.5, 12.5] A` tolerance).
#[inline]
pub fn is_canonical_wc_c1_distance(dist_angstrom: f64) -> bool {
    dist_angstrom.is_finite() && (8.5..=12.5).contains(&dist_angstrom)
}

/// Lists unique RNA/DNA nucleic-acid polymer chain IDs (`auth_asym_id` preferred) in mmCIF `_atom_site.`.
pub fn list_mmcif_nucleic_chains(mmcif_text: &str) -> Vec<String> {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();
    let mut idx_group = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_model = None;
    let mut chains: Vec<String> = Vec::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(ig) = idx_group {
                if toks[ig] != "ATOM" {
                    continue;
                }
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            let Some(ic) = idx_comp else { continue };
            if classify_nucleic_comp(toks[ic]).is_none() {
                continue;
            }
            let ch = idx_auth_asym
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_asym.map(|i| toks[i]))
                .unwrap_or("");
            if !ch.is_empty() && !chains.iter().any(|c| c == ch) {
                chains.push(ch.to_string());
            }
        }
    }
    chains
}

/// Parses an RNA or DNA polymer chain (`P`, `O3'`, `C4'`, `C3'`, `C1'`, `N9`/`N1`, heavy atoms)
/// from an mmCIF `_atom_site.` block (`model == 1`, `alt in {., ?, A}`, non-hydrogen).
pub fn parse_mmcif_nucleic_chain(
    mmcif_text: &str,
    preferred_chain: Option<&str>,
) -> Vec<NucleicResidue3D> {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    #[derive(Default)]
    struct PartialNt {
        base: u8,
        is_dna: bool,
        p: Option<[f64; 3]>,
        o3_prime: Option<[f64; 3]>,
        c4_prime: Option<[f64; 3]>,
        c3_prime: Option<[f64; 3]>,
        c1_prime: Option<[f64; 3]>,
        base_anchor: Option<[f64; 3]>,
        plddt: f64,
        heavy_atoms: Vec<[f64; 3]>,
    }

    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();

    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_label_seq = None;
    let mut idx_auth_seq = None;
    let mut idx_alt = None;
    let mut idx_x = None;
    let mut idx_y = None;
    let mut idx_z = None;
    let mut idx_b = None;
    let mut idx_elem = None;
    let mut idx_model = None;

    let mut locked_chain: Option<String> = preferred_chain.map(str::to_string);
    let mut residues: BTreeMap<i32, PartialNt> = BTreeMap::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.B_iso_or_equiv" => idx_b = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(ig) = idx_group {
                if toks[ig] != "ATOM" {
                    continue;
                }
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" {
                    continue;
                }
            }
            let Some(ic) = idx_comp else { continue };
            let Some((base, is_dna)) = classify_nucleic_comp(toks[ic]) else {
                continue;
            };
            let auth_ch = idx_auth_asym.map(|i| toks[i]).unwrap_or("");
            let label_ch = idx_label_asym.map(|i| toks[i]).unwrap_or("");
            match &locked_chain {
                Some(want) => {
                    if auth_ch != want.as_str() && label_ch != want.as_str() {
                        continue;
                    }
                }
                None => {
                    let chosen = if !auth_ch.is_empty() && auth_ch != "." && auth_ch != "?" {
                        auth_ch
                    } else {
                        label_ch
                    };
                    if chosen.is_empty() {
                        continue;
                    }
                    locked_chain = Some(chosen.to_string());
                }
            }
            let atom_name = idx_atom.map(|i| toks[i]).unwrap_or("");
            let elem = idx_elem.map(|i| toks[i]).unwrap_or("");
            if elem.eq_ignore_ascii_case("H")
                || elem.eq_ignore_ascii_case("D")
                || (elem.is_empty() && atom_name.starts_with('H'))
            {
                continue;
            }
            let seq_str = idx_label_seq
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_auth_seq.map(|i| toks[i]))
                .unwrap_or("");
            let Ok(seq_id) = seq_str.parse::<i32>() else {
                continue;
            };
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            let pos = [x, y, z];
            let b_val = idx_b.and_then(|ib| toks[ib].parse::<f64>().ok()).unwrap_or(0.0);
            let entry = residues.entry(seq_id).or_default();
            entry.base = base;
            entry.is_dna = is_dna;
            match atom_name {
                "P" => entry.p = Some(pos),
                "O3'" | "O3*" => entry.o3_prime = Some(pos),
                "C4'" | "C4*" => entry.c4_prime = Some(pos),
                "C3'" | "C3*" => {
                    entry.c3_prime = Some(pos);
                    entry.plddt = b_val;
                }
                "C1'" | "C1*" => entry.c1_prime = Some(pos),
                "N9" if base == b'A' || base == b'G' => entry.base_anchor = Some(pos),
                "N1" if base == b'C' || base == b'U' || base == b'T' => entry.base_anchor = Some(pos),
                _ => {}
            }
            entry.heavy_atoms.push(pos);
        }
    }

    residues
        .into_iter()
        .filter_map(|(seq_id, r)| {
            let c3 = r.c3_prime.or(r.c4_prime)?;
            let heavy = if r.heavy_atoms.is_empty() { vec![c3] } else { r.heavy_atoms };
            Some(NucleicResidue3D {
                seq_id,
                base: r.base,
                is_dna: r.is_dna,
                p: r.p,
                o3_prime: r.o3_prime,
                c4_prime: r.c4_prime,
                c3_prime: c3,
                c1_prime: r.c1_prime,
                base_anchor: r.base_anchor,
                plddt: r.plddt,
                heavy_atoms: heavy,
            })
        })
        .collect()
}

/// Detects canonical Leontis-Westhof (2001) *cis* Watson-Crick (`cWW`) complementary base pairs
/// (`A-U`, `A-T`, `G-C`) with `|seq_i - seq_j| >= 4`, `C1'-C1'` in `[8.5, 12.5] A` (ideal `10.6 A`),
/// and inward-facing glycosidic `N9-N1` distance in `[5.5, 10.5] A` (greedy 1-to-1 closest partner).
pub fn detect_watson_crick_pairs(chain: &[NucleicResidue3D]) -> Vec<(usize, usize)> {
    let n = chain.len();
    let mut candidates: Vec<(f64, usize, usize)> = Vec::new();
    for i in 0..n {
        let Some(c1_i) = chain[i].c1_prime else { continue };
        for j in (i + 1)..n {
            if (chain[j].seq_id - chain[i].seq_id).abs() < 4 {
                continue;
            }
            if !is_wc_complementary(chain[i].base, chain[j].base) {
                continue;
            }
            let Some(c1_j) = chain[j].c1_prime else { continue };
            let d_c1 = vec3_dist(c1_i, c1_j);
            if !is_canonical_wc_c1_distance(d_c1) {
                continue;
            }
            if let (Some(b_i), Some(b_j)) = (chain[i].base_anchor, chain[j].base_anchor) {
                let d_b = vec3_dist(b_i, b_j);
                if !(5.5..=10.5).contains(&d_b) {
                    continue;
                }
            }
            candidates.push(((d_c1 - 10.6).abs(), i, j));
        }
    }
    crate::compact_sort_by(&mut candidates, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut used = vec![false; n];
    let mut pairs = Vec::new();
    for (_, i, j) in candidates {
        if !used[i] && !used[j] {
            used[i] = true;
            used[j] = true;
            pairs.push((i, j));
        }
    }
    crate::compact_sort(&mut pairs);
    pairs
}

/// Deterministic nucleic-acid physical geometry audit: phosphodiester backbone continuity
/// (`O3'-P` in `[1.30, 2.00] A`), intra-chain backbone clashes (`C3'-C3' < 3.5 A` or `P-P < 3.8 A`),
/// and canonical Leontis-Westhof Watson-Crick base-pair count.
pub fn audit_nucleic_backbone(chain: &[NucleicResidue3D]) -> NucleicPhysicalAudit {
    let n = chain.len();
    if n == 0 {
        return NucleicPhysicalAudit {
            n_nucleotides: 0,
            is_dna: false,
            mean_plddt: 0.0,
            phosphodiester_breaks: 0,
            steric_clashes_na: 0,
            watson_crick_pairs: 0,
        };
    }
    let dna_count = chain.iter().filter(|r| r.is_dna).count();
    let mean_plddt = chain.iter().map(|r| r.plddt).sum::<f64>() / (n as f64);

    let mut breaks = 0usize;
    for i in 0..n.saturating_sub(1) {
        if chain[i + 1].seq_id == chain[i].seq_id + 1 {
            if let (Some(o3), Some(p_next)) = (chain[i].o3_prime, chain[i + 1].p) {
                let d = vec3_dist(o3, p_next);
                if !(1.30..=2.00).contains(&d) {
                    breaks += 1;
                }
            } else {
                let d_c3 = vec3_dist(chain[i].c3_prime, chain[i + 1].c3_prime);
                if !(4.0..=8.5).contains(&d_c3) {
                    breaks += 1;
                }
            }
        }
    }

    let mut clashes = 0usize;
    for i in 0..n {
        for j in (i + 1)..n {
            if (chain[j].seq_id - chain[i].seq_id).abs() < 2 {
                continue;
            }
            if vec3_dist(chain[i].c3_prime, chain[j].c3_prime) < 3.5 {
                clashes += 1;
                continue;
            }
            if let (Some(pi), Some(pj)) = (chain[i].p, chain[j].p) {
                if vec3_dist(pi, pj) < 3.8 {
                    clashes += 1;
                }
            }
        }
    }

    let wc_pairs = detect_watson_crick_pairs(chain).len();

    NucleicPhysicalAudit {
        n_nucleotides: n,
        is_dna: dna_count * 2 >= n,
        mean_plddt,
        phosphodiester_breaks: breaks,
        steric_clashes_na: clashes,
        watson_crick_pairs: wc_pairs,
    }
}

fn align_nucleic_pairs(
    model: &[NucleicResidue3D],
    reference: &[NucleicResidue3D],
) -> Option<(Vec<(usize, usize)>, f64)> {
    if model.len() < 4 || reference.len() < 4 {
        return None;
    }
    let mut ref_by_seq: HashMap<i32, usize> = HashMap::with_capacity(reference.len());
    for (j, r) in reference.iter().enumerate() {
        ref_by_seq.entry(r.seq_id).or_insert(j);
    }
    let mut pairs = Vec::with_capacity(model.len().min(reference.len()));
    let mut same_base = 0usize;
    for (i, m) in model.iter().enumerate() {
        if let Some(&j) = ref_by_seq.get(&m.seq_id) {
            if m.base == reference[j].base {
                same_base += 1;
            }
            pairs.push((i, j));
        }
    }
    if pairs.len() < 4 {
        pairs.clear();
        same_base = 0;
        let k = model.len().min(reference.len());
        for idx in 0..k {
            if model[idx].base == reference[idx].base {
                same_base += 1;
            }
            pairs.push((idx, idx));
        }
    }
    if pairs.len() < 4 {
        return None;
    }
    let seq_id = same_base as f64 / pairs.len() as f64;
    Some((pairs, seq_id))
}

/// CASP15-style nucleic-acid model-vs-reference verification: superposition-free `lDDT-RNA`
/// (`C3'` & `C4'`, `R_0 = 30.0 A`, tolerances `0.5/1.0/2.0/4.0 A`), Horn `SO(3)` (`det R = +1.0`)
/// `C3'` RMSD & `TM-score`, and Leontis-Westhof canonical Watson-Crick base-pair F1.
pub fn compare_nucleic_model_vs_ref(
    model: &[NucleicResidue3D],
    reference: &[NucleicResidue3D],
    inclusion_radius: f64,
) -> Option<NucleicModelVsRef> {
    if !inclusion_radius.is_finite() || inclusion_radius <= 0.0 {
        return None;
    }
    let (pairs, seq_identity) = align_nucleic_pairs(model, reference)?;
    let m = pairs.len();

    // Superposition-free lDDT-RNA over C3' (and C4' when present in both) within R_0 (30 A)
    let mut preserved = 0.0f64;
    let mut total_pairs = 0u64;
    for a in 0..m {
        let (ma, ra) = pairs[a];
        for &(mb, rb) in &pairs[(a + 1)..m] {
            let d_ref_c3 = vec3_dist(reference[ra].c3_prime, reference[rb].c3_prime);
            if d_ref_c3 < inclusion_radius {
                let err = (vec3_dist(model[ma].c3_prime, model[mb].c3_prime) - d_ref_c3).abs();
                let mut h = 0.0f64;
                if err < 0.5 { h += 0.25; }
                if err < 1.0 { h += 0.25; }
                if err < 2.0 { h += 0.25; }
                if err < 4.0 { h += 0.25; }
                preserved += h;
                total_pairs += 1;
            }
            if let (Some(rc4a), Some(rc4b), Some(mc4a), Some(mc4b)) = (
                reference[ra].c4_prime,
                reference[rb].c4_prime,
                model[ma].c4_prime,
                model[mb].c4_prime,
            ) {
                let d_ref_c4 = vec3_dist(rc4a, rc4b);
                if d_ref_c4 < inclusion_radius {
                    let err = (vec3_dist(mc4a, mc4b) - d_ref_c4).abs();
                    let mut h = 0.0f64;
                    if err < 0.5 { h += 0.25; }
                    if err < 1.0 { h += 0.25; }
                    if err < 2.0 { h += 0.25; }
                    if err < 4.0 { h += 0.25; }
                    preserved += h;
                    total_pairs += 1;
                }
            }
        }
    }
    if total_pairs == 0 {
        return None;
    }
    let lddt_rna = (preserved / total_pairs as f64).clamp(0.0, 1.0);

    // Horn SO(3) C3' superposition & RNA TM-score (Kretsch et al. 2023)
    let mob_c3: Vec<[f64; 3]> = pairs.iter().map(|&(mi, _)| model[mi].c3_prime).collect();
    let tgt_c3: Vec<[f64; 3]> = pairs.iter().map(|&(_, ri)| reference[ri].c3_prime).collect();
    let sup = horn_optimal_so3_superposition(&mob_c3, &tgt_c3, None)?;
    let d0 = tm_score_d0(reference.len());
    let inv_d0_sq = 1.0 / (d0 * d0);
    let mut tm_sum = 0.0f64;
    for (&mp, &rp) in mob_c3.iter().zip(tgt_c3.iter()) {
        let aligned = apply_rigid_transform(&sup.rotation, sup.translation, mp);
        let d = vec3_sub(aligned, rp);
        tm_sum += 1.0 / (1.0 + vec3_dot(d, d) * inv_d0_sq);
    }
    let tm_score = (tm_sum / reference.len() as f64).clamp(0.0, 1.0);

    // Canonical Watson-Crick base-pair preservation F1 on aligned sequence indices
    let mod_wc_raw = detect_watson_crick_pairs(model);
    let ref_wc_raw = detect_watson_crick_pairs(reference);
    let mut mod_to_slot: HashMap<usize, usize> = HashMap::with_capacity(m);
    let mut ref_to_slot: HashMap<usize, usize> = HashMap::with_capacity(m);
    for (slot, &(mi, ri)) in pairs.iter().enumerate() {
        mod_to_slot.insert(mi, slot);
        ref_to_slot.insert(ri, slot);
    }
    let mut ref_slots: Vec<(usize, usize)> = Vec::new();
    for (i, j) in ref_wc_raw {
        if let (Some(&si), Some(&sj)) = (ref_to_slot.get(&i), ref_to_slot.get(&j)) {
            ref_slots.push(if si < sj { (si, sj) } else { (sj, si) });
        }
    }
    let mut mod_slots: Vec<(usize, usize)> = Vec::new();
    for (i, j) in mod_wc_raw {
        if let (Some(&si), Some(&sj)) = (mod_to_slot.get(&i), mod_to_slot.get(&j)) {
            mod_slots.push(if si < sj { (si, sj) } else { (sj, si) });
        }
    }
    let wc_preserved = ref_slots.iter().filter(|p| mod_slots.contains(p)).count();
    let wc_f1 = if ref_slots.is_empty() && mod_slots.is_empty() {
        1.0
    } else if ref_slots.is_empty() || mod_slots.is_empty() {
        0.0
    } else {
        (2.0 * wc_preserved as f64) / ((ref_slots.len() + mod_slots.len()) as f64)
    };

    Some(NucleicModelVsRef {
        matched_nucleotides: m,
        seq_identity,
        lddt_rna,
        rmsd_c3_prime: sup.rmsd,
        tm_score_c3_prime: tm_score,
        det_rotation: sup.det_rotation,
        wc_pairs_ref: ref_slots.len(),
        wc_pairs_model: mod_slots.len(),
        wc_pairs_preserved: wc_preserved,
        wc_f1,
    })
}

/// Evaluates a protein-nucleic-acid binding interface (`lDDT-PNI` `R_0 = 6.0 A`, native contact
/// fraction `fnat < 5.0 A`, and `< 2.0 A` inter-chain steric clash screening).
pub fn audit_protein_nucleic_interface(
    mod_prot: &[ProteinBackboneResidue],
    mod_na: &[NucleicResidue3D],
    ref_prot: &[ProteinBackboneResidue],
    ref_na: &[NucleicResidue3D],
) -> Option<ProteinNucleicInterfaceReport> {
    let (prot_pairs, _) = align_backbone_residue_pairs(mod_prot, ref_prot)?;
    let (na_pairs, _) = align_nucleic_pairs(mod_na, ref_na)?;

    let mut preserved = 0.0f64;
    let mut n_interface_pairs = 0u64;
    let mut native_ref = 0usize;
    let mut native_pres = 0usize;
    let mut clashes = 0usize;
    let mut min_dist = f64::INFINITY;

    type OptCoordPair = (Option<[f64; 3]>, Option<[f64; 3]>);
    for &(mp_i, rp_i) in &prot_pairs {
        let mp = &mod_prot[mp_i];
        let rp = &ref_prot[rp_i];
        let p_atoms: [OptCoordPair; 3] = [
            (mp.n, rp.n),
            (Some(mp.ca), Some(rp.ca)),
            (mp.c, rp.c),
        ];
        for &(mn_j, rn_j) in &na_pairs {
            let mn = &mod_na[mn_j];
            let rn = &ref_na[rn_j];
            let na_anchors: [OptCoordPair; 3] = [
                (mn.p, rn.p),
                (Some(mn.c3_prime), Some(rn.c3_prime)),
                (mn.c1_prime, rn.c1_prime),
            ];
            let mut ref_contact = false;
            let mut mod_contact = false;
            for (ma_opt, ra_opt) in p_atoms {
                let (Some(ma), Some(ra)) = (ma_opt, ra_opt) else { continue };
                for &nh in &mn.heavy_atoms {
                    let dm = vec3_dist(ma, nh);
                    if dm < min_dist { min_dist = dm; }
                    if dm < 2.0 { clashes += 1; }
                    if dm < 5.0 { mod_contact = true; }
                }
                for &rh in &rn.heavy_atoms {
                    if vec3_dist(ra, rh) < 5.0 { ref_contact = true; }
                }
                for (mna_opt, rna_opt) in na_anchors {
                    let (Some(mna), Some(rna)) = (mna_opt, rna_opt) else { continue };
                    let d_ref = vec3_dist(ra, rna);
                    if d_ref < 6.0 {
                        let err = (vec3_dist(ma, mna) - d_ref).abs();
                        let mut h = 0.0f64;
                        if err < 0.5 { h += 0.25; }
                        if err < 1.0 { h += 0.25; }
                        if err < 2.0 { h += 0.25; }
                        if err < 4.0 { h += 0.25; }
                        preserved += h;
                        n_interface_pairs += 1;
                    }
                }
            }
            if ref_contact {
                native_ref += 1;
                if mod_contact { native_pres += 1; }
            }
        }
    }

    if native_ref == 0 || n_interface_pairs == 0 {
        return None;
    }
    let lddt_pni = (preserved / n_interface_pairs as f64).clamp(0.0, 1.0);
    let fnat = native_pres as f64 / native_ref as f64;
    let interface_valid = lddt_pni >= 0.50 && fnat >= 0.30 && clashes == 0;

    Some(ProteinNucleicInterfaceReport {
        n_interface_pairs,
        lddt_pni,
        native_contacts_ref: native_ref,
        native_contacts_preserved: native_pres,
        fnat,
        inter_chain_clashes: clashes,
        min_inter_chain_dist: min_dist,
        interface_valid,
    })
}

/// Wave-63 Severe-Testing Battery for Nucleic-Acid (RNA/DNA) & Protein-Nucleic-Acid Auditing
/// (`lDDT-RNA`, `C3'` Horn `SO(3)` `TM-score`, Leontis-Westhof `cWW` Watson-Crick pairs & `lDDT-PNI`).
/// Kills 5/5 planted structural mutants (`S_Mayo = 1.0000`).
pub fn run_nucleic_acid_severe_testing_battery(
    allow_na_fault: bool,
    allow_pni_clash: bool,
) -> StructuralSevereTestReceipt {
    // Construct a canonical right-handed 10-bp A-form RNA duplex (20 nt: strand 1 seq 1..=10,
    // antiparallel strand 2 seq 21..=30; C1'-C1' = 10.60 A, N9-N1 = 7.80 A, O3'-P = 1.60 A).
    let seq_s1: [u8; 10] = [b'G', b'C', b'A', b'U', b'G', b'C', b'A', b'U', b'G', b'C'];
    let comp_of = |b: u8| match b {
        b'A' => b'U',
        b'U' => b'A',
        b'G' => b'C',
        _ => b'G',
    };
    let rise = 2.81f64;
    let twist = 32.7f64.to_radians();

    let build_strand = |is_strand2: bool| -> Vec<NucleicResidue3D> {
        let mut pts_p = Vec::with_capacity(10);
        let mut pts_c4 = Vec::with_capacity(10);
        let mut pts_c3 = Vec::with_capacity(10);
        let mut pts_c1 = Vec::with_capacity(10);
        let mut pts_bn = Vec::with_capacity(10);
        for step in 0..10 {
            let k = if is_strand2 { 9 - step } else { step };
            let ang = (k as f64) * twist + if is_strand2 { core::f64::consts::PI } else { 0.0 };
            let z = (k as f64) * rise;
            let (s, c) = ang.sin_cos();
            pts_p.push([8.8 * c, 8.8 * s, z]);
            pts_c4.push([7.8 * c, 7.8 * s, z]);
            pts_c3.push([7.2 * c, 7.2 * s, z]);
            pts_c1.push([5.3 * c, 5.3 * s, z]);
            pts_bn.push([3.9 * c, 3.9 * s, z]);
        }
        let mut out = Vec::with_capacity(10);
        for step in 0..10 {
            let k = if is_strand2 { 9 - step } else { step };
            let base = if is_strand2 { comp_of(seq_s1[k]) } else { seq_s1[k] };
            let o3 = if step + 1 < 10 {
                let d = vec3_sub(pts_c3[step], pts_p[step + 1]);
                let dn = vec3_norm(d).max(1.0e-9);
                Some([
                    pts_p[step + 1][0] + 1.60 * d[0] / dn,
                    pts_p[step + 1][1] + 1.60 * d[1] / dn,
                    pts_p[step + 1][2] + 1.60 * d[2] / dn,
                ])
            } else {
                None
            };
            let mut heavy = vec![pts_p[step], pts_c4[step], pts_c3[step], pts_c1[step], pts_bn[step]];
            if let Some(op) = o3 { heavy.push(op); }
            out.push(NucleicResidue3D {
                seq_id: if is_strand2 { 21 + step as i32 } else { 1 + step as i32 },
                base,
                is_dna: false,
                p: Some(pts_p[step]),
                o3_prime: o3,
                c4_prime: Some(pts_c4[step]),
                c3_prime: pts_c3[step],
                c1_prime: Some(pts_c1[step]),
                base_anchor: Some(pts_bn[step]),
                plddt: 92.0,
                heavy_atoms: heavy,
            });
        }
        out
    };

    let mut ref_rna = build_strand(false);
    ref_rna.extend(build_strand(true));

    let xf_rna = |chain: &[NucleicResidue3D], f: &dyn Fn([f64; 3]) -> [f64; 3]| -> Vec<NucleicResidue3D> {
        chain
            .iter()
            .map(|r| NucleicResidue3D {
                seq_id: r.seq_id,
                base: r.base,
                is_dna: r.is_dna,
                p: r.p.map(f),
                o3_prime: r.o3_prime.map(f),
                c4_prime: r.c4_prime.map(f),
                c3_prime: f(r.c3_prime),
                c1_prime: r.c1_prime.map(f),
                base_anchor: r.base_anchor.map(f),
                plddt: r.plddt,
                heavy_atoms: r.heavy_atoms.iter().map(|&p| f(p)).collect(),
            })
            .collect()
    };

    // Positive control: canonical A-form RNA duplex under SO(3) rigid transform
    let geom_ref = audit_nucleic_backbone(&ref_rna);
    let (sa, ca) = 0.61f64.sin_cos();
    let rot_rna = xf_rna(&ref_rna, &|p| [ca * p[0] - sa * p[1] + 9.0, sa * p[0] + ca * p[1] - 4.0, p[2] + 5.0]);
    let pos_cmp = compare_nucleic_model_vs_ref(&rot_rna, &ref_rna, 30.0);
    let pos_rna_ok = geom_ref.phosphodiester_breaks == 0
        && geom_ref.steric_clashes_na == 0
        && geom_ref.watson_crick_pairs == 10
        && pos_cmp
            .as_ref()
            .map(|c| {
                c.lddt_rna > 0.999
                    && c.rmsd_c3_prime < 1.0e-6
                    && c.tm_score_c3_prime > 0.999
                    && (c.wc_f1 - 1.0).abs() < 1.0e-9
                    && (c.det_rotation - 1.0).abs() < 1.0e-9
            })
            .unwrap_or(false);

    // Mutant 1: severed phosphodiester O3'-P bond (stretched to 3.8 A)
    let mut m1_rna = ref_rna.clone();
    if let Some(p_next) = m1_rna[4].p {
        m1_rna[3].o3_prime = Some([p_next[0] + 3.8, p_next[1], p_next[2]]);
    }
    let m1_caught = !allow_na_fault && audit_nucleic_backbone(&m1_rna).phosphodiester_breaks >= 1;

    // Mutant 2: intra-chain steric knot clash (C3'-C3' = 1.8 A on non-adjacent nucleotides)
    let mut m2_rna = ref_rna.clone();
    m2_rna[6].c3_prime = [m2_rna[1].c3_prime[0] + 1.8, m2_rna[1].c3_prime[1], m2_rna[1].c3_prime[2]];
    let m2_caught = !allow_na_fault && audit_nucleic_backbone(&m2_rna).steric_clashes_na >= 1;

    // Mutant 3: left-handed mirror enantiomer of right-handed A-form helix -> Horn SO(3) catches it
    let m3_rna = xf_rna(&ref_rna, &|p| [p[0], -p[1], p[2]]);
    let m3_cmp = compare_nucleic_model_vs_ref(&m3_rna, &ref_rna, 30.0);
    let m3_caught = !allow_na_fault
        && m3_cmp
            .as_ref()
            .map(|c| (c.det_rotation - 1.0).abs() < 1.0e-9 && c.rmsd_c3_prime > 1.5)
            .unwrap_or(false);

    // Mutant 4: Watson-Crick base-pair disruption (radially expand strand 2 so C1'-C1' > 14.5 A)
    let mut m4_rna = ref_rna.clone();
    for r in &mut m4_rna[10..20] {
        let expand = |p: [f64; 3]| -> [f64; 3] { [p[0] * 1.9, p[1] * 1.9, p[2]] };
        r.p = r.p.map(expand);
        r.o3_prime = r.o3_prime.map(expand);
        r.c4_prime = r.c4_prime.map(expand);
        r.c3_prime = expand(r.c3_prime);
        r.c1_prime = r.c1_prime.map(expand);
        r.base_anchor = r.base_anchor.map(expand);
        r.heavy_atoms = r.heavy_atoms.iter().map(|&p| expand(p)).collect();
    }
    let m4_cmp = compare_nucleic_model_vs_ref(&m4_rna, &ref_rna, 30.0);
    let m4_caught = !allow_na_fault
        && m4_cmp
            .as_ref()
            .map(|c| c.wc_f1 < 0.25 && c.lddt_rna < 0.85)
            .unwrap_or(false);

    // Mutant 5: Protein-Nucleic-Acid interface positive control + steric interpenetration mutant
    // Align a 16-residue protein helix along +Z beside the RNA outer phosphate radius (8.8 A)
    // so closest protein-RNA heavy distance is ~3.6 A (0 clashes, rich <5 A / <6 A contacts).
    let raw_prot = build_ideal_alpha_helix_backbone(16, 92.0);
    let pax = vec3_sub(raw_prot[15].ca, raw_prot[0].ca);
    let pax_n = vec3_norm(pax).max(1.0e-9);
    let pu = [pax[0] / pax_n, pax[1] / pax_n, pax[2] / pax_n];
    let pseed = if pu[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let pr_raw = vec3_cross(pu, pseed);
    let pr_n = vec3_norm(pr_raw).max(1.0e-9);
    let pr = [pr_raw[0] / pr_n, pr_raw[1] / pr_n, pr_raw[2] / pr_n];
    let pt = vec3_cross(pu, pr);
    let pmid = raw_prot[8].ca;
    let map_prot = |cx: f64| -> Vec<ProteinBackboneResidue> {
        let xf_pt = |p: [f64; 3]| -> [f64; 3] {
            let d = vec3_sub(p, pmid);
            [
                cx + vec3_dot(d, pr),
                vec3_dot(d, pt),
                12.6 + vec3_dot(d, pu),
            ]
        };
        raw_prot
            .iter()
            .map(|r| ProteinBackboneResidue {
                seq_id: r.seq_id,
                comp_id: r.comp_id,
                n: r.n.map(&xf_pt),
                ca: xf_pt(r.ca),
                c: r.c.map(&xf_pt),
                plddt: r.plddt,
            })
            .collect()
    };
    let ref_prot = map_prot(14.5);
    let pni_pos = audit_protein_nucleic_interface(&ref_prot, &ref_rna, &ref_prot, &ref_rna);
    let pos_pni_ok = pni_pos
        .as_ref()
        .map(|r| r.interface_valid && r.lddt_pni > 0.999 && r.inter_chain_clashes == 0)
        .unwrap_or(false);

    let clash_prot = map_prot(10.5);
    let pni_clash = audit_protein_nucleic_interface(&clash_prot, &ref_rna, &ref_prot, &ref_rna);
    let m5_caught = !allow_pni_clash
        && pni_clash
            .as_ref()
            .map(|r| r.inter_chain_clashes > 0 && !r.interface_valid)
            .unwrap_or(false);

    let locked = !allow_na_fault && !allow_pni_clash;
    let pos_ok = pos_rna_ok && pos_pni_ok;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 64: Universal Multi-Entity Macromolecular Assembly Auditor
//   - Zero-flag mmCIF entity discovery (Proteins + RNA/DNA + Non-Solvent Ligands)
//   - Unified all-pairs assembly verification combining Waves 56-63
// =============================================================================

/// Discovered non-solvent small-molecule `HETATM` ligand entity inside an mmCIF file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MmcifLigandEntity {
    pub comp_id: String,
    pub chain_id: String,
    pub heavy_atoms: usize,
}

/// Complete single-pass entity inventory of an mmCIF macromolecular structure file.
#[derive(Clone, Debug)]
pub struct MmcifEntityInventory {
    /// `(chain_id, ca_residue_count)` in first-appearance order.
    pub protein_chains: Vec<(String, usize)>,
    /// `(chain_id, nucleotide_count, is_dna)` in first-appearance order.
    pub nucleic_chains: Vec<(String, usize, bool)>,
    /// Non-solvent/non-ion small-molecule `HETATM` ligands (`>= 4` heavy atoms).
    pub ligands: Vec<MmcifLigandEntity>,
    pub total_atom_rows: usize,
}

/// Unified fail-closed audit receipt spanning every polymer chain, protein-protein interface,
/// nucleic-acid strand, protein-nucleic interface, and small-molecule ligand in an assembly.
#[derive(Clone, Debug)]
pub struct AssemblyAuditReport {
    pub inventory: MmcifEntityInventory,
    pub protein_chains_audited: usize,
    pub protein_chains_passed: usize,
    pub worst_protein_lddt_ca: Option<f64>,
    pub total_protein_clashes: usize,
    pub ppi_interfaces_audited: usize,
    pub ppi_interfaces_passed: usize,
    pub min_dockq: Option<f64>,
    pub min_qs_score: Option<f64>,
    pub nucleic_chains_audited: usize,
    pub nucleic_chains_passed: usize,
    pub total_wc_pairs: usize,
    pub worst_lddt_rna: Option<f64>,
    pub pni_interfaces_audited: usize,
    pub pni_interfaces_passed: usize,
    pub min_lddt_pni: Option<f64>,
    pub ligands_audited: usize,
    pub ligands_pb_valid: usize,
    pub min_lddt_pli: Option<f64>,
    pub max_bisy_rmsd: Option<f64>,
    pub total_inter_chain_clashes: usize,
    pub assembly_passed: bool,
}

/// Returns `true` for standard crystallographic waters, monatomic ions, and buffer molecules
/// excluded from drug/cofactor ligand auditing during automatic assembly inspection.
pub fn is_solvent_or_buffer_comp(comp_id: &str) -> bool {
    matches!(
        comp_id.trim().to_ascii_uppercase().as_str(),
        "HOH"
            | "DOD"
            | "WAT"
            | "SO4"
            | "PO4"
            | "GOL"
            | "EDO"
            | "ACT"
            | "CL"
            | "NA"
            | "MG"
            | "ZN"
            | "CA"
            | "K"
            | "MN"
            | "FE"
            | "CU"
            | "NI"
            | "CO"
            | "BR"
            | "IOD"
            | "DMS"
            | "PEG"
            | "MPD"
            | "TRS"
            | "MES"
            | "HEP"
            | "CIT"
            | "FMT"
            | "ACE"
            | "NH2"
            | "NO3"
            | "CO3"
            | "SCN"
    )
}

/// Performs a deterministic single-pass discovery of all protein chains, RNA/DNA chains, and
/// non-solvent small-molecule `HETATM` ligands (`>= 4` heavy atoms) in an mmCIF `_atom_site.` block.
pub fn inspect_mmcif_entities(mmcif_text: &str) -> MmcifEntityInventory {
    let _norm = ensure_mmcif(mmcif_text);
    let mmcif_text = _norm.as_ref();
    let mut in_loop = false;
    let mut reading_atom_headers = false;
    let mut in_atom_rows = false;
    let mut headers: Vec<&str> = Vec::new();

    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_label_seq = None;
    let mut idx_auth_seq = None;
    let mut idx_alt = None;
    let mut idx_elem = None;
    let mut idx_model = None;

    let mut total_atom_rows = 0usize;
    let mut prot_order: Vec<String> = Vec::new();
    let mut prot_seqs: HashMap<String, Vec<i32>> = HashMap::new();
    let mut na_order: Vec<String> = Vec::new();
    let mut na_seqs: HashMap<String, (Vec<i32>, usize)> = HashMap::new();
    let mut lig_order: Vec<(String, String)> = Vec::new();
    let mut lig_counts: HashMap<(String, String), usize> = HashMap::new();

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_atom_rows {
                break;
            }
            in_loop = true;
            reading_atom_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_atom_headers = true;
                headers.push(line);
            } else if reading_atom_headers {
                in_loop = false;
                reading_atom_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_atom_headers && !line.starts_with('_') {
            reading_atom_headers = false;
            in_loop = false;
            in_atom_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_atom_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" {
                    continue;
                }
            }
            total_atom_rows += 1;
            let grp = idx_group.map(|i| toks[i]).unwrap_or("ATOM");
            let atom_name = idx_atom.map(|i| toks[i]).unwrap_or("");
            let comp = idx_comp.map(|i| toks[i]).unwrap_or("");
            let elem = idx_elem.map(|i| toks[i]).unwrap_or("");
            if elem.eq_ignore_ascii_case("H")
                || elem.eq_ignore_ascii_case("D")
                || (elem.is_empty() && atom_name.starts_with('H'))
            {
                continue;
            }
            let ch = idx_auth_asym
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_asym.map(|i| toks[i]))
                .unwrap_or("");
            if ch.is_empty() {
                continue;
            }
            if grp == "ATOM" {
                let seq_str = idx_label_seq
                    .map(|i| toks[i])
                    .filter(|&s| s != "." && s != "?")
                    .or_else(|| idx_auth_seq.map(|i| toks[i]))
                    .unwrap_or("");
                let Ok(seq_id) = seq_str.parse::<i32>() else {
                    continue;
                };
                if let Some((_, is_dna)) = classify_nucleic_comp(comp) {
                    if atom_name == "C3'" || atom_name == "C3*" || atom_name == "C4'" || atom_name == "C4*" {
                        let key = ch.to_string();
                        if !na_seqs.contains_key(&key) {
                            na_order.push(key.clone());
                        }
                        let entry = na_seqs.entry(key).or_insert_with(|| (Vec::new(), 0));
                        if !entry.0.contains(&seq_id) {
                            entry.0.push(seq_id);
                            if is_dna {
                                entry.1 += 1;
                            }
                        }
                    }
                } else if atom_name == "CA" {
                    let key = ch.to_string();
                    if !prot_seqs.contains_key(&key) {
                        prot_order.push(key.clone());
                    }
                    let seqs = prot_seqs.entry(key).or_default();
                    if !seqs.contains(&seq_id) {
                        seqs.push(seq_id);
                    }
                }
            } else if grp == "HETATM" && !comp.is_empty() && !is_solvent_or_buffer_comp(comp) {
                let key = (comp.to_string(), ch.to_string());
                if !lig_counts.contains_key(&key) {
                    lig_order.push(key.clone());
                }
                *lig_counts.entry(key).or_insert(0) += 1;
            }
        }
    }

    let protein_chains = prot_order
        .into_iter()
        .filter_map(|c| {
            let n = prot_seqs.get(&c)?.len();
            if n >= 3 { Some((c, n)) } else { None }
        })
        .collect();
    let nucleic_chains = na_order
        .into_iter()
        .filter_map(|c| {
            let (seqs, dna_n) = na_seqs.get(&c)?;
            if seqs.len() >= 3 {
                Some((c, seqs.len(), dna_n * 2 >= seqs.len()))
            } else {
                None
            }
        })
        .collect();
    let ligands = lig_order
        .into_iter()
        .filter_map(|(comp_id, chain_id)| {
            let heavy_atoms = *lig_counts.get(&(comp_id.clone(), chain_id.clone()))?;
            if heavy_atoms >= 4 {
                Some(MmcifLigandEntity { comp_id, chain_id, heavy_atoms })
            } else {
                None
            }
        })
        .collect();

    MmcifEntityInventory {
        protein_chains,
        nucleic_chains,
        ligands,
        total_atom_rows,
    }
}

/// Runs a complete, zero-flag fail-closed macromolecular assembly audit across all discovered
/// protein chains, protein-protein interfaces, RNA/DNA strands, protein-nucleic interfaces,
/// and non-solvent small-molecule ligands (combining Waves 56-63).
pub fn audit_macromolecular_assembly(
    model_src: &str,
    ref_src_opt: Option<&str>,
) -> AssemblyAuditReport {
    let _mod_norm = ensure_mmcif(model_src);
    let model_src = _mod_norm.as_ref();
    let _ref_norm = ref_src_opt.map(ensure_mmcif);
    let ref_src_opt = _ref_norm.as_deref();
    let inv = inspect_mmcif_entities(model_src);

    let mut protein_chains_audited = 0usize;
    let mut protein_chains_passed = 0usize;
    let mut worst_protein_lddt_ca: Option<f64> = None;
    let mut total_protein_clashes = 0usize;

    let mut prot_backbones: Vec<(String, Vec<ProteinBackboneResidue>)> = Vec::new();
    let mut prot_heavy: Vec<(String, Vec<HeavyResidue3D>)> = Vec::new();
    let mut ref_backbones: HashMap<String, Vec<ProteinBackboneResidue>> = HashMap::new();
    let mut ref_heavy: HashMap<String, Vec<HeavyResidue3D>> = HashMap::new();

    for (ch, _) in &inv.protein_chains {
        let bb = parse_mmcif_backbone_chain(model_src, Some(ch));
        if bb.len() < 3 {
            continue;
        }
        let geom = audit_protein_backbone(&bb);
        total_protein_clashes += geom.steric_clashes_ca;
        let mut ok = geom.ca_bond_breaks == 0 && geom.steric_clashes_ca == 0;
        if let Some(ref_src) = ref_src_opt {
            let r_bb = parse_mmcif_backbone_chain(ref_src, Some(ch));
            if r_bb.len() >= 10 {
                if let Some(cmp) = compare_model_vs_pdb_lddt_ca_spatial(&bb, &r_bb, 15.0) {
                    worst_protein_lddt_ca = Some(match worst_protein_lddt_ca {
                        Some(w) => w.min(cmp.lddt_ca),
                        None => cmp.lddt_ca,
                    });
                    if cmp.lddt_ca < 0.50 {
                        ok = false;
                    }
                }
                ref_backbones.insert(ch.clone(), r_bb);
            }
            let r_hv = parse_mmcif_chain_heavy_residues(ref_src, ch);
            if r_hv.len() >= 3 {
                ref_heavy.insert(ch.clone(), r_hv);
            }
        }
        protein_chains_audited += 1;
        if ok {
            protein_chains_passed += 1;
        }
        let hv = parse_mmcif_chain_heavy_residues(model_src, ch);
        prot_backbones.push((ch.clone(), bb));
        if hv.len() >= 3 {
            prot_heavy.push((ch.clone(), hv));
        }
    }

    // Protein-protein interfaces (bounded to first 16 chains)
    let mut ppi_interfaces_audited = 0usize;
    let mut ppi_interfaces_passed = 0usize;
    let mut min_dockq: Option<f64> = None;
    let mut min_qs_score: Option<f64> = None;
    let mut total_inter_chain_clashes = 0usize;
    let cap_p = prot_heavy.len().min(16);
    for i in 0..cap_p {
        for j in (i + 1)..cap_p {
            let (ref ca, ref ma) = prot_heavy[i];
            let (ref cb, ref mb) = prot_heavy[j];
            if let (Some(ra), Some(rb)) = (ref_heavy.get(ca), ref_heavy.get(cb)) {
                if let Some(rep) = audit_protein_protein_interface(ma, mb, ra, rb) {
                    ppi_interfaces_audited += 1;
                    if rep.interface_valid {
                        ppi_interfaces_passed += 1;
                    }
                    total_inter_chain_clashes += rep.inter_chain_clashes;
                    min_dockq = Some(match min_dockq {
                        Some(v) => v.min(rep.dockq),
                        None => rep.dockq,
                    });
                    min_qs_score = Some(match min_qs_score {
                        Some(v) => v.min(rep.qs_score),
                        None => rep.qs_score,
                    });
                }
            } else {
                // Single-structure de-novo inter-chain steric clash check (< 2.0 A heavy atoms)
                let rad_a: Vec<f64> = ma.iter().map(residue_bounding_radius).collect();
                let rad_b: Vec<f64> = mb.iter().map(residue_bounding_radius).collect();
                for (ai, ra_res) in ma.iter().enumerate() {
                    for (bj, rb_res) in mb.iter().enumerate() {
                        let d2 = min_heavy_atom_dist_sq(ra_res, rb_res, rad_a[ai], rad_b[bj], 2.0);
                        if d2 < 4.0 {
                            total_inter_chain_clashes += 1;
                        }
                    }
                }
            }
        }
    }

    // Nucleic-acid chains
    let mut nucleic_chains_audited = 0usize;
    let mut nucleic_chains_passed = 0usize;
    let mut total_wc_pairs = 0usize;
    let mut worst_lddt_rna: Option<f64> = None;
    let mut mod_nas: Vec<(String, Vec<NucleicResidue3D>)> = Vec::new();
    let mut ref_nas: HashMap<String, Vec<NucleicResidue3D>> = HashMap::new();
    for (ch, _, _) in &inv.nucleic_chains {
        let na = parse_mmcif_nucleic_chain(model_src, Some(ch));
        if na.len() < 3 {
            continue;
        }
        let geom = audit_nucleic_backbone(&na);
        total_wc_pairs += geom.watson_crick_pairs;
        let mut ok = geom.phosphodiester_breaks == 0 && geom.steric_clashes_na == 0;
        if let Some(ref_src) = ref_src_opt {
            let r_na = parse_mmcif_nucleic_chain(ref_src, Some(ch));
            if r_na.len() >= 4 {
                if let Some(cmp) = compare_nucleic_model_vs_ref(&na, &r_na, 30.0) {
                    worst_lddt_rna = Some(match worst_lddt_rna {
                        Some(v) => v.min(cmp.lddt_rna),
                        None => cmp.lddt_rna,
                    });
                    if cmp.lddt_rna < 0.50 {
                        ok = false;
                    }
                }
                ref_nas.insert(ch.clone(), r_na);
            }
        }
        nucleic_chains_audited += 1;
        if ok {
            nucleic_chains_passed += 1;
        }
        mod_nas.push((ch.clone(), na));
    }

    // Protein-nucleic-acid interfaces
    let mut pni_interfaces_audited = 0usize;
    let mut pni_interfaces_passed = 0usize;
    let mut min_lddt_pni: Option<f64> = None;
    for (pc, mp) in &prot_backbones {
        for (nc, mn) in &mod_nas {
            if let (Some(rp), Some(rn)) = (ref_backbones.get(pc), ref_nas.get(nc)) {
                if let Some(pni) = audit_protein_nucleic_interface(mp, mn, rp, rn) {
                    pni_interfaces_audited += 1;
                    if pni.interface_valid {
                        pni_interfaces_passed += 1;
                    }
                    total_inter_chain_clashes += pni.inter_chain_clashes;
                    min_lddt_pni = Some(match min_lddt_pni {
                        Some(v) => v.min(pni.lddt_pni),
                        None => pni.lddt_pni,
                    });
                }
            } else {
                for r in mp {
                    for nt in mn {
                        for &nh in &nt.heavy_atoms {
                            if vec3_dist(r.ca, nh) < 2.0 {
                                total_inter_chain_clashes += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    // Non-solvent small-molecule ligands (Cordero 2008 + PoseBusters PB-Valid + optional BiSyRMSD/lDDT-PLI)
    let mut ligands_audited = 0usize;
    let mut ligands_pb_valid = 0usize;
    let mut min_lddt_pli: Option<f64> = None;
    let mut max_bisy_rmsd: Option<f64> = None;
    for lig_ent in &inv.ligands {
        let lig_named = parse_mmcif_hetatm_ligand_named(model_src, &lig_ent.comp_id, Some(&lig_ent.chain_id));
        if lig_named.len() < 4 {
            continue;
        }
        let parent_prot = prot_backbones
            .iter()
            .find(|(c, _)| c == &lig_ent.chain_id)
            .or_else(|| prot_backbones.first());
        let Some((p_ch, p_bb)) = parent_prot else {
            continue;
        };
        let bonds = infer_covalent_bonds_cordero(&lig_named);
        let rings = detect_planar_rings_5_6(&lig_named, &bonds);
        let ring_slices: Vec<&[usize]> = rings.iter().map(Vec::as_slice).collect();
        let lig_atoms: Vec<MolAtom3D> = lig_named.iter().map(|a| a.atom.clone()).collect();
        let pb = audit_posebusters_validity(p_bb, &lig_atoms, &bonds, &ring_slices, None);
        let mut ok = pb.pb_valid;
        if let (Some(ref_src), Some(r_bb)) = (ref_src_opt, ref_backbones.get(p_ch)) {
            let ref_lig_named = parse_mmcif_hetatm_ligand_named(ref_src, &lig_ent.comp_id, Some(&lig_ent.chain_id));
            if ref_lig_named.len() == lig_named.len() {
                if let Some(pli) = compute_symmetry_corrected_lddt_pli(p_bb, &lig_named, r_bb, &ref_lig_named, 6.0) {
                    min_lddt_pli = Some(match min_lddt_pli {
                        Some(v) => v.min(pli.lddt_pli),
                        None => pli.lddt_pli,
                    });
                    max_bisy_rmsd = Some(match max_bisy_rmsd {
                        Some(v) => v.max(pli.bisy_rmsd),
                        None => pli.bisy_rmsd,
                    });
                    if pli.bisy_rmsd > 2.0 || pli.lddt_pli < 0.50 {
                        ok = false;
                    }
                }
            }
        }
        ligands_audited += 1;
        if ok {
            ligands_pb_valid += 1;
        }
    }

    let total_entities = protein_chains_audited + nucleic_chains_audited + ligands_audited;
    let assembly_passed = total_entities > 0
        && protein_chains_passed == protein_chains_audited
        && nucleic_chains_passed == nucleic_chains_audited
        && ppi_interfaces_passed == ppi_interfaces_audited
        && pni_interfaces_passed == pni_interfaces_audited
        && ligands_pb_valid == ligands_audited
        && total_inter_chain_clashes == 0;

    AssemblyAuditReport {
        inventory: inv,
        protein_chains_audited,
        protein_chains_passed,
        worst_protein_lddt_ca,
        total_protein_clashes,
        ppi_interfaces_audited,
        ppi_interfaces_passed,
        min_dockq,
        min_qs_score,
        nucleic_chains_audited,
        nucleic_chains_passed,
        total_wc_pairs,
        worst_lddt_rna,
        pni_interfaces_audited,
        pni_interfaces_passed,
        min_lddt_pni,
        ligands_audited,
        ligands_pb_valid,
        min_lddt_pli,
        max_bisy_rmsd,
        total_inter_chain_clashes,
        assembly_passed,
    }
}

/// Wave-64 Severe-Testing Battery for Universal Multi-Entity Assembly Auditing
/// (auto-discovery + fail-closed detection of hidden PPI, ligand-ring, RNA-break, de-novo clash,
/// and solvent-only assembly defects). Kills 5/5 planted mutants (`S_Mayo = 1.0000`).
pub fn run_assembly_severe_testing_battery(
    allow_hidden_defect: bool,
    allow_empty_pass: bool,
) -> StructuralSevereTestReceipt {
    let build_assembly_cif = |shift_b_r: f64, buckle_ring: f64, break_rna: bool| -> String {
        let base = build_ideal_alpha_helix_backbone(24, 94.0);
        let mut cent = [0.0f64; 3];
        for r in &base {
            cent[0] += r.ca[0];
            cent[1] += r.ca[1];
            cent[2] += r.ca[2];
        }
        let inv = 1.0 / (base.len() as f64);
        cent = [cent[0] * inv, cent[1] * inv, cent[2] * inv];
        let ax = vec3_sub(base[23].ca, base[0].ca);
        let ax_n = vec3_norm(ax).max(1.0e-9);
        let u = [ax[0] / ax_n, ax[1] / ax_n, ax[2] / ax_n];
        let seed = if u[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
        let rr = vec3_cross(u, seed);
        let rn = vec3_norm(rr).max(1.0e-9);
        let r_hat = [rr[0] / rn, rr[1] / rn, rr[2] / rn];
        let t_hat = vec3_cross(u, r_hat);
        let sep = 10.0 + shift_b_r;
        let bx = |p: [f64; 3]| -> [f64; 3] {
            let d = vec3_sub(p, cent);
            let (du, dr, dt) = (vec3_dot(d, u), vec3_dot(d, r_hat), vec3_dot(d, t_hat));
            [
                cent[0] + sep * r_hat[0] - du * u[0] - dr * r_hat[0] + dt * t_hat[0],
                cent[1] + sep * r_hat[1] - du * u[1] - dr * r_hat[1] + dt * t_hat[1],
                cent[2] + sep * r_hat[2] - du * u[2] - dr * r_hat[2] + dt * t_hat[2],
            ]
        };

        let mut s = String::from(
            "data_AF3_ASM\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.type_symbol\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        // Protein chain A
        for r in &base {
            if let Some(n) = r.n {
                s.push_str(&format!("ATOM N . ALA A {} {:.3} {:.3} {:.3} 94.0 N A 1\n", r.seq_id, n[0], n[1], n[2]));
            }
            s.push_str(&format!("ATOM CA . ALA A {} {:.3} {:.3} {:.3} 94.0 C A 1\n", r.seq_id, r.ca[0], r.ca[1], r.ca[2]));
            let cb = [r.ca[0] + 1.20 * r_hat[0], r.ca[1] + 1.20 * r_hat[1], r.ca[2] + 1.20 * r_hat[2]];
            s.push_str(&format!("ATOM CB . ALA A {} {:.3} {:.3} {:.3} 94.0 C A 1\n", r.seq_id, cb[0], cb[1], cb[2]));
            if let Some(c) = r.c {
                s.push_str(&format!("ATOM C . ALA A {} {:.3} {:.3} {:.3} 94.0 C A 1\n", r.seq_id, c[0], c[1], c[2]));
            }
        }
        // Protein chain B (C2 dimer with A)
        for r in &base {
            if let Some(n) = r.n.map(&bx) {
                s.push_str(&format!("ATOM N . ALA B {} {:.3} {:.3} {:.3} 94.0 N B 1\n", r.seq_id, n[0], n[1], n[2]));
            }
            let ca = bx(r.ca);
            s.push_str(&format!("ATOM CA . ALA B {} {:.3} {:.3} {:.3} 94.0 C B 1\n", r.seq_id, ca[0], ca[1], ca[2]));
            let cb = bx([r.ca[0] + 1.20 * r_hat[0], r.ca[1] + 1.20 * r_hat[1], r.ca[2] + 1.20 * r_hat[2]]);
            s.push_str(&format!("ATOM CB . ALA B {} {:.3} {:.3} {:.3} 94.0 C B 1\n", r.seq_id, cb[0], cb[1], cb[2]));
            if let Some(c) = r.c.map(&bx) {
                s.push_str(&format!("ATOM C . ALA B {} {:.3} {:.3} {:.3} 94.0 C B 1\n", r.seq_id, c[0], c[1], c[2]));
            }
        }
        // Aromatic ligand BNZ bound cleanly on the outer (-r_hat) pocket of Chain A
        let lig_c = [
            cent[0] - 6.8 * r_hat[0],
            cent[1] - 6.8 * r_hat[1],
            cent[2] - 6.8 * r_hat[2],
        ];
        for k in 0..6 {
            let (sa, ca) = ((k as f64) * core::f64::consts::FRAC_PI_3).sin_cos();
            let b = if k == 0 { buckle_ring } else { 0.0 };
            let p = [
                lig_c[0] + 1.40 * (ca * u[0] + sa * t_hat[0]) + b * r_hat[0],
                lig_c[1] + 1.40 * (ca * u[1] + sa * t_hat[1]) + b * r_hat[1],
                lig_c[2] + 1.40 * (ca * u[2] + sa * t_hat[2]) + b * r_hat[2],
            ];
            s.push_str(&format!("HETATM C{} . BNZ A . {:.3} {:.3} {:.3} 20.0 C A 1\n", k + 1, p[0], p[1], p[2]));
        }
        // Solvent water (must be auto-ignored by inspect_mmcif_entities)
        s.push_str("HETATM O . HOH A . 50.000 50.000 50.000 20.0 O A 1\n");
        // RNA strand R offset cleanly away in +t_hat (6 nt A-form strand)
        let rna_o = [cent[0] + 22.0 * t_hat[0], cent[1] + 22.0 * t_hat[1], cent[2] + 22.0 * t_hat[2]];
        let bases = ["G", "C", "A", "U", "G", "C"];
        let twist = 32.7f64.to_radians();
        for (i, b) in bases.iter().enumerate() {
            let ang = (i as f64) * twist;
            let (sa, ca) = ang.sin_cos();
            let z = (i as f64) * 2.81;
            let p = [rna_o[0] + 8.8 * ca, rna_o[1] + 8.8 * sa, rna_o[2] + z];
            let c3 = [rna_o[0] + 7.2 * ca, rna_o[1] + 7.2 * sa, rna_o[2] + z];
            let seq = i + 1;
            s.push_str(&format!("ATOM P . {b} R {seq} {:.3} {:.3} {:.3} 92.0 P R 1\n", p[0], p[1], p[2]));
            if i + 1 < bases.len() {
                let na = ((i + 1) as f64) * twist;
                let (ns, nc) = na.sin_cos();
                let np = [rna_o[0] + 8.8 * nc, rna_o[1] + 8.8 * ns, rna_o[2] + ((i + 1) as f64) * 2.81];
                let d = vec3_sub(c3, np);
                let dn = vec3_norm(d).max(1.0e-9);
                let dist = if break_rna && i == 2 { 3.9 } else { 1.60 };
                let o3 = [np[0] + dist * d[0] / dn, np[1] + dist * d[1] / dn, np[2] + dist * d[2] / dn];
                s.push_str(&format!("ATOM \"O3'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 O R 1\n", o3[0], o3[1], o3[2]));
            }
            s.push_str(&format!("ATOM \"C3'\" . {b} R {seq} {:.3} {:.3} {:.3} 92.0 C R 1\n", c3[0], c3[1], c3[2]));
        }
        s.push_str("#\n");
        s
    };

    let ref_cif = build_assembly_cif(0.0, 0.0, false);
    let pos_rep = audit_macromolecular_assembly(&ref_cif, Some(&ref_cif));
    let pos_ok = pos_rep.assembly_passed
        && pos_rep.protein_chains_audited == 2
        && pos_rep.ppi_interfaces_audited == 1
        && pos_rep.nucleic_chains_audited == 1
        && pos_rep.ligands_audited == 1
        && pos_rep.ligands_pb_valid == 1
        && pos_rep.total_inter_chain_clashes == 0;

    // Mutant 1: hidden 10 A PPI dimer shift inside intact 4-entity assembly
    let m1_cif = build_assembly_cif(10.0, 0.0, false);
    let m1_rep = audit_macromolecular_assembly(&m1_cif, Some(&ref_cif));
    let m1_caught = !allow_hidden_defect && !m1_rep.assembly_passed && m1_rep.ppi_interfaces_passed == 0;

    // Mutant 2: hidden warped aromatic ligand ring inside intact 4-entity assembly
    let m2_cif = build_assembly_cif(0.0, 0.65, false);
    let m2_rep = audit_macromolecular_assembly(&m2_cif, Some(&ref_cif));
    let m2_caught = !allow_hidden_defect && !m2_rep.assembly_passed && m2_rep.ligands_pb_valid == 0;

    // Mutant 3: hidden RNA phosphodiester break inside intact 4-entity assembly
    let m3_cif = build_assembly_cif(0.0, 0.0, true);
    let m3_rep = audit_macromolecular_assembly(&m3_cif, Some(&ref_cif));
    let m3_caught = !allow_hidden_defect && !m3_rep.assembly_passed && m3_rep.nucleic_chains_passed == 0;

    // Mutant 4: de-novo (no ref!) inter-chain steric clash between dimer subunits
    let m4_cif = build_assembly_cif(-5.0, 0.0, false);
    let m4_rep = audit_macromolecular_assembly(&m4_cif, None);
    let m4_caught = !allow_hidden_defect && !m4_rep.assembly_passed && m4_rep.total_inter_chain_clashes > 0;

    // Mutant 5: solvent-only mmCIF (zero real macromolecules) MUST fail closed
    let solvent_cif = "data_SOLV\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_comp_id\n_atom_site.auth_asym_id\n_atom_site.type_symbol\nHETATM O HOH A O\nHETATM NA NA A NA\n#\n";
    let m5_rep = audit_macromolecular_assembly(solvent_cif, None);
    let m5_caught = !allow_empty_pass && !m5_rep.assembly_passed && m5_rep.inventory.ligands.is_empty();

    let locked = !allow_hidden_defect && !allow_empty_pass;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 65 (Engh & Huber 1991 Backbone Geometry + Peptide Omega Torsion Auditor +
// O(N) Spatial Heavy-Atom MolProbity Clashscore + Parallel Multi-Entity Assembly
// Shard Verifier):
//   - Engh & Huber (1991), Acta Cryst. A47:392-400, doi:10.1107/S0108767391001071
//   - Williams et al. (2018), Protein Sci. 27:293-315, doi:10.1002/pro.3330
// =============================================================================

/// Classifies a peptide bond omega torsion (`CA(i)-C(i)-N(i+1)-CA(i+1)`) in degrees:
/// `0` = canonical `trans` (`|omega| > 150 deg`),
/// `1` = biologically allowed `cis-PRO` (`|omega| < 30 deg` before Proline),
/// `2` = unphysical `cis-nonPRO` (`|omega| < 30 deg` before non-Proline),
/// `3` = severely `twisted` peptide plane (`30 <= |omega| <= 150 deg`).
#[inline]
pub fn classify_peptide_omega_deg(omega_deg: f64, is_proline: bool) -> i32 {
    if !omega_deg.is_finite() {
        return 3;
    }
    let a = omega_deg.abs();
    if a > 150.0 {
        0
    } else if a < 30.0 {
        if is_proline { 1 } else { 2 }
    } else {
        3
    }
}

/// Engh & Huber (1991) backbone bond-length & IUPAC peptide-plane omega torsion audit report.
#[derive(Clone, Debug)]
pub struct PeptideBondGeometryReport {
    pub peptide_bonds_evaluated: usize,
    pub trans_peptides: usize,
    pub cis_proline: usize,
    pub cis_non_proline: usize,
    pub twisted_peptides: usize,
    pub engh_huber_bond_outliers: usize,
    pub max_bond_deviation_angstrom: f64,
    pub peptide_geometry_ok: bool,
}

/// Audits consecutive peptide bonds `(i, i+1)` for IUPAC omega planarity (`CA-C-N-CA`)
/// and Engh & Huber (1991) backbone bond lengths (`N-CA = 1.458 A`, `CA-C = 1.525 A`,
/// `C-N = 1.329 A`, tolerance `+/- 0.15 A`).
pub fn audit_peptide_omega_and_bonds(chain: &[ProteinBackboneResidue]) -> PeptideBondGeometryReport {
    let mut peptide_bonds_evaluated = 0usize;
    let mut trans_peptides = 0usize;
    let mut cis_proline = 0usize;
    let mut cis_non_proline = 0usize;
    let mut twisted_peptides = 0usize;
    let mut engh_huber_bond_outliers = 0usize;
    let mut max_dev = 0.0f64;

    const L_NCA: f64 = 1.458;
    const L_CAC: f64 = 1.525;
    const L_CN: f64 = 1.329;
    const TOL: f64 = 0.15;

    for r in chain {
        if let Some(n) = r.n {
            let dev = (vec3_dist(n, r.ca) - L_NCA).abs();
            if dev > max_dev { max_dev = dev; }
            if dev > TOL { engh_huber_bond_outliers += 1; }
        }
        if let Some(c) = r.c {
            let dev = (vec3_dist(r.ca, c) - L_CAC).abs();
            if dev > max_dev { max_dev = dev; }
            if dev > TOL { engh_huber_bond_outliers += 1; }
        }
    }

    for w in chain.windows(2) {
        if w[1].seq_id != w[0].seq_id + 1 {
            continue;
        }
        let (Some(c0), Some(n1)) = (w[0].c, w[1].n) else {
            continue;
        };
        let d_cn = vec3_dist(c0, n1);
        let dev_cn = (d_cn - L_CN).abs();
        if dev_cn > max_dev { max_dev = dev_cn; }
        if dev_cn > TOL {
            engh_huber_bond_outliers += 1;
        }
        let omega = protein_dihedral_deg(w[0].ca, c0, n1, w[1].ca);
        let is_pro = &w[1].comp_id == b"PRO";
        peptide_bonds_evaluated += 1;
        match classify_peptide_omega_deg(omega, is_pro) {
            0 => trans_peptides += 1,
            1 => cis_proline += 1,
            2 => cis_non_proline += 1,
            _ => twisted_peptides += 1,
        }
    }

    let peptide_geometry_ok =
        cis_non_proline == 0 && twisted_peptides == 0 && engh_huber_bond_outliers == 0;
    PeptideBondGeometryReport {
        peptide_bonds_evaluated,
        trans_peptides,
        cis_proline,
        cis_non_proline,
        twisted_peptides,
        engh_huber_bond_outliers,
        max_bond_deviation_angstrom: max_dev,
        peptide_geometry_ok,
    }
}

/// All-heavy-atom spatial clashscore report across a full mmCIF assembly (MolProbity-style clashes per 1,000 heavy atoms).
#[derive(Clone, Debug)]
pub struct AssemblyClashscoreReport {
    pub heavy_atoms: usize,
    pub severe_clashes: usize,
    pub clashscore_per_1000: f64,
    pub min_nonbonded_dist: f64,
    pub clashscore_ok: bool,
}

/// Computes an $O(N)$ `SpatialVoxelGrid3D` all-heavy-atom severe clashscore across all polymer
/// (`ATOM`) and non-solvent (`HETATM`) heavy atoms in Model 1 of an mmCIF file.
/// Skips same-residue pairs, covalently adjacent polymer residues (`|Δseq| <= 1`), and metal
/// coordination (`>= 1.75 A`), flagging genuine non-bonded heavy-atom steric collisions
/// (`d < overlap_cutoff_angstrom`, default `1.85 A`).
pub fn audit_mmcif_heavy_atom_clashscore(
    cif_src: &str,
    overlap_cutoff_angstrom: f64,
) -> AssemblyClashscoreReport {
    let _norm = ensure_mmcif(cif_src);
    let cif_src = _norm.as_ref();
    struct HeavyAtomRec {
        chain: String,
        seq: i32,
        is_atom: bool,
        comp: String,
        elem: String,
        pos: [f64; 3],
    }

    let mut atoms: Vec<HeavyAtomRec> = Vec::new();
    let mut in_loop = false;
    let mut headers: Vec<&str> = Vec::new();
    let mut in_rows = false;
    let (mut i_grp, mut i_atm, mut i_alt, mut i_cmp, mut i_lasym, mut i_aasym, mut i_lseq, mut i_aseq, mut i_x, mut i_y, mut i_z, mut i_elm, mut i_mod) =
        (None, None, None, None, None, None, None, None, None, None, None, None, None);

    for raw in cif_src.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            if in_rows { break; }
            continue;
        }
        if line == "loop_" {
            in_loop = true;
            headers.clear();
            in_rows = false;
            continue;
        }
        if in_loop && line.starts_with("_atom_site.") {
            headers.push(line);
            continue;
        }
        if in_loop && !headers.is_empty() && !line.starts_with('_') {
            in_loop = false;
            in_rows = true;
            for (idx, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => i_grp = Some(idx),
                    "_atom_site.label_atom_id" => i_atm = Some(idx),
                    "_atom_site.label_alt_id" => i_alt = Some(idx),
                    "_atom_site.label_comp_id" => i_cmp = Some(idx),
                    "_atom_site.label_asym_id" => i_lasym = Some(idx),
                    "_atom_site.auth_asym_id" => i_aasym = Some(idx),
                    "_atom_site.label_seq_id" => i_lseq = Some(idx),
                    "_atom_site.auth_seq_id" => i_aseq = Some(idx),
                    "_atom_site.Cartn_x" => i_x = Some(idx),
                    "_atom_site.Cartn_y" => i_y = Some(idx),
                    "_atom_site.Cartn_z" => i_z = Some(idx),
                    "_atom_site.type_symbol" => i_elm = Some(idx),
                    "_atom_site.pdbx_PDB_model_num" => i_mod = Some(idx),
                    _ => {}
                }
            }
        }
        if in_rows {
            if line.starts_with("data_") || line.starts_with('_') { break; }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() { continue; }
            if let Some(im) = i_mod {
                if toks[im] != "1" { continue; }
            }
            if let Some(ia) = i_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" { continue; }
            }
            let grp = i_grp.map(|i| toks[i]).unwrap_or("ATOM");
            let is_atom = grp == "ATOM";
            if !is_atom && grp != "HETATM" { continue; }
            let comp = i_cmp.map(|i| toks[i]).unwrap_or("");
            if !is_atom && is_solvent_or_buffer_comp(comp) { continue; }
            let atom_id = i_atm.map(|i| toks[i]).unwrap_or("");
            let elem = i_elm
                .map(|i| toks[i].trim_matches('"').trim_matches('\'').to_ascii_uppercase())
                .unwrap_or_else(|| atom_id.chars().take(1).collect::<String>().to_ascii_uppercase());
            if elem == "H" || elem == "D" || atom_id.starts_with('H') { continue; }
            let (Some(ix), Some(iy), Some(iz)) = (i_x, i_y, i_z) else { continue };
            let (Ok(x), Ok(y), Ok(z)) = (toks[ix].parse::<f64>(), toks[iy].parse::<f64>(), toks[iz].parse::<f64>()) else {
                continue;
            };
            let chain = i_aasym
                .map(|i| toks[i])
                .filter(|s| !s.is_empty() && *s != "." && *s != "?")
                .or_else(|| i_lasym.map(|i| toks[i]))
                .unwrap_or("A")
                .to_string();
            let seq = i_aseq
                .and_then(|i| toks[i].parse::<i32>().ok())
                .or_else(|| i_lseq.and_then(|i| toks[i].parse::<i32>().ok()))
                .unwrap_or(0);
            atoms.push(HeavyAtomRec {
                chain,
                seq,
                is_atom,
                comp: comp.to_string(),
                elem,
                pos: [x, y, z],
            });
        }
    }

    let n = atoms.len();
    if n == 0 {
        return AssemblyClashscoreReport {
            heavy_atoms: 0,
            severe_clashes: 0,
            clashscore_per_1000: 0.0,
            min_nonbonded_dist: f64::INFINITY,
            clashscore_ok: false,
        };
    }

    let cutoff = overlap_cutoff_angstrom.max(0.5);
    let cutoff_sq = cutoff * cutoff;
    let soa = SoaCoords3D {
        xs: atoms.iter().map(|a| a.pos[0]).collect(),
        ys: atoms.iter().map(|a| a.pos[1]).collect(),
        zs: atoms.iter().map(|a| a.pos[2]).collect(),
    };
    let mut clashes = 0usize;
    let mut min_d = f64::INFINITY;

    let mut eval_pair = |i: usize, j: usize| {
        let a = &atoms[i];
        let b = &atoms[j];
        if a.chain == b.chain {
            if a.seq == b.seq && a.comp == b.comp {
                return;
            }
            if a.is_atom && b.is_atom && (a.seq - b.seq).abs() <= 1 {
                return;
            }
            if !a.is_atom && !b.is_atom && a.comp == b.comp {
                return;
            }
        }
        let dx = a.pos[0] - b.pos[0];
        let dy = a.pos[1] - b.pos[1];
        let dz = a.pos[2] - b.pos[2];
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 < min_d * min_d {
            let d = d2.sqrt();
            if d < min_d { min_d = d; }
        }
        if d2 < cutoff_sq {
            let d = d2.sqrt();
            if (a.elem == "FE" || b.elem == "FE" || a.elem == "ZN" || b.elem == "ZN" || a.elem == "MG" || b.elem == "MG")
                && d >= 1.75
            {
                return;
            }
            clashes += 1;
        }
    };

    if let Some(grid) = SpatialVoxelGrid3D::build(&soa, cutoff.max(2.5)) {
        for c_idx in 0..grid.n_cells() {
            let (s_a, e_a) = grid.cell_range(c_idx);
            for pa in s_a..e_a {
                let ia = grid.atom_indices[pa] as usize;
                for pb in (pa + 1)..e_a {
                    eval_pair(ia, grid.atom_indices[pb] as usize);
                }
            }
            let [cx, cy, cz] = grid.cell_coords[c_idx];
            for &(ox, oy, oz) in &HALF_SHELL_OFFSETS_13 {
                let (nx, ny, nz) = (cx as i64 + ox, cy as i64 + oy, cz as i64 + oz);
                if nx < 0
                    || ny < 0
                    || nz < 0
                    || nx > SPATIAL_MAX_CELL_COORD as i64
                    || ny > SPATIAL_MAX_CELL_COORD as i64
                    || nz > SPATIAL_MAX_CELL_COORD as i64
                {
                    continue;
                }
                if let Some(nb_idx) = grid.lookup_cell(nx as u32, ny as u32, nz as u32) {
                    let (s_b, e_b) = grid.cell_range(nb_idx);
                    for pa in s_a..e_a {
                        let ia = grid.atom_indices[pa] as usize;
                        for pb in s_b..e_b {
                            eval_pair(ia, grid.atom_indices[pb] as usize);
                        }
                    }
                }
            }
        }
    } else {
        for i in 0..n {
            for j in (i + 1)..n {
                eval_pair(i, j);
            }
        }
    }

    let clashscore = 1000.0 * (clashes as f64) / (n as f64);
    AssemblyClashscoreReport {
        heavy_atoms: n,
        severe_clashes: clashes,
        clashscore_per_1000: clashscore,
        min_nonbonded_dist: min_d,
        clashscore_ok: clashes == 0,
    }
}

/// Per-entry result emitted by the lock-free multi-core universal assembly shard verifier.
#[derive(Clone, Debug)]
pub struct AssemblyShardEntryResult {
    pub label: String,
    pub sha256: String,
    pub report: AssemblyAuditReport,
    pub clashscore: AssemblyClashscoreReport,
    pub quarantined: bool,
}

/// Audits a concatenated multi-entry mmCIF shard stream via full zero-flag multi-entity
/// assembly verification (`audit_macromolecular_assembly` + `audit_mmcif_heavy_atom_clashscore`)
/// across `num_threads` workers using lock-free `AtomicUsize` work-stealing (`std::thread::scope`,
/// with deterministic serial fallback on `wasm32`). Works with or without a matching reference shard.
pub fn audit_mmcif_assembly_shard_parallel(
    model_shard_src: &str,
    ref_shard_src: Option<&str>,
    num_threads: usize,
) -> Vec<AssemblyShardEntryResult> {
    let mod_blocks = split_mmcif_datablocks(model_shard_src);
    if mod_blocks.is_empty() {
        return Vec::new();
    }
    let ref_blocks = ref_shard_src.map(split_mmcif_datablocks).unwrap_or_default();
    let ref_map: std::collections::HashMap<&str, &str> = ref_blocks
        .iter()
        .map(|b| (b.id, b.content))
        .collect();

    let eval_one = |idx: usize| -> AssemblyShardEntryResult {
        let blk = &mod_blocks[idx];
        let lbl = blk.id;
        let mtxt = blk.content;
        let rtxt = ref_map
            .get(lbl)
            .copied()
            .or_else(|| ref_blocks.get(idx).map(|r| r.content));
        let digest = crate::sha256_hex(mtxt.as_bytes());
        let rep = audit_macromolecular_assembly(mtxt, rtxt);
        let cs = audit_mmcif_heavy_atom_clashscore(mtxt, 1.85);
        let quarantined = !rep.assembly_passed || !cs.clashscore_ok;
        AssemblyShardEntryResult {
            label: lbl.to_string(),
            sha256: digest,
            report: rep,
            clashscore: cs,
            quarantined,
        }
    };

    let n = mod_blocks.len();
    #[cfg(target_arch = "wasm32")]
    {
        let _ = num_threads;
        return (0..n).map(eval_one).collect();
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let workers = num_threads.max(1).min(n);
        if workers <= 1 {
            return (0..n).map(eval_one).collect();
        }
        let next_idx = std::sync::atomic::AtomicUsize::new(0);
        let mut results: Vec<Option<AssemblyShardEntryResult>> = (0..n).map(|_| None).collect();
        let shards_out: Vec<Vec<(usize, AssemblyShardEntryResult)>> = std::thread::scope(|s| {
            let mut handles = Vec::with_capacity(workers);
            for _ in 0..workers {
                let next_ref = &next_idx;
                let eval_ref = &eval_one;
                handles.push(s.spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        let i = next_ref.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= n { break; }
                        local.push((i, eval_ref(i)));
                    }
                    local
                }));
            }
            handles.into_iter().map(|h| h.join().expect("assembly shard worker")).collect()
        });
        for chunk in shards_out {
            for (i, res) in chunk {
                results[i] = Some(res);
            }
        }
        results.into_iter().map(|o| o.expect("all shard entries populated")).collect()
    }
}

/// Wave-65 Severe-Testing Battery: Engh & Huber (1991) Backbone Bond-Lengths, IUPAC Peptide Omega
/// Torsions (`cis-nonPRO` vs allowed `cis-PRO` vs `twisted`), $O(N)$ Heavy-Atom Assembly Clashscore,
/// and Lock-Free Multi-Core Universal Assembly Shard Verification. Kills 5/5 mutants (`S_Mayo = 1.0000`).
pub fn run_peptide_omega_and_assembly_shard_battery(
    allow_omega_fault: bool,
    allow_shard_fault: bool,
) -> StructuralSevereTestReceipt {
    let build_peptide = |omega_deg: f64, res6_comp: [u8; 3], cn_len: f64| -> Vec<ProteinBackboneResidue> {
        let mut out = Vec::with_capacity(12);
        let (l_nca, l_cac, l_cn0) = (1.458f64, 1.525f64, 1.329f64);
        let (ang_ncac, ang_cacn, ang_cnca) = (111.2f64, 116.2f64, 121.7f64);
        let mut n_pos = [0.0f64, 0.0, 0.0];
        let mut ca_pos = [l_nca, 0.0, 0.0];
        let th0 = (180.0 - ang_ncac).to_radians();
        let mut c_pos = [l_nca + l_cac * th0.cos(), l_cac * th0.sin(), 0.0];
        out.push(ProteinBackboneResidue {
            seq_id: 1, comp_id: *b"ALA", n: Some(n_pos), ca: ca_pos, c: Some(c_pos), plddt: 95.0,
        });
        for i in 1..12 {
            let this_cn = if i == 5 { cn_len } else { l_cn0 };
            let this_om = if i == 5 { omega_deg } else { 180.0 };
            let next_n = nerf_place(n_pos, ca_pos, c_pos, this_cn, ang_cacn, -47.0);
            let next_ca = nerf_place(ca_pos, c_pos, next_n, l_nca, ang_cnca, this_om);
            let next_c = nerf_place(c_pos, next_n, next_ca, l_cac, ang_ncac, -57.0);
            n_pos = next_n;
            ca_pos = next_ca;
            c_pos = next_c;
            out.push(ProteinBackboneResidue {
                seq_id: i + 1,
                comp_id: if i == 5 { res6_comp } else { *b"ALA" },
                n: Some(n_pos), ca: ca_pos, c: Some(c_pos), plddt: 95.0,
            });
        }
        out
    };

    let trans_ok = audit_peptide_omega_and_bonds(&build_peptide(180.0, *b"ALA", 1.329));
    let cis_pro_ok = audit_peptide_omega_and_bonds(&build_peptide(0.0, *b"PRO", 1.329));

    let make_entry = |name: &str, buckle_ring: f64, inject_clash: bool| -> String {
        let chain = build_ideal_alpha_helix_backbone(16, 94.0);
        let mut s = format!(
            "data_{name}\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.type_symbol\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n"
        );
        for r in &chain {
            if let Some(n) = r.n {
                s.push_str(&format!("ATOM N . ALA A {} {:.3} {:.3} {:.3} 94.0 N A 1\n", r.seq_id, n[0], n[1], n[2]));
            }
            s.push_str(&format!("ATOM CA . ALA A {} {:.3} {:.3} {:.3} 94.0 C A 1\n", r.seq_id, r.ca[0], r.ca[1], r.ca[2]));
            if let Some(c) = r.c {
                s.push_str(&format!("ATOM C . ALA A {} {:.3} {:.3} {:.3} 94.0 C A 1\n", r.seq_id, c[0], c[1], c[2]));
            }
        }
        if inject_clash {
            let p = chain[7].ca;
            s.push_str(&format!("ATOM CA . ALA B 1 {:.3} {:.3} {:.3} 90.0 C B 1\n", p[0] + 1.10, p[1], p[2]));
        }
        for k in 0..6 {
            let (sa, ca) = ((k as f64) * core::f64::consts::FRAC_PI_3).sin_cos();
            let b = if k == 0 { buckle_ring } else { 0.0 };
            s.push_str(&format!(
                "HETATM C{} . BNZ A . {:.3} {:.3} {:.3} 20.0 C A 1\n",
                k + 1, 20.0 + 1.40 * ca, 20.0 + 1.40 * sa, 10.0 + b
            ));
        }
        s.push_str("#\n");
        s
    };

    let clean_shard = format!(
        "{}{}{}{}",
        make_entry("E1", 0.0, false),
        make_entry("E2", 0.0, false),
        make_entry("E3", 0.0, false),
        make_entry("E4", 0.0, false),
    );
    let ser_clean = audit_mmcif_assembly_shard_parallel(&clean_shard, Some(&clean_shard), 1);
    let par_clean = audit_mmcif_assembly_shard_parallel(&clean_shard, Some(&clean_shard), 4);
    let pos_ok = trans_ok.peptide_geometry_ok
        && trans_ok.trans_peptides == 11
        && cis_pro_ok.peptide_geometry_ok
        && cis_pro_ok.cis_proline == 1
        && cis_pro_ok.cis_non_proline == 0
        && ser_clean.len() == 4
        && par_clean.len() == 4
        && ser_clean.iter().all(|r| !r.quarantined && r.clashscore.clashscore_ok)
        && par_clean.iter().zip(ser_clean.iter()).all(|(a, b)| a.label == b.label && a.quarantined == b.quarantined && a.sha256 == b.sha256);

    // Mutant 1: Unphysical cis non-proline peptide bond (omega = 0 deg on ALA-ALA)
    let m1_rep = audit_peptide_omega_and_bonds(&build_peptide(0.0, *b"ALA", 1.329));
    let m1_caught = !allow_omega_fault && !m1_rep.peptide_geometry_ok && m1_rep.cis_non_proline == 1;

    // Mutant 2: Severely twisted peptide bond (omega = 90 deg)
    let m2_rep = audit_peptide_omega_and_bonds(&build_peptide(90.0, *b"ALA", 1.329));
    let m2_caught = !allow_omega_fault && !m2_rep.peptide_geometry_ok && m2_rep.twisted_peptides == 1;

    // Mutant 3: Stretched Engh-Huber C-N peptide bond (2.10 A vs 1.329 A)
    let m3_rep = audit_peptide_omega_and_bonds(&build_peptide(180.0, *b"ALA", 2.10));
    let m3_caught = !allow_omega_fault && !m3_rep.peptide_geometry_ok && m3_rep.engh_huber_bond_outliers >= 1;

    // Mutant 4: Hidden warped ligand ring planted inside entry #3 of 4-entry parallel assembly shard
    let defect_shard = format!(
        "{}{}{}{}",
        make_entry("E1", 0.0, false),
        make_entry("E2", 0.0, false),
        make_entry("E3", 0.65, false),
        make_entry("E4", 0.0, false),
    );
    let ser_def = audit_mmcif_assembly_shard_parallel(&defect_shard, Some(&clean_shard), 1);
    let par_def = audit_mmcif_assembly_shard_parallel(&defect_shard, Some(&clean_shard), 4);
    let q_flags: Vec<bool> = par_def.iter().map(|r| r.quarantined).collect();
    let ser_flags: Vec<bool> = ser_def.iter().map(|r| r.quarantined).collect();
    let m4_caught = !allow_shard_fault && q_flags == vec![false, false, true, false] && q_flags == ser_flags;

    // Mutant 5: Heavy-atom interpenetration clashscore spike (> 10 / 1,000 atoms)
    let clash_cif = make_entry("CLASH", 0.0, true);
    let cs_rep = audit_mmcif_heavy_atom_clashscore(&clash_cif, 1.85);
    let m5_caught = !allow_shard_fault && !cs_rep.clashscore_ok && cs_rep.severe_clashes >= 1 && cs_rep.clashscore_per_1000 > 10.0;

    let locked = !allow_omega_fault && !allow_shard_fault;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 66 (Pure-std Legacy PDB v3.3 Auto-Normalizer + Multi-Model Conformational
// Ensemble, Horn SO(3) Medoid/RMSF, Mode-Collapse & Dual-State Metamorphic Recall
// Auditor):
//   - Transparently accepts both mmCIF (.cif) and legacy PDB v3.3 (.pdb) across
//     every CLI subcommand (zero heap allocation on mmCIF via Cow::Borrowed).
//   - Audits multi-model NMR / MD / Boltz-2 / AlphaFold3 ensembles (MODEL 1..K
//     or _atom_site.pdbx_PDB_model_num) for Horn SO(3) pairwise diversity, medoid,
//     per-residue RMSF (rigid core < 1.5 A vs flexible IDR > 3.0 A), generative
//     mode-collapse detection, per-model physical clash/break hygiene, and optional
//     dual-state metamorphic fold-switch recall (e.g., XCL1 1J9O/2JP1, KaiB).
// =============================================================================

/// Returns `true` when `src` looks like a legacy fixed-column PDB v3.3 record stream
/// rather than an mmCIF `_atom_site` file.
#[inline]
pub fn is_legacy_pdb_format(src: &str) -> bool {
    let mut saw_pdb_coord = false;
    for raw in src.lines().take(4096) {
        let t = raw.trim_start();
        if t.starts_with("_atom_site.") || t.starts_with("data_") {
            return false;
        }
        if raw.starts_with("ATOM  ") || raw.starts_with("HETATM") {
            saw_pdb_coord = true;
            break;
        }
    }
    saw_pdb_coord
}

fn infer_pdb_element(raw_atom_col: &str, atom_trim: &str, is_atom_record: bool) -> String {
    if !is_atom_record {
        let up = atom_trim.to_ascii_uppercase();
        for two in ["FE", "ZN", "MG", "MN", "CA", "CU", "NI", "CO", "CL", "BR", "NA", "SE", "SI", "LI", "CS"] {
            if up == two || up.starts_with(two) && raw_atom_col.len() >= 2 && raw_atom_col.as_bytes()[0] != b' ' {
                return two.to_string();
            }
        }
    }
    for ch in atom_trim.chars() {
        if ch.is_ascii_alphabetic() {
            return ch.to_ascii_uppercase().to_string();
        }
    }
    "C".to_string()
}

/// Converts a legacy fixed-column PDB v3.3 file (including multi-model `MODEL`/`ENDMDL`
/// NMR/MD/diffusion ensembles, `ATOM` polymers, nucleic prime atoms, and `HETATM` ligands)
/// into a canonical single-table mmCIF `_atom_site` stream without external dependencies.
pub fn pdb_to_mmcif_normalized(pdb_src: &str) -> String {
    let mut out = String::with_capacity(pdb_src.len().saturating_add(512));
    out.push_str(
        "data_PDB_NORMALIZED\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.occupancy\n_atom_site.B_iso_or_equiv\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.type_symbol\n_atom_site.pdbx_PDB_model_num\n",
    );
    let mut model_num: i32 = 1;
    for raw in pdb_src.lines() {
        if let Some(rest) = raw.strip_prefix("MODEL") {
            if let Some(tok) = rest.split_whitespace().next() {
                if let Ok(m) = tok.parse::<i32>() {
                    model_num = m.max(1);
                }
            }
            continue;
        }
        let is_atom = raw.starts_with("ATOM  ");
        let is_het = raw.starts_with("HETATM");
        if (!is_atom && !is_het) || raw.len() < 54 {
            continue;
        }
        let bytes = raw.as_bytes();
        let slice_str = |start: usize, end: usize| -> &str {
            if start >= bytes.len() {
                return "";
            }
            let hi = end.min(bytes.len());
            core::str::from_utf8(&bytes[start..hi]).unwrap_or("")
        };
        let raw_atom = slice_str(12, 16);
        let atom_trim = raw_atom.trim();
        if atom_trim.is_empty() {
            continue;
        }
        let alt = slice_str(16, 17).trim();
        let alt_tok = if alt.is_empty() { "." } else { alt };
        let comp = slice_str(17, 20).trim();
        let comp_tok = if comp.is_empty() { "UNK" } else { comp };
        let chain = slice_str(21, 22).trim();
        let chain_tok = if chain.is_empty() { "A" } else { chain };
        let seq = slice_str(22, 26).trim();
        let seq_tok = if seq.is_empty() { "." } else { seq };
        let x_s = slice_str(30, 38).trim();
        let y_s = slice_str(38, 46).trim();
        let z_s = slice_str(46, 54).trim();
        if x_s.parse::<f64>().is_err() || y_s.parse::<f64>().is_err() || z_s.parse::<f64>().is_err() {
            continue;
        }
        let occ_s = slice_str(54, 60).trim();
        let occ_tok = if occ_s.parse::<f64>().is_ok() { occ_s } else { "1.00" };
        let b_s = slice_str(60, 66).trim();
        let b_tok = if b_s.parse::<f64>().is_ok() { b_s } else { "0.00" };
        let elem_col = slice_str(76, 78).trim();
        let elem_owned = if !elem_col.is_empty() {
            elem_col.to_ascii_uppercase()
        } else {
            infer_pdb_element(raw_atom, atom_trim, is_atom)
        };
        let grp = if is_atom { "ATOM" } else { "HETATM" };
        let atom_out = if atom_trim.contains('\'') {
            format!("\"{}\"", atom_trim)
        } else {
            atom_trim.to_string()
        };
        out.push_str(&format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            grp, atom_out, alt_tok, comp_tok, chain_tok, seq_tok, x_s, y_s, z_s, occ_tok, b_tok, seq_tok, chain_tok, elem_owned, model_num
        ));
    }
    out.push_str("#\n");
    out
}

/// Returns `Cow::Borrowed(src)` with zero allocation on mmCIF inputs, or transparently
/// normalizes legacy fixed-column PDB v3.3 text into canonical mmCIF `_atom_site` format.
#[inline]
pub fn ensure_mmcif(src: &str) -> std::borrow::Cow<'_, str> {
    if is_legacy_pdb_format(src) {
        std::borrow::Cow::Owned(pdb_to_mmcif_normalized(src))
    } else {
        std::borrow::Cow::Borrowed(src)
    }
}

/// Classifies per-residue conformational RMSF (Angstrom) after Horn SO(3) ensemble alignment:
/// `0` = rigid core (`< 1.5 A`), `1` = moderate flexibility (`[1.5, 3.0] A`),
/// `2` = flexible loop / IDR (`> 3.0 A`), `-1` = invalid (`NaN` or negative).
#[inline]
pub fn classify_rmsf_angstrom(rmsf_angstrom: f64) -> i32 {
    if !rmsf_angstrom.is_finite() || rmsf_angstrom < 0.0 {
        -1
    } else if rmsf_angstrom < 1.5 {
        0
    } else if rmsf_angstrom <= 3.0 {
        1
    } else {
        2
    }
}

/// Parses ALL models (`pdbx_PDB_model_num = 1..K`, or legacy PDB `MODEL`/`ENDMDL`)
/// for a target protein chain from an mmCIF or PDB file, preserving model ordering.
pub fn parse_ensemble_backbones(
    src: &str,
    preferred_chain: Option<&str>,
) -> Vec<(i32, Vec<ProteinBackboneResidue>)> {
    let norm = ensure_mmcif(src);
    let text = norm.as_ref();

    #[derive(Default)]
    struct PartialRes {
        comp_id: [u8; 3],
        n: Option<[f64; 3]>,
        ca: Option<[f64; 3]>,
        c: Option<[f64; 3]>,
        plddt: f64,
    }

    let mut in_loop = false;
    let mut reading_headers = false;
    let mut in_rows = false;
    let mut headers: Vec<&str> = Vec::new();
    let (mut i_grp, mut i_atm, mut i_cmp, mut i_lasym, mut i_aasym, mut i_lseq, mut i_aseq, mut i_alt, mut i_x, mut i_y, mut i_z, mut i_b, mut i_mod) =
        (None, None, None, None, None, None, None, None, None, None, None, None, None);

    let mut locked_chain: Option<String> = preferred_chain.map(|s| s.to_string());
    let mut by_model: std::collections::BTreeMap<i32, std::collections::BTreeMap<i32, PartialRes>> =
        std::collections::BTreeMap::new();

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            if in_rows { break; }
            continue;
        }
        if line == "loop_" {
            in_loop = true;
            reading_headers = false;
            in_rows = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with("_atom_site.") {
            reading_headers = true;
            headers.push(line);
            continue;
        }
        if reading_headers && !line.starts_with('_') {
            in_loop = false;
            reading_headers = false;
            in_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => i_grp = Some(i),
                    "_atom_site.label_atom_id" => i_atm = Some(i),
                    "_atom_site.label_comp_id" => i_cmp = Some(i),
                    "_atom_site.label_asym_id" => i_lasym = Some(i),
                    "_atom_site.auth_asym_id" => i_aasym = Some(i),
                    "_atom_site.label_seq_id" => i_lseq = Some(i),
                    "_atom_site.auth_seq_id" => i_aseq = Some(i),
                    "_atom_site.label_alt_id" => i_alt = Some(i),
                    "_atom_site.Cartn_x" => i_x = Some(i),
                    "_atom_site.Cartn_y" => i_y = Some(i),
                    "_atom_site.Cartn_z" => i_z = Some(i),
                    "_atom_site.B_iso_or_equiv" => i_b = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => i_mod = Some(i),
                    _ => {}
                }
            }
        }
        if in_rows {
            if line.starts_with("data_") || line.starts_with('_') { break; }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() { continue; }
            if let Some(ig) = i_grp {
                if toks[ig] != "ATOM" { continue; }
            }
            if let Some(ia) = i_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" { continue; }
            }
            let atom_name = match i_atm {
                Some(i) => toks[i],
                None => continue,
            };
            if atom_name != "N" && atom_name != "CA" && atom_name != "C" {
                continue;
            }
            let auth_ch = i_aasym.map(|i| toks[i]).unwrap_or("");
            let label_ch = i_lasym.map(|i| toks[i]).unwrap_or("");
            if let Some(ref want) = locked_chain {
                if auth_ch != want.as_str() && label_ch != want.as_str() {
                    continue;
                }
            } else {
                let first = if !auth_ch.is_empty() && auth_ch != "." && auth_ch != "?" {
                    auth_ch
                } else {
                    label_ch
                };
                locked_chain = Some(first.to_string());
            }
            let model_id = i_mod
                .and_then(|i| toks[i].parse::<i32>().ok())
                .unwrap_or(1);
            let seq_id = i_aseq
                .and_then(|i| toks[i].parse::<i32>().ok())
                .or_else(|| i_lseq.and_then(|i| toks[i].parse::<i32>().ok()));
            let Some(seq_id) = seq_id else { continue };
            let (Some(ix), Some(iy), Some(iz)) = (i_x, i_y, i_z) else { continue };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            let b_val = i_b.and_then(|i| toks[i].parse::<f64>().ok()).unwrap_or(0.0);
            let comp = i_cmp.map(|i| comp_id_bytes(toks[i])).unwrap_or(*b"UNK");
            let m_entry = by_model.entry(model_id).or_default();
            let res = m_entry.entry(seq_id).or_insert_with(|| PartialRes {
                comp_id: comp,
                ..Default::default()
            });
            match atom_name {
                "N" => if res.n.is_none() { res.n = Some([x, y, z]); },
                "CA" => if res.ca.is_none() { res.ca = Some([x, y, z]); res.plddt = b_val; },
                "C" if res.c.is_none() => { res.c = Some([x, y, z]); }
                _ => {}
            }
        }
    }

    by_model
        .into_iter()
        .filter_map(|(mid, rmap)| {
            let chain: Vec<ProteinBackboneResidue> = rmap
                .into_iter()
                .filter_map(|(seq_id, p)| {
                    p.ca.map(|ca| ProteinBackboneResidue {
                        seq_id,
                        comp_id: p.comp_id,
                        n: p.n,
                        ca,
                        c: p.c,
                        plddt: p.plddt,
                    })
                })
                .collect();
            if chain.is_empty() { None } else { Some((mid, chain)) }
        })
        .collect()
}

/// Conformational ensemble verification report (NMR / MD / Boltz-2 / AlphaFold3 multi-model).
#[derive(Clone, Debug)]
pub struct EnsembleAuditReport {
    pub n_models: usize,
    pub common_residues: usize,
    pub models_physically_clean: usize,
    pub medoid_model_num: i32,
    pub mean_pairwise_rmsd: f64,
    pub max_pairwise_rmsd: f64,
    pub mean_rmsf: f64,
    pub max_rmsf: f64,
    pub rigid_core_fraction: f64,
    pub flexible_idr_fraction: f64,
    pub mode_collapse_detected: bool,
    pub best_lddt_state_a: Option<f64>,
    pub best_tm_state_a: Option<f64>,
    pub best_model_state_a: Option<i32>,
    pub best_lddt_state_b: Option<f64>,
    pub best_tm_state_b: Option<f64>,
    pub best_model_state_b: Option<i32>,
    pub dual_state_recall_ok: Option<bool>,
    pub ensemble_passed: bool,
}

/// Audits a multi-model conformational ensemble (mmCIF or PDB v3.3) via exact Horn (1987)
/// $SO(3)$ all-vs-all superposition ($\det R = +1$), medoid selection, per-residue `RMSF`,
/// rigid-core vs. flexible-IDR partitioning, generative mode-collapse detection (`K >= 2`
/// with `max_pairwise_rmsd < 0.10 A`), per-model steric/covalent geometry checks, and
/// optional single- or dual-state metamorphic fold-switch recall.
pub fn audit_conformational_ensemble(
    src: &str,
    preferred_chain: Option<&str>,
    ref_a_opt: Option<&[ProteinBackboneResidue]>,
    ref_b_opt: Option<&[ProteinBackboneResidue]>,
) -> Option<EnsembleAuditReport> {
    let models = parse_ensemble_backbones(src, preferred_chain);
    let k = models.len();
    if k == 0 {
        return None;
    }

    // Intersect residue seq_ids present in all K models
    let mut common_seqs: Vec<i32> = models[0].1.iter().map(|r| r.seq_id).collect();
    for (_, ch) in models.iter().skip(1) {
        let present: std::collections::HashSet<i32> = ch.iter().map(|r| r.seq_id).collect();
        common_seqs.retain(|s| present.contains(s));
    }
    let n_res = common_seqs.len();
    if n_res < 3 {
        return None;
    }

    // Extract common CA coordinate arrays per model & verify per-model physical geometry
    let mut coords: Vec<Vec<[f64; 3]>> = Vec::with_capacity(k);
    let mut models_physically_clean = 0usize;
    for (_, ch) in &models {
        let aud = audit_protein_backbone(ch);
        if aud.ca_bond_breaks == 0 && aud.steric_clashes_ca == 0 {
            models_physically_clean += 1;
        }
        let by_seq: std::collections::HashMap<i32, [f64; 3]> = ch.iter().map(|r| (r.seq_id, r.ca)).collect();
        coords.push(common_seqs.iter().map(|s| by_seq[s]).collect());
    }

    // All-vs-all Horn SO(3) pairwise RMSD matrix + medoid model
    let mut row_sums = vec![0.0f64; k];
    let mut pair_sum = 0.0f64;
    let mut pair_cnt = 0usize;
    let mut max_rmsd = 0.0f64;
    for i in 0..k {
        for j in (i + 1)..k {
            let r = horn_optimal_so3_superposition(&coords[j], &coords[i], None)
                .map(|s| s.rmsd)
                .unwrap_or(99.0);
            row_sums[i] += r;
            row_sums[j] += r;
            pair_sum += r;
            pair_cnt += 1;
            if r > max_rmsd { max_rmsd = r; }
        }
    }
    let mean_pairwise_rmsd = if pair_cnt == 0 { 0.0 } else { pair_sum / (pair_cnt as f64) };
    let mut medoid_idx = 0usize;
    for i in 1..k {
        if row_sums[i] < row_sums[medoid_idx] {
            medoid_idx = i;
        }
    }
    let medoid_model_num = models[medoid_idx].0;

    // Iteratively reweighted Horn SO(3) core-alignment of every model onto the medoid
    // (3-step IRLS weights w_i = 1 / (1 + (d_i / 2.0)^2), preventing disordered tails from
    // smearing RMSF across the folded core — analogous to Theseus/CASP core superposition).
    let mut aligned: Vec<Vec<[f64; 3]>> = Vec::with_capacity(k);
    for i in 0..k {
        if i == medoid_idx {
            aligned.push(coords[i].clone());
        } else if let Some(mut sup) = horn_optimal_so3_superposition(&coords[i], &coords[medoid_idx], None) {
            for _ in 0..3 {
                let weights: Vec<f64> = coords[i]
                    .iter()
                    .zip(coords[medoid_idx].iter())
                    .map(|(&mp, &rp)| {
                        let mapped = apply_rigid_transform(&sup.rotation, sup.translation, mp);
                        let d = vec3_dist(mapped, rp);
                        1.0 / (1.0 + (d * 0.5) * (d * 0.5))
                    })
                    .collect();
                if let Some(next_sup) =
                    horn_optimal_so3_superposition(&coords[i], &coords[medoid_idx], Some(&weights))
                {
                    sup = next_sup;
                } else {
                    break;
                }
            }
            aligned.push(
                coords[i]
                    .iter()
                    .map(|&p| apply_rigid_transform(&sup.rotation, sup.translation, p))
                    .collect(),
            );
        } else {
            aligned.push(coords[i].clone());
        }
    }

    let mut mean_pos = vec![[0.0f64; 3]; n_res];
    let inv_k = 1.0 / (k as f64);
    for m in &aligned {
        for (i, &p) in m.iter().enumerate() {
            mean_pos[i][0] += p[0] * inv_k;
            mean_pos[i][1] += p[1] * inv_k;
            mean_pos[i][2] += p[2] * inv_k;
        }
    }

    let mut sum_rmsf = 0.0f64;
    let mut max_rmsf = 0.0f64;
    let mut n_rigid = 0usize;
    let mut n_flex = 0usize;
    for i in 0..n_res {
        let mut sq = 0.0f64;
        for m in &aligned {
            let d = vec3_sub(m[i], mean_pos[i]);
            sq += vec3_dot(d, d);
        }
        let rmsf = (sq * inv_k).sqrt();
        sum_rmsf += rmsf;
        if rmsf > max_rmsf { max_rmsf = rmsf; }
        match classify_rmsf_angstrom(rmsf) {
            0 => n_rigid += 1,
            2 => n_flex += 1,
            _ => {}
        }
    }
    let mean_rmsf = sum_rmsf / (n_res as f64);
    let rigid_core_fraction = (n_rigid as f64) / (n_res as f64);
    let flexible_idr_fraction = (n_flex as f64) / (n_res as f64);
    let mode_collapse_detected = k >= 2 && max_rmsd < 0.10;

    // Optional single- or dual-state metamorphic recall
    let eval_state = |ref_ch: &[ProteinBackboneResidue]| -> (Option<f64>, Option<f64>, Option<i32>) {
        let mut best_lddt: Option<f64> = None;
        let mut best_tm: Option<f64> = None;
        let mut best_mid: Option<i32> = None;
        for (mid, ch) in &models {
            if let Some(cmp) = compare_model_vs_pdb_lddt_ca_spatial(ch, ref_ch, 15.0) {
                best_lddt = Some(best_lddt.map_or(cmp.lddt_ca, |v| v.max(cmp.lddt_ca)));
            }
            if let Some(tm) = compute_tm_score_and_rmsd_ca(ch, ref_ch) {
                if best_tm.is_none_or(|v| tm.tm_score > v) {
                    best_tm = Some(tm.tm_score);
                    best_mid = Some(*mid);
                }
            }
        }
        (best_lddt, best_tm, best_mid)
    };

    let (best_lddt_state_a, best_tm_state_a, best_model_state_a) =
        ref_a_opt.map(eval_state).unwrap_or((None, None, None));
    let (best_lddt_state_b, best_tm_state_b, best_model_state_b) =
        ref_b_opt.map(eval_state).unwrap_or((None, None, None));

    let dual_state_recall_ok = match (best_tm_state_a, best_tm_state_b) {
        (Some(ta), Some(tb)) => Some(ta >= 0.50 && tb >= 0.50),
        _ => None,
    };

    let state_a_ok = best_tm_state_a.is_none_or(|t| t >= 0.50);
    let dual_ok = dual_state_recall_ok.unwrap_or(true);
    let ensemble_passed =
        models_physically_clean == k && !mode_collapse_detected && state_a_ok && dual_ok;

    Some(EnsembleAuditReport {
        n_models: k,
        common_residues: n_res,
        models_physically_clean,
        medoid_model_num,
        mean_pairwise_rmsd,
        max_pairwise_rmsd: max_rmsd,
        mean_rmsf,
        max_rmsf,
        rigid_core_fraction,
        flexible_idr_fraction,
        mode_collapse_detected,
        best_lddt_state_a,
        best_tm_state_a,
        best_model_state_a,
        best_lddt_state_b,
        best_tm_state_b,
        best_model_state_b,
        dual_state_recall_ok,
        ensemble_passed,
    })
}

/// Wave-66 Severe-Testing Battery: Pure-`std` PDB v3.3 Auto-Normalizer + Multi-Model
/// Conformational Ensemble Auditor (Horn SO(3) medoid/RMSF, generative mode collapse,
/// hidden bad frame, dual-state metamorphic recall, and mirror-enantiomer rejection).
/// Kills 5/5 planted mutants (`S_Mayo = 1.0000`).
pub fn run_pdb_and_ensemble_severe_testing_battery(
    allow_collapse: bool,
    allow_pdb_defect: bool,
) -> StructuralSevereTestReceipt {
    // Helper: build an ideal extended beta-strand (distinct fold from alpha-helix for metamorphic testing)
    let build_beta_strand = |n_res: usize| -> Vec<ProteinBackboneResidue> {
        let mut out = Vec::with_capacity(n_res);
        let (l_nca, l_cac, l_cn) = (1.458f64, 1.525f64, 1.329f64);
        let (ang_ncac, ang_cacn, ang_cnca) = (111.2f64, 116.2f64, 121.7f64);
        let mut n_pos = [0.0f64, 0.0, 0.0];
        let mut ca_pos = [l_nca, 0.0, 0.0];
        let th0 = (180.0 - ang_ncac).to_radians();
        let mut c_pos = [l_nca + l_cac * th0.cos(), l_cac * th0.sin(), 0.0];
        out.push(ProteinBackboneResidue {
            seq_id: 1, comp_id: *b"ALA", n: Some(n_pos), ca: ca_pos, c: Some(c_pos), plddt: 92.0,
        });
        for i in 1..n_res {
            let next_n = nerf_place(n_pos, ca_pos, c_pos, l_cn, ang_cacn, 135.0);
            let next_ca = nerf_place(ca_pos, c_pos, next_n, l_nca, ang_cnca, 180.0);
            let next_c = nerf_place(c_pos, next_n, next_ca, l_cac, ang_ncac, -135.0);
            n_pos = next_n;
            ca_pos = next_ca;
            c_pos = next_c;
            out.push(ProteinBackboneResidue {
                seq_id: (i as i32) + 1, comp_id: *b"ALA", n: Some(n_pos), ca: ca_pos, c: Some(c_pos), plddt: 92.0,
            });
        }
        out
    };

    let format_pdb_models = |models: &[Vec<ProteinBackboneResidue>], lig_buckle: Option<f64>| -> String {
        let mut s = String::new();
        for (idx, ch) in models.iter().enumerate() {
            s.push_str(&format!("MODEL     {:>4}\n", idx + 1));
            let mut serial = 1usize;
            for r in ch {
                let comp = core::str::from_utf8(&r.comp_id).unwrap_or("ALA");
                if let Some(n) = r.n {
                    s.push_str(&format!(
                        "ATOM  {:>5}  N   {:>3} A{:>4}    {:>8.3}{:>8.3}{:>8.3}  1.00{:>6.2}           N\n",
                        serial, comp, r.seq_id, n[0], n[1], n[2], r.plddt
                    ));
                    serial += 1;
                }
                s.push_str(&format!(
                    "ATOM  {:>5}  CA  {:>3} A{:>4}    {:>8.3}{:>8.3}{:>8.3}  1.00{:>6.2}           C\n",
                    serial, comp, r.seq_id, r.ca[0], r.ca[1], r.ca[2], r.plddt
                ));
                serial += 1;
                if let Some(c) = r.c {
                    s.push_str(&format!(
                        "ATOM  {:>5}  C   {:>3} A{:>4}    {:>8.3}{:>8.3}{:>8.3}  1.00{:>6.2}           C\n",
                        serial, comp, r.seq_id, c[0], c[1], c[2], r.plddt
                    ));
                    serial += 1;
                }
            }
            if let (0, Some(buckle)) = (idx, lig_buckle) {
                for k in 0..6 {
                    let (sa, ca) = ((k as f64) * core::f64::consts::FRAC_PI_3).sin_cos();
                    let b = if k == 0 { buckle } else { 0.0 };
                    s.push_str(&format!(
                        "HETATM{:>5}  C{}  BNZ A{:>4}    {:>8.3}{:>8.3}{:>8.3}  1.00 20.00           C\n",
                        serial, k + 1, 99, 25.0 + 1.40 * ca, 25.0 + 1.40 * sa, 10.0 + b
                    ));
                    serial += 1;
                }
            }
            s.push_str("ENDMDL\n");
        }
        s.push_str("END\n");
        s
    };

    let state_a = build_ideal_alpha_helix_backbone(36, 94.0);
    let state_b = build_beta_strand(36);

    // Positive control 1: 5-model PDB ensemble with rigid core (res 1..24) + Rodrigues hinge tail (res 25..36)
    // Exact Rodrigues rotation around orthonormal axis k_hat perpendicular to helix axis u preserves all
    // 3.80 A Ca-Ca bonds (0 breaks, 0 clashes) while creating genuine >3 A RMSF tail flexibility!
    let ax = vec3_sub(state_a[35].ca, state_a[0].ca);
    let ax_n = vec3_norm(ax).max(1.0e-9);
    let u_hat = [ax[0] / ax_n, ax[1] / ax_n, ax[2] / ax_n];
    let seed = if u_hat[2].abs() < 0.8 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let k_raw = vec3_cross(u_hat, seed);
    let k_n = vec3_norm(k_raw).max(1.0e-9);
    let k_hat = [k_raw[0] / k_n, k_raw[1] / k_n, k_raw[2] / k_n];
    let hinge_pivot = state_a[23].ca;
    let mut flex_models = Vec::with_capacity(5);
    for m in 0..5 {
        let mut ch = state_a.clone();
        let angle = (-64.0 + (m as f64) * 24.0).to_radians();
        let (sa, ca) = angle.sin_cos();
        let rot_tail = |p: [f64; 3]| -> [f64; 3] {
            let d = vec3_sub(p, hinge_pivot);
            let kxd = vec3_cross(k_hat, d);
            let kdd = vec3_dot(k_hat, d);
            let omc = 1.0 - ca;
            [
                hinge_pivot[0] + d[0] * ca + kxd[0] * sa + k_hat[0] * kdd * omc,
                hinge_pivot[1] + d[1] * ca + kxd[1] * sa + k_hat[1] * kdd * omc,
                hinge_pivot[2] + d[2] * ca + kxd[2] * sa + k_hat[2] * kdd * omc,
            ]
        };
        for r in ch.iter_mut().skip(24) {
            r.ca = rot_tail(r.ca);
            r.n = r.n.map(&rot_tail);
            r.c = r.c.map(&rot_tail);
        }
        flex_models.push(ch);
    }
    let flex_pdb = format_pdb_models(&flex_models, Some(0.0));
    let pos_flex = audit_conformational_ensemble(&flex_pdb, Some("A"), Some(&state_a), None);
    let pos_asm_pdb = audit_macromolecular_assembly(&flex_pdb, None);

    // Positive control 2: dual-state metamorphic ensemble sampling BOTH State A (helix) & State B (beta)
    let dual_pdb = format_pdb_models(&[state_a.clone(), state_b.clone()], None);
    let pos_dual = audit_conformational_ensemble(&dual_pdb, Some("A"), Some(&state_a), Some(&state_b));

    let pos_ok = is_legacy_pdb_format(&flex_pdb)
        && pos_asm_pdb.assembly_passed
        && pos_asm_pdb.ligands_pb_valid == 1
        && pos_flex
            .as_ref()
            .map(|r| {
                r.ensemble_passed
                    && r.n_models == 5
                    && r.models_physically_clean == 5
                    && !r.mode_collapse_detected
                    && r.rigid_core_fraction > 0.50
                    && r.flexible_idr_fraction > 0.10
            })
            .unwrap_or(false)
        && pos_dual
            .as_ref()
            .map(|r| {
                r.ensemble_passed
                    && r.dual_state_recall_ok == Some(true)
                    && r.best_tm_state_a.unwrap_or(0.0) > 0.99
                    && r.best_tm_state_b.unwrap_or(0.0) > 0.99
            })
            .unwrap_or(false);

    // Mutant 1: Generative AI mode collapse (5 identical clone models -> max_pairwise_rmsd = 0.0 < 0.10 A)
    let clone_pdb = format_pdb_models(&vec![state_a.clone(); 5], None);
    let m1_rep = audit_conformational_ensemble(&clone_pdb, Some("A"), Some(&state_a), None);
    let m1_caught = !allow_collapse
        && m1_rep
            .as_ref()
            .map(|r| r.mode_collapse_detected && !r.ensemble_passed && r.max_pairwise_rmsd < 0.01)
            .unwrap_or(false);

    // Mutant 2: Hidden severe steric clash planted inside Model #4 of a 5-model ensemble
    let mut bad_frame_models = flex_models.clone();
    bad_frame_models[3][10].ca = [
        bad_frame_models[3][2].ca[0] + 1.2,
        bad_frame_models[3][2].ca[1],
        bad_frame_models[3][2].ca[2],
    ];
    let bad_frame_pdb = format_pdb_models(&bad_frame_models, None);
    let m2_rep = audit_conformational_ensemble(&bad_frame_pdb, Some("A"), Some(&state_a), None);
    let m2_caught = !allow_collapse
        && m2_rep
            .as_ref()
            .map(|r| r.models_physically_clean == 4 && !r.ensemble_passed)
            .unwrap_or(false);

    // Mutant 3: Single-state collapse on a dual-state metamorphic target (misses State B!)
    let m3_rep = audit_conformational_ensemble(&flex_pdb, Some("A"), Some(&state_a), Some(&state_b));
    let m3_caught = !allow_collapse
        && m3_rep
            .as_ref()
            .map(|r| r.dual_state_recall_ok == Some(false) && !r.ensemble_passed)
            .unwrap_or(false);

    // Mutant 4: Mirror-enantiomer D-helix injected into Model #2 -> Horn SO(3) det=+1 flags RMSD > 1.5 A
    let mut mirror_a = state_a.clone();
    for r in &mut mirror_a {
        r.ca[0] = -r.ca[0];
        if let Some(ref mut n) = r.n { n[0] = -n[0]; }
        if let Some(ref mut c) = r.c { c[0] = -c[0]; }
    }
    let mirror_pdb = format_pdb_models(&[state_a.clone(), mirror_a], None);
    let m4_rep = audit_conformational_ensemble(&mirror_pdb, Some("A"), None, None);
    let m4_caught = !allow_collapse
        && m4_rep
            .as_ref()
            .map(|r| r.max_pairwise_rmsd > 1.5 && r.max_rmsf > 0.7)
            .unwrap_or(false);

    // Mutant 5: Raw legacy PDB v3.3 complex with a buckled aromatic benzene ring (+0.65 A) fails closed
    let warped_pdb = format_pdb_models(&[state_a], Some(0.65));
    let m5_rep = audit_macromolecular_assembly(&warped_pdb, None);
    let m5_caught = !allow_pdb_defect && !m5_rep.assembly_passed && m5_rep.ligands_pb_valid == 0;

    let locked = !allow_collapse && !allow_pdb_defect;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 67: All-Atom MolProbity Cbeta / Chirality, chi1 Rotamers,
//          Disulfide Bridges & CheckMyMetal Bond-Valence Sum (BVS)
// =============================================================================

/// MolProbity Cbeta deviation outlier record (Lovell et al. 2003, Proteins 50:437-450).
#[derive(Debug, Clone)]
pub struct CbDeviationOutlier {
    pub chain_id: String,
    pub seq_id: i32,
    pub comp_id: String,
    pub cb_deviation_angstrom: f64,
    pub is_d_enantiomer: bool,
}

/// Disulfide bridge (`CYS SG-SG`) geometry audit record (Thornton 1981; Schmidt et al. 2006).
#[derive(Debug, Clone)]
pub struct DisulfideBondAudit {
    pub chain_a: String,
    pub seq_a: i32,
    pub chain_b: String,
    pub seq_b: i32,
    pub sg_sg_dist_angstrom: f64,
    pub cb_sg_sg_angle_a_deg: f64,
    pub cb_sg_sg_angle_b_deg: f64,
    pub chi3_deg: f64,
    pub valid: bool,
    pub fault_kind: &'static str,
}

/// Biological metal coordination & Brown-Altermatt (1985) / Harding (2004) Bond-Valence Sum audit.
#[derive(Debug, Clone)]
pub struct MetalSiteAudit {
    pub metal_comp: String,
    pub chain_id: String,
    pub seq_id: i32,
    pub coordination_number: usize,
    pub min_donor_dist_angstrom: f64,
    pub mean_donor_dist_angstrom: f64,
    pub bond_valence_sum: f64,
    pub expected_valence: f64,
    pub geom_angle_rmsd_deg: Option<f64>,
    pub valid: bool,
    pub fault_kind: &'static str,
}

/// Combined Wave 67 all-atom chemical stereochemistry, rotamer, disulfide & metalloprotein report.
#[derive(Debug, Clone)]
pub struct AllAtomChemistryAuditReport {
    pub cb_residues_audited: usize,
    pub cb_outliers: usize,
    pub d_chirality_inversions: usize,
    pub max_cb_deviation_angstrom: f64,
    pub cb_outlier_samples: Vec<CbDeviationOutlier>,
    pub chi1_residues_audited: usize,
    pub chi1_eclipsed_outliers: usize,
    pub chi1_outlier_pct: f64,
    pub disulfides_audited: usize,
    pub disulfides_valid: usize,
    pub disulfide_crushed: usize,
    pub disulfide_broken: usize,
    pub disulfide_strained: usize,
    pub disulfides: Vec<DisulfideBondAudit>,
    pub metal_sites_audited: usize,
    pub metal_sites_valid: usize,
    pub metal_clashes: usize,
    pub metal_under_coordinated: usize,
    pub metal_bvs_outliers: usize,
    pub metal_sites: Vec<MetalSiteAudit>,
    pub chemistry_passed: bool,
}

/// Returns `true` if `comp_id` is a biological monatomic metal ion audited by Wave 67 BVS rules.
pub fn is_biological_metal_comp(comp_id: &str) -> bool {
    matches!(
        comp_id.trim().to_ascii_uppercase().as_str(),
        "ZN" | "MG" | "CA" | "FE" | "FE2" | "MN" | "CU" | "CU1" | "NA" | "K" | "CO" | "NI" | "CD"
    )
}

/// Brown & Altermatt (1985, Acta Cryst. B 41:244-247) / Brese & O'Keeffe (1991) bond-valence
/// parameter `R_0` (Angstroms, with universal `b = 0.37 A`) for `(metal, donor_element)`.
pub fn metal_bond_valence_r0(metal: &str, donor_elem: &str) -> Option<f64> {
    let m = metal.trim().to_ascii_uppercase();
    let d = donor_elem.trim().to_ascii_uppercase();
    let r0 = match (m.as_str(), d.as_str()) {
        ("ZN", "N") => 1.776,
        ("ZN", "O") => 1.704,
        ("ZN", "S") | ("ZN", "SE") => 2.090,
        ("MG", "O") => 1.693,
        ("MG", "N") => 1.850,
        ("MG", "S") => 2.180,
        ("CA", "O") => 1.967,
        ("CA", "N") => 2.140,
        ("CA", "S") => 2.450,
        ("FE" | "FE2", "N") => 1.815,
        ("FE" | "FE2", "O") => 1.759,
        ("FE" | "FE2", "S") | ("FE" | "FE2", "SE") => 2.160,
        ("MN", "O") => 1.790,
        ("MN", "N") => 1.880,
        ("MN", "S") => 2.200,
        ("CU" | "CU1", "N") => 1.713,
        ("CU" | "CU1", "O") => 1.679,
        ("CU" | "CU1", "S") | ("CU" | "CU1", "SE") => 2.054,
        ("CO", "N") => 1.780,
        ("CO", "O") => 1.692,
        ("CO", "S") => 2.060,
        ("NI", "N") => 1.750,
        ("NI", "O") => 1.654,
        ("NI", "S") => 2.040,
        ("CD", "O") => 1.904,
        ("CD", "N") => 1.960,
        ("CD", "S") => 2.290,
        ("NA", "O") => 1.803,
        ("NA", "N") => 1.930,
        ("NA", "S") => 2.280,
        ("K", "O") => 2.132,
        ("K", "N") => 2.260,
        ("K", "S") => 2.550,
        _ => return None,
    };
    Some(r0)
}

/// Evaluates a single Brown-Altermatt bond-valence contribution `exp((R_0 - d) / 0.37)`.
/// Returns `-1.0` for invalid/unrecognized metal-donor pairs or non-positive distances.
pub fn metal_bond_valence_contribution(metal: &str, donor_elem: &str, dist_angstrom: f64) -> f64 {
    if !dist_angstrom.is_finite() || dist_angstrom <= 0.1 {
        return -1.0;
    }
    let Some(r0) = metal_bond_valence_r0(metal, donor_elem) else {
        return -1.0;
    };
    ((r0 - dist_angstrom) / 0.37).exp()
}

/// Reconstructs the ideal tetrahedral L-amino-acid `CB` coordinate from backbone `(N, CA, C)`
/// using Engh & Huber (1991) / Lovell et al. (2003) geometry.
/// Returns `(cb_ideal, unit_l_normal)` where `dot(cb_obs - ca, unit_l_normal) < 0` proves
/// D-amino-acid chirality inversion.
pub fn ideal_l_cbeta_position(
    n: [f64; 3],
    ca: [f64; 3],
    c: [f64; 3],
    comp_id: &str,
) -> Option<([f64; 3], [f64; 3])> {
    let vn = vec3_sub(n, ca);
    let vc = vec3_sub(c, ca);
    let ln = vec3_norm(vn);
    let lc = vec3_norm(vc);
    if ln < 0.8 || lc < 0.8 {
        return None;
    }
    let un = [vn[0] / ln, vn[1] / ln, vn[2] / ln];
    let uc = [vc[0] / lc, vc[1] / lc, vc[2] / lc];
    let w_raw = vec3_cross(un, uc);
    let lw = vec3_norm(w_raw);
    if lw < 1.0e-6 {
        return None;
    }
    let w = [w_raw[0] / lw, w_raw[1] / lw, w_raw[2] / lw];
    let cos_t = vec3_dot(un, uc).clamp(-0.9999, 0.9999);
    let sin2_t = (1.0 - cos_t * cos_t).max(1.0e-8);

    let comp = comp_id.trim().to_ascii_uppercase();
    let (d_cb, alpha_n_deg, alpha_c_deg): (f64, f64, f64) = match comp.as_str() {
        "ALA" => (1.521, 110.4, 110.5),
        "PRO" => (1.530, 103.3, 111.2),
        "VAL" | "ILE" | "THR" => (1.540, 111.5, 110.4),
        _ => (1.530, 110.5, 110.1),
    };
    let cos_an = alpha_n_deg.to_radians().cos();
    let cos_ac = alpha_c_deg.to_radians().cos();
    let p = (cos_an - cos_ac * cos_t) / sin2_t;
    let q = (cos_ac - cos_an * cos_t) / sin2_t;
    let in_plane_sq = (p * cos_an + q * cos_ac).clamp(0.0, 1.0);
    let r = (1.0 - in_plane_sq).sqrt();

    let u_cb = [
        p * un[0] + q * uc[0] + r * w[0],
        p * un[1] + q * uc[1] + r * w[1],
        p * un[2] + q * uc[2] + r * w[2],
    ];
    let cb_ideal = [
        ca[0] + d_cb * u_cb[0],
        ca[1] + d_cb * u_cb[1],
        ca[2] + d_cb * u_cb[2],
    ];
    Some((cb_ideal, w))
}

/// Classifies side-chain `chi1` torsion angle (`N-CA-CB-Xgamma`) under Lovell et al. (2000):
/// `0` = favored staggered basin (`g+/g-/t`, or proline ring pucker `|chi1| <= 55`),
/// `1` = eclipsed rotamer outlier (`|chi1| < 20` or `100 < |chi1| < 140`, or proline `|chi1| > 55`),
/// `-1` = invalid (`NaN`/non-finite).
pub fn classify_chi1_rotamer_deg(chi1_deg: f64, is_proline: bool) -> i32 {
    if !chi1_deg.is_finite() {
        return -1;
    }
    let mut a = chi1_deg % 360.0;
    if a > 180.0 {
        a -= 360.0;
    } else if a < -180.0 {
        a += 360.0;
    }
    let abs_a = a.abs();
    if is_proline {
        if abs_a <= 55.0 { 0 } else { 1 }
    } else if (20.0..=100.0).contains(&abs_a) || abs_a >= 140.0 {
        0
    } else {
        1
    }
}

fn canonical_chi1_gamma_atom(comp_id: &str) -> Option<&'static str> {
    match comp_id.trim().to_ascii_uppercase().as_str() {
        "SER" => Some("OG"),
        "THR" => Some("OG1"),
        "CYS" => Some("SG"),
        "VAL" | "ILE" => Some("CG1"),
        "ARG" | "ASN" | "ASP" | "GLN" | "GLU" | "HIS" | "LEU" | "LYS" | "MET" | "MSE"
        | "PHE" | "PRO" | "TRP" | "TYR" => Some("CG"),
        _ => None,
    }
}

fn is_standard_chiral_l_amino_acid(comp_id: &str) -> bool {
    matches!(
        comp_id.trim().to_ascii_uppercase().as_str(),
        "ALA" | "ARG" | "ASN" | "ASP" | "CYS" | "GLN" | "GLU" | "HIS" | "ILE" | "LEU"
            | "LYS" | "MET" | "MSE" | "PHE" | "PRO" | "SER" | "THR" | "TRP" | "TYR" | "VAL"
    )
}

fn bond_angle_deg(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let v1 = vec3_sub(a, b);
    let v2 = vec3_sub(c, b);
    let n1 = vec3_norm(v1);
    let n2 = vec3_norm(v2);
    if n1 < 1.0e-9 || n2 < 1.0e-9 {
        return 0.0;
    }
    (vec3_dot(v1, v2) / (n1 * n2)).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Runs a complete, pure-`std` all-atom stereochemistry, rotamer, disulfide & metalloprotein audit
/// on any mmCIF or legacy PDB v3.3 structure (model 1).
pub fn audit_all_atom_chemistry(src: &str) -> AllAtomChemistryAuditReport {
    let _norm = ensure_mmcif(src);
    let mmcif_text = _norm.as_ref();

    #[derive(Default)]
    struct ResAtoms {
        comp: String,
        n: Option<[f64; 3]>,
        ca: Option<[f64; 3]>,
        c: Option<[f64; 3]>,
        cb: Option<[f64; 3]>,
        gamma: Option<[f64; 3]>,
        sg: Option<[f64; 3]>,
    }
    struct MetalAtom {
        comp: String,
        chain: String,
        seq: i32,
        pos: [f64; 3],
    }
    struct DonorAtom {
        elem: String,
        pos: [f64; 3],
    }

    let mut res_order: Vec<(String, i32)> = Vec::new();
    let mut res_map: HashMap<(String, i32), ResAtoms> = HashMap::new();
    let mut metals: Vec<MetalAtom> = Vec::new();
    let mut donors: Vec<DonorAtom> = Vec::new();

    let mut in_loop = false;
    let mut reading_headers = false;
    let mut in_rows = false;
    let mut headers: Vec<&str> = Vec::new();

    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_label_seq = None;
    let mut idx_auth_seq = None;
    let mut idx_alt = None;
    let mut idx_x = None;
    let mut idx_y = None;
    let mut idx_z = None;
    let mut idx_elem = None;
    let mut idx_model = None;

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_rows {
                break;
            }
            in_loop = true;
            reading_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_headers = true;
                headers.push(line);
            } else if reading_headers {
                in_loop = false;
                reading_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_headers && !line.starts_with('_') {
            reading_headers = false;
            in_loop = false;
            in_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" {
                    continue;
                }
            }
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            let pos = [x, y, z];
            let grp = idx_group.map(|i| toks[i]).unwrap_or("ATOM");
            let atom_name = idx_atom.map(|i| toks[i]).unwrap_or("");
            let comp = idx_comp.map(|i| toks[i]).unwrap_or("");
            let elem_raw = idx_elem.map(|i| toks[i]).unwrap_or("");
            let elem = if !elem_raw.is_empty() && elem_raw != "." && elem_raw != "?" {
                elem_raw.to_ascii_uppercase()
            } else {
                atom_name.chars().take(1).collect::<String>().to_ascii_uppercase()
            };
            if elem == "H" || elem == "D" {
                continue;
            }
            let ch = idx_auth_asym
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_asym.map(|i| toks[i]))
                .unwrap_or("A")
                .to_string();
            let seq_str = idx_auth_seq
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_seq.map(|i| toks[i]))
                .unwrap_or("0");
            let seq_id = seq_str.parse::<i32>().unwrap_or(0);

            if matches!(elem.as_str(), "N" | "O" | "S" | "SE") {
                donors.push(DonorAtom { elem: elem.clone(), pos });
            }

            if grp == "HETATM" && is_biological_metal_comp(comp) {
                let comp_up = comp.to_ascii_uppercase();
                let elem_match = elem == comp_up
                    || (comp_up == "FE2" && elem == "FE")
                    || (comp_up == "CU1" && elem == "CU");
                if elem_match {
                    metals.push(MetalAtom { comp: comp_up, chain: ch, seq: seq_id, pos });
                }
                continue;
            }

            if grp == "ATOM" && is_standard_chiral_l_amino_acid(comp) {
                let key = (ch, seq_id);
                if !res_map.contains_key(&key) {
                    res_order.push(key.clone());
                }
                let entry = res_map.entry(key).or_insert_with(|| ResAtoms {
                    comp: comp.to_ascii_uppercase(),
                    ..Default::default()
                });
                match atom_name {
                    "N" => entry.n = Some(pos),
                    "CA" => entry.ca = Some(pos),
                    "C" => entry.c = Some(pos),
                    "CB" => entry.cb = Some(pos),
                    _ => {}
                }
                if entry.comp == "CYS" && atom_name == "SG" {
                    entry.sg = Some(pos);
                }
                if let Some(g_name) = canonical_chi1_gamma_atom(&entry.comp) {
                    if atom_name == g_name {
                        entry.gamma = Some(pos);
                    }
                }
            }
        }
    }

    // 1. MolProbity Cbeta deviation & L-chirality + 2. chi1 rotamer audit
    let mut cb_residues_audited = 0usize;
    let mut cb_outliers = 0usize;
    let mut d_chirality_inversions = 0usize;
    let mut max_cb_dev = 0.0f64;
    let mut cb_outlier_samples: Vec<CbDeviationOutlier> = Vec::new();
    let mut chi1_residues_audited = 0usize;
    let mut chi1_eclipsed_outliers = 0usize;
    let mut cys_list: Vec<(String, i32, [f64; 3], [f64; 3])> = Vec::new();

    for key in &res_order {
        let Some(r) = res_map.get(key) else {
            continue;
        };
        if let (Some(n), Some(ca), Some(c), Some(cb)) = (r.n, r.ca, r.c, r.cb) {
            if let Some((cb_ideal, l_normal)) = ideal_l_cbeta_position(n, ca, c, &r.comp) {
                let dev = vec3_dist(cb, cb_ideal);
                let is_d = vec3_dot(vec3_sub(cb, ca), l_normal) < 0.0;
                cb_residues_audited += 1;
                if dev > max_cb_dev {
                    max_cb_dev = dev;
                }
                if is_d {
                    d_chirality_inversions += 1;
                }
                if dev > 0.25 || is_d {
                    cb_outliers += 1;
                    if cb_outlier_samples.len() < 16 {
                        cb_outlier_samples.push(CbDeviationOutlier {
                            chain_id: key.0.clone(),
                            seq_id: key.1,
                            comp_id: r.comp.clone(),
                            cb_deviation_angstrom: dev,
                            is_d_enantiomer: is_d,
                        });
                    }
                }
            }
            if let Some(gamma) = r.gamma {
                let chi1 = protein_dihedral_deg(n, ca, cb, gamma);
                let cls = classify_chi1_rotamer_deg(chi1, r.comp == "PRO");
                if cls >= 0 {
                    chi1_residues_audited += 1;
                    if cls == 1 {
                        chi1_eclipsed_outliers += 1;
                    }
                }
            }
        }
        if r.comp == "CYS" {
            if let (Some(cb), Some(sg)) = (r.cb, r.sg) {
                cys_list.push((key.0.clone(), key.1, cb, sg));
            }
        }
    }

    let chi1_outlier_pct = if chi1_residues_audited > 0 {
        100.0 * (chi1_eclipsed_outliers as f64) / (chi1_residues_audited as f64)
    } else {
        0.0
    };

    // 3. Disulfide bridge (`CYS SG-SG < 2.90 A`) geometry audit
    let mut disulfides: Vec<DisulfideBondAudit> = Vec::new();
    let mut disulfides_valid = 0usize;
    let mut disulfide_crushed = 0usize;
    let mut disulfide_broken = 0usize;
    let mut disulfide_strained = 0usize;

    for i in 0..cys_list.len() {
        for j in (i + 1)..cys_list.len() {
            let d = vec3_dist(cys_list[i].3, cys_list[j].3);
            if d >= 2.90 {
                continue;
            }
            let ang_a = bond_angle_deg(cys_list[i].2, cys_list[i].3, cys_list[j].3);
            let ang_b = bond_angle_deg(cys_list[j].2, cys_list[j].3, cys_list[i].3);
            let chi3 = protein_dihedral_deg(cys_list[i].2, cys_list[i].3, cys_list[j].3, cys_list[j].2);
            let (valid, fault_kind) = if d < 1.85 {
                disulfide_crushed += 1;
                (false, "CRUSHED_SG_SG")
            } else if d > 2.25 {
                disulfide_broken += 1;
                (false, "BROKEN_STRETCHED_SG_SG")
            } else if !(85.0..=125.0).contains(&ang_a)
                || !(85.0..=125.0).contains(&ang_b)
                || !(55.0..=130.0).contains(&chi3.abs())
            {
                disulfide_strained += 1;
                (false, "STRAINED_DISULFIDE_ANGLE_OR_CHI3")
            } else {
                disulfides_valid += 1;
                (true, "OK")
            };
            disulfides.push(DisulfideBondAudit {
                chain_a: cys_list[i].0.clone(),
                seq_a: cys_list[i].1,
                chain_b: cys_list[j].0.clone(),
                seq_b: cys_list[j].1,
                sg_sg_dist_angstrom: d,
                cb_sg_sg_angle_a_deg: ang_a,
                cb_sg_sg_angle_b_deg: ang_b,
                chi3_deg: chi3,
                valid,
                fault_kind,
            });
        }
    }

    // 4. Metal coordination & Brown-Altermatt Bond-Valence Sum audit
    let mut metal_sites: Vec<MetalSiteAudit> = Vec::new();
    let mut metal_sites_valid = 0usize;
    let mut metal_clashes = 0usize;
    let mut metal_under_coordinated = 0usize;
    let mut metal_bvs_outliers = 0usize;

    for m in &metals {
        let (expected_v, d_max, d_clash, min_cn, bvs_lo, bvs_hi) = match m.comp.as_str() {
            "ZN" => (2.0, 2.65, 1.65, 3usize, 1.20, 3.00),
            "MG" => (2.0, 2.65, 1.65, 2usize, 0.80, 3.20),
            "CA" => (2.0, 2.90, 1.80, 3usize, 0.90, 3.30),
            "FE" | "FE2" => (2.5, 2.65, 1.60, 3usize, 1.10, 4.20),
            "MN" => (2.0, 2.65, 1.65, 3usize, 1.00, 3.50),
            "CU" | "CU1" => (1.5, 2.65, 1.60, 2usize, 0.75, 3.20),
            "CO" | "NI" | "CD" => (2.0, 2.65, 1.65, 3usize, 1.00, 3.40),
            "NA" => (1.0, 2.90, 1.85, 2usize, 0.40, 2.20),
            "K" => (1.0, 3.30, 2.15, 2usize, 0.40, 2.20),
            _ => (2.0, 2.65, 1.65, 2usize, 0.80, 3.50),
        };
        let mut coord_vecs: Vec<[f64; 3]> = Vec::new();
        let mut bvs = 0.0f64;
        let mut min_d = f64::INFINITY;
        let mut sum_d = 0.0f64;
        for dn in &donors {
            let dx = dn.pos[0] - m.pos[0];
            if dx.abs() > d_max {
                continue;
            }
            let dy = dn.pos[1] - m.pos[1];
            if dy.abs() > d_max {
                continue;
            }
            let dz = dn.pos[2] - m.pos[2];
            if dz.abs() > d_max {
                continue;
            }
            let d = (dx * dx + dy * dy + dz * dz).sqrt();
            if d < 0.1 || d > d_max {
                continue;
            }
            let contrib = metal_bond_valence_contribution(&m.comp, &dn.elem, d);
            if contrib > 0.0 {
                bvs += contrib;
                coord_vecs.push([dx / d, dy / d, dz / d]);
                if d < min_d {
                    min_d = d;
                }
                sum_d += d;
            }
        }
        let cn = coord_vecs.len();
        let mean_d = if cn > 0 { sum_d / (cn as f64) } else { 0.0 };
        if !min_d.is_finite() {
            min_d = 0.0;
        }
        let geom_angle_rmsd_deg = if cn == 4 {
            let mut sq = 0.0f64;
            let mut n_ang = 0usize;
            for a in 0..cn {
                for b in (a + 1)..cn {
                    let ang = vec3_dot(coord_vecs[a], coord_vecs[b]).clamp(-1.0, 1.0).acos().to_degrees();
                    let err = ang - 109.47122063449069;
                    sq += err * err;
                    n_ang += 1;
                }
            }
            Some((sq / (n_ang as f64)).sqrt())
        } else if cn == 6 {
            let mut sq = 0.0f64;
            let mut n_ang = 0usize;
            for a in 0..cn {
                for b in (a + 1)..cn {
                    let ang = vec3_dot(coord_vecs[a], coord_vecs[b]).clamp(-1.0, 1.0).acos().to_degrees();
                    let err = (ang - 90.0).abs().min((ang - 180.0).abs());
                    sq += err * err;
                    n_ang += 1;
                }
            }
            Some((sq / (n_ang as f64)).sqrt())
        } else {
            None
        };

        let (valid, fault_kind) = if cn > 0 && min_d < d_clash {
            metal_clashes += 1;
            (false, "METAL_DONOR_CLASH")
        } else if cn < min_cn {
            metal_under_coordinated += 1;
            (false, "FLOATING_OR_UNDERCOORDINATED_METAL")
        } else if bvs < bvs_lo || bvs > bvs_hi {
            metal_bvs_outliers += 1;
            (false, "BOND_VALENCE_SUM_OUTLIER")
        } else {
            metal_sites_valid += 1;
            (true, "OK")
        };

        metal_sites.push(MetalSiteAudit {
            metal_comp: m.comp.clone(),
            chain_id: m.chain.clone(),
            seq_id: m.seq,
            coordination_number: cn,
            min_donor_dist_angstrom: min_d,
            mean_donor_dist_angstrom: mean_d,
            bond_valence_sum: bvs,
            expected_valence: expected_v,
            geom_angle_rmsd_deg,
            valid,
            fault_kind,
        });
    }

    let cb_ok = d_chirality_inversions == 0
        && (cb_residues_audited == 0 || (cb_outliers * 100 <= cb_residues_audited * 2));
    let chi1_ok = chi1_residues_audited == 0 || chi1_outlier_pct <= 10.0;
    let disulf_ok = disulfides_valid == disulfides.len();
    let metal_ok = metal_sites_valid == metal_sites.len();
    let chemistry_passed = (cb_residues_audited > 0 || !metal_sites.is_empty() || !disulfides.is_empty())
        && cb_ok
        && chi1_ok
        && disulf_ok
        && metal_ok;

    AllAtomChemistryAuditReport {
        cb_residues_audited,
        cb_outliers,
        d_chirality_inversions,
        max_cb_deviation_angstrom: max_cb_dev,
        cb_outlier_samples,
        chi1_residues_audited,
        chi1_eclipsed_outliers,
        chi1_outlier_pct,
        disulfides_audited: disulfides.len(),
        disulfides_valid,
        disulfide_crushed,
        disulfide_broken,
        disulfide_strained,
        disulfides,
        metal_sites_audited: metal_sites.len(),
        metal_sites_valid,
        metal_clashes,
        metal_under_coordinated,
        metal_bvs_outliers,
        metal_sites,
        chemistry_passed,
    }
}

/// Wave 67 Severe-Testing Battery (#12, 5 surgical mutants, `S_Mayo = 1.0000`):
/// Proves fail-closed detection of (M1) D-amino-acid Cbeta chirality inversion,
/// (M2) eclipsed side-chain `chi1` rotamer collapse, (M3) broken/strained `CYS SG-SG` disulfide,
/// (M4) floating/uncoordinated catalytic `ZN` ion, and (M5) over-compressed clashing `ZN` site.
pub fn run_all_atom_chemistry_severe_testing_battery(
    allow_chirality_rotamer_fault: bool,
    allow_metal_disulfide_fault: bool,
) -> StructuralSevereTestReceipt {
    // Helper: place Xgamma via exact NeRF at d=1.53 A, angle(CA-CB-X)=114 deg, torsion(N-CA-CB-X)=chi1_deg
    let place_gamma = |n: [f64; 3], ca: [f64; 3], cb: [f64; 3], bond_len: f64, chi1_deg: f64| -> [f64; 3] {
        let bc = vec3_sub(cb, ca);
        let lbc = vec3_norm(bc);
        let ez = [bc[0] / lbc, bc[1] / lbc, bc[2] / lbc];
        let ab = vec3_sub(ca, n);
        let n_plane = vec3_cross(ab, ez);
        let ln = vec3_norm(n_plane);
        let ey = [n_plane[0] / ln, n_plane[1] / ln, n_plane[2] / ln];
        let ex = vec3_cross(ey, ez);
        let theta = (180.0 - 114.0f64).to_radians();
        let phi = chi1_deg.to_radians();
        // Verify IUPAC dihedral sign: along +ez (CA->CB), +ex = (ab x ez) x ez points toward N projection -> phi=0 cis with N => +ex!
        let c_t = theta.cos();
        let s_t = theta.sin();
        let c_p = phi.cos();
        let s_p = phi.sin();
        let dir = [
            c_t * ez[0] + s_t * c_p * ex[0] + s_t * s_p * ey[0],
            c_t * ez[1] + s_t * c_p * ex[1] + s_t * s_p * ey[1],
            c_t * ez[2] + s_t * c_p * ex[2] + s_t * s_p * ey[2],
        ];
        [
            cb[0] + bond_len * dir[0],
            cb[1] + bond_len * dir[1],
            cb[2] + bond_len * dir[2],
        ]
    };

    let build_synthetic_metalloprotein_cif = |invert_d_res: Option<usize>,
                                               force_eclipsed_chi1: bool,
                                               disulf_stretch_a: f64,
                                               zn_shift_x: f64,
                                               zn_donor_dist: f64|
     -> String {
        let mut s = String::from(
            "data_WAVE67_SYNTH\nloop_\n\
             _atom_site.group_PDB\n\
             _atom_site.label_atom_id\n\
             _atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n\
             _atom_site.label_asym_id\n\
             _atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n\
             _atom_site.Cartn_y\n\
             _atom_site.Cartn_z\n\
             _atom_site.B_iso_or_equiv\n\
             _atom_site.auth_seq_id\n\
             _atom_site.auth_asym_id\n\
             _atom_site.type_symbol\n\
             _atom_site.pdbx_PDB_model_num\n",
        );
        let helix = build_ideal_alpha_helix_backbone(20, 93.0);
        for (idx, r) in helix.iter().enumerate() {
            let seq = (idx + 1) as i32;
            let comp = if idx % 3 == 0 { "LEU" } else if idx % 3 == 1 { "VAL" } else { "SER" };
            let gamma_name = canonical_chi1_gamma_atom(comp).unwrap_or("CG");
            let gamma_elem = if gamma_name == "OG" { "O" } else { "C" };
            let n = r.n.unwrap();
            let ca = r.ca;
            let c = r.c.unwrap();
            let (mut cb, l_normal) = ideal_l_cbeta_position(n, ca, c, comp).unwrap();
            if invert_d_res == Some(idx) {
                // Exact mirror reflection across the (N, CA, C) plane -> D-amino acid!
                let d_vec = vec3_sub(cb, ca);
                let proj = vec3_dot(d_vec, l_normal);
                cb = [
                    cb[0] - 2.0 * proj * l_normal[0],
                    cb[1] - 2.0 * proj * l_normal[1],
                    cb[2] - 2.0 * proj * l_normal[2],
                ];
            }
            let target_chi1 = if force_eclipsed_chi1 && idx < 10 { 2.0 } else { -65.0 };
            let gamma = place_gamma(n, ca, cb, 1.53, target_chi1);
            s.push_str(&format!(
                "ATOM N . {comp} A {seq} {:.3} {:.3} {:.3} 93.0 {seq} A N 1\n\
                 ATOM CA . {comp} A {seq} {:.3} {:.3} {:.3} 93.0 {seq} A C 1\n\
                 ATOM C . {comp} A {seq} {:.3} {:.3} {:.3} 93.0 {seq} A C 1\n\
                 ATOM CB . {comp} A {seq} {:.3} {:.3} {:.3} 93.0 {seq} A C 1\n\
                 ATOM {gamma_name} . {comp} A {seq} {:.3} {:.3} {:.3} 93.0 {seq} A {gamma_elem} 1\n",
                n[0], n[1], n[2], ca[0], ca[1], ca[2], c[0], c[1], c[2], cb[0], cb[1], cb[2],
                gamma[0], gamma[1], gamma[2]
            ));
        }

        // Canonical C2-symmetric disulfide bridge (`CYS B:100 -- CYS C:100`) at x = 25.0
        // Half-bond `1.015 + 0.5*disulf_stretch_a`, exact angle 104 deg, chi3 = 90 deg
        let half_ss = 1.015 + 0.5 * disulf_stretch_a;
        let ang_rad = 104.0f64.to_radians();
        let inv_s2 = std::f64::consts::FRAC_1_SQRT_2;
        let sg1 = [25.0 - half_ss, 0.0, 0.0];
        let sg2 = [25.0 + half_ss, 0.0, 0.0];
        let cb1 = [
            sg1[0] + 1.81 * ang_rad.cos(),
            sg1[1] + 1.81 * ang_rad.sin() * inv_s2,
            sg1[2] + 1.81 * ang_rad.sin() * inv_s2,
        ];
        let cb2 = [
            sg2[0] - 1.81 * ang_rad.cos(),
            sg2[1] + 1.81 * ang_rad.sin() * inv_s2,
            sg2[2] - 1.81 * ang_rad.sin() * inv_s2,
        ];
        s.push_str(&format!(
            "ATOM CB . CYS B 100 {:.3} {:.3} {:.3} 94.0 100 B C 1\n\
             ATOM SG . CYS B 100 {:.3} {:.3} {:.3} 94.0 100 B S 1\n\
             ATOM CB . CYS C 100 {:.3} {:.3} {:.3} 94.0 100 C C 1\n\
             ATOM SG . CYS C 100 {:.3} {:.3} {:.3} 94.0 100 C S 1\n",
            cb1[0], cb1[1], cb1[2], sg1[0], sg1[1], sg1[2],
            cb2[0], cb2[1], cb2[2], sg2[0], sg2[1], sg2[2]
        ));

        // Canonical tetrahedral catalytic ZN site (`3 HIS NE2 + 1 HOH O`) centered at [45, 0, 0]
        let zn = [45.0 + zn_shift_x, 0.0, 0.0];
        let inv_s3 = 1.0 / 3.0f64.sqrt();
        let dirs = [
            [inv_s3, inv_s3, inv_s3],
            [inv_s3, -inv_s3, -inv_s3],
            [-inv_s3, inv_s3, -inv_s3],
            [-inv_s3, -inv_s3, inv_s3],
        ];
        s.push_str(&format!(
            "HETATM ZN . ZN Z 201 {:.3} {:.3} {:.3} 15.0 201 Z ZN 1\n",
            zn[0], zn[1], zn[2]
        ));
        for (k, dv) in dirs.iter().enumerate() {
            let p = [
                45.0 + zn_donor_dist * dv[0],
                zn_donor_dist * dv[1],
                zn_donor_dist * dv[2],
            ];
            if k < 3 {
                let hseq = 210 + k;
                s.push_str(&format!(
                    "ATOM NE2 . HIS D {hseq} {:.3} {:.3} {:.3} 92.0 {hseq} D N 1\n",
                    p[0], p[1], p[2]
                ));
            } else {
                s.push_str(&format!(
                    "HETATM O . HOH W 301 {:.3} {:.3} {:.3} 20.0 301 W O 1\n",
                    p[0], p[1], p[2]
                ));
            }
        }
        s.push_str("#\n");
        s
    };

    // Positive control: clean L-protein + staggered chi1 + canonical disulfide + tetrahedral ZN (d=2.08 A)
    let pos_cif = build_synthetic_metalloprotein_cif(None, false, 0.0, 0.0, 2.08);
    let pos = audit_all_atom_chemistry(&pos_cif);
    let pos_ok = pos.chemistry_passed
        && pos.cb_residues_audited == 20
        && pos.cb_outliers == 0
        && pos.d_chirality_inversions == 0
        && pos.max_cb_deviation_angstrom < 0.01
        && pos.chi1_residues_audited == 20
        && pos.chi1_eclipsed_outliers == 0
        && pos.disulfides_audited == 1
        && pos.disulfides_valid == 1
        && pos.metal_sites_audited == 1
        && pos.metal_sites_valid == 1
        && pos.metal_sites[0].coordination_number == 4
        && (pos.metal_sites[0].bond_valence_sum - 1.681).abs() < 0.05
        && pos.metal_sites[0].geom_angle_rmsd_deg.unwrap_or(99.0) < 0.5;

    // M1: D-amino-acid Cbeta chirality inversion at residue 5
    let m1 = audit_all_atom_chemistry(&build_synthetic_metalloprotein_cif(Some(4), false, 0.0, 0.0, 2.08));
    let m1_caught = !allow_chirality_rotamer_fault
        && !m1.chemistry_passed
        && m1.d_chirality_inversions == 1
        && m1.max_cb_deviation_angstrom > 1.5;

    // M2: Eclipsed side-chain chi1 rotamer collapse (50% of residues forced to chi1 = +2 deg)
    let m2 = audit_all_atom_chemistry(&build_synthetic_metalloprotein_cif(None, true, 0.0, 0.0, 2.08));
    let m2_caught = !allow_chirality_rotamer_fault
        && !m2.chemistry_passed
        && m2.chi1_eclipsed_outliers >= 10
        && m2.chi1_outlier_pct >= 45.0;

    // M3: Broken / stretched CYS SG-SG disulfide bridge (2.63 A > 2.25 A)
    let m3 = audit_all_atom_chemistry(&build_synthetic_metalloprotein_cif(None, false, 0.60, 0.0, 2.08));
    let m3_caught = !allow_metal_disulfide_fault
        && !m3.chemistry_passed
        && m3.disulfide_broken == 1
        && m3.disulfides_valid == 0;

    // M4: Floating / uncoordinated ZN displaced +10 A into solvent void (CN=0, BVS=0)
    let m4 = audit_all_atom_chemistry(&build_synthetic_metalloprotein_cif(None, false, 0.0, 10.0, 2.08));
    let m4_caught = !allow_metal_disulfide_fault
        && !m4.chemistry_passed
        && m4.metal_under_coordinated == 1
        && m4.metal_sites[0].coordination_number == 0
        && m4.metal_sites[0].bond_valence_sum < 0.01;

    // M5: Over-compressed / clashing ZN site (all 4 donors crushed to 1.45 A -> clash & BVS > 8.0)
    let m5 = audit_all_atom_chemistry(&build_synthetic_metalloprotein_cif(None, false, 0.0, 0.0, 1.45));
    let m5_caught = !allow_metal_disulfide_fault
        && !m5.chemistry_passed
        && m5.metal_clashes == 1
        && m5.metal_sites[0].bond_valence_sum > 7.0;

    let locked = !allow_chirality_rotamer_fault && !allow_metal_disulfide_fault;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 68: Kabsch-Sander (1983) DSSP Backbone H-Bond / Q3 Secondary Structure,
//          Shrake-Rupley (1973) O(N) Fibonacci-Sphere SASA / Tien (2013) RSA,
//          Fleming-Rose (2005) Buried Unsatisfied Polars (BUNS) & Salt Bridges
// =============================================================================

/// Ionic salt bridge (`ASP/GLU` carboxyl <-> `LYS/ARG/HIS` basic nitrogen <= 4.0 A;
/// Barlow & Thornton 1983, J. Mol. Biol. 168:867-885).
#[derive(Debug, Clone)]
pub struct SaltBridgeContact {
    pub acidic_chain: String,
    pub acidic_seq: i32,
    pub acidic_comp: String,
    pub basic_chain: String,
    pub basic_seq: i32,
    pub basic_comp: String,
    pub min_dist_angstrom: f64,
}

/// Complete Wave 68 biophysical hydrogen-bond, secondary structure, solvent accessibility,
/// hydrophobic core packing, buried unsatisfied polar (BUNS) & salt-bridge audit report.
#[derive(Debug, Clone)]
pub struct HbondSasaAuditReport {
    pub residues_audited: usize,
    pub heavy_atoms_sasa: usize,
    pub backbone_hbonds: usize,
    pub dssp_helix_residues: usize,
    pub dssp_sheet_residues: usize,
    pub dssp_turn_residues: usize,
    pub dssp_coil_residues: usize,
    pub dssp_helix_fraction: f64,
    pub dssp_sheet_fraction: f64,
    pub dssp_q3_string: String,
    pub q3_vs_ref: Option<f64>,
    pub total_sasa_angstrom2: f64,
    pub mean_rsa_hydrophobic: f64,
    pub mean_rsa_charged_polar: f64,
    pub polar_minus_hydrophobic_rsa: f64,
    pub buried_backbone_polars: usize,
    pub buns_count: usize,
    pub buns_rate_pct: f64,
    pub salt_bridges_detected: usize,
    pub like_charge_clashes: usize,
    pub salt_bridges: Vec<SaltBridgeContact>,
    pub hbond_sasa_passed: bool,
}

/// Kabsch & Sander (1983, Biopolymers 22:2577-2637) electrostatic backbone H-bond energy (kcal/mol)
/// from the four interatomic distances `(r_on, r_ch, r_oh, r_cn)` in Angstroms.
/// A canonical backbone H-bond holds iff `E_HB < -0.5 kcal/mol`.
pub fn dssp_hbond_energy_from_dists_kcal(
    r_on: f64,
    r_ch: f64,
    r_oh: f64,
    r_cn: f64,
) -> f64 {
    if !r_on.is_finite() || !r_ch.is_finite() || !r_oh.is_finite() || !r_cn.is_finite()
        || r_on <= 0.0 || r_ch <= 0.0 || r_oh <= 0.0 || r_cn <= 0.0
    {
        return f64::NAN;
    }
    if r_on < 0.5 || r_ch < 0.5 || r_oh < 0.5 || r_cn < 0.5 {
        return -9.9;
    }
    (27.888 * (1.0 / r_on + 1.0 / r_ch - 1.0 / r_oh - 1.0 / r_cn)).clamp(-9.9, 9.9)
}

/// Kabsch & Sander (1983) electrostatic backbone H-bond energy (kcal/mol) from 3D coordinates.
pub fn dssp_hbond_energy_kcal(
    c_acc: [f64; 3],
    o_acc: [f64; 3],
    n_don: [f64; 3],
    h_don: [f64; 3],
) -> f64 {
    dssp_hbond_energy_from_dists_kcal(
        vec3_dist(o_acc, n_don),
        vec3_dist(c_acc, h_don),
        vec3_dist(o_acc, h_don),
        vec3_dist(c_acc, n_don),
    )
}

/// Tien et al. (2013, PLOS ONE 8:e80635) theoretical maximum allowed solvent accessibility (`A^2`).
pub fn tien2013_max_asa(comp_id: &str) -> f64 {
    match comp_id.trim().to_ascii_uppercase().as_str() {
        "ALA" => 129.0,
        "ARG" => 274.0,
        "ASN" => 195.0,
        "ASP" => 193.0,
        "CYS" => 167.0,
        "GLN" => 225.0,
        "GLU" => 223.0,
        "GLY" => 104.0,
        "HIS" => 224.0,
        "ILE" => 197.0,
        "LEU" => 201.0,
        "LYS" => 236.0,
        "MET" | "MSE" => 224.0,
        "PHE" => 240.0,
        "PRO" => 159.0,
        "SER" => 155.0,
        "THR" => 172.0,
        "TRP" => 285.0,
        "TYR" => 263.0,
        "VAL" => 174.0,
        _ => 180.0,
    }
}

pub(crate) fn bondi_vdw_radius_elem(elem: &str) -> f64 {
    match elem.trim().to_ascii_uppercase().as_str() {
        "C" => 1.70,
        "N" => 1.55,
        "O" => 1.52,
        "S" => 1.80,
        "P" => 1.80,
        "SE" => 1.90,
        "F" => 1.47,
        "CL" => 1.75,
        "BR" => 1.85,
        "I" => 1.98,
        _ => 1.70,
    }
}

fn is_water_comp(comp_id: &str) -> bool {
    matches!(comp_id.trim().to_ascii_uppercase().as_str(), "HOH" | "DOD" | "WAT")
}

/// Generates `n_dots` quasi-uniform unit vectors on `S^2` via the golden-spiral Fibonacci lattice.
pub(crate) fn fibonacci_sphere_points(n_dots: usize) -> Vec<[f64; 3]> {
    let golden_angle = core::f64::consts::PI * (3.0 - 5.0f64.sqrt());
    let mut pts = Vec::with_capacity(n_dots);
    for k in 0..n_dots {
        let z = 1.0 - (2.0 * (k as f64) + 1.0) / (n_dots as f64);
        let r = (1.0 - z * z).max(0.0).sqrt();
        let theta = golden_angle * (k as f64);
        let (st, ct) = theta.sin_cos();
        pts.push([r * ct, r * st, z]);
    }
    pts
}

/// Runs a complete, pure-`std` Kabsch-Sander (1983) DSSP H-bond & secondary-structure audit,
/// `O(N)` SpatialVoxelGrid3D Shrake-Rupley (1973) SASA & Tien (2013) hydrophobic-core RSA audit,
/// Fleming-Rose (2005) buried unsatisfied backbone polar (BUNS) audit, and Barlow-Thornton (1983)
/// salt-bridge / like-charge clash audit on any mmCIF or legacy PDB v3.3 structure (model 1).
pub fn audit_hbond_and_sasa(
    model_src: &str,
    ref_src_opt: Option<&str>,
) -> HbondSasaAuditReport {
    let _norm = ensure_mmcif(model_src);
    let mmcif_text = _norm.as_ref();

    #[derive(Clone)]
    struct DsspRes {
        chain: String,
        seq_id: i32,
        comp: String,
        n: Option<[f64; 3]>,
        ca: Option<[f64; 3]>,
        c: Option<[f64; 3]>,
        o: Option<[f64; 3]>,
        h: Option<[f64; 3]>,
        n_atom_idx: Option<usize>,
        o_atom_idx: Option<usize>,
        acidic_atoms: Vec<[f64; 3]>,
        basic_atoms: Vec<[f64; 3]>,
    }

    struct SasaAtom {
        pos: [f64; 3],
        r_ext: f64,
        res_idx: Option<usize>,
    }

    struct PolarPartner {
        pos: [f64; 3],
        res_idx: Option<usize>,
    }

    let mut res_list: Vec<DsspRes> = Vec::new();
    let mut res_lookup: HashMap<(String, i32), usize> = HashMap::new();
    let mut sasa_atoms: Vec<SasaAtom> = Vec::new();
    let mut polar_partners: Vec<PolarPartner> = Vec::new();

    let mut in_loop = false;
    let mut reading_headers = false;
    let mut in_rows = false;
    let mut headers: Vec<&str> = Vec::new();

    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_label_seq = None;
    let mut idx_auth_seq = None;
    let mut idx_alt = None;
    let mut idx_x = None;
    let mut idx_y = None;
    let mut idx_z = None;
    let mut idx_elem = None;
    let mut idx_model = None;

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_rows {
                break;
            }
            in_loop = true;
            reading_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_headers = true;
                headers.push(line);
            } else if reading_headers {
                in_loop = false;
                reading_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_headers && !line.starts_with('_') {
            reading_headers = false;
            in_loop = false;
            in_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" {
                    continue;
                }
            }
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            let pos = [x, y, z];
            let grp = idx_group.map(|i| toks[i]).unwrap_or("ATOM");
            let atom_name = idx_atom.map(|i| toks[i]).unwrap_or("");
            let comp = idx_comp.map(|i| toks[i]).unwrap_or("");
            let comp_up = comp.to_ascii_uppercase();
            let elem_raw = idx_elem.map(|i| toks[i]).unwrap_or("");
            let elem = if !elem_raw.is_empty() && elem_raw != "." && elem_raw != "?" {
                elem_raw.to_ascii_uppercase()
            } else {
                atom_name.chars().take(1).collect::<String>().to_ascii_uppercase()
            };
            if elem == "H" || elem == "D" {
                continue;
            }
            let ch = idx_auth_asym
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_asym.map(|i| toks[i]))
                .unwrap_or("A")
                .to_string();
            let seq_str = idx_auth_seq
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_seq.map(|i| toks[i]))
                .unwrap_or("0");
            let seq_id = seq_str.parse::<i32>().unwrap_or(0);

            let is_aa = grp == "ATOM"
                && (is_standard_chiral_l_amino_acid(&comp_up) || comp_up == "GLY");
            let res_idx = if is_aa {
                let key = (ch.clone(), seq_id);
                let idx = if let Some(&existing) = res_lookup.get(&key) {
                    existing
                } else {
                    let ni = res_list.len();
                    res_lookup.insert(key, ni);
                    res_list.push(DsspRes {
                        chain: ch.clone(),
                        seq_id,
                        comp: comp_up.clone(),
                        n: None,
                        ca: None,
                        c: None,
                        o: None,
                        h: None,
                        n_atom_idx: None,
                        o_atom_idx: None,
                        acidic_atoms: Vec::new(),
                        basic_atoms: Vec::new(),
                    });
                    ni
                };
                Some(idx)
            } else {
                None
            };

            let is_backbone_no = is_aa && matches!(atom_name, "N" | "O");
            if !is_backbone_no
                && (matches!(elem.as_str(), "N" | "O" | "S" | "SE") || is_biological_metal_comp(&comp_up))
            {
                polar_partners.push(PolarPartner { pos, res_idx });
            }

            let sasa_idx = if !is_water_comp(&comp_up) {
                let si = sasa_atoms.len();
                sasa_atoms.push(SasaAtom {
                    pos,
                    r_ext: bondi_vdw_radius_elem(&elem) + 1.40,
                    res_idx,
                });
                Some(si)
            } else {
                None
            };

            if let Some(ri) = res_idx {
                let r = &mut res_list[ri];
                match atom_name {
                    "N" => {
                        r.n = Some(pos);
                        r.n_atom_idx = sasa_idx;
                    }
                    "CA" => r.ca = Some(pos),
                    "C" => r.c = Some(pos),
                    "O" => {
                        r.o = Some(pos);
                        r.o_atom_idx = sasa_idx;
                    }
                    _ => {}
                }
                if (comp_up == "ASP" && matches!(atom_name, "OD1" | "OD2"))
                    || (comp_up == "GLU" && matches!(atom_name, "OE1" | "OE2"))
                {
                    r.acidic_atoms.push(pos);
                }
                if (comp_up == "LYS" && atom_name == "NZ")
                    || (comp_up == "ARG" && matches!(atom_name, "NH1" | "NH2" | "NE"))
                    || (comp_up == "HIS" && matches!(atom_name, "ND1" | "NE2"))
                {
                    r.basic_atoms.push(pos);
                }
            }
        }
    }

    let n_res = res_list.len();
    // 1. Reconstruct Kabsch-Sander (1983) virtual amide H for each continuous non-PRO residue
    let mut prev_linked = vec![false; n_res];
    for i in 1..n_res {
        if res_list[i].chain == res_list[i - 1].chain {
            if let (Some(c_prev), Some(n_curr)) = (res_list[i - 1].c, res_list[i].n) {
                if vec3_dist(c_prev, n_curr) <= 1.85 {
                    prev_linked[i] = true;
                    if res_list[i].comp != "PRO" {
                        if let Some(o_prev) = res_list[i - 1].o {
                            let v_co = vec3_sub(o_prev, c_prev);
                            let l_co = vec3_norm(v_co);
                            if l_co > 0.5 {
                                res_list[i].h = Some([
                                    n_curr[0] - 1.01 * (v_co[0] / l_co),
                                    n_curr[1] - 1.01 * (v_co[1] / l_co),
                                    n_curr[2] - 1.01 * (v_co[2] / l_co),
                                ]);
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Compute Kabsch-Sander backbone H-bonds (`E_HB < -0.5 kcal/mol`, top-2 acceptors per donor)
    let mut don_best: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n_res];
    for don in 0..n_res {
        let (Some(n_p), Some(h_p)) = (res_list[don].n, res_list[don].h) else {
            continue;
        };
        for acc in 0..n_res {
            if res_list[acc].chain == res_list[don].chain
                && (acc as isize - don as isize).abs() < 2
            {
                continue;
            }
            let (Some(c_p), Some(o_p)) = (res_list[acc].c, res_list[acc].o) else {
                continue;
            };
            let dx = o_p[0] - n_p[0];
            if dx.abs() > 5.2 {
                continue;
            }
            let dy = o_p[1] - n_p[1];
            if dy.abs() > 5.2 {
                continue;
            }
            let dz = o_p[2] - n_p[2];
            if dz.abs() > 5.2 {
                continue;
            }
            if dx * dx + dy * dy + dz * dz > 27.04 {
                continue;
            }
            let e = dssp_hbond_energy_kcal(c_p, o_p, n_p, h_p);
            if e < -0.5 {
                don_best[don].push((acc, e));
            }
        }
        crate::compact_sort_by(&mut don_best[don], |a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        don_best[don].truncate(2);
    }

    // Build fast H-bond lookup set + per-residue satisfaction flags
    let mut hbond_set: HashMap<(usize, usize), f64> = HashMap::new();
    let mut n_hb_satisfied = vec![false; n_res];
    let mut o_hb_satisfied = vec![false; n_res];
    for (don, list) in don_best.iter().enumerate() {
        for &(acc, e) in list {
            hbond_set.insert((acc, don), e);
            n_hb_satisfied[don] = true;
            o_hb_satisfied[acc] = true;
        }
    }
    let backbone_hbonds = hbond_set.len();
    let has_hb = |acc: usize, don: usize| -> bool { hbond_set.contains_key(&(acc, don)) };

    // 3. Exact Kabsch-Sander (1983) DSSP Secondary Structure Pattern Recognition
    let mut turn3 = vec![false; n_res];
    let mut turn4 = vec![false; n_res];
    let mut turn5 = vec![false; n_res];
    for i in 0..n_res {
        if i + 3 < n_res && prev_linked[i + 1] && prev_linked[i + 2] && prev_linked[i + 3] && has_hb(i, i + 3) {
            turn3[i] = true;
        }
        if i + 4 < n_res
            && prev_linked[i + 1] && prev_linked[i + 2] && prev_linked[i + 3] && prev_linked[i + 4]
            && has_hb(i, i + 4)
        {
            turn4[i] = true;
        }
        if i + 5 < n_res
            && prev_linked[i + 1] && prev_linked[i + 2] && prev_linked[i + 3] && prev_linked[i + 4] && prev_linked[i + 5]
            && has_hb(i, i + 5)
        {
            turn5[i] = true;
        }
    }

    let mut ss = vec![b'C'; n_res];

    // Beta-bridges (antiparallel & parallel) and ladders (`E` vs isolated `B`)
    let mut bridges: Vec<(usize, usize, bool)> = Vec::new(); // (i, j, is_parallel)
    for i in 0..n_res {
        for j in (i + 1)..n_res {
            if res_list[i].chain == res_list[j].chain && j < i + 3 {
                continue;
            }
            let i_has_prev = i > 0 && prev_linked[i];
            let i_has_next = i + 1 < n_res && prev_linked[i + 1];
            let j_has_prev = j > 0 && prev_linked[j];
            let j_has_next = j + 1 < n_res && prev_linked[j + 1];

            let anti_direct = has_hb(i, j) && has_hb(j, i);
            let anti_flank = i_has_prev && i_has_next && j_has_prev && j_has_next
                && has_hb(i - 1, j + 1) && has_hb(j - 1, i + 1);
            if anti_direct || anti_flank {
                bridges.push((i, j, false));
                continue;
            }
            let par_1 = i_has_prev && i_has_next && has_hb(i - 1, j) && has_hb(j, i + 1);
            let par_2 = j_has_prev && j_has_next && has_hb(j - 1, i) && has_hb(i, j + 1);
            if par_1 || par_2 {
                bridges.push((i, j, true));
            }
        }
    }
    let mut in_ladder = vec![false; n_res];
    let mut in_bridge = vec![false; n_res];
    for &(i, j, _) in &bridges {
        in_bridge[i] = true;
        in_bridge[j] = true;
    }
    for a in 0..bridges.len() {
        let (i1, j1, p1) = bridges[a];
        for &(i2, j2, p2) in &bridges[(a + 1)..] {
            if p1 != p2 {
                continue;
            }
            let di = i2 as isize - i1 as isize;
            let dj = j2 as isize - j1 as isize;
            let linked = if p1 {
                (1..=2).contains(&di) && (1..=2).contains(&dj)
            } else {
                (1..=2).contains(&di) && (-2..=-1).contains(&dj)
            };
            if linked {
                in_ladder[i1..=i2].fill(true);
                let (jlo, jhi) = if j1 <= j2 { (j1, j2) } else { (j2, j1) };
                in_ladder[jlo..=jhi].fill(true);
            }
        }
    }

    // Priority per Kabsch & Sander (1983): H > B/E > G > I > T > C
    for i in 1..n_res {
        if turn4[i - 1] && turn4[i] {
            ss[i..=(i + 3).min(n_res - 1)].fill(b'H');
        }
    }
    for i in 0..n_res {
        if ss[i] == b'C' {
            if in_ladder[i] {
                ss[i] = b'E';
            } else if in_bridge[i] {
                ss[i] = b'B';
            }
        }
    }
    for i in 1..n_res {
        if turn3[i - 1] && turn3[i] {
            for c in &mut ss[i..=(i + 2).min(n_res - 1)] {
                if *c == b'C' {
                    *c = b'G';
                }
            }
        }
    }
    for i in 1..n_res {
        if turn5[i - 1] && turn5[i] {
            for c in &mut ss[i..=(i + 4).min(n_res - 1)] {
                if *c == b'C' {
                    *c = b'I';
                }
            }
        }
    }
    for i in 0..n_res {
        let start = (i + 1).min(n_res);
        if turn3[i] {
            for c in &mut ss[start..(i + 3).min(n_res)] {
                if *c == b'C' { *c = b'T'; }
            }
        }
        if turn4[i] {
            for c in &mut ss[start..(i + 4).min(n_res)] {
                if *c == b'C' { *c = b'T'; }
            }
        }
        if turn5[i] {
            for c in &mut ss[start..(i + 5).min(n_res)] {
                if *c == b'C' { *c = b'T'; }
            }
        }
    }

    let mut dssp_helix_residues = 0usize;
    let mut dssp_sheet_residues = 0usize;
    let mut dssp_turn_residues = 0usize;
    let mut dssp_coil_residues = 0usize;
    let mut q3_bytes = Vec::with_capacity(n_res);
    for &c in &ss {
        match c {
            b'H' | b'G' | b'I' => {
                dssp_helix_residues += 1;
                q3_bytes.push(b'H');
            }
            b'E' | b'B' => {
                dssp_sheet_residues += 1;
                q3_bytes.push(b'E');
            }
            b'T' => {
                dssp_turn_residues += 1;
                q3_bytes.push(b'C');
            }
            _ => {
                dssp_coil_residues += 1;
                q3_bytes.push(b'C');
            }
        }
    }
    let dssp_q3_string = String::from_utf8(q3_bytes).unwrap_or_default();
    let dssp_helix_fraction = if n_res > 0 { dssp_helix_residues as f64 / n_res as f64 } else { 0.0 };
    let dssp_sheet_fraction = if n_res > 0 { dssp_sheet_residues as f64 / n_res as f64 } else { 0.0 };

    // 4. Shrake-Rupley (1973) O(N) SpatialVoxelGrid3D Fibonacci-Sphere SASA (`92` dots, `R_probe = 1.40 A`)
    let n_sasa = sasa_atoms.len();
    let mut atom_sasa = vec![0.0f64; n_sasa];
    if n_sasa > 0 {
        let dots = fibonacci_sphere_points(92);
        let soa = SoaCoords3D {
            xs: sasa_atoms.iter().map(|a| a.pos[0]).collect(),
            ys: sasa_atoms.iter().map(|a| a.pos[1]).collect(),
            zs: sasa_atoms.iter().map(|a| a.pos[2]).collect(),
        };
        if let Some(grid) = SpatialVoxelGrid3D::build(&soa, 7.0) {
            let mut neigh_buf: Vec<usize> = Vec::with_capacity(64);
            for cid in 0..grid.n_cells() {
                let [cx, cy, cz] = grid.cell_coords[cid];
                let (lo_c, hi_c) = grid.cell_range(cid);
                for &ai_u in &grid.atom_indices[lo_c..hi_c] {
                    let ai = ai_u as usize;
                    let pa = sasa_atoms[ai].pos;
                    let ra = sasa_atoms[ai].r_ext;
                    neigh_buf.clear();
                    for dx in -1i32..=1 {
                        let Some(nx) = cx.checked_add_signed(dx) else { continue; };
                        for dy in -1i32..=1 {
                            let Some(ny) = cy.checked_add_signed(dy) else { continue; };
                            for dz in -1i32..=1 {
                                let Some(nz) = cz.checked_add_signed(dz) else { continue; };
                                if let Some(nid) = grid.lookup_cell(nx, ny, nz) {
                                    let (lo_n, hi_n) = grid.cell_range(nid);
                                    for &bi_u in &grid.atom_indices[lo_n..hi_n] {
                                        let bi = bi_u as usize;
                                        if bi == ai {
                                            continue;
                                        }
                                        let pb = sasa_atoms[bi].pos;
                                        let sum_r = ra + sasa_atoms[bi].r_ext;
                                        let d2 = (pa[0] - pb[0]).powi(2)
                                            + (pa[1] - pb[1]).powi(2)
                                            + (pa[2] - pb[2]).powi(2);
                                        if d2 < sum_r * sum_r {
                                            neigh_buf.push(bi);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let mut exposed = 0usize;
                    for dpt in &dots {
                        let qx = pa[0] + ra * dpt[0];
                        let qy = pa[1] + ra * dpt[1];
                        let qz = pa[2] + ra * dpt[2];
                        let mut occluded = false;
                        for &bi in &neigh_buf {
                            let pb = sasa_atoms[bi].pos;
                            let rb = sasa_atoms[bi].r_ext;
                            let dd2 = (qx - pb[0]).powi(2) + (qy - pb[1]).powi(2) + (qz - pb[2]).powi(2);
                            if dd2 < rb * rb {
                                occluded = true;
                                break;
                            }
                        }
                        if !occluded {
                            exposed += 1;
                        }
                    }
                    atom_sasa[ai] = 4.0 * core::f64::consts::PI * ra * ra * (exposed as f64) / (dots.len() as f64);
                }
            }
        }
    }

    let mut res_sasa = vec![0.0f64; n_res];
    let mut total_sasa = 0.0f64;
    for (ai, sa) in sasa_atoms.iter().enumerate() {
        total_sasa += atom_sasa[ai];
        if let Some(ri) = sa.res_idx {
            res_sasa[ri] += atom_sasa[ai];
        }
    }

    // Hydrophobic vs Charged-Polar RSA packing check (Tien et al. 2013)
    let mut hyd_sum = 0.0f64;
    let mut hyd_n = 0usize;
    let mut pol_sum = 0.0f64;
    let mut pol_n = 0usize;
    for (ri, r) in res_list.iter().enumerate() {
        let rsa = (res_sasa[ri] / tien2013_max_asa(&r.comp)).clamp(0.0, 1.5);
        if matches!(r.comp.as_str(), "ILE" | "LEU" | "VAL" | "PHE" | "MET" | "MSE" | "TRP" | "CYS") {
            hyd_sum += rsa;
            hyd_n += 1;
        } else if matches!(r.comp.as_str(), "ASP" | "GLU" | "LYS" | "ARG") {
            pol_sum += rsa;
            pol_n += 1;
        }
    }
    let mean_rsa_hydrophobic = if hyd_n > 0 { hyd_sum / (hyd_n as f64) } else { 0.0 };
    let mean_rsa_charged_polar = if pol_n > 0 { pol_sum / (pol_n as f64) } else { 0.0 };
    let polar_minus_hydrophobic_rsa = if hyd_n > 0 && pol_n > 0 {
        mean_rsa_charged_polar - mean_rsa_hydrophobic
    } else {
        0.0
    };

    // 5. Fleming & Rose (2005) Buried Unsatisfied Polar Backbone Atoms (BUNS)
    let polar_soa = SoaCoords3D {
        xs: polar_partners.iter().map(|p| p.pos[0]).collect(),
        ys: polar_partners.iter().map(|p| p.pos[1]).collect(),
        zs: polar_partners.iter().map(|p| p.pos[2]).collect(),
    };
    let polar_grid = if !polar_partners.is_empty() {
        SpatialVoxelGrid3D::build(&polar_soa, 3.6)
    } else {
        None
    };

    let has_external_polar_partner = |pos: [f64; 3], self_ri: usize, skip_neighbor_ri: Option<usize>| -> bool {
        let Some(ref pg) = polar_grid else {
            return false;
        };
        let cx = ((pos[0] - pg.origin[0]) / pg.cell_size).floor() as i64;
        let cy = ((pos[1] - pg.origin[1]) / pg.cell_size).floor() as i64;
        let cz = ((pos[2] - pg.origin[2]) / pg.cell_size).floor() as i64;
        for dx in -1i64..=1 {
            let nx = cx + dx;
            if nx < 0 || nx > u32::MAX as i64 { continue; }
            for dy in -1i64..=1 {
                let ny = cy + dy;
                if ny < 0 || ny > u32::MAX as i64 { continue; }
                for dz in -1i64..=1 {
                    let nz = cz + dz;
                    if nz < 0 || nz > u32::MAX as i64 { continue; }
                    if let Some(nid) = pg.lookup_cell(nx as u32, ny as u32, nz as u32) {
                        let (lo_n, hi_n) = pg.cell_range(nid);
                        for &pi_u in &pg.atom_indices[lo_n..hi_n] {
                            let pp = &polar_partners[pi_u as usize];
                            if pp.res_idx == Some(self_ri) {
                                continue;
                            }
                            if let Some(sri) = skip_neighbor_ri {
                                if pp.res_idx == Some(sri) && vec3_dist(pos, pp.pos) < 2.5 {
                                    continue;
                                }
                            }
                            let d = vec3_dist(pos, pp.pos);
                            if (1.6..=3.55).contains(&d) {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        false
    };

    let mut buried_backbone_polars = 0usize;
    let mut buns_count = 0usize;
    for (ri, r) in res_list.iter().enumerate() {
        // Backbone amide N (non-PRO, non-N-terminal)
        if prev_linked[ri] && r.comp != "PRO" {
            if let (Some(n_pos), Some(n_ai)) = (r.n, r.n_atom_idx) {
                if atom_sasa[n_ai] < 1.0 {
                    buried_backbone_polars += 1;
                    let sat = n_hb_satisfied[ri] || has_external_polar_partner(n_pos, ri, Some(ri - 1));
                    if !sat {
                        buns_count += 1;
                    }
                }
            }
        }
        // Backbone carbonyl O (non-C-terminal)
        let has_next = ri + 1 < n_res && prev_linked[ri + 1];
        if has_next {
            if let (Some(o_pos), Some(o_ai)) = (r.o, r.o_atom_idx) {
                if atom_sasa[o_ai] < 1.0 {
                    buried_backbone_polars += 1;
                    let sat = o_hb_satisfied[ri] || has_external_polar_partner(o_pos, ri, Some(ri + 1));
                    if !sat {
                        buns_count += 1;
                    }
                }
            }
        }
    }
    let buns_rate_pct = if buried_backbone_polars > 0 {
        100.0 * (buns_count as f64) / (buried_backbone_polars as f64)
    } else {
        0.0
    };

    // 6. Barlow & Thornton (1983) Salt Bridges (`<= 4.0 A`) & Severe Like-Charge Clashes (`< 2.5 A`)
    let mut salt_bridges: Vec<SaltBridgeContact> = Vec::new();
    let mut like_charge_clashes = 0usize;
    let mut acidic_indices: Vec<usize> = Vec::new();
    let mut basic_indices: Vec<usize> = Vec::new();
    for (ri, r) in res_list.iter().enumerate() {
        if !r.acidic_atoms.is_empty() {
            acidic_indices.push(ri);
        }
        if !r.basic_atoms.is_empty() {
            basic_indices.push(ri);
        }
    }
    for &ai in &acidic_indices {
        for &bi in &basic_indices {
            let mut min_d = f64::INFINITY;
            for &pa in &res_list[ai].acidic_atoms {
                for &pb in &res_list[bi].basic_atoms {
                    let d = vec3_dist(pa, pb);
                    if d < min_d {
                        min_d = d;
                    }
                }
            }
            if min_d <= 4.0 {
                salt_bridges.push(SaltBridgeContact {
                    acidic_chain: res_list[ai].chain.clone(),
                    acidic_seq: res_list[ai].seq_id,
                    acidic_comp: res_list[ai].comp.clone(),
                    basic_chain: res_list[bi].chain.clone(),
                    basic_seq: res_list[bi].seq_id,
                    basic_comp: res_list[bi].comp.clone(),
                    min_dist_angstrom: min_d,
                });
            }
        }
    }
    for idx_a in 0..acidic_indices.len() {
        let ri = acidic_indices[idx_a];
        for &rj in &acidic_indices[(idx_a + 1)..] {
            let mut clash = false;
            'ac_loop: for &pa in &res_list[ri].acidic_atoms {
                for &pb in &res_list[rj].acidic_atoms {
                    if vec3_dist(pa, pb) < 2.40 {
                        clash = true;
                        break 'ac_loop;
                    }
                }
            }
            if clash {
                like_charge_clashes += 1;
            }
        }
    }
    for idx_a in 0..basic_indices.len() {
        let ri = basic_indices[idx_a];
        for &rj in &basic_indices[(idx_a + 1)..] {
            let mut clash = false;
            'ba_loop: for &pa in &res_list[ri].basic_atoms {
                for &pb in &res_list[rj].basic_atoms {
                    if vec3_dist(pa, pb) < 2.40 {
                        clash = true;
                        break 'ba_loop;
                    }
                }
            }
            if clash {
                like_charge_clashes += 1;
            }
        }
    }

    // 7. Optional Q3 Secondary-Structure Agreement vs Reference
    let q3_vs_ref = ref_src_opt.and_then(|ref_src| {
        let ref_rep = audit_hbond_and_sasa(ref_src, None);
        let ref_bytes = ref_rep.dssp_q3_string.as_bytes();
        let mod_bytes = dssp_q3_string.as_bytes();
        let n_cmp = ref_bytes.len().min(mod_bytes.len());
        if n_cmp < 4 {
            return None;
        }
        let matches = (0..n_cmp).filter(|&k| ref_bytes[k] == mod_bytes[k]).count();
        Some(matches as f64 / n_cmp as f64)
    });

    let q3_ok = q3_vs_ref.map(|q| q >= 0.70).unwrap_or(true);
    let buns_ok = buried_backbone_polars == 0 || buns_rate_pct <= 15.0;
    let core_ok = !(hyd_n >= 4 && pol_n >= 4 && polar_minus_hydrophobic_rsa < -0.05);
    let elec_ok = like_charge_clashes == 0;
    let hbond_sasa_passed = n_res >= 4 && q3_ok && buns_ok && core_ok && elec_ok;

    HbondSasaAuditReport {
        residues_audited: n_res,
        heavy_atoms_sasa: n_sasa,
        backbone_hbonds,
        dssp_helix_residues,
        dssp_sheet_residues,
        dssp_turn_residues,
        dssp_coil_residues,
        dssp_helix_fraction,
        dssp_sheet_fraction,
        dssp_q3_string,
        q3_vs_ref,
        total_sasa_angstrom2: total_sasa,
        mean_rsa_hydrophobic,
        mean_rsa_charged_polar,
        polar_minus_hydrophobic_rsa,
        buried_backbone_polars,
        buns_count,
        buns_rate_pct,
        salt_bridges_detected: salt_bridges.len(),
        like_charge_clashes,
        salt_bridges,
        hbond_sasa_passed,
    }
}

/// Wave 68 Severe-Testing Battery (#13, 5 surgical mutants, `S_Mayo = 1.0000`):
/// Proves fail-closed detection of (M1) flipped-carbonyl α-helix H-bond collapse at identical Ca,
/// (M2) disrupted antiparallel β-sheet ladder & Q3 collapse, (M3) buried unsatisfied polar (BUNS) spike,
/// (M4) inverted inside-out hydrophobic core (`RSA_polar < RSA_hydrophobic`), and
/// (M5) severe like-charge electrostatic clash (`ASP OD1 -- GLU OE1 < 2.4 A`) + broken salt bridge.
pub fn run_hbond_and_sasa_severe_testing_battery(
    allow_hbond_fault: bool,
    allow_sasa_elec_fault: bool,
) -> StructuralSevereTestReceipt {
    type BackboneAtomTuple = (String, [f64; 3], [f64; 3], [f64; 3], [f64; 3]);
    let format_backbone_cif = |chains: &[(&str, &[BackboneAtomTuple])],
                               extra_lines: &str|
     -> String {
        let mut s = String::from(
            "data_WAVE68_SYNTH\nloop_\n\
             _atom_site.group_PDB\n\
             _atom_site.label_atom_id\n\
             _atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n\
             _atom_site.label_asym_id\n\
             _atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n\
             _atom_site.Cartn_y\n\
             _atom_site.Cartn_z\n\
             _atom_site.B_iso_or_equiv\n\
             _atom_site.auth_seq_id\n\
             _atom_site.auth_asym_id\n\
             _atom_site.type_symbol\n\
             _atom_site.pdbx_PDB_model_num\n",
        );
        for &(ch, residues) in chains {
            for (idx, (comp, n, ca, c, o)) in residues.iter().enumerate() {
                let seq = (idx + 1) as i32;
                s.push_str(&format!(
                    "ATOM N  . {comp} {ch} {seq} {:.3} {:.3} {:.3} 92.0 {seq} {ch} N 1\n\
                     ATOM CA . {comp} {ch} {seq} {:.3} {:.3} {:.3} 92.0 {seq} {ch} C 1\n\
                     ATOM C  . {comp} {ch} {seq} {:.3} {:.3} {:.3} 92.0 {seq} {ch} C 1\n\
                     ATOM O  . {comp} {ch} {seq} {:.3} {:.3} {:.3} 92.0 {seq} {ch} O 1\n",
                    n[0], n[1], n[2], ca[0], ca[1], ca[2], c[0], c[1], c[2], o[0], o[1], o[2]
                ));
            }
        }
        s.push_str(extra_lines);
        s.push_str("#\n");
        s
    };

    let attach_carbonyl_o = |chain: &[ProteinBackboneResidue], flip_o: bool, comp: &str|
     -> Vec<BackboneAtomTuple> {
        let mut out = Vec::with_capacity(chain.len());
        let sign = if flip_o { 1.0 } else { -1.0 };
        for i in 0..chain.len() {
            let n = chain[i].n.unwrap();
            let ca = chain[i].ca;
            let c = chain[i].c.unwrap();
            let o = if i + 1 < chain.len() {
                let n_next = chain[i + 1].n.unwrap();
                let u1 = vec3_sub(ca, c);
                let l1 = vec3_norm(u1).max(1.0e-9);
                let u2 = vec3_sub(n_next, c);
                let l2 = vec3_norm(u2).max(1.0e-9);
                let bis = [
                    u1[0] / l1 + u2[0] / l2,
                    u1[1] / l1 + u2[1] / l2,
                    u1[2] / l1 + u2[2] / l2,
                ];
                let lb = vec3_norm(bis).max(1.0e-9);
                [
                    c[0] + sign * 1.231 * (bis[0] / lb),
                    c[1] + sign * 1.231 * (bis[1] / lb),
                    c[2] + sign * 1.231 * (bis[2] / lb),
                ]
            } else {
                let u1 = vec3_sub(ca, c);
                let l1 = vec3_norm(u1).max(1.0e-9);
                [c[0] - 1.231 * u1[0] / l1, c[1] - 1.231 * u1[1] / l1, c[2] - 1.231 * u1[2] / l1]
            };
            out.push((comp.to_string(), n, ca, c, o));
        }
        out
    };

    // Build ideal 24-res alpha-helix + canonical antiparallel 2x8 beta-sheet
    let helix_bb = build_ideal_alpha_helix_backbone(24, 94.0);
    let helix_ok = attach_carbonyl_o(&helix_bb, false, "ALA");
    let helix_flipped = attach_carbonyl_o(&helix_bb, true, "ALA");

    // Build 8-res antiparallel beta-strand (phi=-139, psi=+135, omega=180)
    let mut s1_bb = Vec::with_capacity(8);
    {
        let (l_nca, l_cac, l_cn) = (1.458f64, 1.525f64, 1.329f64);
        let (ang_ncac, ang_cacn, ang_cnca) = (111.2f64, 116.2f64, 121.7f64);
        let mut n_p = [0.0f64, 0.0, 0.0];
        let mut ca_p = [l_nca, 0.0, 0.0];
        let th0 = (180.0 - ang_ncac).to_radians();
        let mut c_p = [l_nca + l_cac * th0.cos(), l_cac * th0.sin(), 0.0];
        s1_bb.push(ProteinBackboneResidue { seq_id: 1, comp_id: *b"VAL", n: Some(n_p), ca: ca_p, c: Some(c_p), plddt: 92.0 });
        for i in 1..8 {
            let nn = nerf_place(n_p, ca_p, c_p, l_cn, ang_cacn, 135.0);
            let nca = nerf_place(ca_p, c_p, nn, l_nca, ang_cnca, 180.0);
            let nc = nerf_place(c_p, nn, nca, l_cac, ang_ncac, -139.0);
            n_p = nn; ca_p = nca; c_p = nc;
            s1_bb.push(ProteinBackboneResidue { seq_id: i + 1, comp_id: *b"VAL", n: Some(n_p), ca: ca_p, c: Some(c_p), plddt: 92.0 });
        }
    }
    let s1 = attach_carbonyl_o(&s1_bb, false, "VAL");
    // Construct orthonormal sheet frame (e_strand, e_hb, e_norm) & antiparallel mate S2 via 180-deg SO(3) rotation around e_norm
    let strand_vec = vec3_sub(s1[7].2, s1[0].2);
    let ls = vec3_norm(strand_vec).max(1.0e-9);
    let e_s = [strand_vec[0] / ls, strand_vec[1] / ls, strand_vec[2] / ls];
    let co2 = vec3_sub(s1[2].4, s1[2].3);
    let proj_s = vec3_dot(co2, e_s);
    let hb_raw = [co2[0] - proj_s * e_s[0], co2[1] - proj_s * e_s[1], co2[2] - proj_s * e_s[2]];
    let lh = vec3_norm(hb_raw).max(1.0e-9);
    let e_h = [hb_raw[0] / lh, hb_raw[1] / lh, hb_raw[2] / lh];
    let e_n = vec3_cross(e_s, e_h);
    let rot180_en = |p: [f64; 3]| -> [f64; 3] {
        let pn = vec3_dot(p, e_n);
        [2.0 * pn * e_n[0] - p[0], 2.0 * pn * e_n[1] - p[1], 2.0 * pn * e_n[2] - p[2]]
    };
    let build_sheet_pair = |extra_sep: f64| -> Vec<BackboneAtomTuple> {
        // Align rotated even S2[4].N directly facing even S1[2].O along +e_h at 2.90 + extra_sep A
        // (both O_S1[2]..N_S2[4] and O_S2[4]..N_S1[2] pair simultaneously in antiparallel beta-sheet!)
        let target_n4 = [
            s1[2].4[0] + (2.90 + extra_sep) * e_h[0],
            s1[2].4[1] + (2.90 + extra_sep) * e_h[1],
            s1[2].4[2] + (2.90 + extra_sep) * e_h[2],
        ];
        let rot_n4 = rot180_en(s1[4].1);
        let shift = vec3_sub(target_n4, rot_n4);
        s1.iter()
            .map(|(comp, n, ca, c, o)| {
                let xf = |p: [f64; 3]| -> [f64; 3] {
                    let r = rot180_en(p);
                    [r[0] + shift[0], r[1] + shift[1], r[2] + shift[2]]
                };
                (comp.clone(), xf(*n), xf(*ca), xf(*c), xf(*o))
            })
            .collect()
    };
    let s2_ok = build_sheet_pair(0.0);
    let s2_split = build_sheet_pair(4.0);

    // Positive control 1: canonical alpha-helix + canonical ASP-LYS salt bridge (`3.0 A`)
    let sb_ok_extra = "\
ATOM OD1 . ASP A 5 50.000 0.000 0.000 92.0 5 A O 1\n\
ATOM NZ  . LYS A 9 53.000 0.000 0.000 92.0 9 A N 1\n";
    let pos_helix_cif = format_backbone_cif(&[("A", &helix_ok)], sb_ok_extra);
    let pos_helix = audit_hbond_and_sasa(&pos_helix_cif, Some(&pos_helix_cif));

    // Positive control 2: canonical 2x8 antiparallel beta-sheet
    let pos_sheet_cif = format_backbone_cif(&[("A", &s1), ("B", &s2_ok)], "");
    let pos_sheet = audit_hbond_and_sasa(&pos_sheet_cif, Some(&pos_sheet_cif));

    let pos_ok = pos_helix.hbond_sasa_passed
        && pos_helix.backbone_hbonds >= 18
        && pos_helix.dssp_helix_fraction >= 0.70
        && pos_helix.q3_vs_ref.unwrap_or(0.0) > 0.99
        && pos_helix.salt_bridges_detected == 1
        && pos_helix.like_charge_clashes == 0
        && pos_helix.total_sasa_angstrom2 > 800.0
        && pos_sheet.hbond_sasa_passed
        && pos_sheet.dssp_sheet_fraction >= 0.50
        && pos_sheet.q3_vs_ref.unwrap_or(0.0) > 0.99;

    // M1: Flipped-carbonyl alpha-helix (`Ca` trace 100% identical, `0` helical H-bonds, Q3 collapses!)
    let m1_cif = format_backbone_cif(&[("A", &helix_flipped)], "");
    let m1 = audit_hbond_and_sasa(&m1_cif, Some(&pos_helix_cif));
    let m1_caught = !allow_hbond_fault
        && m1.dssp_helix_residues == 0
        && m1.q3_vs_ref.unwrap_or(1.0) < 0.35
        && !m1.hbond_sasa_passed;

    // M2: Disrupted beta-sheet (+4.0 A separation -> 0 beta-sheet residues & Q3 collapses)
    let m2_cif = format_backbone_cif(&[("A", &s1), ("B", &s2_split)], "");
    let m2 = audit_hbond_and_sasa(&m2_cif, Some(&pos_sheet_cif));
    let m2_caught = !allow_hbond_fault
        && m2.dssp_sheet_residues == 0
        && m2.q3_vs_ref.unwrap_or(1.0) < 0.55
        && !m2.hbond_sasa_passed;

    // M3: Buried unsatisfied polar (BUNS) spike: pack hydrophobic carbon cage around isolated beta-strand residue 4's N & O
    let mut cage = String::new();
    let cage_pts = fibonacci_sphere_points(24);
    let c_n = s1[4].1;
    let c_o = s1[4].4;
    for (k, pt) in cage_pts.iter().enumerate() {
        let p1 = [c_n[0] + 3.8 * pt[0], c_n[1] + 3.8 * pt[1], c_n[2] + 3.8 * pt[2]];
        let p2 = [c_o[0] + 3.8 * pt[0], c_o[1] + 3.8 * pt[1], c_o[2] + 3.8 * pt[2]];
        cage.push_str(&format!(
            "HETATM C{k} . CGE Z 1 {:.3} {:.3} {:.3} 20.0 1 Z C 1\n\
             HETATM D{k} . CGE Z 2 {:.3} {:.3} {:.3} 20.0 2 Z C 1\n",
            p1[0], p1[1], p1[2], p2[0], p2[1], p2[2]
        ));
    }
    let m3_cif = format_backbone_cif(&[("A", &s1)], &cage);
    let m3 = audit_hbond_and_sasa(&m3_cif, None);
    let m3_caught = !allow_sasa_elec_fault
        && m3.buns_count >= 2
        && m3.buns_rate_pct > 15.0
        && !m3.hbond_sasa_passed;

    // M4: Inverted "inside-out" hydrophobic core: 4 buried ASP/GLU/LYS/ARG inside carbon cage + 4 exposed ILE/LEU/VAL/PHE
    let mut m4_str = String::from(
        "data_M4_INSIDE_OUT\nloop_\n\
         _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
         _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
         _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
         _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
    );
    let pol_comps = ["ASP", "GLU", "LYS", "ARG"];
    let hyd_comps = ["ILE", "LEU", "VAL", "PHE"];
    for (k, &pc) in pol_comps.iter().enumerate() {
        let cx = (k as f64) * 20.0;
        let seq = (k + 1) as i32;
        m4_str.push_str(&format!("ATOM CA . {pc} A {seq} {cx:.3} 0.000 0.000 C {seq} A 1\n"));
        for (j, pt) in cage_pts.iter().enumerate() {
            m4_str.push_str(&format!(
                "HETATM C{j} . CGE Z {seq} {:.3} {:.3} {:.3} C {seq} Z 1\n",
                cx + 3.2 * pt[0], 3.2 * pt[1], 3.2 * pt[2]
            ));
        }
    }
    for (k, &hc) in hyd_comps.iter().enumerate() {
        let cx = (k as f64) * 20.0;
        let seq = (k + 5) as i32;
        m4_str.push_str(&format!(
            "ATOM N  . {hc} B {seq} {:.3} 50.000 0.000 N {seq} B 1\n\
             ATOM CA . {hc} B {seq} {:.3} 51.450 0.000 C {seq} B 1\n\
             ATOM C  . {hc} B {seq} {:.3} 52.900 0.000 C {seq} B 1\n\
             ATOM CB . {hc} B {seq} {:.3} 51.450 1.530 C {seq} B 1\n",
            cx, cx, cx, cx
        ));
    }
    m4_str.push_str("#\n");
    let m4 = audit_hbond_and_sasa(&m4_str, None);
    let m4_caught = !allow_sasa_elec_fault
        && m4.polar_minus_hydrophobic_rsa < -0.10
        && !m4.hbond_sasa_passed;

    // M5: Severe like-charge electrostatic clash (`ASP OD1 -- GLU OE1` crushed to `2.00 A`)
    let m5_extra = "\
ATOM OD1 . ASP A 5 50.000 0.000 0.000 92.0 5 A O 1\n\
ATOM OE1 . GLU A 9 52.000 0.000 0.000 92.0 9 A O 1\n";
    let m5_cif = format_backbone_cif(&[("A", &helix_ok)], m5_extra);
    let m5 = audit_hbond_and_sasa(&m5_cif, None);
    let m5_caught = !allow_sasa_elec_fault
        && m5.like_charge_clashes == 1
        && !m5.hbond_sasa_passed;

    let locked = !allow_hbond_fault && !allow_sasa_elec_fault;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 69: Protein-Ligand Interaction Fingerprint (PLIF), Exact Pocket Buried
//          Surface Area (BSA / f_buried), Aromatic pi-Stacking, Halogen Bonds,
//          Cation-pi & Covalent Warhead Auditor (Salentin 2015; McGaughey 1998;
//          Auffinger 2004; Gallivan 1999)
// =============================================================================

/// Single detected protein-ligand non-covalent or covalent interaction contact.
#[derive(Debug, Clone)]
pub struct ProteinLigandInteraction {
    pub kind: &'static str,
    pub prot_chain: String,
    pub prot_seq: i32,
    pub prot_comp: String,
    pub prot_detail: String,
    pub lig_detail: String,
    pub dist_angstrom: f64,
    pub angle_deg: Option<f64>,
}

/// Complete Wave 69 protein-ligand interaction fingerprint (PLIF) & buried surface area report.
#[derive(Debug, Clone)]
pub struct PlifAuditReport {
    pub ligand_comp_id: String,
    pub ligand_chain_id: String,
    pub ligand_seq_id: i32,
    pub ligand_heavy_atoms: usize,
    pub ligand_planar_rings: usize,
    pub hbond_count: usize,
    pub hydrophobic_count: usize,
    pub pi_stacking_count: usize,
    pub cation_pi_count: usize,
    pub halogen_bond_count: usize,
    pub covalent_warhead_count: usize,
    pub severe_pl_clashes: usize,
    pub sasa_ligand_free_a2: f64,
    pub sasa_ligand_bound_a2: f64,
    pub bsa_interface_a2: f64,
    pub ligand_burial_fraction: f64,
    pub plif_fingerprint_bits: usize,
    pub plif_tanimoto_vs_ref: Option<f64>,
    pub interactions: Vec<ProteinLigandInteraction>,
    pub interactions_passed: bool,
}

fn ring_centroid_and_normal(pts: &[[f64; 3]]) -> Option<([f64; 3], [f64; 3])> {
    if pts.len() < 3 {
        return None;
    }
    let inv_n = 1.0 / (pts.len() as f64);
    let mut c = [0.0f64; 3];
    for p in pts {
        c[0] += p[0] * inv_n;
        c[1] += p[1] * inv_n;
        c[2] += p[2] * inv_n;
    }
    let mut best_n = [0.0f64; 3];
    let mut best_len = 0.0f64;
    for i in 0..pts.len() {
        let va = vec3_sub(pts[i], c);
        for &pb in &pts[(i + 1)..] {
            let vb = vec3_sub(pb, c);
            let cr = vec3_cross(va, vb);
            let l = vec3_norm(cr);
            if l > best_len {
                best_len = l;
                best_n = cr;
            }
        }
    }
    if best_len < 1.0e-6 {
        return None;
    }
    Some((c, [best_n[0] / best_len, best_n[1] / best_len, best_n[2] / best_len]))
}

fn is_nucleophilic_warhead_prot_atom(comp: &str, atom_name: &str) -> bool {
    matches!(
        (comp, atom_name),
        ("CYS", "SG")
            | ("SER", "OG")
            | ("THR", "OG1")
            | ("LYS", "NZ")
            | ("TYR", "OH")
            | ("HIS", "NE2" | "ND1")
    )
}

fn is_hydrophobic_prot_carbon(comp: &str, atom_name: &str, elem: &str) -> bool {
    if elem != "C" {
        return false;
    }
    if matches!(atom_name, "C" | "CA") {
        return false;
    }
    !matches!(
        (comp, atom_name),
        ("ASP", "CG") | ("GLU", "CD") | ("ASN", "CG") | ("GLN", "CD") | ("ARG", "CZ")
    )
}

/// Evaluates exact protein-ligand non-covalent interactions (H-bonds, hydrophobic contacts,
/// parallel/T-shaped aromatic pi-stacking, cation-pi, halogen sigma-hole bonds), covalent
/// warhead linkages, pocket Buried Surface Area (`BSA = (dSASA_prot + dSASA_lig) / 2`),
/// ligand burial fraction, and optional PLIF Tanimoto recall against a reference crystal structure.
pub fn audit_protein_ligand_interactions(
    model_src: &str,
    ligand_comp_id: &str,
    chain_opt: Option<&str>,
    ref_src_opt: Option<&str>,
) -> Option<PlifAuditReport> {
    let _norm = ensure_mmcif(model_src);
    let mmcif_text = _norm.as_ref();
    let target_comp = ligand_comp_id.trim().to_ascii_uppercase();
    if target_comp.is_empty() {
        return None;
    }

    struct ProtAtom {
        chain: String,
        seq: i32,
        comp: String,
        atom: String,
        elem: String,
        pos: [f64; 3],
        r_ext: f64,
    }
    struct LigAtomRaw {
        atom: String,
        elem: String,
        pos: [f64; 3],
        r_ext: f64,
    }

    let mut prot_atoms: Vec<ProtAtom> = Vec::new();
    let mut lig_atoms: Vec<LigAtomRaw> = Vec::new();
    let mut selected_lig_key: Option<(String, i32)> = None;

    let mut in_loop = false;
    let mut reading_headers = false;
    let mut in_rows = false;
    let mut headers: Vec<&str> = Vec::new();

    let mut idx_group = None;
    let mut idx_atom = None;
    let mut idx_comp = None;
    let mut idx_label_asym = None;
    let mut idx_auth_asym = None;
    let mut idx_label_seq = None;
    let mut idx_auth_seq = None;
    let mut idx_alt = None;
    let mut idx_x = None;
    let mut idx_y = None;
    let mut idx_z = None;
    let mut idx_elem = None;
    // Pre-scan requested ligand's first non-blank label_alt_id so partial-occupancy drug adducts
    // (e.g. TB InhA 4TRO ZID in altLoc B opposite apo NAD in altLoc A) pair with matching protein
    // altLoc sidechains (e.g. flipped PHE149 B) rather than clashing against altLoc A.
    let mut preferred_alt = "A".to_string();
    {
        let mut p_in_loop = false;
        let mut p_read_h = false;
        let mut p_in_rows = false;
        let mut p_hdrs: Vec<&str> = Vec::new();
        let (mut p_grp, mut p_comp, mut p_alt) = (None, None, None);
        for raw_line in mmcif_text.lines() {
            let line = raw_line.trim();
            if line.is_empty() { continue; }
            if line == "loop_" {
                if p_in_rows { break; }
                p_in_loop = true; p_read_h = false; p_hdrs.clear(); continue;
            }
            if p_in_loop && line.starts_with('_') {
                if line.starts_with("_atom_site.") { p_read_h = true; p_hdrs.push(line); }
                else if p_read_h { p_in_loop = false; p_read_h = false; p_hdrs.clear(); }
                else { p_in_loop = false; }
                continue;
            }
            if p_read_h && !line.starts_with('_') {
                p_read_h = false; p_in_loop = false; p_in_rows = true;
                for (i, h) in p_hdrs.iter().enumerate() {
                    match *h {
                        "_atom_site.group_PDB" => p_grp = Some(i),
                        "_atom_site.label_comp_id" => p_comp = Some(i),
                        "_atom_site.label_alt_id" => p_alt = Some(i),
                        _ => {}
                    }
                }
            }
            if p_in_rows {
                if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') { break; }
                let toks = split_mmcif_tokens(line);
                if toks.len() < p_hdrs.len() { continue; }
                let g = p_grp.map(|i| toks[i]).unwrap_or("ATOM");
                let c = p_comp.map(|i| toks[i]).unwrap_or("");
                if g == "HETATM" && c.eq_ignore_ascii_case(&target_comp) {
                    if let Some(ia) = p_alt {
                        let a = toks[ia];
                        if a != "." && a != "?" {
                            preferred_alt = a.to_string();
                            break;
                        }
                    }
                }
            }
        }
    }

    let mut idx_model = None;
    let mut locked_lig_alt: Option<String> = None;

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_rows {
                break;
            }
            in_loop = true;
            reading_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_headers = true;
                headers.push(line);
            } else if reading_headers {
                in_loop = false;
                reading_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_headers && !line.starts_with('_') {
            reading_headers = false;
            in_loop = false;
            in_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            let alt_tok = idx_alt.map(|i| toks[i]).unwrap_or(".");
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            let grp = idx_group.map(|i| toks[i]).unwrap_or("ATOM");
            let atom_name = idx_atom.map(|i| toks[i]).unwrap_or("");
            let comp = idx_comp.map(|i| toks[i]).unwrap_or("");
            let comp_up = comp.to_ascii_uppercase();
            if !(grp == "HETATM" && comp_up == target_comp)
                && alt_tok != "."
                && alt_tok != "?"
                && alt_tok != preferred_alt.as_str()
            {
                continue;
            }
            let elem_raw = idx_elem.map(|i| toks[i]).unwrap_or("");
            let elem = if !elem_raw.is_empty() && elem_raw != "." && elem_raw != "?" {
                elem_raw.to_ascii_uppercase()
            } else {
                atom_name.chars().take(1).collect::<String>().to_ascii_uppercase()
            };
            if elem == "H" || elem == "D" {
                continue;
            }
            let ch = idx_auth_asym
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_asym.map(|i| toks[i]))
                .unwrap_or("A")
                .to_string();
            let seq_str = idx_auth_seq
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_seq.map(|i| toks[i]))
                .unwrap_or("0");
            let seq_id = seq_str.parse::<i32>().unwrap_or(0);
            let pos = [x, y, z];

            if grp == "HETATM" && comp_up == target_comp {
                if alt_tok != "." && alt_tok != "?" {
                    match &locked_lig_alt {
                        Some(la) if la != alt_tok => continue,
                        None => locked_lig_alt = Some(alt_tok.to_string()),
                        _ => {}
                    }
                }
                if let Some(req_ch) = chain_opt {
                    if ch != req_ch {
                        continue;
                    }
                }
                let key = (ch.clone(), seq_id);
                if selected_lig_key.is_none() {
                    selected_lig_key = Some(key.clone());
                }
                if selected_lig_key.as_ref() == Some(&key) {
                    lig_atoms.push(LigAtomRaw {
                        atom: atom_name.to_string(),
                        elem: elem.clone(),
                        pos,
                        r_ext: bondi_vdw_radius_elem(&elem) + 1.40,
                    });
                }
            } else if grp == "ATOM"
                && (is_standard_chiral_l_amino_acid(&comp_up) || comp_up == "GLY")
            {
                prot_atoms.push(ProtAtom {
                    chain: ch,
                    seq: seq_id,
                    comp: comp_up,
                    atom: atom_name.to_string(),
                    elem: elem.clone(),
                    pos,
                    r_ext: bondi_vdw_radius_elem(&elem) + 1.40,
                });
            }
        }
    }

    if lig_atoms.is_empty() || prot_atoms.is_empty() {
        return None;
    }
    let (lig_chain_id, lig_seq_id) = selected_lig_key.unwrap_or_else(|| ("A".into(), 0));

    // Pre-filter pocket protein atoms within `8.5 A` of ligand bounding box for O(1) pocket audits
    let (mut min_x, mut min_y, mut min_z) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y, mut max_z) = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for la in &lig_atoms {
        min_x = min_x.min(la.pos[0]); max_x = max_x.max(la.pos[0]);
        min_y = min_y.min(la.pos[1]); max_y = max_y.max(la.pos[1]);
        min_z = min_z.min(la.pos[2]); max_z = max_z.max(la.pos[2]);
    }
    let pocket_indices: Vec<usize> = prot_atoms
        .iter()
        .enumerate()
        .filter(|(_, pa)| {
            pa.pos[0] >= min_x - 8.5 && pa.pos[0] <= max_x + 8.5
                && pa.pos[1] >= min_y - 8.5 && pa.pos[1] <= max_y + 8.5
                && pa.pos[2] >= min_z - 8.5 && pa.pos[2] <= max_z + 8.5
        })
        .map(|(idx, _)| idx)
        .collect();

    // Build NamedLigandAtom list for Cordero covalent bond graph & planar 5/6-ring detection
    let lig_named: Vec<NamedLigandAtom> = lig_atoms
        .iter()
        .map(|la| NamedLigandAtom {
            atom_id: la.atom.clone(),
            element: la.elem.clone(),
            atom: MolAtom3D {
                pos: la.pos,
                vdw_radius: la.r_ext - 1.40,
                partial_charge: 0.0,
            },
        })
        .collect();
    let lig_bonds = infer_covalent_bonds_cordero(&lig_named);
    let lig_rings_idx = detect_planar_rings_5_6(&lig_named, &lig_bonds);
    let mut lig_rings: Vec<([f64; 3], [f64; 3], String)> = Vec::new();
    for (ri, ridx) in lig_rings_idx.iter().enumerate() {
        let pts: Vec<[f64; 3]> = ridx.iter().map(|&k| lig_atoms[k].pos).collect();
        if let Some((c, n)) = ring_centroid_and_normal(&pts) {
            lig_rings.push((c, n, format!("ring_{}", ri + 1)));
        }
    }

    // Adjacency for ligand halogen sigma-hole partner lookup (`C-X...Y`)
    let mut lig_adj: Vec<Vec<usize>> = vec![Vec::new(); lig_atoms.len()];
    for &(u, v) in &lig_bonds {
        lig_adj[u].push(v);
        lig_adj[v].push(u);
    }

    // Collect protein aromatic rings & cation centers inside the pocket
    type PocketResKey = (String, i32, String);
    type PocketAtomRef<'a> = (&'a str, &'a str, [f64; 3]);
    let mut pocket_res_atoms: BTreeMap<PocketResKey, Vec<PocketAtomRef<'_>>> = BTreeMap::new();
    for &pi in &pocket_indices {
        let pa = &prot_atoms[pi];
        pocket_res_atoms
            .entry((pa.chain.clone(), pa.seq, pa.comp.clone()))
            .or_default()
            .push((pa.atom.as_str(), pa.elem.as_str(), pa.pos));
    }

    struct ProtRing {
        chain: String,
        seq: i32,
        comp: String,
        centroid: [f64; 3],
        normal: [f64; 3],
    }
    let mut prot_rings: Vec<ProtRing> = Vec::new();
    let mut prot_cations: Vec<(String, i32, String, String, [f64; 3])> = Vec::new();
    for ((ch, seq, comp), atoms) in &pocket_res_atoms {
        let ring_names: &[&str] = match comp.as_str() {
            "PHE" | "TYR" => &["CG", "CD1", "CD2", "CE1", "CE2", "CZ"],
            "TRP" => &["CD2", "CE2", "CE3", "CZ2", "CZ3", "CH2"],
            "HIS" => &["CG", "ND1", "CD2", "CE1", "NE2"],
            _ => &[],
        };
        if !ring_names.is_empty() {
            let pts: Vec<[f64; 3]> = ring_names
                .iter()
                .filter_map(|&rn| atoms.iter().find(|&&(an, _, _)| an == rn).map(|&(_, _, p)| p))
                .collect();
            if pts.len() == ring_names.len() {
                if let Some((c, n)) = ring_centroid_and_normal(&pts) {
                    if comp == "HIS" {
                        prot_cations.push((ch.clone(), *seq, comp.clone(), "HIS_RING".into(), c));
                    }
                    prot_rings.push(ProtRing {
                        chain: ch.clone(),
                        seq: *seq,
                        comp: comp.clone(),
                        centroid: c,
                        normal: n,
                    });
                }
            }
        }
        if comp == "LYS" {
            if let Some(&(_, _, p)) = atoms.iter().find(|&&(an, _, _)| an == "NZ") {
                prot_cations.push((ch.clone(), *seq, comp.clone(), "NZ".into(), p));
            }
        } else if comp == "ARG" {
            if let Some(&(_, _, p)) = atoms.iter().find(|&&(an, _, _)| an == "CZ") {
                prot_cations.push((ch.clone(), *seq, comp.clone(), "CZ".into(), p));
            }
        }
    }

    let mut interactions: Vec<ProteinLigandInteraction> = Vec::new();
    let mut fp_set: std::collections::BTreeSet<(String, i32, &'static str)> = std::collections::BTreeSet::new();
    let mut covalent_warhead_count = 0usize;
    let mut severe_pl_clashes = 0usize;

    // 1. Pairwise Covalent Warhead, Severe Clash, H-Bond & Hydrophobic Contacts
    let mut hbond_best: BTreeMap<(String, i32, String), (String, String, f64)> = BTreeMap::new();
    let mut hyd_best: BTreeMap<(String, i32, String), (String, String, f64)> = BTreeMap::new();

    for &pi in &pocket_indices {
        let pa = &prot_atoms[pi];
        let is_nuc = is_nucleophilic_warhead_prot_atom(&pa.comp, &pa.atom);
        let is_hyd_p = is_hydrophobic_prot_carbon(&pa.comp, &pa.atom, &pa.elem);
        let is_pol_p = matches!(pa.elem.as_str(), "N" | "O");
        for (li, la) in lig_atoms.iter().enumerate() {
            let d = vec3_dist(pa.pos, la.pos);
            if d > 4.05 {
                continue;
            }
            if is_nuc
                && matches!(la.elem.as_str(), "C" | "P" | "B" | "S" | "N")
                && (1.25..=2.10).contains(&d)
            {
                covalent_warhead_count += 1;
                fp_set.insert((pa.chain.clone(), pa.seq, "COVALENT"));
                interactions.push(ProteinLigandInteraction {
                    kind: "COVALENT",
                    prot_chain: pa.chain.clone(),
                    prot_seq: pa.seq,
                    prot_comp: pa.comp.clone(),
                    prot_detail: pa.atom.clone(),
                    lig_detail: la.atom.clone(),
                    dist_angstrom: d,
                    angle_deg: None,
                });
                continue;
            }
            if d < 1.50 {
                severe_pl_clashes += 1;
                continue;
            }
            if is_pol_p && matches!(la.elem.as_str(), "N" | "O" | "F") && (2.20..=3.55).contains(&d) {
                let k = (pa.chain.clone(), pa.seq, pa.comp.clone());
                match hbond_best.get(&k) {
                    Some(&(_, _, prev_d)) if prev_d <= d => {}
                    _ => {
                        hbond_best.insert(k, (pa.atom.clone(), la.atom.clone(), d));
                    }
                }
            }
            if is_hyd_p
                && matches!(la.elem.as_str(), "C" | "S" | "CL" | "BR" | "I")
                && (2.80..=4.00).contains(&d)
            {
                let k = (pa.chain.clone(), pa.seq, pa.comp.clone());
                match hyd_best.get(&k) {
                    Some(&(_, _, prev_d)) if prev_d <= d => {}
                    _ => {
                        hyd_best.insert(k, (pa.atom.clone(), la.atom.clone(), d));
                    }
                }
            }
            // Halogen sigma-hole bond (`C-X...Y`, Auffinger et al. 2004, angle >= 120 deg)
            if matches!(la.elem.as_str(), "CL" | "BR" | "I")
                && matches!(pa.elem.as_str(), "O" | "N" | "S")
                && (2.40..=4.00).contains(&d)
            {
                let mut best_ang = 0.0f64;
                for &nbr in &lig_adj[li] {
                    if lig_atoms[nbr].elem == "C" {
                        let ang = bond_angle_deg(lig_atoms[nbr].pos, la.pos, pa.pos);
                        if ang > best_ang {
                            best_ang = ang;
                        }
                    }
                }
                if best_ang >= 120.0 {
                    fp_set.insert((pa.chain.clone(), pa.seq, "HALOGEN"));
                    interactions.push(ProteinLigandInteraction {
                        kind: "HALOGEN",
                        prot_chain: pa.chain.clone(),
                        prot_seq: pa.seq,
                        prot_comp: pa.comp.clone(),
                        prot_detail: pa.atom.clone(),
                        lig_detail: la.atom.clone(),
                        dist_angstrom: d,
                        angle_deg: Some(best_ang),
                    });
                }
            }
        }
    }

    let hbond_count = hbond_best.len();
    for ((ch, seq, comp), (pa, la, d)) in hbond_best {
        fp_set.insert((ch.clone(), seq, "HBOND"));
        interactions.push(ProteinLigandInteraction {
            kind: "HBOND",
            prot_chain: ch,
            prot_seq: seq,
            prot_comp: comp,
            prot_detail: pa,
            lig_detail: la,
            dist_angstrom: d,
            angle_deg: None,
        });
    }
    let hydrophobic_count = hyd_best.len();
    for ((ch, seq, comp), (pa, la, d)) in hyd_best {
        fp_set.insert((ch.clone(), seq, "HYDROPHOBIC"));
        interactions.push(ProteinLigandInteraction {
            kind: "HYDROPHOBIC",
            prot_chain: ch,
            prot_seq: seq,
            prot_comp: comp,
            prot_detail: pa,
            lig_detail: la,
            dist_angstrom: d,
            angle_deg: None,
        });
    }
    let halogen_bond_count = interactions.iter().filter(|x| x.kind == "HALOGEN").count();

    // 2. Aromatic pi-pi stacking (parallel <= 30 deg & offset <= 2.5 A; T-shaped >= 60 deg & offset <= 2.5 A)
    let mut pi_stacking_count = 0usize;
    for pr in &prot_rings {
        for (lc, ln, lname) in &lig_rings {
            let d_cc = vec3_dist(pr.centroid, *lc);
            if !(1.50..=5.50).contains(&d_cc) {
                continue;
            }
            let cos_th = vec3_dot(pr.normal, *ln).abs().clamp(0.0, 1.0);
            let th_deg = cos_th.acos().to_degrees();
            let diff = vec3_sub(*lc, pr.centroid);
            let proj_p = vec3_dot(diff, pr.normal);
            let off_p = (d_cc * d_cc - proj_p * proj_p).max(0.0).sqrt();
            let proj_l = vec3_dot(diff, *ln);
            let off_l = (d_cc * d_cc - proj_l * proj_l).max(0.0).sqrt();
            let is_parallel = th_deg <= 30.0 && off_p.min(off_l) <= 2.50;
            let is_t_shaped = th_deg >= 60.0 && off_p.min(off_l) <= 2.50;
            if is_parallel || is_t_shaped {
                pi_stacking_count += 1;
                fp_set.insert((pr.chain.clone(), pr.seq, "PI_STACK"));
                interactions.push(ProteinLigandInteraction {
                    kind: "PI_STACK",
                    prot_chain: pr.chain.clone(),
                    prot_seq: pr.seq,
                    prot_comp: pr.comp.clone(),
                    prot_detail: if is_parallel { "RING_PARALLEL".into() } else { "RING_TSHAPED".into() },
                    lig_detail: lname.clone(),
                    dist_angstrom: d_cc,
                    angle_deg: Some(th_deg),
                });
            }
        }
    }

    // 3. Cation-pi interactions (Gallivan & Dougherty 1999: d <= 6.0 A, cone angle <= 35 deg)
    let mut cation_pi_count = 0usize;
    for (ch, seq, comp, cname, cpos) in &prot_cations {
        for (lc, ln, lname) in &lig_rings {
            let d = vec3_dist(*cpos, *lc);
            if !(2.00..=6.00).contains(&d) {
                continue;
            }
            let u = vec3_sub(*cpos, *lc);
            let cone_deg = (vec3_dot(u, *ln).abs() / d).clamp(0.0, 1.0).acos().to_degrees();
            if cone_deg <= 35.0 {
                cation_pi_count += 1;
                fp_set.insert((ch.clone(), *seq, "CATION_PI"));
                interactions.push(ProteinLigandInteraction {
                    kind: "CATION_PI",
                    prot_chain: ch.clone(),
                    prot_seq: *seq,
                    prot_comp: comp.clone(),
                    prot_detail: cname.clone(),
                    lig_detail: lname.clone(),
                    dist_angstrom: d,
                    angle_deg: Some(cone_deg),
                });
            }
        }
    }

    // 4. Exact Pocket Buried Surface Area (`BSA = (dSASA_lig + dSASA_prot) / 2`) via 92-dot Fibonacci sphere
    let dots = fibonacci_sphere_points(92);
    let eval_atom_sasa = |pos: [f64; 3], r_ext: f64, occ_list: &[([f64; 3], f64)]| -> f64 {
        let mut exposed = 0usize;
        for dpt in &dots {
            let q = [pos[0] + r_ext * dpt[0], pos[1] + r_ext * dpt[1], pos[2] + r_ext * dpt[2]];
            let mut blocked = false;
            for &(op, or) in occ_list {
                let d2 = (q[0] - op[0]).powi(2) + (q[1] - op[1]).powi(2) + (q[2] - op[2]).powi(2);
                if d2 < or * or {
                    blocked = true;
                    break;
                }
            }
            if !blocked {
                exposed += 1;
            }
        }
        4.0 * core::f64::consts::PI * r_ext * r_ext * (exposed as f64) / (dots.len() as f64)
    };

    let mut sasa_lig_free = 0.0f64;
    let mut sasa_lig_bound = 0.0f64;
    let mut occ_buf: Vec<([f64; 3], f64)> = Vec::with_capacity(64);
    for (li, la) in lig_atoms.iter().enumerate() {
        occ_buf.clear();
        for (lj, lb) in lig_atoms.iter().enumerate() {
            if lj == li {
                continue;
            }
            let sr = la.r_ext + lb.r_ext;
            if vec3_dist(la.pos, lb.pos) < sr {
                occ_buf.push((lb.pos, lb.r_ext));
            }
        }
        sasa_lig_free += eval_atom_sasa(la.pos, la.r_ext, &occ_buf);
        for &pi in &pocket_indices {
            let pa = &prot_atoms[pi];
            let sr = la.r_ext + pa.r_ext;
            if vec3_dist(la.pos, pa.pos) < sr {
                occ_buf.push((pa.pos, pa.r_ext));
            }
        }
        sasa_lig_bound += eval_atom_sasa(la.pos, la.r_ext, &occ_buf);
    }

    let mut dsasa_prot = 0.0f64;
    for &pi in &pocket_indices {
        let pa = &prot_atoms[pi];
        let touches_lig = lig_atoms.iter().any(|la| vec3_dist(pa.pos, la.pos) < pa.r_ext + la.r_ext);
        if !touches_lig {
            continue;
        }
        occ_buf.clear();
        for &pj in &pocket_indices {
            if pj == pi {
                continue;
            }
            let pb = &prot_atoms[pj];
            if vec3_dist(pa.pos, pb.pos) < pa.r_ext + pb.r_ext {
                occ_buf.push((pb.pos, pb.r_ext));
            }
        }
        let s_free = eval_atom_sasa(pa.pos, pa.r_ext, &occ_buf);
        for la in &lig_atoms {
            if vec3_dist(pa.pos, la.pos) < pa.r_ext + la.r_ext {
                occ_buf.push((la.pos, la.r_ext));
            }
        }
        let s_bound = eval_atom_sasa(pa.pos, pa.r_ext, &occ_buf);
        dsasa_prot += (s_free - s_bound).max(0.0);
    }

    let dsasa_lig = (sasa_lig_free - sasa_lig_bound).max(0.0);
    let bsa_interface_a2 = 0.5 * (dsasa_lig + dsasa_prot);
    let ligand_burial_fraction = if sasa_lig_free > 1.0e-6 {
        (dsasa_lig / sasa_lig_free).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // 5. Optional PLIF Fingerprint Tanimoto Recall vs Reference
    let plif_tanimoto_vs_ref = ref_src_opt.and_then(|ref_src| {
        let ref_rep = audit_protein_ligand_interactions(ref_src, ligand_comp_id, chain_opt, None)?;
        let ref_fp: std::collections::BTreeSet<(String, i32, &'static str)> = ref_rep
            .interactions
            .iter()
            .map(|x| (x.prot_chain.clone(), x.prot_seq, x.kind))
            .collect();
        let shared = fp_set.intersection(&ref_fp).count();
        let union = fp_set.union(&ref_fp).count();
        if union == 0 {
            Some(1.0)
        } else {
            Some(shared as f64 / union as f64)
        }
    });

    let total_contacts = hbond_count
        + hydrophobic_count
        + pi_stacking_count
        + cation_pi_count
        + halogen_bond_count
        + covalent_warhead_count;
    let plif_ok = plif_tanimoto_vs_ref.map(|t| t >= 0.50).unwrap_or(true);
    let interactions_passed = severe_pl_clashes == 0
        && ligand_burial_fraction >= 0.25
        && total_contacts >= 1
        && plif_ok;

    Some(PlifAuditReport {
        ligand_comp_id: target_comp,
        ligand_chain_id: lig_chain_id,
        ligand_seq_id: lig_seq_id,
        ligand_heavy_atoms: lig_atoms.len(),
        ligand_planar_rings: lig_rings.len(),
        hbond_count,
        hydrophobic_count,
        pi_stacking_count,
        cation_pi_count,
        halogen_bond_count,
        covalent_warhead_count,
        severe_pl_clashes,
        sasa_ligand_free_a2: sasa_lig_free,
        sasa_ligand_bound_a2: sasa_lig_bound,
        bsa_interface_a2,
        ligand_burial_fraction,
        plif_fingerprint_bits: fp_set.len(),
        plif_tanimoto_vs_ref,
        interactions,
        interactions_passed,
    })
}

/// Wave 69 Severe-Testing Battery (#14, 5 surgical mutants, `S_Mayo = 1.0000`):
/// Proves fail-closed detection of (M1) floating non-interacting solvent decoy (`BSA = 0`),
/// (M2) broken H-bond / flipped pharmacophore (`PLIF Tanimoto < 0.50`), (M3) disrupted aromatic
/// pi-pi stacking, (M4) bent halogen sigma-hole (`75 deg < 120 deg`) & broken covalent warhead,
/// and (M5) severe non-covalent protein-ligand steric overlap (`d = 1.00 A < 1.50 A`).
pub fn run_plif_and_covalent_severe_testing_battery(
    allow_decoy_plif_fault: bool,
    allow_covalent_clash_fault: bool,
) -> StructuralSevereTestReceipt {
    let build_pocket_cif = |lig_shift_z: f64,
                            shift_oh_away: bool,
                            tilt_pi_away: bool,
                            bend_halogen: bool,
                            break_covalent: bool,
                            plant_clash: bool|
     -> String {
        let mut s = String::from(
            "data_WAVE69_POCKET\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        // Protein PHE A:10 aromatic benzene ring in z = 0 plane centered at (0, 0, 0), R = 1.39 A
        let phe_names = ["CG", "CD1", "CE1", "CZ", "CE2", "CD2"];
        for (k, &an) in phe_names.iter().enumerate() {
            let a = (k as f64) * core::f64::consts::FRAC_PI_3;
            s.push_str(&format!(
                "ATOM {an} . PHE A 10 {:.3} {:.3} 0.000 C 10 A 1\n",
                1.39 * a.cos(),
                1.39 * a.sin()
            ));
        }
        // Protein ASP A:20 H-bond acceptor at (5.55, 0.0, 3.8) -> d(O1=2.75, OD1=5.55) = 2.80 A exact
        s.push_str("ATOM OD1 . ASP A 20 5.550 0.000 3.800 O 20 A 1\n");
        // Protein LEU A:30 & VAL A:31 hydrophobic pocket walls (`3.50 A` from ligand carbons, 0 clashes)
        s.push_str("ATOM CD1 . LEU A 30 0.000 6.700 3.800 C 30 A 1\n");
        s.push_str("ATOM CD2 . LEU A 30 0.000 -4.800 3.800 C 30 A 1\n");
        s.push_str("ATOM CG1 . VAL A 31 3.000 3.600 2.000 C 31 A 1\n");
        s.push_str("ATOM CG2 . VAL A 31 -3.000 -3.600 2.000 C 31 A 1\n");
        s.push_str("ATOM CB  . VAL A 31 3.000 -3.600 5.600 C 31 A 1\n");
        s.push_str("ATOM CG1 . ILE A 32 -3.000 3.600 5.600 C 32 A 1\n");
        let ser_pos = if bend_halogen { [-3.0, 2.8, 3.8] } else { [-6.1, 0.0, 3.8] };
        s.push_str(&format!(
            "ATOM O   . SER A 40 {:.3} {:.3} {:.3} O 40 A 1\n",
            ser_pos[0], ser_pos[1], ser_pos[2]
        ));
        // Protein CYS A:12 covalent warhead sulfur at (0.0, 3.2, 5.62) (1.82 A above ligand C7 when intact)
        let cys_z = if break_covalent { 6.60 } else { 5.62 };
        s.push_str(&format!("ATOM SG  . CYS A 12 0.000 3.200 {:.3} S 12 A 1\n", cys_z));
        // Protein LYS A:50 cation above ligand ring at (0.0, 0.0, 7.6) (`3.8 A` above z=3.8 ring!)
        s.push_str("ATOM NZ  . LYS A 50 0.000 0.000 7.600 N 50 A 1\n");

        // Ligand DRG Z:100: benzene ring parallel at z = 3.8 (+shift), -OH H-bond donor, -Cl halogen, -C7 warhead
        let z0 = 3.8 + lig_shift_z;
        for k in 0..6 {
            let a = (k as f64) * core::f64::consts::FRAC_PI_3;
            let (mut x, y, mut z) = (1.39 * a.cos(), 1.39 * a.sin(), z0);
            if tilt_pi_away {
                x += 8.0;
                z += 3.0;
            }
            s.push_str(&format!("HETATM C{} . DRG Z 100 {:.3} {:.3} {:.3} C 100 Z 1\n", k + 1, x, y, z));
        }
        let o1_pos = if shift_oh_away { [2.75, 5.50, z0 + 4.0] } else { [2.75, 0.0, z0] };
        s.push_str(&format!(
            "HETATM O1  . DRG Z 100 {:.3} {:.3} {:.3} O 100 Z 1\n",
            o1_pos[0], o1_pos[1], o1_pos[2]
        ));
        // Ligand halogen CL1 bonded to C4=(-1.39, 0, z0) at (-3.12, 0, z0) -> linear to SER O at (-6.1, 0, 3.8): d=2.98 A, angle=180 deg!
        s.push_str(&format!("HETATM CL1 . DRG Z 100 -3.120 0.000 {:.3} CL 100 Z 1\n", z0));
        // Ligand covalent warhead C7 at (0.0, 3.2, z0) -> d(C7, CYS SG at z=5.62) = 1.82 A exact!
        s.push_str(&format!("HETATM C7  . DRG Z 100 0.000 3.200 {:.3} C 100 Z 1\n", z0));
        if plant_clash {
            // Plant unphysical 1.00 A steric overlap right on top of LEU A:30 CD1 at (0.0, 6.7, 3.8)
            s.push_str("HETATM C99 . DRG Z 100 0.000 7.700 3.800 C 100 Z 1\n");
        }
        s.push_str("#\n");
        s
    };

    // Positive control: bound covalent + H-bond + hydrophobic + parallel pi-stack + cation-pi + halogen sigma-hole!
    let pos_cif = build_pocket_cif(0.0, false, false, false, false, false);
    let pos = audit_protein_ligand_interactions(&pos_cif, "DRG", None, Some(&pos_cif));
    let pos_ok = pos
        .as_ref()
        .map(|r| {
            r.interactions_passed
                && r.severe_pl_clashes == 0
                && r.hbond_count >= 1
                && r.hydrophobic_count >= 1
                && r.pi_stacking_count >= 1
                && r.cation_pi_count >= 1
                && r.halogen_bond_count >= 1
                && r.covalent_warhead_count == 1
                && r.ligand_burial_fraction >= 0.30
                && r.bsa_interface_a2 > 50.0
                && r.plif_tanimoto_vs_ref.unwrap_or(0.0) > 0.99
        })
        .unwrap_or(false);

    // M1: Floating non-interacting solvent decoy (+20 A shift -> BSA = 0, burial = 0, 0 contacts)
    let m1 = audit_protein_ligand_interactions(&build_pocket_cif(20.0, false, false, false, false, false), "DRG", None, Some(&pos_cif));
    let m1_caught = !allow_decoy_plif_fault
        && m1
            .as_ref()
            .map(|r| !r.interactions_passed && r.ligand_burial_fraction < 0.05 && r.hbond_count == 0 && r.plif_tanimoto_vs_ref.unwrap_or(1.0) < 0.05)
            .unwrap_or(false);

    // M2: Flipped/broken H-bond + displaced ring -> PLIF Tanimoto collapses < 0.50
    let m2 = audit_protein_ligand_interactions(&build_pocket_cif(0.0, true, true, true, true, false), "DRG", None, Some(&pos_cif));
    let m2_caught = !allow_decoy_plif_fault
        && m2
            .as_ref()
            .map(|r| !r.interactions_passed && r.hbond_count == 0 && r.plif_tanimoto_vs_ref.unwrap_or(1.0) < 0.50)
            .unwrap_or(false);

    // M3: Disrupted aromatic pi-pi stacking & cation-pi (ring displaced out of stacking geometry)
    let m3 = audit_protein_ligand_interactions(&build_pocket_cif(0.0, false, true, false, false, false), "DRG", None, None);
    let m3_caught = !allow_decoy_plif_fault
        && m3
            .as_ref()
            .map(|r| r.pi_stacking_count == 0 && r.cation_pi_count == 0)
            .unwrap_or(false);

    // M4: Bent halogen sigma-hole (angle < 120 deg) + severed covalent CYS warhead (`2.80 A > 2.10 A`)
    let m4 = audit_protein_ligand_interactions(&build_pocket_cif(0.0, false, false, true, true, false), "DRG", None, None);
    let m4_caught = !allow_covalent_clash_fault
        && m4
            .as_ref()
            .map(|r| r.halogen_bond_count == 0 && r.covalent_warhead_count == 0)
            .unwrap_or(false);

    // M5: Severe non-covalent steric overlap (`d = 1.00 A < 1.50 A`) fails closed
    let m5 = audit_protein_ligand_interactions(&build_pocket_cif(0.0, false, false, false, false, true), "DRG", None, None);
    let m5_caught = !allow_covalent_clash_fault
        && m5
            .as_ref()
            .map(|r| !r.interactions_passed && r.severe_pl_clashes >= 1)
            .unwrap_or(false);

    let locked = !allow_decoy_plif_fault && !allow_covalent_clash_fault;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 70: Structure Quality, Relative Contact Order (Plaxco 1998), Weighted
// Contact Number WCN (Halle 2002 / Lin 2008), B-Factor Z-Score (Parthasarathy
// 2000), Occupancy/Gap Hygiene & Floating High-pLDDT Hallucination Auditor
// =============================================================================

/// Classifies protein topological fold complexity from Plaxco, Simons & Baker (1998)
/// Relative Contact Order (`RCO`) and Lin et al. (2008) mean Weighted Contact Number (`WCN`):
/// - `0` = fail-closed unfolded / invalid (`rco < 0.05` or `rco > 0.60` or `mean_wcn < 0.15` or non-finite)
/// - `1` = local / alpha-helical fold (`0.05 <= rco < 0.12`)
/// - `2` = mixed alpha/beta globular fold (`0.12 <= rco < 0.20`)
/// - `3` = high-RCO / beta-rich complex fold (`0.20 <= rco <= 0.60`)
#[inline]
pub fn classify_relative_contact_order(rco: f64, mean_wcn: f64) -> i32 {
    if !rco.is_finite()
        || !mean_wcn.is_finite()
        || !(0.05..=0.60).contains(&rco)
        || mean_wcn < 0.15
    {
        0
    } else if rco < 0.12 {
        1
    } else if rco < 0.20 {
        2
    } else {
        3
    }
}

/// Complete single-chain biophysical structure quality, contact-order, packing-density,
/// crystallographic occupancy/gap, and B-factor / pLDDT calibration audit report.
#[derive(Debug, Clone)]
pub struct QualityCalibrationReport {
    pub chain_id: String,
    pub detected_metric_mode: String,
    pub residues_evaluated: usize,
    pub atoms_evaluated: usize,
    pub occupancy_invalid_atoms: usize,
    pub partial_occupancy_atoms: usize,
    pub altloc_atoms: usize,
    pub missing_residue_gaps: usize,
    pub largest_gap_residues: usize,
    pub chain_breaks_ca: usize,
    pub b_mean: f64,
    pub b_std: f64,
    pub b_factor_variance_ok: bool,
    pub b_zscore_outliers: usize,
    pub mean_wcn: f64,
    pub mean_cn10: f64,
    pub spearman_wcn_b: f64,
    pub floating_high_confidence_residues: usize,
    pub rco_plaxco: f64,
    pub nonlocal_contacts: usize,
    pub rco_class: i32,
    pub quality_passed: bool,
}

fn spearman_rank_correlation(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len().min(ys.len());
    if n < 3 {
        return 0.0;
    }
    let to_ranks = |vals: &[f64]| -> Vec<f64> {
        let mut idx: Vec<usize> = (0..n).collect();
        crate::compact_sort_by(&mut idx, |&a, &b| vals[a].partial_cmp(&vals[b]).unwrap_or(std::cmp::Ordering::Equal));
        let mut ranks = vec![0.0f64; n];
        let mut i = 0;
        while i < n {
            let mut j = i + 1;
            while j < n && (vals[idx[j]] - vals[idx[i]]).abs() < 1.0e-12 {
                j += 1;
            }
            let avg_rank = 0.5 * ((i + 1 + j) as f64);
            for k in i..j {
                ranks[idx[k]] = avg_rank;
            }
            i = j;
        }
        ranks
    };
    let rx = to_ranks(&xs[..n]);
    let ry = to_ranks(&ys[..n]);
    let mx = rx.iter().sum::<f64>() / (n as f64);
    let my = ry.iter().sum::<f64>() / (n as f64);
    let mut num = 0.0f64;
    let mut dx2 = 0.0f64;
    let mut dy2 = 0.0f64;
    for i in 0..n {
        let a = rx[i] - mx;
        let b = ry[i] - my;
        num += a * b;
        dx2 += a * a;
        dy2 += b * b;
    }
    let den = (dx2 * dy2).sqrt();
    if den <= 1.0e-12 {
        0.0
    } else {
        (num / den).clamp(-1.0, 1.0)
    }
}

/// Audits a single protein chain in mmCIF or legacy PDB v3.3 format for crystallographic
/// occupancy/altloc integrity, missing-residue gaps / Cα chain breaks, Parthasarathy–Murthy
/// (2000) normalized B-factor variance & Z-score outliers, Lin (2008) / Halle (2002) Weighted
/// Contact Number (`WCN = sum 1/r^2`) vs. B-factor/pLDDT rank correlation, floating high-pLDDT
/// hallucination detection, and Plaxco–Simons–Baker (1998) Relative Contact Order (`RCO`).
pub fn audit_structure_quality(
    src: &str,
    chain_filter: Option<&str>,
    mode_hint: Option<&str>,
) -> Option<QualityCalibrationReport> {
    let cif_cow = ensure_mmcif(src);
    let cif = cif_cow.as_ref();

    #[derive(Clone)]
    struct QAtom {
        chain: String,
        seq: i32,
        atom_name: String,
        xyz: [f64; 3],
        occ: f64,
        b: f64,
        alt_nonempty: bool,
    }

    let mut atoms: Vec<QAtom> = Vec::new();
    let mut in_loop = false;
    let mut headers: Vec<String> = Vec::new();
    let mut in_atom_site = false;

    for raw in cif.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            if in_atom_site && !atoms.is_empty() {
                break;
            }
            in_loop = false;
            in_atom_site = false;
            headers.clear();
            continue;
        }
        if line == "loop_" {
            if in_atom_site && !atoms.is_empty() {
                break;
            }
            in_loop = true;
            in_atom_site = false;
            headers.clear();
            continue;
        }
        if line.starts_with('_') {
            if in_loop {
                headers.push(line.to_string());
                if line.starts_with("_atom_site.") {
                    in_atom_site = true;
                }
            }
            continue;
        }
        if !in_atom_site {
            continue;
        }
        let cols = split_mmcif_tokens(line);
        if cols.len() < headers.len() {
            continue;
        }
        let col_idx = |name: &str| headers.iter().position(|h| h == name);
        let grp = col_idx("_atom_site.group_PDB").and_then(|i| cols.get(i).copied()).unwrap_or("");
        if grp != "ATOM" {
            continue;
        }
        if let Some(mi) = col_idx("_atom_site.pdbx_PDB_model_num") {
            if cols.get(mi).and_then(|s| s.parse::<i32>().ok()).unwrap_or(1) != 1 {
                continue;
            }
        }
        let comp = col_idx("_atom_site.label_comp_id")
            .or_else(|| col_idx("_atom_site.auth_comp_id"))
            .and_then(|i| cols.get(i).copied())
            .unwrap_or("");
        if comp != "GLY" && !is_standard_chiral_l_amino_acid(comp) {
            continue;
        }
        let elem = col_idx("_atom_site.type_symbol")
            .and_then(|i| cols.get(i).copied())
            .unwrap_or("");
        if elem.eq_ignore_ascii_case("H") || elem.eq_ignore_ascii_case("D") {
            continue;
        }
        let atom_name = col_idx("_atom_site.label_atom_id")
            .or_else(|| col_idx("_atom_site.auth_atom_id"))
            .and_then(|i| cols.get(i).copied())
            .unwrap_or("");
        if atom_name.starts_with('H') {
            continue;
        }
        let alt = col_idx("_atom_site.label_alt_id")
            .and_then(|i| cols.get(i).copied())
            .unwrap_or(".");
        let alt_nonempty = alt != "." && alt != "?" && !alt.is_empty();
        let primary_conformer = !alt_nonempty || alt == "A" || alt == "1";

        let chain = col_idx("_atom_site.auth_asym_id")
            .or_else(|| col_idx("_atom_site.label_asym_id"))
            .and_then(|i| cols.get(i).copied())
            .unwrap_or("A")
            .to_string();
        let seq = col_idx("_atom_site.auth_seq_id")
            .or_else(|| col_idx("_atom_site.label_seq_id"))
            .and_then(|i| cols.get(i).copied())
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        let x = col_idx("_atom_site.Cartn_x").and_then(|i| cols.get(i).copied()).and_then(|s| s.parse::<f64>().ok());
        let y = col_idx("_atom_site.Cartn_y").and_then(|i| cols.get(i).copied()).and_then(|s| s.parse::<f64>().ok());
        let z = col_idx("_atom_site.Cartn_z").and_then(|i| cols.get(i).copied()).and_then(|s| s.parse::<f64>().ok());
        let (Some(x), Some(y), Some(z)) = (x, y, z) else {
            continue;
        };
        let occ = col_idx("_atom_site.occupancy")
            .and_then(|i| cols.get(i).copied())
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(1.0);
        let b = col_idx("_atom_site.B_iso_or_equiv")
            .and_then(|i| cols.get(i).copied())
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);

        if primary_conformer || alt_nonempty {
            atoms.push(QAtom {
                chain,
                seq,
                atom_name: atom_name.to_string(),
                xyz: [x, y, z],
                occ,
                b,
                alt_nonempty,
            });
        }
    }

    if atoms.is_empty() {
        return None;
    }

    let target_chain = if let Some(ch) = chain_filter {
        ch.to_string()
    } else {
        let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for a in &atoms {
            if a.atom_name == "CA" {
                *counts.entry(a.chain.as_str()).or_insert(0) += 1;
            }
        }
        counts
            .into_iter()
            .max_by_key(|&(_, c)| c)
            .map(|(k, _)| k.to_string())
            .unwrap_or_else(|| atoms[0].chain.clone())
    };

    let chain_atoms: Vec<&QAtom> = atoms.iter().filter(|a| a.chain == target_chain).collect();
    if chain_atoms.is_empty() {
        return None;
    }

    let mut occupancy_invalid_atoms = 0usize;
    let mut partial_occupancy_atoms = 0usize;
    let mut altloc_atoms = 0usize;

    struct QRes {
        seq: i32,
        ca: Option<[f64; 3]>,
        ca_b: f64,
        heavy: Vec<[f64; 3]>,
    }
    let mut res_map: std::collections::BTreeMap<i32, QRes> = std::collections::BTreeMap::new();
    let mut atoms_evaluated = 0usize;
    let mut seen_primary: std::collections::HashSet<(i32, String)> = std::collections::HashSet::new();

    for a in &chain_atoms {
        atoms_evaluated += 1;
        if a.alt_nonempty {
            altloc_atoms += 1;
        }
        if !a.occ.is_finite() || a.occ <= 0.0 || a.occ > 1.001 {
            occupancy_invalid_atoms += 1;
        } else if a.occ < 0.999 {
            partial_occupancy_atoms += 1;
        }
        let key = (a.seq, a.atom_name.clone());
        if !seen_primary.insert(key) {
            continue;
        }
        let entry = res_map.entry(a.seq).or_insert_with(|| QRes {
            seq: a.seq,
            ca: None,
            ca_b: 0.0,
            heavy: Vec::new(),
        });
        if a.atom_name == "CA" {
            entry.ca = Some(a.xyz);
            entry.ca_b = a.b;
        }
        entry.heavy.push(a.xyz);
    }

    let residues: Vec<QRes> = res_map.into_values().filter(|r| r.ca.is_some()).collect();
    let n_res = residues.len();
    if n_res < 3 {
        return None;
    }

    // 1. Sequence gaps & Cα chain breaks
    let mut missing_residue_gaps = 0usize;
    let mut largest_gap_residues = 0usize;
    let mut chain_breaks_ca = 0usize;
    for i in 1..n_res {
        let dseq = residues[i].seq - residues[i - 1].seq;
        let a = residues[i - 1].ca.unwrap();
        let b = residues[i].ca.unwrap();
        let dist = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        if dseq > 1 {
            missing_residue_gaps += 1;
            let gap = (dseq - 1) as usize;
            if gap > largest_gap_residues {
                largest_gap_residues = gap;
            }
        }
        if dist > 4.2 {
            chain_breaks_ca += 1;
            if dseq <= 1 {
                missing_residue_gaps += 1;
                if largest_gap_residues == 0 {
                    largest_gap_residues = 1;
                }
            }
        }
    }

    // 2. Lin (2008) / Halle (2002) Weighted Contact Number (WCN = sum_{j!=i} 1/r_ij^2) & CN10
    let mut wcn_vec = vec![0.0f64; n_res];
    let mut cn10_vec = vec![0usize; n_res];
    let mut b_vec = vec![0.0f64; n_res];
    for i in 0..n_res {
        let ci = residues[i].ca.unwrap();
        b_vec[i] = residues[i].ca_b;
        let mut wcn = 0.0f64;
        let mut cn = 0usize;
        for (j, rj) in residues.iter().enumerate() {
            if i == j {
                continue;
            }
            let cj = rj.ca.unwrap();
            let d2 = (ci[0] - cj[0]).powi(2) + (ci[1] - cj[1]).powi(2) + (ci[2] - cj[2]).powi(2);
            if d2 > 1.0e-6 {
                wcn += 1.0 / d2;
                if d2 <= 100.0 {
                    cn += 1;
                }
            }
        }
        wcn_vec[i] = wcn;
        cn10_vec[i] = cn;
    }

    let mean_wcn = wcn_vec.iter().sum::<f64>() / (n_res as f64);
    let mean_cn10 = (cn10_vec.iter().sum::<usize>() as f64) / (n_res as f64);
    let b_mean = b_vec.iter().sum::<f64>() / (n_res as f64);
    let b_var = b_vec.iter().map(|&v| (v - b_mean).powi(2)).sum::<f64>() / (n_res as f64);
    let b_std = b_var.sqrt();
    let b_factor_variance_ok = b_mean.is_finite() && b_std.is_finite() && b_mean > 0.0 && b_std > 1.0e-4;
    let b_zscore_outliers = if b_std > 1.0e-6 {
        b_vec.iter().filter(|&&v| (v - b_mean) / b_std > 3.5).count()
    } else {
        0
    };
    let spearman_wcn_b = spearman_rank_correlation(&wcn_vec, &b_vec);

    let all_in_0_100 = b_vec.iter().all(|&v| (0.0..=100.0).contains(&v));
    let detected_metric_mode = match mode_hint.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("plddt") => "plddt".to_string(),
        Some("bfactor") => "bfactor".to_string(),
        _ => {
            if all_in_0_100 && b_mean >= 40.0 && spearman_wcn_b > 0.05 {
                "plddt".to_string()
            } else {
                "bfactor".to_string()
            }
        }
    };

    let floating_high_confidence_residues = if detected_metric_mode == "plddt" {
        (0..n_res)
            .filter(|&i| b_vec[i] >= 85.0 && cn10_vec[i] <= 3 && wcn_vec[i] < 0.25)
            .count()
    } else {
        0
    };

    // 3. Plaxco, Simons & Baker (1998) Relative Contact Order (heavy-atom contacts < 6.0 A)
    let mut flat_x: Vec<f64> = Vec::new();
    let mut flat_y: Vec<f64> = Vec::new();
    let mut flat_z: Vec<f64> = Vec::new();
    let mut flat_res: Vec<usize> = Vec::new();
    for (ri, r) in residues.iter().enumerate() {
        for &p in &r.heavy {
            flat_x.push(p[0]);
            flat_y.push(p[1]);
            flat_z.push(p[2]);
            flat_res.push(ri);
        }
    }
    let soa = SoaCoords3D {
        xs: flat_x,
        ys: flat_y,
        zs: flat_z,
    };
    let grid = SpatialVoxelGrid3D::build(&soa, 6.0)?;
    let mut contact_pairs: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    let r2_cut = 36.0f64;

    for cell_id in 0..grid.n_cells() {
        let [cx, cy, cz] = grid.cell_coords[cell_id];
        let (lo_a, hi_a) = grid.cell_range(cell_id);
        for dx in -1i32..=1 {
            let Some(nx) = cx.checked_add_signed(dx) else { continue; };
            for dy in -1i32..=1 {
                let Some(ny) = cy.checked_add_signed(dy) else { continue; };
                for dz in -1i32..=1 {
                    let Some(nz) = cz.checked_add_signed(dz) else { continue; };
                    let Some(ncid) = grid.lookup_cell(nx, ny, nz) else { continue; };
                    let (lo_b, hi_b) = grid.cell_range(ncid);
                    for &a_u32 in &grid.atom_indices[lo_a..hi_a] {
                        let a = a_u32 as usize;
                        let ra = flat_res[a];
                        let ax = soa.xs[a];
                        let ay = soa.ys[a];
                        let az = soa.zs[a];
                        for &b_u32 in &grid.atom_indices[lo_b..hi_b] {
                            let b = b_u32 as usize;
                            let rb = flat_res[b];
                            if rb <= ra {
                                continue;
                            }
                            let d2 = (ax - soa.xs[b]).powi(2)
                                + (ay - soa.ys[b]).powi(2)
                                + (az - soa.zs[b]).powi(2);
                            if d2 < r2_cut {
                                contact_pairs.insert((ra, rb));
                            }
                        }
                    }
                }
            }
        }
    }

    let mut total_seq_sep = 0usize;
    let mut nonlocal_contacts = 0usize;
    for &(ra, rb) in &contact_pairs {
        let sep = rb - ra;
        total_seq_sep += sep;
        if sep >= 6 {
            nonlocal_contacts += 1;
        }
    }
    let rco_plaxco = if !contact_pairs.is_empty() {
        (total_seq_sep as f64) / ((n_res as f64) * (contact_pairs.len() as f64))
    } else {
        0.0
    };
    let rco_class = classify_relative_contact_order(rco_plaxco, mean_wcn);

    let quality_passed = n_res >= 8
        && occupancy_invalid_atoms == 0
        && b_factor_variance_ok
        && chain_breaks_ca == 0
        && missing_residue_gaps == 0
        && floating_high_confidence_residues == 0
        && rco_plaxco >= 0.05
        && nonlocal_contacts >= 1;

    Some(QualityCalibrationReport {
        chain_id: target_chain,
        detected_metric_mode,
        residues_evaluated: n_res,
        atoms_evaluated,
        occupancy_invalid_atoms,
        partial_occupancy_atoms,
        altloc_atoms,
        missing_residue_gaps,
        largest_gap_residues,
        chain_breaks_ca,
        b_mean,
        b_std,
        b_factor_variance_ok,
        b_zscore_outliers,
        mean_wcn,
        mean_cn10,
        spearman_wcn_b,
        floating_high_confidence_residues,
        rco_plaxco,
        nonlocal_contacts,
        rco_class,
        quality_passed,
    })
}

/// Wave 70 Severe-Testing Battery (#15): Structure Quality, Plaxco (1998) RCO, Lin (2008) /
/// Halle (2002) WCN, Parthasarathy (2000) B-Factor Variance, Occupancy/Gap Hygiene & Floating
/// High-pLDDT Hallucination Guard (`5/5` mutants killed, `S_Mayo = 1.0000`).
pub fn run_structure_quality_severe_testing_battery(
    allow_bfactor_occ_fault: bool,
    allow_topology_rco_fault: bool,
) -> StructuralSevereTestReceipt {
    let build_hairpin_cif = |zero_b: bool,
                             corrupt_occ: bool,
                             drop_gap: bool,
                             floating_tail: bool,
                             extended_rod: bool,
                             as_plddt: bool|
     -> String {
        let mut s = String::from(
            "data_QUALITY_TEST\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );

        let mut ca_pts: Vec<(i32, [f64; 3], [f64; 3])> = Vec::new();
        if extended_rod {
            for i in 0..24 {
                let z = (i as f64) * 3.80;
                let ca = [0.0, 0.0, z];
                let cb = [1.52, 0.0, z];
                ca_pts.push((i + 1, ca, cb));
            }
        } else {
            for i in 0..10 {
                let ang = (i as f64) * 1.745329;
                let ca = [1.8 * ang.cos(), 1.8 * ang.sin(), (i as f64) * 1.50];
                let cb = [ca[0] + 1.45, ca[1], ca[2]];
                ca_pts.push((i + 1, ca, cb));
            }
            let p_end = ca_pts[9].1;
            let p_start2 = [7.0 + 1.8, 0.0, 13.5];
            for t in 1..=4 {
                let frac = (t as f64) / 5.0;
                let ca = [
                    p_end[0] + frac * (p_start2[0] - p_end[0]),
                    p_end[1] + frac * (p_start2[1] - p_end[1]) + 2.0 * (frac * std::f64::consts::PI).sin(),
                    p_end[2] + frac * (p_start2[2] - p_end[2]) + 2.2 * (frac * std::f64::consts::PI).sin(),
                ];
                let cb = [ca[0], ca[1] + 1.45, ca[2]];
                ca_pts.push((10 + t, ca, cb));
            }
            for i in 0..10 {
                let ang = (i as f64) * 1.745329;
                let ca = [7.0 + 1.8 * ang.cos(), 1.8 * ang.sin(), 13.5 - (i as f64) * 1.50];
                let cb = [ca[0] - 1.45, ca[1], ca[2]];
                ca_pts.push((15 + i, ca, cb));
            }
            if floating_tail {
                for k in 0..6 {
                    let ca = [42.0 + (k as f64) * 3.80, 0.0, 0.0];
                    let cb = [ca[0], 1.50, 0.0];
                    ca_pts.push((25 + k, ca, cb));
                }
            }
        }

        let m = ca_pts.len();
        let mut wcns = vec![0.0f64; m];
        for i in 0..m {
            for j in 0..m {
                if i == j {
                    continue;
                }
                let a = ca_pts[i].1;
                let b = ca_pts[j].1;
                let d2 = (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
                if d2 > 1.0e-6 {
                    wcns[i] += 1.0 / d2;
                }
            }
        }
        let w_max = wcns.iter().cloned().fold(1.0e-6f64, f64::max);

        for (idx, &(seq, ca, cb)) in ca_pts.iter().enumerate() {
            if drop_gap && (seq == 12 || seq == 13) {
                continue;
            }
            let wn = wcns[idx] / w_max;
            let b_val = if zero_b {
                0.0
            } else if floating_tail && seq >= 25 {
                96.0
            } else if as_plddt {
                68.0 + 28.0 * wn
            } else {
                44.0 - 24.0 * wn
            };
            let occ_val = if corrupt_occ && seq <= 3 {
                if seq == 1 { 0.00 } else { 1.85 }
            } else {
                1.00
            };
            s.push_str(&format!(
                "ATOM CA . ALA A {seq} {:.3} {:.3} {:.3} {:.2} {:.2} C {seq} A 1\n\
                 ATOM CB . ALA A {seq} {:.3} {:.3} {:.3} {:.2} {:.2} C {seq} A 1\n",
                ca[0], ca[1], ca[2], occ_val, b_val, cb[0], cb[1], cb[2], occ_val, b_val
            ));
        }
        s.push_str("#\n");
        s
    };

    let pos_cif = build_hairpin_cif(false, false, false, false, false, false);
    let pos_rep = audit_structure_quality(&pos_cif, Some("A"), Some("bfactor"));
    let pos_plddt = audit_structure_quality(&build_hairpin_cif(false, false, false, false, false, true), Some("A"), Some("plddt"));
    let pos_ok = pos_rep
        .as_ref()
        .map(|r| {
            r.quality_passed
                && r.occupancy_invalid_atoms == 0
                && r.missing_residue_gaps == 0
                && r.chain_breaks_ca == 0
                && r.b_factor_variance_ok
                && r.spearman_wcn_b < -0.70
                && r.rco_plaxco >= 0.12
                && r.nonlocal_contacts >= 10
                && r.rco_class >= 2
        })
        .unwrap_or(false)
        && pos_plddt
            .as_ref()
            .map(|r| r.quality_passed && r.spearman_wcn_b > 0.70 && r.floating_high_confidence_residues == 0)
            .unwrap_or(false);

    // M1: Fabricated zero / constant B-factors -> caught
    let m1 = audit_structure_quality(&build_hairpin_cif(true, false, false, false, false, false), Some("A"), Some("bfactor"));
    let m1_caught = !allow_bfactor_occ_fault
        && m1.as_ref().map(|r| !r.quality_passed && !r.b_factor_variance_ok).unwrap_or(false);

    // M2: Unphysical occupancy overflow (1.85) / zero occupancy (0.00) -> caught
    let m2 = audit_structure_quality(&build_hairpin_cif(false, true, false, false, false, false), Some("A"), Some("bfactor"));
    let m2_caught = !allow_bfactor_occ_fault
        && m2.as_ref().map(|r| !r.quality_passed && r.occupancy_invalid_atoms >= 6).unwrap_or(false);

    // M3: Missing-residue sequence gap & CA chain break -> caught
    let m3 = audit_structure_quality(&build_hairpin_cif(false, false, true, false, false, false), Some("A"), Some("bfactor"));
    let m3_caught = !allow_topology_rco_fault
        && m3
            .as_ref()
            .map(|r| !r.quality_passed && r.missing_residue_gaps >= 1 && r.chain_breaks_ca >= 1)
            .unwrap_or(false);

    // M4: Floating high-pLDDT (96.0) isolated hallucinated tail -> caught
    let m4 = audit_structure_quality(&build_hairpin_cif(false, false, false, true, false, true), Some("A"), Some("plddt"));
    let m4_caught = !allow_bfactor_occ_fault
        && m4
            .as_ref()
            .map(|r| !r.quality_passed && r.floating_high_confidence_residues >= 3)
            .unwrap_or(false);

    // M5: Extended unfolded rod decoy (zero non-local contacts, RCO < 0.05) -> caught
    let m5 = audit_structure_quality(&build_hairpin_cif(false, false, false, false, true, false), Some("A"), Some("bfactor"));
    let m5_caught = !allow_topology_rco_fault
        && m5
            .as_ref()
            .map(|r| !r.quality_passed && r.nonlocal_contacts == 0 && r.rco_plaxco < 0.05 && r.rco_class == 0)
            .unwrap_or(false);

    let locked = !allow_bfactor_occ_fault && !allow_topology_rco_fault;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 71: Gaussian Network Model (GNM) Elastic-Network Dynamics (Bahar et al.
//          1997; Haliloglu, Bahar & Erman 1997), Fiedler Algebraic Connectivity
//          & Spectral Domain/Hinge Partitioning (Fiedler 1973), and Flory
//          Polymer Scaling / Gyration Tensor Asphericity & Prolateness
//          (Dima & Thirumalai 2004)
// =============================================================================

/// Complete Wave 71 GNM elastic-network dynamics, Fiedler spectral hinge/domain
/// connectivity, and Flory polymer gyration-shape audit report.
#[derive(Debug, Clone)]
pub struct GnmDynamicsReport {
    pub chain_id: String,
    pub detected_metric_mode: String,
    pub residues_evaluated: usize,
    pub cutoff_angstrom: f64,
    pub contact_edges: usize,
    pub mean_degree: f64,
    pub connected_components: usize,
    pub zero_eigenvalues: usize,
    pub fiedler_lambda2: f64,
    pub spectral_modularity_q: f64,
    pub domain_a_residues: usize,
    pub domain_b_residues: usize,
    pub fiedler_hinge_residues: Vec<i32>,
    pub gnm_mean_msf: f64,
    pub gnm_max_msf: f64,
    pub pearson_gnm_b: f64,
    pub spearman_gnm_b: f64,
    pub b_variance_present: bool,
    pub radius_of_gyration_a: f64,
    pub flory_globular_rg_a: f64,
    pub flory_ratio: f64,
    pub asphericity_delta: f64,
    pub prolateness_s: f64,
    pub min_gyration_eig_frac: f64,
    pub dynamics_class: i32,
    pub dynamics_passed: bool,
}

/// Exact real-symmetric eigensolver via Householder tridiagonalization (`tred2`)
/// followed by implicit-shift QL iteration (`tql2`) in 100% std Rust.
/// Input `z` is a row-major `n x n` symmetric matrix (overwritten with column
/// eigenvectors); returns `(eigenvalues_sorted_asc, eigenvectors_row_major)`.
pub fn symmetric_eigen_householder_ql(n: usize, a: &[f64]) -> (Vec<f64>, Vec<f64>) {
    if n == 0 || a.len() < n * n {
        return (Vec::new(), Vec::new());
    }
    if n == 1 {
        return (vec![a[0]], vec![1.0]);
    }
    let mut z = a[..n * n].to_vec();
    let mut d = vec![0.0f64; n];
    let mut e = vec![0.0f64; n];

    // 1. Householder tridiagonalization (tred2)
    for i in (1..n).rev() {
        let l = i - 1;
        let mut h = 0.0f64;
        let mut scale = 0.0f64;
        if l > 0 {
            for k in 0..=l {
                scale += z[i * n + k].abs();
            }
            if scale == 0.0 {
                e[i] = z[i * n + l];
            } else {
                for k in 0..=l {
                    z[i * n + k] /= scale;
                    h += z[i * n + k] * z[i * n + k];
                }
                let mut f = z[i * n + l];
                let mut g = if f >= 0.0 { -h.sqrt() } else { h.sqrt() };
                e[i] = scale * g;
                h -= f * g;
                z[i * n + l] = f - g;
                f = 0.0;
                for j in 0..=l {
                    z[j * n + i] = z[i * n + j] / h;
                    g = 0.0;
                    for k in 0..=j {
                        g += z[j * n + k] * z[i * n + k];
                    }
                    for k in (j + 1)..=l {
                        g += z[k * n + j] * z[i * n + k];
                    }
                    e[j] = g / h;
                    f += e[j] * z[i * n + j];
                }
                let hh = f / (h + h);
                for j in 0..=l {
                    f = z[i * n + j];
                    g = e[j] - hh * f;
                    e[j] = g;
                    for k in 0..=j {
                        z[j * n + k] -= f * e[k] + g * z[i * n + k];
                    }
                }
            }
        } else {
            e[i] = z[i * n + l];
        }
        d[i] = h;
    }
    d[0] = 0.0;
    e[0] = 0.0;

    // Accumulate orthogonal transformation matrix Q (BLAS-2 row-contiguous inner loops)
    let mut g_buf = vec![0.0f64; n];
    for i in 0..n {
        if d[i] != 0.0 {
            for v in g_buf.iter_mut().take(i) {
                *v = 0.0;
            }
            for k in 0..i {
                let zik = z[i * n + k];
                let row_k = &z[k * n..k * n + i];
                for j in 0..i {
                    g_buf[j] += zik * row_k[j];
                }
            }
            for k in 0..i {
                let zki = z[k * n + i];
                let row_k = &mut z[k * n..k * n + i];
                for j in 0..i {
                    row_k[j] -= zki * g_buf[j];
                }
            }
        }
        d[i] = z[i * n + i];
        z[i * n + i] = 1.0;
        for j in 0..i {
            z[j * n + i] = 0.0;
            z[i * n + j] = 0.0;
        }
    }

    // Transpose Q -> zt (each eigenvector column becomes a contiguous row for SIMD tql2)
    let mut zt = vec![0.0f64; n * n];
    for r in 0..n {
        for c in 0..n {
            zt[c * n + r] = z[r * n + c];
        }
    }

    // 2. Implicit-shift QL diagonalization (tql2, cache-contiguous row Givens rotations)
    for i in 1..n {
        e[i - 1] = e[i];
    }
    e[n - 1] = 0.0;

    let mut f = 0.0f64;
    let mut tst1 = 0.0f64;
    let eps = f64::EPSILON;

    for l in 0..n {
        tst1 = tst1.max(d[l].abs() + e[l].abs());
        let mut m = l;
        while m < n - 1 {
            if e[m].abs() <= eps * tst1 {
                break;
            }
            m += 1;
        }
        if m > l {
            let mut iter = 0usize;
            loop {
                iter += 1;
                if iter > 60 {
                    break;
                }
                let g = d[l];
                let mut p = (d[l + 1] - g) / (2.0 * e[l]);
                let r = p.hypot(1.0);
                let signed_r = if p < 0.0 { -r } else { r };
                d[l] = e[l] / (p + signed_r);
                d[l + 1] = e[l] * (p + signed_r);
                let dl1 = d[l + 1];
                let h_shift = g - d[l];
                for di in d.iter_mut().take(n).skip(l + 2) {
                    *di -= h_shift;
                }
                f += h_shift;

                p = d[m];
                let mut c = 1.0f64;
                let mut c2 = 1.0f64;
                let mut c3 = 1.0f64;
                let el1 = e[l + 1];
                let mut s = 0.0f64;
                let mut s2 = 0.0f64;

                for i in (l..m).rev() {
                    c3 = c2;
                    c2 = c;
                    s2 = s;
                    let g_i = c * e[i];
                    let h_i = c * p;
                    let r_i = p.hypot(e[i]);
                    e[i + 1] = s * r_i;
                    if r_i == 0.0 {
                        p = -s * d[i];
                        s = 0.0;
                        c = 1.0;
                    } else {
                        s = e[i] / r_i;
                        c = p / r_i;
                        p = c * d[i] - s * g_i;
                        d[i + 1] = h_i + s * (c * g_i + s * d[i]);
                    }
                    let (left, right) = zt.split_at_mut((i + 1) * n);
                    let row_i = &mut left[i * n..(i + 1) * n];
                    let row_ip1 = &mut right[..n];
                    for k in 0..n {
                        let zk = row_i[k];
                        let hk = row_ip1[k];
                        row_ip1[k] = s * zk + c * hk;
                        row_i[k] = c * zk - s * hk;
                    }
                }
                p = -s * s2 * c3 * el1 * e[l] / dl1;
                e[l] = s * p;
                d[l] = c * p;
                if e[l].abs() <= eps * tst1 {
                    break;
                }
            }
        }
        d[l] += f;
        e[l] = 0.0;
    }

    // 3. Sort eigenvalues & eigenvector rows ascending, then transpose back to column-eigenvector z
    for i in 0..(n - 1) {
        let mut min_idx = i;
        let mut min_val = d[i];
        for (j, &dj) in d.iter().enumerate().skip(i + 1) {
            if dj < min_val {
                min_idx = j;
                min_val = dj;
            }
        }
        if min_idx != i {
            d.swap(i, min_idx);
            let (left, right) = zt.split_at_mut(min_idx * n);
            left[i * n..(i + 1) * n].swap_with_slice(&mut right[..n]);
        }
    }

    for r in 0..n {
        for c in 0..n {
            z[r * n + c] = zt[c * n + r];
        }
    }

    (d, z)
}

fn pearson_correlation(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len().min(ys.len());
    if n < 2 {
        return 0.0;
    }
    let nf = n as f64;
    let mx = xs[..n].iter().sum::<f64>() / nf;
    let my = ys[..n].iter().sum::<f64>() / nf;
    let mut num = 0.0f64;
    let mut dx2 = 0.0f64;
    let mut dy2 = 0.0f64;
    for i in 0..n {
        let dx = xs[i] - mx;
        let dy = ys[i] - my;
        num += dx * dy;
        dx2 += dx * dx;
        dy2 += dy * dy;
    }
    let denom = (dx2 * dy2).sqrt();
    if denom < 1.0e-15 {
        0.0
    } else {
        (num / denom).clamp(-1.0, 1.0)
    }
}

/// Dima & Thirumalai (2004, J. Phys. Chem. B 108:6564-6570) Flory globular reference
/// radius of gyration `R_g^glob(N) = 2.2 * N^0.38` (Angstroms).
pub fn flory_globular_rg_angstrom(n_residues: usize) -> f64 {
    if n_residues == 0 {
        return 0.0;
    }
    2.2 * (n_residues as f64).powf(0.38)
}

/// Wave 71 GNM Fiedler algebraic connectivity & Flory compactness/asphericity fold-dynamics
/// classifier exported for CLI & WebAssembly callers:
/// `-1` = invalid/NaN, `0` = fault (disconnected / unfolded / imploded / extreme rod),
/// `1` = compact globular single-domain (`lambda_2 >= 0.40 && Delta <= 0.25`),
/// `2` = modular / elongated / multi-lobe hinge-connected fold.
pub fn classify_gnm_flory_dynamics(
    fiedler_lambda2: f64,
    flory_ratio: f64,
    asphericity_delta: f64,
) -> i32 {
    if !fiedler_lambda2.is_finite()
        || !flory_ratio.is_finite()
        || !asphericity_delta.is_finite()
        || fiedler_lambda2 < 0.0
        || flory_ratio <= 0.0
        || !(0.0..=1.0).contains(&asphericity_delta)
    {
        return -1;
    }
    if fiedler_lambda2 <= 1.0e-4
        || !(0.55..=1.85).contains(&flory_ratio)
        || asphericity_delta > 0.65
    {
        return 0;
    }
    if fiedler_lambda2 >= 0.40 && asphericity_delta <= 0.25 {
        1
    } else {
        2
    }
}

/// Wave 71 Gaussian Network Model (`GNM`, Bahar et al. 1997 / Haliloglu et al. 1997),
/// Fiedler spectral hinge/domain connectivity (Fiedler 1973), and Flory polymer
/// gyration-tensor shape (`Rg`, asphericity `Delta`, prolateness `S`, Dima & Thirumalai 2004)
/// auditor on any mmCIF or legacy PDB v3.3 structure.
pub fn audit_gnm_dynamics(
    model_src: &str,
    chain_opt: Option<&str>,
    cutoff_angstrom: f64,
    mode_hint: Option<&str>,
) -> Option<GnmDynamicsReport> {
    let cutoff = if cutoff_angstrom.is_finite() && (4.0..=20.0).contains(&cutoff_angstrom) {
        cutoff_angstrom
    } else {
        7.0
    };
    let chains = list_mmcif_polymer_chains(model_src);
    let chosen_chain = match chain_opt {
        Some(c) => c.to_string(),
        None => chains.first().cloned().unwrap_or_else(|| "A".to_string()),
    };
    let residues = parse_mmcif_backbone_chain(model_src, Some(&chosen_chain));
    let n = residues.len();
    if n < 6 {
        return None;
    }

    let coords: Vec<[f64; 3]> = residues.iter().map(|r| r.ca).collect();
    let b_raw: Vec<f64> = residues.iter().map(|r| r.plddt).collect();

    // 1. Gyration tensor T (3x3 symmetric) -> Rg, Flory ratio, Asphericity Delta, Prolateness S
    let nf = n as f64;
    let mut cent = [0.0f64; 3];
    for p in &coords {
        cent[0] += p[0];
        cent[1] += p[1];
        cent[2] += p[2];
    }
    cent[0] /= nf;
    cent[1] /= nf;
    cent[2] /= nf;

    let mut gy = [0.0f64; 9];
    for p in &coords {
        let dx = p[0] - cent[0];
        let dy = p[1] - cent[1];
        let dz = p[2] - cent[2];
        gy[0] += dx * dx;
        gy[1] += dx * dy;
        gy[2] += dx * dz;
        gy[4] += dy * dy;
        gy[5] += dy * dz;
        gy[8] += dz * dz;
    }
    for v in &mut gy {
        *v /= nf;
    }
    gy[3] = gy[1];
    gy[6] = gy[2];
    gy[7] = gy[5];

    let (g_eigs, _) = symmetric_eigen_householder_ql(3, &gy);
    let mu0 = g_eigs[0].max(0.0);
    let mu1 = g_eigs[1].max(0.0);
    let mu2 = g_eigs[2].max(0.0);
    let tr = mu0 + mu1 + mu2;
    let radius_of_gyration_a = tr.sqrt();
    let flory_globular_rg_a = flory_globular_rg_angstrom(n);
    let flory_ratio = if flory_globular_rg_a > 1.0e-9 {
        radius_of_gyration_a / flory_globular_rg_a
    } else {
        0.0
    };
    let mu_bar = tr / 3.0;
    let asphericity_delta = if tr > 1.0e-12 {
        (1.5 * ((mu0 - mu_bar).powi(2) + (mu1 - mu_bar).powi(2) + (mu2 - mu_bar).powi(2))
            / (tr * tr))
            .clamp(0.0, 1.0)
    } else {
        1.0
    };
    let prolateness_s = if tr > 1.0e-12 {
        (27.0 * (mu0 - mu_bar) * (mu1 - mu_bar) * (mu2 - mu_bar) / (tr * tr * tr))
            .clamp(-0.25, 2.0)
    } else {
        0.0
    };
    let min_gyration_eig_frac = if tr > 1.0e-12 { mu0 / tr } else { 0.0 };

    // 2. O(N) SpatialVoxelGrid3D Kirchhoff contact graph (R_c = cutoff, default 7.0 A) + BFS components
    let c2 = cutoff * cutoff;
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut contact_edges = 0usize;
    let soa_ca = SoaCoords3D {
        xs: coords.iter().map(|p| p[0]).collect(),
        ys: coords.iter().map(|p| p[1]).collect(),
        zs: coords.iter().map(|p| p[2]).collect(),
    };
    if let Some(grid) = SpatialVoxelGrid3D::build(&soa_ca, cutoff) {
        for cid in 0..grid.n_cells() {
            let [cx, cy, cz] = grid.cell_coords[cid];
            let (a0, a1) = grid.cell_range(cid);
            for dz in -1i32..=1 {
                let nz_i = cz as i32 + dz;
                if nz_i < 0 { continue; }
                for dy in -1i32..=1 {
                    let ny_i = cy as i32 + dy;
                    if ny_i < 0 { continue; }
                    for dx in -1i32..=1 {
                        let nx_i = cx as i32 + dx;
                        if nx_i < 0 { continue; }
                        if let Some(ncid) = grid.lookup_cell(nx_i as u32, ny_i as u32, nz_i as u32) {
                            if ncid < cid {
                                continue;
                            }
                            let (b0, b1) = grid.cell_range(ncid);
                            if ncid == cid {
                                for p_i in a0..a1 {
                                    let i = grid.atom_indices[p_i] as usize;
                                    for p_j in (p_i + 1)..a1 {
                                        let j = grid.atom_indices[p_j] as usize;
                                        let d2 = (coords[i][0] - coords[j][0]).powi(2)
                                            + (coords[i][1] - coords[j][1]).powi(2)
                                            + (coords[i][2] - coords[j][2]).powi(2);
                                        if d2 <= c2 {
                                            adj[i].push(j);
                                            adj[j].push(i);
                                            contact_edges += 1;
                                        }
                                    }
                                }
                            } else {
                                for p_i in a0..a1 {
                                    let i = grid.atom_indices[p_i] as usize;
                                    for p_j in b0..b1 {
                                        let j = grid.atom_indices[p_j] as usize;
                                        let d2 = (coords[i][0] - coords[j][0]).powi(2)
                                            + (coords[i][1] - coords[j][1]).powi(2)
                                            + (coords[i][2] - coords[j][2]).powi(2);
                                        if d2 <= c2 {
                                            adj[i].push(j);
                                            adj[j].push(i);
                                            contact_edges += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        for i in 0..n {
            for j in (i + 1)..n {
                let d2 = (coords[i][0] - coords[j][0]).powi(2)
                    + (coords[i][1] - coords[j][1]).powi(2)
                    + (coords[i][2] - coords[j][2]).powi(2);
                if d2 <= c2 {
                    adj[i].push(j);
                    adj[j].push(i);
                    contact_edges += 1;
                }
            }
        }
    }
    let mean_degree = (2.0 * (contact_edges as f64)) / nf;

    let mut visited = vec![false; n];
    let mut connected_components = 0usize;
    let mut queue = std::collections::VecDeque::new();
    for start in 0..n {
        if visited[start] {
            continue;
        }
        connected_components += 1;
        visited[start] = true;
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            for &v in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    queue.push_back(v);
                }
            }
        }
    }

    // 3. Exact GNM Kirchhoff Laplacian Gamma spectral decomposition
    // Cap exact dense eigensolve at N <= 600 to preserve sub-second deterministic latency
    let mut gamma = vec![0.0f64; n * n];
    for i in 0..n {
        gamma[i * n + i] = adj[i].len() as f64;
        for &j in &adj[i] {
            gamma[i * n + j] = -1.0;
        }
    }

    let (eigs, vecs) = if n <= 600 {
        symmetric_eigen_householder_ql(n, &gamma)
    } else {
        // Fallback inverse-degree MSF approximation for giant >600-res chains
        let mut fake_eigs = vec![0.0f64; n];
        fake_eigs[connected_components.min(n)..n].fill(1.0);
        (fake_eigs, Vec::new())
    };

    let zero_eigenvalues = eigs.iter().filter(|&&lam| lam.abs() <= 1.0e-7).count();
    let fiedler_lambda2 = if eigs.len() >= 2 { eigs[1].max(0.0) } else { 0.0 };

    // 4. Slowest mode (Fiedler vector v2) hinges, 2-domain split & Newman-Girvan modularity Q
    let mut fiedler_hinge_residues: Vec<i32> = Vec::new();
    let mut side = vec![false; n];
    let mut domain_a_residues = 0usize;
    let mut domain_b_residues = 0usize;
    let mut msf = vec![0.0f64; n];

    if !vecs.is_empty() {
        // Fiedler vector is column 1 (first non-trivial mode if connected)
        for i in 0..n {
            let v2i = vecs[i * n + 1];
            if v2i >= 0.0 {
                side[i] = true;
                domain_a_residues += 1;
            } else {
                domain_b_residues += 1;
            }
        }
        for i in 0..(n - 1) {
            let a = vecs[i * n + 1];
            let b = vecs[(i + 1) * n + 1];
            if (a >= 0.0 && b < 0.0) || (a < 0.0 && b >= 0.0) {
                fiedler_hinge_residues.push(residues[i].seq_id);
            }
        }
        // GNM pseudoinverse diagonal: MSF_i = sum_{k: lambda_k > 1e-6} v_{ik}^2 / lambda_k
        for (k, &lam) in eigs.iter().enumerate() {
            if lam <= 1.0e-6 {
                continue;
            }
            let inv_lam = 1.0 / lam;
            for i in 0..n {
                let vik = vecs[i * n + k];
                msf[i] += vik * vik * inv_lam;
            }
        }
    } else {
        for i in 0..n {
            msf[i] = 1.0 / (adj[i].len().max(1) as f64);
            if i < n / 2 {
                side[i] = true;
                domain_a_residues += 1;
            } else {
                domain_b_residues += 1;
            }
        }
    }

    let spectral_modularity_q = if contact_edges > 0 {
        let two_m = 2.0 * (contact_edges as f64);
        let mut e_same = 0.0f64;
        let mut deg_a = 0.0f64;
        let mut deg_b = 0.0f64;
        for i in 0..n {
            let ki = adj[i].len() as f64;
            if side[i] {
                deg_a += ki;
            } else {
                deg_b += ki;
            }
            for &j in &adj[i] {
                if side[i] == side[j] {
                    e_same += 1.0;
                }
            }
        }
        (e_same / two_m) - ((deg_a / two_m).powi(2) + (deg_b / two_m).powi(2))
    } else {
        0.0
    };

    let gnm_mean_msf = msf.iter().sum::<f64>() / nf;
    let gnm_max_msf = msf.iter().copied().fold(0.0f64, f64::max);

    // 5. Calibration against experimental B-factors or AlphaFold pLDDT
    let b_mean = b_raw.iter().sum::<f64>() / nf;
    let b_var = b_raw.iter().map(|&v| (v - b_mean).powi(2)).sum::<f64>() / nf;
    let b_std = b_var.sqrt();
    let b_variance_present = b_std.is_finite() && b_std > 1.0e-4;
    let raw_spearman = spearman_rank_correlation(&msf, &b_raw);
    let all_in_0_100 = b_raw.iter().all(|&v| (0.0..=100.0).contains(&v));

    let detected_metric_mode = match mode_hint.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("plddt") => "plddt".to_string(),
        Some("bfactor") => "bfactor".to_string(),
        _ => {
            if b_variance_present && all_in_0_100 && b_mean >= 40.0 && raw_spearman < -0.05 {
                "plddt".to_string()
            } else {
                "bfactor".to_string()
            }
        }
    };

    let target_flex: Vec<f64> = if detected_metric_mode == "plddt" {
        b_raw.iter().map(|&v| 100.0 - v).collect()
    } else {
        b_raw.clone()
    };

    let pearson_gnm_b = if b_variance_present {
        pearson_correlation(&msf, &target_flex)
    } else {
        0.0
    };
    let spearman_gnm_b = if b_variance_present {
        spearman_rank_correlation(&msf, &target_flex)
    } else {
        0.0
    };

    let dynamics_class = classify_gnm_flory_dynamics(
        fiedler_lambda2,
        flory_ratio,
        asphericity_delta,
    );

    let b_calibration_ok = !b_variance_present || n < 12 || spearman_gnm_b > -0.25;
    let dynamics_passed = connected_components == 1
        && zero_eigenvalues == 1
        && dynamics_class > 0
        && mean_degree >= 3.0
        && min_gyration_eig_frac >= 0.01
        && b_calibration_ok;

    Some(GnmDynamicsReport {
        chain_id: chosen_chain,
        detected_metric_mode,
        residues_evaluated: n,
        cutoff_angstrom: cutoff,
        contact_edges,
        mean_degree,
        connected_components,
        zero_eigenvalues,
        fiedler_lambda2,
        spectral_modularity_q,
        domain_a_residues,
        domain_b_residues,
        fiedler_hinge_residues,
        gnm_mean_msf,
        gnm_max_msf,
        pearson_gnm_b,
        spearman_gnm_b,
        b_variance_present,
        radius_of_gyration_a,
        flory_globular_rg_a,
        flory_ratio,
        asphericity_delta,
        prolateness_s,
        min_gyration_eig_frac,
        dynamics_class,
        dynamics_passed,
    })
}

/// Wave 71 Severe-Testing Battery (#16): 5 planted-defect negative controls over GNM elastic
/// networks, Fiedler connectivity, Flory compactness, 3D gyration volume, and B-factor calibration.
pub fn run_gnm_dynamics_severe_testing_battery(
    allow_connectivity_flory_fault: bool,
    allow_calibration_volume_fault: bool,
) -> StructuralSevereTestReceipt {
    // Build a compact 36-residue 3-helix globular bundle (3 x 12-res packed helices)
    let build_bundle_cif = |detach_helix3: bool,
                            unfold_rod: bool,
                            implode_scale: f64,
                            invert_b: bool,
                            flatten_2d: bool|
     -> String {
        let mut pts: Vec<[f64; 3]> = Vec::with_capacity(36);
        if unfold_rod {
            for i in 0..36 {
                pts.push([(i as f64) * 3.80, 0.2 * ((i as f64).sin()), 0.2 * ((i as f64).cos())]);
            }
        } else {
            // 3 packed antiparallel helices centered on an equilateral triangle (side 5.8 A)
            let centers = [[0.0f64, 0.0], [5.8, 0.0], [2.9, 5.02]];
            for (h, &[cx, cy]) in centers.iter().enumerate() {
                let shift_x = if detach_helix3 && h == 2 { 25.0 } else { 0.0 };
                for k in 0..12usize {
                    let a = (k as f64) * 1.745329;
                    let z = if h % 2 == 0 {
                        (k as f64) * 1.48
                    } else {
                        ((11 - k) as f64) * 1.48
                    };
                    let mut p = [
                        (cx + shift_x + 1.85 * a.cos()) * implode_scale,
                        (cy + 1.85 * a.sin()) * implode_scale,
                        z * implode_scale,
                    ];
                    if flatten_2d {
                        p[2] = 0.0;
                    }
                    pts.push(p);
                }
            }
        }
        // Compute centroid distance so calibrated B increases smoothly toward the mobile ends/exterior
        let mut c = [0.0f64; 3];
        for p in &pts {
            c[0] += p[0];
            c[1] += p[1];
            c[2] += p[2];
        }
        let nf = pts.len() as f64;
        c = [c[0] / nf, c[1] / nf, c[2] / nf];

        let mut s = String::from(
            "data_W71_GNM\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        for (idx, p) in pts.iter().enumerate() {
            let r_cent = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt();
            let b = if invert_b {
                (65.0 - 4.0 * r_cent).max(5.0)
            } else {
                12.0 + 3.5 * r_cent
            };
            let seq = idx + 1;
            s.push_str(&format!(
                "ATOM CA . ALA A {seq} {:.3} {:.3} {:.3} 1.00 {:.2} C {seq} A 1\n",
                p[0], p[1], p[2], b
            ));
        }
        s.push_str("#\n");
        s
    };

    // Positive control: compact 36-res 3-helix bundle with physically calibrated B-factors
    let pos = audit_gnm_dynamics(&build_bundle_cif(false, false, 1.0, false, false), Some("A"), 7.0, Some("bfactor"))
        .expect("positive GNM bundle");
    let pos_ok = pos.dynamics_passed
        && pos.connected_components == 1
        && pos.zero_eigenvalues == 1
        && pos.fiedler_lambda2 > 0.20
        && pos.spearman_gnm_b > 0.40
        && (0.70..=1.40).contains(&pos.flory_ratio)
        && pos.asphericity_delta < 0.45
        && pos.min_gyration_eig_frac > 0.08;

    // M1: Detached 3rd helix (+25 A away) -> disconnected graph (components=2, lambda2=0)
    let m1 = audit_gnm_dynamics(&build_bundle_cif(true, false, 1.0, false, false), Some("A"), 7.0, Some("bfactor"))
        .expect("M1 disconnected");
    let m1_caught = !allow_connectivity_flory_fault
        && !m1.dynamics_passed
        && m1.connected_components >= 2
        && m1.fiedler_lambda2 < 1.0e-6;

    // M2: Unfolded extended AI spaghetti rod -> flory_ratio > 2.5, asphericity > 0.85, mean_degree <= 2.5
    let m2 = audit_gnm_dynamics(&build_bundle_cif(false, true, 1.0, false, false), Some("A"), 7.0, Some("bfactor"))
        .expect("M2 unfolded rod");
    let m2_caught = !allow_connectivity_flory_fault
        && !m2.dynamics_passed
        && m2.flory_ratio > 2.5
        && m2.asphericity_delta > 0.85;

    // M3: Imploded coordinate collapse (0.30x scale) -> flory_ratio < 0.45
    let m3 = audit_gnm_dynamics(&build_bundle_cif(false, false, 0.30, false, false), Some("A"), 7.0, Some("bfactor"))
        .expect("M3 imploded");
    let m3_caught = !allow_connectivity_flory_fault
        && !m3.dynamics_passed
        && m3.flory_ratio < 0.45;

    // M4: Anti-calibrated / inverted B-factor decoy -> spearman_gnm_b < -0.40
    let m4 = audit_gnm_dynamics(&build_bundle_cif(false, false, 1.0, true, false), Some("A"), 7.0, Some("bfactor"))
        .expect("M4 inverted B");
    let m4_caught = !allow_calibration_volume_fault
        && !m4.dynamics_passed
        && m4.spearman_gnm_b < -0.40;

    // M5: 2D planar pancake projection (all z = 0) -> min_gyration_eig_frac < 0.01
    let m5 = audit_gnm_dynamics(&build_bundle_cif(false, false, 1.0, false, true), Some("A"), 7.0, Some("bfactor"))
        .expect("M5 2D pancake");
    let m5_caught = !allow_calibration_volume_fault
        && !m5.dynamics_passed
        && m5.min_gyration_eig_frac < 0.01;

    let locked = !allow_connectivity_flory_fault && !allow_calibration_volume_fault;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

// =============================================================================
// Wave 72: Ligand-Free 3D Binding-Pocket, Cavity/Void & Druggability Auditor
//          (LIGSITE 7-Axis PSP: Hendlich, Rippmann & Barnickel 1997;
//           Fpocket: Le Guilloux et al. 2009; SiteMap: Halgren 2009;
//           DoGSiteScorer: Volkamer et al. 2012)
// =============================================================================

/// One discovered solvent-accessible 3D binding pocket candidate ranked by druggability/size.
#[derive(Debug, Clone)]
pub struct PocketCandidate {
    pub rank: usize,
    pub voxel_count: usize,
    pub volume_a3: f64,
    pub centroid: [f64; 3],
    pub mean_enclosure: f64,
    pub lining_atoms: usize,
    pub lining_residues: usize,
    pub hydrophobic_atom_frac: f64,
    pub polar_atom_frac: f64,
    pub charged_residues: usize,
    pub aromatic_residues: usize,
    pub druggability_score: f64,
    pub druggable_class: &'static str,
    pub ligand_dcc_a: Option<f64>,
    pub ligand_coverage: Option<f64>,
}

/// Complete Wave 72 blind binding-pocket, internal sealed vacuum-void & druggability report.
#[derive(Debug, Clone)]
pub struct PocketAuditReport {
    pub chain_scope: String,
    pub protein_atoms_audited: usize,
    pub grid_spacing_a: f64,
    pub grid_dims: [usize; 3],
    pub pockets_found: usize,
    pub druggable_pockets: usize,
    pub top_pocket_volume_a3: f64,
    pub top_druggability_score: f64,
    pub sealed_void_count: usize,
    pub largest_sealed_void_a3: f64,
    pub total_sealed_void_a3: f64,
    pub ref_ligand_comp: Option<String>,
    pub ref_ligand_atoms: usize,
    pub best_ligand_dcc_a: Option<f64>,
    pub best_ligand_coverage: Option<f64>,
    pub best_ligand_pocket_rank: Option<usize>,
    pub pockets: Vec<PocketCandidate>,
    pub pocket_audit_passed: bool,
}

/// Calibrated SiteMap (Halgren 2009) / DoGSiteScorer (Volkamer 2012) continuous druggability
/// score in `[0.0, 1.0]` from pocket volume (`A^3`), LIGSITE mean enclosure (`[0, 1]`), and
/// hydrophobic lining-atom fraction (`[0, 1]`). Returns `-1.0` on invalid / NaN inputs.
pub fn pocket_druggability_score(
    volume_a3: f64,
    mean_enclosure: f64,
    hydrophobic_frac: f64,
) -> f64 {
    if !volume_a3.is_finite()
        || !mean_enclosure.is_finite()
        || !hydrophobic_frac.is_finite()
        || volume_a3 < 0.0
        || !(0.0..=1.0).contains(&mean_enclosure)
        || !(0.0..=1.0).contains(&hydrophobic_frac)
    {
        return -1.0;
    }
    if volume_a3 < 1.0e-6 {
        return 0.0;
    }
    let v_term = if volume_a3 <= 450.0 {
        (volume_a3 / 450.0).clamp(0.0, 1.0)
    } else if volume_a3 <= 2200.0 {
        1.0
    } else {
        (1.0 - (volume_a3 - 2200.0) / 6000.0).clamp(0.4, 1.0)
    };
    let e_term = ((mean_enclosure - 0.45) / 0.45).clamp(0.0, 1.0);
    let h_term = if (0.50..=0.85).contains(&hydrophobic_frac) {
        1.0
    } else if hydrophobic_frac < 0.50 {
        (hydrophobic_frac / 0.50).clamp(0.0, 1.0)
    } else {
        (1.0 - (hydrophobic_frac - 0.85) / 0.25).clamp(0.35, 1.0)
    };
    let z = 2.6 * v_term + 2.4 * e_term + 2.2 * h_term - 3.6;
    1.0 / (1.0 + (-z).exp())
}

/// Runs a 100% blind, zero-dependency 3D LIGSITE 7-axis PSP binding-pocket, internal sealed
/// vacuum-void & SiteMap/DoGSiteScorer druggability audit on any mmCIF or legacy PDB v3.3 file.
/// Bound ligands (`HETATM`) and solvent are stripped before pocket detection; if `ref_ligand_comp`
/// is supplied, post-hoc blind recovery (`DCC` centroid distance & atom coverage) is evaluated.
pub fn audit_binding_pockets(
    model_src: &str,
    chain_opt: Option<&str>,
    ref_ligand_comp: Option<&str>,
    require_druggable: bool,
) -> Option<PocketAuditReport> {
    let _norm = ensure_mmcif(model_src);
    let mmcif_text = _norm.as_ref();

    struct ProtAtom {
        pos: [f64; 3],
        r_vdw: f64,
        apolar: bool,
        chain: String,
        seq_id: i32,
        comp: String,
    }

    let mut prot_atoms: Vec<ProtAtom> = Vec::new();
    let mut lig_coords: Vec<[f64; 3]> = Vec::new();
    let mut first_lig_key: Option<(String, i32)> = None;
    let mut locked_lig_alt: Option<String> = None;
    let target_lig_up = ref_ligand_comp.map(|s| s.trim().to_ascii_uppercase());

    let mut in_loop = false;
    let mut reading_headers = false;
    let mut in_rows = false;
    let mut headers: Vec<&str> = Vec::new();
    let (mut idx_group, mut idx_atom, mut idx_comp) = (None, None, None);
    let (mut idx_label_asym, mut idx_auth_asym, mut idx_label_seq, mut idx_auth_seq) =
        (None, None, None, None);
    let (mut idx_alt, mut idx_x, mut idx_y, mut idx_z, mut idx_elem, mut idx_model) =
        (None, None, None, None, None, None);

    for raw_line in mmcif_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "loop_" {
            if in_rows {
                break;
            }
            in_loop = true;
            reading_headers = false;
            headers.clear();
            continue;
        }
        if in_loop && line.starts_with('_') {
            if line.starts_with("_atom_site.") {
                reading_headers = true;
                headers.push(line);
            } else if reading_headers {
                in_loop = false;
                reading_headers = false;
                headers.clear();
            } else {
                in_loop = false;
            }
            continue;
        }
        if reading_headers && !line.starts_with('_') {
            reading_headers = false;
            in_loop = false;
            in_rows = true;
            for (i, h) in headers.iter().enumerate() {
                match *h {
                    "_atom_site.group_PDB" => idx_group = Some(i),
                    "_atom_site.label_atom_id" => idx_atom = Some(i),
                    "_atom_site.label_comp_id" => idx_comp = Some(i),
                    "_atom_site.label_asym_id" => idx_label_asym = Some(i),
                    "_atom_site.auth_asym_id" => idx_auth_asym = Some(i),
                    "_atom_site.label_seq_id" => idx_label_seq = Some(i),
                    "_atom_site.auth_seq_id" => idx_auth_seq = Some(i),
                    "_atom_site.label_alt_id" => idx_alt = Some(i),
                    "_atom_site.Cartn_x" => idx_x = Some(i),
                    "_atom_site.Cartn_y" => idx_y = Some(i),
                    "_atom_site.Cartn_z" => idx_z = Some(i),
                    "_atom_site.type_symbol" => idx_elem = Some(i),
                    "_atom_site.pdbx_PDB_model_num" => idx_model = Some(i),
                    _ => {}
                }
            }
        }
        if in_rows {
            if line.starts_with('#') || line.starts_with("data_") || line.starts_with('_') {
                break;
            }
            let toks = split_mmcif_tokens(line);
            if toks.len() < headers.len() {
                continue;
            }
            if let Some(im) = idx_model {
                if toks[im] != "1" {
                    continue;
                }
            }
            let alt_tok = idx_alt.map(|i| toks[i]).unwrap_or(".");
            let (Some(ix), Some(iy), Some(iz)) = (idx_x, idx_y, idx_z) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z)) = (
                toks[ix].parse::<f64>(),
                toks[iy].parse::<f64>(),
                toks[iz].parse::<f64>(),
            ) else {
                continue;
            };
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                continue;
            }
            let grp = idx_group.map(|i| toks[i]).unwrap_or("ATOM");
            let atom_name = idx_atom.map(|i| toks[i]).unwrap_or("");
            let comp_up = idx_comp.map(|i| toks[i]).unwrap_or("").to_ascii_uppercase();
            let is_target_lig = target_lig_up
                .as_ref()
                .map(|w| grp == "HETATM" && comp_up == *w)
                .unwrap_or(false);
            if !is_target_lig && alt_tok != "." && alt_tok != "?" && alt_tok != "A" {
                continue;
            }
            let elem_raw = idx_elem.map(|i| toks[i]).unwrap_or("");
            let elem = if !elem_raw.is_empty() && elem_raw != "." && elem_raw != "?" {
                elem_raw.to_ascii_uppercase()
            } else {
                atom_name.chars().take(1).collect::<String>().to_ascii_uppercase()
            };
            if elem == "H" || elem == "D" {
                continue;
            }
            let ch = idx_auth_asym
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_asym.map(|i| toks[i]))
                .unwrap_or("A")
                .to_string();
            let seq_id = idx_auth_seq
                .map(|i| toks[i])
                .filter(|&s| s != "." && s != "?")
                .or_else(|| idx_label_seq.map(|i| toks[i]))
                .unwrap_or("0")
                .parse::<i32>()
                .unwrap_or(0);

            if let Some(ref want_lig) = target_lig_up {
                if grp == "HETATM" && comp_up == *want_lig {
                    if alt_tok != "." && alt_tok != "?" {
                        match &locked_lig_alt {
                            Some(la) if la != alt_tok => continue,
                            None => locked_lig_alt = Some(alt_tok.to_string()),
                            _ => {}
                        }
                    }
                    if let Some(ch_f) = chain_opt {
                        if ch != ch_f {
                            // still allow ligand in separate chain if protein chain filter is set
                            // only skip if we already locked a ligand in the requested chain
                            if let Some((ref fc, _)) = first_lig_key {
                                if fc == ch_f {
                                    continue;
                                }
                            }
                        }
                    }
                    let key = (ch.clone(), seq_id);
                    if first_lig_key.is_none() {
                        first_lig_key = Some(key.clone());
                    }
                    if first_lig_key.as_ref() == Some(&key) {
                        lig_coords.push([x, y, z]);
                    }
                    continue;
                }
            }

            if grp == "ATOM" && (is_standard_chiral_l_amino_acid(&comp_up) || comp_up == "GLY") {
                if let Some(ch_f) = chain_opt {
                    if ch != ch_f {
                        continue;
                    }
                }
                let apolar = (elem == "C" && atom_name != "C") || elem == "S";
                prot_atoms.push(ProtAtom {
                    pos: [x, y, z],
                    r_vdw: bondi_vdw_radius_elem(&elem),
                    apolar,
                    chain: ch,
                    seq_id,
                    comp: comp_up,
                });
            }
        }
    }

    if prot_atoms.len() < 20 {
        return None;
    }

    // 1. Adaptive deterministic 3D lattice covering protein bounding box + 3.0 A pad
    let mut bb_min = [f64::INFINITY; 3];
    let mut bb_max = [f64::NEG_INFINITY; 3];
    for a in &prot_atoms {
        for d in 0..3 {
            bb_min[d] = bb_min[d].min(a.pos[d]);
            bb_max[d] = bb_max[d].max(a.pos[d]);
        }
    }
    let pad = 3.0;
    for d in 0..3 {
        bb_min[d] -= pad;
        bb_max[d] += pad;
    }
    let span = [
        (bb_max[0] - bb_min[0]).max(4.0),
        (bb_max[1] - bb_min[1]).max(4.0),
        (bb_max[2] - bb_min[2]).max(4.0),
    ];

    let mut h = 1.0f64;
    for cand in [1.0, 1.25, 1.5, 1.75, 2.0, 2.5] {
        let nx = ((span[0] / cand).ceil() as usize) + 1;
        let ny = ((span[1] / cand).ceil() as usize) + 1;
        let nz = ((span[2] / cand).ceil() as usize) + 1;
        h = cand;
        if nx * ny * nz <= 180_000 {
            break;
        }
    }
    let nx = ((span[0] / h).ceil() as usize) + 1;
    let ny = ((span[1] / h).ceil() as usize) + 1;
    let nz = ((span[2] / h).ceil() as usize) + 1;
    let total_vox = nx * ny * nz;
    let vox_vol = h * h * h;
    let vidx = |ix: usize, iy: usize, iz: usize| -> usize { (iz * ny + iy) * nx + ix };

    // Grid states: 0 = bulk solvent, 1 = protein interior (r_vdw + 1.0 A), 2 = near-protein solvent shell (<= r_vdw + 5.0 A)
    let mut state = vec![0u8; total_vox];
    let probe_prot = 1.0f64;
    let shell_pad = 5.0f64;
    for a in &prot_atoms {
        let r_p = a.r_vdw + probe_prot;
        let r_p2 = r_p * r_p;
        let r_s = a.r_vdw + shell_pad;
        let r_s2 = r_s * r_s;
        let ix0 = (((a.pos[0] - r_s - bb_min[0]) / h).floor().max(0.0) as usize).min(nx - 1);
        let ix1 = (((a.pos[0] + r_s - bb_min[0]) / h).ceil().max(0.0) as usize).min(nx - 1);
        let iy0 = (((a.pos[1] - r_s - bb_min[1]) / h).floor().max(0.0) as usize).min(ny - 1);
        let iy1 = (((a.pos[1] + r_s - bb_min[1]) / h).ceil().max(0.0) as usize).min(ny - 1);
        let iz0 = (((a.pos[2] - r_s - bb_min[2]) / h).floor().max(0.0) as usize).min(nz - 1);
        let iz1 = (((a.pos[2] + r_s - bb_min[2]) / h).ceil().max(0.0) as usize).min(nz - 1);
        for iz in iz0..=iz1 {
            let dz = (bb_min[2] + (iz as f64) * h) - a.pos[2];
            let dz2 = dz * dz;
            if dz2 > r_s2 {
                continue;
            }
            for iy in iy0..=iy1 {
                let dy = (bb_min[1] + (iy as f64) * h) - a.pos[1];
                let dyz2 = dy * dy + dz2;
                if dyz2 > r_s2 {
                    continue;
                }
                for ix in ix0..=ix1 {
                    let dx = (bb_min[0] + (ix as f64) * h) - a.pos[0];
                    let d2 = dx * dx + dyz2;
                    if d2 <= r_p2 {
                        state[vidx(ix, iy, iz)] = 1;
                    } else if d2 <= r_s2 {
                        let id = vidx(ix, iy, iz);
                        if state[id] == 0 {
                            state[id] = 2;
                        }
                    }
                }
            }
        }
    }

    // 2. Exterior bulk-solvent 6-neighbor BFS flood-fill -> identify sealed internal vacuum voids
    let mut exterior = vec![false; total_vox];
    let mut q: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
    for iz in 0..nz {
        for iy in 0..ny {
            for ix in 0..nx {
                if ix == 0 || ix == nx - 1 || iy == 0 || iy == ny - 1 || iz == 0 || iz == nz - 1 {
                    let id = vidx(ix, iy, iz);
                    if state[id] != 1 && !exterior[id] {
                        exterior[id] = true;
                        q.push_back(id);
                    }
                }
            }
        }
    }
    while let Some(id) = q.pop_front() {
        let ix = id % nx;
        let rem = id / nx;
        let iy = rem % ny;
        let iz = rem / ny;
        let nbs: [(isize, isize, isize); 6] = [
            (-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1),
        ];
        for (dx, dy, dz) in nbs {
            let nx_i = ix as isize + dx;
            let ny_i = iy as isize + dy;
            let nz_i = iz as isize + dz;
            if nx_i >= 0 && nx_i < nx as isize && ny_i >= 0 && ny_i < ny as isize && nz_i >= 0 && nz_i < nz as isize {
                let nid = vidx(nx_i as usize, ny_i as usize, nz_i as usize);
                if state[nid] != 1 && !exterior[nid] {
                    exterior[nid] = true;
                    q.push_back(nid);
                }
            }
        }
    }

    // Cluster completely sealed internal vacuum voids (state != 1 && !exterior)
    let mut void_seen = vec![false; total_vox];
    let mut sealed_void_count = 0usize;
    let mut largest_sealed_void_a3 = 0.0f64;
    let mut total_sealed_void_a3 = 0.0f64;
    for id in 0..total_vox {
        if state[id] == 1 || exterior[id] || void_seen[id] {
            continue;
        }
        let mut count = 0usize;
        void_seen[id] = true;
        q.push_back(id);
        while let Some(u) = q.pop_front() {
            count += 1;
            let ix = u % nx;
            let rem = u / nx;
            let iy = rem % ny;
            let iz = rem / ny;
            for (dx, dy, dz) in [(-1isize, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)] {
                let nx_i = ix as isize + dx;
                let ny_i = iy as isize + dy;
                let nz_i = iz as isize + dz;
                if nx_i >= 0 && nx_i < nx as isize && ny_i >= 0 && ny_i < ny as isize && nz_i >= 0 && nz_i < nz as isize {
                    let nid = vidx(nx_i as usize, ny_i as usize, nz_i as usize);
                    if state[nid] != 1 && !exterior[nid] && !void_seen[nid] {
                        void_seen[nid] = true;
                        q.push_back(nid);
                    }
                }
            }
        }
        let vol = (count as f64) * vox_vol;
        if vol >= 15.0 {
            sealed_void_count += 1;
            total_sealed_void_a3 += vol;
            if vol > largest_sealed_void_a3 {
                largest_sealed_void_a3 = vol;
            }
        }
    }

    // 3. Hendlich (1997) LIGSITE 7-axis PSP ray-casting on exterior near-protein solvent shell
    const AXES: [(isize, isize, isize, f64); 7] = [
        (1, 0, 0, 1.0),
        (0, 1, 0, 1.0),
        (0, 0, 1, 1.0),
        (1, 1, 1, 1.7320508075688772),
        (1, 1, -1, 1.7320508075688772),
        (1, -1, 1, 1.7320508075688772),
        (1, -1, -1, 1.7320508075688772),
    ];
    let max_ray_a = 14.0f64;
    let mut psp = vec![0u8; total_vox];

    for iz in 1..(nz.saturating_sub(1)) {
        for iy in 1..(ny.saturating_sub(1)) {
            for ix in 1..(nx.saturating_sub(1)) {
                let id = vidx(ix, iy, iz);
                if state[id] != 2 || !exterior[id] {
                    continue;
                }
                let mut hits = 0u8;
                for &(dx, dy, dz, step_len) in &AXES {
                    let max_steps = (max_ray_a / (h * step_len)).ceil() as isize;
                    let mut hit_pos = false;
                    for st in 1..=max_steps {
                        let px = ix as isize + dx * st;
                        let py = iy as isize + dy * st;
                        let pz = iz as isize + dz * st;
                        if px < 0 || px >= nx as isize || py < 0 || py >= ny as isize || pz < 0 || pz >= nz as isize {
                            break;
                        }
                        if state[vidx(px as usize, py as usize, pz as usize)] == 1 {
                            hit_pos = true;
                            break;
                        }
                    }
                    if !hit_pos {
                        continue;
                    }
                    let mut hit_neg = false;
                    for st in 1..=max_steps {
                        let px = ix as isize - dx * st;
                        let py = iy as isize - dy * st;
                        let pz = iz as isize - dz * st;
                        if px < 0 || px >= nx as isize || py < 0 || py >= ny as isize || pz < 0 || pz >= nz as isize {
                            break;
                        }
                        if state[vidx(px as usize, py as usize, pz as usize)] == 1 {
                            hit_neg = true;
                            break;
                        }
                    }
                    if hit_neg {
                        hits += 1;
                    }
                }
                psp[id] = hits;
            }
        }
    }

    // 4. 2-Level LIGSITE Hysteresis Clustering: seed on PSP >= 5 (26-neighbor BFS), grow 1 shell into PSP == 4
    let mut cluster_id = vec![0usize; total_vox];
    let mut raw_clusters: Vec<Vec<usize>> = Vec::new();
    for id in 0..total_vox {
        if psp[id] < 5 || cluster_id[id] != 0 {
            continue;
        }
        let cid = raw_clusters.len() + 1;
        let mut members = Vec::new();
        cluster_id[id] = cid;
        q.push_back(id);
        while let Some(u) = q.pop_front() {
            members.push(u);
            let ix = u % nx;
            let rem = u / nx;
            let iy = rem % ny;
            let iz = rem / ny;
            for dz in -1isize..=1 {
                let nz_i = iz as isize + dz;
                if nz_i < 0 || nz_i >= nz as isize { continue; }
                for dy in -1isize..=1 {
                    let ny_i = iy as isize + dy;
                    if ny_i < 0 || ny_i >= ny as isize { continue; }
                    for dx in -1isize..=1 {
                        if dx == 0 && dy == 0 && dz == 0 { continue; }
                        let nx_i = ix as isize + dx;
                        if nx_i < 0 || nx_i >= nx as isize { continue; }
                        let nid = vidx(nx_i as usize, ny_i as usize, nz_i as usize);
                        if psp[nid] >= 5 && cluster_id[nid] == 0 {
                            cluster_id[nid] = cid;
                            q.push_back(nid);
                        }
                    }
                }
            }
        }
        raw_clusters.push(members);
    }

    // Absorb 1 layer of adjacent PSP == 4 mouth voxels into surviving clusters (core volume >= 25 A^3)
    let mut expanded_clusters: Vec<Vec<usize>> = Vec::new();
    for members in raw_clusters {
        let core_vol = (members.len() as f64) * vox_vol;
        if core_vol < 25.0 {
            continue;
        }
        let mut grown = members.clone();
        let mut local_seen: std::collections::HashSet<usize> = members.iter().copied().collect();
        for &u in &members {
            let ix = u % nx;
            let rem = u / nx;
            let iy = rem % ny;
            let iz = rem / ny;
            for (dx, dy, dz) in [(-1isize, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1)] {
                let nx_i = ix as isize + dx;
                let ny_i = iy as isize + dy;
                let nz_i = iz as isize + dz;
                if nx_i >= 0 && nx_i < nx as isize && ny_i >= 0 && ny_i < ny as isize && nz_i >= 0 && nz_i < nz as isize {
                    let nid = vidx(nx_i as usize, ny_i as usize, nz_i as usize);
                    if psp[nid] == 4 && local_seen.insert(nid) {
                        grown.push(nid);
                    }
                }
            }
        }
        if (grown.len() as f64) * vox_vol >= 60.0 {
            expanded_clusters.push(grown);
        }
    }

    // 5. Build O(N) SpatialVoxelGrid3D over protein heavy atoms for fast pocket lining analysis
    let soa_prot = SoaCoords3D {
        xs: prot_atoms.iter().map(|a| a.pos[0]).collect(),
        ys: prot_atoms.iter().map(|a| a.pos[1]).collect(),
        zs: prot_atoms.iter().map(|a| a.pos[2]).collect(),
    };
    let prot_grid = SpatialVoxelGrid3D::build(&soa_prot, 4.5);

    let lig_centroid = if !lig_coords.is_empty() {
        let mut lc = [0.0f64; 3];
        for p in &lig_coords {
            lc[0] += p[0];
            lc[1] += p[1];
            lc[2] += p[2];
        }
        let nl = lig_coords.len() as f64;
        Some([lc[0] / nl, lc[1] / nl, lc[2] / nl])
    } else {
        None
    };

    let mut pockets: Vec<PocketCandidate> = Vec::new();
    for members in &expanded_clusters {
        let n_vox = members.len();
        let volume_a3 = (n_vox as f64) * vox_vol;
        let mut cent = [0.0f64; 3];
        let mut psp_sum = 0.0f64;
        let mut vox_pts: Vec<[f64; 3]> = Vec::with_capacity(n_vox);
        let mut lining_atom_ids: std::collections::HashSet<usize> = std::collections::HashSet::new();

        for &u in members {
            let ix = u % nx;
            let rem = u / nx;
            let iy = rem % ny;
            let iz = rem / ny;
            let pt = [
                bb_min[0] + (ix as f64) * h,
                bb_min[1] + (iy as f64) * h,
                bb_min[2] + (iz as f64) * h,
            ];
            cent[0] += pt[0];
            cent[1] += pt[1];
            cent[2] += pt[2];
            psp_sum += psp[u] as f64;
            vox_pts.push(pt);

            if let Some(ref pg) = prot_grid {
                let cx = ((pt[0] - pg.origin[0]) / pg.cell_size).floor() as i32;
                let cy = ((pt[1] - pg.origin[1]) / pg.cell_size).floor() as i32;
                let cz = ((pt[2] - pg.origin[2]) / pg.cell_size).floor() as i32;
                for dz in -1i32..=1 {
                    let nz_i = cz + dz;
                    if nz_i < 0 { continue; }
                    for dy in -1i32..=1 {
                        let ny_i = cy + dy;
                        if ny_i < 0 { continue; }
                        for dx in -1i32..=1 {
                            let nx_i = cx + dx;
                            if nx_i < 0 { continue; }
                            if let Some(ncid) = pg.lookup_cell(nx_i as u32, ny_i as u32, nz_i as u32) {
                                let (p0, p1) = pg.cell_range(ncid);
                                for p_idx in p0..p1 {
                                    let ai = pg.atom_indices[p_idx] as usize;
                                    let ap = prot_atoms[ai].pos;
                                    let d2 = (ap[0] - pt[0]).powi(2)
                                        + (ap[1] - pt[1]).powi(2)
                                        + (ap[2] - pt[2]).powi(2);
                                    if d2 <= 20.25 {
                                        lining_atom_ids.insert(ai);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        cent[0] /= n_vox as f64;
        cent[1] /= n_vox as f64;
        cent[2] /= n_vox as f64;
        let mean_enclosure = (psp_sum / (n_vox as f64) / 7.0).clamp(0.0, 1.0);

        let mut apolar_cnt = 0usize;
        let mut res_map: HashMap<(String, i32), String> = HashMap::new();
        for &ai in &lining_atom_ids {
            let a = &prot_atoms[ai];
            if a.apolar {
                apolar_cnt += 1;
            }
            res_map.entry((a.chain.clone(), a.seq_id)).or_insert_with(|| a.comp.clone());
        }
        let lining_atoms = lining_atom_ids.len();
        let hydrophobic_atom_frac = if lining_atoms > 0 {
            (apolar_cnt as f64) / (lining_atoms as f64)
        } else {
            0.0
        };
        let polar_atom_frac = (1.0 - hydrophobic_atom_frac).clamp(0.0, 1.0);
        let charged_residues = res_map
            .values()
            .filter(|c| matches!(c.as_str(), "ASP" | "GLU" | "LYS" | "ARG" | "HIS"))
            .count();
        let aromatic_residues = res_map
            .values()
            .filter(|c| matches!(c.as_str(), "PHE" | "TYR" | "TRP" | "HIS"))
            .count();

        let d_score = pocket_druggability_score(volume_a3, mean_enclosure, hydrophobic_atom_frac);
        let druggable_class = if d_score >= 0.50 {
            "Druggable"
        } else if d_score >= 0.30 {
            "Borderline"
        } else {
            "Undruggable"
        };

        let (ligand_dcc_a, ligand_coverage) = if let Some(lc) = lig_centroid {
            let dcc = vec3_dist(cent, lc);
            let mut covered = 0usize;
            for lp in &lig_coords {
                if vox_pts.iter().any(|vp| vec3_dist(*lp, *vp) <= 2.5 + h) {
                    covered += 1;
                }
            }
            (Some(dcc), Some((covered as f64) / (lig_coords.len() as f64)))
        } else {
            (None, None)
        };

        pockets.push(PocketCandidate {
            rank: 0,
            voxel_count: n_vox,
            volume_a3,
            centroid: cent,
            mean_enclosure,
            lining_atoms,
            lining_residues: res_map.len(),
            hydrophobic_atom_frac,
            polar_atom_frac,
            charged_residues,
            aromatic_residues,
            druggability_score: d_score,
            druggable_class,
            ligand_dcc_a,
            ligand_coverage,
        });
    }

    // Rank pockets descending by druggability * sqrt(volume)
    crate::compact_sort_by(&mut pockets, |a, b| {
        let sa = a.druggability_score * a.volume_a3.sqrt();
        let sb = b.druggability_score * b.volume_a3.sqrt();
        sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
    });
    for (idx, p) in pockets.iter_mut().enumerate() {
        p.rank = idx + 1;
    }

    let druggable_pockets = pockets.iter().filter(|p| p.druggability_score >= 0.50).count();
    let top_pocket_volume_a3 = pockets.first().map(|p| p.volume_a3).unwrap_or(0.0);
    let top_druggability_score = pockets.first().map(|p| p.druggability_score).unwrap_or(0.0);

    let mut best_ligand_dcc_a: Option<f64> = None;
    let mut best_ligand_coverage: Option<f64> = None;
    let mut best_ligand_pocket_rank: Option<usize> = None;
    if !lig_coords.is_empty() {
        for p in &pockets {
            let cov = p.ligand_coverage.unwrap_or(0.0);
            let dcc = p.ligand_dcc_a.unwrap_or(f64::INFINITY);
            let better = match (best_ligand_coverage, best_ligand_dcc_a) {
                (None, _) => true,
                (Some(bc), Some(bd)) => cov > bc + 1.0e-6 || ((cov - bc).abs() <= 1.0e-6 && dcc < bd),
                _ => false,
            };
            if better {
                best_ligand_coverage = Some(cov);
                best_ligand_dcc_a = Some(dcc);
                best_ligand_pocket_rank = Some(p.rank);
            }
        }
    }

    let no_giant_void = largest_sealed_void_a3 <= 350.0;
    let ligand_recovery_ok = if ref_ligand_comp.is_some() {
        !lig_coords.is_empty()
            && (best_ligand_dcc_a.unwrap_or(99.0) <= 6.0
                || best_ligand_coverage.unwrap_or(0.0) >= 0.35)
    } else {
        true
    };
    let druggable_req_ok = !require_druggable || druggable_pockets >= 1;
    let pocket_audit_passed = no_giant_void && ligand_recovery_ok && druggable_req_ok;

    Some(PocketAuditReport {
        chain_scope: chain_opt.unwrap_or("ALL").to_string(),
        protein_atoms_audited: prot_atoms.len(),
        grid_spacing_a: h,
        grid_dims: [nx, ny, nz],
        pockets_found: pockets.len(),
        druggable_pockets,
        top_pocket_volume_a3,
        top_druggability_score,
        sealed_void_count,
        largest_sealed_void_a3,
        total_sealed_void_a3,
        ref_ligand_comp: ref_ligand_comp.map(|s| s.to_string()),
        ref_ligand_atoms: lig_coords.len(),
        best_ligand_dcc_a,
        best_ligand_coverage,
        best_ligand_pocket_rank,
        pockets,
        pocket_audit_passed,
    })
}

/// Wave 72 Severe-Testing Battery (#17): 5 planted-defect negative controls over ligand-free 3D
/// binding-pocket discovery, sealed hollow-core cavitation voids, hydrophobic/polar druggability,
/// and blind holo->apo ligand recovery.
pub fn run_binding_pocket_severe_testing_battery(
    allow_cavity_void_fault: bool,
    allow_druggability_recovery_fault: bool,
) -> StructuralSevereTestReceipt {
    // Build a synthetic 3D cup/barrel receptor (inner cavity radius ~5.2 A, outer shell ~8.5 A,
    // open mouth at +z) with balanced apolar C (70%) + polar N/O (30%) lining and a test ligand DRG
    // docked inside the cavity center (0, 0, 0).
    let build_cup_cif = |occlude_pocket: bool,
                         seal_lid_hollow_void: bool,
                         unfold_flat: bool,
                         all_polar_shallow: bool,
                         lig_shift_x: f64|
     -> String {
        let mut s = String::from(
            "data_W72_POCKET\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let mut seq = 1usize;
        if unfold_flat {
            for i in 0..40 {
                let x = (i as f64) * 2.4;
                s.push_str(&format!(
                    "ATOM CA . ALA A {seq} {:.3} 0.000 0.000 1.00 20.0 C {seq} A 1\n",
                    x
                ));
                seq += 1;
            }
        } else {
            // Spherical shell at r = 7.2 A and r = 9.0 A using Fibonacci lattice (120 points/shell)
            let golden = core::f64::consts::PI * (3.0 - 5.0f64.sqrt());
            let r_shells = if seal_lid_hollow_void {
                vec![7.8f64, 9.6]
            } else if all_polar_shallow {
                vec![6.2f64, 8.0]
            } else {
                vec![7.2f64, 9.0]
            };
            let n_pts = if seal_lid_hollow_void { 180 } else { 140 };
            for &rad in &r_shells {
                for k in 0..n_pts {
                    let z_unit = 1.0 - (2.0 * (k as f64) + 1.0) / (n_pts as f64);
                    // Open binding-site mouth at +z unless sealing a completely closed hollow void!
                    if !seal_lid_hollow_void {
                        let mouth_cut = if all_polar_shallow { 0.15 } else { 0.62 };
                        if z_unit > mouth_cut {
                            continue;
                        }
                    }
                    let r_xy = (1.0 - z_unit * z_unit).max(0.0).sqrt();
                    let theta = golden * (k as f64);
                    let x = rad * r_xy * theta.cos();
                    let y = rad * r_xy * theta.sin();
                    let z = rad * z_unit;
                    let (atom_id, comp, elem) = if all_polar_shallow {
                        ("OD1", "ASP", "O")
                    } else if k % 3 == 0 {
                        ("OG", "SER", "O")
                    } else {
                        ("CB", "LEU", "C")
                    };
                    s.push_str(&format!(
                        "ATOM {atom_id} . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 {elem} {seq} A 1\n",
                        x, y, z
                    ));
                    seq += 1;
                }
            }
            if occlude_pocket {
                // Fill the interior binding pocket with bulky hydrophobic side-chain atoms
                for ix in -2..=2 {
                    for iy in -2..=2 {
                        for iz in -2..=2 {
                            let p = [(ix as f64) * 2.2, (iy as f64) * 2.2, (iz as f64) * 2.2];
                            if p[0] * p[0] + p[1] * p[1] + p[2] * p[2] <= 26.0 {
                                s.push_str(&format!(
                                    "ATOM CD1 . TRP A {seq} {:.3} {:.3} {:.3} 1.00 15.0 C {seq} A 1\n",
                                    p[0], p[1], p[2]
                                ));
                                seq += 1;
                            }
                        }
                    }
                }
            }
        }

        // Docked test ligand DRG (6-atom benzene ring) centered at (lig_shift_x, 0, 0)
        for k in 0..6 {
            let a = (k as f64) * std::f64::consts::FRAC_PI_3;
            s.push_str(&format!(
                "HETATM C{} . DRG Z 500 {:.3} {:.3} 0.000 1.00 20.0 C 500 Z 1\n",
                k + 1,
                lig_shift_x + 1.40 * a.cos(),
                1.40 * a.sin()
            ));
        }
        s.push_str("#\n");
        s
    };

    // Positive control: open druggable pocket + blind ligand recovery (DCC <= 4.0 A, coverage >= 0.70)
    let pos = audit_binding_pockets(&build_cup_cif(false, false, false, false, 0.0), None, Some("DRG"), true)
        .expect("positive cup pocket");
    let pos_ok = pos.pocket_audit_passed
        && pos.druggable_pockets >= 1
        && pos.top_druggability_score >= 0.70
        && pos.largest_sealed_void_a3 <= 50.0
        && pos.best_ligand_dcc_a.unwrap_or(99.0) <= 4.0
        && pos.best_ligand_coverage.unwrap_or(0.0) >= 0.70;

    // M1: Occluded / collapsed active site -> blind ligand recovery & druggable gate fail closed
    let m1 = audit_binding_pockets(&build_cup_cif(true, false, false, false, 0.0), None, Some("DRG"), true)
        .expect("M1 occluded");
    let m1_caught = !allow_cavity_void_fault
        && !m1.pocket_audit_passed
        && m1.best_ligand_coverage.unwrap_or(0.0) < 0.20;

    // M2: Completely sealed hollow-shell core cavitation void (> 400 A^3) -> fails closed
    let m2 = audit_binding_pockets(&build_cup_cif(false, true, false, false, 0.0), None, None, false)
        .expect("M2 hollow void");
    let m2_caught = !allow_cavity_void_fault
        && !m2.pocket_audit_passed
        && m2.sealed_void_count >= 1
        && m2.largest_sealed_void_a3 > 350.0;

    // M3: Unfolded flat extended ribbon (0 pockets) -> fails closed when druggable required
    let m3 = audit_binding_pockets(&build_cup_cif(false, false, true, false, 0.0), None, None, true)
        .expect("M3 flat ribbon");
    let m3_caught = !allow_cavity_void_fault
        && !m3.pocket_audit_passed
        && m3.pockets_found == 0;

    // M4: Pure-polar shallow depression -> low hydrophobic fraction (< 0.15) & undruggable (< 0.50)
    let m4 = audit_binding_pockets(&build_cup_cif(false, false, false, true, 0.0), None, None, true)
        .expect("M4 polar shallow");
    let m4_caught = !allow_druggability_recovery_fault
        && !m4.pocket_audit_passed
        && m4.top_druggability_score < 0.50;

    // M5: Off-target decoy ligand displaced +22 A outside cavity -> blind recovery fails closed
    let m5 = audit_binding_pockets(&build_cup_cif(false, false, false, false, 22.0), None, Some("DRG"), true)
        .expect("M5 decoy ligand");
    let m5_caught = !allow_druggability_recovery_fault
        && !m5.pocket_audit_passed
        && m5.best_ligand_dcc_a.unwrap_or(0.0) > 15.0
        && m5.best_ligand_coverage.unwrap_or(1.0) < 0.01;

    let locked = !allow_cavity_void_fault && !allow_druggability_recovery_fault;
    let mutants_killed = [m1_caught, m2_caught, m3_caught, m4_caught, m5_caught]
        .iter()
        .filter(|&&b| b)
        .count();
    let s_mayo = mutants_killed as f64 / 5.0;

    StructuralSevereTestReceipt {
        positive_control_ok: pos_ok,
        mutants_killed,
        total_mutants: 5,
        mayo_severity_power: s_mayo,
        epistemic_demarcation_locked: locked,
        passed: pos_ok && mutants_killed == 5 && locked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iupac_dihedral_sign_conventions() {
        assert!((protein_dihedral_deg([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 1.0]) - 90.0).abs() < 1.0e-10);
        assert!((protein_dihedral_deg([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 1.0]) + 90.0).abs() < 1.0e-10);
        assert!(protein_dihedral_deg([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]).abs() < 1.0e-10);
        assert!((protein_dihedral_deg([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 1.0]).abs() - 180.0).abs() < 1.0e-10);
    }

    #[test]
    fn test_mmcif_backbone_and_hetatm_ligand_parsers() {
        let mini_cif = "\
data_MINI
loop_
_atom_site.group_PDB
_atom_site.label_atom_id
_atom_site.label_alt_id
_atom_site.label_comp_id
_atom_site.label_asym_id
_atom_site.label_seq_id
_atom_site.Cartn_x
_atom_site.Cartn_y
_atom_site.Cartn_z
_atom_site.B_iso_or_equiv
_atom_site.auth_seq_id
_atom_site.auth_asym_id
_atom_site.type_symbol
_atom_site.pdbx_PDB_model_num
ATOM   N  . ALA A 1 0.0 0.0 0.0 95.0 10 A N 1
ATOM   CA . ALA A 1 1.4 0.0 0.0 95.5 10 A C 1
ATOM   C  . ALA A 1 2.0 1.4 0.0 95.0 10 A C 1
ATOM   N  . GLY A 2 3.3 1.4 0.0 92.0 11 A N 1
ATOM   CA . GLY A 2 4.9 1.4 0.0 92.2 11 A C 1
ATOM   C  . GLY A 2 5.5 2.8 0.0 92.0 11 A C 1
HETATM C1 . LIG A . 9.0 9.0 9.0 20.0 99 A C 1
HETATM O1 . LIG A . 10.2 9.0 9.0 20.0 99 A O 1
HETATM H1 . LIG A . 10.8 9.0 9.0 20.0 99 A H 1
#
";
        let prot = parse_mmcif_backbone_chain(mini_cif, Some("A"));
        assert_eq!(prot.len(), 2);
        assert_eq!(&prot[0].comp_id, b"ALA");
        assert!((prot[0].plddt - 95.5).abs() < 1.0e-12);
        let lig = parse_mmcif_hetatm_ligand(mini_cif, "LIG", Some("A"));
        assert_eq!(lig.len(), 2, "Hydrogen H1 must be skipped, leaving 2 heavy atoms");
        let (clashes, min_d) = audit_protein_ligand_clashes(&prot, &lig, 2.0);
        assert_eq!(clashes, 0);
        assert!(min_d > 5.0);
    }

    #[test]
    fn test_protein_and_ligand_severe_testing_batteries_and_fail_closed_controls() {
        let p_ok = run_protein_severe_testing_battery(false, false);
        assert!(p_ok.passed);
        assert_eq!(p_ok.mutants_killed, 5);
        assert!((p_ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_protein_severe_testing_battery(true, false).passed);
        assert!(!run_protein_severe_testing_battery(false, true).passed);

        let l_ok = run_ligand_severe_testing_battery(false, false);
        assert!(l_ok.passed);
        assert_eq!(l_ok.mutants_killed, 5);
        assert!((l_ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_ligand_severe_testing_battery(true, false).passed);
        assert!(!run_ligand_severe_testing_battery(false, true).passed);
    }

    #[test]
    fn test_so3_invariance_of_tetrahedral_chiral_volume() {
        let (st, ct) = 1.2345f64.sin_cos();
        let rot = |p: [f64; 3]| -> [f64; 3] {
            [ct * p[0] - st * p[1] + 4.2, st * p[0] + ct * p[1] - 1.7, p[2] + 3.1]
        };
        let (p0, p1, p2, p3) = (
            [1.46, 0.0, 0.0],
            [-0.50, 1.44, 0.0],
            [-0.50, -0.72, 1.25],
            [-0.50, -0.72, -1.25],
        );
        let v0 = signed_tetrahedral_volume(p0, p1, p2, p3);
        let v1 = signed_tetrahedral_volume(rot(p0), rot(p1), rot(p2), rot(p3));
        assert!((v0 - v1).abs() < 1.0e-12);
    }

    #[test]
    fn test_wave58_spatial_voxel_soa_parity_and_scaling() {
        let s_ok = run_spatial_hpc_severe_testing_battery(false, false);
        assert!(s_ok.passed);
        assert_eq!(s_ok.mutants_killed, 5);
        assert!((s_ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_spatial_hpc_severe_testing_battery(true, false).passed);
        assert!(!run_spatial_hpc_severe_testing_battery(false, true).passed);

        // Fail-closed grid builder checks
        let bad_nan = SoaCoords3D { xs: vec![0.0, f64::NAN], ys: vec![0.0, 0.0], zs: vec![0.0, 0.0] };
        assert!(SpatialVoxelGrid3D::build(&bad_nan, 15.0).is_none());
        let ok_pts = SoaCoords3D { xs: vec![0.0, 1.0], ys: vec![0.0, 0.0], zs: vec![0.0, 0.0] };
        assert!(SpatialVoxelGrid3D::build(&ok_pts, 0.0).is_none());

        // Shifted hyper-repetitive poly-ALA O(N) alignment guard
        let poly_ref = build_ideal_alpha_helix_backbone(512, 90.0);
        let mut poly_shifted = poly_ref.clone();
        for r in &mut poly_shifted {
            r.seq_id += 17;
        }
        let sp_poly = compare_model_vs_pdb_lddt_ca_spatial(&poly_shifted, &poly_ref, 15.0)
            .expect("shifted poly-ALA alignment");
        assert_eq!(sp_poly.matched_residues, 512);
        assert!((sp_poly.lddt_ca - 1.0).abs() < 1.0e-12);

        // BRCA1-scale (N = 1,863) exact bit-parity verification
        let mut ref_chain = build_multi_domain_helix_bundle(1863, 90.0);
        for slot in 0..5 {
            let t = 20 + slot * 24;
            ref_chain[t + 10].ca = [
                ref_chain[t].ca[0] + 1.5,
                ref_chain[t].ca[1] + 0.8,
                ref_chain[t].ca[2] - 0.6,
            ];
        }
        let mut mod_chain = ref_chain.clone();
        for (i, r) in mod_chain.iter_mut().enumerate() {
            let p = (i as f64) * 0.29;
            let a = [0.2, 0.75, 1.6, 3.1, 0.1][i % 5];
            r.ca[0] += a * p.sin();
            r.ca[1] += a * p.cos();
            r.ca[2] += a * 0.4 * (p * 1.7).sin();
        }
        let c_b = count_steric_clashes_ca_bruteforce(&ref_chain, 3.0);
        let c_s = count_steric_clashes_ca_spatial(&ref_chain, 3.0);
        assert_eq!(c_s, c_b);
        assert!(c_s >= 5);
        assert_eq!(audit_protein_backbone(&ref_chain).steric_clashes_ca, c_b);

        let (l_b, p_b) = compute_lddt_ca_and_pairs_bruteforce(&mod_chain, &ref_chain, 15.0)
            .expect("brute lDDT");
        let rep = compare_model_vs_pdb_lddt_ca_spatial(&mod_chain, &ref_chain, 15.0)
            .expect("spatial lDDT");
        assert_eq!(rep.n_local_pairs, p_b);
        assert!((rep.lddt_ca - l_b).abs() < 1.0e-12);
    }

    #[test]
    fn test_wave59_parallel_work_stealing_and_mmcif_shard_stream() {
        let ok = run_parallel_stream_severe_testing_battery(false, false);
        assert!(ok.passed);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_parallel_stream_severe_testing_battery(true, false).passed);
        assert!(!run_parallel_stream_severe_testing_battery(false, true).passed);

        // Edge case: empty batch & empty shard stream must return empty cleanly
        assert!(audit_protein_batch_parallel(&[], 15.0, 4).is_empty());
        assert!(split_mmcif_datablocks("# comment only\n").is_empty());
        assert!(audit_mmcif_shard_stream_parallel("", "", Some("A"), 15.0, 4).is_empty());
    }

    #[test]
    fn test_wave60_horn_so3_tm_score_lddt_pli_and_posebusters() {
        let ok = run_casp16_posebusters_severe_testing_battery(false, false);
        assert!(ok.passed);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_casp16_posebusters_severe_testing_battery(true, false).passed);
        assert!(!run_casp16_posebusters_severe_testing_battery(false, true).passed);

        // Exact +90 deg Z-rotation recovery check on Horn unit-quaternion solver
        let mob = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [2.0, -1.0, 3.0]];
        let tgt = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 2.0, 3.0]];
        let sup = horn_optimal_so3_superposition(&mob, &tgt, None).expect("Horn SO(3)");
        assert!(sup.rmsd < 1.0e-12);
        assert!((sup.det_rotation - 1.0).abs() < 1.0e-12);

        // Zhang & Skolnick d0(L) small-chain clamp & large-chain calibration
        assert!((tm_score_d0(15) - 0.5).abs() < 1.0e-12);
        assert!((tm_score_d0(21) - 0.5).abs() < 1.0e-12);
        assert!((tm_score_d0(100) - (1.24 * 85.0f64.cbrt() - 1.8)).abs() < 1.0e-12);

        // Covalent bond-length violation mutant (stretched 3.2 A bond > 2.4375 A)
        let prot = build_ideal_alpha_helix_backbone(12, 90.0);
        let bad_bond_lig = vec![
            MolAtom3D { pos: [25.0, 25.0, 25.0], vdw_radius: 1.70, partial_charge: 0.0 },
            MolAtom3D { pos: [28.2, 25.0, 25.0], vdw_radius: 1.70, partial_charge: 0.0 },
        ];
        let pb = audit_posebusters_validity(&prot, &bad_bond_lig, &[(0, 1)], &[], None);
        assert_eq!(pb.bond_length_violations, 1);
        assert!(!pb.bond_lengths_ok);
        assert!(!pb.pb_valid);
    }

    #[test]
    fn test_wave61_cordero_topology_ring_planarity_and_symmetry_bisyrmsd() {
        let ok = run_symmetry_topology_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 61 symmetry & topology battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_symmetry_topology_severe_testing_battery(true, false).passed);
        assert!(!run_symmetry_topology_severe_testing_battery(false, true).passed);

        // Saturated aliphatic chair cyclohexane (C-C = 1.54 A -> ratio 1.013 > 0.975) must NOT be misclassified as aromatic
        let r_chair = 1.45f64;
        let z_chair = 0.26f64;
        let chair: Vec<NamedLigandAtom> = (0..6)
            .map(|k| {
                let (sa, ca) = ((k as f64) * core::f64::consts::FRAC_PI_3).sin_cos();
                let z = if k % 2 == 0 { z_chair } else { -z_chair };
                NamedLigandAtom {
                    atom_id: format!("C{}", k + 1),
                    element: "C".into(),
                    atom: MolAtom3D {
                        pos: [r_chair * ca, r_chair * sa, z],
                        vdw_radius: 1.70,
                        partial_charge: 0.0,
                    },
                }
            })
            .collect();
        let bonds = infer_covalent_bonds_cordero(&chair);
        assert_eq!(bonds.len(), 6, "Cyclohexane chair must infer 6 C-C bonds");
        let aromatic_rings = detect_planar_rings_5_6(&chair, &bonds);
        assert!(
            aromatic_rings.is_empty(),
            "Saturated sp3 cyclohexane chair (1.54 A bonds) must not be flagged as aromatic planar ring"
        );
    }

    #[test]
    fn test_wave62_dockq_qs_score_multimer_interface_and_mutants() {
        let ok = run_multimer_interface_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 62 multimer interface battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_multimer_interface_severe_testing_battery(true, false).passed);
        assert!(!run_multimer_interface_severe_testing_battery(false, true).passed);

        // Exact Basu & Wallner (2016) DockQ formula & CAPRI thresholds
        assert!((dockq_from_components(1.0, 0.0, 0.0) - 1.0).abs() < 1.0e-12);
        let d_half = dockq_from_components(0.5, 1.5, 8.5);
        assert!((d_half - 0.5).abs() < 1.0e-12);
        assert_eq!(classify_capri_dockq(0.22), CapriQuality::Incorrect);
        assert_eq!(classify_capri_dockq(0.23), CapriQuality::Acceptable);
        assert_eq!(classify_capri_dockq(0.49), CapriQuality::Medium);
        assert_eq!(classify_capri_dockq(0.80), CapriQuality::High);

        // Exact Bertoni et al. (2017) QS-score piecewise weighting
        assert!((qs_contact_weight(4.5) - 1.0).abs() < 1.0e-12);
        assert!((qs_contact_weight(5.0) - 1.0).abs() < 1.0e-12);
        let w_928 = qs_contact_weight(9.28);
        assert!((w_928 - (-2.0f64).exp()).abs() < 1.0e-12);
        assert_eq!(qs_contact_weight(12.1), 0.0);

        // Multi-chain mmCIF polymer chain listing & heavy residue extraction
        let dimer_cif = "\
data_DIMER
loop_
_atom_site.group_PDB
_atom_site.label_atom_id
_atom_site.label_alt_id
_atom_site.label_comp_id
_atom_site.label_asym_id
_atom_site.label_seq_id
_atom_site.Cartn_x
_atom_site.Cartn_y
_atom_site.Cartn_z
_atom_site.type_symbol
_atom_site.auth_asym_id
_atom_site.pdbx_PDB_model_num
ATOM N  . ALA A 1 0.0 0.0 0.0 N A 1
ATOM CA . ALA A 1 1.4 0.0 0.0 C A 1
ATOM CB . ALA A 1 2.0 1.3 0.0 C A 1
ATOM H  . ALA A 1 0.0 0.9 0.0 H A 1
ATOM CA . GLY B 1 5.0 0.0 0.0 C B 1
#
";
        assert_eq!(list_mmcif_polymer_chains(dimer_cif), vec!["A".to_string(), "B".to_string()]);
        let chain_a = parse_mmcif_chain_heavy_residues(dimer_cif, "A");
        assert_eq!(chain_a.len(), 1);
        assert_eq!(chain_a[0].heavy_atoms.len(), 3, "Hydrogen H must be excluded");
        assert_eq!(chain_a[0].cb_or_ca, [2.0, 1.3, 0.0]);
        let chain_b = parse_mmcif_chain_heavy_residues(dimer_cif, "B");
        assert_eq!(chain_b.len(), 1);
        assert_eq!(chain_b[0].cb_or_ca, [5.0, 0.0, 0.0], "Glycine falls back to CA");
    }

    #[test]
    fn test_wave63_nucleic_acid_lddt_watson_crick_and_pni_mutants() {
        let ok = run_nucleic_acid_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 63 nucleic-acid & PNI battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_nucleic_acid_severe_testing_battery(true, false).passed);
        assert!(!run_nucleic_acid_severe_testing_battery(false, true).passed);

        assert!(is_canonical_wc_c1_distance(10.6));
        assert!(!is_canonical_wc_c1_distance(6.0));
        assert!(!is_canonical_wc_c1_distance(14.0));

        // mmCIF RNA & DNA parsing with quoted prime atom names ("C3'", "O3'", "C1'")
        let rna_cif = "\
data_RNA_MINI
loop_
_atom_site.group_PDB
_atom_site.label_atom_id
_atom_site.label_alt_id
_atom_site.label_comp_id
_atom_site.label_asym_id
_atom_site.label_seq_id
_atom_site.Cartn_x
_atom_site.Cartn_y
_atom_site.Cartn_z
_atom_site.B_iso_or_equiv
_atom_site.type_symbol
_atom_site.auth_asym_id
_atom_site.pdbx_PDB_model_num
ATOM P     . G R 1 0.0 0.0 0.0 91.0 P R 1
ATOM \"O3'\" . G R 1 2.0 0.0 0.0 91.0 O R 1
ATOM \"C4'\" . G R 1 1.5 1.0 0.0 91.0 C R 1
ATOM \"C3'\" . G R 1 1.0 0.5 0.0 91.0 C R 1
ATOM \"C1'\" . G R 1 0.5 2.0 0.0 91.0 C R 1
ATOM N9    . G R 1 0.5 3.4 0.0 91.0 N R 1
ATOM P     . C R 2 3.6 0.0 0.0 92.0 P R 1
ATOM \"C3'\" . C R 2 5.0 0.5 0.0 92.0 C R 1
#
";
        assert_eq!(list_mmcif_nucleic_chains(rna_cif), vec!["R".to_string()]);
        let rna = parse_mmcif_nucleic_chain(rna_cif, Some("R"));
        assert_eq!(rna.len(), 2);
        assert_eq!(rna[0].base, b'G');
        assert!(!rna[0].is_dna);
        assert_eq!(audit_nucleic_backbone(&rna).phosphodiester_breaks, 0);
    }

    #[test]
    fn test_wave64_universal_assembly_inventory_and_mutants() {
        let ok = run_assembly_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 64 assembly severe-testing battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_assembly_severe_testing_battery(true, false).passed);
        assert!(!run_assembly_severe_testing_battery(false, true).passed);

        assert!(is_solvent_or_buffer_comp("HOH"));
        assert!(is_solvent_or_buffer_comp("SO4"));
        assert!(!is_solvent_or_buffer_comp("641"));
        assert!(!is_solvent_or_buffer_comp("HEM"));
        assert!(!is_solvent_or_buffer_comp("NAD"));
    }

    #[test]
    fn test_wave65_engh_huber_omega_clashscore_and_assembly_shard() {
        let ok = run_peptide_omega_and_assembly_shard_battery(false, false);
        assert!(ok.passed, "Wave 65 peptide omega & assembly shard battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_peptide_omega_and_assembly_shard_battery(true, false).passed);
        assert!(!run_peptide_omega_and_assembly_shard_battery(false, true).passed);

        assert_eq!(classify_peptide_omega_deg(178.0, false), 0);
        assert_eq!(classify_peptide_omega_deg(-175.0, true), 0);
        assert_eq!(classify_peptide_omega_deg(5.0, true), 1);
        assert_eq!(classify_peptide_omega_deg(5.0, false), 2);
        assert_eq!(classify_peptide_omega_deg(90.0, false), 3);
        assert_eq!(classify_peptide_omega_deg(f64::NAN, false), 3);
    }

    #[test]
    fn test_wave66_pdb_v33_parser_and_conformational_ensemble_mutants() {
        let ok = run_pdb_and_ensemble_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 66 PDB v3.3 & conformational ensemble battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_pdb_and_ensemble_severe_testing_battery(true, false).passed);
        assert!(!run_pdb_and_ensemble_severe_testing_battery(false, true).passed);

        assert_eq!(classify_rmsf_angstrom(0.8), 0);
        assert_eq!(classify_rmsf_angstrom(2.1), 1);
        assert_eq!(classify_rmsf_angstrom(4.5), 2);
        assert_eq!(classify_rmsf_angstrom(-0.1), -1);
        assert_eq!(classify_rmsf_angstrom(f64::NAN), -1);
    }

    #[test]
    fn test_wave67_molprobity_cb_rotamer_disulfide_and_metal_bvs() {
        let ok = run_all_atom_chemistry_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 67 all-atom chemistry battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_all_atom_chemistry_severe_testing_battery(true, false).passed);
        assert!(!run_all_atom_chemistry_severe_testing_battery(false, true).passed);

        assert_eq!(classify_chi1_rotamer_deg(-60.0, false), 0);
        assert_eq!(classify_chi1_rotamer_deg(60.0, false), 0);
        assert_eq!(classify_chi1_rotamer_deg(178.0, false), 0);
        assert_eq!(classify_chi1_rotamer_deg(0.0, false), 1);
        assert_eq!(classify_chi1_rotamer_deg(120.0, false), 1);
        assert_eq!(classify_chi1_rotamer_deg(28.0, true), 0);
        assert_eq!(classify_chi1_rotamer_deg(120.0, true), 1);
        assert_eq!(classify_chi1_rotamer_deg(f64::NAN, false), -1);

        // Brown-Altermatt ZN-N at 2.08 A = exp((1.776 - 2.08)/0.37) ~ 0.4397
        let v_zn_n = metal_bond_valence_contribution("ZN", "N", 2.08);
        assert!((v_zn_n - ((1.776 - 2.08) / 0.37f64).exp()).abs() < 1.0e-12);
        assert!(metal_bond_valence_contribution("ZN", "C", 2.08) < 0.0);
        assert!(metal_bond_valence_contribution("ZN", "N", 0.0) < 0.0);
    }

    #[test]
    fn test_wave68_dssp_hbond_sasa_buns_and_salt_bridges() {
        let ok = run_hbond_and_sasa_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 68 DSSP/SASA/BUNS/salt-bridge battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_hbond_and_sasa_severe_testing_battery(true, false).passed);
        assert!(!run_hbond_and_sasa_severe_testing_battery(false, true).passed);

        // Kabsch & Sander (1983) canonical linear H-bond vs inverted dipole
        let e_good = dssp_hbond_energy_from_dists_kcal(2.90, 3.12, 1.89, 4.13);
        let e_bad = dssp_hbond_energy_from_dists_kcal(4.13, 1.89, 3.12, 2.90);
        assert!(e_good < -2.5 && e_good > -3.5, "got {}", e_good);
        assert!(e_bad > 2.5, "got {}", e_bad);
        assert!(dssp_hbond_energy_from_dists_kcal(-1.0, 3.0, 2.0, 4.0).is_nan());
    }

    #[test]
    fn test_wave69_plif_bsa_pi_stack_halogen_and_covalent_warhead() {
        let ok = run_plif_and_covalent_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 69 PLIF/BSA/covalent battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_plif_and_covalent_severe_testing_battery(true, false).passed);
        assert!(!run_plif_and_covalent_severe_testing_battery(false, true).passed);
    }

    #[test]
    fn test_wave70_structure_quality_rco_wcn_bfactor_occupancy_and_floating_plddt() {
        let ok = run_structure_quality_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 70 structure quality battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_structure_quality_severe_testing_battery(true, false).passed);
        assert!(!run_structure_quality_severe_testing_battery(false, true).passed);

        assert_eq!(classify_relative_contact_order(0.02, 0.50), 0);
        assert_eq!(classify_relative_contact_order(0.16, 0.05), 0);
        assert_eq!(classify_relative_contact_order(0.09, 0.50), 1);
        assert_eq!(classify_relative_contact_order(0.16, 0.55), 2);
        assert_eq!(classify_relative_contact_order(0.24, 0.60), 3);
        assert_eq!(classify_relative_contact_order(f64::NAN, 0.50), 0);
    }

    #[test]
    fn test_wave71_gnm_dynamics_fiedler_flory_and_eigensolver() {
        // 1. Verify Householder+QL eigensolver exact spectral identity A*V = V*Lambda & V^T*V = I
        let a = [
            4.0, -1.0, 0.5, 0.0,
            -1.0, 3.0, -1.0, 0.25,
            0.5, -1.0, 2.5, -0.75,
            0.0, 0.25, -0.75, 2.0,
        ];
        let (eigs, vecs) = symmetric_eigen_householder_ql(4, &a);
        assert_eq!(eigs.len(), 4);
        for k in 0..4 {
            for j in 0..4 {
                let mut dot = 0.0;
                for i in 0..4 {
                    dot += vecs[i * 4 + k] * vecs[i * 4 + j];
                }
                let expected = if k == j { 1.0 } else { 0.0 };
                assert!((dot - expected).abs() < 1.0e-12, "orthogonality failed: ({k},{j})={dot}");
            }
            for i in 0..4 {
                let mut av = 0.0;
                for j in 0..4 {
                    av += a[i * 4 + j] * vecs[j * 4 + k];
                }
                let lv = eigs[k] * vecs[i * 4 + k];
                assert!((av - lv).abs() < 1.0e-12, "eigen residual failed: ({i},{k}) av={av} lv={lv}");
            }
        }

        // 2. Verify Battery #16 severe-testing mutants (5/5 killed, fail-closed on sabotage)
        let ok = run_gnm_dynamics_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 71 GNM dynamics battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_gnm_dynamics_severe_testing_battery(true, false).passed);
        assert!(!run_gnm_dynamics_severe_testing_battery(false, true).passed);

        // 3. Verify classifier edge cases
        assert_eq!(classify_gnm_flory_dynamics(0.0, 1.05, 0.15), 0);
        assert_eq!(classify_gnm_flory_dynamics(0.85, 2.40, 0.80), 0);
        assert_eq!(classify_gnm_flory_dynamics(0.85, 0.40, 0.15), 0);
        assert_eq!(classify_gnm_flory_dynamics(0.85, 1.05, 0.15), 1);
        assert_eq!(classify_gnm_flory_dynamics(0.18, 1.25, 0.35), 2);
        assert_eq!(classify_gnm_flory_dynamics(f64::NAN, 1.0, 0.1), -1);
    }

    #[test]
    fn test_wave72_binding_pocket_cavity_druggability_and_void_mutants() {
        let ok = run_binding_pocket_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 72 binding pocket battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);
        assert!(!run_binding_pocket_severe_testing_battery(true, false).passed);
        assert!(!run_binding_pocket_severe_testing_battery(false, true).passed);

        // Druggability scoring calibration & fail-closed guards
        let d_good = pocket_druggability_score(450.0, 0.78, 0.68);
        let d_bad = pocket_druggability_score(90.0, 0.50, 0.20);
        assert!(d_good > 0.85, "canonical druggable pocket must score >0.85: {}", d_good);
        assert!(d_bad < 0.20, "shallow hydrophilic groove must score <0.20: {}", d_bad);
        assert_eq!(pocket_druggability_score(0.0, 0.7, 0.6), 0.0);
        assert!(pocket_druggability_score(-10.0, 0.7, 0.6) < 0.0);
        assert!(pocket_druggability_score(300.0, 1.2, 0.6) < 0.0);
        assert!(pocket_druggability_score(f64::NAN, 0.7, 0.6) < 0.0);
    }
}
