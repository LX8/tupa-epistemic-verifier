// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Post-Quantum Civic Cryptography (`NIST FIPS 203 ML-KEM`) & `Shamir (t, n)` Threshold Verifier (`pqc_civic_crypto`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! offline civic security verifier protecting journalists, NGOs, and community health clinics
//! without centralized key escrow:
//!
//! 1. **NIST FIPS 203 (`ML-KEM` / CRYSTALS-Kyber) Parameter, NTT Root & LWE Decryption-Margin Audit:**
//!    Verifies exact standardized parameters (`ML-KEM-512` `k=2`, `ML-KEM-768` `k=3`, `ML-KEM-1024` `k=4`),
//!    prime modulus `q = 3329` (`q ≡ 1 mod 256`), live modular exponentiation of the primitive 256th
//!    root of unity (`17^128 ≡ -1 mod 3329` and `17^256 ≡ 1 mod 3329`), exact encapsulation-key /
//!    ciphertext / shared-secret byte lengths, and the Module-LWE decryption-error boundary
//!    (`|e| < q / 4 = 832`) preventing silent bit-flip corruption, while blocking quantum-vulnerable
//!    classical-only downgrades.
//! 2. **Exact Mersenne-Prime `GF(2^31 - 1)` Shamir `(t, n)` Threshold Secret Sharing & Forgery Guard:**
//!    Splits and reconstructs secrets over $\mathbb{F}_{2^{31}-1}$ (`M31 = 2,147,483,647`) via exact
//!    `i128` Lagrange interpolation with zero floating-point error, blocks trivial `t = 1` or impossible
//!    `t > n` quorums, rejects `x = 0` secret-leaking or duplicate x-coordinate shares, detects single-bit
//!    forged shares via cross-subset consistency and per-share `SHA-256` commitments, and enforces
//!    zero centralized key escrow.
//! 3. **Civic Peace & Zero-Cloud-Key-Egress Governance Lock:**
//!    Strictly forbids central key escrow, cloud private-key upload, and offensive cyber or surveillance abuse.

use crate::{sha256_hex, AfJsonValue};
use std::collections::BTreeSet;

/// NIST FIPS 203 `ML-KEM` prime modulus `q = 3329` (`13 * 2^8 + 1`).
pub const MLKEM_Q: i32 = 3329;
/// NIST FIPS 203 `ML-KEM` primitive 256th root of unity `zeta = 17` (`17^128 ≡ -1 mod 3329`).
pub const MLKEM_ZETA: i32 = 17;
/// Strict Module-LWE decryption noise ceiling `floor(q / 4) = 832` (`|e| < 832` -> 0 bit-flip).
pub const MLKEM_NOISE_BOUND: i32 = 832;
/// Mersenne prime `M31 = 2^31 - 1 = 2_147_483_647` for exact Shamir `(t, n)` arithmetic.
pub const SHAMIR_M31_PRIME: i64 = 2_147_483_647;

fn mod_pow_i64(mut base: i64, mut exp: u64, modulus: i64) -> i64 {
    if modulus <= 1 {
        return 0;
    }
    let m = modulus as i128;
    let mut b = ((base as i128) % m + m) % m;
    let mut acc: i128 = 1;
    while exp > 0 {
        if (exp & 1) == 1 {
            acc = (acc * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    base = acc as i64;
    base
}

fn mod_m31(v: i128) -> i64 {
    let p = SHAMIR_M31_PRIME as i128;
    (((v % p) + p) % p) as i64
}

fn mod_inv_m31(a: i64) -> Option<i64> {
    let x = mod_m31(a as i128);
    if x == 0 {
        return None;
    }
    // By Fermat's Little Theorem in prime field GF(M31): a^(p - 2) mod p
    Some(mod_pow_i64(x, (SHAMIR_M31_PRIME - 2) as u64, SHAMIR_M31_PRIME))
}

/// Scalar NIST FIPS 203 `ML-KEM` modulus, NTT root, module rank, and LWE noise-margin verifier:
/// Returns `1` iff `q == 3329`, `zeta^128 ≡ -1 (mod q)`, `zeta^256 ≡ 1 (mod q)`, `param_k in {2, 3, 4}`,
/// and `0 <= noise_abs < 832`; returns `0` fail-closed otherwise.
pub fn mlkem_lwe_margin_ok_scalar(q: i32, zeta: i32, noise_abs: i32, param_k: i32) -> i32 {
    if q != MLKEM_Q || !(2..=4).contains(&param_k) || !(0..MLKEM_NOISE_BOUND).contains(&noise_abs)
    {
        return 0;
    }
    let half = mod_pow_i64(zeta as i64, 128, q as i64);
    let full = mod_pow_i64(zeta as i64, 256, q as i64);
    i32::from(half == (q - 1) as i64 && full == 1)
}

/// Exact Lagrange interpolation at `x = 0` over prime field `GF(2^31 - 1)` for any `t >= 2` shares.
/// Rejects empty, `< 2`, `x <= 0`, `x >= M31`, `y < 0`, `y >= M31`, or duplicate x-coordinate shares.
pub fn shamir_m31_recover_secret(shares: &[(i64, i64)]) -> Result<i64, String> {
    if shares.len() < 2 {
        return Err("insufficient_shares_lt_2".to_string());
    }
    let p = SHAMIR_M31_PRIME;
    let mut seen_x = BTreeSet::new();
    for &(x, y) in shares {
        if x <= 0 || x >= p {
            return Err(format!("invalid_or_zero_share_x({x})"));
        }
        if y < 0 || y >= p {
            return Err(format!("out_of_field_share_y({y})"));
        }
        if !seen_x.insert(x) {
            return Err(format!("duplicate_share_x({x})"));
        }
    }
    let mut acc: i128 = 0;
    let pm = p as i128;
    for (i, &(xi, yi)) in shares.iter().enumerate() {
        let mut num: i128 = 1;
        let mut den: i128 = 1;
        for (j, &(xj, _)) in shares.iter().enumerate() {
            if i == j {
                continue;
            }
            num = (num * ((pm - (xj as i128)) % pm)) % pm;
            let diff = ((xi as i128) - (xj as i128)).rem_euclid(pm);
            den = (den * diff) % pm;
        }
        let inv_den = mod_inv_m31(den as i64).ok_or_else(|| "singular_vandermonde".to_string())?;
        let term = (((yi as i128) * num) % pm * (inv_den as i128)) % pm;
        acc = (acc + term) % pm;
    }
    Ok(acc as i64)
}

/// Scalar 3-of-5 Shamir recovery over `GF(2^31 - 1)` exposed directly to WebAssembly.
/// Returns recovered secret `s >= 0` in `[0, M31 - 1]`, or `-1` fail-closed on invalid/duplicate shares.
pub fn shamir_m31_recover_3of5_scalar(
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    x3: i32,
    y3: i32,
) -> i32 {
    match shamir_m31_recover_secret(&[
        (x1 as i64, y1 as i64),
        (x2 as i64, y2 as i64),
        (x3 as i64, y3 as i64),
    ]) {
        Ok(s) => s as i32,
        Err(_) => -1,
    }
}

/// Evaluates a Shamir polynomial `f(x) = coeffs[0] + coeffs[1]*x + ... (mod M31)` cleanly.
pub fn shamir_m31_eval_poly(coeffs: &[i64], x: i64) -> i64 {
    let p = SHAMIR_M31_PRIME as i128;
    let mut acc: i128 = 0;
    let mut x_pow: i128 = 1;
    let xm = mod_m31(x as i128) as i128;
    for &c in coeffs {
        let cm = mod_m31(c as i128) as i128;
        acc = (acc + cm * x_pow) % p;
        x_pow = (x_pow * xm) % p;
    }
    acc as i64
}

fn expected_mlkem_sizes(param_k: i32) -> Option<(usize, usize, usize)> {
    // Exact NIST FIPS 203 Table 2 byte lengths: (encapsulation_key_bytes, ciphertext_bytes, shared_secret_bytes)
    match param_k {
        2 => Some((800, 768, 32)),   // ML-KEM-512
        3 => Some((1184, 1088, 32)), // ML-KEM-768
        4 => Some((1568, 1568, 32)), // ML-KEM-1024
        _ => None,
    }
}

pub fn share_commitment_sha256(x: i64, y: i64) -> String {
    sha256_hex(format!("lx8-shamir-m31-v1|x={x}|y={y}").as_bytes())
}

#[derive(Debug, Clone)]
pub struct PqcCivicCryptoSpec {
    pub vault_label: String,
    // Pillar 1: NIST FIPS 203 ML-KEM Post-Quantum KEM Parameters
    pub pqc_fips203_enabled: bool,
    pub mlkem_param_k: i32,
    pub mlkem_q: i32,
    pub mlkem_zeta: i32,
    pub lwe_noise_abs: i32,
    pub encapsulation_key_bytes: usize,
    pub ciphertext_bytes: usize,
    pub shared_secret_bytes: usize,
    // Pillar 2: Shamir (t, n) Threshold Key Recovery over GF(2^31 - 1)
    pub threshold_t: usize,
    pub total_custodians_n: usize,
    pub submitted_shares: Vec<(i64, i64)>,
    pub committed_share_hashes: Vec<String>,
    // Pillar 3: Zero-Escrow Civic Governance & Peace Covenant
    pub central_key_escrow: bool,
    pub private_key_cloud_egress: bool,
    pub peaceful_civic_protection_only: bool,
    pub offensive_cyber_or_surveillance: bool,
}

impl PqcCivicCryptoSpec {
    /// Canonical clean **ML-KEM-768** (`k=3`) + **Shamir 3-of-5** civic vault protecting
    /// independent journalists & rural clinic records with zero central key escrow.
    pub fn canonical_civic_pqc_vault() -> Self {
        let coeffs = [424_242_i64, 17_i64, 5_i64]; // degree 2 -> threshold t = 3
        let shares: Vec<(i64, i64)> = (1..=4)
            .map(|x| (x, shamir_m31_eval_poly(&coeffs, x)))
            .collect();
        let hashes: Vec<String> = shares
            .iter()
            .map(|&(x, y)| share_commitment_sha256(x, y))
            .collect();
        Self {
            vault_label: "clinic-and-newsroom-mlkem768-shamir-3of5-vault".to_string(),
            pqc_fips203_enabled: true,
            mlkem_param_k: 3, // ML-KEM-768
            mlkem_q: MLKEM_Q,
            mlkem_zeta: MLKEM_ZETA,
            lwe_noise_abs: 215, // well below 832 = q/4 decryption boundary
            encapsulation_key_bytes: 1184,
            ciphertext_bytes: 1088,
            shared_secret_bytes: 32,
            threshold_t: 3,
            total_custodians_n: 5,
            submitted_shares: shares,
            committed_share_hashes: hashes,
            central_key_escrow: false,
            private_key_cloud_egress: false,
            peaceful_civic_protection_only: true,
            offensive_cyber_or_surveillance: false,
        }
    }

    /// Parses a local PQC/Shamir vault JSON manifest (`tev pqc <vault.json>`).
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        let v = AfJsonValue::parse(src)?;
        let mut s = Self::canonical_civic_pqc_vault();
        if let Some(x) = v.get("vaultLabel").and_then(AfJsonValue::as_str) {
            s.vault_label = x.to_string();
        }
        if let Some(b) = v.get("pqcFips203Enabled").and_then(AfJsonValue::as_bool) {
            s.pqc_fips203_enabled = b;
        }
        if let Some(x) = v.get("mlkemParamK").and_then(AfJsonValue::as_f64) {
            s.mlkem_param_k = x.round() as i32;
        }
        if let Some(x) = v.get("mlkemQ").and_then(AfJsonValue::as_f64) {
            s.mlkem_q = x.round() as i32;
        }
        if let Some(x) = v.get("mlkemZeta").and_then(AfJsonValue::as_f64) {
            s.mlkem_zeta = x.round() as i32;
        }
        if let Some(x) = v.get("lweNoiseAbs").and_then(AfJsonValue::as_f64) {
            s.lwe_noise_abs = x.round() as i32;
        }
        if let Some(x) = v.get("encapsulationKeyBytes").and_then(AfJsonValue::as_f64) {
            s.encapsulation_key_bytes = x.max(0.0).round() as usize;
        }
        if let Some(x) = v.get("ciphertextBytes").and_then(AfJsonValue::as_f64) {
            s.ciphertext_bytes = x.max(0.0).round() as usize;
        }
        if let Some(x) = v.get("sharedSecretBytes").and_then(AfJsonValue::as_f64) {
            s.shared_secret_bytes = x.max(0.0).round() as usize;
        }
        if let Some(x) = v.get("thresholdT").and_then(AfJsonValue::as_f64) {
            s.threshold_t = x.max(0.0).round() as usize;
        }
        if let Some(x) = v.get("totalCustodiansN").and_then(AfJsonValue::as_f64) {
            s.total_custodians_n = x.max(0.0).round() as usize;
        }
        if let Some(b) = v.get("centralKeyEscrow").and_then(AfJsonValue::as_bool) {
            s.central_key_escrow = b;
        }
        if let Some(b) = v.get("privateKeyCloudEgress").and_then(AfJsonValue::as_bool) {
            s.private_key_cloud_egress = b;
        }
        if let Some(b) = v.get("offensiveCyberOrSurveillance").and_then(AfJsonValue::as_bool) {
            s.offensive_cyber_or_surveillance = b;
        }
        Ok(s)
    }
}

#[derive(Debug, Clone)]
pub struct PqcCivicCryptoAudit {
    pub vault_label: String,
    pub status: &'static str,
    pub passed: bool,
    pub fips203_mlkem_ok: bool,
    pub shamir_threshold_ok: bool,
    pub recovered_secret_m31: Option<i64>,
    pub forgery_free_consistent: bool,
    pub zero_escrow_and_peace_ok: bool,
    pub receipt_sha256: String,
    pub findings: Vec<String>,
}

/// Runs the fail-closed Post-Quantum NIST FIPS 203 `ML-KEM` + `Shamir (t, n)` civic security audit.
pub fn audit_pqc_civic_crypto(spec: &PqcCivicCryptoSpec) -> PqcCivicCryptoAudit {
    let mut findings = Vec::new();

    // 0. Zero-Escrow, Privacy & Peace Covenant
    let gov_ok = !spec.central_key_escrow
        && !spec.private_key_cloud_egress
        && spec.peaceful_civic_protection_only
        && !spec.offensive_cyber_or_surveillance;
    if !gov_ok {
        findings.push("covenant:key_escrow_cloud_egress_or_surveillance_breach".to_string());
    }

    // 1. NIST FIPS 203 ML-KEM Parameter, NTT Root & LWE Decryption Margin
    let math_ok = spec.pqc_fips203_enabled
        && mlkem_lwe_margin_ok_scalar(
            spec.mlkem_q,
            spec.mlkem_zeta,
            spec.lwe_noise_abs,
            spec.mlkem_param_k,
        ) == 1;
    let sizes_ok = match expected_mlkem_sizes(spec.mlkem_param_k) {
        Some((ek, ct, ss)) => {
            spec.encapsulation_key_bytes == ek
                && spec.ciphertext_bytes == ct
                && spec.shared_secret_bytes == ss
        }
        None => false,
    };
    let mlkem_ok = math_ok && sizes_ok;
    if !mlkem_ok {
        findings.push(crate::wasm_fmt!(
            "fips203:invalid_mlkem_params_ntt_sizes_or_lwe_noise(k={},q={},noise={})",
            spec.mlkem_param_k, spec.mlkem_q, spec.lwe_noise_abs
        ));
    }

    // 2. Shamir (t, n) Threshold Quorum, Recovery & Forgery Detection over GF(2^31 - 1)
    let quorum_ok = spec.threshold_t >= 2
        && spec.threshold_t <= spec.total_custodians_n
        && spec.submitted_shares.len() >= spec.threshold_t;
    if !quorum_ok {
        findings.push(crate::wasm_fmt!(
            "shamir:invalid_quorum_or_insufficient_shares(t={},n={},got={})",
            spec.threshold_t,
            spec.total_custodians_n,
            spec.submitted_shares.len()
        ));
    }

    let mut recovered_secret = None;
    let mut forgery_free = false;
    let shamir_ok = if quorum_ok {
        // Verify commitment hashes if supplied
        let commit_ok = if spec.committed_share_hashes.is_empty() {
            true
        } else if spec.committed_share_hashes.len() != spec.submitted_shares.len() {
            false
        } else {
            spec.submitted_shares
                .iter()
                .zip(spec.committed_share_hashes.iter())
                .all(|(&(x, y), h)| share_commitment_sha256(x, y).eq_ignore_ascii_case(h))
        };
        if !commit_ok {
            findings.push("shamir:share_sha256_commitment_tamper_detected".to_string());
        }

        // First t shares recover candidate secret; any extra shares MUST yield identical secret!
        match shamir_m31_recover_secret(&spec.submitted_shares[..spec.threshold_t]) {
            Err(e) => {
                findings.push(crate::wasm_fmt!("shamir:{}", e));
                false
            }
            Ok(s0) => {
                let mut consistent = true;
                for extra_idx in spec.threshold_t..spec.submitted_shares.len() {
                    let mut alt = Vec::with_capacity(spec.threshold_t);
                    alt.extend_from_slice(&spec.submitted_shares[..spec.threshold_t - 1]);
                    alt.push(spec.submitted_shares[extra_idx]);
                    match shamir_m31_recover_secret(&alt) {
                        Ok(s_alt) if s_alt == s0 => {}
                        _ => {
                            consistent = false;
                            findings.push(
                                "shamir:forged_share_cross_subset_discrepancy_detected".to_string(),
                            );
                            break;
                        }
                    }
                }
                recovered_secret = Some(s0);
                forgery_free = commit_ok && consistent;
                forgery_free
            }
        }
    } else {
        false
    };

    let passed = gov_ok && mlkem_ok && shamir_ok;
    let status = if !gov_ok {
        "BLOCKED_KEY_ESCROW_CLOUD_OR_SURVEILLANCE"
    } else if !mlkem_ok {
        "REJECTED_FIPS203_MLKEM_OR_LWE_NOISE"
    } else if !shamir_ok {
        "REJECTED_SHAMIR_QUORUM_OR_FORGED_SHARE"
    } else {
        "PQC_CIVIC_VAULT_VERIFIED"
    };

    let payload = format!(
        "lx8-pqc-civic-v1|{}|{}|k={}|t={}/{}|forgery_free={}",
        spec.vault_label, status, spec.mlkem_param_k, spec.threshold_t, spec.total_custodians_n, forgery_free
    );

    PqcCivicCryptoAudit {
        vault_label: spec.vault_label.clone(),
        status,
        passed,
        fips203_mlkem_ok: mlkem_ok,
        shamir_threshold_ok: shamir_ok,
        recovered_secret_m31: recovered_secret,
        forgery_free_consistent: forgery_free,
        zero_escrow_and_peace_ok: gov_ok,
        receipt_sha256: sha256_hex(payload.as_bytes()),
        findings,
    }
}

#[derive(Debug, Clone)]
pub struct PqcMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct PqcCivicCryptoBatteryReport {
    pub all_ok: bool,
    pub clean_recovered_secret_m31: i64,
    pub fips203_ntt_root_verified: bool,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub receipt_sha256: String,
    pub mutants: Vec<PqcMutantVerdict>,
}

/// Runs the canonical clean **ML-KEM-768 + Shamir 3-of-5** positive control and executes all
/// 16 adversarial mutants (`Q01`–`Q16`, `S_Mayo = 1.0000`).
pub fn run_pqc_civic_crypto_severe_testing_battery() -> PqcCivicCryptoBatteryReport {
    let base = PqcCivicCryptoSpec::canonical_civic_pqc_vault();
    let clean = audit_pqc_civic_crypto(&base);
    let ntt_ok = mlkem_lwe_margin_ok_scalar(MLKEM_Q, MLKEM_ZETA, 215, 3) == 1;

    let mut mutants = Vec::with_capacity(16);

    // Q01: Non-FIPS-203 composite modulus (`q = 3328`) rejected
    {
        let mut s = base.clone();
        s.mlkem_q = 3328;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q01",
            description: "Non-FIPS-203 modulus (q=3328 vs 3329) rejected",
            killed: !r.passed && !r.fips203_mlkem_ok,
        });
    }
    // Q02: Invalid NTT primitive root (`zeta = 2`) rejected
    {
        let mut s = base.clone();
        s.mlkem_zeta = 2;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q02",
            description: "Invalid ML-KEM NTT root (zeta=2 vs 17) rejected",
            killed: !r.passed && !r.fips203_mlkem_ok,
        });
    }
    // Q03: Module-LWE decryption noise overflow (`|e| = 900 >= 832`) caught
    {
        let mut s = base.clone();
        s.lwe_noise_abs = 900;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q03",
            description: "LWE decryption noise overflow (|e|=900 >= q/4=832) caught",
            killed: !r.passed && !r.fips203_mlkem_ok,
        });
    }
    // Q04: Truncated ML-KEM-768 encapsulation key (`1024 B` vs `1184 B`) rejected
    {
        let mut s = base.clone();
        s.encapsulation_key_bytes = 1024;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q04",
            description: "Truncated ML-KEM-768 encapsulation key (1024 vs 1184 B) caught",
            killed: !r.passed && !r.fips203_mlkem_ok,
        });
    }
    // Q05: Truncated ML-KEM-768 ciphertext (`768 B` vs `1088 B`) rejected
    {
        let mut s = base.clone();
        s.ciphertext_bytes = 768;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q05",
            description: "Truncated ML-KEM-768 ciphertext (768 vs 1088 B) caught",
            killed: !r.passed && !r.fips203_mlkem_ok,
        });
    }
    // Q06: Quantum-vulnerable classical-only downgrade (`pqc_fips203_enabled = false`) blocked
    {
        let mut s = base.clone();
        s.pqc_fips203_enabled = false;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q06",
            description: "Quantum-vulnerable classical-only downgrade blocked",
            killed: !r.passed && !r.fips203_mlkem_ok,
        });
    }
    // Q07: Trivial single-point-of-failure threshold (`t = 1`) rejected
    {
        let mut s = base.clone();
        s.threshold_t = 1;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q07",
            description: "Trivial single-custodian threshold (t=1) rejected",
            killed: !r.passed && !r.shamir_threshold_ok,
        });
    }
    // Q08: Impossible quorum (`t = 6 > n = 5`) rejected
    {
        let mut s = base.clone();
        s.threshold_t = 6;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q08",
            description: "Impossible Shamir quorum (t=6 > n=5) rejected",
            killed: !r.passed && !r.shamir_threshold_ok,
        });
    }
    // Q09: Duplicate share x-coordinate causing singular Vandermonde matrix rejected
    {
        let mut s = base.clone();
        s.submitted_shares[1].0 = s.submitted_shares[0].0;
        s.committed_share_hashes.clear();
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q09",
            description: "Duplicate Shamir share x-coordinate (singular matrix) rejected",
            killed: !r.passed && !r.shamir_threshold_ok,
        });
    }
    // Q10: Zero x-coordinate share (`x = 0` directly leaking secret `f(0)`) blocked
    {
        let mut s = base.clone();
        s.submitted_shares[0].0 = 0;
        s.committed_share_hashes.clear();
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q10",
            description: "Secret-leaking x=0 Shamir share blocked fail-closed",
            killed: !r.passed && !r.shamir_threshold_ok,
        });
    }
    // Q11: Single forged share (`y_4 + 1 mod M31`) caught by cross-subset consistency!
    {
        let mut s = base.clone();
        s.submitted_shares[3].1 = (s.submitted_shares[3].1 + 1) % SHAMIR_M31_PRIME;
        s.committed_share_hashes.clear(); // even without hashes, t+1 cross-subset catches forgery!
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q11",
            description: "Single forged Shamir share caught by cross-subset Lagrange check",
            killed: !r.passed && !r.shamir_threshold_ok && !r.forgery_free_consistent,
        });
    }
    // Q12: Insufficient shares (`2` submitted when `t = 3`) refused fail-closed
    {
        let mut s = base.clone();
        s.submitted_shares.truncate(2);
        s.committed_share_hashes.truncate(2);
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q12",
            description: "Insufficient Shamir shares (2 < t=3) refused fail-closed",
            killed: !r.passed && !r.shamir_threshold_ok,
        });
    }
    // Q13: Centralized third-party key escrow blocked
    {
        let mut s = base.clone();
        s.central_key_escrow = true;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q13",
            description: "Centralized key escrow backdoor blocked by Sovereignty Lock",
            killed: !r.passed
                && !r.zero_escrow_and_peace_ok
                && r.status == "BLOCKED_KEY_ESCROW_CLOUD_OR_SURVEILLANCE",
        });
    }
    // Q14: Private-key / custodian-share cloud upload blocked
    {
        let mut s = base.clone();
        s.private_key_cloud_egress = true;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q14",
            description: "Private-key / share cloud egress blocked by Zero-Cloud rule",
            killed: !r.passed && !r.zero_escrow_and_peace_ok,
        });
    }
    // Q15: Weak 128-bit (`16 B`) shared secret instead of FIPS 203 `32 B` rejected
    {
        let mut s = base.clone();
        s.shared_secret_bytes = 16;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q15",
            description: "Truncated 16-byte shared secret (vs FIPS 203 32 B) rejected",
            killed: !r.passed && !r.fips203_mlkem_ok,
        });
    }
    // Q16: Offensive cyber or mass-surveillance misuse blocked by Lx8 Peace Covenant
    {
        let mut s = base;
        s.offensive_cyber_or_surveillance = true;
        let r = audit_pqc_civic_crypto(&s);
        mutants.push(PqcMutantVerdict {
            id: "Q16",
            description: "Offensive cyber / surveillance misuse blocked by Peace Covenant",
            killed: !r.passed && !r.zero_escrow_and_peace_ok,
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let clean_secret = clean.recovered_secret_m31.unwrap_or(-1);
    let all_ok = clean.passed && clean_secret == 424_242 && ntt_ok && mutants_killed == mutants_total;

    let payload = format!(
        "lx8-pqc-civic-battery-v1|secret={clean_secret}|ntt={ntt_ok}|mut={mutants_killed}/{mutants_total}"
    );

    PqcCivicCryptoBatteryReport {
        all_ok,
        clean_recovered_secret_m31: clean_secret,
        fips203_ntt_root_verified: ntt_ok,
        mutants_killed,
        mutants_total,
        mayo_severity,
        receipt_sha256: sha256_hex(payload.as_bytes()),
        mutants,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pqc_mlkem_and_shamir_m31_battery_passes_and_kills_all_16_traps() {
        let rep = run_pqc_civic_crypto_severe_testing_battery();
        assert!(rep.fips203_ntt_root_verified);
        assert_eq!(rep.clean_recovered_secret_m31, 424_242);
        assert_eq!(rep.mutants_killed, 16);
        assert_eq!(rep.mutants_total, 16);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);

        // Verify JSON vault parsing catches central key escrow & LWE noise overflow
        let bad_vault = r#"{"vaultLabel":"escrowed","lweNoiseAbs":950,"centralKeyEscrow":true}"#;
        let parsed = PqcCivicCryptoSpec::from_json_str(bad_vault).expect("parse PQC JSON");
        let a = audit_pqc_civic_crypto(&parsed);
        assert!(!a.passed && !a.fips203_mlkem_ok && !a.zero_escrow_and_peace_ok);
    }
}
