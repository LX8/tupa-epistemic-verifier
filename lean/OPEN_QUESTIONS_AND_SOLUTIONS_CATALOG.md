<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Lx8 Labs — Open-Questions Verified Theorems, Refutations & Bounded Witnesses Catalog

**Publisher:** [Lx8 Labs](https://lx8labs.com) (`github.com/LX8`, Brazil · Berlin)  
**Primary Author:** Alexei Lemos Cavalcante Ferreira ([ORCID 0009-0009-0139-3700](https://orcid.org/0009-0009-0139-3700))  
**Repository:** [`LX8/tupa-epistemic-verifier/lean/`](https://github.com/LX8/tupa-epistemic-verifier/tree/main/lean)  
**Toolchain:** Official Lean `4.34.1` (`lake build`, zero Mathlib required, `0` errors, `0` warnings, `0` `sorry`/`admit`, `0` custom axioms)  
**Plain-English Guide:** For a jargon-free, human-readable overview of all `300` universal proofs, read **[`HUMAN_READABLE_PROOFS.md`](./HUMAN_READABLE_PROOFS.md)** (**zero proprietary company IP**).  
**Research Attributions:** Every external mathematician, physicist, computer scientist, biologist, statistician, and experimental collaboration whose theorems, barriers, equations, or datasets we built upon is credited in full in [`RESEARCH_ATTRIBUTIONS.md`](./RESEARCH_ATTRIBUTIONS.md) and [`research_attributions.bib`](./research_attributions.bib).

---

## 1. Strict Epistemic Demarcation (Non-Negotiable Lock)

Lx8 Labs publishes **only what is actually proved, explicitly refuted, or computationally witnessed** — never inflating finite checks into claimed solutions of open conjectures:

| Category | Verified Count | Exact Epistemic Status |
| :--- | ---: | :--- |
| **Zero-Mathlib Lean `4.34.1` Theorems (`lake build` in `lean/`)** | **300 / 300** | **MACHINE-CHECKED** (`9` standalone Lake modules, `63` zero-axiom, `0` `sorry`, `0` custom axioms; `#print axioms` receipts committed) |
| **Companion Mathlib `v4.34.1` Declarations** (`BipartiteTheorems.lean` + `Lx8Equilibrium.lean`) | **34 / 34** | **MACHINE-CHECKED** (external companion physics algebra; mathematical consequences of stated hypotheses, not empirical confirmation) |
| **Combined Lean `4.34.1` Kernel Declarations** | **334 / 334** | **MACHINE-CHECKED** (`300` zero-Mathlib Lake + `34` Mathlib) |
| **Open Clay Millennium Prize Problems Solved by Lx8 Labs** | **0 / 6** | **OPEN** (Poincaré solved by Perelman 2003; RH, Yang–Mills, Navier–Stokes, P vs NP, BSD, Hodge remain `OPEN`; Lx8 Labs publishes exact finite sub-lemmas, barrier verifications, and bounded witnesses only) |
| **Catalogued All-Sciences Open Questions Closed** | **0 / 155** | **OPEN — ZERO DISCIPLINES OUT-OF-SCOPE** (`6` MEDIUM structural/experimental engagements, `8` LOW bounds, `8` SPECULATION, `133` OPEN — DOMAIN-ENGAGED / RESEARCHABLE under Lx8 Labs Universe & Life Covenant; `27/27` sub-disciplines in scope via `tev knowledge`) |
| **Explicitly Proved No-Go Theorems & Empirical Refutations** | **7 documented** | **REFUTED / NO-GO** (both external claims and Lx8 Labs's own falsified sub-claims are reported transparently below) |
| **Meta-Verifier Adversarial Mutation Gauntlet (`verify-verifiers`)** | **533 / 533** | **KILLED** ($S_{\mathrm{Mayo}} = 1.0000$ across `30/30` verification engines · `82/82` WASM exports, including `16/16` Transmission Power Grid Stability, Storage & Civilian Nuclear/Radiation Safety [Swing RoCoF, N-1, Sub-Prompt Reactivity, Way–Wigner Decay, H2 LFL, HVL, ICRP-103 & IAEA 20% LEU], `16/16` Information Theory, Differential Privacy & Peaceful AI Safety [Kraft–McMillan, Shannon–Hartley, Nyquist, DPI, Laplace DP & Composition, EEOC 4/5ths Fairness, Chouldechova & Rights], `16/16` Astrophysics, Orbital Mechanics & Peaceful Space Safety [Kepler 3rd Law, Vis-Viva, Fluid Roche, Habitable Zone, Schwarzschild ISCO, Kerr Spin, Eddington, Tsiolkovsky & OST-1967 5-Year LEO], `16/16` Open-Science Biostatistics & Reproducibility [GRIM, Bayes PPV, Bonferroni, Power, CONSORT/ITT, KM, CI & NNT], `16/16` Fault-Tolerant Quantum QEC/Bell-Tsirelson/Holevo/BBBV/Landauer, `16/16` Quantum Materials/BCS/DFT/D–T Fusion/Battery, `16/16` Exact-`i128` Frontier Math Certifier, `18/18` cross-science de-biasing, `18/18` 6-language offline PWA, `16/16` Civic `MES`/Archival/SLM-Tutor, `16/16` Post-Quantum FIPS 203 `ML-KEM`/Shamir `M31`, `16/16` Clean-Energy 48V LiFePO4/Shockley–Queisser/Carnot microgrid, `16/16` Climate-Health WHO Air/Water/`WBGT`/Ocean `pH`, `16/16` Maternal/Neonatal PPH/NICU/Pediatric triage, `16/16` Seismic/Wildfire/Tsunami/Levee disaster resilience, `15/15` NTD resistance $\Delta\Delta G$/CRISPR guide, `14/14` WMO `EW4All` dam/flood/water & `14/14` cold-chain-free CRISPR/Aflatoxin/solar `NH3` traps) |

---

## 2. Package Architecture — All 9 Zero-Mathlib Lean `4.34.1` Modules (`300` Declarations)

Every module below compiles offline in seconds via `cd lean && lake build` using official Lean `4.34.1` alone (no Mathlib download, no network access, no external dependencies):

| # | Lean Module | Namespace | Theorems | Kernel Receipt | Primary Research Domains |
|---:|---|---|---:|---|---|
| 1 | [`HumanityEnvironmentInvariants.lean`](./HumanityEnvironmentInvariants.lean) | `TupaHumanityEnvironment` | **18** | [`KERNEL_RECEIPT.json`](./KERNEL_RECEIPT.json) | Climate forcing, polar albedo, carbon budgets, aquifers, clean energy, SIR herd immunity, BFT early warning, Brier properness, DNDi drug-discovery bounds |
| 2 | [`TupaFamilyCoreInvariants.lean`](./TupaFamilyCoreInvariants.lean) | `TupaFamilyCore` | **16** | [`FAMILY_KERNEL_RECEIPT.json`](./FAMILY_KERNEL_RECEIPT.json) | BFT quorum overlap, $K_{12}$ mesh, Brier strictness, IPD Grim-Trigger, Eigen fidelity threshold, Mackay icosahedron, genetic code, 16-case CHSH LHV, 4-channel SM anomaly cancellation, quark charges, Stefan–Boltzmann, DESI CPL, Snowball Earth, Leray, YM AF, Hodge K3/cubic |
| 3 | [`TupaEpistemicCoreInvariants.lean`](./TupaEpistemicCoreInvariants.lean) | `TupaEpistemicCore` | **16** | [`EPISTEMIC_CORE_KERNEL_RECEIPT.json`](./EPISTEMIC_CORE_KERNEL_RECEIPT.json) | AM–GM, 2D/3D/5D Lagrange Cauchy–Schwarz (5D kissing), Brier & Tsallis-$q=2$ strict properness, Mayo severity monotonicity, $D_5$ kissing certificate, Doyle JTMS zero-zombie retraction, Vovk simplex bounds, Paley Hadamard tamper detection, Horn Euler 4-square quaternion norm, Brier–Murphy Jensen convexity |
| 4 | [`MillenniumFrontierSublemmas.lean`](./MillenniumFrontierSublemmas.lean) | `Lx8MillenniumFrontiers` | **25** | [`MILLENNIUM_FRONTIER_KERNEL_RECEIPT.json`](./MILLENNIUM_FRONTIER_KERNEL_RECEIPT.json) | Exact algebraic sub-lemmas & barrier witnesses across all 6 Clay Millennium frontiers (`0/6` solved) + $E_8$/Leech sphere packing, Petersen/Ramanujan expanders, $A_5$ simplicity, Fullerene Euler topology, RSA-143, Quadratic Reciprocity, ML-KEM/Kyber LWE margin, Kraft–McMillan coding |
| 5 | [`OpenQuestionsPhysicsAndNature.lean`](./OpenQuestionsPhysicsAndNature.lean) | `Lx8PhysicsNature` | **71** | [`OPENQ_PHYSICS_NATURE_KERNEL_RECEIPT.json`](./OPENQ_PHYSICS_NATURE_KERNEL_RECEIPT.json) | Quantum contextuality & QEC (Mermin–Peres, Steane `[[7,1,3]]`, Wootters–Zurek no-cloning, Knill–Laflamme Singleton), Kerr/Hawking/Schwarzschild/Friedmann/Lorentz/Kepler/Decca/Skrotskii, Pauli/Clifford/Veltman/EW metastability, Gibbs/Bragg/Betz 16/27/Carnot/Darcy/Kirchhoff, Hardy–Weinberg/Wahlund/Fisher/Kleiber/Michaelis–Menten/Simpson/Lindeman, WHO/civil/aerospace/maritime safety envelopes |
| 6 | [`OnlineLearningStatisticalBounds.lean`](./OnlineLearningStatisticalBounds.lean) | `Lx8OnlineStatistics` | **28** | [`ONLINE_LEARNING_KERNEL_RECEIPT.json`](./ONLINE_LEARNING_KERNEL_RECEIPT.json) | Folk Theorem, zero-sum Nash equilibrium, VCG truthfulness, proportional envy-free disaster aid, Shamir 3-of-5 $\mathbb{F}_{17}$ secret sharing, Krogh–Vedelsby ambiguity, convex Brier shrinkage & non-stationary sign-flip impossibility, Herbster–Warmuth Fixed-Share simplex conservation, anytime-valid Ville e-value martingales, Coupled Ville-Adaptive Fixed-Share, Gibbs–Candès Adaptive Conformal Inference (ACI) telescoping |
| 7 | [`SovereignSystemsContainment.lean`](./SovereignSystemsContainment.lean) | `Lx8SovereignSystems` | **18** | [`SOVEREIGN_SYSTEMS_KERNEL_RECEIPT.json`](./SOVEREIGN_SYSTEMS_KERNEL_RECEIPT.json) | General PBFT quorum safety, Lagrange Gram PSD, epistemic anti-self-promotion lock, SSRF/lockdown zero-egress bounds, KV-cache quantization, RadixAttention prefix caching, speculative decoding speedup, Reciprocal Rank Fusion, GGUF header invariants, bounded RSI anti-wireheading containment, Lyapunov contraction, HMAC replay-window equivalence |
| 8 | [`AlphaFoldCofoldingInvariants.lean`](./AlphaFoldCofoldingInvariants.lean) | `AlphaFoldCofoldingInvariants` | **8** | [`ALPHAFOLD_COFOLDING_KERNEL_RECEIPT.json`](./ALPHAFOLD_COFOLDING_KERNEL_RECEIPT.json) | AlphaFold 3 `v3.0.5` ranking monotonicity & clash-penalty dominance, Dunbrack `ipSAE2` positive-pair monotonicity, AlphaFold Kinome `pSer`/`pThr` domain exclusivity & 1-indexed bounds, AFDB `v6` IDR docking gate |
| 9 | [`UniversalKnowledgeAndHumanity.lean`](./UniversalKnowledgeAndHumanity.lean) | `UniversalKnowledgeAndHumanity` | **100** | [`UNIVERSAL_KNOWLEDGE_KERNEL_RECEIPT.json`](./UNIVERSAL_KNOWLEDGE_KERNEL_RECEIPT.json) | 27-discipline covenant, sky cooling, Fe-biochar, PAD medicine, Euclidean/Contraponto music, ecoacoustics, 6-pillar de-biasing, WMO `EW4All` dam/flood/water, Agro-CRISPR/Aflatoxin/`NH3`, Civic `MES`/SLM-Tutor, NTD $\Delta\Delta G$/CRISPR, FIPS 203 `ML-KEM`/Shamir, 48V `LiFePO4`/Carnot grids, Climate-Health `WBGT`/Wells–Riley/Water/Ocean, Maternal/Pediatric PPH/NICU/ABO-Rh, Seismic/Wildfire/Tsunami/Levee, Exact-`i128` Frontier Math Certifier (kissing/Hadamard/BB(6)/Golomb), Quantum Materials/BCS/Meissner/DFT/D–T Fusion `Q_eng`/Faraday Battery Ceiling, Fault-Tolerant Quantum QEC/Surface/Magic/Bell-Tsirelson/Holevo/BBBV/Landauer, Open-Science Biostatistics (GRIM/Bayes PPV/Bonferroni/Power/CONSORT/NNT), Astrophysics/Orbital/Peaceful Space Safety (Kepler/Roche/ISCO/Kerr/Tsiolkovsky/OST-1967), Information Theory/DP/Algorithmic AI Fairness (Kraft/Shannon/Nyquist/DPI/Laplace DP/EEOC 4/5ths/Rights) & Transmission Power Grid/Civilian Nuclear/Radiation Safety (Swing RoCoF/N-1/Sub-Prompt/Way–Wigner/H2 LFL/HVL/ICRP-103/IAEA 20% LEU) (plain-English guide in [`HUMAN_READABLE_PROOFS.md`](./HUMAN_READABLE_PROOFS.md)) |
| **Total** | **9 Lake modules** | — | **300** | [`LAKE_BUILD_RECEIPT.json`](./LAKE_BUILD_RECEIPT.json) | **Zero Mathlib · `63` zero-axiom · `0` errors · `0` warnings · `0` `sorry` · `0` custom axioms** |

---

## 3. Clay Millennium Prize Problems (`0/6` Open Solved — Exact Sub-Lemmas & Barriers Verified)

Poincaré's Conjecture is excluded as solved (Grigori Perelman, 2002–2003). For the six open Clay Millennium Problems, **none is solved by Lx8 Labs**. Below are the exact machine-checked finite sub-lemmas, barrier verifications, and original authors used in our Lean `4.34.1` proofs and companion zero-dependency Rust computational labs:

| Problem | Status | Machine-Checked Lean `4.34.1` Theorems (`lean/`) | Exact Blocker Preventing Closure | Foundational Researchers Cited |
| :--- | :--- | :--- | :--- | :--- |
| **1. Riemann Hypothesis** | `OPEN` (`0/6`; Nov 2026 AI+Lean GRH claim under CMI 2+ yr review) | `jensen_deg3_hyperbolic_discriminant_universal`, `riemann_critical_line_and_cayley_unit_circle` | Universal proof for all infinitely many nontrivial zeros of $\zeta(s)$ in $0 < \operatorname{Re}(s) < 1$; CMI requires peer-reviewed journal publication + 2-year scrutiny. | B. Riemann (1859); H. von Mangoldt (1895); G. H. Hardy (1914); J. L. W. V. Jensen (1913); G. Pólya (1927); X.-J. Li (1997); J. B. Keiper (1992); A. Weil (1952); M. Griffin, K. Ono, L. Rolen & D. Zagier (2019); A. Cayley (1846) |
| **2. Birch & Swinnerton-Dyer (BSD)** | `OPEN` (`0/6`; Dec 2026 AI+Lean rank-part claim under CMI 2+ yr review) | `elliptic_congruent_doubling_closure`, `congruent_rank1_nagell_lutz_witnesses`, `bsd_rank4_234446a1_and_hassett_witnesses`, `ym_su2_unitarity_and_bsd_discriminants` | Proof of $\operatorname{ord}_{s=1} L(E,s) = \operatorname{rank} E(\mathbb{Q})$ and leading-term formula for all elliptic curves over $\mathbb{Q}$; Dec 2026 rank-part Lean claim awaits multi-year CMI peer review. | B. J. Birch & H. P. F. Swinnerton-Dyer (1965); T. Nagell (1935); E. Lutz (1937); J. Tate (1975); J. B. Tunnell (1983); B. H. Gross & D. B. Zagier (1986); V. A. Kolyvagin (1988); A. Néron (1965); J. H. Silverman (2009); LMFDB (`37a1`, `389a1`, `5077a1`, `234446a1`) |
| **3. Hodge Conjecture** | `OPEN` (`0/6`; 100% open globally) | `hassett_cubic_fourfold_gram_universal`, `hodge_kahler_k3_cy3_cubic4_euler_and_symmetry`, `hodge_k3_cubic_euler_exact` | Proof that every rational $(p,p)$-class on every smooth projective complex variety is a $\mathbb{Q}$-linear combination of algebraic cycles. | W. V. D. Hodge (1950); E. Kähler (1933); S. Lefschetz (1924); F. Hirzebruch (1956); P. Griffiths (1969); T. Shioda (1979); B. Hassett (2000) |
| **4. Yang–Mills Existence & Mass Gap** | `OPEN` (`0/6`; 100% open globally; BESIII $X(2370)$ glueball 2026) | `su2_quaternion_euler_four_square`, `su3_yang_mills_asymptotic_freedom_and_casimir`, `ym_su2_quaternion_trace_conjugation_invariant`, `ym_os_gram_2x2_and_ns_lamb_zero_work`, `ym_su2_unitarity_and_bsd_discriminants`, `ym_asymptotic_freedom_vs_abelian` | Constructive continuum limit of 4D non-Abelian Yang–Mills on $\mathbb{R}^4$ satisfying Wightman / Osterwalder–Schrader axioms with spectral gap $\Delta > 0$. | C. N. Yang & R. L. Mills (1954); D. J. Gross & F. Wilczek (1973); H. D. Politzer (1973); K. Osterwalder & R. Schrader (1973); K. G. Wilson (1974); M. Creutz (1980); A. D. Kennedy & B. J. Pendleton (1985); L. Euler (1748); BESIII Collaboration (2026) |
| **5. Navier–Stokes 3D Regularity** | `OPEN` (`0/6`; Sep 2026 AI singularity claim under review) | `ns_leray_hopf_viscous_dissipation`, `leray_dissipation_nonpos`, `leray_discrete_energy_strict_decay`, `ym_os_gram_2x2_and_ns_lamb_zero_work`, `tseitin_k4_odd_charge_unsat_and_ns_zero_work` | Global smooth 3D solution (or verified finite-time blow-up) in $\mathbb{R}^3$; Deng–Hani–Ma (2025) settled Hilbert's 6th derivation from hard spheres while 3D regularity remains CMI Active/Open. | C.-L. Navier (1822); G. G. Stokes (1845); H. Lamb (1879); J. Leray (1934); E. Hopf (1951); G. I. Taylor & A. E. Green (1937); J. T. Beale, T. Kato & A. Majda (1984); S. Kida (1985); R. B. Pelz (1997); P. Constantin & C. Fefferman (1993); L. Escauriaza, G. Seregin & V. Šverák (2003); Y. Deng, Z. Hani & X. Ma (2025) |
| **6. P vs NP** | `OPEN` (`0/6`; 100% open globally) | `sumcheck_f17_and_php_witnesses`, `tseitin_k4_odd_charge_unsat_and_ns_zero_work`, `php_4_into_3_no_injection`, `petersen_ramanujan_spectrum_and_girth` | Non-relativizing, non-naturalizing, non-algebrizing super-polynomial lower bound (or polynomial-time SAT algorithm). | S. A. Cook (1971); L. A. Levin (1973); G. S. Tseitin (1968); T. Baker, J. Gill & R. Solovay (1975); A. Haken (1985); A. Urquhart (1987); L. Lund, L. Fortnow, H. Karloff & N. Nisan (1992); A. A. Razborov & S. Rudich (1997); S. Aaronson & A. Wigderson (2009); M. Davis, G. Putnam, G. Logemann & D. Loveland (1962); R. E. Tarjan (1972) |

---

## 4. Additional Open Mathematical & Computability Frontiers Audited

| Frontier | Current Status | Machine-Checked Lean `4.34.1` Theorems | Companion Notes & Researchers |
| :--- | :--- | :--- | :--- |
| **Sphere Packing & 5D Kissing Number ($40 \le k(5) \le 43$)** | `OPEN` in 5D (solved in 4D, 8D, 24D; upper bound tightened $44 \to 43$ via Lean-verified Lasserre-2 SDP in 2026) | `cauchy_schwarz_5d_lagrange_identity`, `d5_root_kissing_40_angle_cert`, `e8_kissing_240_angle_cert`, `leech_24d_kissing_196560_cert` | O. R. Musin (2003/2008, $k(4)=24$); A. M. Odlyzko & N. J. A. Sloane (1979); V. I. Levenshtein (1979); J. Leech (1967); M. Viazovska (2017, $E_8$); H. Cohn, A. Kumar, S. D. Miller, D. Radchenko & M. Viazovska (2017, Leech); Hexagon Math / Lean-verified Lasserre-2 SDP ($k(5) \le 43$, $k(7) \le 132$, 2026); PackingStar matrix-completion RL ($K_r(13)=1146$, 25D–31D & $Fi_{22}$, 2026). |
| **Hadamard Matrix Conjecture & Legendre Pair $\ell = 115$ ($H_{232}$)** | `OPEN` (Hadamard $\ge 2000$ post-Aug 2026; binary Legendre pair $\ell = 115$ open; `14/16` $\mathbb{Z}_{115}^*$ subgroups eliminated) | `flora_box_hadamard_h12_orthogonal_norm`, `paley_hadamard_single_bit_flip_detect` | J. Hadamard (1893); R. E. A. C. Paley (1933); L. Alpöge et al. (2026, settled order 668 and all orders $< 2000$). Companion complete $\mathbb{Z}_{115}^*$ classification (`14/16` subgroups eliminated: `100%` of order $\ge 4$ + `H2_<91>` + all palindromic `H2_<114>` via exhaustive `15,025,065`-leaf palindromic `5`-compression Meet-in-the-Middle in `331 ms` + dual Z3/CP-SAT; only `H2_<24>` [2 palindromic length-5 compressions] and trivial `{1}` remain open). |
| **Busy Beaver Frontier ($BB(6)$ Antihydra)** | `OPEN` ($BB(5)$ proved 2024; 3D Kakeya settled 2025; Erdős #90 disproved 2026) | Bounded Rust big-int trajectory witnesses (separate companion archive) | T. Radó (1962); S. Lin & T. Radó (1965); bbchallenge / Coq $BB(5) = 47{,}176{,}870$ formal proof (2024); H. Wang & J. Zahl (3D Kakeya, 2025); DeepMind `Formal Conjectures` & `Formal Papers` (2026). |

---

## 5. Explicitly Proved No-Go Theorems & Empirical Refutations (Honest Record)

A core principle of Lx8 Labs's Popperian / Mayo severe-testing methodology is publishing **negative results and self-falsifications** with the same visibility as positive theorems:

1. **Quantum Contextuality & No-Cloning No-Go Theorems (Machine-Checked in Lean `4.34.1`):**
   - `chsh_lhv_exhaustive_16` (Bell 1964; Clauser–Horne–Shimony–Holt 1969): exhaustive 16-assignment proof that every local hidden-variable assignment satisfies $|S| \le 2$ (strictly below Tsirelson's $2\sqrt{2}$).
   - `mermin_peres_no_classical_valuation_int` (Mermin 1990; Peres 1990): unconditional contradiction (`False`) showing no non-contextual integer valuation exists for the $3 \times 3$ Magic Square.
   - `wootters_zurek_no_cloning_orthogonality` (Wootters & Zurek 1982; Dieks 1982): integer inner-product obstruction forbidding quantum cloning of non-orthogonal states.
2. **Non-Stationary Forecast Shrinkage Sign-Flip Impossibility (Machine-Checked in Lean `4.34.1`):**
   - `convex_brier_anticorr_reject` & `regime_sign_flip_degrades_trained_shrinkage` (Brier 1950; Murphy 1973; Stein 1956): proves algebraically that pre-shift optimal shrinkage $\lambda_{\mathrm{tr}} = C_{\mathrm{tr}}/E_{\mathrm{tr}} > 0$ is **strictly guaranteed** to worsen Brier score after any regime shift inverting covariance sign ($C_{\mathrm{oos}} < 0$), motivating Herbster–Warmuth Fixed-Share switching (`fixed_share_k_expert_floor_and_lockin_escape`), anytime-valid Ville martingales (`anytime_evalue_null_martingale_exact`), and Gibbs–Candès Adaptive Conformal Inference (`aci_exact_telescoping_conservation`).
3. **Standard Model Electroweak Veltman Non-Cancellation (Machine-Checked in Lean `4.34.1`):**
   - `sm_veltman_ew_noncancellation_exact` (Veltman 1981; PDG 2024): exact integer proof that $3(m_H^2 + 2 m_W^2 + m_Z^2) < 4 m_t^2$, ruling out naive tree-level Veltman quadratic-divergence cancellation at measured electroweak masses.
4. **Orch-OR Quantum-Brain Collapse Timescale Exclusion (Companion Corpus Quantitative Audit):**
   - Penrose–Diósi gravitational self-energy bound (Diósi 1989; Penrose 1996) vs. thermal decoherence excludes microtubule quantum-gravity collapse at physiological brain temperatures by $10^9$–$10^{30}\times$.
5. **External Model Refutations Audited in Companion Physics Corpus:**
   - **Verlinde (2017) Emergent Gravity — Bullet Cluster:** excluded via apparent-dark-matter-tracks-gas offset ($6\sigma$); meanwhile Lx8 Labs **explicitly withdrew** its own earlier $11.91\sigma$ SPARC rotation-curve refutation after an internal audit (2026-10-17) caught a non-Verlinde proxy formula and incomplete error budget.
   - **Kletetschka (2025) 3D-Time Quantitative Claims:** audited and refuted as written (lepton mass ratios match CODATA-2014 transcriptions rather than novel predictions; remaining quantitative predictions fail DESI/GW170817/oscillation bounds).
6. **Lx8 Labs Self-Falsified Internal Physics Sub-Claims (Transparent Self-Audit):**
   - **Scaling Domain-Wall Network:** ruled out by BBN $\Delta N_{\mathrm{eff}}$ ($\times 1.5\times 10^4$) and NANOGrav 15-year bounds ($\times 3.5\times 10^4$); wrong-signed $w_a \ge 0$ vs. DESI preference $w_a < 0$; lattice simulation finds coarsening rather than frozen frustration.
   - **Skrotskii–Mashhoon Far-Field Amplitude Caveat (2026-10-31):** earlier $\sim 35\,\mu\text{rad}$ estimate placed under re-check after Kopeikin & Mashhoon (2002) and Sereno (2005) leading far-field cancellation analysis; qualitative achromaticity vs. $\lambda^2$ plasma Faraday rotation (`casimir_decca_exclusion_and_skrotskii_achromatic`) holds independently.
   - **Epistemic Freeze (`0.5/11` & `0/4` E-ladder):** software engineering and internal algebraic theorems **never** promote physical conjectures (`anti_self_promotion_external_evidence_lock`).

---

## 6. All-Sciences 155 Open-Questions Map (`0/155` Closed Across 15 Disciplines)

In the companion Tupã Science open-questions catalog (`155` canonical open problems across `15` disciplines: Physics `15`, Mathematics `15`, Biology `15`, Philosophy `12`, Chemistry `10`, Astronomy `10`, Neuroscience `10`, Computer Science `10`, Psychology `10`, Geology `8`, Sociology `8`, Economics `8`, Linguistics `8`, Anthropology `8`, History `8`):

- **`0 / 155` are closed.**
- **`6` MEDIUM (active quantitative structural / experimental engagements, awaiting external data):**
  1. **Quantum Gravity (Unified)** — 3-channel $SO(3,1)$ decomposition constraints + companion quantum-gravity adjacency checks (Bose et al. 2017; Marletto & Vedral 2017).
  2. **Quantum Measurement Problem** — `chsh_lhv_exhaustive_16`, `mermin_peres_no_classical_valuation_int`, `wootters_zurek_no_cloning_orthogonality`, and Orch-OR Penrose–Diósi exclusion (Bell 1964; CHSH 1969; Tsirelson 1980; Mermin 1990; Peres 1990; Diósi 1989; Penrose 1996).
  3. **Vacuum Energy Hierarchy ($\rho_\Lambda \sim 10^{-122} M_{\mathrm{Pl}}^4$)** — pure-trace channel-3 isolation audit (Zel'dovich 1967; Weinberg 1989).
  4. **Dark Matter Particle Identity** — Bullet Cluster exclusion of Verlinde 2017 + honest SPARC RAR re-audit (Zwicky 1933; Verlinde 2017; Lelli, McGaugh & Schombert SPARC).
  5. **Dark Energy Nature ($w_0, w_a$)** — `desi_cpl_phantom_crossing_exact`, `friedmann_curvature_sign_classification`, pre-registered for DESI Y3 / Euclid (Planck 2018; DESI 2024/2025; Chevallier–Polarski–Linder 2001).
  6. **Hubble Tension ($H_0$)** — Planck vs. SH0ES quantitative tension audit noting $\sigma_8$ tradeoff (Planck 2018; Riess et al. 2022; TDCOSMO 2025).
- **`8` LOW (bounded structural constraints without derivations):** Hierarchy Problem (`sm_veltman_ew_noncancellation_exact`, `susy_quadratic_cancellation_and_little_hierarchy`), Strong CP Problem (Peccei & Quinn 1977), Neutrino Mass Origin (Type-I seesaw), Matter–Antimatter Asymmetry (Sakharov 1967; Fukugita & Yanagida 1986), Majorana vs. Dirac Neutrinos (Majorana 1937), Axion Existence, Quantum Supremacy Boundary (Shor 1994; Tsirelson 1980), Time's Arrow (Boltzmann 1877; Penrose 1979).
- **`8` SPECULATION (explicitly capped at conjecture):** Origin of Homochirality (Pasteur 1848), Fermi Paradox (Fermi 1950), Free Will (Neuroscience & Philosophy), AGI Possibility (Turing 1950), Consciousness in Computation (Turing 1950; Searle 1980), Mathematical Realism (Gödel; Shapiro), Necessity of Physical Laws (Hume; Bel 1962).
- **`133` OPEN — DOMAIN-ENGAGED / RESEARCHABLE (Zero Disciplines Out-of-Scope under Lx8 Labs Constitution):** No peaceful branch of human curiosity is ever dismissed as `OUT-OF-SCOPE`. Under Lx8 Labs's Zero-Out-Of-Scope Research Constitution (`tev knowledge` / `src/knowledge_domains.rs`), all **5 Classical Areas of Knowledge** (*Mathematics, Natural Sciences, Human Sciences, History, The Arts*) and all **5 Modern Academic Divisions (`27/27` Sub-Disciplines, `0` out-of-scope)** are actively open to verification, bounded modeling, and scholarly research — bounded **only** by:
  1. **Respect for the Universe (Epistemic Honesty):** Exact `PROVEN / CONJECTURE / OPEN_PROBLEM / FALSIFIABLE / SPECULATION` labeling; bounded theorems in `lean/` (Hardy–Weinberg, Fisher, Michaelis–Menten, Kleiber, SIR, Betz, Carnot, Gibbs, Bragg, VCG, Folk Theorem, Shamir, ML-KEM/Kyber, Kraft–McMillan, WHO/ISO/AASHTO/ICAO/ETCS safety envelopes) and domain verifiers in `src/` (`PAD` medicine authentication, Tymoczko *Contraponto* voice-leading & Toussaint Euclidean polyrhythms, `CARE`/Nagoya/Leiden archival diplomatics, SHA-256 pre-registration & envy-free aid) verify exact laws without claiming to close open empirical conjectures (`0/155` closed, `0/6` Clay Millennium solved, `0.5/11` Bipartite freeze).
  2. **Respect for Life & Nature (Peaceful-Only Covenant):** Zero weapons, zero CBRN/dual-use pathogen enhancement, zero violence/crime/coercion, zero environmental or animal-cruelty harm, and zero mass surveillance.
  3. **Rules of Lx8 Labs:** Canonical `Lx8 Labs` attribution (Brazil · Berlin), 100% IP sovereignty (`chinaMainlandProprietaryIpExcluded = true`), `LGPD`/`GDPR` local-first zero-PII privacy, zero dual journal submission during active peer review, and mandatory founder sign-off before external transmission.

---

## 7. Reproducing Every Verification Locally

```bash
# 1. Machine-check all 300 zero-Mathlib Lean 4.34.1 theorems (< 15 s, no Mathlib download)
cd lean && lake build

# 2. Verify zero sorry / admit / custom axioms across all 9 Lean modules
! grep -rnE "\b(sorry|admit|axiom)\b" *.lean

# 3. Run full Rust release suite, 533/533 meta-verifier mutants (30/30 engines), 27-discipline audit, ecoacoustics & 6-lang PWA
cd ..
cargo test --release
cargo run --release -- verify-verifiers
cargo run --release -- audit-knowledge
cargo run --release -- audit-bioacoustics
cargo run --release -- audit-pwa
```
