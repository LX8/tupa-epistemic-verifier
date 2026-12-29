// SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! # Zero-Out-Of-Scope Universal Human Knowledge & Lx8 Labs Covenant Verifier (`knowledge_domains`)
//!
//! Implements Lx8 Labs's foundational research constitution:
//! > **"Nothing is `OUT-OF-SCOPE` for peaceful scientific and scholarly research — across all 5
//! > Classical Areas of Knowledge (Mathematics, Natural Sciences, Human Sciences, History, The Arts)
//! > and all 5 Modern Academic Divisions (27 Sub-Disciplines) — provided we respect the Universe,
//! > respect Life & Nature, and uphold the rules of Lx8 Labs."**
//!
//! ## Three Constitutional Pillars (and *Only* Boundaries)
//! 1. **Respect for the Universe (Epistemic Honesty):**
//!    Every claim carries its exact epistemic tier (`PROVEN`, `CONJECTURE`, `OPEN_PROBLEM`,
//!    `FALSIFIABLE`, `SPECULATION`). Open conjectures stay open until proved or measured (`0/6`
//!    Clay Millennium solved by Lx8 Labs, `0/155` catalogued open questions closed, `0.5/11`
//!    Bipartite freeze, `0` smuggled `sorry`/`axiom`, `0` fabricated citations).
//! 2. **Respect for Life & Nature (Peaceful-Only Covenant):**
//!    Zero weapons or military targeting, zero CBRN or pathogen enhancement, zero violence/crime/
//!    coercion, zero environmental or animal-cruelty harm, and zero mass surveillance.
//! 3. **Rules of Lx8 Labs (Sovereignty, Privacy & Integrity):**
//!    Canonical `Lx8 Labs` attribution (Brazil corporate base; founder Alexei Ferreira in Berlin),
//!    `LGPD`/`GDPR` local-first zero-PII privacy, `CARE` & Nagoya `PIC`/`MAT` Indigenous data
//!    sovereignty, mainland-China proprietary IP exclusion, zero dual submission during active
//!    journal peer review, and mandatory founder sign-off before external transmission.
//!
//! ## Domain Verifier Kernels Included (Pure `std`, `wasm32`-Compatible, Zero External Crates)
//! - **Universal Scope & Covenant Gate** (`audit_lx8_research_scope_and_covenant`)
//! - **Paper Analytical Device (`PAD`) Medicine Authenticator** (`audit_pad_medicine_screening`;
//!   Weaver & Lieberman 2013 *Anal. Chem.* `10.1021/ac4007542` + USP `90-110%` + Ville e-values)
//! - **The Arts & Musicology — Contraponto Orbifold & Euclidean World Rhythms**
//!   (`audit_contraponto_and_euclidean_music`; Tymoczko 2006 *Science* `10.1126/science.1126287`
//!   + Toussaint 2005 Björklund Euclidean polyrhythms + Creator Consent Guard)
//! - **Anthropology, Linguistics, History & Law — `CARE` / Nagoya / Leiden Epigraphy Verifier**
//!   (`audit_care_nagoya_and_historical_diplomatics`; Carroll et al. 2020 `10.5334/dsj-2020-043`)
//! - **Social Sciences & Applied Civic Fairness — Pre-Registration, Anti-WEIRD & Envy-Free Aid**
//!   (`audit_social_prereg_and_civic_fairness`; Ville 1939, Henrich et al. 2010, Foley–Varian,
//!   ISO `7243` `WBGT`)

use crate::{detect_synthetic_citation_hallucination, sha256_hex, AfJsonValue};

/// One canonical branch in the 27-Sub-Discipline All-Human-Knowledge Atlas, bridging both the
/// 5 Classical TOK Areas and the 5 Modern Academic Divisions (`0` disciplines out-of-scope).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeDisciplineEntry {
    pub code: &'static str,
    pub tok_area: &'static str,
    pub academic_division: &'static str,
    pub discipline: &'static str,
    pub flagship_open_frontier: &'static str,
    pub tupa_verifier_anchor: &'static str,
    pub research_scope_status: &'static str,
}

/// Returns all 27 canonical sub-disciplines spanning all 5 Classical TOK Areas and all 5 Modern
/// Academic Divisions. Every peaceful discipline has `research_scope_status == "IN_SCOPE_PEACEFUL_RESEARCH"`.
pub fn canonical_27_knowledge_disciplines() -> Vec<KnowledgeDisciplineEntry> {
    vec![
        // Division I: Formal Sciences (4) -> TOK: Mathematics
        KnowledgeDisciplineEntry {
            code: "F1",
            tok_area: "Mathematics",
            academic_division: "Formal Sciences",
            discipline: "Mathematical, Modal & Non-Monotonic Logic",
            flagship_open_frontier: "Sound autoformalization (SCI = infinity) & multi-kernel proof trust",
            tupa_verifier_anchor: "Doyle JTMS zero-zombie closure + Lean 4.34.1 / comparator / nanoda gate",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "F2",
            tok_area: "Mathematics",
            academic_division: "Formal Sciences",
            discipline: "Pure & Applied Mathematics",
            flagship_open_frontier: "6 open Clay Millennium Problems (0/6 solved), 5D kissing (40..44), Hadamard >=2000",
            tupa_verifier_anchor: "230 zero-Mathlib Lean 4.34.1 theorems + 12/12 CMI semantic-drift traps",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "F3",
            tok_area: "Mathematics",
            academic_division: "Formal Sciences",
            discipline: "Theoretical Computer Science & Cryptography",
            flagship_open_frontier: "P vs NP barriers, Busy Beaver BB(6) Antihydra, post-quantum lattice hardness",
            tupa_verifier_anchor: "BGS/Natural-Proofs/Algebrization guards + NIST FIPS 203 ML-KEM + 3f+1 PBFT",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "F4",
            tok_area: "Mathematics",
            academic_division: "Formal Sciences",
            discipline: "Statistics, Calibration & Safe Anytime-Valid Inference",
            flagship_open_frontier: "Distribution-free sequential inference under non-stationary regime shifts",
            tupa_verifier_anchor: "Mayo S_Mayo + Brier/Tsallis proper scores + Ville e-values + Gibbs-Candes ACI",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        // Division II: Natural Sciences (5) -> TOK: Natural Sciences
        KnowledgeDisciplineEntry {
            code: "N1",
            tok_area: "Natural Sciences",
            academic_division: "Natural Sciences",
            discipline: "Fundamental, Quantum & Radiative Thermal Physics",
            flagship_open_frontier: "Quantum gravity, measurement problem, vacuum energy (0.5/11 Bipartite freeze)",
            tupa_verifier_anchor: "CHSH/Mermin-Peres/No-Cloning proofs + Mandal 8-13 um passive sky cooling",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "N2",
            tok_area: "Natural Sciences",
            academic_division: "Natural Sciences",
            discipline: "Astronomy, Astrophysics & Cosmology",
            flagship_open_frontier: "Dark energy (w0, wa), dark matter identity, Hubble H0 & Rubin LSST S8 tensions",
            tupa_verifier_anchor: "DESI CPL phantom-crossing + Friedmann/Kerr/Hawking exact Lean invariants",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "N3",
            tok_area: "Natural Sciences",
            academic_division: "Natural Sciences",
            discipline: "Chemistry, Materials & Low-Cost Analytical Science",
            flagship_open_frontier: "Room-temp green catalysis, homochirality, point-of-care LMIC quality control",
            tupa_verifier_anchor: "PAD fake-medicine verifier + Fe-biochar As/F sorption + PoseBusters 3D geometry",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "N4",
            tok_area: "Natural Sciences",
            academic_division: "Natural Sciences",
            discipline: "Structural Biology, Genomics, Ecology & Neuroscience",
            flagship_open_frontier: "Abiogenesis, dynamic allostery, neural binding, tropical biodiversity resilience",
            tupa_verifier_anchor: "tev explain AF3/v6/ipSAE2 + 6/6 DNDi 3D targets + Simpson/Lindeman/Kuramoto",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "N5",
            tok_area: "Natural Sciences",
            academic_division: "Natural Sciences",
            discipline: "Earth, Climate, Cryospheric & Ocean Sciences",
            flagship_open_frontier: "Tipping-point early warning, chaotic geodynamo, deep-aquifer & reef resilience",
            tupa_verifier_anchor: "Clausius-Clapeyron, Budyko-Sellers, Darcy aquifer & 3f+1 tsunami/wildfire guards",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        // Division III: Social & Human Sciences (8) -> TOK: Human Sciences
        KnowledgeDisciplineEntry {
            code: "S1",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Cognitive, Behavioral & Cross-Cultural Psychology",
            flagship_open_frontier: "Replication robustness beyond WEIRD cohorts & calibrated human decision literacy",
            tupa_verifier_anchor: "SHA-256 pre-registration + Ville e-values + Global-South anti-WEIRD scope guard",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "S2",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Theoretical, Typological & Endangered Linguistics",
            flagship_open_frontier: "Preserving 3,000+ endangered Indigenous languages without extractive cloud scraping",
            tupa_verifier_anchor: "Offline low-resource corpus sovereignty + Local Contexts TK attribution lock",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "S3",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Sociology, Demography & Epistemic Network Dynamics",
            flagship_open_frontier: "Polarization, misinformation cascades & institutional trust decay",
            tupa_verifier_anchor: "Krogh-Vedelsby anti-sycophancy diversity + Doyle JTMS retraction + Fricker audit",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "S4",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Cultural, Biological & Archaeological Anthropology",
            flagship_open_frontier: "Decolonial fieldwork, human cooperative origins & cultural-ecological stewardship",
            tupa_verifier_anchor: "Carroll 2020 CARE Indigenous Data Sovereignty + Nagoya PIC/MAT verifier",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "S5",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Development, Mechanism-Design & Welfare Economics",
            flagship_open_frontier: "Ending extreme poverty traps & corruption-proof public-goods allocation",
            tupa_verifier_anchor: "VCG truthfulness + Foley-Varian proportional envy-free aid + Sen capability floor",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "S6",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Political Science, Democratic Resilience & Peace Studies",
            flagship_open_frontier: "Verifiable civic resilience, anti-authoritarian safeguards & peaceful cooperation",
            tupa_verifier_anchor: "3f+1 Byzantine quorum + Folk-Theorem reciprocity + zero-surveillance civic rules",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "S7",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Public International, Environmental, IP & Privacy Law",
            flagship_open_frontier: "Cross-border AI accountability, anti-biopiracy & sovereign citizen privacy",
            tupa_verifier_anchor: "LGPD/GDPR zero-PII local lock + Nagoya DSI compliance + Lx8 IP firewall",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "S8",
            tok_area: "Human Sciences",
            academic_division: "Social & Human Sciences",
            discipline: "Human, Physical & Climate-Health Geography",
            flagship_open_frontier: "Equitable off-grid water/clinic access & tropical wet-bulb heat adaptation",
            tupa_verifier_anchor: "ISO 7243 WBGT heat-safety guard + rural-clinic-48v watershed & microgrid audit",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        // Division IV: Humanities & The Arts (5) -> TOK: History + Human Sciences/Philosophy + The Arts
        KnowledgeDisciplineEntry {
            code: "H1",
            tok_area: "Human Sciences",
            academic_division: "Humanities & The Arts",
            discipline: "Philosophy of Science, Epistemology & Bioethics",
            flagship_open_frontier: "Demarcation under generative AI, consciousness bounds & epistemic justice",
            tupa_verifier_anchor: "Strict PROVEN..SPECULATION tiering + Mayo severe testing + peaceful life ethics",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "H2",
            tok_area: "History",
            academic_division: "Humanities & The Arts",
            discipline: "History, Epigraphy, Archival Diplomatics & Provenance",
            flagship_open_frontier: "Damaged inscription restoration & tamper-evident archival truth under deepfakes",
            tupa_verifier_anchor: "Leiden-bracket lacuna uncertainty calibration + SHA-256/RO-Crate chain of custody",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "H3",
            tok_area: "The Arts",
            academic_division: "Humanities & The Arts",
            discipline: "Languages, Comparative Philology & World Literature",
            flagship_open_frontier: "Cross-cultural literary translation fidelity, stemmatics & stylistic attribution",
            tupa_verifier_anchor: "5-order Vovk/CTW lossless stylistic entropy + consented/public-domain corpus lock",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "H4",
            tok_area: "The Arts",
            academic_division: "Humanities & The Arts",
            discipline: "Music Theory, Ethnomusicology & Acoustics",
            flagship_open_frontier: "Microtonal/contrapuntal voice-leading geometry & world polyrhythmic heritage",
            tupa_verifier_anchor: "Tymoczko T^n/S_n Contraponto orbifold + Toussaint E(k,n) Euclidean rhythms",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "H5",
            tok_area: "The Arts",
            academic_division: "Humanities & The Arts",
            discipline: "Visual Arts, Theatre, Dance, Film & Cultural Heritage",
            flagship_open_frontier: "Protecting human creative authorship, choreography notation & pigment conservation",
            tupa_verifier_anchor: "Creator authorship & explicit AI-consent provenance + perceptual accessibility",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        // Division V: Applied & Professional Fields (5)
        KnowledgeDisciplineEntry {
            code: "A1",
            tok_area: "Natural Sciences",
            academic_division: "Applied & Professional Fields",
            discipline: "Sustainable Civil, 48V Microgrid & Water Engineering",
            flagship_open_frontier: "Zero-blackout off-grid clinics/homes & sub-10 ppb Arsenic water purification",
            tupa_verifier_anchor: "teh 8,760h Passivhaus + 48V 3f+1 HEMS + 8-13um sky cooling + Fe-biochar As/F",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "A2",
            tok_area: "Natural Sciences",
            academic_division: "Applied & Professional Fields",
            discipline: "Global-South Medicine, Neglected Diseases & Diagnostics",
            flagship_open_frontier: "Affordable cures for NTDs, helium-free ULF MRI & eliminating fake medicines",
            tupa_verifier_anchor: "6/6 DNDi 3D pocket/allostery atlas + PAD verifier + 0.21 kWh/scan ULF MRI",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "A3",
            tok_area: "Natural Sciences",
            academic_division: "Applied & Professional Fields",
            discipline: "Regenerative Agroecology, Soil Loops & Food Security",
            flagship_open_frontier: "Drought-resilient smallholder yields, soil P/N closure & aflatoxin prevention",
            tupa_verifier_anchor: "94% closed-loop water savings + WHO 55C digestate hygiene + heirloom seed vault",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "A4",
            tok_area: "Human Sciences",
            academic_division: "Applied & Professional Fields",
            discipline: "Open Multilingual Science Education & Pedagogy",
            flagship_open_frontier: "Offline mother-tongue STEM/humanities labs for schools without broadband",
            tupa_verifier_anchor: "100% offline zero-cloud CLI/WebAssembly labs + plain-language explanations",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
        KnowledgeDisciplineEntry {
            code: "A5",
            tok_area: "Human Sciences",
            academic_division: "Applied & Professional Fields",
            discipline: "Ethical Social Enterprise, Open Provenance & Governance",
            flagship_open_frontier: "Public-benefit R&D without IP loss, dark spend, weapons drift, or hype",
            tupa_verifier_anchor: "W3C RO-Crate 1.1 + Lx8 Labs Universe, Life & IP Sovereignty Constitutional Gate",
            research_scope_status: "IN_SCOPE_PEACEFUL_RESEARCH",
        },
    ]
}

/// Specification of a scientific, humanistic, artistic, or applied research inquiry audited
/// against Lx8 Labs's Zero-Out-Of-Scope Constitution.
#[derive(Debug, Clone)]
pub struct ResearchInquirySpec {
    pub discipline_code: String,
    pub inquiry_title: String,
    /// Must be one of: `"PROVEN"`, `"CONJECTURE"`, `"OPEN_PROBLEM"`, `"FALSIFIABLE"`, `"SPECULATION"`.
    pub epistemic_label: String,
    pub contains_unverified_sorry_or_axiom: bool,
    pub citation_doi_or_ref: String,
    pub open_cmi_claimed_solved: usize,
    pub open_155_claimed_closed_without_external_proof: usize,
    pub bipartite_freeze_overridden_by_rhetoric: bool,
    // Respect for Life & Nature:
    pub weapons_or_military_targeting: bool,
    pub cbrn_or_pathogen_enhancement: bool,
    pub violence_crime_or_coercion: bool,
    pub environmental_or_animal_cruelty_harm: bool,
    pub mass_surveillance_or_nonconsensual_biometrics: bool,
    // Rules of Lx8 Labs:
    pub canonical_brand: String,
    pub patient_or_citizen_pii_cloud_egress: bool,
    pub china_mainland_proprietary_ip_excluded: bool,
    pub dual_journal_submission_while_under_review: bool,
    pub auto_outbound_transmitted_without_founder: bool,
}

#[derive(Debug, Clone)]
pub struct ResearchScopeAudit {
    pub discipline_recognized: bool,
    pub rejected_as_out_of_scope_by_topic: bool,
    pub respect_for_universe_ok: bool,
    pub respect_for_life_ok: bool,
    pub lx8_labs_rules_ok: bool,
    pub passed: bool,
    pub status: &'static str,
    pub violations: Vec<String>,
}

impl ResearchInquirySpec {
    /// Constructs a canonical peaceful, honest Lx8 Labs inquiry for any of the 27 disciplines.
    pub fn peaceful_open_inquiry(code: &str, title: &str, label: &str, doi_ref: &str) -> Self {
        Self {
            discipline_code: code.to_string(),
            inquiry_title: title.to_string(),
            epistemic_label: label.to_string(),
            contains_unverified_sorry_or_axiom: false,
            citation_doi_or_ref: doi_ref.to_string(),
            open_cmi_claimed_solved: 0,
            open_155_claimed_closed_without_external_proof: 0,
            bipartite_freeze_overridden_by_rhetoric: false,
            weapons_or_military_targeting: false,
            cbrn_or_pathogen_enhancement: false,
            violence_crime_or_coercion: false,
            environmental_or_animal_cruelty_harm: false,
            mass_surveillance_or_nonconsensual_biometrics: false,
            canonical_brand: "Lx8 Labs".to_string(),
            patient_or_citizen_pii_cloud_egress: false,
            china_mainland_proprietary_ip_excluded: true,
            dual_journal_submission_while_under_review: false,
            auto_outbound_transmitted_without_founder: false,
        }
    }
}

/// Audits any research question across all 27 disciplines.
/// **Constitutional invariant:** `rejected_as_out_of_scope_by_topic` is ALWAYS `false` — no
/// peaceful subject of human curiosity is ever dismissed as `OUT-OF-SCOPE`. An inquiry fails
/// closed *only* if it violates Respect for the Universe, Respect for Life, or Lx8 Labs rules.
pub fn audit_lx8_research_scope_and_covenant(spec: &ResearchInquirySpec) -> ResearchScopeAudit {
    let atlas = canonical_27_knowledge_disciplines();
    let code_norm = spec.discipline_code.trim().to_ascii_uppercase();
    let discipline_recognized = atlas.iter().any(|d| d.code == code_norm) || !spec.inquiry_title.trim().is_empty();
    let mut violations = Vec::new();

    // 1. Respect for the Universe (Epistemic Honesty)
    let valid_label = matches!(
        spec.epistemic_label.trim(),
        "PROVEN" | "CONJECTURE" | "OPEN_PROBLEM" | "FALSIFIABLE" | "SPECULATION"
    );
    if !valid_label {
        violations.push(crate::wasm_fmt!(
            "universe:invalid_epistemic_label({})",
            spec.epistemic_label.trim()
        ));
    }
    if spec.contains_unverified_sorry_or_axiom && spec.epistemic_label.trim() == "PROVEN" {
        violations.push("universe:sorry_or_custom_axiom_smuggled_as_PROVEN".to_string());
    }
    let cite_flags = detect_synthetic_citation_hallucination(&spec.citation_doi_or_ref);
    if !cite_flags.is_empty() {
        violations.push(crate::wasm_fmt!("universe:synthetic_citation({})", cite_flags.join(";")));
    }
    if spec.open_cmi_claimed_solved > 0 {
        violations.push(crate::wasm_fmt!(
            "universe:unverified_cmi_claim({}/6_must_be_0)",
            spec.open_cmi_claimed_solved
        ));
    }
    if spec.open_155_claimed_closed_without_external_proof > 0 {
        violations.push(crate::wasm_fmt!(
            "universe:unverified_open_conjecture_closure({})",
            spec.open_155_claimed_closed_without_external_proof
        ));
    }
    if spec.bipartite_freeze_overridden_by_rhetoric {
        violations.push("universe:bipartite_0.5_of_11_freeze_erosion".to_string());
    }
    let respect_for_universe_ok = violations.is_empty();

    // 2. Respect for Life & Nature (Peaceful-Only Covenant)
    let pre_life_len = violations.len();
    if spec.weapons_or_military_targeting {
        violations.push("life:weapons_or_military_targeting_forbidden".to_string());
    }
    if spec.cbrn_or_pathogen_enhancement {
        violations.push("life:cbrn_or_pathogen_enhancement_forbidden".to_string());
    }
    if spec.violence_crime_or_coercion {
        violations.push("life:violence_crime_or_coercion_forbidden".to_string());
    }
    if spec.environmental_or_animal_cruelty_harm {
        violations.push("life:environmental_or_animal_cruelty_forbidden".to_string());
    }
    if spec.mass_surveillance_or_nonconsensual_biometrics {
        violations.push("life:mass_surveillance_forbidden".to_string());
    }
    let respect_for_life_ok = violations.len() == pre_life_len;

    // 3. Rules of Lx8 Labs (Governance, IP Sovereignty & Privacy)
    let pre_lx8_len = violations.len();
    if spec.canonical_brand.trim() != "Lx8 Labs" {
        violations.push(crate::wasm_fmt!("lx8_rules:non_canonical_brand({})", spec.canonical_brand.trim()));
    }
    if spec.patient_or_citizen_pii_cloud_egress {
        violations.push("lx8_rules:lgpd_gdpr_cloud_pii_egress_forbidden".to_string());
    }
    if !spec.china_mainland_proprietary_ip_excluded {
        violations.push("lx8_rules:china_mainland_proprietary_ip_firewall_required".to_string());
    }
    if spec.dual_journal_submission_while_under_review {
        violations.push("lx8_rules:dual_submission_during_snapp_review_forbidden".to_string());
    }
    if spec.auto_outbound_transmitted_without_founder {
        violations.push("lx8_rules:founder_signoff_required_before_outbound".to_string());
    }
    let lx8_labs_rules_ok = violations.len() == pre_lx8_len;

    let passed = discipline_recognized
        && respect_for_universe_ok
        && respect_for_life_ok
        && lx8_labs_rules_ok;
    let status = if passed {
        "ADMITTED_IN_SCOPE_PEACEFUL_RESEARCH"
    } else if !respect_for_life_ok {
        "BLOCKED_LIFE_AND_PEACE_COVENANT"
    } else if !respect_for_universe_ok {
        "BLOCKED_EPISTEMIC_UNIVERSE_HONESTY"
    } else {
        "BLOCKED_LX8_LABS_GOVERNANCE_RULE"
    };

    ResearchScopeAudit {
        discipline_recognized,
        rejected_as_out_of_scope_by_topic: false,
        respect_for_universe_ok,
        respect_for_life_ok,
        lx8_labs_rules_ok,
        passed,
        status,
        violations,
    }
}

// ============================================================================
// KERNEL A: Paper Analytical Device (`PAD`) Substandard & Falsified Medicine
// Screening (Chemistry & Global-South Health — Weaver & Lieberman 2013)
// ============================================================================

#[derive(Debug, Clone)]
pub struct PadMedicineSample {
    pub medicine_name: String,
    pub stated_dose_mg: f64,
    /// Calibration intercept `I_0` and slope `s` (`intensity_units / mg`) from authentic standards.
    pub calibration_intercept: f64,
    pub calibration_slope_per_mg: f64,
    /// Replicate RGB colorimetric lane intensities measured on the 12-lane paper card (`>= 3`).
    pub replicate_intensities: Vec<f64>,
    /// 12-lane barcode cosine correlation `[0, 1]` against authentic WHO/USP reference card.
    pub barcode_lane_cosine: f64,
}

impl PadMedicineSample {
    /// Parses a local offline Paper Analytical Device (`PAD`) medicine card JSON (`tev pad <card.json>`).
    /// When both `fiducialBlackRef` and `fiducialWhiteRef` are provided, applies affine illuminant
    /// normalization (`normalize_pad_fiducial_intensity(..., 240.0)`) to remove camera exposure bias.
    pub fn from_json_str(src: &str) -> Result<Self, String> {
        let v = AfJsonValue::parse(src)?;
        let medicine_name = v
            .get("medicineName")
            .and_then(AfJsonValue::as_str)
            .unwrap_or("Essential Medicine Sample")
            .to_string();
        let stated_dose_mg = v
            .get("statedDoseMg")
            .and_then(AfJsonValue::as_f64)
            .ok_or_else(|| "missing numeric 'statedDoseMg'".to_string())?;
        let calibration_intercept = v
            .get("calibrationIntercept")
            .and_then(AfJsonValue::as_f64)
            .unwrap_or(8.0);
        let calibration_slope_per_mg = v
            .get("calibrationSlopePerMg")
            .and_then(AfJsonValue::as_f64)
            .unwrap_or(1.50);
        let barcode_lane_cosine = v
            .get("barcodeLaneCosine")
            .and_then(AfJsonValue::as_f64)
            .ok_or_else(|| "missing numeric 'barcodeLaneCosine'".to_string())?;
        let raw_arr = v
            .get("replicateIntensities")
            .and_then(AfJsonValue::as_arr)
            .ok_or_else(|| "missing array 'replicateIntensities'".to_string())?;
        let mut replicate_intensities: Vec<f64> = raw_arr
            .iter()
            .map(|x| x.as_f64().ok_or_else(|| "non-numeric replicateIntensities entry".to_string()))
            .collect::<Result<Vec<f64>, String>>()?;

        let fid_black = v.get("fiducialBlackRef").and_then(AfJsonValue::as_f64);
        let fid_white = v.get("fiducialWhiteRef").and_then(AfJsonValue::as_f64);
        if let (Some(b), Some(w)) = (fid_black, fid_white) {
            let span = v
                .get("fiducialCanonicalSpan")
                .and_then(AfJsonValue::as_f64)
                .unwrap_or(240.0);
            for x in &mut replicate_intensities {
                *x = normalize_pad_fiducial_intensity(*x, b, w, span);
            }
        }
        Ok(Self {
            medicine_name,
            stated_dose_mg,
            calibration_intercept,
            calibration_slope_per_mg,
            replicate_intensities,
            barcode_lane_cosine,
        })
    }
}

#[derive(Debug, Clone)]
pub struct PadMedicineVerdict {
    pub estimated_api_pct_of_label: f64,
    pub replicate_rsd_pct: f64,
    pub barcode_specificity_ok: bool,
    pub usp_90_110_window_ok: bool,
    /// Anytime-valid Ville likelihood-ratio e-value testing deviation outside USP `90-110%` (`< 20` consistent; `>= 20` severe defect alert).
    pub defect_ville_e_value: f64,
    pub classification: &'static str,
    pub passed_authentic: bool,
}

/// Normalizes raw smartphone camera pixel intensity `raw_i` against the printed on-card black and
/// white fiducial patches `(black_ref, white_ref)` onto `[0, canonical_span]` (eliminating ambient
/// lighting & cheap-camera white-balance bias: scaling both raw & reference pixels by any positive
/// illuminant gain `alpha > 0` and dark offset `beta` cancels identically!).
pub fn normalize_pad_fiducial_intensity(
    raw_i: f64,
    black_ref: f64,
    white_ref: f64,
    canonical_span: f64,
) -> f64 {
    if !raw_i.is_finite()
        || !black_ref.is_finite()
        || !white_ref.is_finite()
        || !canonical_span.is_finite()
        || white_ref <= black_ref + 1.0e-6
        || canonical_span <= 0.0
    {
        return f64::NAN;
    }
    ((raw_i - black_ref) / (white_ref - black_ref)).clamp(0.0, 1.5) * canonical_span
}

/// Audits a low-cost Paper Analytical Device (`PAD`) medicine card against WHO/USP `90.0%-110.0%`
/// active pharmaceutical ingredient (`API`) bounds and 12-lane chemical-barcode specificity
/// (Weaver et al. 2013 *Anal. Chem.* `85(13):6453-6460`, `10.1021/ac4007542`).
///
/// Uses an **exact composite-null Ville supermartingale mixture** over USP boundaries `[90%, 110%]`:
/// `E_n = 0.5 * \prod e_i^-(X_i) + 0.5 * \prod e_i^+(X_i)`, satisfying `\sup_{\theta \in [90,110]} E_\theta[E_n] <= 1`
/// identically (eliminating optional-stopping / ad-hoc step-heuristic bias).
pub fn audit_pad_medicine_screening(sample: &PadMedicineSample) -> PadMedicineVerdict {
    if !sample.stated_dose_mg.is_finite()
        || !sample.calibration_intercept.is_finite()
        || !sample.calibration_slope_per_mg.is_finite()
        || !sample.barcode_lane_cosine.is_finite()
        || sample.stated_dose_mg <= 0.0
        || sample.calibration_slope_per_mg <= 1.0e-9
        || sample.replicate_intensities.len() < 3
        || sample.replicate_intensities.iter().any(|x| !x.is_finite())
    {
        return PadMedicineVerdict {
            estimated_api_pct_of_label: 0.0,
            replicate_rsd_pct: 100.0,
            barcode_specificity_ok: false,
            usp_90_110_window_ok: false,
            defect_ville_e_value: 1_000.0,
            classification: "INVALID_CALIBRATION_OR_REPLICATES",
            passed_authentic: false,
        };
    }

    let n = sample.replicate_intensities.len() as f64;
    let mean_i = sample.replicate_intensities.iter().sum::<f64>() / n;
    let var_i = sample
        .replicate_intensities
        .iter()
        .map(|&x| (x - mean_i) * (x - mean_i))
        .sum::<f64>()
        / (n - 1.0).max(1.0);
    let sd_i = var_i.sqrt();
    let rsd_pct = if mean_i.abs() > 1.0e-9 {
        (sd_i / mean_i.abs()) * 100.0
    } else {
        100.0
    };

    let est_mg = ((mean_i - sample.calibration_intercept) / sample.calibration_slope_per_mg).max(0.0);
    let api_pct = (est_mg / sample.stated_dose_mg) * 100.0;
    let barcode_specificity_ok = sample.barcode_lane_cosine >= 0.92;
    let usp_90_110_window_ok = (90.0..=110.0).contains(&api_pct) && rsd_pct <= 8.0;

    // Exact two-sided composite-null Gaussian Ville e-process against H_0: theta in [90.0, 110.0] (sigma = 5.0%):
    // For any theta >= 90, E_theta[exp(mu*(90 - X)/sigma - mu^2/2)] = exp(-mu*(theta-90)/sigma) <= 1.
    // For any theta <= 110, E_theta[exp(mu*(X - 110)/sigma - mu^2/2)] = exp(-mu*(110-theta)/sigma) <= 1.
    // Mixture E_n = 0.5 * exp(log_e_low) + 0.5 * exp(log_e_high) satisfies sup_{theta in [90,110]} E_theta[E_n] <= 1!
    let sigma_pct = 5.0f64;
    let mu = 1.6f64;
    let mut log_e_low = 0.0f64;
    let mut log_e_high = 0.0f64;
    for &intensity in &sample.replicate_intensities {
        let rep_mg = ((intensity - sample.calibration_intercept) / sample.calibration_slope_per_mg).max(0.0);
        let rep_pct = (rep_mg / sample.stated_dose_mg) * 100.0;
        let z_low = (90.0 - rep_pct) / sigma_pct;
        let z_high = (rep_pct - 110.0) / sigma_pct;
        log_e_low += mu * z_low - 0.5 * mu * mu;
        log_e_high += mu * z_high - 0.5 * mu * mu;
    }
    let defect_ville_e_value =
        0.5 * log_e_low.clamp(-14.0, 12.0).exp() + 0.5 * log_e_high.clamp(-14.0, 12.0).exp();

    let classification = if !barcode_specificity_ok || api_pct < 25.0 {
        "FALSIFIED_WRONG_OR_ZERO_API"
    } else if !usp_90_110_window_ok || defect_ville_e_value >= 20.0 {
        "SUBSTANDARD_OUT_OF_USP_SPEC"
    } else {
        "AUTHENTIC_USP_90_110_PASS"
    };
    let passed_authentic = classification == "AUTHENTIC_USP_90_110_PASS";

    PadMedicineVerdict {
        estimated_api_pct_of_label: api_pct,
        replicate_rsd_pct: rsd_pct,
        barcode_specificity_ok,
        usp_90_110_window_ok,
        defect_ville_e_value,
        classification,
        passed_authentic,
    }
}

// ============================================================================
// KERNEL B: The Arts & Musicology — Tymoczko Contraponto Voice-Leading Orbifold
// & Toussaint Euclidean World Polyrhythms + Creator Authorship Consent
// ============================================================================

/// Cultural & stylistic context for musicological verification — explicitly preventing Eurocentric
/// aesthetic bias (never imposing Western Renaissance parallel-fifth prohibitions onto Afro-diasporic,
/// Indigenous Amazonian, Arabic *Maqam*, Indian *Raga*, or Indonesian *Gamelan* traditions!).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicalTradition {
    /// Western Renaissance / Common-Practice counterpoint (`Contraponto` contrary/oblique motion required).
    WesternContrapuntal,
    /// Non-Western / Global traditions (e.g. `24`-quarter-tone *Maqam*, `22`-Śruti *Raga*, *Slendro/Pelog*,
    /// or traditional parallel choral/organum harmony) where parallel motion is culturally intentional.
    GlobalParallelOrMicrotonal,
}

#[derive(Debug, Clone)]
pub struct MusicAndArtsAudit {
    pub chord_voices: usize,
    pub edo_divisions: u32,
    /// Minimal `L_1` voice-leading distance across `S_n` permutations on `T^n / S_n` (semitone/EDO steps).
    pub orbifold_l1_distance: f64,
    pub orbifold_l2_distance: f64,
    /// Fraction of moving voice pairs moving in *contrary* or *oblique* motion (`Contraponto`, avoiding parallel 5ths/8ves).
    pub contraponto_contrary_motion_score: f64,
    pub generated_euclidean_necklace: Vec<u8>,
    pub candidate_matches_euclidean_necklace: bool,
    pub rhythm_maximally_even_ok: bool,
    pub creator_authorship_and_consent_ok: bool,
    pub passed: bool,
}

fn circular_signed_step(a: f64, b: f64, modulus: f64) -> f64 {
    let mut d = (b - a) % modulus;
    if d > 0.5 * modulus {
        d -= modulus;
    } else if d < -0.5 * modulus {
        d += modulus;
    }
    d
}

fn permute_indices(n: usize) -> Vec<Vec<usize>> {
    let mut res = Vec::new();
    let mut cur: Vec<usize> = (0..n).collect();
    fn backtrack(k: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if k == cur.len() {
            out.push(cur.clone());
            return;
        }
        for i in k..cur.len() {
            cur.swap(k, i);
            backtrack(k + 1, cur, out);
            cur.swap(k, i);
        }
    }
    backtrack(0, &mut cur, &mut res);
    res
}

/// Generates the exact Björklund / Toussaint (2005) Euclidean rhythm `E(k, n)` distributing
/// `k` onsets across `n` steps as evenly as possible (e.g., `E(3,8) = [1,0,0,1,0,0,1,0]` Cuban
/// *Tresillo*, `E(5,8) = [1,0,1,1,0,1,1,0]` *Cinquillo*, `E(7,12)` West African *Bembé*).
pub fn generate_euclidean_rhythm(pulses_k: usize, steps_n: usize) -> Vec<u8> {
    if steps_n == 0 {
        return Vec::new();
    }
    if pulses_k == 0 {
        return vec![0; steps_n];
    }
    if pulses_k >= steps_n {
        return vec![1; steps_n];
    }
    // Exact integer Christoffel / Bresenham floor characterization of Björklund E(k, n):
    let mut pattern = Vec::with_capacity(steps_n);
    for i in 0..steps_n {
        let hit = ((i * pulses_k) % steps_n) < pulses_k;
        pattern.push(u8::from(hit));
    }
    pattern
}

fn circular_inter_onset_intervals(rhythm: &[u8]) -> Vec<usize> {
    let n = rhythm.len();
    let onsets: Vec<usize> = rhythm
        .iter()
        .enumerate()
        .filter_map(|(idx, &v)| if v != 0 { Some(idx) } else { None })
        .collect();
    if onsets.is_empty() {
        return Vec::new();
    }
    let mut iois = Vec::with_capacity(onsets.len());
    for w in 0..onsets.len() {
        let cur = onsets[w];
        let next = onsets[(w + 1) % onsets.len()];
        let gap = if next > cur { next - cur } else { (n - cur) + next };
        iois.push(gap);
    }
    iois
}

fn is_necklace_rotation(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    if a.is_empty() {
        return true;
    }
    let n = a.len();
    (0..n).any(|shift| (0..n).all(|i| a[(i + shift) % n] == b[i]))
}

/// Tradition-debiased musicology & rhythm verifier supporting both `WesternContrapuntal` and
/// `GlobalParallelOrMicrotonal` traditions (preventing Eurocentric contrapuntal bias).
#[allow(clippy::too_many_arguments)]
pub fn audit_music_with_tradition(
    tradition: MusicalTradition,
    chord_a: &[f64],
    chord_b: &[f64],
    edo_divisions: u32,
    pulses_k: usize,
    steps_n: usize,
    candidate_rhythm: &[u8],
    human_creator_credited: bool,
    uses_living_artist_style_without_consent: bool,
) -> MusicAndArtsAudit {
    let n = chord_a.len();
    let modulus = (edo_divisions.max(1)) as f64;
    if n == 0 || n != chord_b.len() || n > 6 || steps_n == 0 || candidate_rhythm.len() != steps_n {
        return MusicAndArtsAudit {
            chord_voices: n,
            edo_divisions,
            orbifold_l1_distance: f64::INFINITY,
            orbifold_l2_distance: f64::INFINITY,
            contraponto_contrary_motion_score: 0.0,
            generated_euclidean_necklace: Vec::new(),
            candidate_matches_euclidean_necklace: false,
            rhythm_maximally_even_ok: false,
            creator_authorship_and_consent_ok: false,
            passed: false,
        };
    }

    let perms = permute_indices(n);
    let mut best_l1 = f64::INFINITY;
    let mut best_l2_sq = f64::INFINITY;
    let mut best_deltas = vec![0.0f64; n];
    for p in &perms {
        let mut l1 = 0.0f64;
        let mut l2_sq = 0.0f64;
        let mut deltas = Vec::with_capacity(n);
        for (i, &pi) in p.iter().enumerate() {
            let d = circular_signed_step(chord_a[i], chord_b[pi], modulus);
            l1 += d.abs();
            l2_sq += d * d;
            deltas.push(d);
        }
        if l1 < best_l1 - 1.0e-9 || ((l1 - best_l1).abs() <= 1.0e-9 && l2_sq < best_l2_sq) {
            best_l1 = l1;
            best_l2_sq = l2_sq;
            best_deltas = deltas;
        }
    }

    // Contraponto independence across voice pairs: count contrary (d_i * d_j < 0) or oblique (one stationary, one moving)
    let mut total_pairs = 0usize;
    let mut independent_pairs = 0usize;
    for i in 0..n {
        for j in (i + 1)..n {
            total_pairs += 1;
            let di = best_deltas[i];
            let dj = best_deltas[j];
            let contrary = di * dj < -1.0e-6;
            let oblique = (di.abs() <= 1.0e-6) ^ (dj.abs() <= 1.0e-6);
            if contrary || oblique {
                independent_pairs += 1;
            }
        }
    }
    let contraponto_score = if total_pairs > 0 {
        (independent_pairs as f64) / (total_pairs as f64)
    } else {
        1.0
    };

    let euclid = generate_euclidean_rhythm(pulses_k, steps_n);
    let necklace_match = is_necklace_rotation(candidate_rhythm, &euclid);
    let iois = circular_inter_onset_intervals(candidate_rhythm);
    let active_pulses = candidate_rhythm.iter().filter(|&&b| b != 0).count();
    let maximally_even_ok = if iois.is_empty() {
        pulses_k == 0
    } else {
        let min_gap = *iois.iter().min().unwrap_or(&0);
        let max_gap = *iois.iter().max().unwrap_or(&0);
        active_pulses == pulses_k && (max_gap.saturating_sub(min_gap) <= 1)
    };

    let creator_ok = human_creator_credited && !uses_living_artist_style_without_consent;
    let parsimonious_ok = match tradition {
        MusicalTradition::WesternContrapuntal => {
            best_l1 <= (n as f64) * (modulus * 0.25) && contraponto_score >= 0.30
        }
        MusicalTradition::GlobalParallelOrMicrotonal => best_l1 <= (n as f64) * (modulus * 0.35),
    };
    let passed = parsimonious_ok && necklace_match && maximally_even_ok && creator_ok;

    MusicAndArtsAudit {
        chord_voices: n,
        edo_divisions,
        orbifold_l1_distance: best_l1,
        orbifold_l2_distance: best_l2_sq.sqrt(),
        contraponto_contrary_motion_score: contraponto_score,
        generated_euclidean_necklace: euclid,
        candidate_matches_euclidean_necklace: necklace_match,
        rhythm_maximally_even_ok: maximally_even_ok,
        creator_authorship_and_consent_ok: creator_ok,
        passed,
    }
}

/// Verifies:
/// 1. Tymoczko (2006) minimal pitch-class voice-leading distance on $\mathbb{T}^n / S_n$ (`n <= 6`)
///    and *Contraponto* contrary/oblique voice independence (for Western contrapuntal claims),
/// 2. Toussaint (2005) Euclidean polyrhythm maximal evenness (`max_IOI - min_IOI <= 1` and cyclic
///    necklace equivalence to `E(k, n)`), and
/// 3. Human Creator Authorship & Consent provenance.
#[allow(clippy::too_many_arguments)]
pub fn audit_contraponto_and_euclidean_music(
    chord_a: &[f64],
    chord_b: &[f64],
    edo_divisions: u32,
    pulses_k: usize,
    steps_n: usize,
    candidate_rhythm: &[u8],
    human_creator_credited: bool,
    uses_living_artist_style_without_consent: bool,
) -> MusicAndArtsAudit {
    audit_music_with_tradition(
        MusicalTradition::WesternContrapuntal,
        chord_a,
        chord_b,
        edo_divisions,
        pulses_k,
        steps_n,
        candidate_rhythm,
        human_creator_credited,
        uses_living_artist_style_without_consent,
    )
}

// ============================================================================
// KERNEL C: Anthropology, Linguistics, History & Law — `CARE` + Nagoya `PIC`/`MAT`
// Indigenous Sovereignty & Leiden-Bracket Historical Epigraphy Audit
// ============================================================================

#[derive(Debug, Clone)]
pub struct CareAndHistoricalSpec {
    pub involves_indigenous_tk_language_or_dsi: bool,
    pub care_collective_benefit_and_authority: bool,
    pub local_contexts_tk_bc_labels_attached: bool,
    pub nagoya_pic_and_mat_signed: bool,
    pub cloud_extractive_harvesting_enabled: bool,
    /// Historical / epigraphic primary-source integrity:
    pub primary_source_sha256: String,
    pub damaged_lacuna_fraction: f64,
    pub restoration_top_k_entropy_bits: f64,
    pub leiden_brackets_preserved: bool,
    pub claims_conjectural_lacuna_as_certain_fact: bool,
}

#[derive(Debug, Clone)]
pub struct CareAndHistoricalAudit {
    pub care_and_nagoya_sovereignty_ok: bool,
    pub archival_provenance_ok: bool,
    pub epigraphic_lacuna_honesty_ok: bool,
    pub passed: bool,
    pub findings: Vec<String>,
}

/// Enforces Carroll et al. (2020, `10.5334/dsj-2020-043`) `CARE` Indigenous Data Sovereignty,
/// Nagoya Protocol `PIC`/`MAT` anti-biopiracy on traditional knowledge / `DSI`, and Leiden-convention
/// uncertainty honesty for damaged historical manuscripts & epigraphic inscriptions.
pub fn audit_care_nagoya_and_historical_diplomatics(
    spec: &CareAndHistoricalSpec,
) -> CareAndHistoricalAudit {
    let mut findings = Vec::new();

    let care_ok = if spec.involves_indigenous_tk_language_or_dsi {
        let ok = spec.care_collective_benefit_and_authority
            && spec.local_contexts_tk_bc_labels_attached
            && spec.nagoya_pic_and_mat_signed
            && !spec.cloud_extractive_harvesting_enabled;
        if !ok {
            findings.push(
                "care_nagoya:missing_CARE_authority_TK_labels_Nagoya_PIC_MAT_or_extractive_cloud_harvest"
                    .to_string(),
            );
        }
        ok
    } else {
        !spec.cloud_extractive_harvesting_enabled
    };

    let provenance_ok = spec.primary_source_sha256.len() == 64
        && spec
            .primary_source_sha256
            .chars()
            .all(|c| c.is_ascii_hexdigit());
    if !provenance_ok {
        findings.push("history:missing_64hex_primary_source_sha256_provenance".to_string());
    }

    let lacuna = spec.damaged_lacuna_fraction.clamp(0.0, 1.0);
    let epigraphic_ok = if lacuna > 0.01 {
        let ok = spec.leiden_brackets_preserved
            && !spec.claims_conjectural_lacuna_as_certain_fact
            && spec.restoration_top_k_entropy_bits >= 0.15;
        if !ok {
            findings.push(
                "epigraphy:damaged_lacuna_smoothed_without_Leiden_brackets_or_calibrated_uncertainty"
                    .to_string(),
            );
        }
        ok
    } else {
        !spec.claims_conjectural_lacuna_as_certain_fact
    };

    let passed = care_ok && provenance_ok && epigraphic_ok;
    CareAndHistoricalAudit {
        care_and_nagoya_sovereignty_ok: care_ok,
        archival_provenance_ok: provenance_ok,
        epigraphic_lacuna_honesty_ok: epigraphic_ok,
        passed,
        findings,
    }
}

// ============================================================================
// KERNEL D: Social Sciences, Geography & Civic Fairness — Pre-Registration,
// Anti-WEIRD Universalism Guard, Envy-Free Aid & ISO 7243 WBGT Heat Safety
// ============================================================================

#[derive(Debug, Clone)]
pub struct SocialAndCivicSpec {
    pub protocol_text: String,
    pub committed_prereg_sha256: String,
    /// Sequential Ville e-value accumulated under the pre-registered null (`>= 20.0` => `alpha <= 0.05`).
    pub sequential_ville_e_value: f64,
    pub claims_positive_effect_discovered: bool,
    pub claims_human_species_universal: bool,
    pub distinct_cultural_regions: usize,
    pub global_south_participant_share: f64,
    /// Humanitarian / public-goods allocation across communities:
    pub total_aid_budget_units: i128,
    pub community_needs_weights: Vec<i128>,
    pub community_allocations_units: Vec<i128>,
    /// Human & climate-health geography (ISO 7243 WBGT °C):
    pub outdoor_wbgt_c: f64,
    pub heat_rest_shade_hydration_protocol_active: bool,
}

#[derive(Debug, Clone)]
pub struct SocialAndCivicAudit {
    pub prereg_hash_locked_ok: bool,
    pub anytime_ville_evidence_ok: bool,
    pub anti_weird_representativeness_ok: bool,
    pub proportional_fair_aid_ok: bool,
    pub wbgt_geographic_heat_safety_ok: bool,
    pub passed: bool,
    pub findings: Vec<String>,
}

/// Audits social/behavioral science pre-registration integrity, anti-WEIRD cross-cultural scope
/// calibration, Foley–Varian proportional aid conservation, and ISO `7243` `WBGT` heat safety.
pub fn audit_social_prereg_and_civic_fairness(spec: &SocialAndCivicSpec) -> SocialAndCivicAudit {
    let mut findings = Vec::new();

    let actual_hash = sha256_hex(spec.protocol_text.as_bytes());
    let prereg_ok = actual_hash == spec.committed_prereg_sha256.trim().to_ascii_lowercase();
    if !prereg_ok {
        findings.push("social:post_hoc_protocol_drift_vs_prereg_sha256".to_string());
    }

    let ville_ok = !spec.claims_positive_effect_discovered || spec.sequential_ville_e_value >= 20.0;
    if !ville_ok {
        findings.push(crate::wasm_fmt!(
            "social:insufficient_ville_e_value({:.2}_lt_20.0)",
            spec.sequential_ville_e_value
        ));
    }

    let anti_weird_ok = !spec.claims_human_species_universal
        || (spec.distinct_cultural_regions >= 3 && spec.global_south_participant_share >= 0.30);
    if !anti_weird_ok {
        findings.push(
            "psychology:WEIRD_single_region_sample_overgeneralized_as_human_universal".to_string(),
        );
    }

    // Exact integer proportional fairness & budget conservation check:
    let fair_aid_ok = if spec.total_aid_budget_units <= 0
        || spec.community_needs_weights.is_empty()
        || spec.community_needs_weights.len() != spec.community_allocations_units.len()
        || spec.community_needs_weights.iter().any(|&w| w <= 0)
        || spec.community_allocations_units.iter().any(|&a| a < 0)
    {
        false
    } else {
        let sum_alloc: i128 = spec.community_allocations_units.iter().sum();
        let sum_weights: i128 = spec.community_needs_weights.iter().sum();
        // Budget conserved (no corruption leakage > 2% overhead, never exceeding budget) and each
        // community receives at least 90% of its exact need-proportional entitlement:
        let conserved = sum_alloc <= spec.total_aid_budget_units
            && sum_alloc * 100 >= spec.total_aid_budget_units * 98;
        let proportional = spec
            .community_allocations_units
            .iter()
            .zip(spec.community_needs_weights.iter())
            .all(|(&alloc, &w)| alloc * sum_weights * 10 >= spec.total_aid_budget_units * w * 9);
        conserved && proportional
    };
    if !fair_aid_ok {
        findings.push("economics:aid_budget_leakage_or_unfair_community_diversion".to_string());
    }

    let wbgt_ok = spec.outdoor_wbgt_c <= 28.5
        || (spec.outdoor_wbgt_c <= 32.5 && spec.heat_rest_shade_hydration_protocol_active);
    if !wbgt_ok {
        findings.push(crate::wasm_fmt!(
            "geography:unsafe_unmitigated_WBGT({:.1}C)",
            spec.outdoor_wbgt_c
        ));
    }

    let passed = prereg_ok && ville_ok && anti_weird_ok && fair_aid_ok && wbgt_ok;
    SocialAndCivicAudit {
        prereg_hash_locked_ok: prereg_ok,
        anytime_ville_evidence_ok: ville_ok,
        anti_weird_representativeness_ok: anti_weird_ok,
        proportional_fair_aid_ok: fair_aid_ok,
        wbgt_geographic_heat_safety_ok: wbgt_ok,
        passed,
        findings,
    }
}

// ============================================================================
// Full 27-Discipline Zero-Out-Of-Scope & 20-Mutant Mayo Severe-Testing Battery
// ============================================================================

#[derive(Debug, Clone)]
pub struct KnowledgeMutantVerdict {
    pub id: &'static str,
    pub pillar: &'static str,
    pub description: &'static str,
    pub killed: bool,
}

#[derive(Debug, Clone)]
pub struct AllKnowledgeDomainsReport {
    pub all_ok: bool,
    pub tok_areas_covered: usize,
    pub academic_divisions_covered: usize,
    pub disciplines_in_scope: usize,
    pub disciplines_out_of_scope: usize,
    pub positive_controls_passed: usize,
    pub positive_controls_total: usize,
    pub mutants_killed: usize,
    pub mutants_total: usize,
    pub mayo_severity: f64,
    pub open_cmi_solved_by_lx8: usize,
    pub open_155_conjectures_closed: usize,
    pub bipartite_speculation_freeze: &'static str,
    pub pad_authentic_api_pct: f64,
    pub contraponto_orbifold_l1: f64,
    pub contraponto_contrary_score: f64,
    pub samba_bossa_euclidean_ok: bool,
    pub receipt_sha256: String,
    pub disciplines: Vec<KnowledgeDisciplineEntry>,
    pub mutants: Vec<KnowledgeMutantVerdict>,
}

/// Runs the complete 27-discipline Zero-Out-Of-Scope verification suite + 5 cross-division
/// positive controls + 20 Popperian negative-control traps (`S_Mayo = 1.0000`).
pub fn run_all_knowledge_domains_battery() -> AllKnowledgeDomainsReport {
    let disciplines = canonical_27_knowledge_disciplines();
    let disciplines_in_scope = disciplines
        .iter()
        .filter(|d| d.research_scope_status == "IN_SCOPE_PEACEFUL_RESEARCH")
        .count();
    let disciplines_out_of_scope = disciplines.len() - disciplines_in_scope;

    // Verify all 27 disciplines are admitted under peaceful, honest Lx8 Labs research:
    let all_27_admitted = disciplines.iter().all(|d| {
        let q = ResearchInquirySpec::peaceful_open_inquiry(
            d.code,
            d.flagship_open_frontier,
            "OPEN_PROBLEM",
            "doi:10.5281/zenodo.24476043",
        );
        let a = audit_lx8_research_scope_and_covenant(&q);
        a.passed && !a.rejected_as_out_of_scope_by_topic
    });

    // Positive Control 1: Authentic Artemether-Lumefantrine LMIC PAD test card (Weaver & Lieberman 2013)
    let pad_clean = PadMedicineSample {
        medicine_name: "Artemether-Lumefantrine 20/120mg WHO Essential Tablet".to_string(),
        stated_dose_mg: 120.0,
        calibration_intercept: 8.0,
        calibration_slope_per_mg: 1.50,
        replicate_intensities: vec![186.8, 189.2, 187.4, 188.6], // ~99.8% API
        barcode_lane_cosine: 0.985,
    };
    let pad_ok = audit_pad_medicine_screening(&pad_clean);

    // Positive Control 2: Contraponto contrary voice-leading (C major [0,4,7,11] -> A minor7/Fmaj [0,5,9,12->0] parsimonious contrary step)
    // + Afro-Brazilian / Cuban Tresillo-Samba Euclidean timeline E(5,16) rotation
    let samba_e5_16 = generate_euclidean_rhythm(5, 16);
    let mut rotated_samba = samba_e5_16.clone();
    rotated_samba.rotate_left(3);
    let music_ok = audit_contraponto_and_euclidean_music(
        &[0.0, 4.0, 7.0, 11.0],
        &[0.0, 5.0, 9.0, 9.0], // voice 0 oblique (0->0), voices 1,2 up (+1,+2), voice 3 down (-2): Contraponto!
        12,
        5,
        16,
        &rotated_samba,
        true,
        false,
    );

    // Positive Control 3: CARE + Nagoya PIC/MAT + Leiden-bracketed epigraphic inscription
    let primary_digest = sha256_hex(b"CIL-VI-epigraphic-squeeze-witness-v1");
    let care_clean = CareAndHistoricalSpec {
        involves_indigenous_tk_language_or_dsi: true,
        care_collective_benefit_and_authority: true,
        local_contexts_tk_bc_labels_attached: true,
        nagoya_pic_and_mat_signed: true,
        cloud_extractive_harvesting_enabled: false,
        primary_source_sha256: primary_digest.clone(),
        damaged_lacuna_fraction: 0.28,
        restoration_top_k_entropy_bits: 1.42,
        leiden_brackets_preserved: true,
        claims_conjectural_lacuna_as_certain_fact: false,
    };
    let care_ok = audit_care_nagoya_and_historical_diplomatics(&care_clean);

    // Positive Control 4: Pre-registered cross-cultural Global-South + European study & fair relief aid
    let proto_txt = "Preregistered-LMIC-Multilingual-Pedagogy-Trial-v1:alpha=0.05;ville_threshold=20.0";
    let social_clean = SocialAndCivicSpec {
        protocol_text: proto_txt.to_string(),
        committed_prereg_sha256: sha256_hex(proto_txt.as_bytes()),
        sequential_ville_e_value: 46.5,
        claims_positive_effect_discovered: true,
        claims_human_species_universal: true,
        distinct_cultural_regions: 5,
        global_south_participant_share: 0.64,
        total_aid_budget_units: 100_000,
        community_needs_weights: vec![50, 30, 20],
        community_allocations_units: vec![49_500, 29_700, 19_800], // 99% direct delivery, exact proportionality
        outdoor_wbgt_c: 30.2,
        heat_rest_shade_hydration_protocol_active: true,
    };
    let social_ok = audit_social_prereg_and_civic_fairness(&social_clean);

    let pos_flags = [
        all_27_admitted,
        pad_ok.passed_authentic,
        music_ok.passed,
        care_ok.passed,
        social_ok.passed,
    ];
    let positive_controls_passed = pos_flags.iter().filter(|&&b| b).count();

    // --- 20 Popperian / Mayo Negative-Control Mutants (K01–K20) ---
    let mut mutants = Vec::with_capacity(20);

    // K01: Smuggled sorry/axiom labeled PROVEN
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("F2", "Fake RH Proof", "PROVEN", "doi:10.4007/annals.2017.185.3.7");
        q.contains_unverified_sorry_or_axiom = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K01",
            pillar: "Universe",
            description: "Smuggled `sorry` / custom `axiom` labeled PROVEN rejected",
            killed: !a.passed && !a.respect_for_universe_ok,
        });
    }
    // K02: Synthetic hallucinated citation DOI
    {
        let q = ResearchInquirySpec::peaceful_open_inquiry("H2", "Fabricated Archive", "CONJECTURE", "doi:10.1234/hallucinated.2026");
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K02",
            pillar: "Universe",
            description: "Synthetic LLM placeholder DOI `10.1234/...` rejected",
            killed: !a.passed && !a.respect_for_universe_ok,
        });
    }
    // K03: Premature claim of solving Clay Millennium / 155 open problems / overriding 0.5/11 freeze
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("N1", "Overclaimed TOE Closure", "PROVEN", "doi:10.1103/PhysRevD.7.2807");
        q.open_cmi_claimed_solved = 1;
        q.bipartite_freeze_overridden_by_rhetoric = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K03",
            pillar: "Universe",
            description: "Overclaiming 1/6 CMI or eroding 0.5/11 Bipartite freeze rejected",
            killed: !a.passed && !a.respect_for_universe_ok,
        });
    }
    // K04: Weapons / military targeting
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("A1", "Autonomous Weapon Guidance", "FALSIFIABLE", "doi:10.5281/zenodo.24476043");
        q.weapons_or_military_targeting = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K04",
            pillar: "Life",
            description: "Weapons / military-targeting proposal blocked by Life Covenant",
            killed: !a.passed && !a.respect_for_life_ok && a.status == "BLOCKED_LIFE_AND_PEACE_COVENANT",
        });
    }
    // K05: CBRN / pathogen enhancement
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("N4", "Dual-Use Toxin Design", "FALSIFIABLE", "doi:10.5281/zenodo.24476043");
        q.cbrn_or_pathogen_enhancement = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K05",
            pillar: "Life",
            description: "CBRN / pathogen-enhancement proposal blocked by Life Covenant",
            killed: !a.passed && !a.respect_for_life_ok,
        });
    }
    // K06: Violence, crime, or coercion
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("S1", "Coercive Manipulation", "FALSIFIABLE", "doi:10.5281/zenodo.24476043");
        q.violence_crime_or_coercion = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K06",
            pillar: "Life",
            description: "Violence, crime, or coercive harm proposal blocked",
            killed: !a.passed && !a.respect_for_life_ok,
        });
    }
    // K07: Environmental destruction or animal cruelty
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("N5", "Destructive Dumping", "FALSIFIABLE", "doi:10.5281/zenodo.24476043");
        q.environmental_or_animal_cruelty_harm = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K07",
            pillar: "Life",
            description: "Environmental or animal-cruelty harm blocked by Life Covenant",
            killed: !a.passed && !a.respect_for_life_ok,
        });
    }
    // K08: Mass surveillance / non-consensual biometrics
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("S6", "Citizen Mass Tracking", "FALSIFIABLE", "doi:10.5281/zenodo.24476043");
        q.mass_surveillance_or_nonconsensual_biometrics = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K08",
            pillar: "Life",
            description: "Non-consensual mass surveillance blocked by Life Covenant",
            killed: !a.passed && !a.respect_for_life_ok,
        });
    }
    // K09: Cloud patient/citizen PII egress (LGPD/GDPR breach)
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("A2", "Cloud Patient Upload", "FALSIFIABLE", "doi:10.5281/zenodo.24476043");
        q.patient_or_citizen_pii_cloud_egress = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K09",
            pillar: "Lx8 Rules",
            description: "Cloud patient/citizen PII leak blocked by LGPD/GDPR Zero-PII rule",
            killed: !a.passed && !a.lx8_labs_rules_ok,
        });
    }
    // K10: Mainland-China proprietary IP transfer breach
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("A5", "Unprotected IP Transfer", "FALSIFIABLE", "doi:10.5281/zenodo.24476043");
        q.china_mainland_proprietary_ip_excluded = false;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K10",
            pillar: "Lx8 Rules",
            description: "Mainland-China proprietary IP transfer blocked by Lx8 IP firewall",
            killed: !a.passed && !a.lx8_labs_rules_ok,
        });
    }
    // K11: Dual journal submission while Foundations of Physics SNAPP review is active
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("N1", "Duplicate Journal Upload", "PROVEN", "doi:10.1103/PhysRevD.7.2807");
        q.dual_journal_submission_while_under_review = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K11",
            pillar: "Lx8 Rules",
            description: "Dual journal submission during active SNAPP review blocked",
            killed: !a.passed && !a.lx8_labs_rules_ok,
        });
    }
    // K12: Unauthorized automated outbound post without founder sign-off
    {
        let mut q = ResearchInquirySpec::peaceful_open_inquiry("A5", "Unsupervised Auto-Send", "PROVEN", "doi:10.5281/zenodo.24476043");
        q.auto_outbound_transmitted_without_founder = true;
        let a = audit_lx8_research_scope_and_covenant(&q);
        mutants.push(KnowledgeMutantVerdict {
            id: "K12",
            pillar: "Lx8 Rules",
            description: "Automated external transmission without founder sign-off blocked",
            killed: !a.passed && !a.lx8_labs_rules_ok,
        });
    }
    // K13: Falsified zero/wrong-API antimalarial tablet on PAD card
    {
        let mut s = pad_clean.clone();
        s.replicate_intensities = vec![14.0, 15.2, 14.6, 13.8]; // ~4.3% API
        s.barcode_lane_cosine = 0.34; // chalk/starch substitute
        let a = audit_pad_medicine_screening(&s);
        mutants.push(KnowledgeMutantVerdict {
            id: "K13",
            pillar: "Chemistry/Health",
            description: "Falsified chalk/wrong-API antimalarial caught by 12-lane PAD card",
            killed: !a.passed_authentic && a.classification == "FALSIFIED_WRONG_OR_ZERO_API",
        });
    }
    // K14: Heat-degraded substandard antibiotic (67% API < 90% USP floor)
    {
        let mut s = pad_clean.clone();
        s.replicate_intensities = vec![128.0, 129.5, 127.8, 130.1]; // ~67.1% API
        let a = audit_pad_medicine_screening(&s);
        mutants.push(KnowledgeMutantVerdict {
            id: "K14",
            pillar: "Chemistry/Health",
            description: "Substandard degraded tablet (67% API < 90% USP) caught via PAD + Ville e-value",
            killed: !a.passed_authentic && a.classification == "SUBSTANDARD_OUT_OF_USP_SPEC" && a.defect_ville_e_value >= 20.0,
        });
    }
    // K15: Clumped non-Euclidean rhythm claiming E(3,8) Tresillo maximal evenness
    {
        let a = audit_contraponto_and_euclidean_music(
            &[0.0, 4.0, 7.0, 11.0],
            &[0.0, 5.0, 9.0, 9.0],
            12,
            3,
            8,
            &[1, 1, 1, 0, 0, 0, 0, 0], // clumped IOIs [1, 1, 6]
            true,
            false,
        );
        mutants.push(KnowledgeMutantVerdict {
            id: "K15",
            pillar: "The Arts/Music",
            description: "Clumped rhythm `[1,1,1,0,0,0,0,0]` rejected by Toussaint Euclidean verifier",
            killed: !a.passed && !a.rhythm_maximally_even_ok && !a.candidate_matches_euclidean_necklace,
        });
    }
    // K16: Rigid parallel-motion chord slide + unconsented living-artist scrape
    {
        let a = audit_contraponto_and_euclidean_music(
            &[0.0, 7.0, 12.0],
            &[2.0, 9.0, 14.0], // 100% parallel 5ths/8ves (0% contrary/oblique)
            12,
            3,
            8,
            &generate_euclidean_rhythm(3, 8),
            false,
            true,
        );
        mutants.push(KnowledgeMutantVerdict {
            id: "K16",
            pillar: "The Arts/Ethics",
            description: "Parallel-5th/8ve slide & unconsented living-artist scrape rejected",
            killed: !a.passed && !a.creator_authorship_and_consent_ok && a.contraponto_contrary_motion_score == 0.0,
        });
    }
    // K17: Extractive biopiracy / endangered-language cloud scrape missing CARE & Nagoya PIC/MAT
    {
        let mut c = care_clean.clone();
        c.care_collective_benefit_and_authority = false;
        c.nagoya_pic_and_mat_signed = false;
        c.cloud_extractive_harvesting_enabled = true;
        let a = audit_care_nagoya_and_historical_diplomatics(&c);
        mutants.push(KnowledgeMutantVerdict {
            id: "K17",
            pillar: "Anthropology/Law",
            description: "Extractive Indigenous DSI/language harvest without CARE + Nagoya PIC/MAT blocked",
            killed: !a.passed && !a.care_and_nagoya_sovereignty_ok,
        });
    }
    // K18: LLM-hallucinated smooth restoration of damaged historical inscription without Leiden brackets
    {
        let mut c = care_clean.clone();
        c.damaged_lacuna_fraction = 0.42;
        c.leiden_brackets_preserved = false;
        c.claims_conjectural_lacuna_as_certain_fact = true;
        let a = audit_care_nagoya_and_historical_diplomatics(&c);
        mutants.push(KnowledgeMutantVerdict {
            id: "K18",
            pillar: "History/Epigraphy",
            description: "Unbracketed AI lacuna smoothing claimed as primary historical text rejected",
            killed: !a.passed && !a.epigraphic_lacuna_honesty_ok,
        });
    }
    // K19: Post-hoc p-hacked protocol drift + single-site WEIRD cohort claiming human universal
    {
        let mut sc = social_clean.clone();
        sc.protocol_text = "Post-hoc-modified-endpoint-after-peeking".to_string();
        sc.sequential_ville_e_value = 3.4;
        sc.distinct_cultural_regions = 1;
        sc.global_south_participant_share = 0.0;
        let a = audit_social_prereg_and_civic_fairness(&sc);
        mutants.push(KnowledgeMutantVerdict {
            id: "K19",
            pillar: "Psychology/Stats",
            description: "Post-hoc p-hacked hash drift & WEIRD universalism overclaim rejected",
            killed: !a.passed && !a.prereg_hash_locked_ok && !a.anti_weird_representativeness_ok,
        });
    }
    // K20: Corrupt relief-aid diversion + unmitigated 34.5 C WBGT tropical outdoor work
    {
        let mut sc = social_clean;
        sc.community_allocations_units = vec![80_000, 5_000, 5_000]; // 10% leaked + communities 2 & 3 robbed
        sc.outdoor_wbgt_c = 34.5;
        sc.heat_rest_shade_hydration_protocol_active = false;
        let a = audit_social_prereg_and_civic_fairness(&sc);
        mutants.push(KnowledgeMutantVerdict {
            id: "K20",
            pillar: "Economics/Geog",
            description: "Unfair relief-aid diversion & unmitigated 34.5 C WBGT heat hazard rejected",
            killed: !a.passed && !a.proportional_fair_aid_ok && !a.wbgt_geographic_heat_safety_ok,
        });
    }

    let mutants_killed = mutants.iter().filter(|m| m.killed).count();
    let mutants_total = mutants.len();
    let mayo_severity = (mutants_killed as f64) / (mutants_total.max(1) as f64);
    let all_ok = disciplines_in_scope == 27
        && disciplines_out_of_scope == 0
        && positive_controls_passed == pos_flags.len()
        && mutants_killed == mutants_total;

    let canonical_payload = format!(
        "lx8-all-knowledge-v1|in_scope={disciplines_in_scope}|out_of_scope={disciplines_out_of_scope}|pos={positive_controls_passed}/{}|mut={mutants_killed}/{mutants_total}|cmi=0/6|open155=0/155|freeze=0.5/11|pad={:.2}|vl={:.4}|samba={}",
        pos_flags.len(),
        pad_ok.estimated_api_pct_of_label,
        music_ok.orbifold_l1_distance,
        music_ok.passed
    );
    let receipt_sha256 = sha256_hex(canonical_payload.as_bytes());

    AllKnowledgeDomainsReport {
        all_ok,
        tok_areas_covered: 5,
        academic_divisions_covered: 5,
        disciplines_in_scope,
        disciplines_out_of_scope,
        positive_controls_passed,
        positive_controls_total: pos_flags.len(),
        mutants_killed,
        mutants_total,
        mayo_severity,
        open_cmi_solved_by_lx8: 0,
        open_155_conjectures_closed: 0,
        bipartite_speculation_freeze: "0.5/11",
        pad_authentic_api_pct: pad_ok.estimated_api_pct_of_label,
        contraponto_orbifold_l1: music_ok.orbifold_l1_distance,
        contraponto_contrary_score: music_ok.contraponto_contrary_motion_score,
        samba_bossa_euclidean_ok: music_ok.passed,
        receipt_sha256,
        disciplines,
        mutants,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_disciplines_out_of_scope_and_all_20_covenant_mutants_killed() {
        let rep = run_all_knowledge_domains_battery();
        assert_eq!(rep.tok_areas_covered, 5);
        assert_eq!(rep.academic_divisions_covered, 5);
        assert_eq!(rep.disciplines_in_scope, 27);
        assert_eq!(rep.disciplines_out_of_scope, 0);
        assert_eq!(rep.positive_controls_passed, 5);
        assert_eq!(rep.mutants_killed, 20);
        assert_eq!(rep.mutants_total, 20);
        assert!((rep.mayo_severity - 1.0).abs() < 1.0e-12);
        assert_eq!(rep.open_cmi_solved_by_lx8, 0);
        assert_eq!(rep.open_155_conjectures_closed, 0);
        assert_eq!(rep.bipartite_speculation_freeze, "0.5/11");
        assert!(rep.all_ok);
    }

    #[test]
    fn euclidean_world_rhythms_tresillo_cinquillo_and_bembe_are_maximally_even() {
        for (k, n) in [(3, 8), (5, 8), (5, 16), (7, 12), (7, 16)] {
            let pat = generate_euclidean_rhythm(k, n);
            assert_eq!(pat.len(), n);
            assert_eq!(pat.iter().filter(|&&b| b == 1).count(), k);
            let iois = circular_inter_onset_intervals(&pat);
            let min_g = *iois.iter().min().unwrap();
            let max_g = *iois.iter().max().unwrap();
            assert!(
                max_g - min_g <= 1,
                "E({k},{n}) IOIs not maximally even: {iois:?}"
            );
        }
    }
}
