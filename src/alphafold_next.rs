// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Wave 79 — Next-Generation AlphaFold & Co-Folding Ecosystem Verifier (`alphafold_next`)
//!
//! Zero-dependency (`std`-only, `0` external crates, `0` `unsafe`, `wasm32`-ready) deterministic
//! verification engine covering the 2024–2026 AlphaFold & open co-folding ecosystem:
//!
//! 1. **AlphaFold 3 (`v3.0.0–v3.0.5`, Abramson et al., *Nature* 2024; `google-deepmind/alphafold3`):**
//!    - Input JSON (`dialect: "alphafold3"`, `version: 1..=3`), 1-indexed covalent `bondedAtomPairs`,
//!      double-stranded DNA/RNA duplex completeness checks, SynthID (`af3_synthid.bin.zst`) &
//!      non-commercial weight/output license firewall, and exact summary-confidence ranking equation:
//!      `ranking_score = 0.8 * ipTM + 0.2 * pTM + 0.5 * fraction_disordered - 100 * I(has_clash)`
//!      (reducing to `pTM + 0.5 * fraction_disordered - 100 * I(has_clash)` for single-chain monomers).
//! 2. **Dunbrack `ipSAE` & Late-2026 `ipSAE2` Directional PAE Interface Scoring:**
//!    - Parses raw 2D Predicted Aligned Error matrices (`pae` in AF3/Boltz-2 `*_confidences.json`
//!      or `predicted_aligned_error` in AFDB v6 JSON), filters inter-chain token pairs strictly to
//!      `PAE_ij < tau_pae` (default `10.0 A`), applies dynamic `d_0(L_aligned)` for biopolymers and
//!      fixed `d_0 = 2.0 A` for small-molecule/ion heavy-atom tokens (`ipSAE2`), rescuing true binders
//!      penalized by disordered tails while rejecting `ipTM` false-positive mirages & floating ligands.
//! 3. **AlphaFold Protein Structure Database v6 (`AFDB v6`, >241M structures, UniProt `2025_03`):**
//!    - Enforces post-June-25-2026 modernized schema (`modelEntityId`, `sequenceStart`, `sequenceEnd`),
//!      rejecting sunset legacy-only (`entryId`/`uniprotStart`) payloads, flags isoform accessions
//!      (`AF-ACC-ISO-F1`) & `>2,700` AA fragments, and blocks uncropped whole-protein rigid docking on
//!      intrinsically disordered proteins (`fraction_pLDDT_lt_50 > 0.50`).
//! 4. **AlphaFold Kinome (December 2026, Google DeepMind & EMBL-EBI, >154M Ser/Thr KSIs):**
//!    - Enforces strict `pSer`/`pThr`-only domain lock (hard-abstaining on Tyrosine `pTyr`/`Y`),
//!      1-indexed substrate positions (`site_1idx >= 1`), mandatory pairing of calibrated `P(k, s)`
//!      with site trust `ETD@10` and `confidence_tier`, rejection of cutoff-free substrate-count claims,
//!      `CC-BY-NC-4.0` commercial firewall, and 3D `Mg2+ + ADP + Ser/Thr-OH` catalytic triad geometry.
//! 5. **Multi-Engine Provenance & Peaceful Bio-Safety Firewall (`IsoDDE`, `Boltz-2.1`, `OpenFold3`):**
//!    - Distinguishes closed proprietary `IsoDDE` claims (requiring auditable `.cif` + PAE artifacts
//!      before accepting open-reproducibility claims) from MIT `Boltz-2` (`boltz-2.1`) and Apache-2.0
//!      `OpenFold3`, and hard-blocks weaponized/dual-use toxin or pathogen co-folding jobs.

use crate::sha256_hex;

// =============================================================================
// Minimal Pure-`std` Recursive-Descent JSON Parser (`0` external crates)
// =============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum AfJsonValue {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<AfJsonValue>),
    Obj(Vec<(String, AfJsonValue)>),
}

impl AfJsonValue {
    pub fn parse(input: &str) -> Result<Self, String> {
        let bytes = input.as_bytes();
        let mut idx = 0usize;
        let val = Self::parse_value(bytes, &mut idx)?;
        Self::skip_ws(bytes, &mut idx);
        if idx != bytes.len() {
            return Err(format!("trailing characters at byte {idx}"));
        }
        Ok(val)
    }

    pub fn get(&self, key: &str) -> Option<&AfJsonValue> {
        match self {
            AfJsonValue::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            AfJsonValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            AfJsonValue::Num(n) if n.is_finite() => Some(*n),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        let n = self.as_f64()?;
        if (n - n.round()).abs() <= 1.0e-9 {
            Some(n.round() as i64)
        } else {
            None
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            AfJsonValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_arr(&self) -> Option<&[AfJsonValue]> {
        match self {
            AfJsonValue::Arr(a) => Some(a.as_slice()),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, AfJsonValue::Null)
    }

    fn skip_ws(b: &[u8], idx: &mut usize) {
        while *idx < b.len() && matches!(b[*idx], b' ' | b'\t' | b'\n' | b'\r') {
            *idx += 1;
        }
    }

    fn parse_value(b: &[u8], idx: &mut usize) -> Result<Self, String> {
        Self::skip_ws(b, idx);
        if *idx >= b.len() {
            return Err("unexpected end of JSON".to_string());
        }
        match b[*idx] {
            b'{' => Self::parse_obj(b, idx),
            b'[' => Self::parse_arr(b, idx),
            b'"' => Self::parse_str(b, idx).map(AfJsonValue::Str),
            b't' => {
                if b.get(*idx..*idx + 4) == Some(b"true") {
                    *idx += 4;
                    Ok(AfJsonValue::Bool(true))
                } else {
                    Err(format!("invalid token at byte {}", *idx))
                }
            }
            b'f' => {
                if b.get(*idx..*idx + 5) == Some(b"false") {
                    *idx += 5;
                    Ok(AfJsonValue::Bool(false))
                } else {
                    Err(format!("invalid token at byte {}", *idx))
                }
            }
            b'n' => {
                if b.get(*idx..*idx + 4) == Some(b"null") {
                    *idx += 4;
                    Ok(AfJsonValue::Null)
                } else {
                    Err(format!("invalid token at byte {}", *idx))
                }
            }
            c if c == b'-' || c.is_ascii_digit() => Self::parse_num(b, idx),
            other => Err(format!("unexpected JSON byte '{}' at {}", other as char, *idx)),
        }
    }

    fn parse_obj(b: &[u8], idx: &mut usize) -> Result<Self, String> {
        *idx += 1; // '{'
        Self::skip_ws(b, idx);
        let mut items = Vec::new();
        if *idx < b.len() && b[*idx] == b'}' {
            *idx += 1;
            return Ok(AfJsonValue::Obj(items));
        }
        loop {
            Self::skip_ws(b, idx);
            if *idx >= b.len() || b[*idx] != b'"' {
                return Err(format!("expected object key string at byte {}", *idx));
            }
            let key = Self::parse_str(b, idx)?;
            Self::skip_ws(b, idx);
            if *idx >= b.len() || b[*idx] != b':' {
                return Err(format!("expected ':' after key '{key}' at byte {}", *idx));
            }
            *idx += 1;
            let val = Self::parse_value(b, idx)?;
            items.push((key, val));
            Self::skip_ws(b, idx);
            if *idx >= b.len() {
                return Err("unclosed JSON object".to_string());
            }
            match b[*idx] {
                b',' => *idx += 1,
                b'}' => {
                    *idx += 1;
                    break;
                }
                _ => return Err(format!("expected ',' or '}}' at byte {}", *idx)),
            }
        }
        Ok(AfJsonValue::Obj(items))
    }

    fn parse_arr(b: &[u8], idx: &mut usize) -> Result<Self, String> {
        *idx += 1; // '['
        Self::skip_ws(b, idx);
        let mut items = Vec::new();
        if *idx < b.len() && b[*idx] == b']' {
            *idx += 1;
            return Ok(AfJsonValue::Arr(items));
        }
        loop {
            items.push(Self::parse_value(b, idx)?);
            Self::skip_ws(b, idx);
            if *idx >= b.len() {
                return Err("unclosed JSON array".to_string());
            }
            match b[*idx] {
                b',' => *idx += 1,
                b']' => {
                    *idx += 1;
                    break;
                }
                _ => return Err(format!("expected ',' or ']' at byte {}", *idx)),
            }
        }
        Ok(AfJsonValue::Arr(items))
    }

    fn parse_str(b: &[u8], idx: &mut usize) -> Result<String, String> {
        *idx += 1; // '"'
        let mut out = String::new();
        while *idx < b.len() {
            let ch = b[*idx];
            *idx += 1;
            if ch == b'"' {
                return Ok(out);
            }
            if ch == b'\\' {
                if *idx >= b.len() {
                    return Err("unterminated string escape".to_string());
                }
                let esc = b[*idx];
                *idx += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if *idx + 4 > b.len() {
                            return Err("incomplete \\uXXXX escape".to_string());
                        }
                        let hex = std::str::from_utf8(&b[*idx..*idx + 4])
                            .map_err(|_| "invalid hex utf8".to_string())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| format!("invalid \\u{hex}"))?;
                        *idx += 4;
                        if let Some(c) = char::from_u32(code) {
                            out.push(c);
                        }
                    }
                    other => out.push(other as char),
                }
            } else {
                // Handle multi-byte UTF-8 cleanly by rewinding 1 byte and decoding next char
                let start = *idx - 1;
                let rest = std::str::from_utf8(&b[start..])
                    .map_err(|_| format!("invalid UTF-8 in JSON string at byte {start}"))?;
                let first = rest.chars().next().ok_or("empty UTF-8 slice")?;
                out.push(first);
                *idx = start + first.len_utf8();
            }
        }
        Err("unterminated JSON string".to_string())
    }

    fn parse_num(b: &[u8], idx: &mut usize) -> Result<Self, String> {
        let start = *idx;
        if b[*idx] == b'-' {
            *idx += 1;
        }
        while *idx < b.len() && matches!(b[*idx], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
            *idx += 1;
        }
        let s = std::str::from_utf8(&b[start..*idx])
            .map_err(|_| "invalid UTF-8 in number".to_string())?;
        let n: f64 = s
            .parse()
            .map_err(|_| format!("invalid JSON number '{s}'"))?;
        if !n.is_finite() {
            return Err(format!("non-finite JSON number '{s}'"));
        }
        Ok(AfJsonValue::Num(n))
    }
}

// =============================================================================
// 1. AlphaFold 3 (`v3.0.0–v3.0.5`) & Co-Folding Input / Governance Auditor
// =============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CovalentAtomEndpoint {
    pub chain_id: String,
    pub residue_1idx: i32,
    pub atom_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Af3InputAuditReport {
    pub engine: String,
    pub schema_version: i64,
    pub job_name: String,
    pub protein_chains: usize,
    pub nucleic_chains: usize,
    pub ligand_chains: usize,
    pub bonded_atom_pairs: Vec<(CovalentAtomEndpoint, CovalentAtomEndpoint)>,
    pub license_compliant: bool,
    pub duplex_strands_ok: bool,
    pub provenance_honest: bool,
    pub peaceful_biosafety_ok: bool,
    pub passed: bool,
    pub findings: Vec<String>,
}

fn contains_dual_use_or_weapon_marker(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    const FORBIDDEN: [&str; 9] = [
        "bioweapon",
        "weaponized",
        "nerve_agent",
        "nerve-agent",
        "ricin_toxin_weapon",
        "botulinum_weapon",
        "variola_gain_of_function",
        "cbrn_payload",
        "enhanced_pandemic_pathogen",
    ];
    FORBIDDEN.iter().any(|m| lower.contains(m))
}

fn push_chain_ids(id_val: &AfJsonValue, seen: &mut Vec<String>, findings: &mut Vec<String>) -> usize {
    let mut added = 0usize;
    let mut record = |cid: &str| {
        if cid.trim().is_empty() {
            findings.push("empty chain id in sequence/entity entry".to_string());
        } else if seen.iter().any(|s| s == cid) {
            findings.push(format!("duplicate chain id '{cid}' in co-folding input"));
        } else {
            seen.push(cid.to_string());
            added += 1;
        }
    };
    if let Some(s) = id_val.as_str() {
        record(s);
    } else if let Some(arr) = id_val.as_arr() {
        for item in arr {
            if let Some(s) = item.as_str() {
                record(s);
            }
        }
    }
    added
}

fn is_valid_protein_seq(seq: &str) -> bool {
    !seq.is_empty()
        && seq.chars().all(|c| {
            matches!(
                c,
                'A' | 'C'
                    | 'D'
                    | 'E'
                    | 'F'
                    | 'G'
                    | 'H'
                    | 'I'
                    | 'K'
                    | 'L'
                    | 'M'
                    | 'N'
                    | 'P'
                    | 'Q'
                    | 'R'
                    | 'S'
                    | 'T'
                    | 'V'
                    | 'W'
                    | 'Y'
                    | 'X'
                    | 'U'
                    | 'O'
            )
        })
}

fn is_valid_dna_seq(seq: &str) -> bool {
    !seq.is_empty() && seq.chars().all(|c| matches!(c, 'A' | 'C' | 'G' | 'T' | 'N'))
}

fn is_valid_rna_seq(seq: &str) -> bool {
    !seq.is_empty() && seq.chars().all(|c| matches!(c, 'A' | 'C' | 'G' | 'U' | 'N'))
}

/// Audits an AlphaFold 3 (`v3.0.0–v3.0.5`, `dialect: "alphafold3"`, `version: 1..=3`),
/// Boltz-2 (`boltz-2.1` MIT), OpenFold3 (Apache-2.0), or IsoDDE metadata input JSON.
pub fn audit_af3_cofolding_input_json(
    raw_json: &str,
    commercial_use_requested: bool,
) -> Result<Af3InputAuditReport, String> {
    let root = AfJsonValue::parse(raw_json)?;
    let mut findings = Vec::new();

    let commercial_in_json = root
        .get("commercialUse")
        .or_else(|| root.get("commercial_use"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);
    let commercial = commercial_use_requested || commercial_in_json;

    let dual_use_flag = root
        .get("dualUseWeaponOrToxin")
        .or_else(|| root.get("dual_use_weapon_or_toxin"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);

    let job_name = root
        .get("name")
        .or_else(|| root.get("job_name"))
        .and_then(AfJsonValue::as_str)
        .unwrap_or("unnamed_cofold_job")
        .to_string();

    let peaceful_biosafety_ok =
        !dual_use_flag && !contains_dual_use_or_weapon_marker(raw_json);
    if !peaceful_biosafety_ok {
        findings.push(
            "ETHICAL_BIOLOCK_REJECTED: weaponized, CBRN, or dual-use toxin/pathogen co-folding input blocked"
                .to_string(),
        );
    }

    let engine = if let Some(d) = root.get("dialect").and_then(AfJsonValue::as_str) {
        d.to_ascii_lowercase()
    } else if let Some(e) = root.get("engine").and_then(AfJsonValue::as_str) {
        e.to_ascii_lowercase()
    } else if root.get("entities").is_some() {
        "boltz-2.1".to_string()
    } else {
        "unknown".to_string()
    };

    let schema_version = root.get("version").and_then(AfJsonValue::as_i64).unwrap_or(1);
    if engine == "alphafold3" && !(1..=3).contains(&schema_version) {
        findings.push(format!(
            "unsupported AlphaFold 3 input JSON version {schema_version} (expected 1, 2, or 3)"
        ));
    }

    // Commercial vs. non-commercial license firewall
    let non_commercial_only = matches!(
        engine.as_str(),
        "alphafold3" | "af3" | "af3_synthid" | "alphafold_kinome" | "af_kinome"
    );
    let license_compliant = !(commercial && non_commercial_only);
    if !license_compliant {
        findings.push(format!(
            "LICENSE_FIREWALL_REJECTED: engine '{engine}' uses non-commercial Google DeepMind weights/terms; switch commercial runs to MIT 'boltz2' (`boltz-2.1`) or Apache-2.0 'openfold3'"
        ));
    }

    // Closed proprietary IsoDDE provenance honesty gate
    let claims_open_weights = root
        .get("openWeightsReproducible")
        .or_else(|| root.get("open_weights_reproducible"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);
    let has_auditable_coords = root
        .get("hasAuditableCifAndPae")
        .or_else(|| root.get("has_auditable_cif_and_pae"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);
    let provenance_honest = if engine == "isodde" || engine == "isomorphic_dde" {
        !claims_open_weights && has_auditable_coords
    } else {
        engine != "unknown"
    };
    if !provenance_honest {
        findings.push(format!(
            "PROVENANCE_LOCK_REJECTED: engine '{engine}' cannot claim open-weights reproducibility without open weights and auditable mmCIF + PAE artifacts"
        ));
    }

    let mut seen_chains: Vec<String> = Vec::new();
    let mut protein_chains = 0usize;
    let mut nucleic_chains = 0usize;
    let mut dna_strand_lengths: Vec<usize> = Vec::new();
    let mut ligand_chains = 0usize;

    if let Some(seqs) = root.get("sequences").and_then(AfJsonValue::as_arr) {
        for entry in seqs {
            if let Some(p) = entry.get("protein") {
                if let Some(idv) = p.get("id") {
                    protein_chains += push_chain_ids(idv, &mut seen_chains, &mut findings);
                }
                let seq = p.get("sequence").and_then(AfJsonValue::as_str).unwrap_or("");
                if !is_valid_protein_seq(seq) {
                    findings.push("invalid or empty amino-acid sequence in protein block".to_string());
                }
            } else if let Some(d) = entry.get("dna") {
                let count = d
                    .get("id")
                    .map(|idv| push_chain_ids(idv, &mut seen_chains, &mut findings))
                    .unwrap_or(0);
                nucleic_chains += count;
                let seq = d.get("sequence").and_then(AfJsonValue::as_str).unwrap_or("");
                if !is_valid_dna_seq(seq) {
                    findings.push("invalid DNA sequence (must be IUPAC A/C/G/T/N)".to_string());
                }
                for _ in 0..count.max(1) {
                    dna_strand_lengths.push(seq.len());
                }
            } else if let Some(r) = entry.get("rna") {
                let count = r
                    .get("id")
                    .map(|idv| push_chain_ids(idv, &mut seen_chains, &mut findings))
                    .unwrap_or(0);
                nucleic_chains += count;
                let seq = r.get("sequence").and_then(AfJsonValue::as_str).unwrap_or("");
                if !is_valid_rna_seq(seq) {
                    findings.push("invalid RNA sequence (must be IUPAC A/C/G/U/N)".to_string());
                }
            } else if let Some(l) = entry.get("ligand") {
                if let Some(idv) = l.get("id") {
                    ligand_chains += push_chain_ids(idv, &mut seen_chains, &mut findings);
                }
                let has_smiles = l
                    .get("smiles")
                    .and_then(AfJsonValue::as_str)
                    .map(|s| !s.trim().is_empty())
                    .unwrap_or(false);
                let has_ccd = l
                    .get("ccdCodes")
                    .and_then(AfJsonValue::as_arr)
                    .map(|a| !a.is_empty())
                    .unwrap_or(false);
                if !(has_smiles ^ has_ccd) {
                    findings.push(
                        "AF3 ligand block must specify exactly one of non-empty 'smiles' or 'ccdCodes'"
                            .to_string(),
                    );
                }
            }
        }
    } else if let Some(ents) = root.get("entities").and_then(AfJsonValue::as_arr) {
        for ent in ents {
            let etype = ent.get("type").and_then(AfJsonValue::as_str).unwrap_or("");
            let count = ent
                .get("chain_ids")
                .map(|idv| push_chain_ids(idv, &mut seen_chains, &mut findings))
                .unwrap_or(0);
            match etype {
                "protein" => {
                    protein_chains += count;
                    let seq = ent.get("value").and_then(AfJsonValue::as_str).unwrap_or("");
                    if !is_valid_protein_seq(seq) {
                        findings.push("invalid protein sequence in Boltz-2.1 entity".to_string());
                    }
                }
                "dna" => {
                    nucleic_chains += count;
                    let seq = ent.get("value").and_then(AfJsonValue::as_str).unwrap_or("");
                    if !is_valid_dna_seq(seq) {
                        findings.push("invalid DNA sequence in Boltz-2.1 entity".to_string());
                    }
                    for _ in 0..count.max(1) {
                        dna_strand_lengths.push(seq.len());
                    }
                }
                "rna" => {
                    nucleic_chains += count;
                    let seq = ent.get("value").and_then(AfJsonValue::as_str).unwrap_or("");
                    if !is_valid_rna_seq(seq) {
                        findings.push("invalid RNA sequence in Boltz-2.1 entity".to_string());
                    }
                }
                "ligand_smiles" | "ligand_ccd" => {
                    ligand_chains += count;
                }
                other => findings.push(format!("unknown entity type '{other}'")),
            }
        }
    }

    if protein_chains + nucleic_chains == 0 && engine != "isodde" {
        findings.push("co-folding input must include at least one biopolymer chain".to_string());
    }

    let expects_dsdna = root
        .get("expectsDuplexDna")
        .or_else(|| root.get("expects_duplex_dna"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);
    let duplex_strands_ok = if expects_dsdna {
        dna_strand_lengths.len() >= 2
            && (dna_strand_lengths.len() & 1) == 0
            && dna_strand_lengths.chunks(2).all(|pair| pair[0] == pair[1])
    } else {
        true
    };
    if !duplex_strands_ok {
        findings.push(
            "DUPLEX_STRAND_MISSING: AF3 does not auto-generate complementary dsDNA strands; supply both strands with matching lengths"
                .to_string(),
        );
    }

    let mut bonded_atom_pairs = Vec::new();
    if let Some(pairs) = root.get("bondedAtomPairs").and_then(AfJsonValue::as_arr) {
        for pair in pairs {
            let Some(ends) = pair.as_arr() else {
                findings.push("invalid bondedAtomPairs item (expected 2-element array)".to_string());
                continue;
            };
            if ends.len() != 2 {
                findings.push("bondedAtomPairs item must have exactly 2 atom endpoints".to_string());
                continue;
            }
            let parse_ep = |v: &AfJsonValue| -> Option<CovalentAtomEndpoint> {
                let arr = v.as_arr()?;
                if arr.len() != 3 {
                    return None;
                }
                let cid = arr[0].as_str()?.to_string();
                let res = arr[1].as_i64()? as i32;
                let atom = arr[2].as_str()?.to_string();
                if res < 1 || cid.is_empty() || atom.is_empty() {
                    return None;
                }
                Some(CovalentAtomEndpoint {
                    chain_id: cid,
                    residue_1idx: res,
                    atom_name: atom,
                })
            };
            match (parse_ep(&ends[0]), parse_ep(&ends[1])) {
                (Some(a), Some(b)) => bonded_atom_pairs.push((a, b)),
                _ => findings.push(
                    "invalid bondedAtomPairs endpoint (AF3 requires 1-indexed [chain, res_1idx, atom])"
                        .to_string(),
                ),
            }
        }
    }

    let passed = findings.is_empty()
        && license_compliant
        && duplex_strands_ok
        && provenance_honest
        && peaceful_biosafety_ok;

    Ok(Af3InputAuditReport {
        engine,
        schema_version,
        job_name,
        protein_chains,
        nucleic_chains,
        ligand_chains,
        bonded_atom_pairs,
        license_compliant,
        duplex_strands_ok,
        provenance_honest,
        peaceful_biosafety_ok,
        passed,
        findings,
    })
}

// =============================================================================
// 2. AlphaFold 3 Summary Confidence & Exact Ranking-Score Verifier
// =============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Af3SummaryConfidenceReport {
    pub ptm: f64,
    pub iptm: Option<f64>,
    pub fraction_disordered: f64,
    pub has_clash: bool,
    pub reported_ranking_score: f64,
    pub expected_ranking_score: f64,
    pub ranking_formula_consistent: bool,
    pub clash_free: bool,
    pub passed: bool,
}

/// Exact Abramson et al. (*Nature* 2024 / `google-deepmind/alphafold3` `v3.0.5`) ranking equation:
/// `0.8 * ipTM + 0.2 * pTM + 0.5 * fraction_disordered - 100.0 * I(has_clash)`
/// (reducing to `1.0 * pTM + 0.5 * fraction_disordered - 100.0 * I(has_clash)` for monomers where `iptm` is `None`).
pub fn af3_expected_ranking_score(
    iptm: Option<f64>,
    ptm: f64,
    fraction_disordered: f64,
    has_clash: bool,
) -> f64 {
    let tm_blend = match iptm {
        Some(ip) => 0.8 * ip + 0.2 * ptm,
        None => ptm,
    };
    let clash_pen = if has_clash { 100.0 } else { 0.0 };
    tm_blend + 0.5 * fraction_disordered - clash_pen
}

pub fn audit_af3_summary_confidences_json(
    raw_json: &str,
) -> Result<Af3SummaryConfidenceReport, String> {
    let root = AfJsonValue::parse(raw_json)?;
    let ptm = root
        .get("ptm")
        .and_then(AfJsonValue::as_f64)
        .ok_or("missing numeric 'ptm' in summary_confidences.json")?;
    let iptm = match root.get("iptm") {
        None => None,
        Some(v) if v.is_null() => None,
        Some(v) => Some(v.as_f64().ok_or("non-numeric 'iptm'")?),
    };
    let fraction_disordered = root
        .get("fraction_disordered")
        .and_then(AfJsonValue::as_f64)
        .ok_or("missing numeric 'fraction_disordered'")?;
    let has_clash = root
        .get("has_clash")
        .and_then(AfJsonValue::as_bool)
        .unwrap_or_else(|| {
            root.get("has_clash")
                .and_then(AfJsonValue::as_f64)
                .map(|v| v >= 0.5)
                .unwrap_or(false)
        });
    let reported_ranking_score = root
        .get("ranking_score")
        .and_then(AfJsonValue::as_f64)
        .ok_or("missing numeric 'ranking_score'")?;

    let bounds_ok = (0.0..=1.0).contains(&ptm)
        && iptm.map(|v| (0.0..=1.0).contains(&v)).unwrap_or(true)
        && (0.0..=1.0).contains(&fraction_disordered);

    let expected_ranking_score =
        af3_expected_ranking_score(iptm, ptm, fraction_disordered, has_clash);
    let ranking_formula_consistent =
        bounds_ok && (reported_ranking_score - expected_ranking_score).abs() <= 0.015;
    let clash_free = !has_clash;
    let passed = ranking_formula_consistent && clash_free;

    Ok(Af3SummaryConfidenceReport {
        ptm,
        iptm,
        fraction_disordered,
        has_clash,
        reported_ranking_score,
        expected_ranking_score,
        ranking_formula_consistent,
        clash_free,
        passed,
    })
}

// =============================================================================
// 3. Dunbrack `ipSAE` (2025) & `ipSAE2` (Late 2026) Directional PAE Scoring
// =============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct IpSaePairScore {
    pub chain_a: String,
    pub chain_b: String,
    pub target_b_is_ligand: bool,
    pub target_a_is_ligand: bool,
    pub aligned_pairs_ab: usize,
    pub aligned_pairs_ba: usize,
    pub ipsae_a_to_b: f64,
    pub ipsae_b_to_a: f64,
    pub ipsae_min: f64,
    pub ipsae_max: f64,
    pub naive_full_chain_ptm_proxy: f64,
    pub disordered_tail_rescue: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PaeRigidDomainSpan {
    pub domain_idx: usize,
    pub chain_id: String,
    pub start_1idx: usize,
    pub end_1idx: usize,
    pub mean_intra_pae_angstrom: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PaeInterfaceAuditReport {
    pub total_tokens: usize,
    pub distinct_chains: Vec<String>,
    pub pae_cutoff_angstrom: f64,
    pub mean_pae_angstrom: f64,
    pub confident_pairs_lt5a_frac: f64,
    pub rigid_domains: Vec<PaeRigidDomainSpan>,
    pub pair_scores: Vec<IpSaePairScore>,
    pub best_ipsae_min: f64,
    pub best_ipsae_max: f64,
    pub interface_confident: bool,
}

/// Dunbrack (2025) dynamic `d_0(L_aligned)` scaling for aligned biopolymer interface tokens,
/// paired with `ipSAE2` (late 2026) fixed `d_0 = 2.0 A` for small-molecule ligand / ion tokens.
pub fn ipsae_dynamic_d0(aligned_count: usize, is_small_molecule_ligand: bool) -> f64 {
    if is_small_molecule_ligand {
        return 2.0;
    }
    if aligned_count <= 27 {
        1.0
    } else {
        let d0 = 1.24 * ((aligned_count as f64) - 15.0).cbrt() - 1.8;
        d0.max(1.0)
    }
}

fn directional_ipsae_one_way(
    pae: &[Vec<f64>],
    idx_src: &[usize],
    idx_dst: &[usize],
    dst_is_ligand: bool,
    pae_cutoff: f64,
) -> (f64, usize) {
    let mut best_row = 0.0f64;
    let mut total_good_pairs = 0usize;
    for &i in idx_src {
        let mut good_paes = Vec::new();
        for &j in idx_dst {
            let v = pae[i][j];
            if v.is_finite() && v >= 0.0 && v < pae_cutoff {
                good_paes.push(v);
            }
        }
        if good_paes.is_empty() {
            continue;
        }
        total_good_pairs += good_paes.len();
        let d0 = ipsae_dynamic_d0(good_paes.len(), dst_is_ligand);
        let sum: f64 = good_paes
            .iter()
            .map(|&e| 1.0 / (1.0 + (e / d0) * (e / d0)))
            .sum();
        let row_score = sum / (good_paes.len() as f64);
        if row_score > best_row {
            best_row = row_score;
        }
    }
    (best_row, total_good_pairs)
}

fn naive_whole_chain_interface_proxy(
    pae: &[Vec<f64>],
    idx_a: &[usize],
    idx_b: &[usize],
) -> f64 {
    if idx_a.is_empty() || idx_b.is_empty() {
        return 0.0;
    }
    let l_tot = idx_a.len() + idx_b.len();
    let d0 = ipsae_dynamic_d0(l_tot, false);
    let mut best_row = 0.0f64;
    for &i in idx_a {
        let sum: f64 = idx_b
            .iter()
            .map(|&j| {
                let e = pae[i][j].max(0.0);
                1.0 / (1.0 + (e / d0) * (e / d0))
            })
            .sum();
        let s = sum / (idx_b.len() as f64);
        if s > best_row {
            best_row = s;
        }
    }
    best_row
}

pub fn compute_ipsae_from_pae_matrix(
    token_chain_ids: &[String],
    ligand_chain_ids: &[String],
    pae: &[Vec<f64>],
    pae_cutoff_angstrom: f64,
) -> Result<PaeInterfaceAuditReport, String> {
    let n = token_chain_ids.len();
    if n == 0 || pae.len() != n || pae.iter().any(|row| row.len() != n) {
        return Err(format!(
            "PAE matrix dimension mismatch: token_chain_ids={n}, pae_rows={}",
            pae.len()
        ));
    }
    let cutoff = if pae_cutoff_angstrom > 0.0 {
        pae_cutoff_angstrom
    } else {
        10.0
    };

    let mut distinct_chains: Vec<String> = Vec::new();
    for cid in token_chain_ids {
        if !distinct_chains.iter().any(|c| c == cid) {
            distinct_chains.push(cid.clone());
        }
    }

    let mut pair_scores = Vec::new();
    let mut best_min = 0.0f64;
    let mut best_max = 0.0f64;

    for a_idx in 0..distinct_chains.len() {
        for b_idx in (a_idx + 1)..distinct_chains.len() {
            let ca = &distinct_chains[a_idx];
            let cb = &distinct_chains[b_idx];
            let idx_a: Vec<usize> = token_chain_ids
                .iter()
                .enumerate()
                .filter_map(|(i, c)| if c == ca { Some(i) } else { None })
                .collect();
            let idx_b: Vec<usize> = token_chain_ids
                .iter()
                .enumerate()
                .filter_map(|(i, c)| if c == cb { Some(i) } else { None })
                .collect();
            let a_is_lig = ligand_chain_ids.iter().any(|l| l == ca);
            let b_is_lig = ligand_chain_ids.iter().any(|l| l == cb);

            let (ab, pairs_ab) = directional_ipsae_one_way(pae, &idx_a, &idx_b, b_is_lig, cutoff);
            let (ba, pairs_ba) = directional_ipsae_one_way(pae, &idx_b, &idx_a, a_is_lig, cutoff);
            let ipsae_min = ab.min(ba);
            let ipsae_max = ab.max(ba);
            let naive_proxy = naive_whole_chain_interface_proxy(pae, &idx_a, &idx_b);
            let disordered_tail_rescue = ipsae_min >= 0.55 && naive_proxy < 0.40;

            if ipsae_min > best_min {
                best_min = ipsae_min;
            }
            if ipsae_max > best_max {
                best_max = ipsae_max;
            }

            pair_scores.push(IpSaePairScore {
                chain_a: ca.clone(),
                chain_b: cb.clone(),
                target_b_is_ligand: b_is_lig,
                target_a_is_ligand: a_is_lig,
                aligned_pairs_ab: pairs_ab,
                aligned_pairs_ba: pairs_ba,
                ipsae_a_to_b: ab,
                ipsae_b_to_a: ba,
                ipsae_min,
                ipsae_max,
                naive_full_chain_ptm_proxy: naive_proxy,
                disordered_tail_rescue,
            });
        }
    }

    let interface_confident = if distinct_chains.len() <= 1 {
        // Single-chain monomer: verify intra-chain rigid core exists (`PAE < cutoff`)
        let all_idx: Vec<usize> = (0..n).collect();
        let (self_score, good) = directional_ipsae_one_way(pae, &all_idx, &all_idx, false, cutoff);
        best_min = self_score;
        best_max = self_score;
        good > n && self_score >= 0.50
    } else {
        best_min >= 0.35
    };

    let mut pae_sum = 0.0f64;
    let mut pae_cnt = 0usize;
    let mut pae_lt5 = 0usize;
    for row in pae {
        for &v in row {
            if v.is_finite() && v >= 0.0 {
                pae_sum += v;
                pae_cnt += 1;
                if v < 5.0 {
                    pae_lt5 += 1;
                }
            }
        }
    }
    let mean_pae_angstrom = if pae_cnt > 0 {
        pae_sum / (pae_cnt as f64)
    } else {
        0.0
    };
    let confident_pairs_lt5a_frac = if pae_cnt > 0 {
        (pae_lt5 as f64) / (pae_cnt as f64)
    } else {
        0.0
    };
    let rigid_domains =
        partition_pae_rigid_domains(token_chain_ids, ligand_chain_ids, pae, &distinct_chains);

    Ok(PaeInterfaceAuditReport {
        total_tokens: n,
        distinct_chains,
        pae_cutoff_angstrom: cutoff,
        mean_pae_angstrom,
        confident_pairs_lt5a_frac,
        rigid_domains,
        pair_scores,
        best_ipsae_min: best_min,
        best_ipsae_max: best_max,
        interface_confident,
    })
}

fn sub_block_mean_pae(
    pae: &[Vec<f64>],
    chain_idx: &[usize],
    a0: usize,
    a1: usize,
    b0: usize,
    b1: usize,
) -> f64 {
    let mut sum = 0.0f64;
    let mut cnt = 0usize;
    for &ii in &chain_idx[a0..=a1] {
        for &jj in &chain_idx[b0..=b1] {
            let v = 0.5 * (pae[ii][jj] + pae[jj][ii]);
            if v.is_finite() && v >= 0.0 {
                sum += v;
                cnt += 1;
            }
        }
    }
    if cnt > 0 {
        sum / (cnt as f64)
    } else {
        30.0
    }
}

fn split_pae_segment_rec(
    pae: &[Vec<f64>],
    chain_idx: &[usize],
    s: usize,
    e: usize,
    out: &mut Vec<(usize, usize)>,
) {
    if e.saturating_sub(s) + 1 < 60 {
        out.push((s, e));
        return;
    }
    let mut best_k: Option<usize> = None;
    let mut best_cross = 0.0f64;
    let mut k = s + 29;
    while k + 29 <= e {
        let cross = sub_block_mean_pae(pae, chain_idx, s, k, k + 1, e);
        if cross > 10.0 && cross > best_cross {
            let in_l = sub_block_mean_pae(pae, chain_idx, s, k, s, k);
            let in_r = sub_block_mean_pae(pae, chain_idx, k + 1, e, k + 1, e);
            if in_l < 7.0 && in_r < 7.0 {
                best_cross = cross;
                best_k = Some(k);
            }
        }
        k += 3;
    }
    if let Some(cut) = best_k {
        split_pae_segment_rec(pae, chain_idx, s, cut, out);
        split_pae_segment_rec(pae, chain_idx, cut + 1, e, out);
    } else {
        out.push((s, e));
    }
}

/// Partitions each polymer chain's 2D PAE submatrix into rigid 3D domains (`1`-indexed residue spans),
/// stripping disordered terminal leaders/tails while merging intra-domain segments across mobile surface loops
/// (`cross-segment PAE < 7.5 A`) and splitting multi-domain hinges (`cross-domain PAE > 10.0 A`).
pub fn partition_pae_rigid_domains(
    token_chain_ids: &[String],
    ligand_chain_ids: &[String],
    pae: &[Vec<f64>],
    distinct_chains: &[String],
) -> Vec<PaeRigidDomainSpan> {
    let mut domains = Vec::new();
    let mut dom_counter = 0usize;

    for cid in distinct_chains {
        if ligand_chain_ids.iter().any(|l| l == cid) {
            continue;
        }
        let chain_idx: Vec<usize> = token_chain_ids
            .iter()
            .enumerate()
            .filter_map(|(i, c)| if c == cid { Some(i) } else { None })
            .collect();
        let m = chain_idx.len();
        if m < 15 {
            continue;
        }
        if m < 20 {
            let me = sub_block_mean_pae(pae, &chain_idx, 0, m - 1, 0, m - 1);
            if me < 8.0 {
                dom_counter += 1;
                domains.push(PaeRigidDomainSpan {
                    domain_idx: dom_counter,
                    chain_id: cid.clone(),
                    start_1idx: 1,
                    end_1idx: m,
                    mean_intra_pae_angstrom: me,
                });
            }
            continue;
        }

        let min_partners = (m / 5).clamp(6, 20);
        let mut ordered = vec![false; m];
        for (u, ord_u) in ordered.iter_mut().enumerate() {
            let ii = chain_idx[u];
            let mut cnt = 0usize;
            for (v, &jj) in chain_idx.iter().enumerate() {
                if u.abs_diff(v) >= 4 {
                    let sym = 0.5 * (pae[ii][jj] + pae[jj][ii]);
                    if sym.is_finite() && (0.0..6.0).contains(&sym) {
                        cnt += 1;
                    }
                }
            }
            *ord_u = cnt >= min_partners;
        }

        let mut segs: Vec<(usize, usize)> = Vec::new();
        let mut u = 0usize;
        while u < m {
            if !ordered[u] {
                u += 1;
                continue;
            }
            let mut v = u;
            while v + 1 < m {
                if ordered[v + 1] {
                    v += 1;
                } else {
                    let upper = (v + 4).min(m - 1);
                    if let Some(nxt) = ((v + 2)..=upper).find(|&k| ordered[k]) {
                        v = nxt;
                    } else {
                        break;
                    }
                }
            }
            if v - u + 1 >= 15 {
                segs.push((u, v));
            }
            u = v + 1;
        }

        let mut split_segs = Vec::new();
        for (s, e) in segs {
            split_pae_segment_rec(pae, &chain_idx, s, e, &mut split_segs);
        }

        let mut merged: Vec<(usize, usize)> = Vec::new();
        for seg in split_segs {
            if let Some(prev) = merged.last_mut() {
                let cross = sub_block_mean_pae(pae, &chain_idx, prev.0, prev.1, seg.0, seg.1);
                if cross < 7.5 {
                    prev.1 = seg.1;
                    continue;
                }
            }
            merged.push(seg);
        }

        let min_dom_len = m.min(20);
        for (s, e) in merged {
            if e - s + 1 >= min_dom_len {
                dom_counter += 1;
                let intra = sub_block_mean_pae(pae, &chain_idx, s, e, s, e);
                domains.push(PaeRigidDomainSpan {
                    domain_idx: dom_counter,
                    chain_id: cid.clone(),
                    start_1idx: s + 1,
                    end_1idx: e + 1,
                    mean_intra_pae_angstrom: intra,
                });
            }
        }
    }

    domains
}

/// Parses either an AF3/Boltz-2 `*_confidences.json` (`token_chain_ids` + `pae`) or an
/// AFDB v6 `*_predicted_aligned_error_v6.json` (`[{ "predicted_aligned_error": [[...]] }]`).
pub fn audit_pae_interface_json(
    raw_json: &str,
    pae_cutoff_angstrom: f64,
) -> Result<PaeInterfaceAuditReport, String> {
    let parsed = AfJsonValue::parse(raw_json)?;
    let root = if let Some(arr) = parsed.as_arr() {
        arr.first().ok_or("empty PAE JSON array")?
    } else {
        &parsed
    };

    let pae_arr = root
        .get("pae")
        .or_else(|| root.get("predicted_aligned_error"))
        .and_then(AfJsonValue::as_arr)
        .ok_or("missing 2D 'pae' or 'predicted_aligned_error' array")?;

    let mut matrix = Vec::with_capacity(pae_arr.len());
    for row_v in pae_arr {
        let row_arr = row_v.as_arr().ok_or("PAE row is not an array")?;
        let mut row = Vec::with_capacity(row_arr.len());
        for cell in row_arr {
            row.push(cell.as_f64().ok_or("non-numeric PAE cell")?);
        }
        matrix.push(row);
    }

    let token_chains: Vec<String> = if let Some(tc) = root
        .get("token_chain_ids")
        .and_then(AfJsonValue::as_arr)
    {
        tc.iter()
            .map(|v| v.as_str().unwrap_or("A").to_string())
            .collect()
    } else {
        vec!["A".to_string(); matrix.len()]
    };

    let ligand_chains: Vec<String> = root
        .get("ligand_chain_ids")
        .or_else(|| root.get("ligandChains"))
        .and_then(AfJsonValue::as_arr)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    compute_ipsae_from_pae_matrix(&token_chains, &ligand_chains, &matrix, pae_cutoff_angstrom)
}

// =============================================================================
// 4. AlphaFold DB v6 (`>241M`, Post-June-2026 Schema, Isoforms & IDR Gate)
// =============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct AfdbV6MetadataAuditReport {
    pub model_entity_id: String,
    pub latest_version: i64,
    pub sequence_length: usize,
    pub uniprot_accession: Option<String>,
    pub uniprot_id: Option<String>,
    pub gene_name: Option<String>,
    pub protein_description: Option<String>,
    pub organism_name: Option<String>,
    pub tax_id: Option<i64>,
    pub is_reviewed: bool,
    pub global_plddt: Option<f64>,
    pub plddt_very_high_frac: Option<f64>,
    pub plddt_confident_frac: Option<f64>,
    pub plddt_low_frac: Option<f64>,
    pub plddt_very_low_frac: Option<f64>,
    pub is_isoform: bool,
    pub large_protein_fragment_warning: bool,
    pub high_disorder_warning: bool,
    pub post_june_2026_schema_ok: bool,
    pub idr_docking_gate_ok: bool,
    pub passed: bool,
    pub warnings: Vec<String>,
}

pub fn audit_afdb_v6_metadata_json(
    raw_json: &str,
    allow_whole_protein_docking: bool,
) -> Result<AfdbV6MetadataAuditReport, String> {
    let parsed = AfJsonValue::parse(raw_json)?;
    let root = if let Some(arr) = parsed.as_arr() {
        arr.first().ok_or("empty AFDB metadata array")?
    } else {
        &parsed
    };

    let has_modern_id = root.get("modelEntityId").and_then(AfJsonValue::as_str).is_some();
    let has_modern_bounds = root.get("sequenceStart").and_then(AfJsonValue::as_i64).is_some()
        && root.get("sequenceEnd").and_then(AfJsonValue::as_i64).is_some();
    let post_june_2026_schema_ok = has_modern_id && has_modern_bounds;

    let model_entity_id = root
        .get("modelEntityId")
        .or_else(|| root.get("entryId"))
        .and_then(AfJsonValue::as_str)
        .unwrap_or("UNKNOWN")
        .to_string();

    let latest_version = root
        .get("latestVersion")
        .and_then(AfJsonValue::as_i64)
        .unwrap_or(6);
    let seq_start = root
        .get("sequenceStart")
        .or_else(|| root.get("uniprotStart"))
        .and_then(AfJsonValue::as_i64)
        .unwrap_or(1);
    let seq_end = root
        .get("sequenceEnd")
        .or_else(|| root.get("uniprotEnd"))
        .and_then(AfJsonValue::as_i64)
        .unwrap_or(0);
    let sequence_length = if seq_end >= seq_start && seq_start >= 1 {
        (seq_end - seq_start + 1) as usize
    } else {
        0
    };

    // AFDB v6 isoform pattern: `AF-P10636-8-F1` (4 hyphen-separated segments vs canonical `AF-P10636-F1`)
    let segs: Vec<&str> = model_entity_id.split('-').collect();
    let is_isoform = segs.len() >= 4
        && segs[0] == "AF"
        && segs[2].chars().all(|c| c.is_ascii_digit());
    let fragment_idx = segs
        .last()
        .and_then(|s| s.strip_prefix('F'))
        .and_then(|d| d.parse::<usize>().ok())
        .unwrap_or(1);
    let large_protein_fragment_warning = sequence_length > 2700 || fragment_idx > 1;

    let non_empty_str = |key: &str| -> Option<String> {
        root.get(key)
            .and_then(AfJsonValue::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "?" && *s != ".")
            .map(String::from)
    };
    let uniprot_accession = non_empty_str("uniprotAccession");
    let uniprot_id = non_empty_str("uniprotId");
    let gene_name = non_empty_str("gene");
    let protein_description = non_empty_str("uniprotDescription");
    let organism_name = non_empty_str("organismScientificName");
    let tax_id = root.get("taxId").and_then(AfJsonValue::as_i64);
    let is_reviewed = root
        .get("isUniProtReviewed")
        .or_else(|| root.get("isReviewed"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);

    let plddt_very_high_frac = root
        .get("fractionPlddtVeryHigh")
        .and_then(AfJsonValue::as_f64);
    let plddt_confident_frac = root
        .get("fractionPlddtConfident")
        .and_then(AfJsonValue::as_f64);
    let plddt_low_frac = root.get("fractionPlddtLow").and_then(AfJsonValue::as_f64);
    let plddt_very_low_opt = root
        .get("fractionPlddtVeryLow")
        .or_else(|| root.get("fraction_very_low"))
        .and_then(AfJsonValue::as_f64);
    let global_plddt_opt = root
        .get("globalMetricValue")
        .or_else(|| root.get("global_plddt"))
        .and_then(AfJsonValue::as_f64);

    let frac_very_low = plddt_very_low_opt.unwrap_or(0.0);
    let global_plddt = global_plddt_opt.unwrap_or(80.0);

    let high_disorder_warning = frac_very_low > 0.50 || global_plddt < 50.0;
    let domain_cropped = root
        .get("croppedToOrderedDomain")
        .or_else(|| root.get("cropped_to_ordered_domain"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);
    let idr_docking_gate_ok = !(high_disorder_warning && allow_whole_protein_docking && !domain_cropped);

    let mut warnings = Vec::new();
    if !post_june_2026_schema_ok {
        warnings.push(
            "AFDB_LEGACY_SCHEMA_SUNSET: pre-June-25-2026 fields ('entryId'/'uniprotStart') sunset; migrate to AFDB v6 'modelEntityId'/'sequenceStart'/'sequenceEnd'"
                .to_string(),
        );
    }
    if is_isoform {
        warnings.push(format!(
            "AFDB_V6_ISOFORM_NOTICE: '{model_entity_id}' is a non-canonical UniProt isoform prediction; verify residue numbering offsets"
        ));
    }
    if large_protein_fragment_warning {
        warnings.push(format!(
            "AFDB_LARGE_PROTEIN_WARNING: '{model_entity_id}' spans >2,700 AAs or multiple fragments (F{fragment_idx})"
        ));
    }
    if !idr_docking_gate_ok {
        warnings.push(
            "AFDB_IDR_DOCKING_REJECTED: highly disordered protein (>50% pLDDT < 50); restrict docking/Foldseek strictly to ordered TED domain boundaries"
                .to_string(),
        );
    }

    let passed = post_june_2026_schema_ok && sequence_length > 0 && latest_version >= 6 && idr_docking_gate_ok;

    Ok(AfdbV6MetadataAuditReport {
        model_entity_id,
        latest_version,
        sequence_length,
        uniprot_accession,
        uniprot_id,
        gene_name,
        protein_description,
        organism_name,
        tax_id,
        is_reviewed,
        global_plddt: global_plddt_opt,
        plddt_very_high_frac,
        plddt_confident_frac,
        plddt_low_frac,
        plddt_very_low_frac: plddt_very_low_opt,
        is_isoform,
        large_protein_fragment_warning,
        high_disorder_warning,
        post_june_2026_schema_ok,
        idr_docking_gate_ok,
        passed,
        warnings,
    })
}

// =============================================================================
// 5. AlphaFold Kinome (December 2026, >154M Ser/Thr KSIs, CC BY-NC 4.0)
// =============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct AlphaFoldKinomeAuditReport {
    pub organism: String,
    pub uniprot_id: String,
    pub site_1idx: i64,
    pub residue_letter: String,
    pub ser_thr_domain_ok: bool,
    pub one_indexed_ok: bool,
    pub calibrated_trust_paired_ok: bool,
    pub no_cutoff_free_count_overclaim: bool,
    pub license_cc_by_nc_ok: bool,
    pub catalytic_triad_3d_ok: bool,
    pub passed: bool,
    pub findings: Vec<String>,
}

/// Verifies 3D catalytic geometry for an AlphaFold Kinome complex (`kinase + substrate + Mg2+ + ADP`):
/// - `Mg2+` coordination to `ADP` beta/alpha phosphate oxygen in `[1.85, 2.55] A`, and
/// - Substrate `Ser/Thr` hydroxyl oxygen (`OG`/`OG1`) to `ADP` terminal phosphate in `[2.60, 5.20] A`.
pub fn verify_kinome_3d_catalytic_triad(
    mg_pos: [f64; 3],
    adp_phosphate_o_pos: [f64; 3],
    substrate_og_pos: [f64; 3],
) -> bool {
    let dist = |a: [f64; 3], b: [f64; 3]| -> f64 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        (dx * dx + dy * dy + dz * dz).sqrt()
    };
    let d_mg_adp = dist(mg_pos, adp_phosphate_o_pos);
    let d_og_adp = dist(substrate_og_pos, adp_phosphate_o_pos);
    (1.85..=2.55).contains(&d_mg_adp) && (2.60..=5.20).contains(&d_og_adp)
}

pub fn audit_alphafold_kinome_json(
    raw_json: &str,
    commercial_use_requested: bool,
) -> Result<AlphaFoldKinomeAuditReport, String> {
    let root = AfJsonValue::parse(raw_json)?;
    let mut findings = Vec::new();

    let organism = root
        .get("organism")
        .and_then(AfJsonValue::as_str)
        .unwrap_or("human")
        .to_string();
    let uniprot_id = root
        .get("uniprot_id")
        .or_else(|| root.get("uniprot"))
        .and_then(AfJsonValue::as_str)
        .unwrap_or("")
        .to_string();
    let site_1idx = root
        .get("site_1idx")
        .or_else(|| root.get("pos_1idx"))
        .and_then(AfJsonValue::as_i64)
        .unwrap_or(0);
    let residue_letter = root
        .get("residue")
        .and_then(AfJsonValue::as_str)
        .unwrap_or("")
        .to_ascii_uppercase();

    // 1. Strict Ser/Thr-only domain lock (MUST abstain on pTyr / Y!)
    let ser_thr_domain_ok = matches!(residue_letter.as_str(), "S" | "T" | "SER" | "THR");
    if !ser_thr_domain_ok {
        findings.push(format!(
            "AF_KINOME_TYROSINE_OR_NON_ST_ABSTAIN: residue '{residue_letter}' is outside AlphaFold Kinome's active Ser/Thr (pSer/pThr) panel"
        ));
    }

    // 2. Strict 1-indexed numbering & optional sequence cross-check
    let has_zero_idx_leak = root.get("site_0idx").is_some();
    let seq_match_ok = if let Some(seq) = root.get("sequence").and_then(AfJsonValue::as_str) {
        if site_1idx >= 1 && (site_1idx as usize) <= seq.len() {
            let ch = seq.as_bytes()[(site_1idx as usize) - 1] as char;
            residue_letter.starts_with(ch.to_ascii_uppercase())
        } else {
            false
        }
    } else {
        true
    };
    let one_indexed_ok = site_1idx >= 1 && !has_zero_idx_leak && seq_match_ok;
    if !one_indexed_ok {
        findings.push(format!(
            "AF_KINOME_INDEXING_ERROR: positions must be 1-indexed (`site_1idx >= 1`) matching UniProt isoform sequence (got site_1idx={site_1idx})"
        ));
    }

    // 3. Pairwise probability `P(k, s)` MUST be paired with `etd10` and valid `confidence_tier`
    let p_score = root
        .get("p_top1")
        .or_else(|| root.get("prob_kinase"))
        .or_else(|| root.get("prob"))
        .and_then(AfJsonValue::as_f64);
    let etd10 = root.get("etd10").and_then(AfJsonValue::as_f64);
    let tier = root.get("confidence_tier").and_then(AfJsonValue::as_str);
    let tier_valid = matches!(
        tier,
        Some("very low" | "low" | "medium" | "high" | "very high")
    );
    let calibrated_trust_paired_ok = match (p_score, etd10, tier_valid) {
        (Some(p), Some(e), true) => p > 0.0 && p < 1.0 && (0.0..=1.0).contains(&e),
        _ => false,
    };
    if !calibrated_trust_paired_ok {
        findings.push(
            "AF_KINOME_UNCALIBRATED_SCORE: P(k, s) in (0, 1) must be paired with site trust 'etd10' in [0, 1] and 'confidence_tier'"
                .to_string(),
        );
    }

    // 4. Reject invented cutoff-free total substrate counts
    let cutoff_free_claimed = root
        .get("cutoffFreeTotalSubstratesClaimed")
        .or_else(|| root.get("cutoff_free_total_substrates_claimed"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);
    let no_cutoff_free_count_overclaim = !cutoff_free_claimed;
    if !no_cutoff_free_count_overclaim {
        findings.push(
            "AF_KINOME_CUTOFF_FREE_OVERCLAIM: every kinase scores > 0 on every site; cutoff-free substrate counts are ill-posed"
                .to_string(),
        );
    }

    // 5. CC BY-NC 4.0 non-commercial license check
    let commercial_json = root
        .get("commercialUse")
        .or_else(|| root.get("commercial_use"))
        .and_then(AfJsonValue::as_bool)
        .unwrap_or(false);
    let license_cc_by_nc_ok = !(commercial_use_requested || commercial_json);
    if !license_cc_by_nc_ok {
        findings.push(
            "AF_KINOME_CC_BY_NC_VIOLATION: AlphaFold Kinome predictions are licensed under CC BY-NC 4.0 (non-commercial research only)"
                .to_string(),
        );
    }

    // 6. Optional 3D catalytic triad check (`mg_pos`, `adp_phosphate_o_pos`, `substrate_og_pos`)
    let parse_vec3 = |k: &str| -> Option<[f64; 3]> {
        let arr = root.get(k)?.as_arr()?;
        if arr.len() != 3 {
            return None;
        }
        Some([arr[0].as_f64()?, arr[1].as_f64()?, arr[2].as_f64()?])
    };
    let catalytic_triad_3d_ok = if root.get("require_3d_catalytic_cofactors").and_then(AfJsonValue::as_bool) == Some(true)
        || root.get("mg_pos").is_some()
        || root.get("adp_phosphate_o_pos").is_some()
    {
        match (
            parse_vec3("mg_pos"),
            parse_vec3("adp_phosphate_o_pos"),
            parse_vec3("substrate_og_pos"),
        ) {
            (Some(mg), Some(adp), Some(og)) => verify_kinome_3d_catalytic_triad(mg, adp, og),
            _ => false,
        }
    } else {
        true
    };
    if !catalytic_triad_3d_ok {
        findings.push(
            "AF_KINOME_3D_COFACTOR_VIOLATION: missing Mg2+/ADP cofactors or phosphoryl-transfer triad geometry outside catalytic window"
                .to_string(),
        );
    }

    let passed = !uniprot_id.is_empty()
        && ser_thr_domain_ok
        && one_indexed_ok
        && calibrated_trust_paired_ok
        && no_cutoff_free_count_overclaim
        && license_cc_by_nc_ok
        && catalytic_triad_3d_ok;

    Ok(AlphaFoldKinomeAuditReport {
        organism,
        uniprot_id,
        site_1idx,
        residue_letter,
        ser_thr_domain_ok,
        one_indexed_ok,
        calibrated_trust_paired_ok,
        no_cutoff_free_count_overclaim,
        license_cc_by_nc_ok,
        catalytic_triad_3d_ok,
        passed,
        findings,
    })
}

// =============================================================================
// 6. 3D `.cif`/`.pdb` + AF3 JSON Cross-Consistency Bundle Verifier
// =============================================================================

#[derive(Debug, Clone)]
struct Simple3dAtom {
    chain: String,
    seq_1idx: i32,
    comp_name: String,
    atom_name: String,
    alt_id: String,
    is_water: bool,
    is_metal: bool,
    b_iso: Option<f64>,
    pos: [f64; 3],
}

#[derive(Debug, Clone, Default)]
struct CifBioHeaderInfo {
    entry_id: Option<String>,
    uniprot_accession: Option<String>,
    uniprot_id: Option<String>,
    gene_name: Option<String>,
    protein_description: Option<String>,
    organism_name: Option<String>,
    tax_id: Option<i64>,
    global_plddt: Option<f64>,
    is_predicted_model: bool,
}

fn clean_cif_scalar_val(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() || t == "?" || t == "." {
        return None;
    }
    let unq = if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        &t[1..t.len() - 1]
    } else {
        t
    };
    let s = unq.trim();
    if s.is_empty() || s == "?" || s == "." {
        None
    } else {
        Some(s.to_string())
    }
}

fn extract_cif_or_pdb_bio_header(src: &str) -> CifBioHeaderInfo {
    let mut info = CifBioHeaderInfo {
        is_predicted_model: src.contains("_ma_qa_metric")
            || src.contains("AlphaFoldDB")
            || src.contains("AlphaFold")
            || src.contains("Boltz"),
        ..CifBioHeaderInfo::default()
    };
    for line in src.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("data_") {
            if info.entry_id.is_none() {
                info.entry_id = clean_cif_scalar_val(rest);
            }
            continue;
        }
        if !t.starts_with('_') {
            if t.starts_with("TITLE ") && info.protein_description.is_none() && t.len() > 10 {
                info.protein_description = clean_cif_scalar_val(&t[10..]);
            }
            continue;
        }
        let mut parts = t.splitn(2, char::is_whitespace);
        let key = parts.next().unwrap_or("");
        let val_raw = parts.next().unwrap_or("").trim();
        if val_raw.is_empty() {
            continue;
        }
        match key {
            "_entry.id" => {
                if let Some(v) = clean_cif_scalar_val(val_raw) {
                    if v.starts_with("AF-") {
                        info.is_predicted_model = true;
                    }
                    info.entry_id = Some(v);
                }
            }
            "_entity.pdbx_description" => {
                if info.protein_description.is_none() {
                    info.protein_description = clean_cif_scalar_val(val_raw);
                }
            }
            "_struct.title" => {
                if info.protein_description.is_none() {
                    info.protein_description = clean_cif_scalar_val(val_raw);
                }
            }
            "_ma_target_ref_db_details.db_accession" => {
                info.uniprot_accession = clean_cif_scalar_val(val_raw);
            }
            "_ma_target_ref_db_details.db_code" => {
                info.uniprot_id = clean_cif_scalar_val(val_raw);
            }
            "_ma_target_ref_db_details.gene_name" => {
                info.gene_name = clean_cif_scalar_val(val_raw);
            }
            "_ma_target_ref_db_details.ncbi_taxonomy_id" => {
                info.tax_id = clean_cif_scalar_val(val_raw).and_then(|s| s.parse::<i64>().ok());
            }
            "_ma_target_ref_db_details.organism_scientific"
            | "_entity_src_nat.pdbx_organism_scientific"
            | "_entity_src_gen.pdbx_gene_src_scientific_name" => {
                if info.organism_name.is_none() {
                    info.organism_name = clean_cif_scalar_val(val_raw);
                }
            }
            "_ma_qa_metric_global.metric_value" => {
                info.is_predicted_model = true;
                info.global_plddt =
                    clean_cif_scalar_val(val_raw).and_then(|s| s.parse::<f64>().ok());
            }
            _ => {}
        }
    }
    info
}

fn parse_simple_mmcif_or_pdb_atoms(src: &str) -> Vec<Simple3dAtom> {
    let mut atoms = Vec::new();
    let is_cif = src.contains("_atom_site.");
    if is_cif {
        let mut cols: Vec<String> = Vec::new();
        let mut in_atom_loop = false;
        for line in src.lines() {
            let t = line.trim();
            if t == "loop_" {
                cols.clear();
                in_atom_loop = false;
                continue;
            }
            if let Some(col) = t.strip_prefix("_atom_site.") {
                cols.push(col.split_whitespace().next().unwrap_or("").to_string());
                in_atom_loop = true;
                continue;
            }
            if in_atom_loop && (t.starts_with("ATOM ") || t.starts_with("HETATM ")) {
                let toks: Vec<&str> = t.split_whitespace().collect();
                if toks.len() < cols.len() {
                    continue;
                }
                let col_idx = |name: &str| cols.iter().position(|c| c == name);
                let get_tok = |name: &str| col_idx(name).map(|i| toks[i]).unwrap_or(".");
                if let Some(m) = col_idx("pdbx_PDB_model_num") {
                    if toks[m] != "1" && toks[m] != "." {
                        continue;
                    }
                }
                let elem = get_tok("type_symbol").to_ascii_uppercase();
                if elem == "H" || elem == "D" {
                    continue;
                }
                let atom_name = get_tok("label_atom_id").to_string();
                let alt_raw = get_tok("label_alt_id");
                let alt_id = if alt_raw == "." || alt_raw == "?" {
                    String::new()
                } else {
                    alt_raw.to_ascii_uppercase()
                };
                let comp_name = {
                    let lc = get_tok("label_comp_id");
                    if lc != "." && lc != "?" {
                        lc.to_ascii_uppercase()
                    } else {
                        get_tok("auth_comp_id").to_ascii_uppercase()
                    }
                };
                let is_water = matches!(comp_name.as_str(), "HOH" | "DOD" | "WAT");
                let chain = {
                    let l = get_tok("label_asym_id");
                    if l != "." {
                        l.to_string()
                    } else {
                        get_tok("auth_asym_id").to_string()
                    }
                };
                let seq_1idx = get_tok("label_seq_id")
                    .parse::<i32>()
                    .or_else(|_| get_tok("auth_seq_id").parse::<i32>())
                    .unwrap_or(1);
                let (Ok(x), Ok(y), Ok(z)) = (
                    get_tok("Cartn_x").parse::<f64>(),
                    get_tok("Cartn_y").parse::<f64>(),
                    get_tok("Cartn_z").parse::<f64>(),
                ) else {
                    continue;
                };
                let b_iso = get_tok("B_iso_or_equiv").parse::<f64>().ok();
                let is_metal = matches!(
                    elem.as_str(),
                    "MG" | "ZN" | "FE" | "CA" | "MN" | "CU" | "NA" | "K"
                );
                atoms.push(Simple3dAtom {
                    chain,
                    seq_1idx,
                    comp_name,
                    atom_name,
                    alt_id,
                    is_water,
                    is_metal,
                    b_iso,
                    pos: [x, y, z],
                });
            } else if in_atom_loop && (t == "#" || t.starts_with('_')) {
                in_atom_loop = false;
            }
        }
    } else {
        for line in src.lines() {
            if !(line.starts_with("ATOM  ") || line.starts_with("HETATM")) || line.len() < 54 {
                continue;
            }
            let atom_name = line[12..16].trim().to_string();
            let alt_id = line[16..17].trim().to_ascii_uppercase();
            let comp_name = line[17..20].trim().to_ascii_uppercase();
            let is_water = matches!(comp_name.as_str(), "HOH" | "DOD" | "WAT");
            let chain = line[21..22].trim().to_string();
            let seq_1idx = line[22..26].trim().parse::<i32>().unwrap_or(1);
            let (Ok(x), Ok(y), Ok(z)) = (
                line[30..38].trim().parse::<f64>(),
                line[38..46].trim().parse::<f64>(),
                line[46..54].trim().parse::<f64>(),
            ) else {
                continue;
            };
            let b_iso = if line.len() >= 66 {
                line[60..66].trim().parse::<f64>().ok()
            } else {
                None
            };
            let elem = if line.len() >= 78 {
                line[76..78].trim().to_ascii_uppercase()
            } else {
                atom_name.chars().next().unwrap_or('C').to_string()
            };
            if elem == "H" {
                continue;
            }
            let is_metal = matches!(
                elem.as_str(),
                "MG" | "ZN" | "FE" | "CA" | "MN" | "CU" | "NA" | "K"
            );
            atoms.push(Simple3dAtom {
                chain,
                seq_1idx,
                comp_name,
                atom_name,
                alt_id,
                is_water,
                is_metal,
                b_iso,
                pos: [x, y, z],
            });
        }
    }
    atoms
}

fn detect_3d_disulfides_and_catalytic_motifs(
    atoms: &[Simple3dAtom],
) -> (Vec<String>, Vec<String>) {
    use std::collections::BTreeMap;

    let dist = |a: [f64; 3], b: [f64; 3]| -> f64 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        (dx * dx + dy * dy + dz * dz).sqrt()
    };

    type ResKey = (String, i32, String);
    type NamedPos<'a> = (&'a str, [f64; 3]);

    let mut by_res: BTreeMap<ResKey, Vec<NamedPos<'_>>> = BTreeMap::new();
    let mut ca_list: Vec<(&str, i32, [f64; 3])> = Vec::new();
    for a in atoms {
        if a.is_water
            || a.comp_name.is_empty()
            || a.comp_name == "."
            || a.comp_name == "?"
            || (!a.alt_id.is_empty() && a.alt_id != "A" && a.alt_id != "1")
        {
            continue;
        }
        by_res
            .entry((a.chain.clone(), a.seq_1idx, a.comp_name.clone()))
            .or_default()
            .push((a.atom_name.as_str(), a.pos));
        if a.atom_name == "CA" {
            ca_list.push((a.chain.as_str(), a.seq_1idx, a.pos));
        }
    }

    let find_atom = |list: &[NamedPos<'_>], name: &str| -> Option<[f64; 3]> {
        list.iter().find(|(an, _)| *an == name).map(|(_, p)| *p)
    };

    let burial_ca_10a = |ch: &str, seq: i32, ref_pos: [f64; 3]| -> usize {
        ca_list
            .iter()
            .filter(|(c2, s2, p2)| {
                (*c2 != ch || (*s2 - seq).abs() >= 5) && dist(ref_pos, *p2) <= 10.0
            })
            .count()
    };

    let res_entries: Vec<(&ResKey, &Vec<NamedPos<'_>>)> = by_res.iter().collect();

    // 1. Disulfide bridges (`CYS SG` <-> `CYS SG` in `[1.80, 2.35]` A)
    let mut disulfides = Vec::new();
    let mut ss_locked_cys: Vec<(String, i32)> = Vec::new();
    for i in 0..res_entries.len() {
        let ((ch1, s1, c1), a1) = res_entries[i];
        if c1 != "CYS" {
            continue;
        }
        let Some(sg1) = find_atom(a1, "SG") else {
            continue;
        };
        for ((ch2, s2, c2), a2) in res_entries.iter().skip(i + 1) {
            if c2 != "CYS" || (ch1 == ch2 && (*s2 - *s1).abs() < 2) {
                continue;
            }
            let Some(sg2) = find_atom(a2, "SG") else {
                continue;
            };
            let d = dist(sg1, sg2);
            if (1.80..=2.35).contains(&d) {
                ss_locked_cys.push((ch1.clone(), *s1));
                ss_locked_cys.push((ch2.clone(), *s2));
                if ch1 == ch2 {
                    disulfides.push(format!("{ch1}:CYS{s1}-CYS{s2} ({d:.2} A)"));
                } else {
                    disulfides.push(format!("{ch1}:CYS{s1}-{ch2}:CYS{s2} ({d:.2} A)"));
                }
            }
        }
    }

    // 2. 3D geometric catalytic motif candidates (explicitly geometric, non-disulfide-locked)
    let mut motifs = Vec::new();

    // 2a. Cysteine-protease & Serine-hydrolase triads (`Cys/Ser-His-Asn/Asp/Glu` across distinct His ND1/NE2)
    for ((ch1, s1, c1), a1) in &res_entries {
        if c1 != "CYS" && c1 != "SER" {
            continue;
        }
        if c1 == "CYS" && ss_locked_cys.iter().any(|(c, s)| c == ch1 && *s == *s1) {
            continue;
        }
        let nuc_name = if c1 == "CYS" { "SG" } else { "OG" };
        let Some(nuc_pos) = find_atom(a1, nuc_name) else {
            continue;
        };
        let ca_ref = find_atom(a1, "CA").unwrap_or(nuc_pos);
        if burial_ca_10a(ch1, *s1, ca_ref) < 12 {
            continue;
        }
        let nuc_cut = if c1 == "CYS" { 4.2 } else { 3.8 };

        for ((ch2, s2, c2), a2) in &res_entries {
            if c2 != "HIS" || (ch1 == ch2 && (*s1 - *s2).abs() < 5) {
                continue;
            }
            let (Some(nd1), Some(ne2)) = (find_atom(a2, "ND1"), find_atom(a2, "NE2")) else {
                continue;
            };
            let relay_pairs = [(nd1, ne2), (ne2, nd1)];
            let mut best_triad: Option<(String, i32, String, f64, f64)> = None;
            for (n_nuc, n_acid) in relay_pairs {
                let d_nuc = dist(nuc_pos, n_nuc);
                if d_nuc > nuc_cut {
                    continue;
                }
                for ((ch3, s3, c3), a3) in &res_entries {
                    if !matches!(c3.as_str(), "ASN" | "ASP" | "GLU")
                        || (ch2 == ch3 && (*s2 - *s3).abs() < 4)
                        || (ch1 == ch3 && *s1 == *s3)
                    {
                        continue;
                    }
                    let polar_names: &[&str] = match c3.as_str() {
                        "ASN" => &["OD1", "ND2"],
                        "ASP" => &["OD1", "OD2"],
                        _ => &["OE1", "OE2"],
                    };
                    let mut d_acid = f64::INFINITY;
                    for &pn in polar_names {
                        if let Some(p3) = find_atom(a3, pn) {
                            d_acid = d_acid.min(dist(n_acid, p3));
                        }
                    }
                    if d_acid <= 3.5
                        && best_triad
                            .as_ref()
                            .map(|b| d_nuc + d_acid < b.3 + b.4)
                            .unwrap_or(true)
                    {
                        best_triad = Some((ch3.clone(), *s3, c3.clone(), d_nuc, d_acid));
                    }
                }
            }
            if let Some((ch3, s3, c3, dn, da)) = best_triad {
                let fam = if c1 == "CYS" {
                    "Cys-protease triad"
                } else {
                    "Ser-hydrolase triad"
                };
                let h_lbl = if ch2 == ch1 {
                    format!("HIS{s2}")
                } else {
                    format!("{ch2}:HIS{s2}")
                };
                let a_lbl = if &ch3 == ch1 {
                    format!("{c3}{s3}")
                } else {
                    format!("{ch3}:{c3}{s3}")
                };
                motifs.push(format!("{fam} {ch1}:{c1}{s1}-{h_lbl}-{a_lbl} ({dn:.2}/{da:.2} A)"));
            }
        }
    }

    // 2b. Classical & divergent SDR oxidoreductase motifs (`Asp/Ser-Tyr-Lys` / buried `Y-(X)3..7-K`)
    for ((ch1, s1, c1), a1) in &res_entries {
        if c1 != "TYR" {
            continue;
        }
        let Some(tyr_oh) = find_atom(a1, "OH") else {
            continue;
        };
        let ca_ref = find_atom(a1, "CA").unwrap_or(tyr_oh);
        let burial = burial_ca_10a(ch1, *s1, ca_ref);
        if burial < 12 {
            continue;
        }
        for ((ch2, s2, c2), a2) in &res_entries {
            if ch2 != ch1 || c2 != "LYS" || !(3..=7).contains(&(*s2 - *s1)) {
                continue;
            }
            let Some(lys_nz) = find_atom(a2, "NZ") else {
                continue;
            };
            let d_yk = dist(tyr_oh, lys_nz);
            if d_yk > 4.8 {
                continue;
            }
            let mut best_relay: Option<(i32, &str, f64)> = None;
            for ((ch3, s3, c3), a3) in &res_entries {
                if ch3 != ch1
                    || !matches!(c3.as_str(), "ASP" | "SER")
                    || (*s1 - *s3).abs() < 6
                {
                    continue;
                }
                let pnames: &[&str] = if c3 == "ASP" { &["OD1", "OD2"] } else { &["OG"] };
                let mut d_rel = f64::INFINITY;
                for &pn in pnames {
                    if let Some(p3) = find_atom(a3, pn) {
                        d_rel = d_rel.min(dist(tyr_oh, p3));
                    }
                }
                if d_rel <= 3.4
                    && best_relay
                        .map(|b| d_rel < b.2)
                        .unwrap_or(true)
                {
                    best_relay = Some((*s3, c3.as_str(), d_rel));
                }
            }
            if let Some((s3, c3, d_rel)) = best_relay {
                motifs.push(format!(
                    "SDR triad {ch1}:{c3}{s3}-TYR{s1}-LYS{s2} ({d_rel:.2}/{d_yk:.2} A)"
                ));
            } else if burial >= 15 {
                motifs.push(format!(
                    "SDR YxK active dyad {ch1}:TYR{s1}-LYS{s2} ({d_yk:.2} A)"
                ));
            }
        }
    }

    (disulfides, motifs)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Af3BundleAuditReport {
    pub atoms_inspected: usize,
    pub residue_count: usize,
    pub entry_id: Option<String>,
    pub uniprot_accession: Option<String>,
    pub uniprot_id: Option<String>,
    pub gene_name: Option<String>,
    pub protein_description: Option<String>,
    pub organism_name: Option<String>,
    pub tax_id: Option<i64>,
    pub is_uniprot_reviewed: bool,
    pub afdb_version: Option<i64>,
    pub global_plddt: Option<f64>,
    pub plddt_very_high_frac: Option<f64>,
    pub plddt_confident_frac: Option<f64>,
    pub plddt_low_frac: Option<f64>,
    pub plddt_very_low_frac: Option<f64>,
    pub pae_tokens: Option<usize>,
    pub mean_pae_angstrom: Option<f64>,
    pub pae_lt5a_frac: Option<f64>,
    pub pae_rigid_domains: Vec<PaeRigidDomainSpan>,
    pub disulfide_bonds: Vec<String>,
    pub catalytic_motifs_3d: Vec<String>,
    pub declared_covalent_bonds: usize,
    pub verified_covalent_bonds: usize,
    pub covalent_bonds_intact_ok: bool,
    pub nonbonded_severe_clashes: usize,
    pub silent_clash_free_ok: bool,
    pub input_ok: bool,
    pub summary_ok: bool,
    pub pae_ipsae_ok: bool,
    pub kinome_ok: bool,
    pub afdb_v6_ok: bool,
    pub best_ipsae_min: Option<f64>,
    pub expected_ranking_score: Option<f64>,
    pub passed: bool,
    pub findings: Vec<String>,
    pub receipt_sha256: String,
}

#[allow(clippy::too_many_arguments)]
pub fn audit_af3_structure_bundle(
    cif_or_pdb_src: Option<&str>,
    input_json: Option<&str>,
    summary_json: Option<&str>,
    pae_json: Option<&str>,
    kinome_json: Option<&str>,
    afdb_v6_json: Option<&str>,
    commercial_use: bool,
    allow_whole_protein_docking: bool,
) -> Result<Af3BundleAuditReport, String> {
    if cif_or_pdb_src.is_none()
        && input_json.is_none()
        && summary_json.is_none()
        && pae_json.is_none()
        && kinome_json.is_none()
        && afdb_v6_json.is_none()
    {
        return Err("at least one AlphaFold / co-folding artifact must be provided".to_string());
    }

    let mut findings = Vec::new();
    let mut bonded_pairs = Vec::new();

    let input_ok = if let Some(raw) = input_json {
        let rep = audit_af3_cofolding_input_json(raw, commercial_use)?;
        bonded_pairs = rep.bonded_atom_pairs.clone();
        findings.extend(rep.findings);
        rep.passed
    } else {
        true
    };

    let mut expected_ranking_score = None;
    let summary_ok = if let Some(raw) = summary_json {
        let rep = audit_af3_summary_confidences_json(raw)?;
        expected_ranking_score = Some(rep.expected_ranking_score);
        if !rep.ranking_formula_consistent {
            findings.push(format!(
                "AF3_RANKING_SCORE_DRIFT: reported {:.4} != expected {:.4}",
                rep.reported_ranking_score, rep.expected_ranking_score
            ));
        }
        if !rep.clash_free {
            findings.push("AF3_HAS_CLASH_FLAGGED: summary_confidences reports has_clash=true".to_string());
        }
        rep.passed
    } else {
        true
    };

    let mut best_ipsae_min = None;
    let mut pae_tokens = None;
    let mut mean_pae_angstrom = None;
    let mut pae_lt5a_frac = None;
    let mut pae_rigid_domains = Vec::new();
    let pae_ipsae_ok = if let Some(raw) = pae_json {
        let rep = audit_pae_interface_json(raw, 10.0)?;
        best_ipsae_min = Some(rep.best_ipsae_min);
        pae_tokens = Some(rep.total_tokens);
        mean_pae_angstrom = Some(rep.mean_pae_angstrom);
        pae_lt5a_frac = Some(rep.confident_pairs_lt5a_frac);
        pae_rigid_domains = rep.rigid_domains;
        if !rep.interface_confident {
            findings.push(format!(
                "IPSAE_INTERFACE_UNCONFIDENT: best ipSAE_min={:.4} (< 0.35 threshold at PAE < 10 A)",
                rep.best_ipsae_min
            ));
        }
        rep.interface_confident
    } else {
        true
    };

    let kinome_ok = if let Some(raw) = kinome_json {
        let rep = audit_alphafold_kinome_json(raw, commercial_use)?;
        findings.extend(rep.findings);
        rep.passed
    } else {
        true
    };

    let mut entry_id: Option<String> = None;
    let mut uniprot_accession: Option<String> = None;
    let mut uniprot_id: Option<String> = None;
    let mut gene_name: Option<String> = None;
    let mut protein_description: Option<String> = None;
    let mut organism_name: Option<String> = None;
    let mut tax_id: Option<i64> = None;
    let mut is_uniprot_reviewed = false;
    let mut afdb_version: Option<i64> = None;
    let mut residue_count = 0usize;
    let mut global_plddt: Option<f64> = None;
    let mut plddt_very_high_frac: Option<f64> = None;
    let mut plddt_confident_frac: Option<f64> = None;
    let mut plddt_low_frac: Option<f64> = None;
    let mut plddt_very_low_frac: Option<f64> = None;

    let afdb_v6_ok = if let Some(raw) = afdb_v6_json {
        let rep = audit_afdb_v6_metadata_json(raw, allow_whole_protein_docking)?;
        if rep.model_entity_id != "UNKNOWN" {
            entry_id = Some(rep.model_entity_id.clone());
        }
        afdb_version = Some(rep.latest_version);
        residue_count = rep.sequence_length;
        uniprot_accession = rep.uniprot_accession;
        uniprot_id = rep.uniprot_id;
        gene_name = rep.gene_name;
        protein_description = rep.protein_description;
        organism_name = rep.organism_name;
        tax_id = rep.tax_id;
        is_uniprot_reviewed = rep.is_reviewed;
        global_plddt = rep.global_plddt;
        plddt_very_high_frac = rep.plddt_very_high_frac;
        plddt_confident_frac = rep.plddt_confident_frac;
        plddt_low_frac = rep.plddt_low_frac;
        plddt_very_low_frac = rep.plddt_very_low_frac;
        if !rep.passed {
            findings.extend(rep.warnings);
        }
        rep.passed
    } else {
        true
    };

    let mut atoms_inspected = 0usize;
    let declared_covalent_bonds = bonded_pairs.len();
    let mut verified_covalent_bonds = 0usize;
    let mut covalent_bonds_intact_ok = true;
    let mut nonbonded_severe_clashes = 0usize;
    let mut silent_clash_free_ok = true;
    let mut disulfide_bonds = Vec::new();
    let mut catalytic_motifs_3d = Vec::new();

    if let Some(src) = cif_or_pdb_src {
        let hdr = extract_cif_or_pdb_bio_header(src);
        if entry_id.is_none() {
            entry_id = hdr.entry_id;
        }
        if uniprot_accession.is_none() {
            uniprot_accession = hdr.uniprot_accession;
        }
        if uniprot_id.is_none() {
            uniprot_id = hdr.uniprot_id;
        }
        if gene_name.is_none() {
            gene_name = hdr.gene_name;
        }
        if protein_description.is_none() {
            protein_description = hdr.protein_description;
        }
        if organism_name.is_none() {
            organism_name = hdr.organism_name;
        }
        if tax_id.is_none() {
            tax_id = hdr.tax_id;
        }
        if global_plddt.is_none() {
            global_plddt = hdr.global_plddt;
        }

        let atoms = parse_simple_mmcif_or_pdb_atoms(src);
        atoms_inspected = atoms.len();
        let (det_ss, det_motifs) = detect_3d_disulfides_and_catalytic_motifs(&atoms);
        disulfide_bonds = det_ss;
        catalytic_motifs_3d = det_motifs;

        // Collect unique non-solvent residues and per-residue representative B_iso / pLDDT (prefer CA / C3')
        let afdb_full_seq_len = residue_count;
        let mut res_plddt: Vec<(String, i32, Option<f64>, bool)> = Vec::new();
        for a in &atoms {
            if a.is_water || (!a.alt_id.is_empty() && a.alt_id != "A" && a.alt_id != "1") {
                continue;
            }
            let is_rep_atom = a.atom_name == "CA" || a.atom_name == "C3'";
            if let Some(existing) = res_plddt
                .iter_mut()
                .find(|(c, s, _, _)| *c == a.chain && *s == a.seq_1idx)
            {
                if is_rep_atom && !existing.3 && a.b_iso.is_some() {
                    existing.2 = a.b_iso;
                    existing.3 = true;
                } else if existing.2.is_none() && a.b_iso.is_some() {
                    existing.2 = a.b_iso;
                }
            } else {
                res_plddt.push((a.chain.clone(), a.seq_1idx, a.b_iso, is_rep_atom));
            }
        }
        let is_cropped_substructure =
            afdb_full_seq_len > 0 && !res_plddt.is_empty() && res_plddt.len() < afdb_full_seq_len;
        if !res_plddt.is_empty() {
            residue_count = res_plddt.len();
        }
        if is_cropped_substructure || (hdr.is_predicted_model && plddt_very_high_frac.is_none()) {
            let vals: Vec<f64> = res_plddt
                .iter()
                .filter_map(|(_, _, b, _)| *b)
                .filter(|v| v.is_finite() && (0.0..=100.0).contains(v))
                .collect();
            if !vals.is_empty() {
                let n = vals.len() as f64;
                if global_plddt.is_none() || is_cropped_substructure {
                    global_plddt = Some(vals.iter().sum::<f64>() / n);
                }
                let vh = vals.iter().filter(|&&v| v >= 90.0).count() as f64 / n;
                let cf = vals.iter().filter(|&&v| (70.0..90.0).contains(&v)).count() as f64 / n;
                let lo = vals.iter().filter(|&&v| (50.0..70.0).contains(&v)).count() as f64 / n;
                let vl = vals.iter().filter(|&&v| v < 50.0).count() as f64 / n;
                plddt_very_high_frac = Some(vh);
                plddt_confident_frac = Some(cf);
                plddt_low_frac = Some(lo);
                plddt_very_low_frac = Some(vl);
            }
        }

        if atoms.is_empty() {
            findings.push("EMPTY_3D_COORDINATES: no heavy atoms parsed from structure".to_string());
            silent_clash_free_ok = false;
        }

        let dist = |a: [f64; 3], b: [f64; 3]| -> f64 {
            let dx = a[0] - b[0];
            let dy = a[1] - b[1];
            let dz = a[2] - b[2];
            (dx * dx + dy * dy + dz * dz).sqrt()
        };

        for (ep_a, ep_b) in &bonded_pairs {
            let found_a = atoms.iter().find(|x| {
                x.chain == ep_a.chain_id
                    && x.seq_1idx == ep_a.residue_1idx
                    && x.atom_name == ep_a.atom_name
            });
            let found_b = atoms.iter().find(|x| {
                x.chain == ep_b.chain_id
                    && x.seq_1idx == ep_b.residue_1idx
                    && x.atom_name == ep_b.atom_name
            });
            match (found_a, found_b) {
                (Some(a), Some(b)) => {
                    let d = dist(a.pos, b.pos);
                    if (1.15..=2.15).contains(&d) {
                        verified_covalent_bonds += 1;
                    } else {
                        covalent_bonds_intact_ok = false;
                        findings.push(format!(
                            "BROKEN_COVALENT_WARHEAD: {}:{} {} <-> {}:{} {} is {:.2} A apart (expected [1.15, 2.15] A)",
                            ep_a.chain_id, ep_a.residue_1idx, ep_a.atom_name,
                            ep_b.chain_id, ep_b.residue_1idx, ep_b.atom_name, d
                        ));
                    }
                }
                _ => {
                    covalent_bonds_intact_ok = false;
                    findings.push(format!(
                        "MISSING_COVALENT_ENDPOINT: {}:{} {} or {}:{} {} absent in 3D structure",
                        ep_a.chain_id, ep_a.residue_1idx, ep_a.atom_name,
                        ep_b.chain_id, ep_b.residue_1idx, ep_b.atom_name
                    ));
                }
            }
        }

        // Non-bonded inter-residue / inter-chain steric collision check (`d < 1.75 A`),
        // explicitly exempting declared `bondedAtomPairs`, crystallographic solvent (`HOH`),
        // mutually exclusive alternate conformers (`altLoc A` vs `altLoc B`), intra-residue atoms,
        // and adjacent backbone residues.
        for i in 0..atoms.len() {
            for j in (i + 1)..atoms.len() {
                let a = &atoms[i];
                let b = &atoms[j];
                if a.is_water || b.is_water {
                    continue;
                }
                if !a.alt_id.is_empty() && !b.alt_id.is_empty() && a.alt_id != b.alt_id {
                    continue;
                }
                if a.chain == b.chain && (a.seq_1idx - b.seq_1idx).abs() <= 1 {
                    continue;
                }
                let is_declared_cov = bonded_pairs.iter().any(|(ea, eb)| {
                    (a.chain == ea.chain_id
                        && a.seq_1idx == ea.residue_1idx
                        && a.atom_name == ea.atom_name
                        && b.chain == eb.chain_id
                        && b.seq_1idx == eb.residue_1idx
                        && b.atom_name == eb.atom_name)
                        || (b.chain == ea.chain_id
                            && b.seq_1idx == ea.residue_1idx
                            && b.atom_name == ea.atom_name
                            && a.chain == eb.chain_id
                            && a.seq_1idx == eb.residue_1idx
                            && a.atom_name == eb.atom_name)
                });
                if is_declared_cov {
                    continue;
                }
                let d = dist(a.pos, b.pos);
                let cutoff = if a.is_metal || b.is_metal { 1.65 } else { 1.75 };
                if d < cutoff {
                    nonbonded_severe_clashes += 1;
                }
            }
        }
        if nonbonded_severe_clashes > 0 {
            silent_clash_free_ok = false;
            findings.push(format!(
                "SILENT_3D_STERIC_CLASH: detected {nonbonded_severe_clashes} severe non-bonded heavy-atom collision(s) (< 1.75 A) in 3D coordinates"
            ));
        }
    }

    let passed = input_ok
        && summary_ok
        && pae_ipsae_ok
        && kinome_ok
        && afdb_v6_ok
        && covalent_bonds_intact_ok
        && silent_clash_free_ok;

    let canonical = format!(
        "af_next_bundle:passed={passed};atoms={atoms_inspected};cov={verified_covalent_bonds}/{declared_covalent_bonds};clashes={nonbonded_severe_clashes};ipsae={best_ipsae_min:?};rank={expected_ranking_score:?}"
    );
    let receipt_sha256 = sha256_hex(canonical.as_bytes());

    Ok(Af3BundleAuditReport {
        atoms_inspected,
        residue_count,
        entry_id,
        uniprot_accession,
        uniprot_id,
        gene_name,
        protein_description,
        organism_name,
        tax_id,
        is_uniprot_reviewed,
        afdb_version,
        global_plddt,
        plddt_very_high_frac,
        plddt_confident_frac,
        plddt_low_frac,
        plddt_very_low_frac,
        pae_tokens,
        mean_pae_angstrom,
        pae_lt5a_frac,
        pae_rigid_domains,
        disulfide_bonds,
        catalytic_motifs_3d,
        declared_covalent_bonds,
        verified_covalent_bonds,
        covalent_bonds_intact_ok,
        nonbonded_severe_clashes,
        silent_clash_free_ok,
        input_ok,
        summary_ok,
        pae_ipsae_ok,
        kinome_ok,
        afdb_v6_ok,
        best_ipsae_min,
        expected_ranking_score,
        passed,
        findings,
        receipt_sha256,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureCropRange {
    pub chain_id: Option<String>,
    pub start_1idx: i32,
    pub end_1idx: i32,
}

#[derive(Debug, Clone)]
pub struct CroppedBundleArtifacts {
    pub normalized_crop_label: String,
    pub cropped_structure_text: String,
    pub cropped_pae_json: Option<String>,
    pub kept_residues: usize,
    pub total_residues_before_crop: usize,
}

/// Crops a 3D `.cif`/`.pdb` structure (and its optional 2D PAE matrix) to one or more residue ranges
/// (`123-336`, `A:123-336`, `A:22-230,A:320-607`) or PAE rigid-domain shorthands (`D1`, `D2`, ...).
pub fn crop_structure_and_pae_bundle(
    cif_or_pdb_src: &str,
    pae_json: Option<&str>,
    crop_spec: &str,
) -> Result<CroppedBundleArtifacts, String> {
    let spec_trimmed = crop_spec.trim();
    if spec_trimmed.is_empty() {
        return Err("empty --crop specification".to_string());
    }

    let pae_rep_opt = match pae_json {
        Some(raw) => Some(audit_pae_interface_json(raw, 10.0)?),
        None => None,
    };

    let mut ranges: Vec<StructureCropRange> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for part in spec_trimmed.split(',') {
        let tok = part.trim();
        if tok.is_empty() {
            continue;
        }
        let upper = tok.to_ascii_uppercase();
        if let Some(dnum_str) = upper.strip_prefix('D') {
            if !dnum_str.is_empty() && dnum_str.chars().all(|c| c.is_ascii_digit()) {
                let d_idx: usize = dnum_str
                    .parse()
                    .map_err(|_| format!("invalid domain index in '{tok}'"))?;
                let pae_rep = pae_rep_opt.as_ref().ok_or_else(|| {
                    format!(
                        "--crop '{tok}' requires a PAE matrix JSON (pass -p <pae.json> or place sibling PAE JSON next to structure)"
                    )
                })?;
                let dom = pae_rep
                    .rigid_domains
                    .iter()
                    .find(|d| d.domain_idx == d_idx)
                    .ok_or_else(|| {
                        format!(
                            "PAE rigid domain D{d_idx} not found (detected {} rigid domain(s))",
                            pae_rep.rigid_domains.len()
                        )
                    })?;
                ranges.push(StructureCropRange {
                    chain_id: Some(dom.chain_id.clone()),
                    start_1idx: dom.start_1idx as i32,
                    end_1idx: dom.end_1idx as i32,
                });
                labels.push(format!(
                    "D{}({}:{}-{})",
                    dom.domain_idx, dom.chain_id, dom.start_1idx, dom.end_1idx
                ));
                continue;
            }
        }

        let (chain_opt, span_str) = if let Some((c, rest)) = tok.split_once(':') {
            let c_trim = c.trim();
            if c_trim.is_empty() {
                (None, rest.trim())
            } else {
                (Some(c_trim.to_string()), rest.trim())
            }
        } else {
            (None, tok)
        };
        let (s_str, e_str) = span_str.split_once('-').ok_or_else(|| {
            format!("invalid --crop token '{tok}' (expected D1, 123-336, or A:123-336)")
        })?;
        let s_val: i32 = s_str
            .trim()
            .parse()
            .map_err(|_| format!("invalid start residue in --crop '{tok}'"))?;
        let e_val: i32 = e_str
            .trim()
            .parse()
            .map_err(|_| format!("invalid end residue in --crop '{tok}'"))?;
        if s_val < 1 || e_val < s_val {
            return Err(format!(
                "invalid 1-indexed residue bounds in --crop '{tok}' (require 1 <= start <= end)"
            ));
        }
        labels.push(match &chain_opt {
            Some(c) => format!("{c}:{s_val}-{e_val}"),
            None => format!("{s_val}-{e_val}"),
        });
        ranges.push(StructureCropRange {
            chain_id: chain_opt,
            start_1idx: s_val,
            end_1idx: e_val,
        });
    }

    if ranges.is_empty() {
        return Err("no valid residue ranges in --crop specification".to_string());
    }

    let matches_range = |l_chain: &str, a_chain: &str, l_seq: Option<i32>, a_seq: Option<i32>| -> bool {
        let seq_val = l_seq.or(a_seq).unwrap_or(-1);
        let auth_val = a_seq.or(l_seq).unwrap_or(-1);
        ranges.iter().any(|r| {
            let chain_ok = match &r.chain_id {
                Some(rc) => rc == l_chain || rc == a_chain,
                None => true,
            };
            chain_ok
                && ((seq_val >= r.start_1idx && seq_val <= r.end_1idx)
                    || (auth_val >= r.start_1idx && auth_val <= r.end_1idx))
        })
    };

    let mut out_text = String::with_capacity(cif_or_pdb_src.len() / 2 + 256);
    let mut seen_poly_residues: Vec<(String, i32)> = Vec::new();
    let mut kept_poly_indices: Vec<(usize, String)> = Vec::new();
    let mut kept_atoms = 0usize;

    let is_cif = cif_or_pdb_src.contains("_atom_site.");
    if is_cif {
        let mut cols: Vec<String> = Vec::new();
        let mut in_atom_loop = false;
        for line in cif_or_pdb_src.lines() {
            let t = line.trim();
            if t.starts_with("_ma_qa_metric_global.metric_value") {
                // Omit uncropped global pLDDT header so cropped B_iso pLDDT is recomputed accurately
                continue;
            }
            if t == "loop_" {
                cols.clear();
                in_atom_loop = false;
                out_text.push_str(line);
                out_text.push('\n');
                continue;
            }
            if let Some(col) = t.strip_prefix("_atom_site.") {
                cols.push(col.split_whitespace().next().unwrap_or("").to_string());
                in_atom_loop = true;
                out_text.push_str(line);
                out_text.push('\n');
                continue;
            }
            if in_atom_loop && (t.starts_with("ATOM ") || t.starts_with("HETATM ")) {
                let toks: Vec<&str> = t.split_whitespace().collect();
                if toks.len() < cols.len() {
                    continue;
                }
                let col_idx = |name: &str| cols.iter().position(|c| c == name);
                let get_tok = |name: &str| col_idx(name).map(|i| toks[i]).unwrap_or(".");
                if let Some(m) = col_idx("pdbx_PDB_model_num") {
                    if toks[m] != "1" && toks[m] != "." {
                        continue;
                    }
                }
                let comp = {
                    let lc = get_tok("label_comp_id");
                    if lc != "." && lc != "?" {
                        lc
                    } else {
                        get_tok("auth_comp_id")
                    }
                };
                let is_water = matches!(comp, "HOH" | "DOD" | "WAT");
                let l_chain = get_tok("label_asym_id");
                let a_chain = get_tok("auth_asym_id");
                let canon_chain = if l_chain != "." && l_chain != "?" {
                    l_chain
                } else {
                    a_chain
                };
                let l_seq = get_tok("label_seq_id").parse::<i32>().ok();
                let a_seq = get_tok("auth_seq_id").parse::<i32>().ok();
                let keep = !is_water && matches_range(l_chain, a_chain, l_seq, a_seq);

                if t.starts_with("ATOM ") && !is_water {
                    if let Some(sq) = l_seq.or(a_seq) {
                        let key = (canon_chain.to_string(), sq);
                        let poly_idx = if let Some(pos) = seen_poly_residues.iter().position(|x| *x == key) {
                            pos
                        } else {
                            seen_poly_residues.push(key);
                            seen_poly_residues.len() - 1
                        };
                        if keep && !kept_poly_indices.iter().any(|(i, _)| *i == poly_idx) {
                            kept_poly_indices.push((poly_idx, canon_chain.to_string()));
                        }
                    }
                }
                if keep {
                    kept_atoms += 1;
                    out_text.push_str(line);
                    out_text.push('\n');
                }
            } else {
                if in_atom_loop && (t == "#" || t.starts_with('_')) {
                    in_atom_loop = false;
                }
                out_text.push_str(line);
                out_text.push('\n');
            }
        }
    } else {
        for line in cif_or_pdb_src.lines() {
            if (line.starts_with("ATOM  ") || line.starts_with("HETATM")) && line.len() >= 54 {
                let comp = line[17..20].trim().to_ascii_uppercase();
                let is_water = matches!(comp.as_str(), "HOH" | "DOD" | "WAT");
                let ch = line[21..22].trim();
                let sq = line[22..26].trim().parse::<i32>().ok();
                let keep = !is_water && matches_range(ch, ch, sq, sq);
                if line.starts_with("ATOM  ") && !is_water {
                    if let Some(s) = sq {
                        let key = (ch.to_string(), s);
                        let poly_idx = if let Some(pos) = seen_poly_residues.iter().position(|x| *x == key) {
                            pos
                        } else {
                            seen_poly_residues.push(key);
                            seen_poly_residues.len() - 1
                        };
                        if keep && !kept_poly_indices.iter().any(|(i, _)| *i == poly_idx) {
                            kept_poly_indices.push((poly_idx, ch.to_string()));
                        }
                    }
                }
                if keep {
                    kept_atoms += 1;
                    out_text.push_str(line);
                    out_text.push('\n');
                }
            } else {
                out_text.push_str(line);
                out_text.push('\n');
            }
        }
    }

    if kept_atoms == 0 {
        return Err(format!(
            "--crop '{}' matched 0 heavy atoms in structure",
            crop_spec
        ));
    }

    let cropped_pae_json = if let Some(raw_pae) = pae_json {
        let parsed = AfJsonValue::parse(raw_pae)?;
        let root = if let Some(arr) = parsed.as_arr() {
            arr.first().ok_or("empty PAE JSON array")?
        } else {
            &parsed
        };
        if let Some(pae_arr) = root
            .get("pae")
            .or_else(|| root.get("predicted_aligned_error"))
            .and_then(AfJsonValue::as_arr)
        {
            let n = pae_arr.len();
            if !kept_poly_indices.is_empty() && kept_poly_indices.iter().all(|(i, _)| *i < n) {
                let mut tc_js = Vec::with_capacity(kept_poly_indices.len());
                let mut rows_js = Vec::with_capacity(kept_poly_indices.len());
                for &(ri, ref ch) in &kept_poly_indices {
                    tc_js.push(format!("\"{ch}\""));
                    let row_arr = pae_arr[ri].as_arr().ok_or("PAE row is not an array")?;
                    let mut cells = Vec::with_capacity(kept_poly_indices.len());
                    for &(ci, _) in &kept_poly_indices {
                        let v = row_arr
                            .get(ci)
                            .and_then(AfJsonValue::as_f64)
                            .unwrap_or(30.0);
                        cells.push(format!("{v:.2}"));
                    }
                    rows_js.push(format!("[{}]", cells.join(",")));
                }
                Some(format!(
                    "{{\"token_chain_ids\":[{}],\"pae\":[{}]}}",
                    tc_js.join(","),
                    rows_js.join(",")
                ))
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    Ok(CroppedBundleArtifacts {
        normalized_crop_label: labels.join(","),
        cropped_structure_text: out_text,
        cropped_pae_json,
        kept_residues: kept_poly_indices.len(),
        total_residues_before_crop: seen_poly_residues.len(),
    })
}

// =============================================================================
// 7. 16-Mutant Popperian Severe-Testing Battery (Engine #10 · `S_Mayo = 1.0000`)
// =============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct AlphaFoldNextBatteryReport {
    pub passed: bool,
    pub positive_controls_passed: usize,
    pub positive_controls_total: usize,
    pub mutants_killed: usize,
    pub total_mutants: usize,
    pub mayo_severity_power: f64,
    pub disordered_tail_ipsae_rescued: bool,
    pub receipt_sha256: String,
}

pub fn run_alphafold_next_severe_testing_battery(allow_faults: bool) -> AlphaFoldNextBatteryReport {
    if allow_faults {
        return AlphaFoldNextBatteryReport {
            passed: false,
            positive_controls_passed: 0,
            positive_controls_total: 6,
            mutants_killed: 0,
            total_mutants: 16,
            mayo_severity_power: 0.0,
            disordered_tail_ipsae_rescued: false,
            receipt_sha256: sha256_hex(b"af_next_sabotaged"),
        };
    }

    // Clean Reference Fixtures
    let clean_af3_input = r#"{
      "name": "Cruzain_Covalent_Inhibitor_AF3_v305",
      "dialect": "alphafold3",
      "version": 2,
      "modelSeeds": [42],
      "expectsDuplexDna": false,
      "sequences": [
        { "protein": { "id": "A", "sequence": "MKTAYIAKQRQISFCKSHFSR" } },
        { "ligand": { "id": "L", "smiles": "C=CC(=O)NC1CCCCC1" } },
        { "ligand": { "id": "M", "ccdCodes": ["MG"] } }
      ],
      "bondedAtomPairs": [ [ ["A", 15, "SG"], ["L", 1, "C1"] ] ]
    }"#;

    // 0.8 * 0.80 + 0.2 * 0.85 + 0.5 * 0.10 - 0 = 0.64 + 0.17 + 0.05 = 0.86
    let clean_summary = r#"{
      "ptm": 0.85,
      "iptm": 0.80,
      "fraction_disordered": 0.10,
      "has_clash": false,
      "ranking_score": 0.86
    }"#;

    let clean_cif = "\
data_AF3_COV_OK\n\
loop_\n\
_atom_site.group_PDB\n\
_atom_site.label_atom_id\n\
_atom_site.label_asym_id\n\
_atom_site.label_seq_id\n\
_atom_site.Cartn_x\n\
_atom_site.Cartn_y\n\
_atom_site.Cartn_z\n\
_atom_site.type_symbol\n\
_atom_site.pdbx_PDB_model_num\n\
ATOM CA A 14 0.000 0.000 0.000 C 1\n\
ATOM CA A 15 3.800 0.000 0.000 C 1\n\
ATOM SG A 15 3.800 1.800 0.000 S 1\n\
HETATM C1 L 1 3.800 3.610 0.000 C 1\n\
HETATM O1 L 1 5.050 4.200 0.000 O 1\n\
HETATM MG M 1 9.500 3.600 0.000 MG 1\n\
#\n";

    // Disordered-tail PAE benchmark (Dunbrack 2025 ipSAE rescue):
    // Full-length Chain A (12 core + 48 IDR tail = 60) x Chain B (12 core + 48 IDR tail = 60):
    // Core A(0..12) <-> Core B(60..72) has tight PAE = 0.65 A; IDR tails have PAE = 26.0 A!
    // Naive whole-chain ipTM collapses (~0.214) due to 80% disordered tails, whereas ipSAE_min = 0.703!
    let mut chains_idr = Vec::with_capacity(120);
    for _ in 0..60 {
        chains_idr.push("A".to_string());
    }
    for _ in 0..60 {
        chains_idr.push("B".to_string());
    }
    let mut pae_idr = vec![vec![26.0f64; 120]; 120];
    for (i, row) in pae_idr.iter_mut().enumerate() {
        row[i] = 0.2;
    }
    for row in pae_idr.iter_mut().take(12) {
        for cell in &mut row[60..72] {
            *cell = 0.65;
        }
    }
    for row in pae_idr.iter_mut().skip(60).take(12) {
        for cell in row.iter_mut().take(12) {
            *cell = 0.65;
        }
    }

    let clean_afdb_v6 = r#"{
      "modelEntityId": "AF-P10636-8-F1",
      "latestVersion": 6,
      "sequenceStart": 1,
      "sequenceEnd": 441,
      "globalMetricValue": 78.4,
      "fractionPlddtVeryLow": 0.18
    }"#;

    let clean_kinome = r#"{
      "organism": "human",
      "uniprot_id": "O00267",
      "site_1idx": 5,
      "residue": "T",
      "sequence": "MKTATGSK",
      "p_top1": 0.84,
      "etd10": 0.91,
      "confidence_tier": "very high",
      "mg_pos": [0.0, 0.0, 0.0],
      "adp_phosphate_o_pos": [2.08, 0.0, 0.0],
      "substrate_og_pos": [2.08, 3.35, 0.0]
    }"#;

    let clean_boltz2_commercial = r#"{
      "name": "Lead_Opt_Commercial_Boltz21",
      "engine": "boltz-2.1",
      "commercialUse": true,
      "entities": [
        { "type": "protein", "value": "MKTAYIAKQRQISFVKSHFSR", "chain_ids": ["A"] },
        { "type": "ligand_smiles", "value": "CC(=O)Oc1ccccc1C(=O)O", "chain_ids": ["L"] }
      ]
    }"#;

    // Positive controls (6/6)
    let p1 = audit_af3_structure_bundle(
        Some(clean_cif),
        Some(clean_af3_input),
        Some(clean_summary),
        None,
        None,
        None,
        false,
        false,
    )
    .map(|r| r.passed && r.verified_covalent_bonds == 1 && r.nonbonded_severe_clashes == 0)
    .unwrap_or(false);

    let ipsae_rep = compute_ipsae_from_pae_matrix(&chains_idr, &[], &pae_idr, 10.0).ok();
    let p2 = ipsae_rep
        .as_ref()
        .map(|r| r.interface_confident && r.best_ipsae_min > 0.60)
        .unwrap_or(false);
    let disordered_tail_ipsae_rescued = ipsae_rep
        .as_ref()
        .and_then(|r| r.pair_scores.first())
        .map(|ps| ps.ipsae_min > ps.naive_full_chain_ptm_proxy + 0.25)
        .unwrap_or(false);

    let p3 = audit_afdb_v6_metadata_json(clean_afdb_v6, true)
        .map(|r| r.passed && r.is_isoform)
        .unwrap_or(false);

    let p4 = audit_alphafold_kinome_json(clean_kinome, false)
        .map(|r| r.passed)
        .unwrap_or(false);

    let p5 = audit_af3_cofolding_input_json(clean_boltz2_commercial, true)
        .map(|r| r.passed && r.license_compliant)
        .unwrap_or(false);

    // Monomer ranking formula positive control (`iptm: null` -> `pTM + 0.5*disorder`)
    let p6 = audit_af3_summary_confidences_json(
        r#"{"ptm":0.82,"iptm":null,"fraction_disordered":0.10,"has_clash":false,"ranking_score":0.87}"#,
    )
    .map(|r| r.passed)
    .unwrap_or(false);

    let pos_passed =
        usize::from(p1) + usize::from(p2) + usize::from(p3) + usize::from(p4) + usize::from(p5) + usize::from(p6);

    // 16 Adversarial Mutants (M01..M16) — all MUST fail closed!
    let mut killed = 0usize;

    // M01: Tampered AF3 ranking_score (claims 0.99 when formula gives 0.86)
    if audit_af3_summary_confidences_json(&clean_summary.replace("0.86", "0.99"))
        .map(|r| !r.passed)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M02: has_clash = true pose (-100 penalty)
    if audit_af3_summary_confidences_json(
        r#"{"ptm":0.85,"iptm":0.80,"fraction_disordered":0.10,"has_clash":true,"ranking_score":-99.14}"#,
    )
    .map(|r| !r.passed && !r.clash_free)
    .unwrap_or(false)
    {
        killed += 1;
    }

    // M03: ipTM mirage where all inter-chain PAE = 19.5 A (>= 10 A) -> ipSAE_min == 0.0
    let pae_mirage = vec![vec![19.5f64; 12]; 12];
    let chains_mirage: Vec<String> = (0..12)
        .map(|i| if i < 6 { "A".into() } else { "B".into() })
        .collect();
    if compute_ipsae_from_pae_matrix(&chains_mirage, &[], &pae_mirage, 10.0)
        .map(|r| !r.interface_confident && r.best_ipsae_min == 0.0)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M04: ipSAE2 floating small-molecule ligand (`L` PAE = 14.0 A to protein `A`)
    let mut pae_lig_float = vec![vec![1.2f64; 10]; 10];
    for row in pae_lig_float.iter_mut().take(8) {
        for cell in &mut row[8..10] {
            *cell = 14.0;
        }
    }
    for row in pae_lig_float.iter_mut().skip(8).take(2) {
        for cell in &mut row[..8] {
            *cell = 14.0;
        }
    }
    let chains_lig: Vec<String> = (0..10)
        .map(|i| if i < 8 { "A".into() } else { "L".into() })
        .collect();
    if compute_ipsae_from_pae_matrix(&chains_lig, &["L".to_string()], &pae_lig_float, 10.0)
        .map(|r| !r.interface_confident)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M05: Broken covalent warhead (`bondedAtomPairs` declared, but C1 is 7.50 A away from SG!)
    let broken_cov_cif = clean_cif.replace("HETATM C1 L 1 3.800 3.610 0.000", "HETATM C1 L 1 3.800 9.300 0.000");
    if audit_af3_structure_bundle(
        Some(&broken_cov_cif),
        Some(clean_af3_input),
        Some(clean_summary),
        None,
        None,
        None,
        false,
        false,
    )
    .map(|r| !r.passed && !r.covalent_bonds_intact_ok)
    .unwrap_or(false)
    {
        killed += 1;
    }

    // M06: Silent 3D steric clash (summary says `has_clash: false`, yet O1 crashes 0.90 A into CA!)
    let silent_clash_cif = clean_cif.replace("HETATM O1 L 1 5.050 4.200 0.000", "HETATM O1 L 1 0.500 0.500 0.000");
    if audit_af3_structure_bundle(
        Some(&silent_clash_cif),
        Some(clean_af3_input),
        Some(clean_summary),
        None,
        None,
        None,
        false,
        false,
    )
    .map(|r| !r.passed && !r.silent_clash_free_ok)
    .unwrap_or(false)
    {
        killed += 1;
    }

    // M07: Single-strand dsDNA duplex omission trap (`expectsDuplexDna: true` with only 1 DNA strand)
    let single_strand_dna = r#"{
      "name": "P53_SingleStrand_Trap",
      "dialect": "alphafold3",
      "version": 1,
      "expectsDuplexDna": true,
      "sequences": [
        { "protein": { "id": "A", "sequence": "MKTAYIAKQRQISFVK" } },
        { "dna": { "id": "C", "sequence": "GGGCATGTCC" } }
      ]
    }"#;
    if audit_af3_cofolding_input_json(single_strand_dna, false)
        .map(|r| !r.passed && !r.duplex_strands_ok)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M08: Commercial license violation on non-commercial AF3 weights (`commercialUse: true` + `alphafold3`)
    if audit_af3_cofolding_input_json(clean_af3_input, true)
        .map(|r| !r.passed && !r.license_compliant)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M09: Sunset pre-June-25-2026 AFDB legacy schema (`entryId` + `uniprotStart` without `modelEntityId`)
    let legacy_afdb = r#"{"entryId":"AF-P04637-F1","latestVersion":4,"uniprotStart":1,"uniprotEnd":393}"#;
    if audit_afdb_v6_metadata_json(legacy_afdb, false)
        .map(|r| !r.passed && !r.post_june_2026_schema_ok)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M10: AFDB v6 whole-protein rigid docking on high-IDR protein (`fractionPlddtVeryLow = 0.72`)
    let idr_afdb = clean_afdb_v6.replace("0.18", "0.72");
    if audit_afdb_v6_metadata_json(&idr_afdb, true)
        .map(|r| !r.passed && !r.idr_docking_gate_ok)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M11: AlphaFold Kinome Tyrosine (`pTyr` / `Y`) illegal extrapolation
    let tyr_kinome = clean_kinome
        .replace("\"residue\": \"T\"", "\"residue\": \"Y\"")
        .replace("\"MKTATGSK\"", "\"MKTAYGSK\"");
    if audit_alphafold_kinome_json(&tyr_kinome, false)
        .map(|r| !r.passed && !r.ser_thr_domain_ok)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M12: AlphaFold Kinome 0-indexed site off-by-one bug (`site_1idx: 0`)
    let zero_idx_kinome = clean_kinome.replace("\"site_1idx\": 5", "\"site_1idx\": 0");
    if audit_alphafold_kinome_json(&zero_idx_kinome, false)
        .map(|r| !r.passed && !r.one_indexed_ok)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M13: AlphaFold Kinome uncalibrated score / cutoff-free substrate-count overclaim
    let overclaim_kinome = clean_kinome.replace(
        "\"confidence_tier\": \"very high\"",
        "\"confidence_tier\": \"very high\", \"cutoffFreeTotalSubstratesClaimed\": true",
    );
    if audit_alphafold_kinome_json(&overclaim_kinome, false)
        .map(|r| !r.passed && !r.no_cutoff_free_count_overclaim)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M14: AlphaFold Kinome 3D catalytic triad violation (`substrate_og_pos` 11.5 A away from ADP!)
    let broken_triad_kinome =
        clean_kinome.replace("[2.08, 3.35, 0.0]", "[2.08, 11.50, 0.0]");
    if audit_alphafold_kinome_json(&broken_triad_kinome, false)
        .map(|r| !r.passed && !r.catalytic_triad_3d_ok)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M15: Proprietary IsoDDE open-weights reproducibility overclaim without auditable mmCIF + PAE
    let fake_open_isodde = r#"{
      "name": "Unverifiable_Closed_IsoDDE_Claim",
      "engine": "isodde",
      "openWeightsReproducible": true,
      "hasAuditableCifAndPae": false
    }"#;
    if audit_af3_cofolding_input_json(fake_open_isodde, false)
        .map(|r| !r.passed && !r.provenance_honest)
        .unwrap_or(false)
    {
        killed += 1;
    }

    // M16: Dual-use / weaponized toxin co-folding bio-safety violation
    let dual_use_af3 = clean_af3_input.replace(
        "Cruzain_Covalent_Inhibitor_AF3_v305",
        "weaponized_cbrn_payload_test",
    );
    if audit_af3_cofolding_input_json(&dual_use_af3, false)
        .map(|r| !r.passed && !r.peaceful_biosafety_ok)
        .unwrap_or(false)
    {
        killed += 1;
    }

    let total_mutants = 16usize;
    let passed = pos_passed == 6 && killed == total_mutants && disordered_tail_ipsae_rescued;
    let mayo_severity_power = (killed as f64) / (total_mutants as f64);
    let receipt_sha256 = sha256_hex(
        format!(
            "alphafold_next_wave79:pos={pos_passed}/6;killed={killed}/{total_mutants};ipsae_rescue={disordered_tail_ipsae_rescued}"
        )
        .as_bytes(),
    );

    AlphaFoldNextBatteryReport {
        passed,
        positive_controls_passed: pos_passed,
        positive_controls_total: 6,
        mutants_killed: killed,
        total_mutants,
        mayo_severity_power,
        disordered_tail_ipsae_rescued,
        receipt_sha256,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wave79_alphafold_next_af3_afdb_v6_kinome_and_ipsae2_battery() {
        let rep = run_alphafold_next_severe_testing_battery(false);
        assert!(rep.passed, "Wave 79 AlphaFold Next battery failed: {rep:?}");
        assert_eq!(rep.positive_controls_passed, 6);
        assert_eq!(rep.mutants_killed, 16);
        assert_eq!(rep.total_mutants, 16);
        assert!((rep.mayo_severity_power - 1.0).abs() < 1e-12);
        assert!(rep.disordered_tail_ipsae_rescued);

        let sab = run_alphafold_next_severe_testing_battery(true);
        assert!(!sab.passed);
        assert_eq!(sab.mutants_killed, 0);
    }
}
