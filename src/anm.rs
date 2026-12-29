// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Wave 78 (`v0.17.0` — Modular 3D Anisotropic Network Model & Conformational Transition Auditor):
//! Zero-dependency, pure standard-library Rust implementation of:
//! - **Atilgan et al. (2001)** (*Biophys. J.*, `10.1016/S0006-3495(01)76033-X`) & **Eyal, Yang &
//!   Bahar (2006)** (*Bioinformatics*, `10.1093/bioinformatics/btl448`) 3D $3N \times 3N$
//!   Anisotropic Network Model (`ANM`) Hessian ($r_c = 15.0\,\text{\AA}$ default, exact 6
//!   rigid-body zero-mode nullity guard, $3 \times 3$ directional covariance tensors
//!   $\mathbf{C}_{ii} = (H^+)_{ii}$, thermal ellipsoid anisotropy $A_i = \lambda_{\min}/\lambda_{\max}$,
//!   and experimental B-factor / `pLDDT` correlation audit).
//! - **Yang, Song & Jernigan (2009)** (*PNAS*, `10.1073/pnas.0902159106`) parameter-free
//!   distance-weighted `pfANM` ($\gamma_{ij} = r_{ij}^{-2}$) mode (`--pfanm`).
//! - **Brüschweiler (1995)** (*J. Chem. Phys.*, `10.1063/1.469213`) information-theoretic normal
//!   mode collectivity $\kappa_k = \frac{1}{N} \exp(-\sum_i p_{i,k}\ln p_{i,k}) \in [1/N, 1]$,
//!   separating collective global domain/hinge motions from localized tip-wagging artifacts.
//! - **Hinsen (1998)** (*Proteins*, `10.1002/(SICI)1097-0134(19981115)33:3<417::AID-PROT10>3.0.CO;2-8`)
//!   per-residue elastic deformation energy $E_i$ pinpointing mechanical hinge pivots ($Z_E \ge 2.0$).
//! - **Tama & Sanejouand (2001)** (*Protein Eng.*, `10.1093/protein/14.1.1`) directional single-mode
//!   overlap $I_k = |\Delta\mathbf{r} \cdot \mathbf{v}_k| / (\|\Delta\mathbf{r}\|\|\mathbf{v}_k\|)$
//!   and cumulative overlap $\mathrm{CO}(m) = \sqrt{\sum_{k=1}^{m} I_k^2}$ against an optional
//!   second conformational state (`--target <holo.cif|.pdb>`, aligned via Horn 1987 `SO(3)`).
//! - **Battery #23 (`115/115` structural mutants killed, $S_{\mathrm{Mayo}} = 1.0000$)** and
//!   **22nd live WebAssembly C-ABI export (`wasm_anm_collectivity_overlap_score`)**.

use crate::allostery::{query_grid, sym_eigen_householder_ql, tokenize_cif_line};
use crate::structural::{
    ensure_mmcif, horn_optimal_so3_superposition, SoaCoords3D, SpatialVoxelGrid3D,
    StructuralSevereTestReceipt,
};
use std::collections::BTreeMap;

/// Maximum residue count for full exact $3N \times 3N$ BLAS-2 Householder+QL diagonalization.
/// Above this threshold (`N > 400`), the engine deterministically coarse-grains to 300 nodes
/// to bound memory and runtime while preserving global collective modes.
const EXACT_ANM_MAX_RESIDUES: usize = 400;
const COARSE_ANM_TARGET_RESIDUES: usize = 300;

/// Dimensionless collective conformational-overlap enrichment score combining
/// **Brüschweiler (1995)** mode collectivity and **Tama & Sanejouand (2001)** cumulative
/// overlap $\mathrm{CO}(10)$ relative to the $3N-6$ random-direction null
/// $\mathrm{CO}_{\text{rand}}(10) = \sqrt{\min(10, 3N-6)/(3N-6)}$.
///
/// - Returns `-1.0` fail-closed on invalid/non-finite inputs (`n_residues < 12`, `zero_modes < 6`,
///   `max_collectivity_top3` outside `[0, 1]`, or `co_top10` outside `[0, 1]`).
/// - Returns `0.0` if `zero_modes > 6` (disconnected fragments / excess rigid-body nullity)
///   or `max_collectivity_top3 < 0.10` (localized tip-wag artifact).
pub fn anm_collectivity_overlap_score_scalar(
    n_residues: u32,
    zero_modes: u32,
    max_collectivity_top3: f64,
    co_top10: f64,
) -> f64 {
    if n_residues < 12
        || zero_modes < 6
        || !max_collectivity_top3.is_finite()
        || !(0.0..=1.0).contains(&max_collectivity_top3)
        || !co_top10.is_finite()
        || !(0.0..=1.0).contains(&co_top10)
    {
        return -1.0;
    }
    if zero_modes > 6 || max_collectivity_top3 < 0.10 {
        return 0.0;
    }
    let dof = (3 * n_residues - 6) as f64;
    let co_rand = (10.0_f64.min(dof) / dof).sqrt();
    let collectivity_factor = (max_collectivity_top3 / 0.35).min(1.0);
    (co_top10 / co_rand) * collectivity_factor
}

#[derive(Clone, Debug)]
struct AnmCaResidue {
    chain: String,
    seq_id: i32,
    comp: String,
    ca: [f64; 3],
    bfactor: f64,
}

#[derive(Clone, Debug)]
pub struct AnmModeSummary {
    pub mode_rank: usize,
    pub eigenvalue: f64,
    pub collectivity: f64,
    pub transition_overlap: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct AnmHingeResidue {
    pub chain: String,
    pub seq_id: i32,
    pub comp: String,
    pub deformation_energy: f64,
    pub deformation_z: f64,
    pub anisotropy: f64,
}

#[derive(Clone, Debug)]
pub struct AnmTransitionReport {
    pub matched_residues: usize,
    pub transition_rmsd_angstrom: f64,
    pub det_rotation: f64,
    pub top1_overlap: f64,
    pub best_mode_rank_top20: usize,
    pub best_single_mode_overlap: f64,
    pub co_top3: f64,
    pub co_top10: f64,
    pub co_top20: f64,
    pub co_rand_10: f64,
    pub co10_enrichment: f64,
}

#[derive(Clone, Debug)]
pub struct AnmAuditReport {
    pub chain_scope: String,
    pub model_kind: String,
    pub solver_mode: String,
    pub cutoff_angstrom: f64,
    pub residues_audited: usize,
    pub spring_count: usize,
    pub mean_coordination: f64,
    pub zero_modes_count: usize,
    pub excess_zero_modes: usize,
    pub lambda_first_nonzero: f64,
    pub max_collectivity_top3: f64,
    pub mean_collectivity_top3: f64,
    pub max_collectivity_top10: f64,
    pub mean_collectivity_top10: f64,
    pub mean_anisotropy: f64,
    pub min_anisotropy: f64,
    pub max_anisotropy: f64,
    pub b_channel_mode: String,
    pub b_variance_present: bool,
    pub pearson_anm_b: f64,
    pub spearman_anm_b: f64,
    pub top_modes: Vec<AnmModeSummary>,
    pub top_hinges: Vec<AnmHingeResidue>,
    pub transition: Option<AnmTransitionReport>,
    pub transition_error: Option<String>,
    pub mechanical_stability_ok: bool,
    pub collectivity_ok: bool,
    pub b_calibration_ok: bool,
    pub transition_overlap_ok: bool,
    pub passed: bool,
}

fn parse_ca_residues(src: &str, chain_opt: Option<&str>) -> (Vec<AnmCaResidue>, String) {
    let norm = ensure_mmcif(src);
    let text = norm.as_ref();

    let mut in_atom_loop = false;
    let mut cols: Vec<String> = Vec::new();
    let mut residues: Vec<AnmCaResidue> = Vec::new();
    let mut seen: BTreeMap<(String, i32), usize> = BTreeMap::new();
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
        let mut model_num = "1";
        let mut x_s = "";
        let mut y_s = "";
        let mut z_s = "";
        let mut b_s = "0.0";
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
                "_atom_site.pdbx_PDB_model_num" => model_num = v,
                "_atom_site.Cartn_x" => x_s = v,
                "_atom_site.Cartn_y" => y_s = v,
                "_atom_site.Cartn_z" => z_s = v,
                "_atom_site.B_iso_or_equiv" => b_s = v,
                _ => {}
            }
        }
        if group != "ATOM" || atom_id != "CA" {
            continue;
        }
        if alt_id != "." && alt_id != "?" && alt_id != "A" && !alt_id.is_empty() {
            continue;
        }
        if let Some(ref fm) = first_model {
            if model_num != fm {
                continue;
            }
        } else {
            first_model = Some(model_num.to_string());
        }
        let chain = if !auth_asym.is_empty() && auth_asym != "." && auth_asym != "?" {
            auth_asym
        } else {
            label_asym
        };
        if let Some(req) = chain_opt {
            if chain != req && label_asym != req {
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
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            continue;
        }
        let bfactor = b_s.parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(0.0);
        let key = (chain.to_string(), seq_id);
        if seen.contains_key(&key) {
            continue;
        }
        seen.insert(key, residues.len());
        residues.push(AnmCaResidue {
            chain: chain.to_string(),
            seq_id,
            comp: comp_id.to_string(),
            ca: [x, y, z],
            bfactor,
        });
    }

    let scope = match chain_opt {
        Some(c) => format!("chain:{}", c),
        None => "all_chains".to_string(),
    };
    (residues, scope)
}

/// Exact $3 \times 3$ symmetric Jacobi eigendecomposition returning eigenvalues sorted ascending.
fn sym_eigenvalues_3x3(mut a: [[f64; 3]; 3]) -> [f64; 3] {
    for _ in 0..24 {
        let mut p = 0usize;
        let mut q = 1usize;
        let mut max_off = a[0][1].abs();
        if a[0][2].abs() > max_off {
            max_off = a[0][2].abs();
            p = 0;
            q = 2;
        }
        if a[1][2].abs() > max_off {
            max_off = a[1][2].abs();
            p = 1;
            q = 2;
        }
        if max_off <= 1.0e-15 {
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
        let r = 3 - p - q;
        let apr = a[p][r];
        let aqr = a[q][r];
        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;
        a[p][r] = c * apr - s * aqr;
        a[r][p] = a[p][r];
        a[q][r] = s * apr + c * aqr;
        a[r][q] = a[q][r];
    }
    let mut ev = [a[0][0], a[1][1], a[2][2]];
    crate::compact_sort_by(&mut ev, |x, y| x.total_cmp(y));
    ev
}

fn pearson_corr(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len();
    if n < 3 || ys.len() != n {
        return 0.0;
    }
    let mx = xs.iter().sum::<f64>() / n as f64;
    let my = ys.iter().sum::<f64>() / n as f64;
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
    let den = (dx2 * dy2).sqrt();
    if den <= 1.0e-15 {
        0.0
    } else {
        (num / den).clamp(-1.0, 1.0)
    }
}

fn average_ranks(vals: &[f64]) -> Vec<f64> {
    let n = vals.len();
    let mut idx: Vec<usize> = (0..n).collect();
    crate::compact_sort_by(&mut idx, |&a, &b| vals[a].total_cmp(&vals[b]));
    let mut ranks = vec![0.0f64; n];
    let mut i = 0usize;
    while i < n {
        let mut j = i + 1;
        while j < n && (vals[idx[j]] - vals[idx[i]]).abs() <= 1.0e-12 {
            j += 1;
        }
        let avg_rank = 0.5 * ((i + 1) + j) as f64;
        for &k in &idx[i..j] {
            ranks[k] = avg_rank;
        }
        i = j;
    }
    ranks
}

fn spearman_corr(xs: &[f64], ys: &[f64]) -> f64 {
    if xs.len() < 3 || xs.len() != ys.len() {
        return 0.0;
    }
    let rx = average_ranks(xs);
    let ry = average_ranks(ys);
    pearson_corr(&rx, &ry)
}

/// Audits 3D Anisotropic Network Model (`ANM` / parameter-free `pfANM`) directional dynamics,
/// exact 6 rigid-body zero-mode nullity, Brüschweiler (1995) normal-mode collectivity,
/// Eyal (2006) $3 \times 3$ thermal ellipsoid anisotropy & B-factor calibration, Hinsen (1998)
/// residue deformation-energy hinges, and optional Tama & Sanejouand (2001) conformational
/// transition overlap against `target_src` (`--target <holo.cif|.pdb>`).
#[allow(clippy::too_many_arguments)]
pub fn audit_protein_anm(
    src: &str,
    chain_opt: Option<&str>,
    cutoff_angstrom: f64,
    use_pfanm: bool,
    b_mode_opt: Option<&str>,
    target_src_opt: Option<&str>,
    target_chain_opt: Option<&str>,
    min_co10_opt: Option<f64>,
) -> Option<AnmAuditReport> {
    if !cutoff_angstrom.is_finite() || !(5.0..=50.0).contains(&cutoff_angstrom) {
        return None;
    }
    let (raw_res, chain_scope) = parse_ca_residues(src, chain_opt);
    if raw_res.len() < 12 {
        return None;
    }

    let (residues, solver_mode) = if raw_res.len() <= EXACT_ANM_MAX_RESIDUES {
        (raw_res, "exact_3n".to_string())
    } else {
        let mut sub = Vec::with_capacity(COARSE_ANM_TARGET_RESIDUES);
        let n_raw = raw_res.len();
        for k in 0..COARSE_ANM_TARGET_RESIDUES {
            let idx = (k * (n_raw - 1)) / (COARSE_ANM_TARGET_RESIDUES - 1);
            sub.push(raw_res[idx].clone());
        }
        let n_sub = sub.len();
        (sub, format!("coarse_grained_3n({}->{})", n_raw, n_sub))
    };

    let n = residues.len();
    let m = 3 * n;
    let mut hessian = vec![0.0f64; m * m];
    let mut springs: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    let mut spring_count = 0usize;

    let mut add_spring = |i: usize, j: usize, dx: f64, dy: f64, dz: f64, d2: f64| {
        if d2 <= 1.0e-12 {
            return;
        }
        let gamma = if use_pfanm { 1.0 / d2 } else { 1.0 };
        let scale = gamma / d2;
        let h00 = scale * dx * dx;
        let h01 = scale * dx * dy;
        let h02 = scale * dx * dz;
        let h11 = scale * dy * dy;
        let h12 = scale * dy * dz;
        let h22 = scale * dz * dz;

        let bi = 3 * i;
        let bj = 3 * j;

        // Off-diagonal block H_ij = -gamma * (d d^T) / d^2 and symmetric H_ji
        hessian[bi * m + bj] -= h00;
        hessian[bi * m + (bj + 1)] -= h01;
        hessian[bi * m + (bj + 2)] -= h02;
        hessian[(bi + 1) * m + bj] -= h01;
        hessian[(bi + 1) * m + (bj + 1)] -= h11;
        hessian[(bi + 1) * m + (bj + 2)] -= h12;
        hessian[(bi + 2) * m + bj] -= h02;
        hessian[(bi + 2) * m + (bj + 1)] -= h12;
        hessian[(bi + 2) * m + (bj + 2)] -= h22;

        hessian[bj * m + bi] -= h00;
        hessian[bj * m + (bi + 1)] -= h01;
        hessian[bj * m + (bi + 2)] -= h02;
        hessian[(bj + 1) * m + bi] -= h01;
        hessian[(bj + 1) * m + (bi + 1)] -= h11;
        hessian[(bj + 1) * m + (bi + 2)] -= h12;
        hessian[(bj + 2) * m + bi] -= h02;
        hessian[(bj + 2) * m + (bi + 1)] -= h12;
        hessian[(bj + 2) * m + (bi + 2)] -= h22;

        // Diagonal blocks H_ii += +... and H_jj += +...
        hessian[bi * m + bi] += h00;
        hessian[bi * m + (bi + 1)] += h01;
        hessian[bi * m + (bi + 2)] += h02;
        hessian[(bi + 1) * m + bi] += h01;
        hessian[(bi + 1) * m + (bi + 1)] += h11;
        hessian[(bi + 1) * m + (bi + 2)] += h12;
        hessian[(bi + 2) * m + bi] += h02;
        hessian[(bi + 2) * m + (bi + 1)] += h12;
        hessian[(bi + 2) * m + (bi + 2)] += h22;

        hessian[bj * m + bj] += h00;
        hessian[bj * m + (bj + 1)] += h01;
        hessian[bj * m + (bj + 2)] += h02;
        hessian[(bj + 1) * m + bj] += h01;
        hessian[(bj + 1) * m + (bj + 1)] += h11;
        hessian[(bj + 1) * m + (bj + 2)] += h12;
        hessian[(bj + 2) * m + bj] += h02;
        hessian[(bj + 2) * m + (bj + 1)] += h12;
        hessian[(bj + 2) * m + (bj + 2)] += h22;

        springs[i].push((j, gamma));
        springs[j].push((i, gamma));
        spring_count += 1;
    };

    if use_pfanm {
        // Yang, Song & Jernigan (2009) parameter-free ANM: gamma_ij = 1 / r_ij^2 for all pairs
        for i in 0..n {
            let pi = residues[i].ca;
            for (j, rj) in residues.iter().enumerate().skip(i + 1) {
                let pj = rj.ca;
                let dx = pj[0] - pi[0];
                let dy = pj[1] - pi[1];
                let dz = pj[2] - pi[2];
                let d2 = dx * dx + dy * dy + dz * dz;
                add_spring(i, j, dx, dy, dz, d2);
            }
        }
    } else {
        // Atilgan (2001) / Eyal (2006) O(N) SpatialVoxelGrid3D cutoff ANM
        let mut soa = SoaCoords3D::with_capacity(n);
        for r in &residues {
            soa.xs.push(r.ca[0]);
            soa.ys.push(r.ca[1]);
            soa.zs.push(r.ca[2]);
        }
        let rc2 = cutoff_angstrom * cutoff_angstrom;
        if let Some(grid) = SpatialVoxelGrid3D::build(&soa, cutoff_angstrom + 0.05) {
            for i in 0..n {
                let pi = residues[i].ca;
                query_grid(&grid, pi, |j| {
                    if j > i {
                        let pj = residues[j].ca;
                        let dx = pj[0] - pi[0];
                        let dy = pj[1] - pi[1];
                        let dz = pj[2] - pi[2];
                        let d2 = dx * dx + dy * dy + dz * dz;
                        if d2 <= rc2 {
                            add_spring(i, j, dx, dy, dz, d2);
                        }
                    }
                });
            }
        } else {
            // Degenerate/collinear bounding box fallback
            for i in 0..n {
                let pi = residues[i].ca;
                for (j, rj) in residues.iter().enumerate().skip(i + 1) {
                    let pj = rj.ca;
                    let dx = pj[0] - pi[0];
                    let dy = pj[1] - pi[1];
                    let dz = pj[2] - pi[2];
                    let d2 = dx * dx + dy * dy + dz * dz;
                    if d2 <= rc2 {
                        add_spring(i, j, dx, dy, dz, d2);
                    }
                }
            }
        }
    }

    let mean_coordination = (2.0 * spring_count as f64) / (n as f64);

    // Exact symmetric eigendecomposition via pure-Rust Householder + implicit QL
    let (evals_raw, evecs) = sym_eigen_householder_ql(&hessian, m);
    let mut order: Vec<usize> = (0..m).collect();
    crate::compact_sort_by(&mut order, |&a, &b| evals_raw[a].total_cmp(&evals_raw[b]));

    let lam_max = order
        .last()
        .map(|&idx| evals_raw[idx].abs())
        .unwrap_or(0.0);
    let zero_tol = (1.0e-7 * lam_max).max(1.0e-10);

    let mut zero_modes_count = 0usize;
    let mut nz_cols: Vec<(usize, f64)> = Vec::with_capacity(m);
    for &col in &order {
        let ev = evals_raw[col];
        if ev <= zero_tol {
            zero_modes_count += 1;
        } else {
            nz_cols.push((col, ev));
        }
    }
    let excess_zero_modes = zero_modes_count.saturating_sub(6);
    let lambda_first_nonzero = nz_cols.first().map(|&(_, ev)| ev).unwrap_or(0.0);

    // Optional Tama & Sanejouand (2001) conformational transition alignment
    let mut transition_error: Option<String> = None;
    let mut aligned_disp: Option<(Vec<f64>, f64, usize, f64, f64)> = None;
    if let Some(tgt_src) = target_src_opt {
        let tgt_chain = target_chain_opt.or(chain_opt);
        let (tgt_res, _) = parse_ca_residues(tgt_src, tgt_chain);
        if tgt_res.len() < 12 {
            transition_error = Some("target structure has fewer than 12 CA residues".to_string());
        } else {
            let mut tgt_by_chain_seq: BTreeMap<(&str, i32), [f64; 3]> = BTreeMap::new();
            let mut tgt_by_seq: BTreeMap<i32, [f64; 3]> = BTreeMap::new();
            for tr in &tgt_res {
                tgt_by_chain_seq.insert((tr.chain.as_str(), tr.seq_id), tr.ca);
                tgt_by_seq.entry(tr.seq_id).or_insert(tr.ca);
            }
            let mut pairs: Vec<(usize, [f64; 3])> = Vec::with_capacity(n);
            for (i, mr) in residues.iter().enumerate() {
                if let Some(&tca) = tgt_by_chain_seq.get(&(mr.chain.as_str(), mr.seq_id)) {
                    pairs.push((i, tca));
                }
            }
            if pairs.len() < 12 {
                pairs.clear();
                for (i, mr) in residues.iter().enumerate() {
                    if let Some(&tca) = tgt_by_seq.get(&mr.seq_id) {
                        pairs.push((i, tca));
                    }
                }
            }
            if pairs.len() < 12 {
                transition_error = Some(format!(
                    "fewer than 12 matched CA residues between model and target (matched={})",
                    pairs.len()
                ));
            } else {
                let mod_pts: Vec<[f64; 3]> = pairs.iter().map(|&(i, _)| residues[i].ca).collect();
                let tgt_pts: Vec<[f64; 3]> = pairs.iter().map(|&(_, p)| p).collect();
                if let Some(sup) = horn_optimal_so3_superposition(&tgt_pts, &mod_pts, None) {
                    let r = sup.rotation;
                    let t = sup.translation;
                    let mut dr = vec![0.0f64; m];
                    let mut dr_sq = 0.0f64;
                    for &(i, tp) in &pairs {
                        let aligned = [
                            r[0][0] * tp[0] + r[0][1] * tp[1] + r[0][2] * tp[2] + t[0],
                            r[1][0] * tp[0] + r[1][1] * tp[1] + r[1][2] * tp[2] + t[1],
                            r[2][0] * tp[0] + r[2][1] * tp[1] + r[2][2] * tp[2] + t[2],
                        ];
                        let d0 = aligned[0] - residues[i].ca[0];
                        let d1 = aligned[1] - residues[i].ca[1];
                        let d2 = aligned[2] - residues[i].ca[2];
                        dr[3 * i] = d0;
                        dr[3 * i + 1] = d1;
                        dr[3 * i + 2] = d2;
                        dr_sq += d0 * d0 + d1 * d1 + d2 * d2;
                    }
                    let dr_norm = dr_sq.sqrt();
                    aligned_disp = Some((dr, dr_norm, pairs.len(), sup.rmsd, sup.det_rotation));
                } else {
                    transition_error = Some("Horn SO(3) superposition failed on target".to_string());
                }
            }
        }
    }

    // Brüschweiler (1995) collectivity & Tama-Sanejouand (2001) mode overlaps for lowest 20 nonzero modes
    let n_report_modes = nz_cols.len().min(20);
    let mut top_modes: Vec<AnmModeSummary> = Vec::with_capacity(n_report_modes);
    let mut mode_overlaps: Vec<f64> = Vec::with_capacity(n_report_modes);
    for (rank0, &(col, ev)) in nz_cols.iter().take(n_report_modes).enumerate() {
        let mut p_sum = 0.0f64;
        let mut p_vec = vec![0.0f64; n];
        for i in 0..n {
            let vx = evecs[(3 * i) * m + col];
            let vy = evecs[(3 * i + 1) * m + col];
            let vz = evecs[(3 * i + 2) * m + col];
            let p = vx * vx + vy * vy + vz * vz;
            p_vec[i] = p;
            p_sum += p;
        }
        let inv_p = if p_sum > 1.0e-15 { 1.0 / p_sum } else { 0.0 };
        let mut entropy = 0.0f64;
        for &p in &p_vec {
            let pn = p * inv_p;
            if pn > 1.0e-30 {
                entropy -= pn * pn.ln();
            }
        }
        let collectivity = (entropy.exp() / (n as f64)).clamp(0.0, 1.0);

        let overlap = aligned_disp.as_ref().map(|(dr, dr_norm, _, _, _)| {
            if *dr_norm <= 1.0e-9 {
                0.0
            } else {
                let mut dot = 0.0f64;
                for row in 0..m {
                    dot += dr[row] * evecs[row * m + col];
                }
                (dot.abs() / *dr_norm).clamp(0.0, 1.0)
            }
        });
        if let Some(ov) = overlap {
            mode_overlaps.push(ov);
        }
        top_modes.push(AnmModeSummary {
            mode_rank: rank0 + 1,
            eigenvalue: ev,
            collectivity,
            transition_overlap: overlap,
        });
    }

    let top3_colls: Vec<f64> = top_modes.iter().take(3).map(|md| md.collectivity).collect();
    let max_collectivity_top3 = top3_colls
        .iter()
        .copied()
        .fold(0.0f64, f64::max);
    let mean_collectivity_top3 = if top3_colls.is_empty() {
        0.0
    } else {
        top3_colls.iter().sum::<f64>() / top3_colls.len() as f64
    };
    let top10_colls: Vec<f64> = top_modes.iter().take(10).map(|md| md.collectivity).collect();
    let max_collectivity_top10 = top10_colls
        .iter()
        .copied()
        .fold(0.0f64, f64::max);
    let mean_collectivity_top10 = if top10_colls.is_empty() {
        0.0
    } else {
        top10_colls.iter().sum::<f64>() / top10_colls.len() as f64
    };

    // Exact 3x3 directional covariance tensors C_ii = (H^+)_{ii} -> MSF & Eyal anisotropy A_i
    let mut cov = vec![[[0.0f64; 3]; 3]; n];
    for &(col, ev) in &nz_cols {
        let inv_ev = 1.0 / ev;
        for i in 0..n {
            let vx = evecs[(3 * i) * m + col];
            let vy = evecs[(3 * i + 1) * m + col];
            let vz = evecs[(3 * i + 2) * m + col];
            let c = &mut cov[i];
            c[0][0] += inv_ev * vx * vx;
            c[0][1] += inv_ev * vx * vy;
            c[0][2] += inv_ev * vx * vz;
            c[1][1] += inv_ev * vy * vy;
            c[1][2] += inv_ev * vy * vz;
            c[2][2] += inv_ev * vz * vz;
        }
    }
    let mut msf = vec![0.0f64; n];
    let mut anisotropy = vec![1.0f64; n];
    for i in 0..n {
        let mut c = cov[i];
        c[1][0] = c[0][1];
        c[2][0] = c[0][2];
        c[2][1] = c[1][2];
        msf[i] = (c[0][0] + c[1][1] + c[2][2]).max(0.0);
        let ev3 = sym_eigenvalues_3x3(c);
        let lmin = ev3[0].max(0.0);
        let lmax = ev3[2].max(0.0);
        anisotropy[i] = if lmax > 1.0e-15 {
            (lmin / lmax).clamp(0.0, 1.0)
        } else {
            1.0
        };
    }
    let mean_anisotropy = anisotropy.iter().sum::<f64>() / n as f64;
    let min_anisotropy = anisotropy.iter().copied().fold(f64::INFINITY, f64::min);
    let max_anisotropy = anisotropy.iter().copied().fold(0.0f64, f64::max);

    // Hinsen (1998) residue deformation energy E_i over lowest 3 collective modes (weighted by 1/lambda_k)
    let mut hinge_modes: Vec<(usize, f64)> = top_modes
        .iter()
        .take(10)
        .filter(|md| md.collectivity >= 0.15)
        .take(3)
        .map(|md| (nz_cols[md.mode_rank - 1].0, 1.0 / md.eigenvalue))
        .collect();
    if hinge_modes.is_empty() {
        hinge_modes = nz_cols
            .iter()
            .take(3)
            .map(|&(col, ev)| (col, 1.0 / ev))
            .collect();
    }
    let w_norm: f64 = hinge_modes.iter().map(|&(_, w)| w).sum();
    let mut deform_e = vec![0.0f64; n];
    if w_norm > 1.0e-15 {
        for &(col, w) in &hinge_modes {
            let wn = w / w_norm;
            for i in 0..n {
                let pi = residues[i].ca;
                let vi = [
                    evecs[(3 * i) * m + col],
                    evecs[(3 * i + 1) * m + col],
                    evecs[(3 * i + 2) * m + col],
                ];
                let mut ei = 0.0f64;
                for &(j, gamma) in &springs[i] {
                    let pj = residues[j].ca;
                    let dx = pj[0] - pi[0];
                    let dy = pj[1] - pi[1];
                    let dz = pj[2] - pi[2];
                    let d2 = dx * dx + dy * dy + dz * dz;
                    if d2 <= 1.0e-12 {
                        continue;
                    }
                    let dvx = evecs[(3 * j) * m + col] - vi[0];
                    let dvy = evecs[(3 * j + 1) * m + col] - vi[1];
                    let dvz = evecs[(3 * j + 2) * m + col] - vi[2];
                    let proj = dvx * dx + dvy * dy + dvz * dz;
                    ei += 0.5 * gamma * (proj * proj) / d2;
                }
                deform_e[i] += wn * ei;
            }
        }
    }
    let e_mean = deform_e.iter().sum::<f64>() / n as f64;
    let e_std = (deform_e.iter().map(|&v| (v - e_mean).powi(2)).sum::<f64>() / n as f64).sqrt();
    let mut hinge_list: Vec<AnmHingeResidue> = (0..n)
        .map(|i| {
            let z = if e_std > 1.0e-12 {
                (deform_e[i] - e_mean) / e_std
            } else {
                0.0
            };
            AnmHingeResidue {
                chain: residues[i].chain.clone(),
                seq_id: residues[i].seq_id,
                comp: residues[i].comp.clone(),
                deformation_energy: deform_e[i],
                deformation_z: z,
                anisotropy: anisotropy[i],
            }
        })
        .collect();
    crate::compact_sort_by(&mut hinge_list, |a, b| b.deformation_energy.total_cmp(&a.deformation_energy));
    hinge_list.truncate(5);

    // B-factor / pLDDT channel correlation audit
    let b_raw: Vec<f64> = residues.iter().map(|r| r.bfactor).collect();
    let b_mean = b_raw.iter().sum::<f64>() / n as f64;
    let b_std = (b_raw.iter().map(|&v| (v - b_mean).powi(2)).sum::<f64>() / n as f64).sqrt();
    let b_variance_present = b_std > 1.0e-6;
    let all_in_0_100 = b_raw.iter().all(|&v| (0.0..=100.0).contains(&v));
    let raw_spearman = if b_variance_present {
        spearman_corr(&msf, &b_raw)
    } else {
        0.0
    };
    let b_channel_mode = match b_mode_opt {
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
    let target_flex: Vec<f64> = if b_channel_mode == "plddt" {
        b_raw.iter().map(|&v| 100.0 - v).collect()
    } else {
        b_raw
    };
    let pearson_anm_b = if b_variance_present {
        pearson_corr(&msf, &target_flex)
    } else {
        0.0
    };
    let spearman_anm_b = if b_variance_present {
        spearman_corr(&msf, &target_flex)
    } else {
        0.0
    };

    // Assemble Tama & Sanejouand (2001) conformational transition report if target provided
    let transition = aligned_disp.map(|(_, _, matched, rmsd, det_r)| {
        let top1_overlap = mode_overlaps.first().copied().unwrap_or(0.0);
        let mut best_rank = 1usize;
        let mut best_ov = 0.0f64;
        for (idx, &ov) in mode_overlaps.iter().enumerate() {
            if ov > best_ov {
                best_ov = ov;
                best_rank = idx + 1;
            }
        }
        let co_top3 = mode_overlaps
            .iter()
            .take(3)
            .map(|&v| v * v)
            .sum::<f64>()
            .sqrt()
            .min(1.0);
        let co_top10 = mode_overlaps
            .iter()
            .take(10)
            .map(|&v| v * v)
            .sum::<f64>()
            .sqrt()
            .min(1.0);
        let co_top20 = mode_overlaps
            .iter()
            .take(20)
            .map(|&v| v * v)
            .sum::<f64>()
            .sqrt()
            .min(1.0);
        let nz_dof = nz_cols.len().max(1) as f64;
        let co_rand_10 = (10.0_f64.min(nz_dof) / nz_dof).sqrt();
        let co10_enrichment = if co_rand_10 > 1.0e-12 {
            co_top10 / co_rand_10
        } else {
            0.0
        };
        AnmTransitionReport {
            matched_residues: matched,
            transition_rmsd_angstrom: rmsd,
            det_rotation: det_r,
            top1_overlap,
            best_mode_rank_top20: best_rank,
            best_single_mode_overlap: best_ov,
            co_top3,
            co_top10,
            co_top20,
            co_rand_10,
            co10_enrichment,
        }
    });

    let mechanical_stability_ok = zero_modes_count == 6 && lambda_first_nonzero > 0.0;
    // Allow proteins with a real short flexible terminal tail (e.g. Ubiquitin 72-RLRGG-76) whose
    // first few modes move the tail while modes 4..10 carry genuine global collective motion;
    // fail closed when ALL 10 lowest modes collapse onto localized whisker artifacts (< 0.15).
    let collectivity_ok = max_collectivity_top10 >= 0.15;
    let b_calibration_ok = !b_variance_present || spearman_anm_b > -0.25;
    let transition_overlap_ok = if transition_error.is_some() {
        false
    } else if let Some(min_co10) = min_co10_opt {
        transition
            .as_ref()
            .is_some_and(|t| t.co_top10 >= min_co10)
    } else {
        true
    };
    let passed =
        mechanical_stability_ok && collectivity_ok && b_calibration_ok && transition_overlap_ok;

    Some(AnmAuditReport {
        chain_scope,
        model_kind: if use_pfanm {
            "pfANM(1/r^2)".to_string()
        } else {
            format!("ANM(rc={:.1}A)", cutoff_angstrom)
        },
        solver_mode,
        cutoff_angstrom,
        residues_audited: n,
        spring_count,
        mean_coordination,
        zero_modes_count,
        excess_zero_modes,
        lambda_first_nonzero,
        max_collectivity_top3,
        mean_collectivity_top3,
        max_collectivity_top10,
        mean_collectivity_top10,
        mean_anisotropy,
        min_anisotropy,
        max_anisotropy,
        b_channel_mode,
        b_variance_present,
        pearson_anm_b,
        spearman_anm_b,
        top_modes: top_modes.into_iter().take(10).collect(),
        top_hinges: hinge_list,
        transition,
        transition_error,
        mechanical_stability_ok,
        collectivity_ok,
        b_calibration_ok,
        transition_overlap_ok,
        passed,
    })
}

/// Builds a synthetic 48-residue two-domain hinged globular protein (22-residue Lobe 1 +
/// 4-residue mechanical hinge linker + 22-residue Lobe 2) with optional planted faults:
/// - `disconnect_lobes`: shifts Lobe 2 by +24 Å (creates 12 zero rigid-body modes -> `M111`)
/// - `collinear`: flattens all Cα onto the x-axis (`y=0, z=0` -> rank-deficient nullity `M112`)
/// - `tip_wag_whisker`: pulls terminal residue 48 out to a grazing tripod (`M113` collectivity collapse)
/// - `invert_bfactor`: assigns anti-correlated experimental B-factors (`M114`)
/// - `hinge_bend_deg`: rotates Lobe 2 rigidly around the hinge z-axis (positive holo conformer)
/// - `zigzag_noise`: applies alternating high-frequency `(-1)^i` noise (`M115` orthogonal decoy)
fn build_synthetic_two_domain_anm_cif(
    id: &str,
    disconnect_lobes: bool,
    collinear: bool,
    tip_wag_whisker: bool,
    invert_bfactor: bool,
    hinge_bend_deg: f64,
    zigzag_noise: bool,
) -> String {
    let mut coords: Vec<[f64; 3]> = Vec::with_capacity(48);
    let golden = core::f64::consts::PI * (3.0 - 5.0_f64.sqrt());

    // Lobe 1: residues 0..22 centered at (-7.5, 0, 0) on two concentric compact shells
    for k in 0..22usize {
        let t = (k as f64 + 0.5) / 22.0;
        let y = 1.0 - 2.0 * t;
        let r_xy = (1.0 - y * y).max(0.0).sqrt();
        let theta = golden * (k as f64);
        let rad = if k < 6 { 3.2 } else { 5.4 };
        coords.push([
            -7.5 + rad * r_xy * theta.cos(),
            rad * y,
            rad * r_xy * theta.sin(),
        ]);
    }

    // Mechanical hinge linker: residues 22..26 spanning x = -2.2..+2.2
    let hinge_pts = [
        [-2.2, 0.4, 0.3],
        [-0.7, -0.3, -0.3],
        [0.7, 0.3, 0.3],
        [2.2, -0.4, -0.3],
    ];
    for p in hinge_pts {
        coords.push(p);
    }

    // Lobe 2: residues 26..48 centered at (+7.5, 0, 0)
    let bend = hinge_bend_deg.to_radians();
    let (sb, cb) = bend.sin_cos();
    let shift_x = if disconnect_lobes { 24.0 } else { 0.0 };
    for k in 0..22usize {
        let t = (k as f64 + 0.5) / 22.0;
        let y = 1.0 - 2.0 * t;
        let r_xy = (1.0 - y * y).max(0.0).sqrt();
        let theta = golden * ((k + 7) as f64);
        let rad = if k < 6 { 3.2 } else { 5.4 };
        let mut x = 7.5 + rad * r_xy * theta.cos();
        let mut yy = rad * y;
        let zz = rad * r_xy * theta.sin();
        if bend.abs() > 1.0e-9 {
            // Rotate Lobe 2 around hinge origin (0, 0, 0) in x-y plane
            let rx = cb * x - sb * yy;
            let ry = sb * x + cb * yy;
            x = rx;
            yy = ry;
        }
        coords.push([x + shift_x, yy, zz]);
    }

    if collinear {
        for (i, p) in coords.iter_mut().enumerate() {
            *p = [i as f64 * 3.8, 0.0, 0.0];
        }
    }

    if tip_wag_whisker {
        // Stiff compact globular K_42 body (42 residues: inner R=3.2 A, outer R=6.8 A) with 6
        // staggered grazing single-residue whiskers along ±x, ±y, ±z (15.5..19.0 A) so all
        // lowest 10 nonzero modes localize onto the whiskers (zero_modes == 6, max_kappa3=0.071,
        // max_kappa10=0.134 < 0.15).
        for (k, coord) in coords.iter_mut().enumerate().take(42) {
            let t = (k as f64 + 0.5) / 42.0;
            let y = 1.0 - 2.0 * t;
            let r_xy = (1.0 - y * y).max(0.0).sqrt();
            let theta = golden * (k as f64);
            let rad = if k < 16 { 3.2 } else { 6.8 };
            *coord = [rad * r_xy * theta.cos(), rad * y, rad * r_xy * theta.sin()];
        }
        coords[42] = [-15.5, 0.0, 0.0];
        coords[43] = [16.2, 0.0, 0.0];
        coords[44] = [0.0, -16.9, 0.0];
        coords[45] = [0.0, 17.6, 0.0];
        coords[46] = [0.0, 0.0, -18.3];
        coords[47] = [0.0, 0.0, 19.0];
    }

    if zigzag_noise {
        for (i, p) in coords.iter_mut().enumerate() {
            let sgn = if i % 2 == 0 { 1.0 } else { -1.0 };
            let sgn2 = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
            p[0] += 1.6 * sgn;
            p[1] += 1.6 * sgn2;
            p[2] += 1.6 * sgn * sgn2;
        }
    }

    let mut s = format!(
        "data_{id}\nloop_\n_atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n_atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n_atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n_atom_site.B_iso_or_equiv\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.type_symbol\n_atom_site.pdbx_PDB_model_num\n"
    );
    for (i, p) in coords.iter().enumerate() {
        // In a two-domain hinged fold, ANM mean-square fluctuation scales monotonically with
        // radial lever-arm distance from the global hinge center (0,0,0) and local exposure.
        let r_global = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        let b_true = 10.0 + 3.2 * r_global;
        let b_val = if invert_bfactor {
            (95.0 - 1.5 * b_true).max(5.0)
        } else {
            b_true
        };
        let seq = i + 1;
        s.push_str(&format!(
            "ATOM CA . ALA A {seq} {:.3} {:.3} {:.3} {:.2} {seq} A C 1\n",
            p[0], p[1], p[2], b_val
        ));
    }
    s.push_str("#\n");
    s
}

/// Wave 78 severe-testing battery (**Battery #23**, 5 planted negative-control mutants `M111`–`M115`):
/// - Positive control: two-domain hinged fold + $25^\circ$ rigid hinge-closure holo target
///   (`zero_modes == 6`, `max_collectivity_top3 >= 0.35`, `spearman_anm_b > 0.40`, `co_top10 >= 0.75`).
/// - `M111`: Disconnected lobes (`zero_modes == 12`, `excess_zero_modes == 6`).
/// - `M112`: Collinear 1D-degenerate chain hallucination (`zero_modes > 6`).
/// - `M113`: Grazing terminal tip-wag whisker (`max_collectivity_top3 < 0.15`, `collectivity_ok == false`).
/// - `M114`: Anti-calibrated / inverted B-factor decoy (`spearman_anm_b < -0.40`).
/// - `M115`: High-frequency alternating zigzag decoy transition orthogonal to low ANM modes (`co_top10 < 0.35`).
pub fn run_anm_severe_testing_battery(
    allow_mechanics_fault: bool,
    allow_transition_fault: bool,
) -> StructuralSevereTestReceipt {
    let apo_pos = build_synthetic_two_domain_anm_cif("ANM_APO", false, false, false, false, 0.0, false);
    let holo_pos = build_synthetic_two_domain_anm_cif("ANM_HOLO", false, false, false, false, 25.0, false);

    let pos_ok = audit_protein_anm(
        &apo_pos,
        Some("A"),
        15.0,
        false,
        Some("bfactor"),
        Some(&holo_pos),
        Some("A"),
        Some(0.60),
    )
    .is_some_and(|r| {
        r.passed
            && r.zero_modes_count == 6
            && r.max_collectivity_top3 >= 0.35
            && r.mean_anisotropy > 0.10
            && r.mean_anisotropy < 0.95
            && r.spearman_anm_b > 0.40
            && r.transition
                .as_ref()
                .is_some_and(|t| t.co_top10 >= 0.75 && t.co10_enrichment >= 2.5 && (t.det_rotation - 1.0).abs() < 1e-6)
    });

    // M111: Disconnected lobes -> 12 rigid-body zero modes
    let m111_cif = build_synthetic_two_domain_anm_cif("ANM_M111", true, false, false, false, 0.0, false);
    let m111_caught = !allow_mechanics_fault
        && audit_protein_anm(&m111_cif, Some("A"), 15.0, false, Some("bfactor"), None, None, None)
            .is_some_and(|r| !r.passed && !r.mechanical_stability_ok && r.zero_modes_count >= 12);

    // M112: Collinear 1D-degenerate chain -> massive excess zero modes
    let m112_cif = build_synthetic_two_domain_anm_cif("ANM_M112", false, true, false, false, 0.0, false);
    let m112_caught = !allow_mechanics_fault
        && audit_protein_anm(&m112_cif, Some("A"), 15.0, false, Some("bfactor"), None, None, None)
            .is_some_and(|r| !r.passed && !r.mechanical_stability_ok && r.excess_zero_modes >= 10);

    // M113: Grazing terminal tip-wag whiskers -> Brüschweiler collectivity collapse across top-10 (<0.15)
    let m113_cif = build_synthetic_two_domain_anm_cif("ANM_M113", false, false, true, false, 0.0, false);
    let m113_caught = !allow_mechanics_fault
        && audit_protein_anm(&m113_cif, Some("A"), 15.0, false, Some("bfactor"), None, None, None)
            .is_some_and(|r| !r.passed && !r.collectivity_ok && r.max_collectivity_top10 < 0.15);

    // M114: Inverted B-factor decoy -> Spearman rho < -0.40
    let m114_cif = build_synthetic_two_domain_anm_cif("ANM_M114", false, false, false, true, 0.0, false);
    let m114_caught = !allow_mechanics_fault
        && audit_protein_anm(&m114_cif, Some("A"), 15.0, false, Some("bfactor"), None, None, None)
            .is_some_and(|r| !r.passed && !r.b_calibration_ok && r.spearman_anm_b < -0.40);

    // M115: High-frequency alternating zigzag decoy -> low Tama-Sanejouand CO(10) < 0.35
    let m115_holo = build_synthetic_two_domain_anm_cif("ANM_M115", false, false, false, false, 0.0, true);
    let m115_caught = !allow_transition_fault
        && audit_protein_anm(
            &apo_pos,
            Some("A"),
            15.0,
            false,
            Some("bfactor"),
            Some(&m115_holo),
            Some("A"),
            Some(0.50),
        )
        .is_some_and(|r| {
            !r.passed
                && !r.transition_overlap_ok
                && r.transition.as_ref().is_some_and(|t| t.co_top10 < 0.35)
        });

    let kills = [m111_caught, m112_caught, m113_caught, m114_caught, m115_caught]
        .into_iter()
        .filter(|&k| k)
        .count();
    let total = 5usize;
    let locked = !allow_mechanics_fault && !allow_transition_fault;

    StructuralSevereTestReceipt {
        passed: pos_ok && kills == total && locked,
        positive_control_ok: pos_ok,
        mutants_killed: kills,
        total_mutants: total,
        mayo_severity_power: kills as f64 / total as f64,
        epistemic_demarcation_locked: locked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wave78_anm_severe_testing_battery_and_pfanm_parity() {
        let ok = run_anm_severe_testing_battery(false, false);
        assert!(ok.passed, "Wave 78 positive + 5-mutant ANM battery must pass: {:?}", ok);
        assert_eq!(ok.mutants_killed, 5);
        assert!((ok.mayo_severity_power - 1.0).abs() < 1.0e-12);

        let sab1 = run_anm_severe_testing_battery(true, false);
        assert!(!sab1.passed && sab1.mutants_killed < 5);
        let sab2 = run_anm_severe_testing_battery(false, true);
        assert!(!sab2.passed && sab2.mutants_killed < 5);

        // Verify pfANM (Yang, Song & Jernigan 2009) also captures the 25-deg hinge closure
        let apo = build_synthetic_two_domain_anm_cif("PF_APO", false, false, false, false, 0.0, false);
        let holo = build_synthetic_two_domain_anm_cif("PF_HOLO", false, false, false, false, 25.0, false);
        let pf = audit_protein_anm(&apo, Some("A"), 15.0, true, Some("bfactor"), Some(&holo), Some("A"), Some(0.60))
            .expect("pfANM report");
        assert!(pf.passed, "pfANM must pass two-domain hinge control: {:?}", pf);
        assert_eq!(pf.zero_modes_count, 6);
        assert!(pf.transition.as_ref().unwrap().co_top10 >= 0.75);

        // Verify scalar WASM C-ABI helper positive, disconnected, tip-wag, and fail-closed bounds
        assert!(anm_collectivity_overlap_score_scalar(214, 6, 0.55, 0.85) > 6.0);
        assert_eq!(anm_collectivity_overlap_score_scalar(214, 12, 0.55, 0.85), 0.0);
        assert_eq!(anm_collectivity_overlap_score_scalar(214, 6, 0.04, 0.85), 0.0);
        assert!(anm_collectivity_overlap_score_scalar(5, 6, 0.55, 0.85) < 0.0);
        assert!(anm_collectivity_overlap_score_scalar(214, 4, 0.55, 0.85) < 0.0);
        assert!(anm_collectivity_overlap_score_scalar(214, 6, 0.55, 1.5) < 0.0);
    }
}
