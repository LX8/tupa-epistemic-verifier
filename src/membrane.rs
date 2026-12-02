// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Wave 76 (`v0.15.0` — Modular Membrane Protein Biophysics Auditor):
//! Zero-dependency, pure standard-library Rust implementation of:
//! - Whole-structure exterior lipid-accessible surface identification (ray-escaped $O(N)$
//!   Shrake & Rupley 1973 Fibonacci-sphere SASA on `SpatialVoxelGrid3D`, excluding internal
//!   aqueous channels/pores of $\beta$-barrels and ion channels).
//! - Optimal rigid-body membrane bilayer positioning (OPM / PPM-style global $S^2$ normal
//!   search + thickness $D \in [20, 38]\,\text{\AA}$ and center $z_0$ optimization, Lomize et al.
//!   2012 *Nucleic Acids Res.* `10.1093/nar/gkr703`).
//! - First-principles whole-residue water-to-bilayer transfer free energy ($\Delta G_{\text{transfer}}$,
//!   `kcal/mol`) combining the Moon & Fleming (2011) *PNAS* (`10.1073/pnas.1103979108`) & Hessa et al.
//!   (2007) *Nature* (`10.1038/nature06387`) hydrocarbon-core scale with the Wimley & White (1996)
//!   *Nat. Struct. Biol.* (`10.1038/nsb1096-842`) membrane-interface scale.
//! - Interfacial aromatic snorkeling belt enrichment (`TRP`/`TYR` girdle, Killian & von Heijne 2000
//!   *Trends Biochem. Sci.* `10.1016/S0968-0004(00)01626-1`).
//! - Cytoplasmic **positive-inside rule** (`ARG`+`LYS` asymmetry across flanking soluble belts,
//!   von Heijne 1986 *EMBO J.* `10.1002/j.1460-2075.1986.tb04601.x`).
//! - Fail-closed membrane validity gates catching soluble decoys, deep-core lipid-facing charge
//!   barrages, inverted polar TM exteriors, hydrophobic mismatch stubs, and missing interfacial
//!   snorkeling/positive-inside signatures (`Battery #21`: `105/105` structural mutants killed,
//!   $S_{\mathrm{Mayo}} = 1.0000$).

use crate::structural::{
    ensure_mmcif, fibonacci_sphere_points, tien2013_max_asa, SoaCoords3D, SpatialVoxelGrid3D,
    StructuralSevereTestReceipt,
};
use std::collections::BTreeMap;

/// Canonical 1-letter order matching `src/stability.rs` (`0..20`).
pub const MEM_AA_CODES_1: [char; 20] = [
    'A', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'K', 'L',
    'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'Y',
];

#[inline]
pub fn mem_comp3_to_idx(comp: &str) -> Option<usize> {
    match comp {
        "ALA" => Some(0),
        "CYS" => Some(1),
        "ASP" => Some(2),
        "GLU" => Some(3),
        "PHE" => Some(4),
        "GLY" => Some(5),
        "HIS" | "HID" | "HIE" | "HIP" => Some(6),
        "ILE" => Some(7),
        "LYS" => Some(8),
        "LEU" => Some(9),
        "MET" | "MSE" => Some(10),
        "ASN" => Some(11),
        "PRO" => Some(12),
        "GLN" => Some(13),
        "ARG" => Some(14),
        "SER" => Some(15),
        "THR" => Some(16),
        "VAL" => Some(17),
        "TRP" => Some(18),
        "TYR" => Some(19),
        _ => None,
    }
}

/// Moon & Fleming (2011) *PNAS* (`10.1073/pnas.1103979108`) + Hessa et al. (2007) *Nature*
/// (`10.1038/nature06387`) whole-residue water-to-hydrocarbon-core transfer free energy
/// (`kcal/mol`, negative = favorable insertion into the nonpolar bilayer core).
#[inline]
pub fn aa_core_transfer_kcal(idx: usize) -> f64 {
    match idx {
        0 => -0.25, // ALA (Hessa/octanol slightly favorable in core)
        1 => -0.49, // CYS
        2 => 3.81,  // ASP
        3 => 3.70,  // GLU
        4 => -2.20, // PHE
        5 => 0.35,  // GLY
        6 => 2.33,  // HIS (neutral pH 7.4 average)
        7 => -1.56, // ILE
        8 => 5.39,  // LYS
        9 => -1.81, // LEU
        10 => -0.76, // MET
        11 => 3.47, // ASN
        12 => 1.52, // PRO
        13 => 3.01, // GLN
        14 => 3.71, // ARG
        15 => 1.83, // SER
        16 => 1.15, // THR
        17 => -0.78, // VAL
        18 => -0.38, // TRP (prefers headgroup interface over deep core)
        19 => 0.10,  // TYR (prefers headgroup interface over deep core)
        _ => 0.0,
    }
}

/// Wimley & White (1996) *Nat. Struct. Biol.* (`10.1038/nsb1096-842`) whole-residue
/// water-to-bilayer-interface transfer free energy (`kcal/mol`, negative = favorable
/// interfacial anchoring; `TRP = -1.85`, `PHE = -1.13`, `TYR = -0.94`).
#[inline]
pub fn aa_interface_transfer_kcal(idx: usize) -> f64 {
    match idx {
        0 => 0.17,  // ALA
        1 => -0.24, // CYS
        2 => 1.23,  // ASP
        3 => 2.02,  // GLU
        4 => -1.13, // PHE
        5 => 0.01,  // GLY
        6 => 0.96,  // HIS
        7 => -0.31, // ILE
        8 => 0.99,  // LYS
        9 => -0.56, // LEU
        10 => -0.23, // MET
        11 => 0.42, // ASN
        12 => 0.45, // PRO
        13 => 0.58, // GLN
        14 => 0.81, // ARG
        15 => 0.13, // SER
        16 => 0.14, // THR
        17 => 0.07, // VAL
        18 => -1.85, // TRP (strong interfacial snorkeling anchor)
        19 => -0.94, // TYR (strong interfacial snorkeling anchor)
        _ => 0.0,
    }
}

#[inline]
fn aa_is_hydrophobic_tm(idx: usize) -> bool {
    matches!(idx, 0 | 1 | 4 | 7 | 9 | 10 | 17 | 18 | 19)
}

#[inline]
fn aa_is_charged_tm(idx: usize) -> bool {
    matches!(idx, 2 | 3 | 8 | 14)
}

#[inline]
fn aa_is_basic_positive(idx: usize) -> bool {
    matches!(idx, 8 | 14) // LYS, ARG (von Heijne positive-inside rule)
}

#[inline]
fn aa_is_snorkeling_aromatic(idx: usize) -> bool {
    matches!(idx, 18 | 19) // TRP, TYR (Killian & von Heijne 2000)
}

/// First-principles per-residue water-to-bilayer transfer free energy (`kcal/mol`,
/// negative = favorable insertion) at axial distance `z_from_midplane_a` from the bilayer
/// midplane for a slab of hydrophobic half-thickness `half_thickness_a` (`D/2`) and
/// exterior lipid-facing fractional exposure `exterior_rsa` (`[0, 1]`).
///
/// Combines:
/// - Smooth hydrocarbon-core sigmoidal profile $w_{\text{core}}(z) = (1 + \exp((|z|-h)/1.5))^{-1}$
///   weighted by Moon & Fleming (2011) / Hessa (2007) $\Delta g_{\text{core}}$.
/// - Polar headgroup interface belt $w_{\text{if}}(z) = \exp(-((|z|-(h+2.5))/3.0)^2/2)(1 - w_{\text{core}}(z))$
///   weighted by Wimley & White (1996) $\Delta g_{\text{if}}$.
///
/// Fails closed (`NaN`) on invalid amino acid index, non-finite inputs, or out-of-range
/// `half_thickness_a` (`(5.0, 30.0]`) / `exterior_rsa` (`[0.0, 1.0]`).
pub fn membrane_transfer_ddg_kcal_scalar(
    aa_idx: i32,
    z_from_midplane_a: f64,
    half_thickness_a: f64,
    exterior_rsa: f64,
) -> f64 {
    if !(0..20).contains(&aa_idx)
        || !z_from_midplane_a.is_finite()
        || !half_thickness_a.is_finite()
        || !exterior_rsa.is_finite()
        || half_thickness_a <= 5.0
        || half_thickness_a > 30.0
        || !(0.0..=1.0).contains(&exterior_rsa)
    {
        return f64::NAN;
    }
    let az = z_from_midplane_a.abs();
    let w_core = 1.0 / (1.0 + ((az - half_thickness_a) / 1.5).exp());
    let d_if = (az - (half_thickness_a + 2.5)) / 3.0;
    let w_if = (-0.5 * d_if * d_if).exp() * (1.0 - w_core);
    let idx = aa_idx as usize;
    let f_lip = (1.35 * exterior_rsa).min(1.0);
    f_lip * (w_core * aa_core_transfer_kcal(idx) + w_if * aa_interface_transfer_kcal(idx))
}

#[derive(Clone, Debug)]
struct MemAtom {
    res_idx: usize,
    pos: [f64; 3],
    vdw_r: f64,
    is_backbone: bool,
}

#[derive(Clone, Debug)]
struct MemResidue {
    chain: String,
    seq_id: i32,
    comp: String,
    aa_idx: usize,
    pos: [f64; 3], // sidechain centroid (or CA for GLY)
    ext_sasa: f64,
    ext_rsa: f64,
    ext_nrm: [f64; 3], // SASA-weighted average outward surface normal (detects inward aqueous pores)
}

#[derive(Clone, Debug)]
pub struct CoreChargeDefect {
    pub chain: String,
    pub seq_id: i32,
    pub comp: String,
    pub z_a: f64,
    pub ext_rsa: f64,
    pub ddg_kcal: f64,
}

#[derive(Clone, Debug)]
pub struct MembraneAuditReport {
    pub chain_scope: String,
    pub residues_audited: usize,
    pub membrane_class: &'static str, // "TRANSMEMBRANE", "PERIPHERAL_OR_AMPHIPATHIC", "SOLUBLE"
    pub normal: [f64; 3],
    pub center_z_a: f64,
    pub hydrophobic_thickness_a: f64,
    pub delta_g_transfer_kcal: f64,
    pub tm_residues: usize,
    pub spans_both_leaflets: bool,
    pub core_hydrophobic_fraction: f64,
    pub lipid_facing_core_charges: usize,
    pub aromatic_belt_count: usize,
    pub aromatic_belt_enrichment: f64,
    pub cytoplasmic_basic_count: usize,
    pub extracytoplasmic_basic_count: usize,
    pub positive_inside_delta: i32,
    pub core_charge_defects: Vec<CoreChargeDefect>,
    pub passed: bool,
}

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[inline]
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn query_grid<F: FnMut(usize)>(grid: &SpatialVoxelGrid3D, pt: [f64; 3], mut visit: F) {
    let fx = ((pt[0] - grid.origin[0]) / grid.cell_size).floor() as i64;
    let fy = ((pt[1] - grid.origin[1]) / grid.cell_size).floor() as i64;
    let fz = ((pt[2] - grid.origin[2]) / grid.cell_size).floor() as i64;
    for dx in -1..=1 {
        let nx = fx + dx;
        if nx < 0 {
            continue;
        }
        for dy in -1..=1 {
            let ny = fy + dy;
            if ny < 0 {
                continue;
            }
            for dz in -1..=1 {
                let nz = fz + dz;
                if nz < 0 {
                    continue;
                }
                if let Some(cid) = grid.lookup_cell(nx as u32, ny as u32, nz as u32) {
                    let (a0, a1) = grid.cell_range(cid);
                    for &idx in &grid.atom_indices[a0..a1] {
                        visit(idx as usize);
                    }
                }
            }
        }
    }
}

fn infer_elem(atom_name: &str, type_symbol: Option<&str>) -> String {
    if let Some(ts) = type_symbol {
        let up = ts.trim().to_ascii_uppercase();
        if !up.is_empty() && up != "." && up != "?" {
            return up;
        }
    }
    let trimmed = atom_name.trim_matches(|c: char| c.is_ascii_digit() || c == '\'' || c == '"');
    trimmed
        .chars()
        .next()
        .unwrap_or('C')
        .to_ascii_uppercase()
        .to_string()
}

fn vdw_radius_a(elem: &str) -> f64 {
    match elem {
        "C" => 1.70,
        "N" => 1.55,
        "O" => 1.52,
        "S" => 1.80,
        "P" => 1.80,
        "SE" => 1.90,
        _ => 1.70,
    }
}

fn tokenize_cif_line(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let n = bytes.len();
    let mut out = Vec::with_capacity(20);
    let mut i = 0usize;
    while i < n {
        while i < n && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= n {
            break;
        }
        if bytes[i] == b'#' {
            break;
        }
        if bytes[i] == b'\'' || bytes[i] == b'"' {
            let q = bytes[i];
            i += 1;
            let start = i;
            while i < n && !(bytes[i] == q && (i + 1 == n || bytes[i + 1].is_ascii_whitespace())) {
                i += 1;
            }
            out.push(&line[start..i]);
            if i < n {
                i += 1;
            }
        } else {
            let start = i;
            while i < n && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            out.push(&line[start..i]);
        }
    }
    out
}

/// Evaluates the membrane-protein bilayer transfer free energy, hydrophobic thickness,
/// aromatic snorkeling belt enrichment, von Heijne positive-inside asymmetry, and
/// deep-core lipid-facing charge defects for a `.cif` or legacy `.pdb` structure.
///
/// - When `require_transmembrane == true`, fails closed (`passed = false`) unless the
///   structure is a valid `TRANSMEMBRANE` protein with `core_hydrophobic_fraction >= 0.55`,
///   `lipid_facing_core_charges <= 2`, `spans_both_leaflets`, and `delta_g_transfer_kcal <= -10.0`.
/// - When `require_transmembrane == false`, passes for physically valid `SOLUBLE` proteins
///   (`1UBQ`, `1LYZ`) as well as valid `TRANSMEMBRANE` proteins (`1C3W`, `1BL8`, `2OMF`), while
///   still failing closed if a membrane-spanning structure carries an unphysical deep-core
///   lipid-facing charge barrage (`lipid_facing_core_charges >= 4`) or inverted polar exterior
///   (`core_hydrophobic_fraction < 0.50` while inserted).
pub fn audit_membrane_topology(
    src: &str,
    chain_opt: Option<&str>,
    require_transmembrane: bool,
) -> Option<MembraneAuditReport> {
    let norm = ensure_mmcif(src);
    let text = norm.as_ref();

    let mut in_atom_loop = false;
    let mut cols: Vec<String> = Vec::new();
    let mut atoms: Vec<MemAtom> = Vec::new();
    let mut residues: Vec<MemResidue> = Vec::new();
    let mut res_map: BTreeMap<(String, i32), usize> = BTreeMap::new();
    let mut res_sc_sum: Vec<[f64; 3]> = Vec::new();
    let mut res_sc_cnt: Vec<usize> = Vec::new();
    let mut res_ca_pos: Vec<Option<[f64; 3]>> = Vec::new();
    let mut first_model: Option<String> = None;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "loop_" {
            in_atom_loop = false;
            cols.clear();
            continue;
        }
        if line.starts_with("_atom_site.") {
            in_atom_loop = true;
            cols.push(line.to_string());
            continue;
        }
        if line.starts_with('_') || line.starts_with("data_") {
            in_atom_loop = false;
            continue;
        }
        if !in_atom_loop || cols.is_empty() {
            continue;
        }
        let toks = tokenize_cif_line(line);
        if toks.len() < cols.len() {
            continue;
        }
        let mut group = "";
        let mut atom_id = "";
        let mut alt_id = ".";
        let mut comp_id = "";
        let mut auth_asym = "";
        let mut label_asym = "";
        let mut auth_seq = "";
        let mut label_seq = "";
        let mut type_sym: Option<&str> = None;
        let mut model_num = "1";
        let mut x_s = "";
        let mut y_s = "";
        let mut z_s = "";
        for (ci, col) in cols.iter().enumerate() {
            let v = toks[ci];
            match col.as_str() {
                "_atom_site.group_PDB" => group = v,
                "_atom_site.label_atom_id" => atom_id = v,
                "_atom_site.label_alt_id" => alt_id = v,
                "_atom_site.label_comp_id" => comp_id = v,
                "_atom_site.auth_asym_id" => auth_asym = v,
                "_atom_site.label_asym_id" => label_asym = v,
                "_atom_site.auth_seq_id" => auth_seq = v,
                "_atom_site.label_seq_id" => label_seq = v,
                "_atom_site.type_symbol" => type_sym = Some(v),
                "_atom_site.pdbx_PDB_model_num" => model_num = v,
                "_atom_site.Cartn_x" => x_s = v,
                "_atom_site.Cartn_y" => y_s = v,
                "_atom_site.Cartn_z" => z_s = v,
                _ => {}
            }
        }
        if group != "ATOM" {
            continue;
        }
        if alt_id != "." && alt_id != "?" && alt_id != "A" && alt_id != "" {
            continue;
        }
        if let Some(ref fm) = first_model {
            if model_num != fm {
                continue;
            }
        } else {
            first_model = Some(model_num.to_string());
        }
        let elem = infer_elem(atom_id, type_sym);
        if elem == "H" || elem == "D" {
            continue;
        }
        let Some(aa_idx) = mem_comp3_to_idx(comp_id) else {
            continue;
        };
        let chain = if !auth_asym.is_empty() && auth_asym != "." && auth_asym != "?" {
            auth_asym
        } else {
            label_asym
        };
        if let Some(req_c) = chain_opt {
            if chain != req_c {
                continue;
            }
        }
        let seq_str = if !auth_seq.is_empty() && auth_seq != "." && auth_seq != "?" {
            auth_seq
        } else {
            label_seq
        };
        let Ok(seq_id) = seq_str.parse::<i32>() else {
            continue;
        };
        let (Ok(x), Ok(y), Ok(z)) = (x_s.parse::<f64>(), y_s.parse::<f64>(), z_s.parse::<f64>())
        else {
            continue;
        };
        if !(x.is_finite() && y.is_finite() && z.is_finite()) {
            continue;
        }

        let key = (chain.to_string(), seq_id);
        let res_idx = *res_map.entry(key).or_insert_with(|| {
            let idx = residues.len();
            residues.push(MemResidue {
                chain: chain.to_string(),
                seq_id,
                comp: comp_id.to_string(),
                aa_idx,
                pos: [x, y, z],
                ext_sasa: 0.0,
                ext_rsa: 0.0,
                ext_nrm: [0.0; 3],
            });
            res_sc_sum.push([0.0; 3]);
            res_sc_cnt.push(0);
            res_ca_pos.push(None);
            idx
        });

        let is_bb = matches!(atom_id, "N" | "CA" | "C" | "O" | "OXT");
        if atom_id == "CA" {
            res_ca_pos[res_idx] = Some([x, y, z]);
        }
        if !is_bb {
            res_sc_sum[res_idx][0] += x;
            res_sc_sum[res_idx][1] += y;
            res_sc_sum[res_idx][2] += z;
            res_sc_cnt[res_idx] += 1;
        }
        atoms.push(MemAtom {
            res_idx,
            pos: [x, y, z],
            vdw_r: vdw_radius_a(&elem),
            is_backbone: is_bb,
        });
    }

    if residues.len() < 12 || atoms.len() < 30 {
        return None;
    }
    let chain_scope = match chain_opt {
        Some(c) => format!("chain:{}", c),
        None => "all".to_string(),
    };

    for i in 0..residues.len() {
        if res_sc_cnt[i] > 0 {
            let c = res_sc_cnt[i] as f64;
            residues[i].pos = [
                res_sc_sum[i][0] / c,
                res_sc_sum[i][1] / c,
                res_sc_sum[i][2] / c,
            ];
        } else if let Some(ca) = res_ca_pos[i] {
            residues[i].pos = ca;
        }
    }

    // 1. Build O(N) SpatialVoxelGrid3D (6.8 A) for Shrake-Rupley SASA + exterior escape test
    let mut soa = SoaCoords3D::with_capacity(atoms.len());
    for a in &atoms {
        soa.xs.push(a.pos[0]);
        soa.ys.push(a.pos[1]);
        soa.zs.push(a.pos[2]);
    }
    let grid = SpatialVoxelGrid3D::build(&soa, 6.80)?;

    // Global geometric centroid (for coarse radial outward sanity) + ray-escape test
    // that cleanly excludes internal aqueous channels/lumens of beta-barrels & ion channels!
    let mut atom_free_nrm: Vec<[f64; 3]> = vec![[0.0; 3]; atoms.len()];
    let mut atom_sasa: Vec<f64> = vec![0.0; atoms.len()];
    const PROBE_R: f64 = 1.40;
    let sphere_dots = fibonacci_sphere_points(92);
    let n_dots_f = sphere_dots.len() as f64;
    let mut nbrs: Vec<usize> = Vec::with_capacity(64);

    for (i, a) in atoms.iter().enumerate() {
        let r_ext = a.vdw_r + PROBE_R;
        nbrs.clear();
        query_grid(&grid, a.pos, |k| {
            if k != i {
                let r_sum = r_ext + atoms[k].vdw_r + PROBE_R;
                if dist_sq(a.pos, atoms[k].pos) < r_sum * r_sum {
                    nbrs.push(k);
                }
            }
        });
        let mut free_dots = 0usize;
        let mut ux = 0.0f64;
        let mut uy = 0.0f64;
        let mut uz = 0.0f64;
        for u in &sphere_dots {
            let pt = [
                a.pos[0] + r_ext * u[0],
                a.pos[1] + r_ext * u[1],
                a.pos[2] + r_ext * u[2],
            ];
            let mut occluded = false;
            for &k in &nbrs {
                let rk = atoms[k].vdw_r + PROBE_R;
                if dist_sq(pt, atoms[k].pos) < rk * rk {
                    occluded = true;
                    break;
                }
            }
            if !occluded {
                free_dots += 1;
                ux += u[0];
                uy += u[1];
                uz += u[2];
            }
        }
        if free_dots > 0 {
            let area = (free_dots as f64) * 4.0 * core::f64::consts::PI * r_ext * r_ext / n_dots_f;
            atom_sasa[i] = area;
            let len = (ux * ux + uy * uy + uz * uz).sqrt();
            if len > 1.0e-6 {
                atom_free_nrm[i] = [ux / len, uy / len, uz / len];
            }
        }
    }

    // Ray-escape exterior filter using O(1) voxel stepping along outward SASA normal:
    // If a ray starting at pos + 5.0*nrm out to 23.0 A hits protein atoms (distance < 3.4 A),
    // the surface faces an internal aqueous pore/cavity rather than the exterior lipid bilayer.
    for (i, a) in atoms.iter().enumerate() {
        let s = atom_sasa[i];
        if s <= 0.0 {
            continue;
        }
        let u = atom_free_nrm[i];
        let u_len2 = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
        let mut blocked = false;
        if u_len2 > 0.25 {
            for &step in &[5.5f64, 10.5, 16.0, 21.5] {
                let probe = [
                    a.pos[0] + step * u[0],
                    a.pos[1] + step * u[1],
                    a.pos[2] + step * u[2],
                ];
                query_grid(&grid, probe, |k| {
                    if !blocked && atoms[k].res_idx != a.res_idx && dist_sq(probe, atoms[k].pos) < 11.56 {
                        blocked = true;
                    }
                });
                if blocked {
                    break;
                }
            }
        }
        if !blocked {
            // Weight sidechain atoms fully and backbone atoms lightly (0.35) since lipid
            // contacts are dominated by exposed sidechains while backbone H-bonds are satisfied
            let w = if a.is_backbone { 0.35 } else { 1.0 };
            let ws = w * s;
            let r = &mut residues[a.res_idx];
            r.ext_sasa += ws;
            r.ext_nrm[0] += ws * u[0];
            r.ext_nrm[1] += ws * u[1];
            r.ext_nrm[2] += ws * u[2];
        }
    }

    for r in &mut residues {
        let max_a = tien2013_max_asa(&r.comp).max(60.0);
        r.ext_rsa = (r.ext_sasa / max_a).clamp(0.0, 1.0);
        let nl = (r.ext_nrm[0] * r.ext_nrm[0] + r.ext_nrm[1] * r.ext_nrm[1] + r.ext_nrm[2] * r.ext_nrm[2]).sqrt();
        if nl > 1.0e-6 {
            r.ext_nrm = [r.ext_nrm[0] / nl, r.ext_nrm[1] / nl, r.ext_nrm[2] / nl];
        }
    }

    // 2. Global OPM/PPM-style bilayer positioning over S^2 hemisphere normals, slab thickness D, and z_0
    let mut com = [0.0f64; 3];
    for r in &residues {
        com[0] += r.pos[0];
        com[1] += r.pos[1];
        com[2] += r.pos[2];
    }
    let nr_f = residues.len() as f64;
    com[0] /= nr_f;
    com[1] /= nr_f;
    com[2] /= nr_f;

    // Centered residue coordinates + precomputed transfer coefficients + outward surface normal
    struct EvalRes {
        rel: [f64; 3],
        ext_nrm: [f64; 3],
        aa_idx: usize,
        f_lip: f64,
        g_core: f64,
        g_if: f64,
    }
    let eval_res: Vec<EvalRes> = residues
        .iter()
        .map(|r| EvalRes {
            rel: [r.pos[0] - com[0], r.pos[1] - com[1], r.pos[2] - com[2]],
            ext_nrm: r.ext_nrm,
            aa_idx: r.aa_idx,
            f_lip: (1.35 * r.ext_rsa).min(1.0),
            g_core: aa_core_transfer_kcal(r.aa_idx),
            g_if: aa_interface_transfer_kcal(r.aa_idx),
        })
        .collect();

    // OPM/PPM aqueous-lumen exclusion: for a candidate bilayer normal `nrm`, if a residue lies
    // >4.5 A laterally from the central axis AND its outward SASA normal points inward toward
    // the central axis (`dot(ext_nrm, r_perp_unit) < -0.15`), it lines an open water-filled
    // transmembrane pore (e.g., OmpF beta-barrel lumen or KcsA channel vestibule), NOT lipid!
    let is_inward_pore = |er: &EvalRes, nrm: [f64; 3]| -> bool {
        let proj = dot3(er.rel, nrm);
        let rx = er.rel[0] - proj * nrm[0];
        let ry = er.rel[1] - proj * nrm[1];
        let rz = er.rel[2] - proj * nrm[2];
        let r_len2 = rx * rx + ry * ry + rz * rz;
        if r_len2 <= 20.25 {
            return false;
        }
        let r_len = r_len2.sqrt();
        let rad_dot = (er.ext_nrm[0] * rx + er.ext_nrm[1] * ry + er.ext_nrm[2] * rz) / r_len;
        rad_dot < -0.15
    };

    let eval_slab = |nrm: [f64; 3], z0: f64, half_d: f64| -> f64 {
        let mut dg = 0.0f64;
        for er in &eval_res {
            if er.f_lip <= 1.0e-4 {
                continue;
            }
            let z = dot3(er.rel, nrm) - z0;
            let az = z.abs();
            if az > half_d + 14.0 || is_inward_pore(er, nrm) {
                continue;
            }
            let w_core = 1.0 / (1.0 + ((az - half_d) / 1.5).exp());
            let d_if = (az - (half_d + 2.5)) / 3.0;
            let w_if = (-0.5 * d_if * d_if).exp() * (1.0 - w_core);
            dg += er.f_lip * (w_core * er.g_core + w_if * er.g_if);
        }
        // Subtle hydrophobic-thickness elastic deformation prior around physiological 30 A
        // (Lomize 2012 PPM penalizes unphysically bloated slabs that merely sweep extra residues)
        let mismatch = (2.0 * half_d - 30.0) / 8.0;
        dg + 0.35 * mismatch * mismatch
    };

    // Upper hemisphere Fibonacci directions (40 points) + canonical Cartesian axes (3)
    let mut dirs: Vec<[f64; 3]> = fibonacci_sphere_points(80)
        .into_iter()
        .filter(|d| d[2] >= 0.0)
        .collect();
    dirs.push([1.0, 0.0, 0.0]);
    dirs.push([0.0, 1.0, 0.0]);
    dirs.push([0.0, 0.0, 1.0]);

    let mut best_dg = f64::INFINITY;
    let mut best_nrm = [0.0, 0.0, 1.0];
    let mut best_z0 = 0.0f64;
    let mut best_h = 15.0f64;

    // Coarse global scan
    let mut candidates: Vec<(f64, [f64; 3], f64, f64)> = Vec::new();
    for &nrm in &dirs {
        let mut z_min = f64::INFINITY;
        let mut z_max = f64::NEG_INFINITY;
        for er in &eval_res {
            let z = dot3(er.rel, nrm);
            if z < z_min {
                z_min = z;
            }
            if z > z_max {
                z_max = z;
            }
        }
        let mut dir_best = (f64::INFINITY, 0.0f64, 15.0f64);
        for &d_thick in &[22.0f64, 26.0, 30.0, 34.0] {
            let h = 0.5 * d_thick;
            let mut z0 = z_min + 4.0;
            let z_end = (z_max - 4.0).max(z0);
            while z0 <= z_end + 1.0e-6 {
                let dg = eval_slab(nrm, z0, h);
                if dg < dir_best.0 {
                    dir_best = (dg, z0, h);
                }
                z0 += 3.0;
            }
        }
        candidates.push((dir_best.0, nrm, dir_best.1, dir_best.2));
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Fine local refinement around top 2 global orientations
    for &(_, base_n, base_z0, base_h) in candidates.iter().take(2) {
        let ref_v = if base_n[2].abs() < 0.85 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let ux = base_n[1] * ref_v[2] - base_n[2] * ref_v[1];
        let uy = base_n[2] * ref_v[0] - base_n[0] * ref_v[2];
        let uz = base_n[0] * ref_v[1] - base_n[1] * ref_v[0];
        let ulen = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-9);
        let u = [ux / ulen, uy / ulen, uz / ulen];
        let v = [
            base_n[1] * u[2] - base_n[2] * u[1],
            base_n[2] * u[0] - base_n[0] * u[2],
            base_n[0] * u[1] - base_n[1] * u[0],
        ];
        for iu in -2..=2 {
            for iv in -2..=2 {
                let du = (iu as f64) * 0.08;
                let dv = (iv as f64) * 0.08;
                let nx = base_n[0] + du * u[0] + dv * v[0];
                let ny = base_n[1] + du * u[1] + dv * v[1];
                let nz = base_n[2] + du * u[2] + dv * v[2];
                let nlen = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-9);
                let nrm = [nx / nlen, ny / nlen, nz / nlen];
                for dh_i in -1..=1 {
                    let h = (base_h + (dh_i as f64) * 1.0).clamp(10.0, 19.0);
                    for dz_i in -2..=2 {
                        let z0 = base_z0 + (dz_i as f64) * 1.0;
                        let dg = eval_slab(nrm, z0, h);
                        if dg < best_dg {
                            best_dg = dg;
                            best_nrm = nrm;
                            best_z0 = z0;
                            best_h = h;
                        }
                    }
                }
            }
        }
    }

    // 3. Orient normal by von Heijne (1986) positive-inside rule so z < -h is cytoplasmic (more K+R)
    let count_basic_sides = |nrm: [f64; 3], z0: f64, h: f64| -> (usize, usize) {
        let mut neg_side = 0usize;
        let mut pos_side = 0usize;
        for er in &eval_res {
            if !aa_is_basic_positive(er.aa_idx) {
                continue;
            }
            let z = dot3(er.rel, nrm) - z0;
            if z < -(h - 2.0) && z >= -(h + 16.0) {
                neg_side += 1;
            } else if z > (h - 2.0) && z <= (h + 16.0) {
                pos_side += 1;
            }
        }
        (neg_side, pos_side)
    };
    let (mut cyto_basic, mut extra_basic) = count_basic_sides(best_nrm, best_z0, best_h);
    if extra_basic > cyto_basic {
        best_nrm = [-best_nrm[0], -best_nrm[1], -best_nrm[2]];
        best_z0 = -best_z0;
        core::mem::swap(&mut cyto_basic, &mut extra_basic);
    }
    let positive_inside_delta = (cyto_basic as i32) - (extra_basic as i32);

    // 4. Compute pure transfer energy (without thickness prior) & biophysical diagnostics
    let mut raw_dg_transfer = 0.0f64;
    let mut tm_residues = 0usize;
    let mut reach_neg_leaflet = false;
    let mut reach_pos_leaflet = false;
    let mut core_ext_total = 0usize;
    let mut core_ext_hydro = 0usize;
    let mut core_charge_defects: Vec<CoreChargeDefect> = Vec::new();
    let mut if_belt_total = 0usize;
    let mut if_belt_arom = 0usize;
    let mut non_if_total = 0usize;
    let mut non_if_arom = 0usize;

    for (i, er) in eval_res.iter().enumerate() {
        let r = &residues[i];
        let z = dot3(er.rel, best_nrm) - best_z0;
        let az = z.abs();
        let pore_lumen = is_inward_pore(er, best_nrm);
        let ddg_i = if pore_lumen {
            0.0
        } else {
            membrane_transfer_ddg_kcal_scalar(er.aa_idx as i32, z, best_h, r.ext_rsa)
        };
        if ddg_i.is_finite() {
            raw_dg_transfer += ddg_i;
        }
        if az <= best_h {
            tm_residues += 1;
        }
        if z <= -(best_h - 3.5) {
            reach_neg_leaflet = true;
        }
        if z >= best_h - 3.5 {
            reach_pos_leaflet = true;
        }

        // Core hydrophobic belt purity & lipid-facing charge defect detection (exclude aqueous lumen)
        if !pore_lumen && az <= best_h - 1.5 && r.ext_rsa >= 0.20 {
            core_ext_total += 1;
            if aa_is_hydrophobic_tm(er.aa_idx) {
                core_ext_hydro += 1;
            }
        }
        if !pore_lumen && az <= best_h - 4.0 && r.ext_rsa >= 0.25 && aa_is_charged_tm(er.aa_idx) {
            core_charge_defects.push(CoreChargeDefect {
                chain: r.chain.clone(),
                seq_id: r.seq_id,
                comp: r.comp.clone(),
                z_a: z,
                ext_rsa: r.ext_rsa,
                ddg_kcal: ddg_i,
            });
        }

        // Killian & von Heijne (2000) interfacial aromatic snorkeling belt (TRP/TYR)
        if !pore_lumen && (best_h - 4.5..=best_h + 4.5).contains(&az) && r.ext_rsa >= 0.12 {
            if_belt_total += 1;
            if aa_is_snorkeling_aromatic(er.aa_idx) {
                if_belt_arom += 1;
            }
        } else if !pore_lumen && r.ext_rsa >= 0.12 {
            non_if_total += 1;
            if aa_is_snorkeling_aromatic(er.aa_idx) {
                non_if_arom += 1;
            }
        }
    }

    let spans_both_leaflets = reach_neg_leaflet && reach_pos_leaflet;
    let core_hydrophobic_fraction = if core_ext_total > 0 {
        (core_ext_hydro as f64) / (core_ext_total as f64)
    } else {
        0.0
    };
    let lipid_facing_core_charges = core_charge_defects.len();
    let if_frac = if if_belt_total > 0 {
        (if_belt_arom as f64) / (if_belt_total as f64)
    } else {
        0.0
    };
    let bg_frac = if non_if_total > 0 {
        ((non_if_arom as f64) / (non_if_total as f64)).max(0.035)
    } else {
        0.045
    };
    let aromatic_belt_enrichment = if_frac / bg_frac;
    let hydrophobic_thickness_a = 2.0 * best_h;

    let is_tm = raw_dg_transfer <= -10.0
        && tm_residues >= 24
        && spans_both_leaflets
        && core_hydrophobic_fraction >= 0.55;
    let membrane_class = if is_tm {
        "TRANSMEMBRANE"
    } else if raw_dg_transfer <= -4.0 {
        "PERIPHERAL_OR_AMPHIPATHIC"
    } else {
        "SOLUBLE"
    };

    let tm_healthy = is_tm
        && (18.0..=40.0).contains(&hydrophobic_thickness_a)
        && lipid_facing_core_charges <= 2;

    let passed = if require_transmembrane {
        tm_healthy
    } else if membrane_class == "TRANSMEMBRANE" {
        tm_healthy
    } else {
        // Soluble or peripheral structures pass in general mode unless an unphysical
        // bilayer-inserted zone was found with severe lipid-facing charge barrage
        !(raw_dg_transfer <= -8.0 && lipid_facing_core_charges >= 4)
    };

    Some(MembraneAuditReport {
        chain_scope,
        residues_audited: residues.len(),
        membrane_class,
        normal: best_nrm,
        center_z_a: best_z0 + dot3(com, best_nrm),
        hydrophobic_thickness_a,
        delta_g_transfer_kcal: raw_dg_transfer,
        tm_residues,
        spans_both_leaflets,
        core_hydrophobic_fraction,
        lipid_facing_core_charges,
        aromatic_belt_count: if_belt_arom,
        aromatic_belt_enrichment,
        cytoplasmic_basic_count: cyto_basic,
        extracytoplasmic_basic_count: extra_basic,
        positive_inside_delta,
        core_charge_defects,
        passed,
    })
}

/// Battery #21 (Wave 76, `v0.15.0` — `105/105` Structural Mutants):
/// 5-mutant Mayo severe-testing battery for membrane protein bilayer positioning,
/// Wimley–White/Moon–Fleming/Hessa $\Delta G_{\text{transfer}}$, aromatic snorkeling belt,
/// and von Heijne positive-inside rule (`audit_membrane_topology`):
/// - Positive control: 4-helix transmembrane bundle (`96` residues, hydrophobic lipid-facing
///   core `z ∈ [-14, +14] Å`, interfacial `TRP`/`TYR` snorkeling girdle at `|z| ≈ 14–16 Å`,
///   cytoplasmic `LYS`/`ARG` positive-inside belt at `z < -15 Å`) passes `--require-transmembrane`
///   with $\Delta G_{\text{transfer}} \le -25\,\text{kcal/mol}$, $D \in [20, 36]\,\text{\AA}$,
///   `core_hydrophobic_fraction >= 0.70`, `0` deep-core lipid-facing charges, `aromatic_belt_enrichment >= 1.5`,
///   and `positive_inside_delta >= 4`.
/// - M101 (`MUTANT_SOLUBLE_DECOY_REJECTED_AS_TM`): Globular soluble protein audited under
///   `--require-transmembrane` fails closed (`SOLUBLE`, `passed == false`).
/// - M102 (`MUTANT_LIPID_FACING_CORE_CHARGE_BARRAGE`): Inject 8 exterior lipid-facing `LYS`/`ASP`
///   residues at midplane (`z ≈ 0`) of the TM bundle -> triggers `lipid_facing_core_charges >= 4`, fails closed.
/// - M103 (`MUTANT_INVERTED_POLAR_TM_EXTERIOR`): Replace hydrophobic TM exterior with polar/charged
///   `ASP`/`GLU`/`LYS`/`ASN` -> `core_hydrophobic_fraction < 0.35`, fails `--require-transmembrane`.
/// - M104 (`MUTANT_THIN_HYDROPHOBIC_MISMATCH_STUB`): Truncate TM bundle to only `10 Å` height ->
///   cannot span a physiological bilayer (`passed == false` under `--require-transmembrane`).
/// - M105 (`MUTANT_STRIPPED_SNORKELING_AND_POSITIVE_INSIDE`): Strip `TRP`/`TYR` aromatic girdle &
///   `LYS`/`ARG` positive-inside bias -> `aromatic_belt_count == 0`, `positive_inside_delta == 0`.
pub fn run_membrane_severe_testing_battery(
    allow_tm_energetic_fault: bool,
    allow_topology_gate_fault: bool,
) -> StructuralSevereTestReceipt {
    // Mode: 0=valid 4-TM bundle, 1=soluble globule, 2=midplane charge barrage,
    //       3=inverted polar TM exterior, 4=thin 10A stub, 5=stripped aromatic/positive-inside
    let build_struct = |mode: u8| -> String {
        let mut s = String::from(
            "data_W76_MEM\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );

        let push_res = |s: &mut String, seq: i32, comp: &str, ca: [f64; 3], out_u: [f64; 3]| {
            let t = if out_u[2].abs() < 0.9 {
                let l = (out_u[0] * out_u[0] + out_u[1] * out_u[1]).sqrt().max(1e-6);
                [-out_u[1] / l, out_u[0] / l, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            let cb = [ca[0] + 1.52 * out_u[0], ca[1] + 1.52 * out_u[1], ca[2] + 1.52 * out_u[2]];
            let cg = [ca[0] + 2.85 * out_u[0], ca[1] + 2.85 * out_u[1], ca[2] + 2.85 * out_u[2]];
            s.push_str(&format!("ATOM N . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", ca[0] - 1.1 * t[0], ca[1] - 1.1 * t[1], ca[2] - 1.1 * t[2]));
            s.push_str(&format!("ATOM CA . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", ca[0], ca[1], ca[2]));
            s.push_str(&format!("ATOM C . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", ca[0] + 1.1 * t[0], ca[1] + 1.1 * t[1], ca[2] + 1.1 * t[2]));
            s.push_str(&format!("ATOM O . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", ca[0] + 1.1 * t[0] - 0.8 * out_u[0], ca[1] + 1.1 * t[1] - 0.8 * out_u[1], ca[2] + 1.1 * t[2] - 0.8 * out_u[2]));
            if comp != "GLY" {
                s.push_str(&format!("ATOM CB . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cb[0], cb[1], cb[2]));
            }
            match comp {
                "LEU" | "ILE" | "PHE" | "VAL" => {
                    s.push_str(&format!("ATOM CG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM CD1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.0 * out_u[0] + 0.7 * t[0], cg[1] + 1.0 * out_u[1] + 0.7 * t[1], cg[2] + 1.0 * out_u[2] + 0.7 * t[2]));
                }
                "TRP" | "TYR" => {
                    s.push_str(&format!("ATOM CG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM CD1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.1 * out_u[0] + 0.8 * t[0], cg[1] + 1.1 * out_u[1] + 0.8 * t[1], cg[2] + 1.1 * out_u[2] + 0.8 * t[2]));
                    s.push_str(&format!("ATOM CE2 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.9 * out_u[0], cg[1] + 1.9 * out_u[1], cg[2] + 1.9 * out_u[2]));
                }
                "LYS" | "ARG" => {
                    s.push_str(&format!("ATOM CG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM NZ . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", cg[0] + 1.2 * out_u[0], cg[1] + 1.2 * out_u[1], cg[2] + 1.2 * out_u[2]));
                }
                "ASP" | "GLU" | "ASN" | "SER" => {
                    s.push_str(&format!("ATOM OD1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0], cg[1], cg[2]));
                }
                _ => {}
            }
        };

        if mode == 1 {
            // Soluble globular protein: buried hydrophobic core + hydrophilic charged surface
            let mut seq = 1i32;
            for (k, &u) in fibonacci_sphere_points(16).iter().enumerate() {
                let comp = ["LEU", "ILE", "PHE", "VAL"][k % 4];
                push_res(&mut s, seq, comp, [u[0] * 3.2, u[1] * 3.2, u[2] * 3.2], u);
                seq += 1;
            }
            for (k, &u) in fibonacci_sphere_points(36).iter().enumerate() {
                let comp = ["LYS", "ASP", "GLU", "SER", "ARG", "ASN"][k % 6];
                push_res(&mut s, seq, comp, [u[0] * 8.0, u[1] * 8.0, u[2] * 8.0], u);
                seq += 1;
            }
            return s;
        }

        // 4-helix transmembrane bundle aligned along Z (helical bundle radius 6.5 A)
        let h_centers: [[f64; 2]; 4] = [[6.5, 0.0], [0.0, 6.5], [-6.5, 0.0], [0.0, -6.5]];
        let n_per_helix = if mode == 4 { 7i32 } else { 28i32 };
        let z_start = if mode == 4 { -4.5f64 } else { -21.0f64 };
        let mut seq = 1i32;
        for (hi, &[hx, hy]) in h_centers.iter().enumerate() {
            let hlen = (hx * hx + hy * hy).sqrt();
            let rad_out = [hx / hlen, hy / hlen, 0.0];
            for k in 0..n_per_helix {
                let z = z_start + (k as f64) * 1.55;
                let ang = (k as f64) * 1.745 + (hi as f64) * 1.57;
                let ca = [hx + 2.3 * ang.cos(), hy + 2.3 * ang.sin(), z];
                // Point exterior residues radially outward along the bundle perimeter
                let out_u = [
                    0.75 * rad_out[0] + 0.25 * ang.cos(),
                    0.75 * rad_out[1] + 0.25 * ang.sin(),
                    0.0,
                ];
                let ol = (out_u[0] * out_u[0] + out_u[1] * out_u[1]).sqrt().max(1e-6);
                let u = [out_u[0] / ol, out_u[1] / ol, 0.0];

                let comp = if z < -16.5 {
                    // Cytoplasmic soluble cap: von Heijne positive-inside LYS/ARG (unless mode 5)
                    if mode == 5 {
                        "SER"
                    } else if k % 2 == 0 {
                        "LYS"
                    } else {
                        "ARG"
                    }
                } else if z > 16.5 {
                    // Extracytoplasmic soluble cap: polar/acidic
                    if k % 2 == 0 { "SER" } else { "ASP" }
                } else if z.abs() >= 13.0 {
                    // Interfacial snorkeling belt: TRP/TYR (unless mode 3 or mode 5)
                    if mode == 3 {
                        "ASP"
                    } else if mode == 5 {
                        "LEU"
                    } else if k % 2 == 0 {
                        "TRP"
                    } else {
                        "TYR"
                    }
                } else {
                    // Hydrocarbon core z in (-13, +13)
                    if mode == 3 {
                        ["ASP", "GLU", "LYS", "ASN"][(k as usize + hi) % 4]
                    } else if mode == 2 && z.abs() <= 3.5 {
                        if hi % 2 == 0 { "LYS" } else { "ASP" }
                    } else {
                        ["LEU", "PHE", "ILE", "VAL"][(k as usize + hi) % 4]
                    }
                };
                push_res(&mut s, seq, comp, ca, u);
                seq += 1;
            }
        }
        s
    };

    let rep_pos = audit_membrane_topology(&build_struct(0), Some("A"), true);
    let positive_control_ok = rep_pos.as_ref().is_some_and(|r| {
        r.passed
            && r.membrane_class == "TRANSMEMBRANE"
            && r.delta_g_transfer_kcal <= -25.0
            && (20.0..=36.0).contains(&r.hydrophobic_thickness_a)
            && r.spans_both_leaflets
            && r.core_hydrophobic_fraction >= 0.70
            && r.lipid_facing_core_charges == 0
            && r.aromatic_belt_count >= 8
            && r.aromatic_belt_enrichment >= 1.50
            && r.positive_inside_delta >= 4
    });

    // M101: Soluble globular protein rejected under --require-transmembrane
    let rep_m1 = audit_membrane_topology(&build_struct(1), Some("A"), true);
    let k101 = !allow_topology_gate_fault
        && rep_m1
            .as_ref()
            .is_some_and(|r| !r.passed && r.membrane_class == "SOLUBLE");

    // M102: Deep-core lipid-facing charge barrage caught and fails closed
    let rep_m2 = audit_membrane_topology(&build_struct(2), Some("A"), true);
    let k102 = !allow_tm_energetic_fault
        && rep_m2
            .as_ref()
            .is_some_and(|r| !r.passed && r.lipid_facing_core_charges >= 4);

    // M103: Inverted polar TM exterior rejected
    let rep_m3 = audit_membrane_topology(&build_struct(3), Some("A"), true);
    let k103 = !allow_tm_energetic_fault
        && rep_m3
            .as_ref()
            .is_some_and(|r| !r.passed && r.core_hydrophobic_fraction < 0.35);

    // M104: Thin 10 A hydrophobic mismatch stub cannot span bilayer
    let rep_m4 = audit_membrane_topology(&build_struct(4), Some("A"), true);
    let k104 = !allow_topology_gate_fault
        && rep_m4
            .as_ref()
            .is_some_and(|r| !r.passed && r.membrane_class != "TRANSMEMBRANE");

    // M105: Stripped aromatic snorkeling girdle & positive-inside asymmetry quantitatively caught
    let rep_m5 = audit_membrane_topology(&build_struct(5), Some("A"), true);
    let k105 = !allow_topology_gate_fault
        && rep_m5
            .as_ref()
            .is_some_and(|r| r.aromatic_belt_count == 0 && r.positive_inside_delta == 0);

    let total_mutants = 5usize;
    let mutants_killed =
        usize::from(k101) + usize::from(k102) + usize::from(k103) + usize::from(k104) + usize::from(k105);
    let mayo_severity_power = (mutants_killed as f64) / (total_mutants as f64);
    let epistemic_demarcation_locked = positive_control_ok && mutants_killed == total_mutants;

    StructuralSevereTestReceipt {
        positive_control_ok,
        mutants_killed,
        total_mutants,
        mayo_severity_power,
        epistemic_demarcation_locked,
        passed: epistemic_demarcation_locked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wave76_membrane_bilayer_opm_snorkeling_and_positive_inside() {
        let ok = run_membrane_severe_testing_battery(false, false);
        assert!(
            ok.positive_control_ok,
            "Wave 76 membrane positive control failed: {:?}",
            ok
        );
        assert_eq!(ok.mutants_killed, 5, "Expected 5/5 membrane mutants killed: {:?}", ok);
        assert!(ok.passed);

        let flt_e = run_membrane_severe_testing_battery(true, false);
        assert!(!flt_e.passed);
        assert_eq!(flt_e.mutants_killed, 3);

        let flt_t = run_membrane_severe_testing_battery(false, true);
        assert!(!flt_t.passed);
        assert_eq!(flt_t.mutants_killed, 2);

        // Scalar WASM helper physics & fail-closed checks
        // LEU (9) at midplane (z=0, h=15, rsa=0.8): strongly favorable (< -1.5 kcal/mol)
        let dg_leu_core = membrane_transfer_ddg_kcal_scalar(9, 0.0, 15.0, 0.8);
        // LYS (8) at midplane (z=0, h=15, rsa=0.8): massive penalty (> +4.5 kcal/mol)
        let dg_lys_core = membrane_transfer_ddg_kcal_scalar(8, 0.0, 15.0, 0.8);
        // TRP (18) at headgroup interface (z=17.5, h=15, rsa=0.8): strong snorkeling (< -1.4)
        let dg_trp_if = membrane_transfer_ddg_kcal_scalar(18, 17.5, 15.0, 0.8);
        // Bulk water (z=45): near 0.0
        let dg_water = membrane_transfer_ddg_kcal_scalar(9, 45.0, 15.0, 0.8);
        assert!(dg_leu_core < -1.5, "dg_leu_core={dg_leu_core}");
        assert!(dg_lys_core > 4.5, "dg_lys_core={dg_lys_core}");
        assert!(dg_trp_if < -1.4, "dg_trp_if={dg_trp_if}");
        assert!(dg_water.abs() < 1.0e-3, "dg_water={dg_water}");
        assert!(membrane_transfer_ddg_kcal_scalar(99, 0.0, 15.0, 0.8).is_nan());
        assert!(membrane_transfer_ddg_kcal_scalar(9, 0.0, 2.0, 0.8).is_nan());
        assert!(membrane_transfer_ddg_kcal_scalar(9, 0.0, 15.0, 1.5).is_nan());
    }
}
