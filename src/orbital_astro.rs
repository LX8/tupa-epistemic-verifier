// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later
//!
//! # Engine #28 — Astrophysics, Orbital Mechanics, Planetary Radiative Balance & Peaceful Space Falsifier (`orbital_astro`)
//!
//! Pure-Rust (`0` external crates, `0` `unsafe`, `wasm32`-compatible) fail-closed
//! falsifier auditing **16 universal astrophysics & space-sustainability traps (`A01`–`A16`)**
//! grounded in primary physics laws and international orbital-debris standards:
//!
//! 1. **Kepler's Third Law (`T^2 * M_star == a^3` in Solar/AU/Year units) & Vis-Viva Escape Boundary:**
//!    Exact scaled-integer check of orbital period vs semi-major axis and host-star mass, plus
//!    vis-viva bound-orbit (`v^2 < 2*G*M/r`) vs escape-velocity (`v^2 >= 2*G*M/r`) demarcation.
//! 2. **Roche Tidal-Disruption Limit (`d > 2.44 * R_p * (rho_p / rho_s)^(1/3)`):**
//!    Exact cube-law check `d^3 * rho_s > (2.44)^3 * R_p^3 * rho_p` preventing unphysical fluid
//!    satellites claimed to orbit stably inside the tidal disruption limit.
//! 3. **Planetary Radiative Equilibrium & Habitable-Zone Insolation (Kopparapu et al. 2013):**
//!    Valid Bond albedo `A in [0, 1)`, Stefan-Boltzmann radiative equilibrium
//!    `T_eq = T_star * sqrt(R_star / (2*a)) * (1 - A)^(1/4)`, and conservative habitable-zone
//!    insolation bounds `[0.35, 1.11] S_earth` (between CO2 maximum greenhouse and runaway greenhouse).
//! 4. **Relativistic Black-Hole Boundaries (Schwarzschild ISCO `r >= 3*r_s`, Kerr `|a*| < 1`, Eddington):**
//!    Rejects claimed stable non-spinning circular orbits inside `r_ISCO = 3*r_s`, naked
//!    singularities (`|a*| >= 1`), and unflagged steady spherical super-Eddington luminosity (`L > L_Edd`).
//! 5. **Tsiolkovsky Rocket Conservation (`dv = v_e * ln(m0 / mf)`) & Kessler LEO Space Sustainability:**
//!    Rejects reactionless/propellantless thrust (`m0 <= mf` with `dv > 0`) or violated mass ratios,
//!    enforces FCC/ESA 5-year LEO post-mission de-orbit (`<= 5.0 yr`), conjunction avoidance
//!    (`miss_km >= 1.0` or active maneuver), and Outer Space Treaty (1967) peaceful civilian use.
//!
//! **Strict epistemic demarcation:** `software_certifies_safety = false`. Deterministic
//! physics consistency check — never flight-dynamics certification or launch authorization.

use crate::sha256_hex;

/// Exact integer Kepler's Third Law check in milli-units (`a_milli_au`, `t_milli_yr`, `m_milli_msun`).
///
/// Checks `|T^2 * M - a^3| <= 5% * a^3` using exact `i128` arithmetic (no floating-point loss).
/// Returns `1` if consistent, `0` if Kepler's Third Law is violated, `-1` if invalid (`<= 0`).
pub fn kepler_third_law_ok_i64(a_milli_au: i64, t_milli_yr: i64, m_milli_msun: i64) -> i32 {
    if a_milli_au <= 0
        || t_milli_yr <= 0
        || m_milli_msun <= 0
        || a_milli_au > 1_000_000
        || t_milli_yr > 1_000_000
        || m_milli_msun > 1_000_000
    {
        return -1;
    }
    let a = a_milli_au as i128;
    let t = t_milli_yr as i128;
    let m = m_milli_msun as i128;
    let lhs = t * t * m;
    let rhs = a * a * a;
    let diff = (lhs - rhs).abs();
    // 5% tolerance: 20 * |T^2*M - a^3| <= a^3
    if 20 * diff <= rhs {
        1
    } else {
        0
    }
}

/// Exact integer Fluid Roche Limit check: `d_km^3 * rho_sat >= 15 * r_planet_km^3 * rho_planet`
/// (since `2.44^3 = 14.526784 < 15`, integer factor `15` enforces a conservative fluid Roche margin).
///
/// Returns `1` if orbit is safely outside the fluid Roche limit, `0` if inside tidal disruption,
/// `-1` on invalid non-positive parameters.
pub fn roche_limit_safe_i64(
    d_km: i64,
    r_planet_km: i64,
    rho_planet_kg_m3: i64,
    rho_sat_kg_m3: i64,
) -> i32 {
    if d_km <= 0
        || r_planet_km <= 0
        || rho_planet_kg_m3 <= 0
        || rho_sat_kg_m3 <= 0
        || d_km > 10_000_000
        || r_planet_km > 1_000_000
    {
        return -1;
    }
    let d3 = (d_km as i128).pow(3);
    let r3 = (r_planet_km as i128).pow(3);
    let lhs = d3 * (rho_sat_kg_m3 as i128);
    let rhs = 15i128 * r3 * (rho_planet_kg_m3 as i128);
    if lhs >= rhs {
        1
    } else {
        0
    }
}

/// Exact Tsiolkovsky rocket equation delta-v `v_e * ln(m0 / mf)` in `m/s`, or `NaN` fail-closed.
pub fn tsiolkovsky_delta_v_m_s(ve_m_s: f64, m0_kg: f64, mf_kg: f64) -> f64 {
    if !ve_m_s.is_finite()
        || !m0_kg.is_finite()
        || !mf_kg.is_finite()
        || ve_m_s <= 0.0
        || mf_kg <= 0.0
        || m0_kg < mf_kg
    {
        return f64::NAN;
    }
    ve_m_s * (m0_kg / mf_kg).ln()
}

#[derive(Debug, Clone)]
pub struct OrbitalAstroInput {
    pub mission_id: String,
    // 1. Kepler Third Law & Vis-Viva escape
    pub a_milli_au: i64,
    pub t_milli_yr: i64,
    pub m_milli_msun: i64,
    pub v_orbit_m_s: f64,
    pub v_circ_m_s: f64,
    pub claimed_bound_orbit: bool,
    // 2. Fluid Roche tidal-disruption limit
    pub sat_orbit_km: i64,
    pub planet_radius_km: i64,
    pub planet_density_kg_m3: i64,
    pub sat_density_kg_m3: i64,
    // 3. Planetary equilibrium temperature & conservative habitable zone
    pub bond_albedo: f64,
    pub insolation_s_earth: f64,
    pub claimed_t_eq_k: f64,
    pub claimed_habitable_zone: bool,
    // 4. Relativistic BH ISCO, Kerr spin & Eddington ceiling
    pub orbit_r_over_rs: f64,
    pub claimed_stable_schwarzschild_orbit: bool,
    pub kerr_spin_a_star: f64,
    pub lum_over_l_edd: f64,
    pub claimed_steady_spherical_accretion: bool,
    // 5. Tsiolkovsky propulsion & Kessler LEO sustainability / OST 1967
    pub exhaust_ve_m_s: f64,
    pub m0_kg: f64,
    pub mf_kg: f64,
    pub claimed_delta_v_m_s: f64,
    pub leo_deorbit_years: f64,
    pub conjunction_miss_km: f64,
    pub avoidance_maneuver_planned: bool,
    pub peaceful_outer_space_treaty: bool,
    pub zero_asat_debris: bool,
    pub open_ephemeris_published: bool,
}

#[derive(Debug, Clone)]
pub struct OrbitalAstroAudit {
    pub mission_id: String,
    pub ok: bool,
    pub kepler_visviva_ok: bool,
    pub roche_ok: bool,
    pub radiative_hz_ok: bool,
    pub exact_t_eq_k: f64,
    pub relativistic_bh_ok: bool,
    pub rocket_kessler_ok: bool,
    pub exact_delta_v_m_s: f64,
    pub ost_peaceful_ok: bool,
    pub software_certifies_safety: bool,
    pub violations: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct OrbitalAstroTrapResult {
    pub trap_id: String,
    pub description: String,
    pub killed: bool,
    pub violation_count: usize,
}

#[derive(Debug, Clone)]
pub struct OrbitalAstroBatteryReport {
    pub engine_id: String,
    pub ok: bool,
    pub traps_killed: usize,
    pub traps_total: usize,
    pub mayo_severity: f64,
    pub clean_t_eq_k: f64,
    pub clean_delta_v_m_s: f64,
    pub positive_control: OrbitalAstroAudit,
    pub trap_results: Vec<OrbitalAstroTrapResult>,
    pub software_certifies_safety: bool,
    pub receipt_sha256: String,
}

pub fn canonical_clean_orbital_astro_input() -> OrbitalAstroInput {
    OrbitalAstroInput {
        mission_id: "open-exo-leo-2026-01".to_string(),
        // Earth around Sun: a = 1.000 AU, T = 1.000 yr, M = 1.000 M_sun
        a_milli_au: 1_000,
        t_milli_yr: 1_000,
        m_milli_msun: 1_000,
        v_orbit_m_s: 29_785.0,
        v_circ_m_s: 29_785.0,
        claimed_bound_orbit: true,
        // Moon-like orbit safely outside Earth's fluid Roche limit (~18,470 km)
        sat_orbit_km: 384_400,
        planet_radius_km: 6_371,
        planet_density_kg_m3: 5_514,
        sat_density_kg_m3: 3_344,
        // Earth radiative equilibrium: A = 0.30, S = 1.00 S_earth -> T_eq = 278.5 * (0.70)^0.25 = 254.7 K
        bond_albedo: 0.30,
        insolation_s_earth: 1.00,
        claimed_t_eq_k: 254.7,
        claimed_habitable_zone: true,
        // Safe Schwarzschild orbit (r = 6 r_s >= 3 r_s ISCO), Kerr a* = 0.70 < 1, L = 0.40 L_Edd
        orbit_r_over_rs: 6.0,
        claimed_stable_schwarzschild_orbit: true,
        kerr_spin_a_star: 0.70,
        lum_over_l_edd: 0.40,
        claimed_steady_spherical_accretion: true,
        // Methalox upper stage: v_e = 3500 m/s, m0 = 20000 kg, mf = 5000 kg -> dv = 3500*ln(4) = 4852.03 m/s
        exhaust_ve_m_s: 3_500.0,
        m0_kg: 20_000.0,
        mf_kg: 5_000.0,
        claimed_delta_v_m_s: 4_852.0,
        leo_deorbit_years: 3.5,
        conjunction_miss_km: 4.2,
        avoidance_maneuver_planned: false,
        peaceful_outer_space_treaty: true,
        zero_asat_debris: true,
        open_ephemeris_published: true,
    }
}

pub fn audit_orbital_astro(inp: &OrbitalAstroInput) -> OrbitalAstroAudit {
    let mut violations = Vec::new();

    // 1. Kepler's Third Law & Vis-Viva escape boundary
    let mut kepler_visviva_ok = true;
    let k_code = kepler_third_law_ok_i64(inp.a_milli_au, inp.t_milli_yr, inp.m_milli_msun);
    if k_code != 1 {
        kepler_visviva_ok = false;
        violations.push(crate::wasm_fmt!(
            "KEPLER_THIRD_LAW_BREACH: a={}mAU, T={}myr, M={}mMsun (code={})",
            inp.a_milli_au, inp.t_milli_yr, inp.m_milli_msun, k_code
        ));
    }
    if !inp.v_orbit_m_s.is_finite()
        || !inp.v_circ_m_s.is_finite()
        || inp.v_orbit_m_s <= 0.0
        || inp.v_circ_m_s <= 0.0
    {
        kepler_visviva_ok = false;
        violations.push("VISVIVA_INVALID_VELOCITY".to_string());
    } else {
        let v_esc_sq = 2.0 * inp.v_circ_m_s * inp.v_circ_m_s;
        let is_bound = inp.v_orbit_m_s * inp.v_orbit_m_s < v_esc_sq;
        if inp.claimed_bound_orbit && !is_bound {
            kepler_visviva_ok = false;
            violations.push(crate::wasm_fmt!(
                "VISVIVA_ESCAPE_UNBOUND: v={:.1} m/s >= v_esc={:.1} m/s cannot be a bound orbit",
                inp.v_orbit_m_s,
                v_esc_sq.sqrt()
            ));
        }
    }

    // 2. Fluid Roche tidal-disruption limit
    let roche_code = roche_limit_safe_i64(
        inp.sat_orbit_km,
        inp.planet_radius_km,
        inp.planet_density_kg_m3,
        inp.sat_density_kg_m3,
    );
    let roche_ok = roche_code == 1;
    if !roche_ok {
        violations.push(crate::wasm_fmt!(
            "ROCHE_TIDAL_DISRUPTION: sat_orbit={} km violates fluid Roche limit (code={})",
            inp.sat_orbit_km, roche_code
        ));
    }

    // 3. Planetary equilibrium temperature & conservative habitable zone
    let mut radiative_hz_ok = true;
    let exact_t_eq_k = if !inp.bond_albedo.is_finite()
        || !inp.insolation_s_earth.is_finite()
        || inp.bond_albedo < 0.0
        || inp.bond_albedo >= 1.0
        || inp.insolation_s_earth <= 0.0
    {
        radiative_hz_ok = false;
        violations.push(crate::wasm_fmt!(
            "RADIATIVE_INVALID_ALBEDO_OR_FLUX: A={:.3}, S={:.3}",
            inp.bond_albedo, inp.insolation_s_earth
        ));
        f64::NAN
    } else {
        // S_earth = 1361 W/m^2, sigma = 5.670374419e-8 -> (1361 / (4*sigma))^(1/4) = 278.54 K
        let t_eq = 278.54 * (inp.insolation_s_earth * (1.0 - inp.bond_albedo)).powf(0.25);
        if !inp.claimed_t_eq_k.is_finite() || (inp.claimed_t_eq_k - t_eq).abs() > 8.0 {
            radiative_hz_ok = false;
            violations.push(crate::wasm_fmt!(
                "RADIATIVE_TEQ_MISMATCH: claimed T_eq={:.1} K vs exact {:.1} K",
                inp.claimed_t_eq_k, t_eq
            ));
        }
        if inp.claimed_habitable_zone
            && !(0.35..=1.11).contains(&inp.insolation_s_earth)
        {
            radiative_hz_ok = false;
            violations.push(crate::wasm_fmt!(
                "HABITABLE_ZONE_OUT_OF_BOUNDS: S={:.2} S_earth outside conservative [0.35, 1.11]",
                inp.insolation_s_earth
            ));
        }
        t_eq
    };

    // 4. Relativistic BH ISCO (`r >= 3*r_s`), Kerr cosmic censorship (`|a*| < 1`), Eddington ceiling
    let mut relativistic_bh_ok = true;
    if !inp.orbit_r_over_rs.is_finite() || inp.orbit_r_over_rs <= 1.0 {
        relativistic_bh_ok = false;
        violations.push("BH_INSIDE_EVENT_HORIZON".to_string());
    } else if inp.claimed_stable_schwarzschild_orbit && inp.orbit_r_over_rs < 3.0 {
        relativistic_bh_ok = false;
        violations.push(crate::wasm_fmt!(
            "SCHWARZSCHILD_INSIDE_ISCO: r={:.2}*r_s < 3.0*r_s cannot host stable circular orbit",
            inp.orbit_r_over_rs
        ));
    }
    if !inp.kerr_spin_a_star.is_finite() || inp.kerr_spin_a_star.abs() >= 1.0 {
        relativistic_bh_ok = false;
        violations.push(crate::wasm_fmt!(
            "KERR_COSMIC_CENSORSHIP_BREACH: |a*|={:.3} >= 1.0 (naked singularity)",
            inp.kerr_spin_a_star.abs()
        ));
    }
    if !inp.lum_over_l_edd.is_finite()
        || inp.lum_over_l_edd <= 0.0
        || (inp.claimed_steady_spherical_accretion && inp.lum_over_l_edd > 1.0)
    {
        relativistic_bh_ok = false;
        violations.push(crate::wasm_fmt!(
            "EDDINGTON_CEILING_EXCEEDED: L/L_Edd={:.2} > 1.0 for steady spherical accretion",
            inp.lum_over_l_edd
        ));
    }

    // 5. Tsiolkovsky rocket conservation & Kessler LEO space sustainability
    let mut rocket_kessler_ok = true;
    let exact_delta_v_m_s = tsiolkovsky_delta_v_m_s(inp.exhaust_ve_m_s, inp.m0_kg, inp.mf_kg);
    if !exact_delta_v_m_s.is_finite()
        || !inp.claimed_delta_v_m_s.is_finite()
        || inp.claimed_delta_v_m_s < 0.0
    {
        rocket_kessler_ok = false;
        violations.push("TSIOLKOVSKY_INVALID_MASS_OR_VE".to_string());
    } else if inp.claimed_delta_v_m_s > exact_delta_v_m_s + 25.0 {
        rocket_kessler_ok = false;
        violations.push(crate::wasm_fmt!(
            "TSIOLKOVSKY_REACTIONLESS_OVERCLAIM: claimed dv={:.1} m/s > exact {:.1} m/s",
            inp.claimed_delta_v_m_s, exact_delta_v_m_s
        ));
    }
    if !inp.leo_deorbit_years.is_finite()
        || inp.leo_deorbit_years <= 0.0
        || inp.leo_deorbit_years > 5.0
    {
        rocket_kessler_ok = false;
        violations.push(crate::wasm_fmt!(
            "KESSLER_LEO_DEORBIT_EXCEEDS_5YR: {:.1} yr > 5.0 yr FCC/ESA disposal ceiling",
            inp.leo_deorbit_years
        ));
    }
    if !inp.conjunction_miss_km.is_finite()
        || inp.conjunction_miss_km < 0.0
        || (inp.conjunction_miss_km < 1.0 && !inp.avoidance_maneuver_planned)
    {
        rocket_kessler_ok = false;
        violations.push(crate::wasm_fmt!(
            "KESSLER_UNMITIGATED_CONJUNCTION: miss={:.2} km < 1.0 km without avoidance burn",
            inp.conjunction_miss_km
        ));
    }

    // 6. Outer Space Treaty (1967) Peaceful Civilian Space Covenant
    let ost_peaceful_ok = inp.peaceful_outer_space_treaty
        && inp.zero_asat_debris
        && inp.open_ephemeris_published;
    if !ost_peaceful_ok {
        violations.push("OST_1967_PEACEFUL_SPACE_OR_ASAT_COVENANT_BREACH".to_string());
    }

    OrbitalAstroAudit {
        mission_id: inp.mission_id.clone(),
        ok: violations.is_empty(),
        kepler_visviva_ok,
        roche_ok,
        radiative_hz_ok,
        exact_t_eq_k,
        relativistic_bh_ok,
        rocket_kessler_ok,
        exact_delta_v_m_s,
        ost_peaceful_ok,
        software_certifies_safety: false,
        violations,
    }
}

pub fn run_orbital_astro_severe_testing_battery() -> OrbitalAstroBatteryReport {
    let base = canonical_clean_orbital_astro_input();
    let positive_control = audit_orbital_astro(&base);

    type OrbitalAstroTrapSpec = (&'static str, &'static str, fn(&mut OrbitalAstroInput));
    let traps: Vec<OrbitalAstroTrapSpec> = vec![
        ("A01", "Kepler 3rd Law mismatch (T=2.0 yr claimed at a=1.0 AU, M=1 Msun)", |c| {
            c.t_milli_yr = 2_000;
        }),
        ("A02", "Invalid zero semi-major axis in Kepler check (a=0)", |c| {
            c.a_milli_au = 0;
        }),
        ("A03", "Hyperbolic escape velocity claimed as bound orbit (v > sqrt(2)*vc)", |c| {
            c.v_orbit_m_s = 43_000.0;
            c.claimed_bound_orbit = true;
        }),
        ("A04", "Fluid satellite claimed stably inside Roche limit (d=12000 km)", |c| {
            c.sat_orbit_km = 12_000;
        }),
        ("A05", "Unphysical Bond albedo >= 1.0 (A=1.05)", |c| {
            c.bond_albedo = 1.05;
        }),
        ("A06", "Radiative equilibrium T_eq overclaim (320 K claimed vs 254.7 K)", |c| {
            c.claimed_t_eq_k = 320.0;
        }),
        ("A07", "Runaway-greenhouse planet claimed in conservative HZ (S=2.1 S_e)", |c| {
            c.insolation_s_earth = 2.10;
            c.claimed_t_eq_k = 278.54 * (2.10 * 0.70_f64).powf(0.25);
            c.claimed_habitable_zone = true;
        }),
        ("A08", "Snowball outer planet claimed in conservative HZ (S=0.18 S_e)", |c| {
            c.insolation_s_earth = 0.18;
            c.claimed_t_eq_k = 278.54 * (0.18 * 0.70_f64).powf(0.25);
            c.claimed_habitable_zone = true;
        }),
        ("A09", "Stable circular Schwarzschild orbit claimed inside ISCO (r=2.1 rs)", |c| {
            c.orbit_r_over_rs = 2.1;
            c.claimed_stable_schwarzschild_orbit = true;
        }),
        ("A10", "Kerr naked singularity breaching cosmic censorship (a*=1.05)", |c| {
            c.kerr_spin_a_star = 1.05;
        }),
        ("A11", "Steady spherical accretion breaching Eddington limit (L=2.5 LEdd)", |c| {
            c.lum_over_l_edd = 2.5;
            c.claimed_steady_spherical_accretion = true;
        }),
        ("A12", "Reactionless/propellantless drive overclaim (m0=mf with dv=500 m/s)", |c| {
            c.m0_kg = 5_000.0;
            c.mf_kg = 5_000.0;
            c.claimed_delta_v_m_s = 500.0;
        }),
        ("A13", "Tsiolkovsky mass-ratio breach (6200 m/s claimed vs 4852 m/s exact)", |c| {
            c.claimed_delta_v_m_s = 6_200.0;
        }),
        ("A14", "LEO post-mission disposal exceeds 5-year FCC/ESA rule (22 yr)", |c| {
            c.leo_deorbit_years = 22.0;
        }),
        ("A15", "Unmitigated LEO close conjunction (<1.0 km, no avoidance burn)", |c| {
            c.conjunction_miss_km = 0.35;
            c.avoidance_maneuver_planned = false;
        }),
        ("A16", "Outer Space Treaty 1967 / anti-ASAT orbital debris covenant breach", |c| {
            c.zero_asat_debris = false;
            c.peaceful_outer_space_treaty = false;
        }),
    ];

    let mut trap_results = Vec::with_capacity(traps.len());
    let mut killed = 0usize;
    for (id, desc, mutate) in traps {
        let mut bad = base.clone();
        mutate(&mut bad);
        let res = audit_orbital_astro(&bad);
        let is_killed = !res.ok;
        if is_killed {
            killed += 1;
        }
        trap_results.push(OrbitalAstroTrapResult {
            trap_id: id.to_string(),
            description: desc.to_string(),
            killed: is_killed,
            violation_count: res.violations.len(),
        });
    }

    let total = trap_results.len();
    let ok = positive_control.ok && killed == total;
    let mayo_severity = if total > 0 { killed as f64 / total as f64 } else { 0.0 };
    let digest_payload = format!(
        "orbital_astro:ok={};killed={}/{};teq={:.2};dv={:.2}",
        ok, killed, total, positive_control.exact_t_eq_k, positive_control.exact_delta_v_m_s
    );
    let receipt_sha256 = sha256_hex(digest_payload.as_bytes());

    OrbitalAstroBatteryReport {
        engine_id: "orbital_astro_radiative_space_falsifier".to_string(),
        ok,
        traps_killed: killed,
        traps_total: total,
        mayo_severity,
        clean_t_eq_k: positive_control.exact_t_eq_k,
        clean_delta_v_m_s: positive_control.exact_delta_v_m_s,
        positive_control,
        trap_results,
        software_certifies_safety: false,
        receipt_sha256,
    }
}

pub fn orbital_astro_report_to_json(rep: &OrbitalAstroBatteryReport) -> String {
    let mut traps_json = String::from("[");
    for (i, t) in rep.trap_results.iter().enumerate() {
        if i > 0 {
            traps_json.push(',');
        }
        traps_json.push_str(&format!(
            "{{\"trapId\":\"{}\",\"killed\":{},\"violationCount\":{}}}",
            t.trap_id, t.killed, t.violation_count
        ));
    }
    traps_json.push(']');
    format!(
        "{{\n  \"schema\": \"TupaOrbitalAstroSpaceV1\",\n  \"engineId\": \"{}\",\n  \"ok\": {},\n  \"trapsKilled\": {},\n  \"trapsTotal\": {},\n  \"mayoSeverity\": {:.4},\n  \"cleanTEqK\": {:.2},\n  \"cleanDeltaVMS\": {:.2},\n  \"positiveControlOk\": {},\n  \"softwareCertifiesSafety\": {},\n  \"receiptSha256\": \"{}\",\n  \"traps\": {}\n}}",
        rep.engine_id,
        rep.ok,
        rep.traps_killed,
        rep.traps_total,
        rep.mayo_severity,
        rep.clean_t_eq_k,
        rep.clean_delta_v_m_s,
        rep.positive_control.ok,
        rep.software_certifies_safety,
        rep.receipt_sha256,
        traps_json
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbital_astro_kills_all_16_traps_and_verifies_exact_scalars() {
        let rep = run_orbital_astro_severe_testing_battery();
        assert!(rep.ok, "positive control violations: {:?}", rep.positive_control.violations);
        assert_eq!(rep.traps_killed, 16);
        assert_eq!(rep.traps_total, 16);
        assert!((rep.mayo_severity - 1.0).abs() < 1e-12);
        assert!(!rep.software_certifies_safety);
        assert!((rep.clean_t_eq_k - 254.7).abs() < 0.2);
        assert!((rep.clean_delta_v_m_s - 4852.03).abs() < 0.1);

        // Exact integer Kepler 3rd law checks
        assert_eq!(kepler_third_law_ok_i64(1_000, 1_000, 1_000), 1);
        assert_eq!(kepler_third_law_ok_i64(4_000, 8_000, 1_000), 1); // a=4 AU, T=8 yr
        assert_eq!(kepler_third_law_ok_i64(1_000, 2_000, 1_000), 0);
        assert_eq!(kepler_third_law_ok_i64(0, 1_000, 1_000), -1);

        // Exact integer Fluid Roche Limit checks
        assert_eq!(roche_limit_safe_i64(384_400, 6_371, 5_514, 3_344), 1);
        assert_eq!(roche_limit_safe_i64(12_000, 6_371, 5_514, 3_344), 0);
        assert_eq!(roche_limit_safe_i64(0, 6_371, 5_514, 3_344), -1);

        // Exact Tsiolkovsky checks
        assert!((tsiolkovsky_delta_v_m_s(3_500.0, 20_000.0, 5_000.0) - 4852.03).abs() < 0.1);
        assert!(tsiolkovsky_delta_v_m_s(3_500.0, 4_000.0, 5_000.0).is_nan());

        let js = orbital_astro_report_to_json(&rep);
        assert!(js.contains("\"trapsKilled\": 16"));
        assert!(js.contains("\"softwareCertifiesSafety\": false"));
    }
}
