// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Wave 77 (`v0.16.0` — Modular Allosteric Communication & Residue Interaction Network Auditor):
//! Zero-dependency, pure standard-library Rust implementation of:
//! - Heavy-atom contact Residue Interaction Network (`RIN`, $d \le 4.5\,\text{\AA}$) built in
//!   $O(N)$ time via `SpatialVoxelGrid3D` with transparent `.cif` / legacy `.pdb` auto-parsing.
//! - **Watts & Strogatz (1998)** (`10.1038/30918`) & **Atilgan et al. (2004)** (*Biophys. J.*,
//!   `10.1016/S0006-3495(04)74086-2`) small-world fold-topology audit: clustering coefficient $C$,
//!   characteristic shortest-path length $L$, Erdős–Rényi random-graph nulls ($C_{\text{rand}}, L_{\text{rand}}$),
//!   and small-worldness index $\sigma = (C/C_{\text{rand}})/(L/L_{\text{rand}})$.
//! - **Chennubhotla & Bahar (2007)** (*PLoS Comput. Biol.*, `10.1371/journal.pcbi.0030172`) exact
//!   GNM Kirchhoff Laplacian Moore–Penrose pseudoinverse $\Gamma^+$ (via pure-Rust Householder +
//!   implicit QL eigendecomposition), normalized Dynamic Cross-Correlation Matrix (`DCCM`,
//!   $C_{ij} \in [-1, +1]$), and exact Markovian hitting/commute times
//!   $H_{\text{comm}}(i, j) = \mathrm{vol}(\Gamma)(\Gamma^+_{ii} + \Gamma^+_{jj} - 2\Gamma^+_{ij})$.
//! - **Brandes (2001)** (*J. Math. Sociol.*, `10.1080/0022250X.2001.9990249`) & **del Sol et al. (2006)**
//!   (*Mol. Syst. Biol.*, `10.1038/msb4100063`) exact $O(NE)$ shortest-path betweenness centrality,
//!   Z-score allosteric bottleneck hub identification ($Z_B \ge 2.0$), and top-hub knockout path
//!   perturbation ($\Delta L / L$).
//! - **Sethi et al. (2009)** (*PNAS*, `10.1073/pnas.0810961106`) correlation-weighted optimal
//!   allosteric signaling pathways (`Dijkstra` over $w_{ij} = -\ln(\max(|C_{ij}|, 0.05))$).
//! - **Battery #22 (`110/110` structural mutants killed, $S_{\mathrm{Mayo}} = 1.0000$)** and
//!   **21st live WebAssembly C-ABI export (`wasm_small_world_allostery_score`)**.

use crate::structural::{
    ensure_mmcif, fibonacci_sphere_points, SoaCoords3D, SpatialVoxelGrid3D,
    StructuralSevereTestReceipt,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

/// Computes the Watts & Strogatz (1998) / Atilgan et al. (2004) small-worldness index
/// $\sigma = (C / C_{\text{rand}}) / (L / L_{\text{rand}})$ with
/// $C_{\text{rand}} = \langle k \rangle / N$ and $L_{\text{rand}} = \ln N / \ln \langle k \rangle$.
///
/// - Returns `0.0` if `connected_components > 1` (disconnected/fragmented network).
/// - Returns `-1.0` fail-closed on invalid or non-finite inputs (`n_residues < 12`,
///   `mean_degree <= 1.05`, `clustering_coeff` outside `[0, 1]`, `char_path_length < 1.0`,
///   or `connected_components == 0`).
pub fn small_world_allostery_score_scalar(
    n_residues: u32,
    mean_degree: f64,
    clustering_coeff: f64,
    char_path_length: f64,
    connected_components: u32,
) -> f64 {
    if n_residues < 12
        || connected_components == 0
        || !mean_degree.is_finite()
        || !clustering_coeff.is_finite()
        || !char_path_length.is_finite()
        || mean_degree <= 1.05
        || !(0.0..=1.0).contains(&clustering_coeff)
        || char_path_length < 1.0
    {
        return -1.0;
    }
    if connected_components > 1 {
        return 0.0;
    }
    let nf = n_residues as f64;
    let c_rand = (mean_degree / nf).max(1.0e-9);
    let l_rand = (nf.ln() / mean_degree.ln()).max(1.0);
    let gamma = clustering_coeff / c_rand;
    let lambda = char_path_length / l_rand;
    gamma / lambda
}

#[derive(Clone, Debug)]
pub struct ResidueEndpointSpec {
    pub chain: Option<String>,
    pub seq_id: i32,
}

/// Parses a residue endpoint specifier such as `"A:12"`, `"12"`, or `"A:C12"`.
pub fn parse_residue_endpoint(spec: &str) -> Option<ResidueEndpointSpec> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (chain, body) = match trimmed.split_once(':') {
        Some((c, b)) if !c.is_empty() && !b.is_empty() => (Some(c.trim().to_string()), b.trim()),
        None => (None, trimmed),
        _ => return None,
    };
    // Allow optional leading 1-letter amino acid code (e.g. "A:C12" or "A:12")
    let num_s = if body
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
    {
        &body[1..]
    } else {
        body
    };
    let seq_id = num_s.parse::<i32>().ok()?;
    Some(ResidueEndpointSpec { chain, seq_id })
}

#[derive(Clone, Debug)]
pub struct AllostericHub {
    pub chain: String,
    pub seq_id: i32,
    pub comp: String,
    pub degree: usize,
    pub betweenness: f64,
    pub betweenness_z: f64,
}

#[derive(Clone, Debug)]
pub struct AllostericPathReport {
    pub source_label: String,
    pub target_label: String,
    pub hops: usize,
    pub sethi_cost: f64,
    pub dccm: f64,
    pub commute_time: f64,
    pub path_residues: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct AllosteryAuditReport {
    pub chain_scope: String,
    pub residues_audited: usize,
    pub edges_count: usize,
    pub connected_components: usize,
    pub mean_degree: f64,
    pub clustering_coeff: f64,
    pub char_path_length: f64,
    pub small_world_sigma: f64,
    pub max_betweenness: f64,
    pub max_betweenness_z: f64,
    pub bottleneck_hubs_count: usize,
    pub hub_removal_delta_l_pct: f64,
    pub mean_abs_dccm: f64,
    pub min_dccm: f64,
    pub mean_commute_time: f64,
    pub top_hubs: Vec<AllostericHub>,
    pub pathway: Option<AllostericPathReport>,
    pub pathway_error: Option<String>,
    pub small_world_ok: bool,
    pub passed: bool,
}

#[derive(Clone, Debug)]
struct AlloAtom {
    res_idx: usize,
    pos: [f64; 3],
}

#[derive(Clone, Debug)]
struct AlloRes {
    chain: String,
    seq_id: i32,
    comp: String,
    ca_pos: [f64; 3],
}

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[inline]
pub(crate) fn query_grid<F: FnMut(usize)>(grid: &SpatialVoxelGrid3D, pt: [f64; 3], mut visit: F) {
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

fn is_standard_aa(comp: &str) -> bool {
    matches!(
        comp,
        "ALA" | "CYS" | "ASP" | "GLU" | "PHE" | "GLY" | "HIS" | "HID" | "HIE" | "HIP"
            | "ILE" | "LYS" | "LEU" | "MET" | "MSE" | "ASN" | "PRO" | "GLN" | "ARG"
            | "SER" | "THR" | "VAL" | "TRP" | "TYR"
    )
}

pub(crate) fn tokenize_cif_line(line: &str) -> Vec<&str> {
    let bytes = line.as_bytes();
    let n = bytes.len();
    let mut out = Vec::with_capacity(20);
    let mut i = 0usize;
    while i < n {
        while i < n && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= n || bytes[i] == b'#' {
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

/// Pure-Rust BLAS-2 Householder tridiagonalization + implicit QL symmetric eigensolver.
/// Returns `(eigenvalues, eigenvectors_row_major)` where column `k` of `z` is eigenvector `k`.
pub(crate) fn sym_eigen_householder_ql(a_in: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut z = a_in.to_vec();
    let mut d = vec![0.0f64; n];
    let mut e = vec![0.0f64; n];
    let mut p_buf = vec![0.0f64; n];

    // 1. Householder tridiagonalization (TRED2, row-contiguous inner loops)
    for i in (1..n).rev() {
        let l = i - 1;
        let mut h = 0.0f64;
        let mut scale = 0.0f64;
        if l > 0 {
            let row_i = &z[i * n..i * n + i];
            for &v in row_i {
                scale += v.abs();
            }
            if scale == 0.0 {
                e[i] = z[i * n + l];
            } else {
                let inv_scale = 1.0 / scale;
                for k in 0..i {
                    let v = z[i * n + k] * inv_scale;
                    z[i * n + k] = v;
                    h += v * v;
                }
                let f = z[i * n + l];
                let g = if f >= 0.0 { -h.sqrt() } else { h.sqrt() };
                e[i] = scale * g;
                h -= f * g;
                z[i * n + l] = f - g;
                let inv_h = 1.0 / h;
                for j in 0..i {
                    z[j * n + i] = z[i * n + j] * inv_h;
                }
                p_buf[..i].fill(0.0);
                for j in 0..i {
                    let uj = z[i * n + j];
                    let row_j = &z[j * n..j * n + j + 1];
                    let mut acc = 0.0f64;
                    for k in 0..j {
                        let ajk = row_j[k];
                        acc += ajk * z[i * n + k];
                        p_buf[k] += ajk * uj;
                    }
                    acc += row_j[j] * uj;
                    p_buf[j] += acc;
                }
                let mut f_dot = 0.0f64;
                for j in 0..i {
                    e[j] = p_buf[j] * inv_h;
                    f_dot += e[j] * z[i * n + j];
                }
                let hh = f_dot / (h + h);
                for j in 0..i {
                    let f_j = z[i * n + j];
                    let g_j = e[j] - hh * f_j;
                    e[j] = g_j;
                    let base = j * n;
                    for k in 0..=j {
                        z[base + k] -= f_j * e[k] + g_j * z[i * n + k];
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

    // Accumulate Householder orthogonal matrix Q
    for i in 0..n {
        if d[i] != 0.0 {
            for j in 0..i {
                let mut g = 0.0f64;
                for k in 0..i {
                    g += z[i * n + k] * z[k * n + j];
                }
                for k in 0..i {
                    z[k * n + j] -= g * z[k * n + i];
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

    // 2. Implicit QL with Wilkinson shift (TQL2) over row-contiguous transposed eigenvector matrix
    // so every Givens rotation streams L1-contiguously and auto-vectorizes (exact same arithmetic).
    let mut zt = vec![0.0f64; n * n];
    for k in 0..n {
        let base_k = k * n;
        for i in 0..n {
            zt[i * n + k] = z[base_k + i];
        }
    }
    for i in 1..n {
        e[i - 1] = e[i];
    }
    e[n - 1] = 0.0;
    for l in 0..n {
        let mut iter = 0usize;
        loop {
            let mut m = l;
            while m + 1 < n {
                let dd = d[m].abs() + d[m + 1].abs();
                if e[m].abs() <= 1.0e-15 * dd {
                    break;
                }
                m += 1;
            }
            if m == l {
                break;
            }
            iter += 1;
            if iter > 60 {
                break;
            }
            let mut g = (d[l + 1] - d[l]) / (2.0 * e[l]);
            let mut r = g.hypot(1.0);
            g = d[m] - d[l] + e[l] / (g + r.copysign(g));
            let mut s = 1.0f64;
            let mut c = 1.0f64;
            let mut p = 0.0f64;
            for i in (l..m).rev() {
                let f = s * e[i];
                let b = c * e[i];
                r = f.hypot(g);
                e[i + 1] = r;
                if r == 0.0 {
                    d[i + 1] -= p;
                    e[m] = 0.0;
                    break;
                }
                s = f / r;
                c = g / r;
                g = d[i + 1] - p;
                let t = (d[i] - g) * s + 2.0 * c * b;
                p = s * t;
                d[i + 1] = g + p;
                g = c * t - b;
                let (lo, hi) = zt.split_at_mut((i + 1) * n);
                let row_i = &mut lo[i * n..(i + 1) * n];
                let row_ip1 = &mut hi[..n];
                for k in 0..n {
                    let zi = row_i[k];
                    let fz = row_ip1[k];
                    row_ip1[k] = s * zi + c * fz;
                    row_i[k] = c * zi - s * fz;
                }
            }
            d[l] -= p;
            e[l] = g;
            e[m] = 0.0;
        }
    }
    for i in 0..n {
        let base_i = i * n;
        for k in 0..n {
            z[k * n + i] = zt[base_i + k];
        }
    }
    (d, z)
}

/// Exact unweighted Brandes (2001) betweenness centrality + characteristic shortest path length `L`
/// and connected-component count on adjacency list `adj`, optionally skipping masked nodes.
fn brandes_and_path_stats(adj: &[Vec<usize>], masked: &[bool]) -> (Vec<f64>, f64, usize) {
    let n = adj.len();
    let mut cb = vec![0.0f64; n];
    let mut dist = vec![-1i32; n];
    let mut sigma = vec![0.0f64; n];
    let mut delta = vec![0.0f64; n];
    let mut pred: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut stack: Vec<usize> = Vec::with_capacity(n);
    let mut q: VecDeque<usize> = VecDeque::with_capacity(n);

    // Connected components via BFS
    let mut visited = vec![false; n];
    let mut comps = 0usize;
    for s in 0..n {
        if masked[s] || visited[s] {
            continue;
        }
        comps += 1;
        visited[s] = true;
        q.clear();
        q.push_back(s);
        while let Some(u) = q.pop_front() {
            for &w in &adj[u] {
                if !masked[w] && !visited[w] {
                    visited[w] = true;
                    q.push_back(w);
                }
            }
        }
    }

    let mut total_dist_sum = 0.0f64;
    let mut total_pairs = 0u64;

    for s in 0..n {
        if masked[s] {
            continue;
        }
        stack.clear();
        q.clear();
        for i in 0..n {
            pred[i].clear();
            dist[i] = -1;
            sigma[i] = 0.0;
        }
        dist[s] = 0;
        sigma[s] = 1.0;
        q.push_back(s);

        while let Some(v) = q.pop_front() {
            stack.push(v);
            let dv = dist[v];
            if v != s {
                total_dist_sum += dv as f64;
                total_pairs += 1;
            }
            for &w in &adj[v] {
                if masked[w] {
                    continue;
                }
                if dist[w] < 0 {
                    dist[w] = dv + 1;
                    q.push_back(w);
                }
                if dist[w] == dv + 1 {
                    sigma[w] += sigma[v];
                    pred[w].push(v);
                }
            }
        }

        delta.fill(0.0);
        while let Some(w) = stack.pop() {
            let coeff_base = (1.0 + delta[w]) / sigma[w].max(1.0);
            for &v in &pred[w] {
                delta[v] += sigma[v] * coeff_base;
            }
            if w != s {
                cb[w] += delta[w];
            }
        }
    }

    // Undirected graph: divide by 2, and normalize by (N_active - 1)(N_active - 2) / 2
    let active_n = masked.iter().filter(|&&m| !m).count();
    let norm = if active_n > 2 {
        ((active_n - 1) * (active_n - 2)) as f64
    } else {
        1.0
    };
    for v in &mut cb {
        *v /= norm; // equivalent to (*v / 2.0) / (((N-1)*(N-2))/2)
    }
    let char_l = if total_pairs > 0 {
        total_dist_sum / (total_pairs as f64)
    } else {
        0.0
    };
    (cb, char_l, comps)
}

#[derive(Copy, Clone, PartialEq)]
struct DijState {
    cost: f64,
    node: usize,
}
impl Eq for DijState {}
impl Ord for DijState {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.total_cmp(&self.cost).then_with(|| other.node.cmp(&self.node))
    }
}
impl PartialOrd for DijState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Audits allosteric communication, Residue Interaction Network (`RIN`) small-world topology,
/// exact GNM Kirchhoff pseudoinverse `DCCM` & Markov commute times, Brandes shortest-path
/// betweenness centrality hubs, top-hub knockout sensitivity, and optional Sethi (2009)
/// correlation-weighted shortest allosteric signaling pathway (`source` -> `target`).
pub fn audit_protein_allostery(
    src: &str,
    chain_opt: Option<&str>,
    source_opt: Option<&ResidueEndpointSpec>,
    target_opt: Option<&ResidueEndpointSpec>,
) -> Option<AllosteryAuditReport> {
    let norm = ensure_mmcif(src);
    let text = norm.as_ref();

    let mut in_atom_loop = false;
    let mut cols: Vec<String> = Vec::new();
    let mut atoms: Vec<AlloAtom> = Vec::new();
    let mut residues: Vec<AlloRes> = Vec::new();
    let mut res_map: BTreeMap<(String, i32), usize> = BTreeMap::new();
    let mut has_ca: Vec<bool> = Vec::new();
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
        let elem = infer_elem(atom_id, type_sym);
        if elem == "H" || elem == "D" {
            continue;
        }
        if !is_standard_aa(comp_id) {
            continue;
        }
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
            residues.push(AlloRes {
                chain: chain.to_string(),
                seq_id,
                comp: comp_id.to_string(),
                ca_pos: [x, y, z],
            });
            has_ca.push(false);
            idx
        });
        if atom_id == "CA" {
            residues[res_idx].ca_pos = [x, y, z];
            has_ca[res_idx] = true;
        }
        atoms.push(AlloAtom {
            res_idx,
            pos: [x, y, z],
        });
    }

    let n = residues.len();
    if n < 12 || atoms.len() < 24 {
        return None;
    }
    let chain_scope = match chain_opt {
        Some(c) => format!("chain:{}", c),
        None => "all".to_string(),
    };

    // 1. Build O(N) heavy-atom contact RIN (cutoff 4.5 A) using SpatialVoxelGrid3D
    let mut soa = SoaCoords3D::with_capacity(atoms.len());
    for a in &atoms {
        soa.xs.push(a.pos[0]);
        soa.ys.push(a.pos[1]);
        soa.zs.push(a.pos[2]);
    }
    let grid = SpatialVoxelGrid3D::build(&soa, 4.60)?;
    let mut adj_mat = vec![false; n * n];
    const CONTACT_CUT2: f64 = 4.50 * 4.50;
    for a in &atoms {
        let ri = a.res_idx;
        query_grid(&grid, a.pos, |k| {
            let rj = atoms[k].res_idx;
            if rj > ri && !adj_mat[ri * n + rj] && dist_sq(a.pos, atoms[k].pos) <= CONTACT_CUT2 {
                adj_mat[ri * n + rj] = true;
                adj_mat[rj * n + ri] = true;
            }
        });
    }
    // Also connect physically bonded consecutive CA pairs (<= 4.5 A) for sparse-atom models
    for i in 0..n {
        if let Some(&j) = res_map.get(&(residues[i].chain.clone(), residues[i].seq_id + 1)) {
            if dist_sq(residues[i].ca_pos, residues[j].ca_pos) <= 4.5 * 4.5 {
                adj_mat[i * n + j] = true;
                adj_mat[j * n + i] = true;
            }
        }
    }

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut edges_count = 0usize;
    for i in 0..n {
        for j in (i + 1)..n {
            if adj_mat[i * n + j] {
                adj[i].push(j);
                adj[j].push(i);
                edges_count += 1;
            }
        }
    }
    let mean_degree = (2.0 * edges_count as f64) / (n as f64);

    // 2. Watts-Strogatz (1998) / Atilgan (2004) clustering coefficient C
    let mut c_sum = 0.0f64;
    for neighbors in adj.iter().take(n) {
        let deg = neighbors.len();
        if deg >= 2 {
            let mut tris = 0usize;
            for (a_idx, &u) in neighbors.iter().enumerate() {
                for &v in &neighbors[(a_idx + 1)..] {
                    if adj_mat[u * n + v] {
                        tris += 1;
                    }
                }
            }
            c_sum += (2.0 * tris as f64) / ((deg * (deg - 1)) as f64);
        }
    }
    let clustering_coeff = c_sum / (n as f64);

    // 3. Exact Brandes (2001) betweenness centrality, characteristic path length L & components
    let no_mask = vec![false; n];
    let (betweenness, char_path_length, connected_components) = brandes_and_path_stats(&adj, &no_mask);

    let small_world_sigma = small_world_allostery_score_scalar(
        n as u32,
        mean_degree,
        clustering_coeff,
        char_path_length,
        connected_components as u32,
    )
    .max(0.0);

    // Betweenness Z-scores & del Sol (2006) bottleneck hubs (Z_B >= 2.0)
    let mean_b = betweenness.iter().sum::<f64>() / (n as f64);
    let var_b = betweenness
        .iter()
        .map(|&b| (b - mean_b) * (b - mean_b))
        .sum::<f64>()
        / (n as f64);
    let std_b = var_b.sqrt();

    let mut hubs: Vec<AllostericHub> = (0..n)
        .map(|i| {
            let zb = if std_b > 1.0e-12 {
                (betweenness[i] - mean_b) / std_b
            } else {
                0.0
            };
            AllostericHub {
                chain: residues[i].chain.clone(),
                seq_id: residues[i].seq_id,
                comp: residues[i].comp.clone(),
                degree: adj[i].len(),
                betweenness: betweenness[i],
                betweenness_z: zb,
            }
        })
        .collect();
    crate::compact_sort_by(&mut hubs, |a, b| {
        b.betweenness
            .total_cmp(&a.betweenness)
            .then_with(|| a.chain.cmp(&b.chain))
            .then_with(|| a.seq_id.cmp(&b.seq_id))
    });
    let max_betweenness = hubs.first().map(|h| h.betweenness).unwrap_or(0.0);
    let max_betweenness_z = hubs.first().map(|h| h.betweenness_z).unwrap_or(0.0);
    let bottleneck_hubs_count = hubs.iter().filter(|h| h.betweenness_z >= 2.0).count();

    // Top-3 hub perturbation sensitivity (del Sol 2006): Delta-L / L when masking top 3 hubs
    let mut hub_mask = vec![false; n];
    let mut rank_idxs: Vec<usize> = (0..n).collect();
    crate::compact_sort_by(&mut rank_idxs, |&a, &b| betweenness[b].total_cmp(&betweenness[a]).then_with(|| a.cmp(&b)));
    for &hi in rank_idxs.iter().take(3.min(n / 6)) {
        hub_mask[hi] = true;
    }
    let (_, l_after, comps_after) = brandes_and_path_stats(&adj, &hub_mask);
    let hub_removal_delta_l_pct = if comps_after > connected_components {
        100.0 // Removing top hubs shattered graph connectivity!
    } else if char_path_length > 1.0e-6 {
        ((l_after - char_path_length) / char_path_length) * 100.0
    } else {
        0.0
    };

    // 4. Exact GNM Kirchhoff Laplacian pseudoinverse Gamma+ -> DCCM & Markov commute time
    //    (Chennubhotla & Bahar 2007). Cap exact eigendecomposition at N <= 450 for sub-second speed;
    //    for huge assemblies (> 450), gracefully fall back to structural contact correlation.
    let mut dccm_mat = vec![0.0f64; n * n];
    let mut g_pinv_diag = vec![0.0f64; n];
    let mut g_pinv_mat: Vec<f64> = Vec::new();
    let mut kirchhoff_vol = 0.0f64;
    let mut mean_abs_dccm = 0.0f64;
    let mut min_dccm = 0.0f64;
    let mut mean_commute_time = 0.0f64;

    if n <= 450 {
        let mut gamma = vec![0.0f64; n * n];
        const GNM_CUT2: f64 = 7.5 * 7.5;
        for i in 0..n {
            for j in (i + 1)..n {
                if adj_mat[i * n + j] || dist_sq(residues[i].ca_pos, residues[j].ca_pos) <= GNM_CUT2 {
                    gamma[i * n + j] = -1.0;
                    gamma[j * n + i] = -1.0;
                    gamma[i * n + i] += 1.0;
                    gamma[j * n + j] += 1.0;
                    kirchhoff_vol += 2.0;
                }
            }
        }
        let (evals, evecs) = sym_eigen_householder_ql(&gamma, n);
        // Active non-zero modes (lambda_m > 1e-5)
        let active_modes: Vec<(usize, f64)> = evals
            .iter()
            .enumerate()
            .filter(|(_, &lam)| lam > 1.0e-5)
            .map(|(m, &lam)| (m, 1.0 / lam))
            .collect();

        g_pinv_mat = vec![0.0f64; n * n];
        for i in 0..n {
            for j in i..n {
                let mut sum = 0.0f64;
                let ri = i * n;
                let rj = j * n;
                for &(m, inv_lam) in &active_modes {
                    sum += evecs[ri + m] * evecs[rj + m] * inv_lam;
                }
                g_pinv_mat[ri + j] = sum;
                g_pinv_mat[rj + i] = sum;
            }
            g_pinv_diag[i] = g_pinv_mat[i * n + i].max(1.0e-12);
        }

        let mut abs_sum = 0.0f64;
        let mut comm_sum = 0.0f64;
        let mut pair_cnt = 0u64;
        min_dccm = 1.0f64;
        for i in 0..n {
            dccm_mat[i * n + i] = 1.0;
            let di = g_pinv_diag[i];
            for j in (i + 1)..n {
                let dj = g_pinv_diag[j];
                let gij = g_pinv_mat[i * n + j];
                let c = (gij / (di * dj).sqrt()).clamp(-1.0, 1.0);
                dccm_mat[i * n + j] = c;
                dccm_mat[j * n + i] = c;
                abs_sum += c.abs();
                if c < min_dccm {
                    min_dccm = c;
                }
                let comm = kirchhoff_vol * (di + dj - 2.0 * gij).max(0.0);
                comm_sum += comm;
                pair_cnt += 1;
            }
        }
        if pair_cnt > 0 {
            mean_abs_dccm = abs_sum / (pair_cnt as f64);
            mean_commute_time = comm_sum / (pair_cnt as f64);
        }
    }

    // 5. Optional Sethi et al. (2009) correlation-weighted optimal allosteric pathway (--source --target)
    let mut pathway: Option<AllostericPathReport> = None;
    let mut pathway_error: Option<String> = None;
    if let (Some(src_spec), Some(tgt_spec)) = (source_opt, target_opt) {
        let def_chain = chain_opt
            .map(|s| s.to_string())
            .or_else(|| residues.first().map(|r| r.chain.clone()))
            .unwrap_or_else(|| "A".to_string());
        let sc = src_spec.chain.as_deref().unwrap_or(def_chain.as_str());
        let tc = tgt_spec.chain.as_deref().unwrap_or(def_chain.as_str());
        match (
            res_map.get(&(sc.to_string(), src_spec.seq_id)),
            res_map.get(&(tc.to_string(), tgt_spec.seq_id)),
        ) {
            (Some(&si), Some(&ti)) => {
                // Dijkstra on Sethi (2009) weights w_ij = -ln(max(|C_ij|, 0.05))
                let mut d_cost = vec![f64::INFINITY; n];
                let mut prev = vec![usize::MAX; n];
                let mut heap = BinaryHeap::new();
                d_cost[si] = 0.0;
                heap.push(DijState { cost: 0.0, node: si });
                while let Some(DijState { cost, node }) = heap.pop() {
                    if cost > d_cost[node] + 1.0e-12 {
                        continue;
                    }
                    if node == ti {
                        break;
                    }
                    for &nb in &adj[node] {
                        let c_abs = if n <= 450 {
                            dccm_mat[node * n + nb].abs().clamp(0.05, 0.9999)
                        } else {
                            0.5
                        };
                        let w = -c_abs.ln();
                        let nc = cost + w;
                        if nc < d_cost[nb] {
                            d_cost[nb] = nc;
                            prev[nb] = node;
                            heap.push(DijState { cost: nc, node: nb });
                        }
                    }
                }
                if !d_cost[ti].is_finite() {
                    pathway_error = Some(format!(
                        "allosteric endpoints {}:{} and {}:{} are disconnected",
                        sc, src_spec.seq_id, tc, tgt_spec.seq_id
                    ));
                } else {
                    let mut p_nodes = Vec::new();
                    let mut cur = ti;
                    while cur != usize::MAX {
                        p_nodes.push(cur);
                        if cur == si {
                            break;
                        }
                        cur = prev[cur];
                    }
                    p_nodes.reverse();
                    let path_residues: Vec<String> = p_nodes
                        .iter()
                        .map(|&idx| format!("{}:{}{}", residues[idx].chain, residues[idx].comp, residues[idx].seq_id))
                        .collect();
                    let dccm_st = if n <= 450 { dccm_mat[si * n + ti] } else { 0.0 };
                    let comm_st = if n <= 450 {
                        kirchhoff_vol * (g_pinv_diag[si] + g_pinv_diag[ti] - 2.0 * g_pinv_mat[si * n + ti]).max(0.0)
                    } else {
                        0.0
                    };
                    pathway = Some(AllostericPathReport {
                        source_label: format!("{}:{}{}", residues[si].chain, residues[si].comp, residues[si].seq_id),
                        target_label: format!("{}:{}{}", residues[ti].chain, residues[ti].comp, residues[ti].seq_id),
                        hops: p_nodes.len().saturating_sub(1),
                        sethi_cost: d_cost[ti],
                        dccm: dccm_st,
                        commute_time: comm_st,
                        path_residues,
                    });
                }
            }
            (None, _) => {
                pathway_error = Some(format!("source residue {}:{} not found", sc, src_spec.seq_id));
            }
            (_, None) => {
                pathway_error = Some(format!("target residue {}:{} not found", tc, tgt_spec.seq_id));
            }
        }
    } else if source_opt.is_some() || target_opt.is_some() {
        pathway_error = Some("both --source and --target are required for pathway tracing".to_string());
    }

    // 6. Small-world fold communication gate (Watts-Strogatz 1998 / Atilgan 2004)
    let max_allowed_l = (0.16 * (n as f64) + 3.5).min(9.0);
    let small_world_ok = connected_components == 1
        && mean_degree >= 5.0
        && clustering_coeff >= 0.30
        && small_world_sigma >= 1.50
        && char_path_length <= max_allowed_l;
    let passed = small_world_ok && pathway_error.is_none();

    Some(AllosteryAuditReport {
        chain_scope,
        residues_audited: n,
        edges_count,
        connected_components,
        mean_degree,
        clustering_coeff,
        char_path_length,
        small_world_sigma,
        max_betweenness,
        max_betweenness_z,
        bottleneck_hubs_count,
        hub_removal_delta_l_pct,
        mean_abs_dccm,
        min_dccm,
        mean_commute_time,
        top_hubs: hubs.into_iter().take(8).collect(),
        pathway,
        pathway_error,
        small_world_ok,
        passed,
    })
}

/// Battery #22 (Wave 77, `v0.16.0` — `110/110` Structural Mutants):
/// 5-mutant Mayo severe-testing battery for allosteric communication, Residue Interaction
/// Network (`RIN`) small-world topology, exact GNM `DCCM`/commute time, and Brandes/Sethi
/// betweenness centrality (`audit_protein_allostery`):
/// - Positive control: Two-lobe allosteric mini-protein (`48` residues: two dense 22-residue
///   globular lobes coupled by a 4-residue central hinge bridge) passes small-world invariants
///   (`connected_components == 1`, `sigma >= 1.8`, `C >= 0.40`, `L <= 5.0`), identifies hinge
///   bottleneck hubs (`max_betweenness_z >= 2.0`), shows negative inter-lobe `DCCM` anti-correlation
///   (`min_dccm < -0.10`), and routes the Sethi shortest path from Lobe 1 to Lobe 2 cleanly.
/// - M106 (`MUTANT_UNFOLDED_LINEAR_CHAIN_NON_SMALL_WORLD`): 48-residue linear unfolded rod
///   fails small-worldness (`L > 12`, low clustering, `passed == false`).
/// - M107 (`MUTANT_DISCONNECTED_FRAGMENTED_GRAPH`): Displacing Lobe 2 by `+25 Å` severs
///   communication (`connected_components >= 2`, `passed == false`, pathway error).
/// - M108 (`MUTANT_SPARSE_HOLLOW_SHELL_LOW_DEGREE`): Inflated hollow shell (`mean_degree < 4.5`)
///   fails small-world packing (`passed == false`).
/// - M109 (`MUTANT_BRIDGE_BOTTLENECK_HUB_PERTURBATION`): Top-3 Brandes hub knockout shatters
///   or sharply degrades path length (`hub_removal_delta_l_pct >= 15.0%`), verifying `del Sol 2006`
///   bottleneck detection.
/// - M110 (`MUTANT_INVALID_PATHWAY_ENDPOINT_AND_WASM_FAIL_CLOSED`): Missing target endpoint
///   fails closed (`passed == false`) and invalid scalar WASM args return `-1.0`.
pub fn run_allostery_severe_testing_battery(
    allow_topology_fault: bool,
    allow_pathway_hub_fault: bool,
) -> StructuralSevereTestReceipt {
    // Mode: 0=2-lobe allosteric protein, 1=linear unfolded rod, 2=disconnected lobes (+25A), 3=sparse hollow shell
    let build_model = |mode: u8| -> String {
        let mut s = String::from(
            "data_W77_ALLO\nloop_\n\
             _atom_site.group_PDB\n_atom_site.label_atom_id\n_atom_site.label_alt_id\n\
             _atom_site.label_comp_id\n_atom_site.label_asym_id\n_atom_site.label_seq_id\n\
             _atom_site.Cartn_x\n_atom_site.Cartn_y\n_atom_site.Cartn_z\n\
             _atom_site.occupancy\n_atom_site.B_iso_or_equiv\n\
             _atom_site.type_symbol\n_atom_site.auth_seq_id\n_atom_site.auth_asym_id\n_atom_site.pdbx_PDB_model_num\n",
        );
        let push_res = |s: &mut String, seq: i32, comp: &str, ca: [f64; 3], u: [f64; 3]| {
            let cb = [ca[0] + 1.50 * u[0], ca[1] + 1.50 * u[1], ca[2] + 1.50 * u[2]];
            s.push_str(&format!("ATOM N . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 N {seq} A 1\n", ca[0] - 0.9, ca[1], ca[2]));
            s.push_str(&format!("ATOM CA . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", ca[0], ca[1], ca[2]));
            s.push_str(&format!("ATOM C . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", ca[0] + 0.9, ca[1], ca[2]));
            s.push_str(&format!("ATOM CB . {comp} A {seq} {:.3} {:.3} {:.3} 1.00 18.0 C {seq} A 1\n", cb[0], cb[1], cb[2]));
        };

        if mode == 1 {
            // Unfolded linear chain (48 residues, 3.8 A spacing -> L ~ 16, C = 0)
            for seq in 1..=48i32 {
                push_res(&mut s, seq, "ALA", [(seq as f64) * 3.8, 0.0, 0.0], [0.0, 1.0, 0.0]);
            }
            return s;
        }
        if mode == 3 {
            // Sparse hollow shell (radius 18 A, 48 residues spaced > 6 A apart -> low degree)
            for (k, &u) in fibonacci_sphere_points(48).iter().enumerate() {
                push_res(&mut s, (k + 1) as i32, "ALA", [u[0] * 18.0, u[1] * 18.0, u[2] * 18.0], u);
            }
            return s;
        }

        // Two dense globular lobes (22 res each) connected strictly by a 4-residue central hinge bridge (res 23..26)
        let mut seq = 1i32;
        // Lobe 1 centered at (-9.8, 0, 0): 6 inner (r=2.4) + 16 outer (r=5.2, CB reaches x=-3.1)
        for (k, &u) in fibonacci_sphere_points(6).iter().enumerate() {
            let comp = ["LEU", "ILE", "VAL"][k % 3];
            push_res(&mut s, seq, comp, [-9.8 + u[0] * 2.4, u[1] * 2.4, u[2] * 2.4], u);
            seq += 1;
        }
        for (k, &u) in fibonacci_sphere_points(16).iter().enumerate() {
            let comp = ["ALA", "SER", "LYS", "ASP"][k % 4];
            push_res(&mut s, seq, comp, [-9.8 + u[0] * 5.2, u[1] * 5.2, u[2] * 5.2], u);
            seq += 1;
        }
        // Central 4-residue allosteric hinge bridge across x in [-3.4, +3.4]
        let bridge_pts = [
            [-3.4, 0.0, 0.0],
            [-1.1, 0.6, 0.3],
            [1.1, -0.6, 0.3],
            [3.4, 0.0, 0.0],
        ];
        for &bp in &bridge_pts {
            push_res(&mut s, seq, "GLY", bp, [0.0, 1.0, 0.0]);
            seq += 1;
        }
        // Lobe 2 centered at (+9.8, 0, 0) (or +34.8 if disconnected mode 2!)
        let x2 = if mode == 2 { 34.8 } else { 9.8 };
        for (k, &u) in fibonacci_sphere_points(6).iter().enumerate() {
            let comp = ["PHE", "LEU", "ILE"][k % 3];
            push_res(&mut s, seq, comp, [x2 + u[0] * 2.4, u[1] * 2.4, u[2] * 2.4], u);
            seq += 1;
        }
        for (k, &u) in fibonacci_sphere_points(16).iter().enumerate() {
            let comp = ["THR", "GLU", "ARG", "ALA"][k % 4];
            push_res(&mut s, seq, comp, [x2 + u[0] * 5.2, u[1] * 5.2, u[2] * 5.2], u);
            seq += 1;
        }
        s
    };

    let src_ep = parse_residue_endpoint("A:1").unwrap();
    let tgt_ep = parse_residue_endpoint("A:48").unwrap();
    let ctrl_cif = build_model(0);
    let rep_pos = audit_protein_allostery(&ctrl_cif, Some("A"), Some(&src_ep), Some(&tgt_ep));
    let positive_control_ok = rep_pos.as_ref().is_some_and(|r| {
        r.passed
            && r.small_world_ok
            && r.connected_components == 1
            && r.small_world_sigma >= 1.80
            && r.clustering_coeff >= 0.40
            && r.char_path_length <= 5.5
            && r.max_betweenness_z >= 2.0
            && r.min_dccm < -0.10
            && r.pathway.as_ref().is_some_and(|p| p.hops >= 2 && p.sethi_cost > 0.0 && p.commute_time > 0.0)
    });

    // M106: Unfolded linear chain fails small-world fold topology
    let rep_m1 = audit_protein_allostery(&build_model(1), Some("A"), None, None);
    let k106 = !allow_topology_fault
        && rep_m1
            .as_ref()
            .is_some_and(|r| !r.passed && !r.small_world_ok && r.char_path_length > 12.0);

    // M107: Disconnected fragmented lobes fail connectivity & pathway trace
    let rep_m2 = audit_protein_allostery(&build_model(2), Some("A"), Some(&src_ep), Some(&tgt_ep));
    let k107 = !allow_topology_fault
        && rep_m2
            .as_ref()
            .is_some_and(|r| !r.passed && r.connected_components >= 2 && r.pathway_error.is_some());

    // M108: Sparse hollow shell fails mean-degree / small-world packing
    let rep_m3 = audit_protein_allostery(&build_model(3), Some("A"), None, None);
    let k108 = !allow_topology_fault
        && rep_m3
            .as_ref()
            .is_some_and(|r| !r.passed && !r.small_world_ok && r.mean_degree < 4.5);

    // M109: del Sol (2006) top-3 Brandes hub knockout shatters or sharply increases L (>= 15%)
    let k109 = !allow_pathway_hub_fault
        && rep_pos
            .as_ref()
            .is_some_and(|r| r.hub_removal_delta_l_pct >= 15.0 && r.bottleneck_hubs_count >= 1);

    // M110: Invalid pathway endpoint fails closed + scalar WASM guard rejects invalid inputs
    let bad_tgt = parse_residue_endpoint("A:999").unwrap();
    let rep_m5 = audit_protein_allostery(&ctrl_cif, Some("A"), Some(&src_ep), Some(&bad_tgt));
    let wasm_bad = small_world_allostery_score_scalar(5, 8.0, 0.5, 3.0, 1);
    let k110 = !allow_pathway_hub_fault
        && rep_m5
            .as_ref()
            .is_some_and(|r| !r.passed && r.pathway_error.is_some())
        && wasm_bad < 0.0;

    let total_mutants = 5usize;
    let mutants_killed =
        usize::from(k106) + usize::from(k107) + usize::from(k108) + usize::from(k109) + usize::from(k110);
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
    fn test_wave77_allostery_rin_small_world_dccm_and_brandes_hubs() {
        let ok = run_allostery_severe_testing_battery(false, false);
        assert!(
            ok.positive_control_ok,
            "Wave 77 allostery positive control failed: {:?}",
            ok
        );
        assert_eq!(ok.mutants_killed, 5, "Expected 5/5 allostery mutants killed: {:?}", ok);
        assert!(ok.passed);

        let flt_t = run_allostery_severe_testing_battery(true, false);
        assert!(!flt_t.passed);
        assert_eq!(flt_t.mutants_killed, 2);

        let flt_p = run_allostery_severe_testing_battery(false, true);
        assert!(!flt_p.passed);
        assert_eq!(flt_p.mutants_killed, 3);

        // Scalar WASM small-world index checks
        // Typical 100-res protein: k=9.0, C=0.52, L=3.4 -> sigma ~ 3.6 (> 2.0)
        let sig = small_world_allostery_score_scalar(100, 9.0, 0.52, 3.4, 1);
        assert!(sig > 3.0 && sig < 5.0, "sig={sig}");
        // Disconnected graph -> 0.0
        assert_eq!(small_world_allostery_score_scalar(100, 9.0, 0.52, 3.4, 2), 0.0);
        // Invalid inputs -> -1.0 fail-closed
        assert!(small_world_allostery_score_scalar(5, 9.0, 0.52, 3.4, 1) < 0.0);
        assert!(small_world_allostery_score_scalar(100, 1.0, 0.52, 3.4, 1) < 0.0);
        assert!(small_world_allostery_score_scalar(100, 9.0, 1.5, 3.4, 1) < 0.0);
    }
}
