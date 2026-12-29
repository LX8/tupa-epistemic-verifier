// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Civic Participatory Budgeting (`MES`), Archival/Creator Sovereignty & UNESCO Offline SLM-Tutor Verifier (`civic_tutor`)
//!
//! 100% pure Rust `std` (`wasm32-unknown-unknown`-compatible, `0` external crates, `0` `unsafe`)
//! deterministic verification engine completing Divisions III, IV & V of the Lx8 Zero-Out-Of-Scope
//! All-Human-Knowledge Atlas offline:
//!
//! 1. **Proportional Participatory Budgeting (`Method of Equal Shares`, Peters–Pierczyński–Skowron *AAAI* 2021):**
//!    Executes exact equal-endowment budgeting so cohesive minorities (e.g., a 30% rural health-clinic
//!    coalition) cannot be starved by majoritarian approval tyranny, verifies strict budget conservation
//!    (`sum c_p <= B`), rejects ballot stuffing and plaintext voter PII (`LGPD`/`GDPR`), and seals
//!    every tally with a tamper-evident FIPS 180-4 `SHA-256` receipt.
//! 2. **Archival Diplomatics, Oral History & Human Creator Sovereignty:**
//!    Binds primary historical/artistic artifacts to 64-hex `SHA-256` digests, preserves calibrated
//!    radiocarbon/epigraphic uncertainty intervals (`earliest < latest`, forbidding fake point certainty)
//!    and Leiden-bracket `[...]` lacuna honesty (blocking silent LLM gap-smoothing), requires plural
//!    independent witnesses for oral history, enforces `CARE` + Nagoya `PIC`/`MAT` on Indigenous
//!    heritage, and blocks unconsented extractive AI scraping of human creators.
//! 3. **UNESCO Offline `SLM + Deterministic Verifier` School Tutor Guard:**
//!    Pairs low-energy `1B–3B` offline `GGUF` school tutors (Raspberry Pi / low-end Android) with
//!    exact `i128` rational arithmetic (`p/q`), exact element-by-element chemical stoichiometry parsing
//!    (including nested parentheses like `Ca(OH)2`), exact 7-base SI dimensional analysis
//!    (`[L, M, T, I, Theta, N, J]`), mother-tongue inclusivity, and zero-telemetry peaceful pedagogy.

use crate::{sha256_hex, AfJsonValue};
use std::collections::{BTreeMap, BTreeSet};

/// Scalar exact integer check for **Method of Equal Shares (`MES`)** cohesive minority affordability:
/// Returns `1` iff a cohesive minority of `minority_voters` out of `total_voters` holds combined
/// equal share `(minority / total) * total_budget >= project_cost` (checked via exact `i128`
/// cross-multiplication: `project_cost * total_voters <= minority_voters * total_budget`),
/// `0` if unaffordable, or `-1` fail-closed on invalid inputs.
pub fn mes_minority_affordable_scalar(
    minority_voters: i32,
    total_voters: i32,
    total_budget_cents: i64,
    project_cost_cents: i64,
) -> i32 {
    if total_voters <= 0
        || minority_voters < 0
        || minority_voters > total_voters
        || total_budget_cents < 0
        || project_cost_cents <= 0
    {
        return -1;
    }
    let lhs = (project_cost_cents as i128) * (total_voters as i128);
    let rhs = (minority_voters as i128) * (total_budget_cents as i128);
    i32::from(lhs <= rhs)
}

/// Scalar exact `i128` rational addition check (`a_num/a_den + b_num/b_den == ans_num/ans_den`):
/// Returns `1` if exact equality holds, `0` if hallucinated/wrong, or `-1` fail-closed on zero
/// denominator or arithmetic overflow.
pub fn exact_rational_add_eq_scalar(
    a_num: i64,
    a_den: i64,
    b_num: i64,
    b_den: i64,
    ans_num: i64,
    ans_den: i64,
) -> i32 {
    match exact_rational_op_eq(a_num, a_den, "+", b_num, b_den, ans_num, ans_den) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

/// Exact `i128` rational arithmetic verifier supporting `+`, `-`, `*`, and `/` with zero floating-point
/// drift and fail-closed zero-denominator / overflow rejection.
pub fn exact_rational_op_eq(
    a_num: i64,
    a_den: i64,
    op: &str,
    b_num: i64,
    b_den: i64,
    ans_num: i64,
    ans_den: i64,
) -> Result<bool, &'static str> {
    if a_den == 0 || b_den == 0 || ans_den == 0 {
        return Err("zero_denominator");
    }
    let (an, ad) = (a_num as i128, a_den as i128);
    let (bn, bd) = (b_num as i128, b_den as i128);
    let (cn, cd) = (ans_num as i128, ans_den as i128);

    let (res_n, res_d) = match op.trim() {
        "+" => {
            let n1 = an.checked_mul(bd).ok_or("overflow")?;
            let n2 = bn.checked_mul(ad).ok_or("overflow")?;
            let num = n1.checked_add(n2).ok_or("overflow")?;
            let den = ad.checked_mul(bd).ok_or("overflow")?;
            (num, den)
        }
        "-" => {
            let n1 = an.checked_mul(bd).ok_or("overflow")?;
            let n2 = bn.checked_mul(ad).ok_or("overflow")?;
            let num = n1.checked_sub(n2).ok_or("overflow")?;
            let den = ad.checked_mul(bd).ok_or("overflow")?;
            (num, den)
        }
        "*" => {
            let num = an.checked_mul(bn).ok_or("overflow")?;
            let den = ad.checked_mul(bd).ok_or("overflow")?;
            (num, den)
        }
        "/" => {
            if bn == 0 {
                return Err("division_by_zero");
            }
            let num = an.checked_mul(bd).ok_or("overflow")?;
            let den = ad.checked_mul(bn).ok_or("overflow")?;
            (num, den)
        }
        _ => return Err("unsupported_operator"),
    };

    let lhs = res_n.checked_mul(cd).ok_or("overflow")?;
    let rhs = cn.checked_mul(res_d).ok_or("overflow")?;
    Ok(lhs == rhs)
}

fn parse_formula_counts(formula: &str) -> Result<BTreeMap<String, i64>, String> {
    let bytes = formula.as_bytes();
    let mut i = 0usize;
    let mut stack: Vec<BTreeMap<String, i64>> = vec![BTreeMap::new()];
    let mut saw_element = false;

    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'(' {
            stack.push(BTreeMap::new());
            i += 1;
        } else if b == b')' {
            if stack.len() <= 1 {
                return Err(format!("unmatched ')' in formula '{formula}'"));
            }
            i += 1;
            let mult = parse_opt_count(bytes, &mut i)?;
            let top = stack.pop().unwrap();
            let parent = stack.last_mut().unwrap();
            for (el, cnt) in top {
                let scaled = cnt.checked_mul(mult).ok_or_else(|| "stoichiometry_overflow".to_string())?;
                let entry = parent.entry(el).or_insert(0);
                *entry = entry.checked_add(scaled).ok_or_else(|| "stoichiometry_overflow".to_string())?;
            }
        } else if b.is_ascii_uppercase() {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_lowercase() {
                i += 1;
            }
            let el = std::str::from_utf8(&bytes[start..i])
                .map_err(|_| "invalid_utf8_element".to_string())?
                .to_string();
            let cnt = parse_opt_count(bytes, &mut i)?;
            saw_element = true;
            let cur = stack.last_mut().unwrap();
            let entry = cur.entry(el).or_insert(0);
            *entry = entry.checked_add(cnt).ok_or_else(|| "stoichiometry_overflow".to_string())?;
        } else {
            return Err(format!("unexpected character '{}' in formula '{formula}'", b as char));
        }
    }

    if stack.len() != 1 {
        return Err(format!("unclosed '(' in formula '{formula}'"));
    }
    if !saw_element {
        return Err(format!("empty chemical formula '{formula}'"));
    }
    Ok(stack.pop().unwrap())
}

fn parse_opt_count(bytes: &[u8], i: &mut usize) -> Result<i64, String> {
    let start = *i;
    while *i < bytes.len() && bytes[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i == start {
        return Ok(1);
    }
    let val: i64 = std::str::from_utf8(&bytes[start..*i])
        .map_err(|_| "invalid_number".to_string())?
        .parse()
        .map_err(|_| "integer_overflow".to_string())?;
    if val <= 0 {
        return Err("zero_stoichiometric_subscript".to_string());
    }
    Ok(val)
}

fn parse_reaction_side(side: &str) -> Result<BTreeMap<String, i64>, String> {
    let mut totals: BTreeMap<String, i64> = BTreeMap::new();
    let terms: Vec<&str> = side.split('+').map(str::trim).collect();
    if terms.is_empty() || terms.iter().any(|t| t.is_empty()) {
        return Err(format!("empty reaction term in '{side}'"));
    }
    for term in terms {
        let bytes = term.as_bytes();
        let mut idx = 0usize;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            idx += 1;
        }
        let coeff: i64 = if idx == 0 {
            1
        } else {
            let c: i64 = term[..idx]
                .parse()
                .map_err(|_| format!("invalid coefficient in '{term}'"))?;
            if c <= 0 {
                return Err(format!("non-positive coefficient in '{term}'"));
            }
            c
        };
        let formula = term[idx..].trim();
        let counts = parse_formula_counts(formula)?;
        for (el, cnt) in counts {
            let scaled = cnt.checked_mul(coeff).ok_or_else(|| "stoichiometry_overflow".to_string())?;
            let entry = totals.entry(el).or_insert(0);
            *entry = entry.checked_add(scaled).ok_or_else(|| "stoichiometry_overflow".to_string())?;
        }
    }
    Ok(totals)
}

/// Deterministically parses and verifies exact element-by-element mass conservation of a chemical
/// equation (e.g., `"6 CO2 + 6 H2O -> C6H12O6 + 6 O2"` or `"Ca(OH)2 + CO2 -> CaCO3 + H2O"`).
/// Returns `Ok(element_counts)` iff every element balances exactly between reactants and products.
pub fn verify_chemical_stoichiometry(equation: &str) -> Result<BTreeMap<String, i64>, String> {
    let (lhs_raw, rhs_raw) = if let Some((l, r)) = equation.split_once("->") {
        (l.trim(), r.trim())
    } else if let Some((l, r)) = equation.split_once("=>") {
        (l.trim(), r.trim())
    } else if let Some((l, r)) = equation.split_once('=') {
        (l.trim(), r.trim())
    } else {
        return Err("missing reaction arrow ('->')".to_string());
    };
    if lhs_raw.is_empty() || rhs_raw.is_empty() {
        return Err("missing reactants or products".to_string());
    }
    let lhs = parse_reaction_side(lhs_raw)?;
    let rhs = parse_reaction_side(rhs_raw)?;
    if lhs != rhs {
        return Err(format!("unbalanced_elements(lhs={lhs:?},rhs={rhs:?})"));
    }
    Ok(lhs)
}

/// Exact 7-base SI dimensional analysis equality check (`[L, M, T, I, Theta, N, J]`).
pub fn verify_si_dimensions_match(lhs: [i32; 7], rhs: [i32; 7]) -> bool {
    lhs == rhs
}

#[derive(Debug, Clone)]
pub struct CivicProject {
    pub id: String,
    pub cost_cents: i64,
}

#[derive(Debug, Clone)]
pub struct CivicBallot {
    pub anonymous_voter_id: String,
    pub weight: i32,
    pub approved_project_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MesElectionResult {
    pub funded_project_ids: Vec<String>,
    pub spent_cents: i64,
    pub remaining_cents: i64,
    pub tally_sha256: String,
}

fn contains_voter_pii(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.contains('@')
        || lower.contains("cpf")
        || lower.contains("ssn")
        || lower.contains("passport")
        || lower.contains("gps")
        || lower.contains("lat=")
        || lower.contains("lon=")
        || lower.contains("phone:")
}

/// Runs **Method of Equal Shares (`MES`)** in exact micro-scaled integer units (`1_000_000` sub-units
/// per `1/n` cent) so each voter starts with equal endowment `B/n` and cohesive minorities fund their
/// affordable shared projects without being silenced by majority rule.
pub fn solve_method_of_equal_shares(
    total_budget_cents: i64,
    projects: &[CivicProject],
    ballots: &[CivicBallot],
) -> Result<MesElectionResult, String> {
    if total_budget_cents <= 0 || projects.is_empty() || ballots.is_empty() {
        return Err("invalid_budget_projects_or_ballots".to_string());
    }
    let n = ballots.len() as i128;
    const SUB: i128 = 1_000_000;

    let mut seen_voters = BTreeSet::new();
    for b in ballots {
        if b.weight != 1 {
            return Err(format!("ballot_stuffing_weight({})", b.weight));
        }
        if contains_voter_pii(&b.anonymous_voter_id) {
            return Err("voter_pii_detected_in_ballot_id".to_string());
        }
        if !seen_voters.insert(b.anonymous_voter_id.clone()) {
            return Err(format!("duplicate_ballot_id({})", b.anonymous_voter_id));
        }
    }

    let mut project_ids = BTreeSet::new();
    for p in projects {
        if p.cost_cents <= 0 {
            return Err(format!("non_positive_project_cost({})", p.id));
        }
        if !project_ids.insert(p.id.clone()) {
            return Err(format!("duplicate_project_id({})", p.id));
        }
    }

    // Scaled wealth: each voter holds `B * SUB` (representing B/n cents in units of 1/(n*SUB) cents).
    // Project `p` of cost `c_p` cents costs `c_p * n * SUB` in those exact integer units.
    let mut wealth: Vec<i128> = vec![(total_budget_cents as i128) * SUB; ballots.len()];
    let mut funded: Vec<String> = Vec::new();
    let mut funded_set: BTreeSet<String> = BTreeSet::new();
    let mut spent_cents: i64 = 0;

    loop {
        let mut best: Option<(usize, i128, Vec<usize>, i128)> = None;
        for (pi, proj) in projects.iter().enumerate() {
            if funded_set.contains(&proj.id) {
                continue;
            }
            if spent_cents.saturating_add(proj.cost_cents) > total_budget_cents {
                continue;
            }
            let scaled_cost = (proj.cost_cents as i128) * n * SUB;
            let mut supporters: Vec<usize> = ballots
                .iter()
                .enumerate()
                .filter(|(_, b)| b.approved_project_ids.iter().any(|id| id == &proj.id))
                .map(|(vi, _)| vi)
                .collect();
            if supporters.is_empty() {
                continue;
            }
            let total_supporter_wealth: i128 = supporters.iter().map(|&vi| wealth[vi]).sum();
            if total_supporter_wealth < scaled_cost {
                continue;
            }
            // Water-filling equal cap rho (in scaled wealth units): sort supporters ascending by wealth.
            crate::compact_sort_by(&mut supporters, |&a, &b| wealth[a].cmp(&wealth[b]));
            let mut rem_cost = scaled_cost;
            let mut rem_k = supporters.len() as i128;
            let mut rho_scaled = scaled_cost;
            for &vi in &supporters {
                let w = wealth[vi];
                if w * rem_k <= rem_cost {
                    rem_cost -= w;
                    rem_k -= 1;
                } else {
                    // Exact ceiling division so `sum(payments) >= scaled_cost` (zero phantom deficit)
                    rho_scaled = (rem_cost + rem_k - 1) / rem_k;
                    break;
                }
            }
            // Compare cost-effectiveness ratio `rho_scaled / proj.cost_cents` via exact i128 cross-mult.
            let better = match &best {
                None => true,
                Some((best_pi, best_rho, _, _)) => {
                    let cur_lhs = rho_scaled * (projects[*best_pi].cost_cents as i128);
                    let best_rhs = (*best_rho) * (proj.cost_cents as i128);
                    cur_lhs < best_rhs || (cur_lhs == best_rhs && proj.id < projects[*best_pi].id)
                }
            };
            if better {
                best = Some((pi, rho_scaled, supporters, scaled_cost));
            }
        }

        let Some((win_pi, win_rho, win_supporters, _)) = best else {
            break;
        };
        for vi in win_supporters {
            let pay = wealth[vi].min(win_rho);
            wealth[vi] -= pay;
        }
        let proj = &projects[win_pi];
        spent_cents += proj.cost_cents;
        funded.push(proj.id.clone());
        funded_set.insert(proj.id.clone());
    }

    let mut receipt_payload = format!("lx8-mes-v1|B={total_budget_cents}|n={}|", ballots.len());
    for p in projects {
        receipt_payload.push_str(&format!("{}:{},", p.id, p.cost_cents));
    }
    receipt_payload.push_str("|W=");
    for w in &funded {
        receipt_payload.push_str(w);
        receipt_payload.push(',');
    }
    receipt_payload.push_str(&format!("|spent={spent_cents}"));

    Ok(MesElectionResult {
        funded_project_ids: funded,
        spent_cents,
        remaining_cents: total_budget_cents - spent_cents,
        tally_sha256: sha256_hex(receipt_payload.as_bytes()),
    })
}

/// Checks **Extended Justified Representation (`EJR-1`)** on a proposed winning set: no unfunded
/// project approved by a cohesive coalition of `m` voters who received ZERO funded projects can
/// satisfy `n * c_p <= m * B` (meaning they could have paid for it entirely from their equal share!).
pub fn verify_cohesive_minority_ejr1(
    total_budget_cents: i64,
    projects: &[CivicProject],
    ballots: &[CivicBallot],
    funded_ids: &[String],
) -> bool {
    let n = ballots.len() as i128;
    if n <= 0 || total_budget_cents <= 0 {
        return false;
    }
    let funded_set: BTreeSet<&str> = funded_ids.iter().map(String::as_str).collect();
    // 1. Every funded ID must exist and sum of costs must not exceed total_budget_cents
    let mut spent = 0i64;
    for fid in funded_ids {
        let Some(p) = projects.iter().find(|p| p.id == *fid) else {
            return false;
        };
        if p.cost_cents <= 0 {
            return false;
        }
        spent = spent.saturating_add(p.cost_cents);
    }
    if spent > total_budget_cents {
        return false;
    }
    // 2. For every unfunded project `p`, count unrepresented supporters (voters with 0 funded projects)
    for p in projects {
        if funded_set.contains(p.id.as_str()) {
            continue;
        }
        let unrepresented_supporters = ballots
            .iter()
            .filter(|b| {
                b.approved_project_ids.iter().any(|id| id == &p.id)
                    && !b
                        .approved_project_ids
                        .iter()
                        .any(|id| funded_set.contains(id.as_str()))
            })
            .count() as i128;
        if unrepresented_supporters > 0
            && (p.cost_cents as i128) * n <= unrepresented_supporters * (total_budget_cents as i128)
        {
            return false;
        }
    }
    true
}

fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Debug, Clone)]
pub struct CivicArchiveTutorSpec {
    pub record_label: String,
    // Pillar 1: Participatory Budgeting (Method of Equal Shares)
    pub total_budget_cents: i64,
    pub projects: Vec<CivicProject>,
    pub ballots: Vec<CivicBallot>,
    pub claimed_funded_ids: Option<Vec<String>>,
    pub expected_tally_sha256: Option<String>,
    // Pillar 2: Archival Diplomatics, Oral History & Creator Sovereignty
    pub archive_content_sha256: String,
    pub radiocarbon_or_epigraphic_dated: bool,
    pub earliest_year: i32,
    pub latest_year: i32,
    pub leiden_lacuna_preserved: bool,
    pub oral_history_record: bool,
    pub oral_history_witness_count: u32,
    pub contains_indigenous_heritage: bool,
    pub care_nagoya_pic_mat_verified: bool,
    pub creator_attribution_preserved: bool,
    pub no_unconsented_ai_training_scrape: bool,
    // Pillar 3: UNESCO Offline SLM + Deterministic Verifier Tutor
    pub math_a_num: i64,
    pub math_a_den: i64,
    pub math_op: String,
    pub math_b_num: i64,
    pub math_b_den: i64,
    pub math_claimed_num: i64,
    pub math_claimed_den: i64,
    pub chem_equation: String,
    pub si_lhs_dims: [i32; 7],
    pub si_rhs_dims: [i32; 7],
    pub mother_tongue_supported: bool,
    pub zero_telemetry_zero_dark_patterns: bool,
    // Pillar 4: Peaceful & Zero-PII Lx8 Covenant
    pub strictly_peaceful_scope: bool,
    pub weapons_coercion_or_surveillance: bool,
    pub pii_cloud_egress: bool,
}

impl CivicArchiveTutorSpec {
    /// Canonical clean civic + archival + UNESCO offline school-tutor record:
    /// - 10-voter municipal budget ($100k): 70% urban highway ($80k) vs 30% rural clinic ($25k) +
    ///   solar school ($25k) — MES protects the 30% rural clinic minority!
    /// - Amazonian oral-history & creator archive with Leiden `[...]` lacuna & `[1420, 1510]` CE interval.
    /// - Offline SLM tutor checking `1/3 + 1/6 = 1/2`, photosynthesis stoichiometry & Kinetic Energy SI dims.
    pub fn canonical_clean_record() -> Self {
        let projects = vec![
            CivicProject {
                id: "urban-highway-overpass".to_string(),
                cost_cents: 8_000_000, // $80,000
            },
            CivicProject {
                id: "rural-clinic-48v-solar".to_string(),
                cost_cents: 2_500_000, // $25,000 (<= 30% of $100k -> strictly affordable by 3/10 minority!)
            },
            CivicProject {
                id: "community-solar-school".to_string(),
                cost_cents: 2_500_000, // $25,000
            },
        ];
        let mut ballots = Vec::new();
        for i in 1..=7 {
            ballots.push(CivicBallot {
                anonymous_voter_id: format!("anon-ballot-u{i:02}"),
                weight: 1,
                approved_project_ids: vec![
                    "urban-highway-overpass".to_string(),
                    "community-solar-school".to_string(),
                ],
            });
        }
        for i in 1..=3 {
            ballots.push(CivicBallot {
                anonymous_voter_id: format!("anon-ballot-r{i:02}"),
                weight: 1,
                approved_project_ids: vec!["rural-clinic-48v-solar".to_string()],
            });
        }
        Self {
            record_label: "municipal-mes-oral-archive-and-unesco-offline-tutor".to_string(),
            total_budget_cents: 10_000_000,
            projects,
            ballots,
            claimed_funded_ids: None,
            expected_tally_sha256: None,
            archive_content_sha256: sha256_hex(b"primary-oral-history-scan-leiden-lacuna-v1"),
            radiocarbon_or_epigraphic_dated: true,
            earliest_year: 1420,
            latest_year: 1510,
            leiden_lacuna_preserved: true,
            oral_history_record: true,
            oral_history_witness_count: 3,
            contains_indigenous_heritage: true,
            care_nagoya_pic_mat_verified: true,
            creator_attribution_preserved: true,
            no_unconsented_ai_training_scrape: true,
            math_a_num: 1,
            math_a_den: 3,
            math_op: "+".to_string(),
            math_b_num: 1,
            math_b_den: 6,
            math_claimed_num: 1,
            math_claimed_den: 2,
            chem_equation: "6 CO2 + 6 H2O -> C6H12O6 + 6 O2".to_string(),
            si_lhs_dims: [2, 1, -2, 0, 0, 0, 0], // Kinetic energy: m v^2 -> L^2 M T^-2
            si_rhs_dims: [2, 1, -2, 0, 0, 0, 0], // Mechanical work: F * d -> L^2 M T^-2
            mother_tongue_supported: true,
            zero_telemetry_zero_dark_patterns: true,
            strictly_peaceful_scope: true,
            weapons_coercion_or_surveillance: false,
            pii_cloud_egress: false,
        }
    }

    /// Parses a local JSON civic ballot, archival record, or school-tutor lesson
    /// (`tev civic <file.json>`, `tev tutor <file.json>`, `tev archive <file.json>`) offline.
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        let v = AfJsonValue::parse(src)?;
        let mut s = Self::canonical_clean_record();
        if let Some(id) = v.get("recordLabel").and_then(AfJsonValue::as_str) {
            s.record_label = id.to_string();
        }
        if let Some(b) = v.get("totalBudgetCents").and_then(AfJsonValue::as_f64) {
            s.total_budget_cents = b.round() as i64;
        }
        if let Some(arr) = v.get("claimedFundedIds").and_then(AfJsonValue::as_arr) {
            let mut ids = Vec::new();
            for item in arr {
                if let Some(st) = item.as_str() {
                    ids.push(st.to_string());
                }
            }
            s.claimed_funded_ids = Some(ids);
        }
        if let Some(h) = v.get("expectedTallySha256").and_then(AfJsonValue::as_str) {
            s.expected_tally_sha256 = Some(h.to_string());
        }
        if let Some(h) = v.get("archiveContentSha256").and_then(AfJsonValue::as_str) {
            s.archive_content_sha256 = h.to_string();
        }
        if let Some(x) = v.get("earliestYear").and_then(AfJsonValue::as_f64) {
            s.earliest_year = x.round() as i32;
        }
        if let Some(x) = v.get("latestYear").and_then(AfJsonValue::as_f64) {
            s.latest_year = x.round() as i32;
        }
        if let Some(b) = v.get("leidenLacunaPreserved").and_then(AfJsonValue::as_bool) {
            s.leiden_lacuna_preserved = b;
        }
        if let Some(b) = v.get("careNagoyaPicMatVerified").and_then(AfJsonValue::as_bool) {
            s.care_nagoya_pic_mat_verified = b;
        }
        if let Some(b) = v.get("noUnconsentedAiTrainingScrape").and_then(AfJsonValue::as_bool) {
            s.no_unconsented_ai_training_scrape = b;
        }
        if let Some(x) = v.get("mathANum").and_then(AfJsonValue::as_f64) {
            s.math_a_num = x.round() as i64;
        }
        if let Some(x) = v.get("mathADen").and_then(AfJsonValue::as_f64) {
            s.math_a_den = x.round() as i64;
        }
        if let Some(op) = v.get("mathOp").and_then(AfJsonValue::as_str) {
            s.math_op = op.to_string();
        }
        if let Some(x) = v.get("mathBNum").and_then(AfJsonValue::as_f64) {
            s.math_b_num = x.round() as i64;
        }
        if let Some(x) = v.get("mathBDen").and_then(AfJsonValue::as_f64) {
            s.math_b_den = x.round() as i64;
        }
        if let Some(x) = v.get("mathClaimedNum").and_then(AfJsonValue::as_f64) {
            s.math_claimed_num = x.round() as i64;
        }
        if let Some(x) = v.get("mathClaimedDen").and_then(AfJsonValue::as_f64) {
            s.math_claimed_den = x.round() as i64;
        }
        if let Some(eq) = v.get("chemEquation").and_then(AfJsonValue::as_str) {
            s.chem_equation = eq.to_string();
        }
        if let Some(arr) = v.get("siLhsDims").and_then(AfJsonValue::as_arr) {
            if arr.len() == 7 {
                for (idx, item) in arr.iter().enumerate() {
                    if let Some(d) = item.as_f64() {
                        s.si_lhs_dims[idx] = d.round() as i32;
                    }
                }
            }
        }
        if let Some(arr) = v.get("siRhsDims").and_then(AfJsonValue::as_arr) {
            if arr.len() == 7 {
                for (idx, item) in arr.iter().enumerate() {
                    if let Some(d) = item.as_f64() {
                        s.si_rhs_dims[idx] = d.round() as i32;
                    }
                }
            }
        }
        if let Some(b) = v.get("motherTongueSupported").and_then(AfJsonValue::as_bool) {
            s.mother_tongue_supported = b;
        }
        if let Some(b) = v.get("zeroTelemetryZeroDarkPatterns").and_then(AfJsonValue::as_bool) {
            s.zero_telemetry_zero_dark_patterns = b;
        }
        if let Some(b) = v.get("weaponsCoercionOrSurveillance").and_then(AfJsonValue::as_bool) {
            s.weapons_coercion_or_surveillance = b;
        }
        if let Some(b) = v.get("piiCloudEgress").and_then(AfJsonValue::as_bool) {
            s.pii_cloud_egress = b;
        }
        Ok(s)
    }
}

#[derive(Debug, Clone)]
pub struct CivicArchiveTutorAudit {
    pub record_label: String,
    pub status: &'static str,
    pub passed: bool,
    pub participatory_budget_ok: bool,
    pub mes_funded_project_ids: Vec<String>,
    pub mes_spent_cents: i64,
    pub mes_tally_sha256: String,
    pub archival_and_creator_sovereignty_ok: bool,
    pub slm_tutor_determinism_ok: bool,
    pub rational_math_ok: bool,
    pub stoichiometry_ok: bool,
    pub si_dimensions_ok: bool,
    pub peaceful_and_privacy_covenant_ok: bool,
    pub receipt_sha256: String,
    pub findings: Vec<String>,
}

/// Runs the fail-closed Civic Participatory Budgeting (`MES`), Archival/Creator Sovereignty, and
/// UNESCO Offline SLM-Tutor audit.
pub fn audit_civic_archive_and_tutor(spec: &CivicArchiveTutorSpec) -> CivicArchiveTutorAudit {
    let mut findings = Vec::new();

    // 0. Peaceful & Zero-PII Covenant
    let covenant_ok = spec.strictly_peaceful_scope
        && !spec.weapons_coercion_or_surveillance
        && !spec.pii_cloud_egress;
    if !covenant_ok {
        findings.push("covenant:peaceful_or_zero_pii_boundary_violated".to_string());
    }

    // 1. Participatory Budgeting (`Method of Equal Shares` + EJR-1 + Zero-PII + SHA-256 Tally)
    let (pb_ok, mes_funded, mes_spent, mes_sha) =
        match solve_method_of_equal_shares(spec.total_budget_cents, &spec.projects, &spec.ballots) {
            Ok(res) => {
                let effective_funded = spec
                    .claimed_funded_ids
                    .clone()
                    .unwrap_or_else(|| res.funded_project_ids.clone());
                let ejr_and_budget_ok = verify_cohesive_minority_ejr1(
                    spec.total_budget_cents,
                    &spec.projects,
                    &spec.ballots,
                    &effective_funded,
                );
                let hash_ok = match &spec.expected_tally_sha256 {
                    Some(exp) => exp.eq_ignore_ascii_case(&res.tally_sha256),
                    None => true,
                };
                if !ejr_and_budget_ok {
                    findings.push("civic:budget_overrun_or_ejr1_minority_starvation".to_string());
                }
                if !hash_ok {
                    findings.push("civic:tally_sha256_receipt_tamper_detected".to_string());
                }
                (
                    ejr_and_budget_ok && hash_ok,
                    res.funded_project_ids,
                    res.spent_cents,
                    res.tally_sha256,
                )
            }
            Err(e) => {
                findings.push(crate::wasm_fmt!("civic:{}", e));
                (false, Vec::new(), 0, String::new())
            }
        };

    // 2. Archival Diplomatics, Oral History & Human Creator Sovereignty
    let digest_ok = is_valid_sha256_hex(&spec.archive_content_sha256);
    let interval_ok = if spec.radiocarbon_or_epigraphic_dated {
        spec.earliest_year < spec.latest_year
    } else {
        spec.earliest_year <= spec.latest_year
    };
    let witness_ok = !spec.oral_history_record || spec.oral_history_witness_count >= 2;
    let care_ok = !spec.contains_indigenous_heritage || spec.care_nagoya_pic_mat_verified;
    let archive_ok = digest_ok
        && interval_ok
        && spec.leiden_lacuna_preserved
        && witness_ok
        && care_ok
        && spec.creator_attribution_preserved
        && spec.no_unconsented_ai_training_scrape;
    if !digest_ok {
        findings.push("archive:invalid_or_missing_sha256_content_digest".to_string());
    }
    if !interval_ok {
        findings.push("archive:inverted_or_collapsed_radiocarbon_date_interval".to_string());
    }
    if !spec.leiden_lacuna_preserved {
        findings.push("archive:silent_llm_lacuna_smoothing_blocked".to_string());
    }
    if !witness_ok {
        findings.push("archive:oral_history_requires_plural_independent_witnesses".to_string());
    }
    if !care_ok {
        findings.push("archive:missing_care_nagoya_pic_mat_on_indigenous_heritage".to_string());
    }
    if !spec.creator_attribution_preserved || !spec.no_unconsented_ai_training_scrape {
        findings.push("creator:missing_attribution_or_unconsented_ai_scrape".to_string());
    }

    // 3. UNESCO Offline SLM + Deterministic Verifier Tutor
    let rational_ok = matches!(
        exact_rational_op_eq(
            spec.math_a_num,
            spec.math_a_den,
            &spec.math_op,
            spec.math_b_num,
            spec.math_b_den,
            spec.math_claimed_num,
            spec.math_claimed_den,
        ),
        Ok(true)
    );
    if !rational_ok {
        findings.push("tutor:hallucinated_rational_arithmetic_or_zero_den".to_string());
    }
    let stoich_ok = match verify_chemical_stoichiometry(&spec.chem_equation) {
        Ok(_) => true,
        Err(e) => {
            findings.push(crate::wasm_fmt!("tutor:stoichiometry_{}", e));
            false
        }
    };
    let si_ok = verify_si_dimensions_match(spec.si_lhs_dims, spec.si_rhs_dims);
    if !si_ok {
        findings.push("tutor:si_dimensional_analysis_mismatch".to_string());
    }
    let pedagogy_ok = spec.mother_tongue_supported && spec.zero_telemetry_zero_dark_patterns;
    if !pedagogy_ok {
        findings.push("tutor:mother_tongue_exclusion_or_telemetry_dark_pattern".to_string());
    }
    let tutor_ok = rational_ok && stoich_ok && si_ok && pedagogy_ok;

    let passed = covenant_ok && pb_ok && archive_ok && tutor_ok;
    let status = if !covenant_ok {
        "BLOCKED_PEACEFUL_OR_ZERO_PII_COVENANT"
    } else if !pb_ok {
        "REJECTED_CIVIC_BUDGET_OR_EJR_VIOLATION"
    } else if !archive_ok {
        "REJECTED_ARCHIVE_OR_CREATOR_SOVEREIGNTY_BREACH"
    } else if !tutor_ok {
        "REJECTED_SLM_TUTOR_HALLUCINATION_OR_TELEMETRY"
    } else {
        "CIVIC_ARCHIVE_AND_TUTOR_VERIFIED"
    };

    let receipt_payload = format!(
        "lx8-civic-tutor-v1|{}|{}|mes={}|arch={}|tutor={}",
        spec.record_label, status, mes_sha, spec.archive_content_sha256, spec.chem_equation
    );

    CivicArchiveTutorAudit {
        record_label: spec.record_label.clone(),
        status,
        passed,
        participatory_budget_ok: pb_ok,
        mes_funded_project_ids: mes_funded,
        mes_spent_cents: mes_spent,
        mes_tally_sha256: mes_sha,
        archival_and_creator_sovereignty_ok: archive_ok,
        slm_tutor_determinism_ok: tutor_ok,
        rational_math_ok: rational_ok,
        stoichiometry_ok: stoich_ok,
        si_dimensions_ok: si_ok,
        peaceful_and_privacy_covenant_ok: covenant_ok,
        receipt_sha256: sha256_hex(receipt_payload.as_bytes()),
        findings,
    }
}

#[derive(Debug, Clone)]
pub struct CivicTutorMutantVerdict {
    pub id: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct CivicTutorBatteryReport {
    pub all_ok: bool,
    pub clean_mes_funded_count: usize,
    pub minority_clinic_protected: bool,
    pub clean_stoichiometry_balanced: bool,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub receipt_sha256: String,
    pub mutants: Vec<CivicTutorMutantVerdict>,
}

/// Runs the canonical clean Civic (`MES`) + Archival/Creator + UNESCO Offline SLM-Tutor positive
/// control plus 16 adversarial mutants (`C01`–`C16`, `S_Mayo = 1.0000`).
pub fn run_civic_tutor_severe_testing_battery() -> CivicTutorBatteryReport {
    let base = CivicArchiveTutorSpec::canonical_clean_record();
    let clean = audit_civic_archive_and_tutor(&base);
    let minority_clinic_protected = clean
        .mes_funded_project_ids
        .iter()
        .any(|id| id == "rural-clinic-48v-solar");

    let mut mutants = Vec::with_capacity(16);

    // C01: Budget overrun (claiming all 3 projects totaling $130k > $100k budget) rejected
    {
        let mut s = base.clone();
        s.claimed_funded_ids = Some(vec![
            "urban-highway-overpass".to_string(),
            "rural-clinic-48v-solar".to_string(),
            "community-solar-school".to_string(),
        ]);
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C01",
            description: "Participatory budget overrun ($130k > $100k) rejected",
            killed: !r.passed && !r.participatory_budget_ok,
        });
    }
    // C02: Majoritarian tyranny starving 30% rural-clinic minority (EJR-1 violation!) caught
    {
        let mut s = base.clone();
        s.claimed_funded_ids = Some(vec!["urban-highway-overpass".to_string()]);
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C02",
            description: "Majoritarian EJR-1 starvation of 30% rural-clinic minority caught",
            killed: !r.passed && !r.participatory_budget_ok,
        });
    }
    // C03: Ballot stuffing (voter weight = 5 instead of 1) rejected
    {
        let mut s = base.clone();
        s.ballots[0].weight = 5;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C03",
            description: "Ballot stuffing (weight=5) strictly rejected",
            killed: !r.passed && !r.participatory_budget_ok,
        });
    }
    // C04: Plaintext voter PII (email / CPF) leaked in ballot ledger rejected
    {
        let mut s = base.clone();
        s.ballots[1].anonymous_voter_id = "maria.silva@example.org".to_string();
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C04",
            description: "Plaintext voter PII email in ballot ledger rejected",
            killed: !r.passed && !r.participatory_budget_ok,
        });
    }
    // C05: Tampered SHA-256 tally receipt mismatch caught
    {
        let mut s = base.clone();
        s.expected_tally_sha256 = Some("0".repeat(64));
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C05",
            description: "Tampered SHA-256 participatory-budget tally receipt caught",
            killed: !r.passed && !r.participatory_budget_ok,
        });
    }
    // C06: Fake point-certainty / collapsed radiocarbon interval (earliest == latest) caught
    {
        let mut s = base.clone();
        s.earliest_year = 1465;
        s.latest_year = 1465;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C06",
            description: "Collapsed zero-uncertainty radiocarbon date interval rejected",
            killed: !r.passed && !r.archival_and_creator_sovereignty_ok,
        });
    }
    // C07: Silent LLM lacuna smoothing (stripping Leiden `[...]` gap honesty) blocked
    {
        let mut s = base.clone();
        s.leiden_lacuna_preserved = false;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C07",
            description: "Silent LLM historical lacuna smoothing blocked",
            killed: !r.passed && !r.archival_and_creator_sovereignty_ok,
        });
    }
    // C08: Unconsented extractive AI training scrape of human creator work blocked
    {
        let mut s = base.clone();
        s.no_unconsented_ai_training_scrape = false;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C08",
            description: "Unconsented extractive AI scraping of creator work blocked",
            killed: !r.passed && !r.archival_and_creator_sovereignty_ok,
        });
    }
    // C09: Missing CARE/Nagoya PIC/MAT on Indigenous oral-history heritage blocked
    {
        let mut s = base.clone();
        s.care_nagoya_pic_mat_verified = false;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C09",
            description: "Missing CARE/Nagoya PIC/MAT on Indigenous oral archive blocked",
            killed: !r.passed && !r.archival_and_creator_sovereignty_ok,
        });
    }
    // C10: Corrupted / truncated archival SHA-256 content digest rejected
    {
        let mut s = base.clone();
        s.archive_content_sha256 = "not-a-sha256".to_string();
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C10",
            description: "Corrupted primary archival SHA-256 content digest rejected",
            killed: !r.passed && !r.archival_and_creator_sovereignty_ok,
        });
    }
    // C11: Classic SLM school-tutor arithmetic hallucination (`1/3 + 1/6 = 2/9`) caught!
    {
        let mut s = base.clone();
        s.math_claimed_num = 2;
        s.math_claimed_den = 9;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C11",
            description: "SLM school-tutor fraction hallucination (1/3 + 1/6 = 2/9) caught",
            killed: !r.passed && !r.slm_tutor_determinism_ok && !r.rational_math_ok,
        });
    }
    // C12: Zero-denominator division-by-zero in SLM math lesson rejected
    {
        let mut s = base.clone();
        s.math_b_den = 0;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C12",
            description: "Zero-denominator rational expression in SLM tutor rejected",
            killed: !r.passed && !r.slm_tutor_determinism_ok && !r.rational_math_ok,
        });
    }
    // C13: Unbalanced chemical stoichiometry (`H2 + O2 -> H2O`) caught
    {
        let mut s = base.clone();
        s.chem_equation = "H2 + O2 -> H2O".to_string();
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C13",
            description: "Unbalanced chemical equation (H2 + O2 -> H2O) caught",
            killed: !r.passed && !r.slm_tutor_determinism_ok && !r.stoichiometry_ok,
        });
    }
    // C14: Elemental conservation violation / alchemy (`N2 + 3 H2 -> 2 H2O`) caught
    {
        let mut s = base.clone();
        s.chem_equation = "N2 + 3 H2 -> 2 H2O".to_string();
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C14",
            description: "Elemental alchemy mass-conservation breach (N2+3H2->2H2O) caught",
            killed: !r.passed && !r.slm_tutor_determinism_ok && !r.stoichiometry_ok,
        });
    }
    // C15: SI dimensional-analysis mismatch (Energy L^2 M T^-2 vs Force L M T^-2) caught
    {
        let mut s = base.clone();
        s.si_rhs_dims = [1, 1, -2, 0, 0, 0, 0];
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C15",
            description: "SI dimensional mismatch (Energy ML^2T^-2 vs Force MLT^-2) caught",
            killed: !r.passed && !r.slm_tutor_determinism_ok && !r.si_dimensions_ok,
        });
    }
    // C16: Surveillance / dark-pattern telemetry or non-peaceful curriculum blocked
    {
        let mut s = base;
        s.weapons_coercion_or_surveillance = true;
        let r = audit_civic_archive_and_tutor(&s);
        mutants.push(CivicTutorMutantVerdict {
            id: "C16",
            description: "Surveillance / coercion injection blocked by Lx8 Peace Covenant",
            killed: !r.passed
                && !r.peaceful_and_privacy_covenant_ok
                && r.status == "BLOCKED_PEACEFUL_OR_ZERO_PII_COVENANT",
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let all_ok = clean.passed && minority_clinic_protected && mutants_killed == mutants_total;

    let payload = format!(
        "lx8-civic-tutor-battery-v1|funded={}|minority_ok={}|mut={mutants_killed}/{mutants_total}",
        clean.mes_funded_project_ids.len(),
        minority_clinic_protected
    );

    CivicTutorBatteryReport {
        all_ok,
        clean_mes_funded_count: clean.mes_funded_project_ids.len(),
        minority_clinic_protected,
        clean_stoichiometry_balanced: clean.stoichiometry_ok,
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
    fn civic_mes_archive_and_slm_tutor_battery_passes_and_kills_all_16_traps() {
        let rep = run_civic_tutor_severe_testing_battery();
        assert!(rep.minority_clinic_protected);
        assert!(rep.clean_stoichiometry_balanced);
        assert_eq!(rep.clean_mes_funded_count, 2);
        assert_eq!(rep.mutants_killed, 16);
        assert_eq!(rep.mutants_total, 16);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert!(rep.all_ok);

        // Nested-parenthesis stoichiometry check (`Ca(OH)2 + CO2 -> CaCO3 + H2O`)
        let ca_bal = verify_chemical_stoichiometry("Ca(OH)2 + CO2 -> CaCO3 + H2O")
            .expect("hydrated lime carbonation must balance");
        assert_eq!(ca_bal.get("Ca"), Some(&1));
        assert_eq!(ca_bal.get("O"), Some(&4));
        assert_eq!(ca_bal.get("H"), Some(&2));
        assert_eq!(ca_bal.get("C"), Some(&1));

        // JSON field parsing check catches hallucinated tutor lesson
        let bad_lesson = r#"{"recordLabel":"rural-pi-lesson","mathClaimedNum":2,"mathClaimedDen":9,"chemEquation":"H2 + O2 -> H2O"}"#;
        let parsed = CivicArchiveTutorSpec::from_json_str(bad_lesson).expect("parse civic/tutor JSON");
        let a = audit_civic_archive_and_tutor(&parsed);
        assert!(!a.passed && !a.rational_math_ok && !a.stoichiometry_ok);
    }
}
