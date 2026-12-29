// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Protein Electrostatics, Isoelectric Point (pI), 3D Macrodipole & SAP Developability Auditor (`Wave 74`, `v0.13.0`)
//!
//! Pure-`std` (`wasm32-unknown-unknown` + native CLI) biophysical surface & developability auditor
//! for experimental crystal/cryo-EM structures and AI-generated proteins (AlphaFold 3, Boltz-2,
//! ESMFold, RFdiffusion, therapeutic antibodies):
//!
//! 1. **Henderson–Hasselbalch Titration Curve $Q(\mathrm{pH})$ & Bisection Isoelectric Point ($\mathrm{pI}$):**
//!    Disulfide-aware ionizable group titration (`CYS` in `SG--SG <= 2.5 A` disulfides excluded from
//!    free-thiol ionization) plus N-/C-terminal charges per polymer chain.
//! 2. **3D Screened Debye–Hückel Surface Potential $\Phi(\mathbf{x})$ ($k_B T / e$)**
//!    (Honig & Nicholls, *Science* 268(5214):1144–1149, 1995, DOI `10.1126/science.7761829`):
//!    evaluated on exact $O(N)$ `SpatialVoxelGrid3D` Shrake–Rupley Connolly solvent-accessible surface
//!    dots at physiological ionic strength ($I = 150\,\mathrm{mM}$, $\ell_B = 7.135\,\text{\AA}$,
//!    $\kappa^{-1} = 7.85\,\text{\AA}$, $a_{\mathrm{ion}} = 2.0\,\text{\AA}$), quantifying positive and
//!    negative electrostatic surface patches (`PPC`/`PNC`, Raybould et al., *PNAS* 116(10):4025–4030,
//!    2019, DOI `10.1073/pnas.1810576116`).
//! 3. **3D Center-of-Mass Macrodipole Moment ($\boldsymbol{\mu}$ in Debye)**
//!    (Felder, Prilusky, Silman & Sussman, *Nucleic Acids Res.* 35:W512–W521, 2007,
//!    DOI `10.1093/nar/gkm307`): $SO(3)$-invariant dipole magnitude catching neutral-net-charge
//!    hemispheric charge segregation and dipolar self-association risks.
//! 4. **Spatial Aggregation Propensity (`SAP`, $R = 5.0\,\text{\AA}$) & Hydrophobic Core Inversion Guard**
//!    (Chennamsetty et al., *PNAS* 106(29):11937–11942, 2009, DOI `10.1073/pnas.0904191106`;
//!    Black & Mould, *Anal. Biochem.* 193(1):72–82, 1991, DOI `10.1016/0003-2697(91)90045-U`):
//!    catches exposed hydrophobic aggregation hot spots and inside-out misfolded AI hallucinations.

use std::collections::{BTreeMap, HashSet};

use crate::structural::{
    bondi_vdw_radius_elem, ensure_mmcif, fibonacci_sphere_points, split_mmcif_tokens,
    tien2013_max_asa, SoaCoords3D, SpatialVoxelGrid3D, StructuralSevereTestReceipt,
};

#[derive(Clone, Debug)]
struct ElecAtom {
    res_idx: usize,
    atom_name: String,
    pos: [f64; 3],
    vdw_r: f64,
    mass: f64,
    is_backbone: bool,
    is_hydrophobic_atom: bool,
}

#[derive(Clone, Debug)]
struct ElecResidue {
    chain: String,
    seq_id: i32,
    comp: String,
    atom_indices: Vec<usize>,
    sc_sasa: f64,
    total_sasa: f64,
    sc_rsa: f64,
    in_disulfide: bool,
    sap_score: f64,
}

#[derive(Clone, Debug)]
struct TitratableSite {
    pos: [f64; 3],
    pka: f64,
    is_acidic: bool,
}

#[derive(Clone, Debug)]
pub struct ElectrostaticsAuditReport {
    pub chain_scope: String,
    pub residues_audited: usize,
    pub heavy_atoms_audited: usize,
    pub disulfides_detected: usize,
    pub ph: f64,
    pub ionic_strength_m: f64,
    pub net_charge_e: f64,
    pub isoelectric_point_pi: f64,
    pub dipole_magnitude_debye: f64,
    pub dipole_per_residue_debye: f64,
    pub dipole_unit_dir: [f64; 3],
    pub total_sasa_a2: f64,
    pub hydrophobic_surface_frac: f64,
    pub mean_phi_kte: f64,
    pub min_phi_kte: f64,
    pub max_phi_kte: f64,
    pub rms_phi_kte: f64,
    pub pos_patch_area_a2: f64,
    pub neg_patch_area_a2: f64,
    pub pos_patch_frac: f64,
    pub neg_patch_frac: f64,
    pub max_residue_sap: f64,
    pub max_sap_residue_label: String,
    pub sap_positive_sum: f64,
    pub sap_positive_per_res: f64,
    pub sap_hotspot_residues: usize,
    pub hydro_core_inversion: f64,
    pub developability_score: f64,
    pub classification: &'static str,
    pub passed: bool,
}

fn is_elec_protein_comp(comp: &str) -> bool {
    matches!(
        comp,
        "ALA" | "ARG" | "ASN" | "ASP" | "CYS"
            | "GLN" | "GLU" | "GLY" | "HIS" | "ILE"
            | "LEU" | "LYS" | "MET" | "PHE" | "PRO"
            | "SER" | "THR" | "TRP" | "TYR" | "VAL"
            | "MSE" | "SEP" | "TPO" | "PTR" | "CSO"
    )
}

/// Black & Mould (1991) normalized hydrophobicity scale centered at Gly = 0.0 (Chennamsetty et al. 2009 Eq. 1).
#[inline]
pub fn black_mould_hydrophobicity_centered(comp: &str) -> f64 {
    let raw = match comp {
        "PHE" => 1.000,
        "LEU" | "ILE" => 0.943,
        "TYR" | "PTR" => 0.880,
        "TRP" => 0.878,
        "VAL" => 0.825,
        "MET" | "MSE" => 0.738,
        "PRO" => 0.711,
        "CYS" | "CSO" => 0.680,
        "ALA" => 0.616,
        "GLY" => 0.501,
        "THR" | "TPO" => 0.450,
        "SER" | "SEP" => 0.359,
        "LYS" => 0.283,
        "GLN" => 0.251,
        "ASN" => 0.236,
        "HIS" => 0.165,
        "GLU" => 0.043,
        "ASP" => 0.028,
        "ARG" => 0.000,
        _ => 0.501,
    };
    raw - 0.501
}

#[inline]
fn is_hydrophobic_residue(comp: &str) -> bool {
    matches!(comp, "ILE" | "LEU" | "VAL" | "PHE" | "TRP" | "MET" | "MSE")
}

#[inline]
fn is_charged_residue(comp: &str) -> bool {
    matches!(comp, "ARG" | "LYS" | "ASP" | "GLU")
}

#[inline]
fn elem_atomic_mass(elem: &str) -> f64 {
    match elem {
        "C" => 12.011,
        "N" => 14.007,
        "O" => 15.999,
        "S" => 32.06,
        "P" => 30.974,
        "SE" => 78.971,
        _ => 12.011,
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

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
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

/// Henderson–Hasselbalch charge of a single ionizable site at given `pH`.
#[inline]
fn site_charge_at_ph(site: &TitratableSite, ph: f64) -> f64 {
    if site.is_acidic {
        -1.0 / (1.0 + 10.0f64.powf(site.pka - ph))
    } else {
        1.0 / (1.0 + 10.0f64.powf(ph - site.pka))
    }
}

fn net_charge_at_ph(sites: &[TitratableSite], ph: f64) -> f64 {
    sites.iter().map(|s| site_charge_at_ph(s, ph)).sum()
}

/// Exact bisection isoelectric point `pI` in `[0.0, 14.0]` for any set of Henderson–Hasselbalch sites.
fn compute_isoelectric_point(sites: &[TitratableSite]) -> f64 {
    if sites.is_empty() {
        return 7.0;
    }
    let mut lo = 0.0f64;
    let mut hi = 14.0f64;
    if net_charge_at_ph(sites, lo) <= 0.0 {
        return lo;
    }
    if net_charge_at_ph(sites, hi) >= 0.0 {
        return hi;
    }
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if net_charge_at_ph(sites, mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Pure analytical protein surface biophysics & developability score in `[0.0, 1.0]` combining
/// Chennamsetty (2009) Spatial Aggregation Propensity (`sap_positive_per_res`, `max_residue_sap`),
/// hydrophobic core inversion (`hydro_core_inversion = mean_RSA_hydro - mean_RSA_charged`),
/// Raybould (2019) TAP extreme electrostatic surface patch fraction (`extreme_charge_patch_frac`),
/// and normalized dipole/charge asymmetry (`dipole_per_residue_debye`, `net_charge_per_res`).
///
/// Returns `-1.0` fail-closed on non-finite or out-of-range inputs.
pub fn protein_developability_score(
    sap_positive_per_res: f64,
    max_residue_sap: f64,
    hydro_core_inversion: f64,
    extreme_charge_patch_frac: f64,
    dipole_per_residue_debye: f64,
    net_charge_per_res: f64,
) -> f64 {
    if !sap_positive_per_res.is_finite()
        || !max_residue_sap.is_finite()
        || !hydro_core_inversion.is_finite()
        || !extreme_charge_patch_frac.is_finite()
        || !dipole_per_residue_debye.is_finite()
        || !net_charge_per_res.is_finite()
        || sap_positive_per_res < 0.0
        || !(0.0..=1.0).contains(&extreme_charge_patch_frac)
        || dipole_per_residue_debye < 0.0
    {
        return -1.0;
    }
    let s_sap_mean = (-2.2 * (sap_positive_per_res - 0.22).max(0.0)).exp();
    let s_sap_peak = 1.0 / (1.0 + ((max_residue_sap - 1.55) / 0.35).exp());
    let s_inv = 1.0 / (1.0 + ((hydro_core_inversion + 0.02) / 0.07).exp());
    let s_patch = 1.0 / (1.0 + ((extreme_charge_patch_frac - 0.50) / 0.11).exp());
    let s_dip = (-0.25 * (dipole_per_residue_debye - 6.0).max(0.0)).exp();
    let s_net = (-2.5 * (net_charge_per_res.abs() - 0.18).max(0.0)).exp();
    let raw = 0.28 * s_sap_mean
        + 0.24 * s_sap_peak
        + 0.20 * s_inv
        + 0.14 * s_patch
        + 0.08 * s_dip
        + 0.06 * s_net;
    raw.clamp(0.0, 1.0)
}

/// Runs a complete, pure-`std` protein surface electrostatics, isoelectric point (`pI`),
/// 3D center-of-mass macrodipole moment (Debye), screened Debye–Hückel electrostatic surface
/// potential (`k_B T / e`), Chennamsetty (2009) Spatial Aggregation Propensity (`SAP`), and
/// hydrophobic core-inversion developability audit on any mmCIF or legacy PDB v3.3 structure.
pub fn audit_protein_electrostatics(
    model_src: &str,
    chain_opt: Option<&str>,
    ph: f64,
    ionic_strength_m: f64,
) -> Option<ElectrostaticsAuditReport> {
    if !ph.is_finite()
        || !(0.0..=14.0).contains(&ph)
        || !ionic_strength_m.is_finite()
        || ionic_strength_m < 0.0
    {
        return None;
    }

    let norm = ensure_mmcif(model_src);
    let mmcif_text = norm.as_ref();

    let mut residues: Vec<ElecResidue> = Vec::new();
    let mut res_map: BTreeMap<(String, i32), usize> = BTreeMap::new();
    let mut atoms: Vec<ElecAtom> = Vec::new();
    let mut seen_atoms: HashSet<(String, i32, String)> = HashSet::new();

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
            if !is_elec_protein_comp(&comp) {
                continue;
            }
            if let Some(ig) = idx_group {
                let g = toks[ig];
                if g != "ATOM" && !(g == "HETATM" && is_elec_protein_comp(&comp)) {
                    continue;
                }
            }
            let atom_name = match idx_atom {
                Some(ia) => toks[ia].trim_matches('"').to_ascii_uppercase(),
                None => continue,
            };
            let elem = infer_elem(&atom_name, idx_elem.map(|ie| toks[ie]));
            if elem == "H" || elem == "D" {
                continue;
            }
            let chain = idx_auth_asym
                .and_then(|i| {
                    let s = toks[i].trim_matches('"');
                    if s == "." || s == "?" || s.is_empty() {
                        None
                    } else {
                        Some(s)
                    }
                })
                .or_else(|| idx_label_asym.map(|i| toks[i].trim_matches('"')))
                .unwrap_or("A")
                .to_string();
            if let Some(want) = chain_opt {
                if chain != want {
                    continue;
                }
            }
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
            if !seen_atoms.insert((chain.clone(), seq_id, atom_name.clone())) {
                continue;
            }

            let key = (chain.clone(), seq_id);
            let res_idx = match res_map.get(&key) {
                Some(&idx) => idx,
                None => {
                    let idx = residues.len();
                    res_map.insert(key, idx);
                    residues.push(ElecResidue {
                        chain,
                        seq_id,
                        comp: comp.clone(),
                        atom_indices: Vec::new(),
                        sc_sasa: 0.0,
                        total_sasa: 0.0,
                        sc_rsa: 0.0,
                        in_disulfide: false,
                        sap_score: 0.0,
                    });
                    idx
                }
            };

            let vdw_r = bondi_vdw_radius_elem(&elem);
            let mass = elem_atomic_mass(&elem);
            let is_backbone = matches!(atom_name.as_str(), "N" | "CA" | "C" | "O" | "OXT");
            let is_hydrophobic_atom = elem == "C" || elem == "S" || elem == "SE";
            let atom_idx = atoms.len();
            atoms.push(ElecAtom {
                res_idx,
                atom_name,
                pos: [x, y, z],
                vdw_r,
                mass,
                is_backbone,
                is_hydrophobic_atom,
            });
            residues[res_idx].atom_indices.push(atom_idx);
        }
    }

    if residues.len() < 10 || atoms.len() < 20 {
        return None;
    }

    let chain_scope = match chain_opt {
        Some(c) => format!("chain:{}", c),
        None => "all".to_string(),
    };

    // 1. Build SpatialVoxelGrid3D for SASA (6.8 A) and detect CYS SG-SG disulfides (<= 2.5 A)
    let mut soa = SoaCoords3D::with_capacity(atoms.len());
    let mut total_mass = 0.0f64;
    let mut com = [0.0f64; 3];
    for a in &atoms {
        soa.xs.push(a.pos[0]);
        soa.ys.push(a.pos[1]);
        soa.zs.push(a.pos[2]);
        total_mass += a.mass;
        com[0] += a.mass * a.pos[0];
        com[1] += a.mass * a.pos[1];
        com[2] += a.mass * a.pos[2];
    }
    com[0] /= total_mass.max(1.0);
    com[1] /= total_mass.max(1.0);
    com[2] /= total_mass.max(1.0);

    let grid_sasa = SpatialVoxelGrid3D::build(&soa, 6.80)?;

    let mut sg_indices: Vec<usize> = Vec::new();
    for (idx, a) in atoms.iter().enumerate() {
        if a.atom_name == "SG" && residues[a.res_idx].comp == "CYS" {
            sg_indices.push(idx);
        }
    }
    let mut disulfides_detected = 0usize;
    for ii in 0..sg_indices.len() {
        for jj in (ii + 1)..sg_indices.len() {
            let ai = &atoms[sg_indices[ii]];
            let aj = &atoms[sg_indices[jj]];
            if ai.res_idx != aj.res_idx {
                let d2 = dist_sq(ai.pos, aj.pos);
                if (1.70 * 1.70..=2.55 * 2.55).contains(&d2) {
                    residues[ai.res_idx].in_disulfide = true;
                    residues[aj.res_idx].in_disulfide = true;
                    disulfides_detected += 1;
                }
            }
        }
    }

    // 2. Collect all Henderson-Hasselbalch ionizable sites (sidechains + per-chain N/C termini)
    let mut sites: Vec<TitratableSite> = Vec::new();
    let mut chain_res_bounds: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (r_idx, r) in residues.iter().enumerate() {
        chain_res_bounds
            .entry(r.chain.clone())
            .and_modify(|e| {
                if r.seq_id < residues[e.0].seq_id {
                    e.0 = r_idx;
                }
                if r.seq_id > residues[e.1].seq_id {
                    e.1 = r_idx;
                }
            })
            .or_insert((r_idx, r_idx));

        let centroid_of = |wanted: &[&str]| -> Option<[f64; 3]> {
            let mut sum = [0.0f64; 3];
            let mut cnt = 0usize;
            for &ai in &r.atom_indices {
                if wanted.contains(&atoms[ai].atom_name.as_str()) {
                    sum[0] += atoms[ai].pos[0];
                    sum[1] += atoms[ai].pos[1];
                    sum[2] += atoms[ai].pos[2];
                    cnt += 1;
                }
            }
            if cnt > 0 {
                Some([sum[0] / cnt as f64, sum[1] / cnt as f64, sum[2] / cnt as f64])
            } else {
                r.atom_indices.first().map(|&ai| atoms[ai].pos)
            }
        };

        match r.comp.as_str() {
            "ASP" => {
                if let Some(p) = centroid_of(&["OD1", "OD2", "CG"]) {
                    sites.push(TitratableSite { pos: p, pka: 3.9, is_acidic: true });
                }
            }
            "GLU" => {
                if let Some(p) = centroid_of(&["OE1", "OE2", "CD"]) {
                    sites.push(TitratableSite { pos: p, pka: 4.1, is_acidic: true });
                }
            }
            "CYS" if !r.in_disulfide => {
                if let Some(p) = centroid_of(&["SG", "CB"]) {
                    sites.push(TitratableSite { pos: p, pka: 8.3, is_acidic: true });
                }
            }
            "TYR" => {
                if let Some(p) = centroid_of(&["OH", "CZ"]) {
                    sites.push(TitratableSite { pos: p, pka: 10.1, is_acidic: true });
                }
            }
            "HIS" => {
                if let Some(p) = centroid_of(&["ND1", "NE2", "CG"]) {
                    sites.push(TitratableSite { pos: p, pka: 6.0, is_acidic: false });
                }
            }
            "LYS" => {
                if let Some(p) = centroid_of(&["NZ", "CE"]) {
                    sites.push(TitratableSite { pos: p, pka: 10.5, is_acidic: false });
                }
            }
            "ARG" => {
                if let Some(p) = centroid_of(&["NH1", "NH2", "NE", "CZ"]) {
                    sites.push(TitratableSite { pos: p, pka: 12.5, is_acidic: false });
                }
            }
            _ => {}
        }
    }
    for (r_first, r_last) in chain_res_bounds.values() {
        let first_pos = residues[*r_first]
            .atom_indices
            .iter()
            .find(|&&ai| atoms[ai].atom_name == "N")
            .or_else(|| residues[*r_first].atom_indices.first())
            .map(|&ai| atoms[ai].pos);
        if let Some(p) = first_pos {
            sites.push(TitratableSite { pos: p, pka: 8.0, is_acidic: false });
        }
        let last_pos = residues[*r_last]
            .atom_indices
            .iter()
            .find(|&&ai| atoms[ai].atom_name == "OXT" || atoms[ai].atom_name == "C")
            .or_else(|| residues[*r_last].atom_indices.last())
            .map(|&ai| atoms[ai].pos);
        if let Some(p) = last_pos {
            sites.push(TitratableSite { pos: p, pka: 3.2, is_acidic: true });
        }
    }

    let net_charge_e = net_charge_at_ph(&sites, ph);
    let isoelectric_point_pi = compute_isoelectric_point(&sites);

    // 3. Felder et al. (2007) 3D center-of-mass macrodipole moment (Debye: 1 e*A = 4.8032047 D)
    const E_ANGSTROM_TO_DEBYE: f64 = 4.8032047;
    let mut dip = [0.0f64; 3];
    let mut charged_sites_ph: Vec<([f64; 3], f64)> = Vec::with_capacity(sites.len());
    for s in &sites {
        let q = site_charge_at_ph(s, ph);
        if q.abs() > 1.0e-4 {
            dip[0] += q * (s.pos[0] - com[0]);
            dip[1] += q * (s.pos[1] - com[1]);
            dip[2] += q * (s.pos[2] - com[2]);
            charged_sites_ph.push((s.pos, q));
        }
    }
    dip[0] *= E_ANGSTROM_TO_DEBYE;
    dip[1] *= E_ANGSTROM_TO_DEBYE;
    dip[2] *= E_ANGSTROM_TO_DEBYE;
    let dipole_magnitude_debye = (dip[0] * dip[0] + dip[1] * dip[1] + dip[2] * dip[2]).sqrt();
    let dipole_per_residue_debye = dipole_magnitude_debye / (residues.len() as f64);
    let dipole_unit_dir = if dipole_magnitude_debye > 1.0e-9 {
        [
            dip[0] / dipole_magnitude_debye,
            dip[1] / dipole_magnitude_debye,
            dip[2] / dipole_magnitude_debye,
        ]
    } else {
        [0.0, 0.0, 0.0]
    };

    // 4. Exact O(N) Shrake-Rupley SASA + Screened Debye-Huckel electrostatic surface potential Phi
    //    Bjerrum length l_B = 7.135 A (water eps=78.5, T=298.15 K), kappa = 0.329 * sqrt(I) A^-1
    const PROBE_R: f64 = 1.40;
    const BJERRUM_L: f64 = 7.135;
    const ION_RADIUS_A: f64 = 2.00;
    let kappa = 0.329 * ionic_strength_m.max(0.0).sqrt();
    let denom_ka = 1.0 + kappa * ION_RADIUS_A;

    let sphere_dots = fibonacci_sphere_points(92);
    let n_dots_f = sphere_dots.len() as f64;
    let mut nbrs: Vec<usize> = Vec::with_capacity(64);

    let mut total_sasa_a2 = 0.0f64;
    let mut hydro_sasa_a2 = 0.0f64;
    let mut phi_area_sum = 0.0f64;
    let mut phi_sq_area_sum = 0.0f64;
    let mut min_phi_kte = f64::INFINITY;
    let mut max_phi_kte = f64::NEG_INFINITY;
    let mut pos_patch_area_a2 = 0.0f64;
    let mut neg_patch_area_a2 = 0.0f64;

    // Pre-build SoA & grid for charged sites when large; for typical proteins (< 1500 sites),
    // linear loop with 32 A cutoff (~4 * kappa^-1) is L1-cache resident and branch-friendly.
    let dh_cut_sq = if kappa > 0.01 {
        let cut = (4.5 / kappa).clamp(24.0, 48.0);
        cut * cut
    } else {
        1.0e12
    };

    for (i, a) in atoms.iter().enumerate() {
        let r_ext = a.vdw_r + PROBE_R;
        nbrs.clear();
        query_grid(&grid_sasa, a.pos, |k| {
            if k != i {
                let r_sum = r_ext + atoms[k].vdw_r + PROBE_R;
                if dist_sq(a.pos, atoms[k].pos) < r_sum * r_sum {
                    nbrs.push(k);
                }
            }
        });
        let area_per_dot = 4.0 * core::f64::consts::PI * r_ext * r_ext / n_dots_f;
        let mut free_dots = 0usize;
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
            if occluded {
                continue;
            }
            free_dots += 1;
            let mut phi = 0.0f64;
            for &(sp, q) in &charged_sites_ph {
                let d2 = dist_sq(pt, sp);
                if d2 <= dh_cut_sq {
                    let r = d2.sqrt().max(ION_RADIUS_A);
                    phi += q * (-kappa * (r - ION_RADIUS_A)).exp() / (r * denom_ka);
                }
            }
            phi *= BJERRUM_L;
            phi_area_sum += phi * area_per_dot;
            phi_sq_area_sum += phi * phi * area_per_dot;
            if phi < min_phi_kte {
                min_phi_kte = phi;
            }
            if phi > max_phi_kte {
                max_phi_kte = phi;
            }
            if phi >= 2.0 {
                pos_patch_area_a2 += area_per_dot;
            } else if phi <= -2.0 {
                neg_patch_area_a2 += area_per_dot;
            }
        }
        let atom_sasa = (free_dots as f64) * area_per_dot;
        total_sasa_a2 += atom_sasa;
        if a.is_hydrophobic_atom {
            hydro_sasa_a2 += atom_sasa;
        }
        residues[a.res_idx].total_sasa += atom_sasa;
        if !a.is_backbone {
            residues[a.res_idx].sc_sasa += atom_sasa;
        }
    }

    if total_sasa_a2 < 1.0 {
        return None;
    }
    let hydrophobic_surface_frac = (hydro_sasa_a2 / total_sasa_a2).clamp(0.0, 1.0);
    let mean_phi_kte = phi_area_sum / total_sasa_a2;
    let rms_phi_kte = (phi_sq_area_sum / total_sasa_a2).sqrt();
    let pos_patch_frac = (pos_patch_area_a2 / total_sasa_a2).clamp(0.0, 1.0);
    let neg_patch_frac = (neg_patch_area_a2 / total_sasa_a2).clamp(0.0, 1.0);
    if !min_phi_kte.is_finite() {
        min_phi_kte = 0.0;
    }
    if !max_phi_kte.is_finite() {
        max_phi_kte = 0.0;
    }

    // 5. Per-residue sidechain RSA & Chennamsetty et al. (2009) Spatial Aggregation Propensity (SAP, R=5 A)
    let mut hydro_rsa_sum = 0.0f64;
    let mut hydro_rsa_cnt = 0usize;
    let mut chg_rsa_sum = 0.0f64;
    let mut chg_rsa_cnt = 0usize;

    for r in &mut residues {
        let max_sc = (tien2013_max_asa(&r.comp) - 42.0).max(30.0);
        // If a synthetic/CA-only residue has no sidechain atoms, fall back to total SASA / Tien MaxASA
        let has_sc_atoms = r.atom_indices.iter().any(|&ai| !atoms[ai].is_backbone);
        r.sc_rsa = if has_sc_atoms {
            (r.sc_sasa / max_sc).clamp(0.0, 1.0)
        } else {
            (r.total_sasa / tien2013_max_asa(&r.comp).max(60.0)).clamp(0.0, 1.0)
        };
        if is_hydrophobic_residue(&r.comp) {
            hydro_rsa_sum += r.sc_rsa;
            hydro_rsa_cnt += 1;
        } else if is_charged_residue(&r.comp) {
            chg_rsa_sum += r.sc_rsa;
            chg_rsa_cnt += 1;
        }
    }

    let hydro_core_inversion = if hydro_rsa_cnt > 0 && chg_rsa_cnt > 0 {
        (hydro_rsa_sum / hydro_rsa_cnt as f64) - (chg_rsa_sum / chg_rsa_cnt as f64)
    } else {
        0.0
    };

    // O(N) SAP(R = 5.0 A) using grid_sasa (cell_size = 6.8 A > 5.0 A!)
    let mut max_residue_sap = f64::NEG_INFINITY;
    let mut max_sap_residue_label = String::new();
    let mut sap_positive_sum = 0.0f64;
    let mut sap_hotspot_residues = 0usize;
    let mut nbr_res: HashSet<usize> = HashSet::new();

    for r_idx in 0..residues.len() {
        nbr_res.clear();
        nbr_res.insert(r_idx);
        let has_sc = residues[r_idx]
            .atom_indices
            .iter()
            .any(|&ai| !atoms[ai].is_backbone);
        for &ai in &residues[r_idx].atom_indices {
            if has_sc && atoms[ai].is_backbone {
                continue;
            }
            let pa = atoms[ai].pos;
            query_grid(&grid_sasa, pa, |aj| {
                if dist_sq(pa, atoms[aj].pos) <= 25.0 {
                    nbr_res.insert(atoms[aj].res_idx);
                }
            });
        }
        let mut sap = 0.0f64;
        for &nr in &nbr_res {
            sap += residues[nr].sc_rsa * black_mould_hydrophobicity_centered(&residues[nr].comp);
        }
        residues[r_idx].sap_score = sap;
        if sap > 0.0 {
            sap_positive_sum += sap;
        }
        if sap >= 0.85 {
            sap_hotspot_residues += 1;
        }
        if sap > max_residue_sap {
            max_residue_sap = sap;
            max_sap_residue_label = format!(
                "{}:{}:{}",
                residues[r_idx].chain, residues[r_idx].comp, residues[r_idx].seq_id
            );
        }
    }
    if !max_residue_sap.is_finite() {
        max_residue_sap = 0.0;
    }

    let sap_positive_per_res = sap_positive_sum / (residues.len() as f64);
    let extreme_charge_patch_frac = pos_patch_frac.max(neg_patch_frac);
    let net_charge_per_res = net_charge_e / (residues.len() as f64);

    let developability_score = protein_developability_score(
        sap_positive_per_res,
        max_residue_sap,
        hydro_core_inversion,
        extreme_charge_patch_frac,
        dipole_per_residue_debye,
        net_charge_per_res,
    );

    // Dipolar self-association guard: neutral or near-neutral protein with massive opposite-pole
    // electrostatic patches AND high macrodipole per residue (> 8.5 D/res)
    let bipolar_segregation_fault =
        pos_patch_frac >= 0.25 && neg_patch_frac >= 0.25 && dipole_per_residue_debye >= 8.5;

    let passed = hydro_core_inversion <= 0.05
        && max_residue_sap <= 1.50
        && extreme_charge_patch_frac <= 0.65
        && !bipolar_segregation_fault
        && developability_score >= 0.55;

    let classification = if passed {
        "WELL_SOLVATED_DEVELOPABLE"
    } else if hydro_core_inversion > 0.05 {
        "HYDROPHOBIC_CORE_INVERSION_FAULT"
    } else if bipolar_segregation_fault {
        "EXTREME_DIPOLE_SEGREGATION_RISK"
    } else if max_residue_sap > 1.50 {
        "SAP_AGGREGATION_HOTSPOT_RISK"
    } else {
        "EXTREME_ELECTROSTATIC_PATCH_RISK"
    };

    Some(ElectrostaticsAuditReport {
        chain_scope,
        residues_audited: residues.len(),
        heavy_atoms_audited: atoms.len(),
        disulfides_detected,
        ph,
        ionic_strength_m,
        net_charge_e,
        isoelectric_point_pi,
        dipole_magnitude_debye,
        dipole_per_residue_debye,
        dipole_unit_dir,
        total_sasa_a2,
        hydrophobic_surface_frac,
        mean_phi_kte,
        min_phi_kte,
        max_phi_kte,
        rms_phi_kte,
        pos_patch_area_a2,
        neg_patch_area_a2,
        pos_patch_frac,
        neg_patch_frac,
        max_residue_sap,
        max_sap_residue_label,
        sap_positive_sum,
        sap_positive_per_res,
        sap_hotspot_residues,
        hydro_core_inversion,
        developability_score,
        classification,
        passed,
    })
}

/// Battery #19 (Wave 74, `v0.13.0`): 5-mutant Mayo severe-testing battery for protein surface
/// electrostatics, pI, 3D macrodipole, and Chennamsetty SAP developability:
/// - Positive control: 48-residue soluble globular mini-protein (buried hydrophobic core + balanced
///   amphipathic surface shell with interspersed Arg/Lys/Asp/Glu/Ser/Thr/Gln).
/// - M91 (`MUTANT_INSIDE_OUT_HYDROPHOBIC_INVERSION`): buried charged core + exposed Phe/Leu/Ile/Trp shell.
/// - M92 (`MUTANT_HYPER_CHARGED_POLY_CATION_PATCH`): dense cationic Arg/Lys surface (`pI > 11`, high `+Phi`).
/// - M93 (`MUTANT_EXTREME_ACIDIC_POLY_ANION_PATCH`): dense anionic Asp/Glu surface (`pI < 4.5`, deep `-Phi`).
/// - M94 (`MUTANT_EXPOSED_AGGREGATION_HOTSPOT_PATCH`): localized 10-residue exposed Phe/Trp/Ile aggregation patch.
/// - M95 (`MUTANT_EXTREME_DIPOLE_CHARGE_SEGREGATION`): neutral net-charge (`Q ~ 0`) North-pole Arg/Lys vs.
///   South-pole Asp/Glu bipolar segregation (`dipole > 400 D`, dual extreme patches).
pub fn run_electrostatics_severe_testing_battery(
    allow_sap_inversion_fault: bool,
    allow_charge_dipole_fault: bool,
) -> StructuralSevereTestReceipt {
    // 16 buried core residues at r = 4.0 A + 32 surface shell residues at r = 8.4 A
    let build_globule = |mode: u8| -> String {
        let mut s = String::from(
            "data_W74_ELEC\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let core_dirs = fibonacci_sphere_points(16);
        let shell_dirs = fibonacci_sphere_points(32);
        let mut seq = 1i32;

        let push_res = |s: &mut String, seq: i32, comp: &str, u: [f64; 3], rad: f64| {
            let ca = [u[0] * rad, u[1] * rad, u[2] * rad];
            let cb = [u[0] * (rad + 1.52), u[1] * (rad + 1.52), u[2] * (rad + 1.52)];
            let cg = [u[0] * (rad + 2.85), u[1] * (rad + 2.85), u[2] * (rad + 2.85)];
            // Tangent offset for realistic multi-atom sidechain width
            let t = if u[2].abs() < 0.9 {
                let l = (u[0] * u[0] + u[1] * u[1]).sqrt().max(1e-6);
                [-u[1] / l, u[0] / l, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            s.push_str(&format!(
                "ATOM N . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n",
                ca[0] - 1.2 * t[0], ca[1] - 1.2 * t[1], ca[2] - 1.2 * t[2]
            ));
            s.push_str(&format!(
                "ATOM CA . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n",
                ca[0], ca[1], ca[2]
            ));
            s.push_str(&format!(
                "ATOM C . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n",
                ca[0] + 1.2 * t[0], ca[1] + 1.2 * t[1], ca[2] + 1.2 * t[2]
            ));
            s.push_str(&format!(
                "ATOM O . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n",
                ca[0] + 1.2 * t[0] - 0.9 * u[0], ca[1] + 1.2 * t[1] - 0.9 * u[1], ca[2] + 1.2 * t[2] - 0.9 * u[2]
            ));
            s.push_str(&format!(
                "ATOM CB . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n",
                cb[0], cb[1], cb[2]
            ));
            match comp {
                "LYS" => {
                    s.push_str(&format!("ATOM CE . LYS A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM NZ . LYS A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", cg[0] + 1.2 * u[0], cg[1] + 1.2 * u[1], cg[2] + 1.2 * u[2]));
                }
                "ARG" => {
                    s.push_str(&format!("ATOM CZ . ARG A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM NH1 . ARG A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", cg[0] + 1.1 * u[0] + 0.7 * t[0], cg[1] + 1.1 * u[1] + 0.7 * t[1], cg[2] + 1.1 * u[2] + 0.7 * t[2]));
                    s.push_str(&format!("ATOM NH2 . ARG A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", cg[0] + 1.1 * u[0] - 0.7 * t[0], cg[1] + 1.1 * u[1] - 0.7 * t[1], cg[2] + 1.1 * u[2] - 0.7 * t[2]));
                }
                "ASP" => {
                    s.push_str(&format!("ATOM CG . ASP A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM OD1 . ASP A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0] + 0.9 * u[0] + 0.7 * t[0], cg[1] + 0.9 * u[1] + 0.7 * t[1], cg[2] + 0.9 * u[2] + 0.7 * t[2]));
                    s.push_str(&format!("ATOM OD2 . ASP A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0] + 0.9 * u[0] - 0.7 * t[0], cg[1] + 0.9 * u[1] - 0.7 * t[1], cg[2] + 0.9 * u[2] - 0.7 * t[2]));
                }
                "GLU" => {
                    s.push_str(&format!("ATOM CD . GLU A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM OE1 . GLU A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0] + 1.0 * u[0] + 0.7 * t[0], cg[1] + 1.0 * u[1] + 0.7 * t[1], cg[2] + 1.0 * u[2] + 0.7 * t[2]));
                    s.push_str(&format!("ATOM OE2 . GLU A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0] + 1.0 * u[0] - 0.7 * t[0], cg[1] + 1.0 * u[1] - 0.7 * t[1], cg[2] + 1.0 * u[2] - 0.7 * t[2]));
                }
                "PHE" | "TRP" | "ILE" | "LEU" => {
                    s.push_str(&format!("ATOM CG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM CD1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.1 * u[0] + 0.9 * t[0], cg[1] + 1.1 * u[1] + 0.9 * t[1], cg[2] + 1.1 * u[2] + 0.9 * t[2]));
                    s.push_str(&format!("ATOM CD2 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.1 * u[0] - 0.9 * t[0], cg[1] + 1.1 * u[1] - 0.9 * t[1], cg[2] + 1.1 * u[2] - 0.9 * t[2]));
                    s.push_str(&format!("ATOM CE1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 2.2 * u[0], cg[1] + 2.2 * u[1], cg[2] + 2.2 * u[2]));
                }
                _ => {
                    s.push_str(&format!("ATOM OG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0], cg[1], cg[2]));
                }
            }
        };

        // Inner core (r = 3.2 A, heavily occluded by the outer shell at r = 7.6 A)
        for (k, &u) in core_dirs.iter().enumerate() {
            let comp = if mode == 1 {
                // M91: inside-out inversion -> buried charged residues inside!
                match k % 4 {
                    0 => "LYS",
                    1 => "ASP",
                    2 => "ARG",
                    _ => "GLU",
                }
            } else {
                match k % 4 {
                    0 => "LEU",
                    1 => "ILE",
                    2 => "PHE",
                    _ => "LEU",
                }
            };
            push_res(&mut s, seq, comp, u, 3.2);
            seq += 1;
        }

        // Outer shell (r = 7.6 A, solvent-exposed)
        for (k, &u) in shell_dirs.iter().enumerate() {
            let comp = match mode {
                0 => {
                    // Balanced soluble protein surface (alternating polar & opposite charges)
                    match k % 8 {
                        0 => "SER",
                        1 => "LYS",
                        2 => "THR",
                        3 => "ASP",
                        4 => "GLN",
                        5 => "ARG",
                        6 => "ASN",
                        _ => "GLU",
                    }
                }
                1 => {
                    // M91: inside-out -> exposed Phe/Leu/Ile/Trp shell!
                    match k % 4 {
                        0 => "PHE",
                        1 => "TRP",
                        2 => "ILE",
                        _ => "LEU",
                    }
                }
                2 => {
                    // M92: hyper-charged poly-cation surface
                    if k % 2 == 0 { "ARG" } else { "LYS" }
                }
                3 => {
                    // M93: extreme poly-anion surface
                    if k % 2 == 0 { "ASP" } else { "GLU" }
                }
                4 => {
                    // M94: localized exposed hydrophobic aggregation hot-spot patch at +z pole
                    if u[2] > 0.35 {
                        if k % 2 == 0 { "PHE" } else { "TRP" }
                    } else {
                        match k % 4 {
                            0 => "SER",
                            1 => "LYS",
                            2 => "THR",
                            _ => "ASP",
                        }
                    }
                }
                _ => {
                    // M95: neutral net charge (16 cationic + 16 anionic) segregated North vs South!
                    if u[2] >= 0.0 {
                        if k % 2 == 0 { "ARG" } else { "LYS" }
                    } else if k % 2 == 0 {
                        "ASP"
                    } else {
                        "GLU"
                    }
                }
            };
            push_res(&mut s, seq, comp, u, 7.6);
            seq += 1;
        }
        s
    };

    // Positive control
    let ctrl = audit_protein_electrostatics(&build_globule(0), Some("A"), 7.4, 0.15);
    let positive_control_ok = ctrl.as_ref().is_some_and(|r| {
        r.passed
            && r.hydro_core_inversion < -0.10
            && r.max_residue_sap < 1.20
            && r.net_charge_e.abs() < 2.0
            && (5.5..=8.5).contains(&r.isoelectric_point_pi)
            && r.developability_score >= 0.75
    });

    // M91: Inside-out hydrophobic core inversion
    let m91 = audit_protein_electrostatics(&build_globule(1), Some("A"), 7.4, 0.15);
    let k91 = !allow_sap_inversion_fault
        && m91
            .as_ref()
            .is_some_and(|r| !r.passed && r.hydro_core_inversion > 0.10 && r.max_residue_sap > 1.80);

    // M92: Hyper-charged poly-cation patch
    let m92 = audit_protein_electrostatics(&build_globule(2), Some("A"), 7.4, 0.15);
    let k92 = !allow_charge_dipole_fault
        && m92.as_ref().is_some_and(|r| {
            !r.passed
                && r.net_charge_e > 25.0
                && r.isoelectric_point_pi > 11.0
                && r.pos_patch_frac > 0.70
        });

    // M93: Extreme acidic poly-anion patch
    let m93 = audit_protein_electrostatics(&build_globule(3), Some("A"), 7.4, 0.15);
    let k93 = !allow_charge_dipole_fault
        && m93.as_ref().is_some_and(|r| {
            !r.passed
                && r.net_charge_e < -25.0
                && r.isoelectric_point_pi < 4.5
                && r.neg_patch_frac > 0.70
        });

    // M94: Localized exposed hydrophobic SAP aggregation hot spot
    let m94 = audit_protein_electrostatics(&build_globule(4), Some("A"), 7.4, 0.15);
    let k94 = !allow_sap_inversion_fault
        && m94
            .as_ref()
            .is_some_and(|r| !r.passed && r.max_residue_sap > 1.50 && r.sap_hotspot_residues >= 4);

    // M95: Neutral net-charge extreme North/South dipolar charge segregation
    let m95 = audit_protein_electrostatics(&build_globule(5), Some("A"), 7.4, 0.15);
    let k95 = !allow_charge_dipole_fault
        && m95.as_ref().is_some_and(|r| {
            !r.passed
                && r.net_charge_e.abs() < 2.0
                && r.dipole_magnitude_debye > 400.0
                && r.pos_patch_frac >= 0.25
                && r.neg_patch_frac >= 0.25
        });

    let total_mutants = 5usize;
    let mutants_killed =
        usize::from(k91) + usize::from(k92) + usize::from(k93) + usize::from(k94) + usize::from(k95);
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
    fn test_wave74_electrostatics_sap_dipole_and_pi_severe_testing_battery() {
        let ok = run_electrostatics_severe_testing_battery(false, false);
        assert!(
            ok.positive_control_ok,
            "Wave 74 electrostatics positive control failed: {:?}",
            ok
        );
        assert_eq!(ok.mutants_killed, 5, "Expected 5/5 electrostatics mutants killed: {:?}", ok);
        assert!(ok.passed);

        let flt_sap = run_electrostatics_severe_testing_battery(true, false);
        assert!(!flt_sap.passed);
        assert_eq!(flt_sap.mutants_killed, 3);

        let flt_chg = run_electrostatics_severe_testing_battery(false, true);
        assert!(!flt_chg.passed);
        assert_eq!(flt_chg.mutants_killed, 2);

        // Analytical developability score invariants & fail-closed guards
        let good = protein_developability_score(0.10, 0.85, -0.25, 0.12, 2.5, 0.02);
        let bad = protein_developability_score(0.75, 2.40, 0.20, 0.80, 15.0, 0.50);
        assert!(good > 0.85 && good <= 1.0, "good={good}");
        assert!((0.0..0.20).contains(&bad), "bad={bad}");
        assert_eq!(protein_developability_score(-0.1, 0.8, -0.2, 0.1, 2.0, 0.0), -1.0);
        assert_eq!(protein_developability_score(0.1, 0.8, -0.2, 1.5, 2.0, 0.0), -1.0);
        assert_eq!(protein_developability_score(f64::NAN, 0.8, -0.2, 0.1, 2.0, 0.0), -1.0);
    }
}
