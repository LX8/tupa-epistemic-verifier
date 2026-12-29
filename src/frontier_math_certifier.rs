// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Engine #24 — Exact-`i128` Frontier Math & Solution Certifier (`frontier_math_certifier`)
//!
//! Zero-dependency, `wasm32`-compatible, fail-closed exact-arithmetic certifier for candidate
//! mathematical and combinatorial solutions, catching floating-point rounding cheats, rank
//! collapses, forged halting claims, and hidden monochromatic cliques:
//!
//! 1. **Exact-`i128` Spherical Code & Kissing Number Certifier:** Proves `cos(theta_ij) <= 1/2`
//!    via exact integer Cauchy-Schwarz `4 * (u . v)^2 <= ||u||^2 * ||v||^2` (zero float rounding)
//!    for `D_4` (`24` roots, `276` pairs), `D_5` (`40` roots, `780` pairs), `E_8` (`240` roots,
//!    `28,680` pairs, `6,720` contacts), and arbitrary integer-quantized candidate packings.
//! 2. **Exact-`i128` Hadamard Orthogonality Certifier:** Verifies strict `+-1` entries, valid
//!    order (`n in {1,2}` or `4 | n`), and `H * H^T = n * I` on Paley Type-I (`n = 12, 20`) and
//!    Sylvester (`n = 4, 8`) matrices.
//! 3. **Exact `BB(6)` Antihydra 40-Step Macro-Transition Certifier:** Independently verifies the
//!    exact identity `T^40(q * 2^40 + r) = q * 3^40 + T^40(r)` (`3^40 < 2^64`) against 1-step
//!    `floor(3a/2)` replay and checks halting witnesses (`b < 0`).
//! 4. **Exact-`i128` Golomb Ruler & Ramsey Coloring Certifier:** Certifies pairwise-difference
//!    injectivity on optimal Golomb rulers `G_5 = {0,1,4,9,11}` & `G_8 = {0,1,4,9,15,22,32,34}`
//!    and Greenwood-Gleason clique-free 2-colorings proving `R(3,3) > 5` (`K_5`) and `R(3,4) > 8` (`K_8`).
//!
//! **Honest Epistemic Disclosure:** Independent verification of bounded finite witnesses only;
//! `openCmiSolvedByLx8 = 0`, `openQuestionsClosed = 0`, peaceful-only open science.

use crate::sha256_hex;

/// Exact 3^40 = 12_157_665_459_056_928_801 (< 2^64) for exact 40-step Antihydra macro-transitions.
pub const POW3_40: u64 = 12_157_665_459_056_928_801;
const MASK_40: u64 = (1u64 << 40) - 1;

/// Exact integer Cauchy-Schwarz kissing pair check: returns `true` iff both norms are positive
/// and `u . v <= 0` or `4 * (u . v)^2 <= ||u||^2 * ||v||^2` (equivalent to `cos(theta) <= 1/2`).
pub fn kissing_pair_i128_ok(dot: i128, norm2_a: i128, norm2_b: i128) -> bool {
    if norm2_a <= 0 || norm2_b <= 0 {
        return false;
    }
    if dot <= 0 {
        return true;
    }
    match (dot.checked_mul(dot).and_then(|d2| d2.checked_mul(4)), norm2_a.checked_mul(norm2_b)) {
        (Some(lhs), Some(rhs)) => lhs <= rhs,
        _ => false,
    }
}

/// Certify an integer-quantized spherical code in `Z^d`: every vector must have `||v||^2 > 0`
/// and every distinct pair `(i, j)` must satisfy exact `cos(theta_ij) <= 1/2`.
/// Returns `(ok, pairs_checked, tight_contacts)`.
pub fn certify_kissing_code_i128(vecs: &[&[i128]]) -> (bool, usize, usize) {
    if vecs.is_empty() {
        return (false, 0, 0);
    }
    let dim = vecs[0].len();
    if dim == 0 {
        return (false, 0, 0);
    }
    let mut norms2 = Vec::with_capacity(vecs.len());
    for v in vecs {
        if v.len() != dim {
            return (false, 0, 0);
        }
        let mut n2: i128 = 0;
        for &c in *v {
            match c.checked_mul(c).and_then(|c2| n2.checked_add(c2)) {
                Some(acc) => n2 = acc,
                None => return (false, 0, 0),
            }
        }
        if n2 <= 0 {
            return (false, 0, 0);
        }
        norms2.push(n2);
    }
    let mut pairs = 0usize;
    let mut contacts = 0usize;
    for i in 0..vecs.len() {
        for j in (i + 1)..vecs.len() {
            let mut dot: i128 = 0;
            for (&ai, &bj) in vecs[i].iter().zip(vecs[j].iter()) {
                match ai.checked_mul(bj).and_then(|p| dot.checked_add(p)) {
                    Some(acc) => dot = acc,
                    None => return (false, pairs, contacts),
                }
            }
            if !kissing_pair_i128_ok(dot, norms2[i], norms2[j]) {
                return (false, pairs, contacts);
            }
            if dot > 0 && 4 * dot * dot == norms2[i] * norms2[j] {
                contacts += 1;
            }
            pairs += 1;
        }
    }
    (true, pairs, contacts)
}

/// Build scaled integer `D_d` roots (`||v||^2 = 2`, exact kissing dot `<= 1`).
pub fn build_dn_roots_i128(dim: usize) -> Vec<Vec<i128>> {
    let mut roots = Vec::new();
    for i in 0..dim {
        for j in (i + 1)..dim {
            for &si in &[-1i128, 1] {
                for &sj in &[-1i128, 1] {
                    let mut v = vec![0i128; dim];
                    v[i] = si;
                    v[j] = sj;
                    roots.push(v);
                }
            }
        }
    }
    roots
}

/// Build all `240` scaled integer `E_8` roots (`||v||^2 = 8`, exact kissing dot `<= 4`).
pub fn build_e8_roots_i128() -> Vec<[i128; 8]> {
    let mut roots = Vec::with_capacity(240);
    for i in 0..8 {
        for j in (i + 1)..8 {
            for &si in &[-2i128, 2] {
                for &sj in &[-2i128, 2] {
                    let mut v = [0i128; 8];
                    v[i] = si;
                    v[j] = sj;
                    roots.push(v);
                }
            }
        }
    }
    for mask in 0u8..=255u8 {
        if mask.count_ones() % 2 == 0 {
            let mut v = [1i128; 8];
            for (bit, slot) in v.iter_mut().enumerate() {
                if (mask & (1u8 << bit)) != 0 {
                    *slot = -1;
                }
            }
            roots.push(v);
        }
    }
    roots
}

fn mod_pow_u64(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut res = 1u64;
    base %= modulus;
    while exp > 0 {
        if (exp & 1) == 1 {
            res = ((res as u128 * base as u128) % modulus as u128) as u64;
        }
        base = ((base as u128 * base as u128) % modulus as u128) as u64;
        exp >>= 1;
    }
    res
}

/// Build a Paley Type-I Hadamard matrix of order `n = q + 1` for prime `q == 3 (mod 4)`.
pub fn build_paley_hadamard(q: usize) -> Vec<i8> {
    let n = q + 1;
    let mut leg = vec![0i8; q];
    for (a, slot) in leg.iter_mut().enumerate().skip(1) {
        let p = mod_pow_u64(a as u64, ((q - 1) / 2) as u64, q as u64);
        *slot = if p == 1 { 1 } else { -1 };
    }
    let mut h = vec![0i8; n * n];
    for cell in h.iter_mut().take(n) {
        *cell = 1;
    }
    for i in 1..n {
        h[i * n] = -1;
        for j in 1..n {
            if i == j {
                h[i * n + j] = 1;
            } else {
                let diff = (i - 1 + q - (j - 1)) % q;
                h[i * n + j] = leg[diff];
            }
        }
    }
    h
}

/// Exact-`i128` Hadamard matrix certifier: checks order divisibility (`n in {1,2}` or `4 | n`),
/// strict `+-1` entries, and `H * H^T = n * I` with zero off-diagonal residual.
pub fn certify_hadamard_matrix(n: usize, h: &[i8]) -> (bool, i128) {
    if n == 0 || h.len() != n * n {
        return (false, -1);
    }
    if n > 2 && !n.is_multiple_of(4) {
        return (false, -1);
    }
    for &entry in h {
        if entry != 1 && entry != -1 {
            return (false, -1);
        }
    }
    let mut max_off: i128 = 0;
    for r1 in 0..n {
        let mut diag: i128 = 0;
        for c in 0..n {
            let v = h[r1 * n + c] as i128;
            diag += v * v;
        }
        if diag != n as i128 {
            return (false, -1);
        }
        for r2 in (r1 + 1)..n {
            let mut dot: i128 = 0;
            for c in 0..n {
                dot += (h[r1 * n + c] as i128) * (h[r2 * n + c] as i128);
            }
            let a = dot.abs();
            if a > max_off {
                max_off = a;
            }
        }
    }
    (max_off == 0, max_off)
}

fn bigint_mul3_div2_step(limbs: &mut Vec<u64>) -> bool {
    let is_odd = (limbs[0] & 1) == 1;
    let mut carry: u128 = 0;
    for x in limbs.iter_mut() {
        let v = (*x as u128) * 3 + carry;
        *x = v as u64;
        carry = v >> 64;
    }
    if carry > 0 {
        limbs.push(carry as u64);
    }
    if is_odd {
        limbs[0] -= 1;
    }
    let mut bit_in = 0u64;
    for x in limbs.iter_mut().rev() {
        let next_bit = *x & 1;
        *x = (*x >> 1) | (bit_in << 63);
        bit_in = next_bit;
    }
    while limbs.len() > 1 && *limbs.last().unwrap() == 0 {
        limbs.pop();
    }
    is_odd
}

fn bigint_shr40_mul_add(limbs: &mut Vec<u64>, mul: u64, add: u128) {
    let n = limbs.len();
    let mut carry: u128 = add;
    for i in 0..n {
        let q_i: u64 = if i + 1 < n {
            (limbs[i] >> 40) | (limbs[i + 1] << 24)
        } else {
            limbs[i] >> 40
        };
        let prod = (q_i as u128) * (mul as u128) + carry;
        limbs[i] = prod as u64;
        carry = prod >> 64;
    }
    while carry > 0 {
        limbs.push(carry as u64);
        carry >>= 64;
    }
    while limbs.len() > 1 && *limbs.last().unwrap() == 0 {
        limbs.pop();
    }
}

/// Replay `steps` of the exact `BB(6)` Antihydra system (`T(a) = floor(3a/2)`, `b += deltas.0`
/// if even else `deltas.1`) using 40-step exact macro blocks, and certify `claimed = (halted, b, low_limb)`.
pub fn certify_antihydra_trajectory(
    start_a: &[u64],
    start_b: i64,
    steps: usize,
    deltas: (i64, i64),
    claimed: (bool, i64, u64),
) -> (bool, bool, i64, Vec<u64>) {
    let (even_delta, odd_delta) = deltas;
    let (claimed_halted, claimed_b, claimed_low_limb) = claimed;
    if start_a.is_empty() {
        return (false, false, start_b, Vec::new());
    }
    let mut a = start_a.to_vec();
    let mut b = start_b;
    let mut halted = false;
    let mut done = 0usize;
    while done + 40 <= steps {
        let mut r: u128 = (a[0] & MASK_40) as u128;
        let mut b_sim = b;
        let mut halt_k: Option<usize> = None;
        for k in 1..=40 {
            let odd = (r & 1) == 1;
            r = (r * 3) >> 1;
            b_sim += if odd { odd_delta } else { even_delta };
            if b_sim < 0 {
                halt_k = Some(k);
                break;
            }
        }
        if let Some(k_stop) = halt_k {
            for _ in 0..k_stop {
                let odd = bigint_mul3_div2_step(&mut a);
                b += if odd { odd_delta } else { even_delta };
                if b < 0 {
                    halted = true;
                    break;
                }
            }
            break;
        }
        bigint_shr40_mul_add(&mut a, POW3_40, r);
        b = b_sim;
        done += 40;
    }
    if !halted {
        while done < steps {
            let odd = bigint_mul3_div2_step(&mut a);
            b += if odd { odd_delta } else { even_delta };
            done += 1;
            if b < 0 {
                halted = true;
                break;
            }
        }
    }
    let low = *a.first().unwrap_or(&0);
    let ok = halted == claimed_halted && b == claimed_b && low == claimed_low_limb;
    (ok, halted, b, a)
}

/// Exact-`i128` Golomb ruler certifier: marks must be strictly increasing (`>= 0`) and all
/// `k*(k-1)/2` pairwise differences `m_j - m_i` must be strictly distinct.
pub fn certify_golomb_ruler(marks: &[i64]) -> (bool, usize, i64) {
    if marks.len() < 2 || marks[0] < 0 {
        return (false, 0, -1);
    }
    for w in marks.windows(2) {
        if w[1] <= w[0] {
            return (false, 0, -1);
        }
    }
    let n_diffs = marks.len() * (marks.len() - 1) / 2;
    let mut diffs = Vec::with_capacity(n_diffs);
    for i in 0..marks.len() {
        for j in (i + 1)..marks.len() {
            diffs.push(marks[j] - marks[i]);
        }
    }
    crate::compact_sort(&mut diffs);
    for w in diffs.windows(2) {
        if w[0] == w[1] {
            return (false, n_diffs, marks[marks.len() - 1] - marks[0]);
        }
    }
    (true, n_diffs, marks[marks.len() - 1] - marks[0])
}

/// Exact Ramsey `R(3, t)` coloring certifier on `K_n` (`red[i*n+j] == true` for red edge, `false`
/// for blue edge; checks symmetry, zero red triangles `K_3`, and zero blue `K_t` for `t in {3, 4}`).
pub fn certify_ramsey_3_t(n: usize, t: usize, red: &[bool]) -> bool {
    if n < 3 || (t != 3 && t != 4) || red.len() != n * n {
        return false;
    }
    for i in 0..n {
        if red[i * n + i] {
            return false;
        }
        for j in (i + 1)..n {
            if red[i * n + j] != red[j * n + i] {
                return false;
            }
        }
    }
    // Check zero red K_3
    for i in 0..n {
        for j in (i + 1)..n {
            if !red[i * n + j] {
                continue;
            }
            for k in (j + 1)..n {
                if red[i * n + k] && red[j * n + k] {
                    return false;
                }
            }
        }
    }
    // Check zero blue K_t
    if t == 3 {
        for i in 0..n {
            for j in (i + 1)..n {
                if red[i * n + j] {
                    continue;
                }
                for k in (j + 1)..n {
                    if !red[i * n + k] && !red[j * n + k] {
                        return false;
                    }
                }
            }
        }
    } else {
        for a in 0..n {
            for b in (a + 1)..n {
                if red[a * n + b] {
                    continue;
                }
                for c in (b + 1)..n {
                    if red[a * n + c] || red[b * n + c] {
                        continue;
                    }
                    for d in (c + 1)..n {
                        if !red[a * n + d] && !red[b * n + d] && !red[c * n + d] {
                            return false;
                        }
                    }
                }
            }
        }
    }
    true
}

fn build_circulant_ramsey(n: usize, red_diffs: &[usize]) -> Vec<bool> {
    let mut red = vec![false; n * n];
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let diff = (j + n - i) % n;
            let sym = diff.min(n - diff);
            if red_diffs.contains(&sym) {
                red[i * n + j] = true;
            }
        }
    }
    red
}

#[derive(Debug, Clone)]
pub struct FrontierMathPositiveControl {
    pub passed: bool,
    pub d4_pairs_exact: usize,
    pub d5_pairs_exact: usize,
    pub e8_pairs_exact: usize,
    pub e8_contacts_exact: usize,
    pub paley12_and_20_ok: bool,
    pub antihydra_macro40_exact_match: bool,
    pub golomb_g8_length: i64,
    pub golomb_g8_diffs: usize,
    pub ramsey_r33_gt5_and_r34_gt8_ok: bool,
}

#[derive(Debug, Clone)]
pub struct FrontierMathTrapResult {
    pub id: &'static str,
    pub description: &'static str,
    pub caught: bool,
}

#[derive(Debug, Clone)]
pub struct FrontierMathCertifierReport {
    pub all_ok: bool,
    pub positive_control: FrontierMathPositiveControl,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub traps: Vec<FrontierMathTrapResult>,
    pub receipt_sha256: String,
}

pub fn run_frontier_math_certifier_battery() -> FrontierMathCertifierReport {
    // Positive controls: D4 (24), D5 (40), E8 (240), Paley 12 & 20, Antihydra 40-step exact match,
    // Golomb G_8 (length 34, 28 distinct diffs), Ramsey K_5 (R(3,3)>5) & K_8 (R(3,4)>8).
    let d4 = build_dn_roots_i128(4);
    let d4_refs: Vec<&[i128]> = d4.iter().map(|v| v.as_slice()).collect();
    let (d4_ok, d4_pairs, _) = certify_kissing_code_i128(&d4_refs);

    let d5 = build_dn_roots_i128(5);
    let d5_refs: Vec<&[i128]> = d5.iter().map(|v| v.as_slice()).collect();
    let (d5_ok, d5_pairs, _) = certify_kissing_code_i128(&d5_refs);

    let e8 = build_e8_roots_i128();
    let e8_refs: Vec<&[i128]> = e8.iter().map(|v| v.as_slice()).collect();
    let (e8_ok, e8_pairs, e8_contacts) = certify_kissing_code_i128(&e8_refs);

    let p12 = build_paley_hadamard(11);
    let p20 = build_paley_hadamard(19);
    let (p12_ok, _) = certify_hadamard_matrix(12, &p12);
    let (p20_ok, _) = certify_hadamard_matrix(20, &p20);

    // Cross-check 160 steps of Antihydra (4 exact macro40 blocks) against naive 1-step replay
    let mut a_ref = vec![8u64];
    let mut b_ref = 0i64;
    for _ in 0..160 {
        let odd = bigint_mul3_div2_step(&mut a_ref);
        b_ref += if odd { -1 } else { 2 };
    }
    let (ah_ok, ah_halted, ah_b, a_fast) =
        certify_antihydra_trajectory(&[8u64], 0, 160, (2, -1), (false, b_ref, a_ref[0]));
    let ah_exact_match = ah_ok && !ah_halted && ah_b == b_ref && a_fast == a_ref;

    let g8 = [0i64, 1, 4, 9, 15, 22, 32, 34];
    let (g8_ok, g8_diffs, g8_len) = certify_golomb_ruler(&g8);

    let r33 = build_circulant_ramsey(5, &[1]); // C_5 red, C_5 blue -> R(3,3) > 5
    let r34 = build_circulant_ramsey(8, &[1, 4]); // Greenwood-Gleason K_8 -> R(3,4) > 8
    let ramsey_ok = certify_ramsey_3_t(5, 3, &r33) && certify_ramsey_3_t(8, 4, &r34);

    let pos_ok = d4_ok
        && d4_pairs == 276
        && d5_ok
        && d5_pairs == 780
        && e8_ok
        && e8_pairs == 28_680
        && e8_contacts == 6_720
        && p12_ok
        && p20_ok
        && ah_exact_match
        && g8_ok
        && g8_diffs == 28
        && g8_len == 34
        && ramsey_ok;

    // 16 planted adversarial traps (FM01-FM16)
    let fm01 = !kissing_pair_i128_ok(500_001, 1_000_000, 1_000_000);
    let zero_v = [0i128; 5];
    let unit_v = [1i128, 1, 0, 0, 0];
    let fm02 = !certify_kissing_code_i128(&[&zero_v[..], &unit_v[..]]).0;
    let fm03 = !certify_kissing_code_i128(&[&unit_v[..], &unit_v[..]]).0;
    let mut e8_mut = e8.clone();
    e8_mut.push([-1, 1, 1, 1, 1, 1, 1, 1]);
    let e8_mut_refs: Vec<&[i128]> = e8_mut.iter().map(|v| v.as_slice()).collect();
    let fm04 = !certify_kissing_code_i128(&e8_mut_refs).0;

    let mut p12_flip = p12.clone();
    p12_flip[13] = -p12_flip[13];
    let fm05 = !certify_hadamard_matrix(12, &p12_flip).0;
    let mut p12_zero = p12.clone();
    p12_zero[0] = 0;
    let fm06 = !certify_hadamard_matrix(12, &p12_zero).0;
    let h6 = vec![1i8; 36];
    let fm07 = !certify_hadamard_matrix(6, &h6).0;
    let mut p12_dup = p12.clone();
    for c in 0..12 {
        p12_dup[12 + c] = p12_dup[c];
    }
    let fm08 = !certify_hadamard_matrix(12, &p12_dup).0;

    let fm09 = !certify_antihydra_trajectory(&[8u64], 0, 160, (2, -1), (true, b_ref, a_ref[0])).0;
    let fm10 = !certify_antihydra_trajectory(&[8u64], 0, 160, (-1, 2), (false, b_ref, a_ref[0])).0;
    let fm11 = !certify_antihydra_trajectory(&[8u64], 0, 160, (2, -1), (false, b_ref, a_ref[0].wrapping_add(1))).0;
    // FM12: 64-bit truncation trap — after 160 steps a_ref requires >= 2 u64 limbs (exceeds 2^64)
    let fm12 = a_ref.len() >= 2
        && !certify_antihydra_trajectory(&[8u64], 0, 160, (2, -1), (false, b_ref, 0)).0;

    let fm13 = !certify_golomb_ruler(&[0, 1, 3, 5, 8]).0; // duplicate diff 2
    let fm14 = !certify_golomb_ruler(&[0, 4, 1, 9, 11]).0; // unsorted marks

    let mut r33_bad = r33.clone();
    r33_bad[2] = true;
    r33_bad[2 * 5] = true; // creates red triangle {0, 1, 2}
    let fm15 = !certify_ramsey_3_t(5, 3, &r33_bad);

    let mut r34_bad = r34.clone();
    r34_bad[7] = false;
    r34_bad[7 * 8] = false; // removes red edge (0,7) -> creates blue K_4 {0, 2, 5, 7}
    let fm16 = !certify_ramsey_3_t(8, 4, &r34_bad);

    let traps = vec![
        FrontierMathTrapResult { id: "FM01", description: "Reject 0.500001 float kissing cheat via exact i128 Cauchy-Schwarz", caught: fm01 },
        FrontierMathTrapResult { id: "FM02", description: "Reject zero-norm degenerate vector in spherical code", caught: fm02 },
        FrontierMathTrapResult { id: "FM03", description: "Reject duplicate vector collapse in spherical code", caught: fm03 },
        FrontierMathTrapResult { id: "FM04", description: "Reject odd-parity E_8 spinor collision mutant", caught: fm04 },
        FrontierMathTrapResult { id: "FM05", description: "Reject single-bit sign flip in Paley-12 Hadamard matrix", caught: fm05 },
        FrontierMathTrapResult { id: "FM06", description: "Reject non-+-1 zero entry dilution in Hadamard matrix", caught: fm06 },
        FrontierMathTrapResult { id: "FM07", description: "Reject impossible Hadamard order n=6 (4 does not divide n)", caught: fm07 },
        FrontierMathTrapResult { id: "FM08", description: "Reject duplicate-row rank collapse in Hadamard matrix", caught: fm08 },
        FrontierMathTrapResult { id: "FM09", description: "Reject forged premature BB(6) Antihydra halting claim", caught: fm09 },
        FrontierMathTrapResult { id: "FM10", description: "Reject parity-delta swap corruption in Antihydra replay", caught: fm10 },
        FrontierMathTrapResult { id: "FM11", description: "Reject forged +1 low-limb state after 40-step macro replay", caught: fm11 },
        FrontierMathTrapResult { id: "FM12", description: "Reject 64-bit overflow truncation on multi-limb Antihydra trajectory", caught: fm12 },
        FrontierMathTrapResult { id: "FM13", description: "Reject Golomb ruler with colliding pairwise difference (2=3-1=5-3)", caught: fm13 },
        FrontierMathTrapResult { id: "FM14", description: "Reject unsorted non-monotone Golomb ruler marks", caught: fm14 },
        FrontierMathTrapResult { id: "FM15", description: "Reject K_5 coloring containing hidden red triangle K_3", caught: fm15 },
        FrontierMathTrapResult { id: "FM16", description: "Reject K_8 coloring containing hidden blue K_4 clique {0,2,5,7}", caught: fm16 },
    ];
    let mutants_killed = traps.iter().filter(|t| t.caught).count();
    let mutants_total = traps.len();
    let all_ok = pos_ok && mutants_killed == mutants_total;
    let payload = format!(
        "FM24|ok={all_ok}|d4={d4_pairs}|d5={d5_pairs}|e8={e8_pairs}/{e8_contacts}|g8={g8_len}/{g8_diffs}|traps={mutants_killed}/{mutants_total}"
    );
    let receipt_sha256 = sha256_hex(payload.as_bytes());
    FrontierMathCertifierReport {
        all_ok,
        positive_control: FrontierMathPositiveControl {
            passed: pos_ok,
            d4_pairs_exact: d4_pairs,
            d5_pairs_exact: d5_pairs,
            e8_pairs_exact: e8_pairs,
            e8_contacts_exact: e8_contacts,
            paley12_and_20_ok: p12_ok && p20_ok,
            antihydra_macro40_exact_match: ah_exact_match,
            golomb_g8_length: g8_len,
            golomb_g8_diffs: g8_diffs,
            ramsey_r33_gt5_and_r34_gt8_ok: ramsey_ok,
        },
        mutants_killed,
        mutants_total,
        traps,
        receipt_sha256,
    }
}

pub fn frontier_math_certifier_report_to_json(rep: &FrontierMathCertifierReport) -> String {
    let traps_json: Vec<String> = rep
        .traps
        .iter()
        .map(|t| {
            format!(
                "{{\"id\":\"{}\",\"caught\":{},\"description\":\"{}\"}}",
                t.id, t.caught, t.description
            )
        })
        .collect();
    format!(
        "{{\"ok\":{},\"schema\":\"lx8.frontier-math-certifier.v1\",\"positiveControl\":{{\"passed\":{},\"d4PairsExact\":{},\"d5PairsExact\":{},\"e8PairsExact\":{},\"e8ContactsExact\":{},\"paley12And20Ok\":{},\"antihydraMacro40ExactMatch\":{},\"golombG8Length\":{},\"golombG8Diffs\":{},\"ramseyR33Gt5AndR34Gt8Ok\":{}}},\"mutantsKilled\":{},\"mutantsTotal\":{},\"openCmiSolvedByLx8\":0,\"openQuestionsClosed\":0,\"receiptSha256\":\"{}\",\"traps\":[{}]}}",
        rep.all_ok,
        rep.positive_control.passed,
        rep.positive_control.d4_pairs_exact,
        rep.positive_control.d5_pairs_exact,
        rep.positive_control.e8_pairs_exact,
        rep.positive_control.e8_contacts_exact,
        rep.positive_control.paley12_and_20_ok,
        rep.positive_control.antihydra_macro40_exact_match,
        rep.positive_control.golomb_g8_length,
        rep.positive_control.golomb_g8_diffs,
        rep.positive_control.ramsey_r33_gt5_and_r34_gt8_ok,
        rep.mutants_killed,
        rep.mutants_total,
        rep.receipt_sha256,
        traps_json.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontier_math_certifier_battery_kills_all_16_traps() {
        let rep = run_frontier_math_certifier_battery();
        assert!(rep.positive_control.passed, "positive control failed: {:?}", rep.positive_control);
        assert_eq!(rep.mutants_killed, 16);
        assert_eq!(rep.mutants_total, 16);
        assert!(rep.all_ok);
    }
}
