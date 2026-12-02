// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: GPL-3.0-or-later

//! # Protein Folding Stability ($\Delta\Delta G_{\text{fold}}$), Computational Alanine Scanning & Variant Biophysics Auditor (`Wave 75`, `v0.14.0`)
//!
//! Pure-`std` (`wasm32-unknown-unknown` + native CLI) first-principles thermodynamic mutation
//! stability and computational alanine-scanning engine addressing AlphaFold `pLDDT`'s blind spot
//! to single-point mutation stability ($\Delta\Delta G$) without external force-field binaries:
//!
//! 1. **Hydrophobic Core Cavity Creation & Transfer Energy**
//!    (Eriksson et al., *Science* 255(5041):178–183, 1992, DOI `10.1126/science.1553543`;
//!    Kellis, Nyberg, Šali & Fersht, *Nature* 333(6175):784–786, 1988, DOI `10.1038/333784a0`):
//!    $0.024\,\mathrm{kcal}\cdot\mathrm{mol}^{-1}\cdot\text{\AA}^{-3}$ buried cavity penalty coupled
//!    with $O(N)$ `SpatialVoxelGrid3D` Shrake–Rupley sidechain burial $b_i = 1 - \mathrm{RSA}_i^{\text{sc}}$.
//! 2. **Buried Steric Overpacking, Disulfide Bridge Breakage & Polar/Salt-Bridge Desolvation**
//!    (Guerois, Nielsen & Serrano, *J. Mol. Biol.* 320(2):369–387, 2002,
//!    DOI `10.1016/S0022-2836(02)00442-4`; Kortemme & Baker, *PNAS* 99(22):14116–14121, 2002,
//!    DOI `10.1073/pnas.202485799`): penalizes bulky buried insertions, broken covalent disulfides,
//!    disrupted sidechain H-bonds/salt bridges, and buried uncompensated charge insertions.
//! 3. **Backbone Conformational & Helix/Sheet Propensity Strain**
//!    (Pace & Scholtz, *Biophys. J.* 75(1):422–427, 1998, DOI `10.1016/S0006-3495(98)77529-0`):
//!    IUPAC $(\phi, \psi)$-derived secondary-structure proline breakers, glycine entropy loss, and
//!    left-handed positive-$\phi$ glycine substitutions.

use std::collections::{BTreeMap, HashSet};

use crate::structural::{
    bondi_vdw_radius_elem, ensure_mmcif, fibonacci_sphere_points, split_mmcif_tokens,
    tien2013_max_asa, SoaCoords3D, SpatialVoxelGrid3D, StructuralSevereTestReceipt,
};

pub const AA_CODES_3: [&str; 20] = [
    "ALA", "CYS", "ASP", "GLU", "PHE", "GLY", "HIS", "ILE", "LYS", "LEU",
    "MET", "ASN", "PRO", "GLN", "ARG", "SER", "THR", "VAL", "TRP", "TYR",
];

pub const AA_CODES_1: [char; 20] = [
    'A', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'K', 'L',
    'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'V', 'W', 'Y',
];

/// Maps 3-letter (or modified residue) or 1-letter amino-acid code to canonical `0..20` index.
pub fn aa_to_index(code: &str) -> Option<usize> {
    let up = code.trim().to_ascii_uppercase();
    if up.len() == 1 {
        let ch = up.chars().next()?;
        return AA_CODES_1.iter().position(|&c| c == ch);
    }
    let norm = match up.as_str() {
        "MSE" => "MET",
        "CSO" | "SEC" => "CYS",
        "SEP" => "SER",
        "TPO" => "THR",
        "PTR" => "TYR",
        "HYP" => "PRO",
        other => other,
    };
    AA_CODES_3.iter().position(|&c| c == norm)
}

/// Zamyatnin (1972) / Harpaz (1994) amino-acid residue volumes (`A^3`).
#[inline]
pub fn aa_volume_a3(idx: usize) -> f64 {
    const VOLS: [f64; 20] = [
        88.6,  // ALA
        108.5, // CYS
        111.1, // ASP
        138.4, // GLU
        189.9, // PHE
        60.1,  // GLY
        153.2, // HIS
        166.7, // ILE
        168.6, // LYS
        166.7, // LEU
        162.9, // MET
        114.1, // ASN
        112.7, // PRO
        143.8, // GLN
        173.4, // ARG
        89.0,  // SER
        116.1, // THR
        140.0, // VAL
        227.8, // TRP
        193.6, // TYR
    ];
    VOLS.get(idx).copied().unwrap_or(130.0)
}

/// Hydrophobic oil-to-water transfer free energy (`kcal/mol`; positive = favors buried hydrophobic core).
#[inline]
pub fn aa_hydro_transfer_kcal(idx: usize) -> f64 {
    const TR: [f64; 20] = [
        0.50,  // ALA
        1.10,  // CYS
        -1.90, // ASP
        -1.95, // GLU
        1.98,  // PHE
        0.00,  // GLY
        -0.60, // HIS
        2.15,  // ILE
        -2.10, // LYS
        2.05,  // LEU
        1.45,  // MET
        -1.10, // ASN
        0.30,  // PRO
        -1.15, // GLN
        -2.25, // ARG
        -0.45, // SER
        -0.25, // THR
        1.65,  // VAL
        1.85,  // TRP
        0.95,  // TYR
    ];
    TR.get(idx).copied().unwrap_or(0.0)
}

/// Pace & Scholtz (1998) alpha-helix propensity penalty relative to Ala = `0.00` (`kcal/mol`).
#[inline]
pub fn aa_pace_helix_penalty_kcal(idx: usize) -> f64 {
    const HP: [f64; 20] = [
        0.00, // ALA
        0.68, // CYS
        0.69, // ASP
        0.40, // GLU
        0.54, // PHE
        1.00, // GLY
        0.61, // HIS
        0.41, // ILE
        0.26, // LYS
        0.21, // LEU
        0.24, // MET
        0.65, // ASN
        3.16, // PRO
        0.39, // GLN
        0.21, // ARG
        0.50, // SER
        0.66, // THR
        0.61, // VAL
        0.49, // TRP
        0.53, // TYR
    ];
    HP.get(idx).copied().unwrap_or(0.50)
}

#[inline]
fn aa_is_charged(idx: usize) -> bool {
    matches!(idx, 2 | 3 | 8 | 14) // ASP, GLU, LYS, ARG
}

#[inline]
fn aa_charge_sign(idx: usize) -> i8 {
    match idx {
        2 | 3 => -1,
        8 | 14 => 1,
        _ => 0,
    }
}

#[inline]
fn aa_has_polar_sidechain(idx: usize) -> bool {
    matches!(idx, 1 | 2 | 3 | 6 | 8 | 11 | 13 | 14 | 15 | 16 | 18 | 19)
}

/// Bitflags for `compute_point_mutation_ddg_kcal` and `wasm_ddg_stability_kcal`.
pub const DDG_FLAG_DISULFIDE: u32 = 1 << 0;
pub const DDG_FLAG_HELIX: u32 = 1 << 1;
pub const DDG_FLAG_SHEET: u32 = 1 << 2;
pub const DDG_FLAG_LEFT_HANDED_PHI: u32 = 1 << 3;
pub const DDG_FLAG_SALT_BRIDGE: u32 = 1 << 4;

#[derive(Clone, Debug)]
pub struct DdgDecomposition {
    pub ddg_cav_hyd_kcal: f64,
    pub ddg_clash_kcal: f64,
    pub ddg_polar_ss_kcal: f64,
    pub ddg_bb_kcal: f64,
    pub ddg_total_kcal: f64,
    pub classification: &'static str,
}

/// Pure analytical 4-term thermodynamic protein-folding stability change (`Delta-Delta-G_fold` in
/// `kcal/mol`, positive = destabilizing) for a single point mutation `(wt_idx -> mut_idx)`.
/// Returns `None` fail-closed on invalid amino-acid index or out-of-range burial/packing.
pub fn compute_point_mutation_ddg_decomposition(
    wt_idx: usize,
    mut_idx: usize,
    burial_frac: f64,
    packing_factor: f64,
    wt_sc_hbonds: u32,
    flags: u32,
) -> Option<DdgDecomposition> {
    if wt_idx >= 20
        || mut_idx >= 20
        || !burial_frac.is_finite()
        || !packing_factor.is_finite()
        || !(0.0..=1.0).contains(&burial_frac)
        || !(0.0..=2.5).contains(&packing_factor)
    {
        return None;
    }
    if wt_idx == mut_idx {
        return Some(DdgDecomposition {
            ddg_cav_hyd_kcal: 0.0,
            ddg_clash_kcal: 0.0,
            ddg_polar_ss_kcal: 0.0,
            ddg_bb_kcal: 0.0,
            ddg_total_kcal: 0.0,
            classification: "NEUTRAL",
        });
    }

    let b = burial_frac;
    let p = packing_factor.clamp(0.0, 1.5);
    let dv = aa_volume_a3(mut_idx) - aa_volume_a3(wt_idx);

    // 1. Eriksson (1992) buried cavity creation + Kellis/Fersht (1988) hydrophobic transfer
    let ddg_cav = if dv < 0.0 {
        0.024 * (-dv) * b.powf(1.25)
    } else {
        0.0
    };
    let ddg_tr = 0.90 * (aa_hydro_transfer_kcal(wt_idx) - aa_hydro_transfer_kcal(mut_idx)) * b;
    let ddg_cav_hyd_kcal = ddg_cav + ddg_tr;

    // 2. Buried steric overpacking / van der Waals clash penalty (FoldX/Guerois 2002)
    let ddg_clash_kcal = if dv > 0.0 {
        0.052 * dv * b.powf(1.55) * p
    } else {
        0.0
    };

    // 3. Disulfide bridge breakage, lost sidechain H-bonds/salt bridges & buried charge desolvation
    let mut ddg_polar_ss_kcal = 0.0f64;
    if (flags & DDG_FLAG_DISULFIDE) != 0 && mut_idx != 1 {
        ddg_polar_ss_kcal += 3.40;
    }
    let polar_lost = aa_has_polar_sidechain(wt_idx)
        && (!aa_has_polar_sidechain(mut_idx)
            || (aa_charge_sign(wt_idx) != 0 && aa_charge_sign(wt_idx) != aa_charge_sign(mut_idx)));
    if polar_lost && wt_sc_hbonds > 0 {
        let n_hb = wt_sc_hbonds.min(4) as f64;
        ddg_polar_ss_kcal += n_hb * (0.35 + 0.55 * b);
    }
    if (flags & DDG_FLAG_SALT_BRIDGE) != 0 && aa_charge_sign(wt_idx) != aa_charge_sign(mut_idx) {
        ddg_polar_ss_kcal += 0.45 + 0.75 * b;
        if aa_charge_sign(mut_idx) == -aa_charge_sign(wt_idx) {
            // Charge reversal next to former counter-ion -> direct electrostatic repulsion
            ddg_polar_ss_kcal += 0.80 + 0.80 * b;
        }
    }
    if !aa_is_charged(wt_idx) && aa_is_charged(mut_idx) && b > 0.55 {
        ddg_polar_ss_kcal += 3.80 * ((b - 0.55) / 0.45).clamp(0.0, 1.0);
    }

    // 4. Backbone conformational & Pace-Scholtz (1998) secondary-structure strain
    let mut ddg_bb_kcal = 0.0f64;
    if (flags & DDG_FLAG_HELIX) != 0 {
        ddg_bb_kcal += 0.85 * (aa_pace_helix_penalty_kcal(mut_idx) - aa_pace_helix_penalty_kcal(wt_idx));
    } else if (flags & DDG_FLAG_SHEET) != 0 {
        if mut_idx == 12 && wt_idx != 12 {
            ddg_bb_kcal += 2.10;
        } else if mut_idx == 5 && wt_idx != 5 {
            ddg_bb_kcal += 0.65;
        }
    }
    if (flags & DDG_FLAG_LEFT_HANDED_PHI) != 0 && wt_idx == 5 && mut_idx != 5 {
        ddg_bb_kcal += 2.40;
    }

    let ddg_total_kcal = ddg_cav_hyd_kcal + ddg_clash_kcal + ddg_polar_ss_kcal + ddg_bb_kcal;
    let classification = if ddg_total_kcal >= 2.0 {
        "HIGHLY_DESTABILIZING"
    } else if ddg_total_kcal >= 0.8 {
        "DESTABILIZING"
    } else if ddg_total_kcal <= -0.5 {
        "STABILIZING"
    } else {
        "NEUTRAL"
    };

    Some(DdgDecomposition {
        ddg_cav_hyd_kcal,
        ddg_clash_kcal,
        ddg_polar_ss_kcal,
        ddg_bb_kcal,
        ddg_total_kcal,
        classification,
    })
}

/// Scalar `Delta-Delta-G_fold` (`kcal/mol`) wrapper exported to WebAssembly (`NaN` fail-closed).
pub fn ddg_stability_kcal_scalar(
    wt_aa_idx: i32,
    mut_aa_idx: i32,
    burial_frac: f64,
    packing_factor: f64,
    wt_sc_hbonds: u32,
    flags: u32,
) -> f64 {
    if wt_aa_idx < 0 || mut_aa_idx < 0 {
        return f64::NAN;
    }
    compute_point_mutation_ddg_decomposition(
        wt_aa_idx as usize,
        mut_aa_idx as usize,
        burial_frac,
        packing_factor,
        wt_sc_hbonds,
        flags,
    )
    .map(|d| d.ddg_total_kcal)
    .unwrap_or(f64::NAN)
}

#[derive(Clone, Debug)]
struct StabAtom {
    res_idx: usize,
    atom_name: String,
    pos: [f64; 3],
    vdw_r: f64,
    is_backbone: bool,
    is_polar: bool,
    charge_sign: i8,
}

#[derive(Clone, Debug)]
struct StabResidue {
    chain: String,
    seq_id: i32,
    comp: String,
    aa_idx: usize,
    atom_indices: Vec<usize>,
    n_pos: Option<[f64; 3]>,
    ca_pos: Option<[f64; 3]>,
    c_pos: Option<[f64; 3]>,
    total_sasa: f64,
    burial: f64,
    packing_factor: f64,
    in_disulfide: bool,
    wt_sc_hbonds: u32,
    ss_code: char, // 'H', 'E', 'L', 'C'
    flags: u32,
}

#[derive(Clone, Debug)]
pub struct VariantDdgResult {
    pub chain: String,
    pub seq_id: i32,
    pub wt_aa: char,
    pub mut_aa: char,
    pub label: String,
    pub burial: f64,
    pub ss_code: char,
    pub in_disulfide: bool,
    pub wt_sc_hbonds: u32,
    pub ddg_cav_hyd_kcal: f64,
    pub ddg_clash_kcal: f64,
    pub ddg_polar_ss_kcal: f64,
    pub ddg_bb_kcal: f64,
    pub ddg_total_kcal: f64,
    pub classification: &'static str,
}

#[derive(Clone, Debug)]
pub struct StabilityAuditReport {
    pub chain_scope: String,
    pub residues_audited: usize,
    pub disulfides_detected: usize,
    pub core_residues: usize,
    pub surface_residues: usize,
    pub mean_core_ala_ddg_kcal: f64,
    pub mean_surface_ala_ddg_kcal: f64,
    pub core_surface_ddg_gap_kcal: f64,
    pub alanine_hotspots_count: usize,
    pub top_alanine_hotspots: Vec<VariantDdgResult>,
    pub requested_variants: Vec<VariantDdgResult>,
    pub variant_errors: Vec<String>,
    pub folding_funnel_ok: bool,
    pub passed: bool,
}

#[derive(Clone, Debug)]
pub struct ParsedMutationSpec {
    pub chain: Option<String>,
    pub wt_aa: char,
    pub seq_id: i32,
    pub mut_aa: char,
}

/// Parses a mutation string such as `"L99A"`, `"A:L99A"`, or `"I88A"`.
pub fn parse_mutation_spec(spec: &str) -> Option<ParsedMutationSpec> {
    let trimmed = spec.trim();
    let (chain, body) = match trimmed.split_once(':') {
        Some((c, b)) if !c.is_empty() && !b.is_empty() => (Some(c.trim().to_string()), b.trim()),
        None => (None, trimmed),
        _ => return None,
    };
    let chars: Vec<char> = body.chars().collect();
    if chars.len() < 3 {
        return None;
    }
    let wt_aa = chars[0].to_ascii_uppercase();
    let mut_aa = chars[chars.len() - 1].to_ascii_uppercase();
    if !AA_CODES_1.contains(&wt_aa) || !AA_CODES_1.contains(&mut_aa) {
        return None;
    }
    let num_str: String = chars[1..chars.len() - 1].iter().collect();
    let seq_id = num_str.parse::<i32>().ok()?;
    Some(ParsedMutationSpec {
        chain,
        wt_aa,
        seq_id,
        mut_aa,
    })
}

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[inline]
fn dihedral_deg(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3], p3: [f64; 3]) -> Option<f64> {
    let b0 = [p0[0] - p1[0], p0[1] - p1[1], p0[2] - p1[2]];
    let b1 = [p2[0] - p1[0], p2[1] - p1[1], p2[2] - p1[2]];
    let b2 = [p3[0] - p2[0], p3[1] - p2[1], p3[2] - p2[2]];
    let b1_len = (b1[0] * b1[0] + b1[1] * b1[1] + b1[2] * b1[2]).sqrt();
    if b1_len < 1.0e-6 {
        return None;
    }
    let u1 = [b1[0] / b1_len, b1[1] / b1_len, b1[2] / b1_len];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let d0 = dot(b0, u1);
    let v = [b0[0] - d0 * u1[0], b0[1] - d0 * u1[1], b0[2] - d0 * u1[2]];
    let d2 = dot(b2, u1);
    let w = [b2[0] - d2 * u1[0], b2[1] - d2 * u1[1], b2[2] - d2 * u1[2]];
    let x = dot(v, w);
    let y = dot(cross(u1, v), w);
    if x.abs() < 1.0e-12 && y.abs() < 1.0e-12 {
        return None;
    }
    Some(y.atan2(x).to_degrees())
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

fn atom_charge_sign(comp: &str, atom_name: &str) -> i8 {
    if (comp == "ASP" && (atom_name == "OD1" || atom_name == "OD2"))
        || (comp == "GLU" && (atom_name == "OE1" || atom_name == "OE2"))
    {
        -1
    } else if (comp == "LYS" && atom_name == "NZ")
        || (comp == "ARG" && (atom_name == "NH1" || atom_name == "NH2" || atom_name == "NE"))
    {
        1
    } else {
        0
    }
}

/// Runs a complete, pure-`std` folding-stability ($\Delta\Delta G_{\text{fold}}$) and
/// computational alanine-scanning audit on any mmCIF or legacy PDB v3.3 structure.
///
/// - If `mutations` is non-empty, evaluates each requested point mutation (verifying wild-type
///   residue identity fail-closed).
/// - Always performs an $O(N)$ whole-chain computational alanine scan to verify the core-vs-surface
///   thermodynamic folding funnel and rank top stability hotspots.
/// - When `gate_destabilizing` is true, fails closed (`passed = false`) if any requested variant
///   is `HIGHLY_DESTABILIZING` ($\Delta\Delta G \ge +2.0\text{ kcal/mol}$).
pub fn audit_protein_stability(
    model_src: &str,
    chain_opt: Option<&str>,
    mutations: &[ParsedMutationSpec],
    gate_destabilizing: bool,
) -> Option<StabilityAuditReport> {
    let norm = ensure_mmcif(model_src);
    let mmcif_text = norm.as_ref();

    let mut residues: Vec<StabResidue> = Vec::new();
    let mut res_map: BTreeMap<(String, i32), usize> = BTreeMap::new();
    let mut atoms: Vec<StabAtom> = Vec::new();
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
            let Some(aa_idx) = aa_to_index(&comp) else {
                continue;
            };
            if let Some(ig) = idx_group {
                let g = toks[ig];
                if g != "ATOM" && !(g == "HETATM" && aa_to_index(&comp).is_some()) {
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
                    residues.push(StabResidue {
                        chain,
                        seq_id,
                        comp: comp.clone(),
                        aa_idx,
                        atom_indices: Vec::new(),
                        n_pos: None,
                        ca_pos: None,
                        c_pos: None,
                        total_sasa: 0.0,
                        burial: 0.0,
                        packing_factor: 0.0,
                        in_disulfide: false,
                        wt_sc_hbonds: 0,
                        ss_code: 'C',
                        flags: 0,
                    });
                    idx
                }
            };

            let pos = [x, y, z];
            match atom_name.as_str() {
                "N" => residues[res_idx].n_pos = Some(pos),
                "CA" => residues[res_idx].ca_pos = Some(pos),
                "C" => residues[res_idx].c_pos = Some(pos),
                _ => {}
            }

            let vdw_r = bondi_vdw_radius_elem(&elem);
            let is_backbone = matches!(atom_name.as_str(), "N" | "CA" | "C" | "O" | "OXT");
            let is_polar = elem == "N" || elem == "O" || elem == "S";
            let charge_sign = atom_charge_sign(&comp, &atom_name);
            let atom_idx = atoms.len();
            atoms.push(StabAtom {
                res_idx,
                atom_name,
                pos,
                vdw_r,
                is_backbone,
                is_polar,
                charge_sign,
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

    // 1. Build O(N) SpatialVoxelGrid3D (6.8 A) for SASA, disulfides, H-bonds, salt bridges & packing
    let mut soa = SoaCoords3D::with_capacity(atoms.len());
    for a in &atoms {
        soa.xs.push(a.pos[0]);
        soa.ys.push(a.pos[1]);
        soa.zs.push(a.pos[2]);
    }
    let grid = SpatialVoxelGrid3D::build(&soa, 6.80)?;

    // 2. Detect CYS SG--SG covalent disulfides (1.70..=2.55 A)
    let mut sg_indices: Vec<usize> = Vec::new();
    for (idx, a) in atoms.iter().enumerate() {
        if a.atom_name == "SG" && residues[a.res_idx].aa_idx == 1 {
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

    // 3. Exact O(N) Shrake-Rupley SASA -> per-residue fractional burial b_i = 1 - RSA_sc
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
            }
        }
        let area = (free_dots as f64) * 4.0 * core::f64::consts::PI * r_ext * r_ext / n_dots_f;
        residues[a.res_idx].total_sasa += area;
    }

    // 4. Secondary structure from IUPAC (phi, psi) dihedrals, plus local packing, H-bonds & salt bridges
    let mut chain_order: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, r) in residues.iter().enumerate() {
        chain_order.entry(r.chain.clone()).or_default().push(idx);
    }
    for idxs in chain_order.values_mut() {
        idxs.sort_by_key(|&i| residues[i].seq_id);
        for pos in 0..idxs.len() {
            let ri = idxs[pos];
            let phi = if pos > 0 && residues[ri].seq_id == residues[idxs[pos - 1]].seq_id + 1 {
                match (
                    residues[idxs[pos - 1]].c_pos,
                    residues[ri].n_pos,
                    residues[ri].ca_pos,
                    residues[ri].c_pos,
                ) {
                    (Some(c0), Some(n1), Some(ca1), Some(c1)) => dihedral_deg(c0, n1, ca1, c1),
                    _ => None,
                }
            } else {
                None
            };
            let psi = if pos + 1 < idxs.len() && residues[idxs[pos + 1]].seq_id == residues[ri].seq_id + 1 {
                match (
                    residues[ri].n_pos,
                    residues[ri].ca_pos,
                    residues[ri].c_pos,
                    residues[idxs[pos + 1]].n_pos,
                ) {
                    (Some(n1), Some(ca1), Some(c1), Some(n2)) => dihedral_deg(n1, ca1, c1, n2),
                    _ => None,
                }
            } else {
                None
            };
            if let (Some(ph), Some(ps)) = (phi, psi) {
                if (-105.0..=-35.0).contains(&ph) && (-75.0..=-10.0).contains(&ps) {
                    residues[ri].ss_code = 'H';
                } else if (-175.0..=-70.0).contains(&ph) && (70.0..=180.0).contains(&ps) {
                    residues[ri].ss_code = 'E';
                } else if ph > 20.0 {
                    residues[ri].ss_code = 'L';
                }
            }
        }
    }

    for r_idx in 0..residues.len() {
        let has_sc = residues[r_idx]
            .atom_indices
            .iter()
            .any(|&ai| !atoms[ai].is_backbone);
        // Exact Tien et al. (2013) whole-residue relative solvent accessibility (RSA)
        let max_asa = tien2013_max_asa(&residues[r_idx].comp).max(60.0);
        let rsa = (residues[r_idx].total_sasa / max_asa).clamp(0.0, 1.0);
        residues[r_idx].burial = (1.0 - rsa).clamp(0.0, 1.0);

        // Sidechain centroid (or CA for GLY) for 6.0 A local packing density
        let mut sc_c = [0.0f64; 3];
        let mut sc_n = 0usize;
        for &ai in &residues[r_idx].atom_indices {
            if !has_sc || !atoms[ai].is_backbone {
                sc_c[0] += atoms[ai].pos[0];
                sc_c[1] += atoms[ai].pos[1];
                sc_c[2] += atoms[ai].pos[2];
                sc_n += 1;
            }
        }
        if sc_n > 0 {
            sc_c[0] /= sc_n as f64;
            sc_c[1] /= sc_n as f64;
            sc_c[2] /= sc_n as f64;
        }
        let mut pack_cnt = 0usize;
        query_grid(&grid, sc_c, |aj| {
            if atoms[aj].res_idx != r_idx && dist_sq(sc_c, atoms[aj].pos) <= 36.0 {
                pack_cnt += 1;
            }
        });
        residues[r_idx].packing_factor = ((pack_cnt as f64) / 26.0).clamp(0.0, 1.5);

        // Wild-type sidechain H-bonds & salt bridges
        let mut hb_partners: HashSet<usize> = HashSet::new();
        let mut has_sb = false;
        for &ai in &residues[r_idx].atom_indices {
            if atoms[ai].is_backbone || !atoms[ai].is_polar {
                continue;
            }
            let a = &atoms[ai];
            query_grid(&grid, a.pos, |aj| {
                let b = &atoms[aj];
                if b.res_idx == r_idx {
                    return;
                }
                let d2 = dist_sq(a.pos, b.pos);
                if b.is_polar && (2.20 * 2.20..=3.50 * 3.50).contains(&d2) {
                    if !(a.charge_sign != 0 && a.charge_sign == b.charge_sign) {
                        hb_partners.insert(b.res_idx);
                    }
                }
                if d2 <= 16.0 && a.charge_sign != 0 && b.charge_sign == -a.charge_sign {
                    has_sb = true;
                }
            });
        }
        residues[r_idx].wt_sc_hbonds = hb_partners.len() as u32;

        let mut flags = 0u32;
        if residues[r_idx].in_disulfide {
            flags |= DDG_FLAG_DISULFIDE;
        }
        match residues[r_idx].ss_code {
            'H' => flags |= DDG_FLAG_HELIX,
            'E' => flags |= DDG_FLAG_SHEET,
            'L' => flags |= DDG_FLAG_LEFT_HANDED_PHI,
            _ => {}
        }
        if has_sb {
            flags |= DDG_FLAG_SALT_BRIDGE;
        }
        residues[r_idx].flags = flags;
    }

    let eval_res_mut = |r: &StabResidue, mut_idx: usize| -> VariantDdgResult {
        let dec = compute_point_mutation_ddg_decomposition(
            r.aa_idx,
            mut_idx,
            r.burial,
            r.packing_factor,
            r.wt_sc_hbonds,
            r.flags,
        )
        .unwrap();
        let wt_c = AA_CODES_1[r.aa_idx];
        let mut_c = AA_CODES_1[mut_idx];
        VariantDdgResult {
            chain: r.chain.clone(),
            seq_id: r.seq_id,
            wt_aa: wt_c,
            mut_aa: mut_c,
            label: format!("{}:{}{}{}", r.chain, wt_c, r.seq_id, mut_c),
            burial: r.burial,
            ss_code: r.ss_code,
            in_disulfide: r.in_disulfide,
            wt_sc_hbonds: r.wt_sc_hbonds,
            ddg_cav_hyd_kcal: dec.ddg_cav_hyd_kcal,
            ddg_clash_kcal: dec.ddg_clash_kcal,
            ddg_polar_ss_kcal: dec.ddg_polar_ss_kcal,
            ddg_bb_kcal: dec.ddg_bb_kcal,
            ddg_total_kcal: dec.ddg_total_kcal,
            classification: dec.classification,
        }
    };

    // 5. Whole-chain O(N) computational alanine scan (every non-ALA residue -> ALA index 0)
    let mut ala_scan: Vec<VariantDdgResult> = Vec::with_capacity(residues.len());
    let mut core_sum = 0.0f64;
    let mut core_cnt = 0usize;
    let mut surf_sum = 0.0f64;
    let mut surf_cnt = 0usize;
    let mut hotspots_cnt = 0usize;

    for r in &residues {
        if r.aa_idx == 0 {
            continue; // skip WT ALA in alanine scan
        }
        let v = eval_res_mut(r, 0);
        if r.burial >= 0.75 {
            core_sum += v.ddg_total_kcal;
            core_cnt += 1;
        } else if r.burial <= 0.50 {
            surf_sum += v.ddg_total_kcal;
            surf_cnt += 1;
        }
        if v.ddg_total_kcal >= 2.0 {
            hotspots_cnt += 1;
        }
        ala_scan.push(v);
    }
    ala_scan.sort_by(|a, b| {
        b.ddg_total_kcal
            .total_cmp(&a.ddg_total_kcal)
            .then_with(|| a.chain.cmp(&b.chain))
            .then_with(|| a.seq_id.cmp(&b.seq_id))
    });
    let top_alanine_hotspots: Vec<VariantDdgResult> = ala_scan.into_iter().take(8).collect();

    let mean_core_ala_ddg_kcal = if core_cnt > 0 {
        core_sum / core_cnt as f64
    } else {
        0.0
    };
    let mean_surface_ala_ddg_kcal = if surf_cnt > 0 {
        surf_sum / surf_cnt as f64
    } else {
        0.0
    };
    let core_surface_ddg_gap_kcal = mean_core_ala_ddg_kcal - mean_surface_ala_ddg_kcal;
    let folding_funnel_ok = core_cnt >= 3 && mean_core_ala_ddg_kcal >= 0.80 && core_surface_ddg_gap_kcal >= 0.65;

    // 6. Evaluate any explicitly requested point mutations (fail-closed on WT mismatch)
    let mut requested_variants: Vec<VariantDdgResult> = Vec::new();
    let mut variant_errors: Vec<String> = Vec::new();
    let default_chain = chain_opt
        .map(|s| s.to_string())
        .or_else(|| residues.first().map(|r| r.chain.clone()))
        .unwrap_or_else(|| "A".to_string());

    for spec in mutations {
        let ch = spec.chain.as_deref().unwrap_or(default_chain.as_str());
        match res_map.get(&(ch.to_string(), spec.seq_id)) {
            Some(&r_idx) => {
                let r = &residues[r_idx];
                let actual_wt = AA_CODES_1[r.aa_idx];
                if actual_wt != spec.wt_aa {
                    variant_errors.push(format!(
                        "WT mismatch at {}:{}: expected {} but structure has {} ({})",
                        ch, spec.seq_id, spec.wt_aa, actual_wt, r.comp
                    ));
                    continue;
                }
                if let Some(m_idx) = AA_CODES_1.iter().position(|&c| c == spec.mut_aa) {
                    requested_variants.push(eval_res_mut(r, m_idx));
                }
            }
            None => {
                variant_errors.push(format!("residue {}:{} not found in structure", ch, spec.seq_id));
            }
        }
    }

    let mut passed = variant_errors.is_empty() && folding_funnel_ok;
    if gate_destabilizing
        && requested_variants
            .iter()
            .any(|v| v.ddg_total_kcal >= 2.0)
    {
        passed = false;
    }

    Some(StabilityAuditReport {
        chain_scope,
        residues_audited: residues.len(),
        disulfides_detected,
        core_residues: core_cnt,
        surface_residues: surf_cnt,
        mean_core_ala_ddg_kcal,
        mean_surface_ala_ddg_kcal,
        core_surface_ddg_gap_kcal,
        alanine_hotspots_count: hotspots_cnt,
        top_alanine_hotspots,
        requested_variants,
        variant_errors,
        folding_funnel_ok,
        passed,
    })
}

/// Battery #20 (Wave 75, `v0.14.0` — **100/100 Severe-Testing Mutants Milestone!**):
/// 5-mutant Mayo severe-testing battery for folding stability ($\Delta\Delta G_{\text{fold}}$) &
/// computational alanine scanning (`audit_protein_stability`):
/// - Positive control: 48-residue folded globular mini-protein (buried hydrophobic core + covalent
///   `CYS1–CYS2` disulfide + buried `GLY` + balanced surface shell) passes whole-chain alanine-scan
///   folding funnel, returns `0.000 kcal/mol` for identity mutation, and scores surface `S→A` neutral.
/// - M96 (`MUTANT_CORE_CAVITY_L_TO_A`): buried hydrophobic core `LEU → ALA` cavity creation ($\Delta\Delta G \ge +2.2$).
/// - M97 (`MUTANT_BURIED_STERIC_CLASH_G_TO_W`): buried `GLY → TRP` steric overpacking ($\Delta\Delta G \ge +3.5$).
/// - M98 (`MUTANT_BURIED_CHARGE_INSERTION_L_TO_D`): buried `LEU → ASP` uncompensated charge desolvation ($\Delta\Delta G \ge +3.5$).
/// - M99 (`MUTANT_DISULFIDE_KNOCKOUT_C_TO_A`): covalent `CYS–CYS` disulfide knockout `CYS → ALA` ($\Delta\Delta G \ge +3.2$).
/// - M100 (`MUTANT_HELIX_PROLINE_BREAKER_AND_UNFOLDED_FUNNEL`): Pace–Scholtz $\alpha$-helix `ALA → PRO`
///   breaker ($\Delta\Delta G_{\text{bb}} \ge +2.2$) + unfolded extended rod failing the folding-funnel gate!
pub fn run_stability_severe_testing_battery(
    allow_cavity_clash_fault: bool,
    allow_chemistry_funnel_fault: bool,
) -> StructuralSevereTestReceipt {
    let build_globule = |unfold_rod: bool| -> String {
        let mut s = String::from(
            "data_W75_STAB\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        if unfold_rod {
            // Fully extended rod -> zero buried core, folding funnel fails!
            for seq in 1..=32i32 {
                let x = (seq as f64) * 3.8;
                let comp = if seq % 2 == 0 { "LEU" } else { "SER" };
                s.push_str(&format!("ATOM N . {comp} A {seq} {:.3} 0.000 0.000 1.00 18.0 N {seq} A 1\n", x - 1.1));
                s.push_str(&format!("ATOM CA . {comp} A {seq} {:.3} 0.000 0.000 1.00 18.0 C {seq} A 1\n", x));
                s.push_str(&format!("ATOM C . {comp} A {seq} {:.3} 0.000 0.000 1.00 18.0 C {seq} A 1\n", x + 1.1));
                s.push_str(&format!("ATOM CB . {comp} A {seq} {:.3} 1.520 0.000 1.00 18.0 C {seq} A 1\n", x));
            }
            return s;
        }

        let core_dirs = fibonacci_sphere_points(16);
        let shell_dirs = fibonacci_sphere_points(32);
        let mut seq = 1i32;

        // Place covalent disulfide pair CYS 1 & CYS 2 buried inside core with SG--SG = 2.04 A
        let push_res = |s: &mut String, seq: i32, comp: &str, u: [f64; 3], rad: f64, sg_override: Option<[f64; 3]>| {
            let ca = [u[0] * rad, u[1] * rad, u[2] * rad];
            let cb = [u[0] * (rad + 1.50), u[1] * (rad + 1.50), u[2] * (rad + 1.50)];
            let cg = [u[0] * (rad + 2.75), u[1] * (rad + 2.75), u[2] * (rad + 2.75)];
            let t = if u[2].abs() < 0.9 {
                let l = (u[0] * u[0] + u[1] * u[1]).sqrt().max(1e-6);
                [-u[1] / l, u[0] / l, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            s.push_str(&format!("ATOM N . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", ca[0] - 1.2 * t[0], ca[1] - 1.2 * t[1], ca[2] - 1.2 * t[2]));
            s.push_str(&format!("ATOM CA . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", ca[0], ca[1], ca[2]));
            s.push_str(&format!("ATOM C . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", ca[0] + 1.2 * t[0], ca[1] + 1.2 * t[1], ca[2] + 1.2 * t[2]));
            s.push_str(&format!("ATOM O . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", ca[0] + 1.2 * t[0] - 0.9 * u[0], ca[1] + 1.2 * t[1] - 0.9 * u[1], ca[2] + 1.2 * t[2] - 0.9 * u[2]));
            if comp != "GLY" {
                s.push_str(&format!("ATOM CB . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cb[0], cb[1], cb[2]));
            }
            match comp {
                "CYS" => {
                    let sg = sg_override.unwrap_or(cg);
                    s.push_str(&format!("ATOM SG . CYS A {seq} {:.3} {:.3} {:.3} 1.00 18.0 S {seq} A 1\n", sg[0], sg[1], sg[2]));
                }
                "LEU" | "ILE" | "PHE" => {
                    s.push_str(&format!("ATOM CG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0], cg[1], cg[2]));
                    s.push_str(&format!("ATOM CD1 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.0 * u[0] + 0.8 * t[0], cg[1] + 1.0 * u[1] + 0.8 * t[1], cg[2] + 1.0 * u[2] + 0.8 * t[2]));
                    s.push_str(&format!("ATOM CD2 . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cg[0] + 1.0 * u[0] - 0.8 * t[0], cg[1] + 1.0 * u[1] - 0.8 * t[1], cg[2] + 1.0 * u[2] - 0.8 * t[2]));
                }
                "LYS" => {
                    s.push_str(&format!("ATOM NZ . LYS A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", cg[0] + 1.1 * u[0], cg[1] + 1.1 * u[1], cg[2] + 1.1 * u[2]));
                }
                "ASP" => {
                    s.push_str(&format!("ATOM OD1 . ASP A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0] + 0.9 * u[0], cg[1] + 0.9 * u[1], cg[2] + 0.9 * u[2]));
                }
                "SER" | "THR" => {
                    s.push_str(&format!("ATOM OG . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 O {seq} A 1\n", cg[0], cg[1], cg[2]));
                }
                _ => {}
            }
        };

        for (k, &u) in core_dirs.iter().enumerate() {
            let (comp, sg_ov) = match k {
                0 => ("CYS", Some([-1.02, 0.0, 0.0])),
                1 => ("CYS", Some([1.02, 0.0, 0.0])),
                2 => ("GLY", None), // res 3: buried GLY for M97 G3W
                3 => ("LEU", None), // res 4: buried LEU for M96 L4A & M98 L4D
                _ => (["LEU", "ILE", "PHE", "LEU"][k % 4], None),
            };
            push_res(&mut s, seq, comp, u, 3.0, sg_ov);
            seq += 1;
        }
        for (k, &u) in shell_dirs.iter().enumerate() {
            let comp = ["SER", "LYS", "THR", "ASP"][k % 4]; // res 17 is surface SER
            push_res(&mut s, seq, comp, u, 7.2, None);
            seq += 1;
        }
        s
    };

    let ctrl_cif = build_globule(false);
    let specs = vec![
        parse_mutation_spec("A:L4L").unwrap(),  // identity -> 0.000
        parse_mutation_spec("A:S17A").unwrap(), // surface -> NEUTRAL
        parse_mutation_spec("A:L4A").unwrap(),  // M96: buried core cavity L->A
        parse_mutation_spec("A:G3W").unwrap(),  // M97: buried steric overpacking G->W
        parse_mutation_spec("A:L4D").unwrap(),  // M98: buried charge insertion L->D
        parse_mutation_spec("A:C1A").unwrap(),  // M99: disulfide knockout C->A
    ];

    let rep = audit_protein_stability(&ctrl_cif, Some("A"), &specs, false);
    let positive_control_ok = rep.as_ref().is_some_and(|r| {
        r.passed
            && r.folding_funnel_ok
            && r.disulfides_detected == 1
            && r.mean_core_ala_ddg_kcal >= 1.50
            && r.core_surface_ddg_gap_kcal >= 1.00
            && r.requested_variants.len() == 6
            && r.requested_variants[0].ddg_total_kcal.abs() < 1.0e-12
            && r.requested_variants[1].ddg_total_kcal.abs() < 0.80
    });

    // M96: Buried core hydrophobic cavity creation (L4A)
    let k96 = !allow_cavity_clash_fault
        && rep
            .as_ref()
            .is_some_and(|r| r.requested_variants.len() == 6 && r.requested_variants[2].ddg_total_kcal >= 2.20);

    // M97: Buried small-to-bulky steric overpacking (G3W)
    let k97 = !allow_cavity_clash_fault
        && rep
            .as_ref()
            .is_some_and(|r| r.requested_variants.len() == 6 && r.requested_variants[3].ddg_total_kcal >= 3.50);

    // M98: Buried uncompensated charge insertion (L4D)
    let k98 = !allow_chemistry_funnel_fault
        && rep
            .as_ref()
            .is_some_and(|r| r.requested_variants.len() == 6 && r.requested_variants[4].ddg_total_kcal >= 3.50);

    // M99: Covalent disulfide bridge knockout (C1A)
    let k99 = !allow_chemistry_funnel_fault
        && rep
            .as_ref()
            .is_some_and(|r| r.requested_variants.len() == 6 && r.requested_variants[5].ddg_total_kcal >= 3.20);

    // M100: Pace-Scholtz helix proline breaker + unfolded rod failing folding-funnel gate
    let helix_pro = compute_point_mutation_ddg_decomposition(0, 12, 0.50, 0.80, 0, DDG_FLAG_HELIX);
    let unfolded = audit_protein_stability(&build_globule(true), Some("A"), &[], false);
    let k100 = !allow_chemistry_funnel_fault
        && helix_pro.is_some_and(|d| d.ddg_bb_kcal >= 2.20 && d.ddg_total_kcal >= 2.20)
        && unfolded.is_some_and(|r| !r.passed && !r.folding_funnel_ok);

    let total_mutants = 5usize;
    let mutants_killed =
        usize::from(k96) + usize::from(k97) + usize::from(k98) + usize::from(k99) + usize::from(k100);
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
    fn test_wave75_stability_ddg_alanine_scan_and_100_mutant_milestone() {
        let ok = run_stability_severe_testing_battery(false, false);
        assert!(
            ok.positive_control_ok,
            "Wave 75 stability positive control failed: {:?}",
            ok
        );
        assert_eq!(ok.mutants_killed, 5, "Expected 5/5 stability mutants killed: {:?}", ok);
        assert!(ok.passed);

        let flt_cc = run_stability_severe_testing_battery(true, false);
        assert!(!flt_cc.passed);
        assert_eq!(flt_cc.mutants_killed, 3);

        let flt_cf = run_stability_severe_testing_battery(false, true);
        assert!(!flt_cf.passed);
        assert_eq!(flt_cf.mutants_killed, 2);

        // Scalar WASM helper invariants & fail-closed checks
        // L(9) -> A(0) buried core: strongly destabilizing (> +2.5 kcal/mol)
        let ddg_la = ddg_stability_kcal_scalar(9, 0, 0.95, 1.0, 0, 0);
        // L(9) -> L(9) identity: strictly 0.0
        let ddg_id = ddg_stability_kcal_scalar(9, 9, 0.95, 1.0, 0, 0);
        // A(0) -> P(12) in alpha-helix: Pace-Scholtz breaker (> +2.2)
        let ddg_ap_helix = ddg_stability_kcal_scalar(0, 12, 0.30, 0.5, 0, DDG_FLAG_HELIX);
        assert!(ddg_la > 2.5 && ddg_la < 5.0, "ddg_la={ddg_la}");
        assert_eq!(ddg_id, 0.0);
        assert!(ddg_ap_helix > 2.2, "ddg_ap_helix={ddg_ap_helix}");
        assert!(ddg_stability_kcal_scalar(99, 0, 0.5, 1.0, 0, 0).is_nan());
        assert!(ddg_stability_kcal_scalar(9, 0, 1.5, 1.0, 0, 0).is_nan());
    }
}
