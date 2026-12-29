// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Reference-Free Protein-Protein Interface (PPI) Biophysics Auditor (`Wave 73`, `v0.12.0`)
//!
//! Pure-`std` (`wasm32-unknown-unknown` + native CLI) reference-free biophysical verifier for
//! multimeric assemblies and *de novo* designed protein binders (AlphaFold 3, Boltz-2, Chai-1,
//! RFdiffusion, BindCraft, cryo-EM complexes) requiring **zero** experimental crystal reference:
//!
//! 1. **Lawrence & Colman (1993) Shape Complementarity ($S_c$)**
//!    (*J. Mol. Biol.* 234(4):946–950, DOI `10.1006/jmbi.1993.1648`): outward-facing van der Waals
//!    molecular surface dot generation with analytic unit normals and Gaussian-weighted antiparallel
//!    normal dot product $S(x_i) = (\mathbf{n}_A \cdot (-\mathbf{n}_B))\exp(-w\|x_i - x_j\|^2)$
//!    ($w = 0.5\,\text{\AA}^{-2}$, $1.5\,\text{\AA}$ peripheral trimming, symmetric median).
//! 2. **Eisenberg & McLachlan (1986) / PDBePISA Krissinel & Henrick (2007) Solvation Free Energy ($\Delta^i G$) & Buried Surface Area ($\mathrm{BSA}_{\text{int}}$)**
//!    (*Nature* 319:199–203, DOI `10.1038/319199a0`; *J. Mol. Biol.* 372(3):774–797,
//!    DOI `10.1016/j.jmb.2007.05.022`): exact single-pass $O(N_{\text{iface}})$ Shrake–Rupley SASA
//!    burial with atomic solvation parameters ($\Delta\sigma_k$) plus polar H-bond ($-0.44$ kcal/mol)
//!    and salt-bridge ($-0.15$ kcal/mol) enthalpy compensation.
//! 3. **Fleming & Rose (2005) Newly Buried Unsatisfied Polar Atoms ($\Delta\mathrm{BUNS}_{\text{int}}$) & Barlow–Thornton (1983) Salt Bridges / Like-Charge Repulsion**
//!    catching uncompensated buried charges and electrostatically incompatible binder designs.
//! 4. **Jones & Thornton (1996) Interface Packing & Gap Index ($V_{\text{gap}} / \mathrm{BSA}_{\text{int}}$)**
//!    (*PNAS* 93(1):13–20, DOI `10.1073/pnas.93.1.13`): $1.0\,\text{\AA}$ interstitial cavity voxel
//!    integration between partner molecular surfaces plus inter-chain steric penetration detection.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::structural::{
    bondi_vdw_radius_elem, ensure_mmcif, fibonacci_sphere_points, split_mmcif_tokens,
    SoaCoords3D, SpatialVoxelGrid3D, StructuralSevereTestReceipt,
};

#[derive(Clone, Debug)]
struct PpiAtom {
    seq_id: i32,
    comp: String,
    atom_name: String,
    pos: [f64; 3],
    vdw_r: f64,
    asp_cal: f64,
    charge_sign: i8,
    is_polar: bool,
    is_hydrophobic: bool,
}

#[derive(Clone, Debug)]
pub struct PpiInterfaceMetrics {
    pub chain_a: String,
    pub chain_b: String,
    pub interface_residues_a: usize,
    pub interface_residues_b: usize,
    pub bsa_a_a2: f64,
    pub bsa_b_a2: f64,
    pub bsa_interface_a2: f64,
    pub hydrophobic_bsa_frac: f64,
    pub shape_complementarity_sc: f64,
    pub sc_a_to_b: f64,
    pub sc_b_to_a: f64,
    pub sc_dots_evaluated: usize,
    pub delta_i_g_solv_kcal: f64,
    pub delta_i_g_total_kcal: f64,
    pub inter_hbonds: usize,
    pub inter_salt_bridges: usize,
    pub inter_disulfides: usize,
    pub delta_buns_interface: usize,
    pub like_charge_clashes: usize,
    pub inter_chain_clashes: usize,
    pub min_inter_dist_a: f64,
    pub gap_volume_a3: f64,
    pub gap_index_a: f64,
    pub plausibility_score: f64,
    pub classification: &'static str,
    pub passed: bool,
}

#[derive(Clone, Debug)]
pub struct PpiBiophysicsAuditReport {
    pub protein_chains_found: usize,
    pub interfaces_audited: usize,
    pub plausible_interfaces: usize,
    pub primary_interface: Option<PpiInterfaceMetrics>,
    pub interfaces: Vec<PpiInterfaceMetrics>,
    pub passed: bool,
}

fn is_protein_residue_comp(comp: &str) -> bool {
    matches!(
        comp,
        "ALA" | "ARG" | "ASN" | "ASP" | "CYS"
            | "GLN" | "GLU" | "GLY" | "HIS" | "ILE"
            | "LEU" | "LYS" | "MET" | "PHE" | "PRO"
            | "SER" | "THR" | "TRP" | "TYR" | "VAL"
            | "MSE" | "SEP" | "TPO" | "PTR" | "CSO"
            | "SEC" | "PYL" | "KCX" | "MLY" | "HYP"
    )
}

/// Eisenberg & McLachlan (1986) atomic solvation parameter `Delta_sigma` in `cal / (mol * A^2)`.
/// Positive values favor burial (apolar C/S -> negative `Delta^i G` on SASA loss); negative values
/// penalize desolvation of polar (`N`/`O`) and charged (`O-`/`N+`) atoms.
#[inline]
fn eisenberg_mclachlan_asp_cal(comp: &str, atom_name: &str, elem: &str) -> (f64, i8) {
    if elem == "C" {
        return (16.0, 0);
    }
    if elem == "S" || elem == "SE" {
        return (21.0, 0);
    }
    if elem == "O" {
        if (comp == "ASP" && (atom_name == "OD1" || atom_name == "OD2"))
            || (comp == "GLU" && (atom_name == "OE1" || atom_name == "OE2"))
            || atom_name == "OXT"
        {
            return (-24.0, -1);
        }
        return (-6.0, 0);
    }
    if elem == "N" {
        if (comp == "LYS" && atom_name == "NZ")
            || (comp == "ARG" && (atom_name == "NH1" || atom_name == "NH2" || atom_name == "NE"))
        {
            return (-50.0, 1);
        }
        return (-6.0, 0);
    }
    (-6.0, 0)
}

#[inline]
fn is_salt_bridge_cation(comp: &str, atom_name: &str) -> bool {
    (comp == "LYS" && atom_name == "NZ")
        || (comp == "ARG" && (atom_name == "NH1" || atom_name == "NH2" || atom_name == "NE"))
        || (comp == "HIS" && (atom_name == "ND1" || atom_name == "NE2"))
}

#[inline]
fn is_salt_bridge_anion(comp: &str, atom_name: &str) -> bool {
    (comp == "ASP" && (atom_name == "OD1" || atom_name == "OD2"))
        || (comp == "GLU" && (atom_name == "OE1" || atom_name == "OE2"))
        || atom_name == "OXT"
}

fn infer_element_from_atom(atom_name: &str, type_symbol: Option<&str>) -> String {
    if let Some(ts) = type_symbol {
        let up = ts.trim().to_ascii_uppercase();
        if !up.is_empty() && up != "." && up != "?" {
            return up;
        }
    }
    let trimmed = atom_name.trim_matches(|c: char| c.is_ascii_digit() || c == '\'' || c == '"');
    let first = trimmed.chars().next().unwrap_or('C').to_ascii_uppercase();
    first.to_string()
}

fn parse_protein_atoms_by_chain(src: &str) -> BTreeMap<String, Vec<PpiAtom>> {
    let norm = ensure_mmcif(src);
    let mmcif_text = norm.as_ref();

    let mut by_chain: BTreeMap<String, Vec<PpiAtom>> = BTreeMap::new();
    let mut seen: HashSet<(String, i32, String)> = HashSet::new();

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
            if let Some(ia) = idx_alt {
                let alt = toks[ia];
                if alt != "." && alt != "?" && alt != "A" {
                    continue;
                }
            }
            let comp = match idx_comp {
                Some(ic) => toks[ic].trim_matches('"').to_ascii_uppercase(),
                None => continue,
            };
            if !is_protein_residue_comp(&comp) {
                continue;
            }
            if let Some(ig) = idx_group {
                let g = toks[ig];
                if g != "ATOM" && !(g == "HETATM" && is_protein_residue_comp(&comp)) {
                    continue;
                }
            }
            let atom_name = match idx_atom {
                Some(ia) => toks[ia].trim_matches('"').to_ascii_uppercase(),
                None => continue,
            };
            let elem = infer_element_from_atom(&atom_name, idx_elem.map(|ie| toks[ie]));
            if elem == "H" || elem == "D" {
                continue;
            }
            let chain_raw = idx_auth_asym
                .and_then(|i| {
                    let s = toks[i].trim_matches('"');
                    if s == "." || s == "?" || s.is_empty() {
                        None
                    } else {
                        Some(s)
                    }
                })
                .or_else(|| idx_label_asym.map(|i| toks[i].trim_matches('"')))
                .unwrap_or("A");
            let chain = chain_raw.to_string();

            let seq_id = idx_auth_seq
                .and_then(|i| toks[i].parse::<i32>().ok())
                .or_else(|| idx_label_seq.and_then(|i| toks[i].parse::<i32>().ok()))
                .unwrap_or(0);

            let (x, y, z) = match (idx_x, idx_y, idx_z) {
                (Some(ix), Some(iy), Some(iz)) => {
                    match (
                        toks[ix].parse::<f64>(),
                        toks[iy].parse::<f64>(),
                        toks[iz].parse::<f64>(),
                    ) {
                        (Ok(x), Ok(y), Ok(z)) if x.is_finite() && y.is_finite() && z.is_finite() => {
                            (x, y, z)
                        }
                        _ => continue,
                    }
                }
                _ => continue,
            };

            if !seen.insert((chain.clone(), seq_id, atom_name.clone())) {
                continue;
            }

            let vdw_r = bondi_vdw_radius_elem(&elem);
            let (asp_cal, charge_sign) = eisenberg_mclachlan_asp_cal(&comp, &atom_name, &elem);
            let is_polar = elem == "N" || elem == "O";
            let is_hydrophobic = elem == "C" || elem == "S" || elem == "SE";

            by_chain.entry(chain).or_default().push(PpiAtom {
                seq_id,
                comp,
                atom_name,
                pos: [x, y, z],
                vdw_r,
                asp_cal,
                charge_sign,
                is_polar,
                is_hydrophobic,
            });
        }
    }

    by_chain
}

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn build_soa_from_atoms(atoms: &[PpiAtom]) -> SoaCoords3D {
    let mut soa = SoaCoords3D::with_capacity(atoms.len());
    for a in atoms {
        soa.xs.push(a.pos[0]);
        soa.ys.push(a.pos[1]);
        soa.zs.push(a.pos[2]);
    }
    soa
}

fn build_soa_from_points(pts: &[[f64; 3]]) -> SoaCoords3D {
    let mut soa = SoaCoords3D::with_capacity(pts.len());
    for p in pts {
        soa.xs.push(p[0]);
        soa.ys.push(p[1]);
        soa.zs.push(p[2]);
    }
    soa
}

#[inline]
fn query_grid_neighbors<F: FnMut(usize)>(
    grid: &SpatialVoxelGrid3D,
    pt: [f64; 3],
    mut visit: F,
) {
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

fn median_f64(vals: &mut [f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    crate::compact_sort_by(vals, |a, b| a.total_cmp(b));
    let m = vals.len();
    if m % 2 == 1 {
        vals[m / 2]
    } else {
        0.5 * (vals[m / 2 - 1] + vals[m / 2])
    }
}

/// Pure analytical composite reference-free protein-protein interface plausibility score in
/// `[0.0, 1.0]` fusing Lawrence–Colman (1993) shape complementarity (`S_c`), Shrake–Rupley
/// interface buried surface area (`BSA`), Eisenberg–McLachlan / PDBePISA solvation free energy
/// (`Delta^i G_total`), Fleming–Rose newly buried unsatisfied polar atoms (`Delta BUNS`),
/// like-charge electrostatic clashes, and inter-chain steric penetration.
///
/// Returns `-1.0` fail-closed on non-finite or out-of-range inputs.
pub fn ppi_interface_plausibility_score(
    bsa_interface_a2: f64,
    shape_complementarity_sc: f64,
    delta_i_g_total_kcal: f64,
    delta_buns_interface: u32,
    inter_chain_clashes: u32,
    like_charge_clashes: u32,
) -> f64 {
    if !bsa_interface_a2.is_finite()
        || !shape_complementarity_sc.is_finite()
        || !delta_i_g_total_kcal.is_finite()
        || bsa_interface_a2 < 0.0
        || !(-1.0..=1.0).contains(&shape_complementarity_sc)
    {
        return -1.0;
    }
    if bsa_interface_a2 < 50.0 {
        return 0.0;
    }
    let s_bsa = 1.0 / (1.0 + (-((bsa_interface_a2 - 420.0) / 140.0)).exp());
    let s_sc = 1.0 / (1.0 + (-((shape_complementarity_sc - 0.52) / 0.09)).exp());
    let s_dg = 1.0 / (1.0 + ((delta_i_g_total_kcal + 2.5) / 2.5).exp());
    let buns_per_100 = (delta_buns_interface as f64) / (bsa_interface_a2 / 100.0).max(1.0);
    let s_polar = (-0.85 * buns_per_100 - 0.65 * (like_charge_clashes as f64)).exp();
    let clash_gate = (-0.25 * (inter_chain_clashes as f64)).exp();
    let raw = 0.28 * s_bsa + 0.30 * s_sc + 0.24 * s_dg + 0.18 * s_polar;
    (raw * clash_gate).clamp(0.0, 1.0)
}

fn evaluate_chain_pair(
    chain_a_name: &str,
    atoms_a: &[PpiAtom],
    chain_b_name: &str,
    atoms_b: &[PpiAtom],
    sphere_dots: &[[f64; 3]],
) -> PpiInterfaceMetrics {
    const PROBE_R: f64 = 1.40;
    const SASA_GRID_CUTOFF: f64 = 6.80;
    const WIN_CUTOFF: f64 = 7.50;
    const WIN_CUTOFF_SQ: f64 = WIN_CUTOFF * WIN_CUTOFF;
    const SC_DOT_PERIPHERAL_MAX: f64 = 1.50;
    const SC_DOT_PERIPHERAL_MAX_SQ: f64 = SC_DOT_PERIPHERAL_MAX * SC_DOT_PERIPHERAL_MAX;
    const SC_WEIGHT_W: f64 = 0.50;

    let soa_a = build_soa_from_atoms(atoms_a);
    let soa_b = build_soa_from_atoms(atoms_b);

    let grid_a_win = SpatialVoxelGrid3D::build(&soa_a, WIN_CUTOFF);
    let grid_b_win = SpatialVoxelGrid3D::build(&soa_b, WIN_CUTOFF);
    let grid_a_sasa = SpatialVoxelGrid3D::build(&soa_a, SASA_GRID_CUTOFF);
    let grid_b_sasa = SpatialVoxelGrid3D::build(&soa_b, SASA_GRID_CUTOFF);
    let grid_a_vdw = SpatialVoxelGrid3D::build(&soa_a, 4.2);
    let grid_b_vdw = SpatialVoxelGrid3D::build(&soa_b, 4.2);

    let (grid_a_win, grid_b_win, grid_a_sasa, grid_b_sasa, grid_a_vdw, grid_b_vdw) = match (
        grid_a_win,
        grid_b_win,
        grid_a_sasa,
        grid_b_sasa,
        grid_a_vdw,
        grid_b_vdw,
    ) {
        (Some(a1), Some(b1), Some(a2), Some(b2), Some(a3), Some(b3)) => (a1, b1, a2, b2, a3, b3),
        _ => {
            return PpiInterfaceMetrics {
                chain_a: chain_a_name.to_string(),
                chain_b: chain_b_name.to_string(),
                interface_residues_a: 0,
                interface_residues_b: 0,
                bsa_a_a2: 0.0,
                bsa_b_a2: 0.0,
                bsa_interface_a2: 0.0,
                hydrophobic_bsa_frac: 0.0,
                shape_complementarity_sc: 0.0,
                sc_a_to_b: 0.0,
                sc_b_to_a: 0.0,
                sc_dots_evaluated: 0,
                delta_i_g_solv_kcal: 0.0,
                delta_i_g_total_kcal: 0.0,
                inter_hbonds: 0,
                inter_salt_bridges: 0,
                inter_disulfides: 0,
                delta_buns_interface: 0,
                like_charge_clashes: 0,
                inter_chain_clashes: 0,
                min_inter_dist_a: f64::INFINITY,
                gap_volume_a3: 0.0,
                gap_index_a: 0.0,
                plausibility_score: 0.0,
                classification: "IMPLAUSIBLE_OR_ARTIFACT",
                passed: false,
            };
        }
    };

    // 1. Identify interface-window atoms on A and B in O(N)
    let mut win_a: Vec<usize> = Vec::new();
    for (i, a) in atoms_a.iter().enumerate() {
        let mut min_d2 = f64::INFINITY;
        query_grid_neighbors(&grid_b_win, a.pos, |j| {
            let d2 = dist_sq(a.pos, atoms_b[j].pos);
            if d2 < min_d2 {
                min_d2 = d2;
            }
        });
        if min_d2 <= WIN_CUTOFF_SQ {
            win_a.push(i);
        }
    }

    let mut win_b: Vec<usize> = Vec::new();
    for (j, b) in atoms_b.iter().enumerate() {
        let mut min_d2 = f64::INFINITY;
        query_grid_neighbors(&grid_a_win, b.pos, |i| {
            let d2 = dist_sq(b.pos, atoms_a[i].pos);
            if d2 < min_d2 {
                min_d2 = d2;
            }
        });
        if min_d2 <= WIN_CUTOFF_SQ {
            win_b.push(j);
        }
    }

    // 2. Single-pass exact Shrake-Rupley monomer vs. complex SASA + Eisenberg-McLachlan Delta^i G
    //    (Simultaneously identifies buried atoms for Connolly solvent-excluded molecular surface Sc)
    let n_dots = sphere_dots.len() as f64;
    let mut sasa_iso_a: Vec<(usize, f64, f64)> = Vec::with_capacity(win_a.len());
    let mut sasa_iso_b: Vec<(usize, f64, f64)> = Vec::with_capacity(win_b.len());
    let mut buried_a_idx: Vec<usize> = Vec::new();
    let mut buried_b_idx: Vec<usize> = Vec::new();

    let mut bsa_a = 0.0f64;
    let mut bsa_b = 0.0f64;
    let mut hydro_bsa = 0.0f64;
    let mut delta_i_g_solv_cal = 0.0f64;
    let mut iface_res_a: BTreeSet<i32> = BTreeSet::new();
    let mut iface_res_b: BTreeSet<i32> = BTreeSet::new();
    let mut buried_atoms_pos: Vec<[f64; 3]> = Vec::new();

    let mut same_nbrs: Vec<usize> = Vec::with_capacity(64);
    let mut partner_nbrs: Vec<usize> = Vec::with_capacity(64);

    for &i in &win_a {
        let a = &atoms_a[i];
        let r_ext = a.vdw_r + PROBE_R;
        same_nbrs.clear();
        query_grid_neighbors(&grid_a_sasa, a.pos, |k| {
            if k != i {
                let r_sum = r_ext + atoms_a[k].vdw_r + PROBE_R;
                if dist_sq(a.pos, atoms_a[k].pos) < r_sum * r_sum {
                    same_nbrs.push(k);
                }
            }
        });
        partner_nbrs.clear();
        query_grid_neighbors(&grid_b_sasa, a.pos, |j| {
            let r_sum = r_ext + atoms_b[j].vdw_r + PROBE_R;
            if dist_sq(a.pos, atoms_b[j].pos) < r_sum * r_sum {
                partner_nbrs.push(j);
            }
        });

        let mut iso_free = 0usize;
        let mut cpx_free = 0usize;
        for u in sphere_dots {
            let pt = [
                a.pos[0] + r_ext * u[0],
                a.pos[1] + r_ext * u[1],
                a.pos[2] + r_ext * u[2],
            ];
            let mut occ_same = false;
            for &k in &same_nbrs {
                let rk = atoms_a[k].vdw_r + PROBE_R;
                if dist_sq(pt, atoms_a[k].pos) < rk * rk {
                    occ_same = true;
                    break;
                }
            }
            if occ_same {
                continue;
            }
            iso_free += 1;
            let mut occ_partner = false;
            for &j in &partner_nbrs {
                let rj = atoms_b[j].vdw_r + PROBE_R;
                if dist_sq(pt, atoms_b[j].pos) < rj * rj {
                    occ_partner = true;
                    break;
                }
            }
            if !occ_partner {
                cpx_free += 1;
            }
        }
        let area_per_dot = 4.0 * core::f64::consts::PI * r_ext * r_ext / n_dots;
        let s_iso = (iso_free as f64) * area_per_dot;
        let s_cpx = (cpx_free as f64) * area_per_dot;
        let d_bsa = (s_iso - s_cpx).max(0.0);
        sasa_iso_a.push((i, s_iso, s_cpx));
        if d_bsa > 0.05 {
            bsa_a += d_bsa;
            if a.is_hydrophobic {
                hydro_bsa += d_bsa;
            }
            // Delta_SASA = s_cpx - s_iso = -d_bsa; favorable for C/S (+16/+21 cal/mol/A^2)
            delta_i_g_solv_cal += a.asp_cal * (-d_bsa);
            iface_res_a.insert(a.seq_id);
            buried_atoms_pos.push(a.pos);
            buried_a_idx.push(i);
        }
    }

    for &j in &win_b {
        let b = &atoms_b[j];
        let r_ext = b.vdw_r + PROBE_R;
        same_nbrs.clear();
        query_grid_neighbors(&grid_b_sasa, b.pos, |k| {
            if k != j {
                let r_sum = r_ext + atoms_b[k].vdw_r + PROBE_R;
                if dist_sq(b.pos, atoms_b[k].pos) < r_sum * r_sum {
                    same_nbrs.push(k);
                }
            }
        });
        partner_nbrs.clear();
        query_grid_neighbors(&grid_a_sasa, b.pos, |i| {
            let r_sum = r_ext + atoms_a[i].vdw_r + PROBE_R;
            if dist_sq(b.pos, atoms_a[i].pos) < r_sum * r_sum {
                partner_nbrs.push(i);
            }
        });

        let mut iso_free = 0usize;
        let mut cpx_free = 0usize;
        for u in sphere_dots {
            let pt = [
                b.pos[0] + r_ext * u[0],
                b.pos[1] + r_ext * u[1],
                b.pos[2] + r_ext * u[2],
            ];
            let mut occ_same = false;
            for &k in &same_nbrs {
                let rk = atoms_b[k].vdw_r + PROBE_R;
                if dist_sq(pt, atoms_b[k].pos) < rk * rk {
                    occ_same = true;
                    break;
                }
            }
            if occ_same {
                continue;
            }
            iso_free += 1;
            let mut occ_partner = false;
            for &i in &partner_nbrs {
                let ri = atoms_a[i].vdw_r + PROBE_R;
                if dist_sq(pt, atoms_a[i].pos) < ri * ri {
                    occ_partner = true;
                    break;
                }
            }
            if !occ_partner {
                cpx_free += 1;
            }
        }
        let area_per_dot = 4.0 * core::f64::consts::PI * r_ext * r_ext / n_dots;
        let s_iso = (iso_free as f64) * area_per_dot;
        let s_cpx = (cpx_free as f64) * area_per_dot;
        let d_bsa = (s_iso - s_cpx).max(0.0);
        sasa_iso_b.push((j, s_iso, s_cpx));
        if d_bsa > 0.05 {
            bsa_b += d_bsa;
            if b.is_hydrophobic {
                hydro_bsa += d_bsa;
            }
            delta_i_g_solv_cal += b.asp_cal * (-d_bsa);
            iface_res_b.insert(b.seq_id);
            buried_atoms_pos.push(b.pos);
            buried_b_idx.push(j);
        }
    }

    let bsa_total = bsa_a + bsa_b;
    let bsa_interface_a2 = 0.5 * bsa_total;
    let hydrophobic_bsa_frac = if bsa_total > 1.0e-6 {
        (hydro_bsa / bsa_total).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // 3. Cross-chain steric clashes, disulfides, H-bonds, salt bridges, like-charge clashes
    let mut inter_chain_clashes = 0usize;
    let mut inter_disulfides = 0usize;
    let mut inter_hbonds = 0usize;
    let mut salt_bridge_pairs: BTreeSet<(i32, i32)> = BTreeSet::new();
    let mut like_charge_pairs: BTreeSet<(i32, i32)> = BTreeSet::new();
    let mut min_inter_dist_sq = f64::INFINITY;

    let has_counterion_near = |pos: [f64; 3], want_sign: i8| -> bool {
        let mut found = false;
        query_grid_neighbors(&grid_a_sasa, pos, |k| {
            if atoms_a[k].charge_sign == want_sign && dist_sq(pos, atoms_a[k].pos) <= 4.5 * 4.5 {
                found = true;
            }
        });
        if found {
            return true;
        }
        query_grid_neighbors(&grid_b_sasa, pos, |k| {
            if atoms_b[k].charge_sign == want_sign && dist_sq(pos, atoms_b[k].pos) <= 4.5 * 4.5 {
                found = true;
            }
        });
        found
    };

    for &i in &win_a {
        let a = &atoms_a[i];
        query_grid_neighbors(&grid_b_vdw, a.pos, |j| {
            let b = &atoms_b[j];
            let d2 = dist_sq(a.pos, b.pos);
            if d2 < min_inter_dist_sq {
                min_inter_dist_sq = d2;
            }
            if d2 <= 4.5 * 4.5 {
                iface_res_a.insert(a.seq_id);
                iface_res_b.insert(b.seq_id);
            }
            let is_disulfide = a.comp == "CYS"
                && b.comp == "CYS"
                && a.atom_name == "SG"
                && b.atom_name == "SG"
                && (1.75 * 1.75..=2.50 * 2.50).contains(&d2);
            if is_disulfide {
                inter_disulfides += 1;
            } else {
                let clash_cut = 0.72 * (a.vdw_r + b.vdw_r);
                if d2 < clash_cut * clash_cut {
                    inter_chain_clashes += 1;
                }
            }
            if a.is_polar && b.is_polar && (2.20 * 2.20..=3.50 * 3.50).contains(&d2) {
                let same_charge = a.charge_sign != 0 && a.charge_sign == b.charge_sign;
                if !same_charge {
                    inter_hbonds += 1;
                }
            }
            if d2 <= 4.0 * 4.0 {
                let sb_ab = (is_salt_bridge_cation(&a.comp, &a.atom_name)
                    && is_salt_bridge_anion(&b.comp, &b.atom_name))
                    || (is_salt_bridge_anion(&a.comp, &a.atom_name)
                        && is_salt_bridge_cation(&b.comp, &b.atom_name));
                if sb_ab {
                    salt_bridge_pairs.insert((a.seq_id, b.seq_id));
                }
                if a.charge_sign != 0 && a.charge_sign == b.charge_sign {
                    let opp = -a.charge_sign;
                    if !has_counterion_near(a.pos, opp) && !has_counterion_near(b.pos, opp) {
                        like_charge_pairs.insert((a.seq_id, b.seq_id));
                    }
                }
            }
        });
    }
    let inter_salt_bridges = salt_bridge_pairs.len();
    let like_charge_clashes = like_charge_pairs.len();
    let min_inter_dist_a = if min_inter_dist_sq.is_finite() {
        min_inter_dist_sq.sqrt()
    } else {
        f64::INFINITY
    };

    // 4. Fleming-Rose newly buried unsatisfied polar atoms (Delta BUNS_int)
    let is_polar_satisfied = |atom: &PpiAtom, own_is_a: bool, own_idx: usize| -> bool {
        let mut sat = false;
        query_grid_neighbors(&grid_a_vdw, atom.pos, |k| {
            if sat {
                return;
            }
            if own_is_a && (k == own_idx || atoms_a[k].seq_id == atom.seq_id) {
                return;
            }
            let other = &atoms_a[k];
            let d2 = dist_sq(atom.pos, other.pos);
            if other.is_polar && (2.20 * 2.20..=3.50 * 3.50).contains(&d2) {
                if !(atom.charge_sign != 0 && atom.charge_sign == other.charge_sign) {
                    sat = true;
                }
            } else if d2 <= 4.0 * 4.0
                && atom.charge_sign != 0
                && other.charge_sign == -atom.charge_sign
            {
                sat = true;
            }
        });
        if sat {
            return true;
        }
        query_grid_neighbors(&grid_b_vdw, atom.pos, |k| {
            if sat {
                return;
            }
            if !own_is_a && (k == own_idx || atoms_b[k].seq_id == atom.seq_id) {
                return;
            }
            let other = &atoms_b[k];
            let d2 = dist_sq(atom.pos, other.pos);
            if other.is_polar && (2.20 * 2.20..=3.50 * 3.50).contains(&d2) {
                if !(atom.charge_sign != 0 && atom.charge_sign == other.charge_sign) {
                    sat = true;
                }
            } else if d2 <= 4.0 * 4.0
                && atom.charge_sign != 0
                && other.charge_sign == -atom.charge_sign
            {
                sat = true;
            }
        });
        sat
    };

    let mut delta_buns_interface = 0usize;
    for &(i, s_iso, s_cpx) in &sasa_iso_a {
        let a = &atoms_a[i];
        if a.is_polar && s_iso >= 5.0 && s_cpx < 2.0 && !is_polar_satisfied(a, true, i) {
            delta_buns_interface += 1;
        }
    }
    for &(j, s_iso, s_cpx) in &sasa_iso_b {
        let b = &atoms_b[j];
        if b.is_polar && s_iso >= 5.0 && s_cpx < 2.0 && !is_polar_satisfied(b, false, j) {
            delta_buns_interface += 1;
        }
    }

    // 5. Lawrence & Colman (1993) Shape Complementarity (S_c) on the Connolly solvent-excluded
    //    molecular contact surface with smooth Grant-Pickup / Blinn molecular-skin gradient normals
    //    (cancels artificial single-atom covalent-shoulder curvature while preserving exact ridge/groove
    //    lock-and-key complementarity and exact SO(3) invariance).
    let smooth_ses_normal = |pt: [f64; 3],
                             fallback: [f64; 3],
                             atoms: &[PpiAtom],
                             grid: &SpatialVoxelGrid3D|
     -> [f64; 3] {
        let mut gx = 0.0f64;
        let mut gy = 0.0f64;
        let mut gz = 0.0f64;
        query_grid_neighbors(grid, pt, |k| {
            let dx = pt[0] - atoms[k].pos[0];
            let dy = pt[1] - atoms[k].pos[1];
            let dz = pt[2] - atoms[k].pos[2];
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2 > 1.0e-12 && d2 <= 4.2 * 4.2 {
                let d = d2.sqrt();
                let s = d - atoms[k].vdw_r;
                // Smooth molecular-skin radial kernel: w(s) = exp(-1.2 * s^2) for s near VdW surface
                let w = (-1.15 * s * s).exp() / d;
                gx += w * dx;
                gy += w * dy;
                gz += w * dz;
            }
        });
        let norm = (gx * gx + gy * gy + gz * gz).sqrt();
        if norm > 1.0e-12 {
            [gx / norm, gy / norm, gz / norm]
        } else {
            fallback
        }
    };

    let sc_sphere_dots = fibonacci_sphere_points(192);
    let mut dots_a_pos: Vec<[f64; 3]> = Vec::new();
    let mut dots_a_nrm: Vec<[f64; 3]> = Vec::new();
    for &i in &buried_a_idx {
        let a = &atoms_a[i];
        let r_ext = a.vdw_r + PROBE_R;
        same_nbrs.clear();
        query_grid_neighbors(&grid_a_sasa, a.pos, |k| {
            if k != i {
                let r_sum = r_ext + atoms_a[k].vdw_r + PROBE_R;
                if dist_sq(a.pos, atoms_a[k].pos) < r_sum * r_sum {
                    same_nbrs.push(k);
                }
            }
        });
        partner_nbrs.clear();
        query_grid_neighbors(&grid_b_sasa, a.pos, |j| {
            let r_sum = r_ext + atoms_b[j].vdw_r + PROBE_R;
            if dist_sq(a.pos, atoms_b[j].pos) < r_sum * r_sum {
                partner_nbrs.push(j);
            }
        });
        for u in &sc_sphere_dots {
            let probe_c = [
                a.pos[0] + r_ext * u[0],
                a.pos[1] + r_ext * u[1],
                a.pos[2] + r_ext * u[2],
            ];
            let mut occ_same = false;
            for &k in &same_nbrs {
                let rk = atoms_a[k].vdw_r + PROBE_R;
                if dist_sq(probe_c, atoms_a[k].pos) < rk * rk {
                    occ_same = true;
                    break;
                }
            }
            if occ_same {
                continue;
            }
            let mut occ_partner = false;
            for &j in &partner_nbrs {
                let rj = atoms_b[j].vdw_r + PROBE_R;
                if dist_sq(probe_c, atoms_b[j].pos) < rj * rj {
                    occ_partner = true;
                    break;
                }
            }
            if occ_partner {
                let pt = [
                    a.pos[0] + a.vdw_r * u[0],
                    a.pos[1] + a.vdw_r * u[1],
                    a.pos[2] + a.vdw_r * u[2],
                ];
                let nrm = smooth_ses_normal(pt, *u, atoms_a, &grid_a_vdw);
                dots_a_pos.push(pt);
                dots_a_nrm.push(nrm);
            }
        }
    }

    let mut dots_b_pos: Vec<[f64; 3]> = Vec::new();
    let mut dots_b_nrm: Vec<[f64; 3]> = Vec::new();
    for &j in &buried_b_idx {
        let b = &atoms_b[j];
        let r_ext = b.vdw_r + PROBE_R;
        same_nbrs.clear();
        query_grid_neighbors(&grid_b_sasa, b.pos, |k| {
            if k != j {
                let r_sum = r_ext + atoms_b[k].vdw_r + PROBE_R;
                if dist_sq(b.pos, atoms_b[k].pos) < r_sum * r_sum {
                    same_nbrs.push(k);
                }
            }
        });
        partner_nbrs.clear();
        query_grid_neighbors(&grid_a_sasa, b.pos, |i| {
            let r_sum = r_ext + atoms_a[i].vdw_r + PROBE_R;
            if dist_sq(b.pos, atoms_a[i].pos) < r_sum * r_sum {
                partner_nbrs.push(i);
            }
        });
        for u in &sc_sphere_dots {
            let probe_c = [
                b.pos[0] + r_ext * u[0],
                b.pos[1] + r_ext * u[1],
                b.pos[2] + r_ext * u[2],
            ];
            let mut occ_same = false;
            for &k in &same_nbrs {
                let rk = atoms_b[k].vdw_r + PROBE_R;
                if dist_sq(probe_c, atoms_b[k].pos) < rk * rk {
                    occ_same = true;
                    break;
                }
            }
            if occ_same {
                continue;
            }
            let mut occ_partner = false;
            for &i in &partner_nbrs {
                let ri = atoms_a[i].vdw_r + PROBE_R;
                if dist_sq(probe_c, atoms_a[i].pos) < ri * ri {
                    occ_partner = true;
                    break;
                }
            }
            if occ_partner {
                let pt = [
                    b.pos[0] + b.vdw_r * u[0],
                    b.pos[1] + b.vdw_r * u[1],
                    b.pos[2] + b.vdw_r * u[2],
                ];
                let nrm = smooth_ses_normal(pt, *u, atoms_b, &grid_b_vdw);
                dots_b_pos.push(pt);
                dots_b_nrm.push(nrm);
            }
        }
    }

    let mut s_ab_vals: Vec<f64> = Vec::new();
    let mut s_ba_vals: Vec<f64> = Vec::new();
    if !dots_a_pos.is_empty() && !dots_b_pos.is_empty() {
        let soa_da = build_soa_from_points(&dots_a_pos);
        let soa_db = build_soa_from_points(&dots_b_pos);
        if let (Some(g_da), Some(g_db)) = (
            SpatialVoxelGrid3D::build(&soa_da, SC_DOT_PERIPHERAL_MAX + 0.05),
            SpatialVoxelGrid3D::build(&soa_db, SC_DOT_PERIPHERAL_MAX + 0.05),
        ) {
            for (ia, pa) in dots_a_pos.iter().enumerate() {
                let mut best_d2 = f64::INFINITY;
                let mut best_jb = None;
                query_grid_neighbors(&g_db, *pa, |jb| {
                    let d2 = dist_sq(*pa, dots_b_pos[jb]);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best_jb = Some(jb);
                    }
                });
                if let Some(jb) = best_jb {
                    if best_d2 <= SC_DOT_PERIPHERAL_MAX_SQ {
                        let na = dots_a_nrm[ia];
                        let nb = dots_b_nrm[jb];
                        let dot_anti = -(na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2]);
                        s_ab_vals.push(dot_anti * (-SC_WEIGHT_W * best_d2).exp());
                    }
                }
            }
            for (jb, pb) in dots_b_pos.iter().enumerate() {
                let mut best_d2 = f64::INFINITY;
                let mut best_ia = None;
                query_grid_neighbors(&g_da, *pb, |ia| {
                    let d2 = dist_sq(*pb, dots_a_pos[ia]);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best_ia = Some(ia);
                    }
                });
                if let Some(ia) = best_ia {
                    if best_d2 <= SC_DOT_PERIPHERAL_MAX_SQ {
                        let na = dots_a_nrm[ia];
                        let nb = dots_b_nrm[jb];
                        let dot_anti = -(nb[0] * na[0] + nb[1] * na[1] + nb[2] * na[2]);
                        s_ba_vals.push(dot_anti * (-SC_WEIGHT_W * best_d2).exp());
                    }
                }
            }
        }
    }

    let sc_dots_evaluated = s_ab_vals.len() + s_ba_vals.len();
    let (sc_a_to_b, sc_b_to_a, shape_complementarity_sc) =
        if s_ab_vals.len() >= 10 && s_ba_vals.len() >= 10 {
            let mab = median_f64(&mut s_ab_vals);
            let mba = median_f64(&mut s_ba_vals);
            (mab, mba, (0.5 * (mab + mba)).clamp(-1.0, 1.0))
        } else {
            (0.0, 0.0, 0.0)
        };

    // 6. Jones & Thornton (1996) Interstitial Gap Volume & Gap Index (1.0 A local voxel box)
    let mut gap_volume_a3 = 0.0f64;
    if !buried_atoms_pos.is_empty() && bsa_interface_a2 >= 50.0 {
        let (mut min_x, mut min_y, mut min_z) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let (mut max_x, mut max_y, mut max_z) =
            (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &buried_atoms_pos {
            min_x = min_x.min(p[0]);
            min_y = min_y.min(p[1]);
            min_z = min_z.min(p[2]);
            max_x = max_x.max(p[0]);
            max_y = max_y.max(p[1]);
            max_z = max_z.max(p[2]);
        }
        let pad = 1.5;
        min_x -= pad;
        min_y -= pad;
        min_z -= pad;
        max_x += pad;
        max_y += pad;
        max_z += pad;
        let est_voxels =
            ((max_x - min_x).ceil() * (max_y - min_y).ceil() * (max_z - min_z).ceil()).max(1.0);
        let h = if est_voxels > 200_000.0 { 1.5 } else { 1.0 };
        let nx = (((max_x - min_x) / h).ceil() as usize).clamp(1, 140);
        let ny = (((max_y - min_y) / h).ceil() as usize).clamp(1, 140);
        let nz = (((max_z - min_z) / h).ceil() as usize).clamp(1, 140);
        let mut gap_voxels = 0usize;
        for ix in 0..nx {
            let vx = min_x + (ix as f64 + 0.5) * h;
            for iy in 0..ny {
                let vy = min_y + (iy as f64 + 0.5) * h;
                for iz in 0..nz {
                    let vz = min_z + (iz as f64 + 0.5) * h;
                    let vp = [vx, vy, vz];
                    let mut inside_vdw = false;
                    let mut near_a = false;
                    query_grid_neighbors(&grid_a_vdw, vp, |i| {
                        if inside_vdw {
                            return;
                        }
                        let ra = atoms_a[i].vdw_r;
                        let d2 = dist_sq(vp, atoms_a[i].pos);
                        if d2 < ra * ra {
                            inside_vdw = true;
                        } else if d2 <= (ra + 2.2) * (ra + 2.2) {
                            near_a = true;
                        }
                    });
                    if inside_vdw || !near_a {
                        continue;
                    }
                    let mut near_b = false;
                    query_grid_neighbors(&grid_b_vdw, vp, |j| {
                        if inside_vdw {
                            return;
                        }
                        let rb = atoms_b[j].vdw_r;
                        let d2 = dist_sq(vp, atoms_b[j].pos);
                        if d2 < rb * rb {
                            inside_vdw = true;
                        } else if d2 <= (rb + 2.2) * (rb + 2.2) {
                            near_b = true;
                        }
                    });
                    if !inside_vdw && near_b {
                        gap_voxels += 1;
                    }
                }
            }
        }
        gap_volume_a3 = (gap_voxels as f64) * h * h * h;
    }
    let gap_index_a = if bsa_interface_a2 > 1.0 {
        gap_volume_a3 / bsa_interface_a2
    } else {
        0.0
    };

    // 7. PDBePISA total free energy & composite plausibility classification
    let delta_i_g_solv_kcal = delta_i_g_solv_cal / 1000.0;
    let delta_i_g_total_kcal = delta_i_g_solv_kcal
        - 0.44 * (inter_hbonds as f64)
        - 0.15 * (inter_salt_bridges as f64);

    let plausibility_score = ppi_interface_plausibility_score(
        bsa_interface_a2,
        shape_complementarity_sc,
        delta_i_g_total_kcal,
        delta_buns_interface as u32,
        inter_chain_clashes as u32,
        like_charge_clashes as u32,
    );

    let buns_per_100 = (delta_buns_interface as f64) / (bsa_interface_a2 / 100.0).max(1.0);
    // Allow at most 1 catalytic shared-proton pair (e.g., HIV-1 protease Asp25-Asp25 dyad) on
    // large interfaces (>= 1000 A^2); reject >= 2 or any like-charge clash on smaller interfaces.
    let like_charge_ok =
        like_charge_clashes == 0 || (like_charge_clashes == 1 && bsa_interface_a2 >= 1000.0);
    let passed = bsa_interface_a2 >= 350.0
        && shape_complementarity_sc >= 0.48
        && delta_i_g_total_kcal < 0.0
        && inter_chain_clashes <= 5
        && like_charge_ok
        && buns_per_100 <= 0.85
        && plausibility_score >= 0.55;

    let classification = if passed {
        "PLAUSIBLE_INTERFACE"
    } else if bsa_interface_a2 >= 250.0 && inter_chain_clashes <= 5 && plausibility_score >= 0.35 {
        "BORDERLINE_TRANSIENT_OR_CRYSTAL"
    } else {
        "IMPLAUSIBLE_OR_ARTIFACT"
    };

    PpiInterfaceMetrics {
        chain_a: chain_a_name.to_string(),
        chain_b: chain_b_name.to_string(),
        interface_residues_a: iface_res_a.len(),
        interface_residues_b: iface_res_b.len(),
        bsa_a_a2: bsa_a,
        bsa_b_a2: bsa_b,
        bsa_interface_a2,
        hydrophobic_bsa_frac,
        shape_complementarity_sc,
        sc_a_to_b,
        sc_b_to_a,
        sc_dots_evaluated,
        delta_i_g_solv_kcal,
        delta_i_g_total_kcal,
        inter_hbonds,
        inter_salt_bridges,
        inter_disulfides,
        delta_buns_interface,
        like_charge_clashes,
        inter_chain_clashes,
        min_inter_dist_a,
        gap_volume_a3,
        gap_index_a,
        plausibility_score,
        classification,
        passed,
    }
}

/// Runs a reference-free biophysical protein-protein interface audit (Lawrence–Colman $S_c$,
/// Eisenberg–McLachlan / PDBePISA $\Delta^i G$ & $\mathrm{BSA}_{\text{int}}$, Fleming–Rose
/// $\Delta\mathrm{BUNS}_{\text{int}}$, Barlow–Thornton salt bridges & like-charge clashes,
/// and Jones–Thornton gap index) on any mmCIF or legacy PDB v3.3 structure.
///
/// If `chain_pair` is `Some(("A", "B"))`, audits that explicit pair; otherwise auto-discovers
/// all contacting protein chain pairs ($\ge 4$ inter-chain heavy-atom contacts $\le 5.0\,\text{\AA}$)
/// in $O(N)$ using `SpatialVoxelGrid3D`.
pub fn audit_ppi_biophysics(
    model_src: &str,
    chain_pair: Option<(&str, &str)>,
) -> PpiBiophysicsAuditReport {
    let by_chain = parse_protein_atoms_by_chain(model_src);
    let protein_chains_found = by_chain.len();
    let sphere_dots = fibonacci_sphere_points(92);

    let pairs_to_audit: Vec<(String, String)> = if let Some((ca, cb)) = chain_pair {
        if by_chain.contains_key(ca) && by_chain.contains_key(cb) && ca != cb {
            vec![(ca.to_string(), cb.to_string())]
        } else {
            Vec::new()
        }
    } else {
        // O(N) auto-discovery of contacting chain pairs
        let mut all_atoms: Vec<(&str, [f64; 3])> = Vec::new();
        for (cid, atoms) in &by_chain {
            for a in atoms {
                all_atoms.push((cid.as_str(), a.pos));
            }
        }
        let mut soa = SoaCoords3D::with_capacity(all_atoms.len());
        for (_, p) in &all_atoms {
            soa.xs.push(p[0]);
            soa.ys.push(p[1]);
            soa.zs.push(p[2]);
        }
        let mut contact_counts: BTreeMap<(String, String), usize> = BTreeMap::new();
        if let Some(grid) = SpatialVoxelGrid3D::build(&soa, 5.0) {
            for (i, (ci, pi)) in all_atoms.iter().enumerate() {
                query_grid_neighbors(&grid, *pi, |j| {
                    if j <= i {
                        return;
                    }
                    let (cj, pj) = all_atoms[j];
                    if *ci != cj && dist_sq(*pi, pj) <= 25.0 {
                        let key = if *ci < cj {
                            ((*ci).to_string(), cj.to_string())
                        } else {
                            (cj.to_string(), (*ci).to_string())
                        };
                        *contact_counts.entry(key).or_insert(0) += 1;
                    }
                });
            }
        }
        contact_counts
            .into_iter()
            .filter(|(_, cnt)| *cnt >= 4)
            .map(|(k, _)| k)
            .collect()
    };

    let mut interfaces: Vec<PpiInterfaceMetrics> = Vec::with_capacity(pairs_to_audit.len());
    for (ca, cb) in pairs_to_audit {
        if let (Some(aa), Some(ab)) = (by_chain.get(&ca), by_chain.get(&cb)) {
            interfaces.push(evaluate_chain_pair(&ca, aa, &cb, ab, &sphere_dots));
        }
    }

    crate::compact_sort_by(&mut interfaces, |x, y| {
        y.bsa_interface_a2
            .total_cmp(&x.bsa_interface_a2)
            .then_with(|| x.chain_a.cmp(&y.chain_a))
            .then_with(|| x.chain_b.cmp(&y.chain_b))
    });

    let plausible_interfaces = interfaces.iter().filter(|m| m.passed).count();
    let primary_interface = interfaces.first().cloned();
    let passed = primary_interface.as_ref().is_some_and(|m| m.passed);

    PpiBiophysicsAuditReport {
        protein_chains_found,
        interfaces_audited: interfaces.len(),
        plausible_interfaces,
        primary_interface,
        interfaces,
        passed,
    }
}

/// Battery #18 (Wave 73, `v0.12.0`): 5-mutant Mayo severe-testing battery for reference-free
/// protein-protein interface biophysics (`audit_ppi_biophysics`):
/// - Positive control: tightly packed lock-and-key amphipathic dimer (hydrophobic Leu/Val/Ile
///   core + complementary ridge/groove curvature + flanking Lys–Glu salt bridges & H-bonds).
/// - M86 (`MUTANT_LOW_SC_SEPARATED_FLAT`): shifted/separated non-complementary interface (`S_c` collapse).
/// - M87 (`MUTANT_UNCOMPENSATED_BURIED_POLAR_SOLVATION`): buried uncompensated polar/charged atoms
///   triggering positive `Delta^i G_solv` and excessive `Delta BUNS_int`.
/// - M88 (`MUTANT_INTERCHAIN_STERIC_PENETRATION`): chains crashing into each other (`inter_chain_clashes`).
/// - M89 (`MUTANT_LIKE_CHARGE_ELECTROSTATIC_REPULSION`): opposing uncompensated `LYS NZ`–`LYS NZ`
///   and `ASP OD1`–`ASP OD1` across interface (`like_charge_clashes > 0`).
/// - M90 (`MUTANT_TINY_CRYSTAL_PACKING_ARTIFACT`): trivial 2-residue crystal contact (`BSA < 350 A^2`).
pub fn run_ppi_biophysics_severe_testing_battery(
    allow_geometry_fault: bool,
    allow_energetics_fault: bool,
) -> StructuralSevereTestReceipt {
    // Build a synthetic corrugated lock-and-key 3D protein-protein interface:
    // Two 4x5 residue sheets of heavy-atom clusters facing across z = 0, with sinusoidal
    // z-corrugation z0(x,y) = 1.4*sin(0.55*x)*cos(0.55*y) so chain A's ridges nestle cleanly
    // into chain B's grooves at van der Waals contact spacing (~3.55 A).
    let build_dimer_cif = |z_sep: f64,
                           flatten_b: bool,
                           all_buried_polar_no_hb: bool,
                           inject_like_charge: bool,
                           tiny_crystal_contact: bool|
     -> String {
        let mut s = String::from(
            "data_W73_PPI\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );

        let nx_max: i32 = if tiny_crystal_contact { 1 } else { 5 };
        let ny_max: i32 = if tiny_crystal_contact { 2 } else { 6 };
        let mut seq_a = 1i32;
        let mut seq_b = 1i32;

        // Core corrugated contact patch + backing shell to ensure clean outward normals
        for ix in 0..nx_max {
            for iy in 0..ny_max {
                let x = (ix as f64) * 3.6;
                let y = (iy as f64) * 3.6;
                let z_corr = 1.35 * (0.55 * x).sin() * (0.55 * y).cos();
                let z_a = z_corr - 0.5 * z_sep;
                let z_b = if flatten_b {
                    0.5 * z_sep + 1.8
                } else {
                    z_corr + 0.5 * z_sep
                };

                let is_rim = ix == 0 && (iy == 1 || iy == 3) && !tiny_crystal_contact;

                if all_buried_polar_no_hb {
                    // Replace hydrophobic core with uncompensated positively charged Lys NZ buried
                    // inside hydrophobic carbon backing (all facing partner carbons / no H-bond partner!)
                    s.push_str(&format!(
                        "ATOM NZ . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 N {seq_a} A 1\n",
                        x, y, z_a
                    ));
                    s.push_str(&format!(
                        "ATOM CE . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x, y, z_a - 1.50
                    ));
                    s.push_str(&format!(
                        "ATOM CD . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x + 1.25, y, z_a - 2.35
                    ));
                    s.push_str(&format!(
                        "ATOM CG . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x - 1.25, y, z_a - 2.35
                    ));
                    // Partner B presents a dense hydrophobic carbon wall at 3.5 A (zero polar acceptors!)
                    s.push_str(&format!(
                        "ATOM CD1 . LEU B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x + 0.3, y + 0.2, z_b
                    ));
                    s.push_str(&format!(
                        "ATOM CD2 . LEU B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x - 1.1, y + 0.9, z_b + 0.3
                    ));
                    s.push_str(&format!(
                        "ATOM CG . LEU B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x, y, z_b + 1.50
                    ));
                    s.push_str(&format!(
                        "ATOM CB . LEU B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x + 1.2, y - 0.8, z_b + 2.30
                    ));
                } else if is_rim && inject_like_charge {
                    // Opposing LYS NZ -- LYS NZ at 3.2 A (uncompensated like-charge clash!)
                    s.push_str(&format!(
                        "ATOM NZ . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 N {seq_a} A 1\n",
                        x, y, z_a + 0.20
                    ));
                    s.push_str(&format!(
                        "ATOM CE . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x, y, z_a - 1.35
                    ));
                    s.push_str(&format!(
                        "ATOM NZ . LYS B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 N {seq_b} B 1\n",
                        x, y, z_b - 0.20
                    ));
                    s.push_str(&format!(
                        "ATOM CE . LYS B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x, y, z_b + 1.35
                    ));
                } else if is_rim {
                    // Complementary flanking salt bridge (LYS NZ -- GLU OE1 at ~3.05 A)
                    s.push_str(&format!(
                        "ATOM NZ . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 N {seq_a} A 1\n",
                        x, y, z_a + 0.25
                    ));
                    s.push_str(&format!(
                        "ATOM CE . LYS A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x, y, z_a - 1.30
                    ));
                    s.push_str(&format!(
                        "ATOM OE1 . GLU B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 O {seq_b} B 1\n",
                        x, y, z_b - 0.25
                    ));
                    s.push_str(&format!(
                        "ATOM CD . GLU B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x, y, z_b + 1.30
                    ));
                } else {
                    // Hydrophobic Leu/Val packing cluster with backing shell
                    s.push_str(&format!(
                        "ATOM CD1 . LEU A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x, y, z_a
                    ));
                    s.push_str(&format!(
                        "ATOM CD2 . LEU A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x + 1.30, y + 0.90, z_a - 0.40
                    ));
                    s.push_str(&format!(
                        "ATOM CG . LEU A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x, y, z_a - 1.50
                    ));
                    s.push_str(&format!(
                        "ATOM CB . LEU A {seq_a} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_a} A 1\n",
                        x - 1.25, y - 0.80, z_a - 2.35
                    ));
                    s.push_str(&format!(
                        "ATOM CD1 . VAL B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x + 0.15, y + 0.15, z_b
                    ));
                    s.push_str(&format!(
                        "ATOM CD2 . VAL B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x - 1.25, y - 0.85, z_b + 0.40
                    ));
                    s.push_str(&format!(
                        "ATOM CG . VAL B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x, y, z_b + 1.50
                    ));
                    s.push_str(&format!(
                        "ATOM CB . VAL B {seq_b} {:.3} {:.3} {:.3} 1.00 15.0 C {seq_b} B 1\n",
                        x + 1.25, y + 0.85, z_b + 2.35
                    ));
                }
                seq_a += 1;
                seq_b += 1;
            }
        }
        s
    };

    // Positive control: tight corrugated hydrophobic + flanking salt bridge interface
    let ctrl_cif = build_dimer_cif(3.55, false, false, false, false);
    let ctrl = audit_ppi_biophysics(&ctrl_cif, Some(("A", "B")));
    let ctrl_m = ctrl.primary_interface.as_ref();
    let positive_control_ok = ctrl.passed
        && ctrl_m.is_some_and(|m| {
            m.bsa_interface_a2 >= 500.0
                && m.shape_complementarity_sc >= 0.55
                && m.delta_i_g_total_kcal < -5.0
                && m.inter_salt_bridges >= 2
                && m.inter_chain_clashes == 0
                && m.like_charge_clashes == 0
                && m.plausibility_score >= 0.70
        });

    // M86: Non-complementary separated/flattened partner surface (S_c collapses)
    let m86_cif = build_dimer_cif(4.80, true, false, false, false);
    let m86 = audit_ppi_biophysics(&m86_cif, Some(("A", "B")));
    let k86 = !allow_geometry_fault
        && !m86.passed
        && m86
            .primary_interface
            .as_ref()
            .is_some_and(|m| m.shape_complementarity_sc < 0.45);

    // M87: Buried uncompensated positively charged polar atoms (positive Delta^i G_solv + Delta BUNS)
    let m87_cif = build_dimer_cif(3.55, false, true, false, false);
    let m87 = audit_ppi_biophysics(&m87_cif, Some(("A", "B")));
    let k87 = !allow_energetics_fault
        && !m87.passed
        && m87
            .primary_interface
            .as_ref()
            .is_some_and(|m| m.delta_i_g_solv_kcal > 0.0 && m.delta_buns_interface >= 4);

    // M88: Severe inter-chain steric penetration (z_sep = 1.6 A -> heavy-atom crashes)
    let m88_cif = build_dimer_cif(1.60, false, false, false, false);
    let m88 = audit_ppi_biophysics(&m88_cif, Some(("A", "B")));
    let k88 = !allow_geometry_fault
        && !m88.passed
        && m88
            .primary_interface
            .as_ref()
            .is_some_and(|m| m.inter_chain_clashes >= 10 && m.plausibility_score < 0.25);

    // M89: Uncompensated like-charge electrostatic repulsion (LYS NZ -- LYS NZ across interface)
    let m89_cif = build_dimer_cif(3.55, false, false, true, false);
    let m89 = audit_ppi_biophysics(&m89_cif, Some(("A", "B")));
    let k89 = !allow_energetics_fault
        && !m89.passed
        && m89
            .primary_interface
            .as_ref()
            .is_some_and(|m| m.like_charge_clashes >= 2);

    // M90: Trivial 2-residue crystal-packing artifact (BSA < 350 A^2)
    let m90_cif = build_dimer_cif(3.55, false, false, false, true);
    let m90 = audit_ppi_biophysics(&m90_cif, Some(("A", "B")));
    let k90 = !allow_geometry_fault
        && !m90.passed
        && m90
            .primary_interface
            .as_ref()
            .is_some_and(|m| m.bsa_interface_a2 < 350.0);

    let total_mutants = 5usize;
    let mutants_killed =
        usize::from(k86) + usize::from(k87) + usize::from(k88) + usize::from(k89) + usize::from(k90);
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
    fn test_wave73_ppi_biophysics_severe_testing_battery() {
        let ok = run_ppi_biophysics_severe_testing_battery(false, false);
        assert!(
            ok.positive_control_ok,
            "Wave 73 PPI positive control failed: {:?}",
            ok
        );
        assert_eq!(ok.mutants_killed, 5, "Expected 5/5 PPI mutants killed: {:?}", ok);
        assert!(ok.passed);

        // Verify fault injection fails closed
        let flt_geom = run_ppi_biophysics_severe_testing_battery(true, false);
        assert!(!flt_geom.passed);
        assert_eq!(flt_geom.mutants_killed, 2);

        let flt_ener = run_ppi_biophysics_severe_testing_battery(false, true);
        assert!(!flt_ener.passed);
        assert_eq!(flt_ener.mutants_killed, 3);

        // Verify analytical plausibility score invariants & fail-closed guards
        let good = ppi_interface_plausibility_score(950.0, 0.72, -12.0, 0, 0, 0);
        let bad = ppi_interface_plausibility_score(220.0, 0.30, 4.0, 5, 12, 2);
        assert!(good > 0.85 && good <= 1.0, "good={good}");
        assert!((0.0..0.05).contains(&bad), "bad={bad}");
        assert_eq!(ppi_interface_plausibility_score(-1.0, 0.7, -5.0, 0, 0, 0), -1.0);
        assert_eq!(ppi_interface_plausibility_score(800.0, 1.5, -5.0, 0, 0, 0), -1.0);
        assert_eq!(ppi_interface_plausibility_score(f64::NAN, 0.7, -5.0, 0, 0, 0), -1.0);
    }
}
