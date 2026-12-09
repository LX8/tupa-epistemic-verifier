<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Research Attributions & Cited Authors Registry — Lx8 Labs Lean 4 & Epistemic Verification Suite

**Publisher:** [Lx8 Labs](https://lx8labs.com) (`github.com/LX8`, Berlin, Germany)  
**Primary Author & Maintainer:** Alexei Lemos Cavalcante Ferreira ([ORCID 0009-0009-0139-3700](https://orcid.org/0009-0009-0139-3700))  
**Machine-Readable Bibliography:** [`research_attributions.bib`](./research_attributions.bib) · Companion JOSS Biophysics Bibliography: [`../paper/paper.bib`](../paper/paper.bib)  

> **Attribution Principle:** Every machine-checked theorem in [`lean/`](./), every verifier rule in [`src/`](../src/), and every open-question witness stands on centuries of open mathematics, physics, computer science, statistics, biology, and collaborative experimental work. Below is the complete, verified registry of the researchers, authors, and scientific collaborations whose published theorems, equations, barriers, algorithms, or datasets were directly formalized, referenced, or audited by Lx8 Labs. **No external author listed below endorses Lx8 Labs or bears responsibility for any error in our formalizations.**

---

## 1. Formal Verification, Proof Assistants, Epistemology & Provenance

| Researchers / Authors | Year(s) | Contribution Used | Where Used in `LX8/tupa-epistemic-verifier` |
| :--- | :--- | :--- | :--- |
| **Leonardo de Moura** & **Sebastian Ullrich** (Lean FRO) | 2021–2026 | Lean 4 theorem prover, Lake build system, `omega`/`grind` core kernel | Entire `lean/` Lake package (`192` declarations, Lean `4.34.1`) |
| **Mario Carneiro** & Lean FRO Contributors | 2024–2026 | `lean4lean`, `leanprover/comparator`, independent kernel checking | `src/lib.rs` multi-kernel demarcation (`comparator` + `nanoda`) |
| **Jon Doyle** | 1979 | Justification-Based Truth Maintenance System (JTMS) | `TupaEpistemicCoreInvariants.lean` (`jtms_monotone_retraction_sound`), `src/lib.rs` |
| **Deborah G. Mayo** | 2018 | *Statistical Inference as Severe Testing* ($S_{\mathrm{Mayo}}$ severity principle) | `TupaEpistemicCoreInvariants.lean` (`mayo_severity_strict_monotone`), `SovereignSystemsContainment.lean` (`anti_self_promotion_external_evidence_lock`), `src/meta_verifier.rs` |
| **Glenn W. Brier** | 1950 | Strictly proper Brier probability scoring rule | `HumanityEnvironmentInvariants.lean`, `TupaFamilyCoreInvariants.lean`, `TupaEpistemicCoreInvariants.lean`, `OnlineLearningStatisticalBounds.lean` |
| **Allan H. Murphy** | 1973 | Brier score Reliability–Resolution–Uncertainty decomposition & shrinkage | `TupaEpistemicCoreInvariants.lean` (`brier_jensen_refinement_convexity`), `OnlineLearningStatisticalBounds.lean` (`convex_brier_*`, `regime_sign_flip_*`) |
| **Tilmann Gneiting** & **Adrian E. Raftery** | 2007 | Strictly proper scoring rules & forecast calibration theory | `OnlineLearningStatisticalBounds.lean` (`proper_brier_calibration_excess_risk`, `calibrated_abstention_beats_hallucination`) |
| **Constantino Tsallis** | 1988 | Non-extensive $q$-entropy & bounded Tsallis-$q=2$ proper scoring | `TupaEpistemicCoreInvariants.lean` (`tsallis_q2_strict_properness_exact_int`), `src/lib.rs` |
| **Charles Stein** | 1956 | Shrinkage estimation geometry | `OnlineLearningStatisticalBounds.lean` (`convex_brier_optimal_shrinkage_dominates_both`) |
| **Anders Krogh** & **Jesper Vedelsby** | 1995 | Ensemble ambiguity decomposition | `OnlineLearningStatisticalBounds.lean` (`krogh_vedelsby_ensemble_diversity_exact`) |
| **Volodya Vovk** | 1990 | Aggregating Algorithm / exponential-weight online learning | `TupaEpistemicCoreInvariants.lean` (`vovk_weight_simplex_bounds`), `OnlineLearningStatisticalBounds.lean` |
| **Mark Herbster** & **Manfred K. Warmuth** | 1998 | Fixed-Share algorithm for tracking the best expert under regime shifts | `OnlineLearningStatisticalBounds.lean` (`fixed_share_*`, `ville_adaptive_fixed_share_*`) |
| **Jean Ville** | 1939 | Ville's maximal inequality for nonnegative supermartingales | `OnlineLearningStatisticalBounds.lean` (`anytime_evalue_*`, `ville_adaptive_fixed_share_*`, `ville_boosted_aci_*`) |
| **Glenn Shafer** | 2021 | Testing by betting & e-value foundations | `OnlineLearningStatisticalBounds.lean` (`anytime_evalue_*`) |
| **Peter Grünwald**, **Rianne de Heide** & **Wouter M. Koolen** | 2024 | Safe testing & GRO e-values | `OnlineLearningStatisticalBounds.lean` (`anytime_evalue_alt_squared_shift_drift`) |
| **Aaditya Ramdas**, **Peter Grünwald**, **Volodya Vovk** & **Glenn Shafer** | 2023 | Game-theoretic statistics & safe anytime-valid inference | `OnlineLearningStatisticalBounds.lean` (`anytime_evalue_*`) |
| **Isaac Gibbs** & **Emmanuel J. Candès** | 2021 | Adaptive Conformal Inference (ACI) under distribution shift | `OnlineLearningStatisticalBounds.lean` (`aci_*`, `ville_boosted_aci_*`) |
| **Volodya Vovk**, **Alex Gammerman** & **Glenn Shafer** | 2005 | *Algorithmic Learning in a Random World* (Conformal Prediction) | `OnlineLearningStatisticalBounds.lean` (`aci_*`) |
| **Frans M. J. Willems**, **Yuri M. Shtarkov** & **Tjalling J. Tjalkens** | 1995 | Context-Tree Weighting (CTW) universal coding | `src/lib.rs` (`compress`) |
| **Audun Jøsang** | 2016 | Subjective Logic opinion simplex $(b + d + u = 1)$ | Companion platform runtime guards & opinion simplex verification |
| **Stian Soiland-Reyes**, **Peter Sefton**, **Mercè Crosas**, **Leyla Jael Castro**, **Frederik Coppens**, **José M. Fernández**, **Daniel Garijo**, **Björn Grüning**, **Marco La Rosa**, **Simone Leo** et al. | 2022 | W3C RO-Crate 1.1 research-artifact provenance packaging | `src/lib.rs` (`ro-crate`), `paper/paper.bib` |
| **Sayash Kapoor** & **Arvind Narayanan** | 2023 | Leakage and reproducibility crisis in ML-based science | `paper/paper.md`, `paper/paper.bib`, zero-leakage OOS discipline |

---

## 2. Pure Mathematics, Clay Millennium Frontiers, Combinatorics & Cryptography

| Researchers / Authors | Year(s) | Contribution Used | Where Used |
| :--- | :--- | :--- | :--- |
| **Leonhard Euler** | 1748, 1758 | Euler four-square quaternion identity; polyhedral formula $V - E + F = 2$ | `TupaEpistemicCoreInvariants.lean`, `MillenniumFrontierSublemmas.lean` (`su2_quaternion_euler_four_square`, `fullerene_always_twelve_pentagons`) |
| **Joseph-Louis Lagrange** | 1773 | Lagrange identity & 2D/3D/5D Gram determinant positivity | `TupaEpistemicCoreInvariants.lean`, `SovereignSystemsContainment.lean` |
| **Augustin-Louis Cauchy** & **Hermann Amandus Schwarz** | 1821, 1885 | Cauchy–Schwarz inequality on $\mathbb{Z}^2, \mathbb{Z}^3, \mathbb{Z}^5$ | `TupaEpistemicCoreInvariants.lean` |
| **Carl Friedrich Gauss** | 1801 | Law of Quadratic Reciprocity (*Disquisitiones Arithmeticae*); AGM real period | `MillenniumFrontierSublemmas.lean` (`gauss_quadratic_reciprocity_witnesses`), BSD lab |
| **Évariste Galois** & **Ludwig Sylow** | 1832, 1872 | Simplicity of alternating group $A_5$ via conjugacy classes | `MillenniumFrontierSublemmas.lean` (`a5_simple_by_conjugacy_classes`) |
| **Peter Gustav Lejeune Dirichlet** | 1834 | Pigeonhole principle (*Schubfachprinzip*) | `MillenniumFrontierSublemmas.lean` (`php_4_into_3_no_injection`) |
| **Arthur Cayley** | 1846 | Cayley rational parameterization of the unit circle | `MillenniumFrontierSublemmas.lean` (`riemann_critical_line_and_cayley_unit_circle`) |
| **Bernhard Riemann** | 1859 | Zeta function $\zeta(s)$, functional equation & Riemann Hypothesis (`OPEN`) | `MillenniumFrontierSublemmas.lean`, `src/lib.rs` (`riemann-audit`) |
| **Hans von Mangoldt**, **G. H. Hardy**, **Jørgen Pedersen Gram** | 1895–1914 | Explicit prime formula, Hardy $Z(t)$ function, Gram points | Companion Riemann lab & `audit-cmi-statement` |
| **Johan L. W. V. Jensen** & **George Pólya** | 1913, 1927 | Jensen polynomials & hyperbolicity equivalence to RH | `MillenniumFrontierSublemmas.lean` (`jensen_deg3_hyperbolic_discriminant_universal`) |
| **André Weil**, **Jerry B. Keiper**, **Xian-Jin Li** | 1952–1997 | Weil positivity & Keiper–Li criterion for RH | Companion Riemann lab |
| **Michael Griffin**, **Ken Ono**, **Larry Rolen** & **Don Zagier** | 2019 | Jensen polynomials for Riemann $\xi(s)$ (PNAS) | `MillenniumFrontierSublemmas.lean` (`jensen_deg3_hyperbolic_discriminant_universal`) |
| **Bryan J. Birch** & **Peter Swinnerton-Dyer** | 1965 | Birch and Swinnerton-Dyer Conjecture (`OPEN`) | `MillenniumFrontierSublemmas.lean` (`elliptic_congruent_doubling_closure`, `bsd_rank4_234446a1_and_hassett_witnesses`) |
| **Trygve Nagell** & **Élisabeth Lutz** | 1935, 1937 | Nagell–Lutz torsion theorem on elliptic curves | `MillenniumFrontierSublemmas.lean` (`congruent_rank1_nagell_lutz_witnesses`) |
| **John Tate**, **André Néron**, **Jerrold B. Tunnell**, **Benedict H. Gross**, **Don B. Zagier**, **Victor A. Kolyvagin**, **Joseph H. Silverman**, **LMFDB Collaboration** | 1965–2026 | Canonical height pairings, congruent-number theorem, Gross–Zagier–Kolyvagin ranks 0–1, curve databases (`37a1`, `389a1`, `5077a1`, `234446a1`) | `MillenniumFrontierSublemmas.lean` (`ym_su2_unitarity_and_bsd_discriminants`, `bsd_rank4_234446a1_and_hassett_witnesses`) |
| **W. V. D. Hodge**, **Erich Kähler**, **Solomon Lefschetz**, **Friedrich Hirzebruch**, **Phillip Griffiths**, **Tetsuji Shioda**, **Brendan Hassett** | 1924–2000 | Hodge Conjecture (`OPEN`), Kähler geometry, Fermat Hodge ranks, Hassett cubic-fourfold Noether–Lefschetz divisors | `TupaFamilyCoreInvariants.lean`, `MillenniumFrontierSublemmas.lean` (`hassett_cubic_fourfold_gram_universal`, `hodge_kahler_k3_cy3_cubic4_euler_and_symmetry`) |
| **Claude-Louis Navier**, **George Gabriel Stokes**, **Horace Lamb**, **Jean Leray**, **Eberhard Hopf**, **G. I. Taylor & A. E. Green**, **J. T. Beale, T. Kato & A. Majda**, **Shigeo Kida**, **Richard B. Pelz**, **Peter Constantin & Charles Fefferman**, **Luis Escauriaza, Gregory Seregin & Vladimír Šverák** | 1822–2003 | 3D Navier–Stokes regularity (`OPEN`), Leray–Hopf energy dissipation, Lamb zero-work, BKM/Constantin–Fefferman/ESS diagnostics | `TupaFamilyCoreInvariants.lean`, `TupaEpistemicCoreInvariants.lean`, `MillenniumFrontierSublemmas.lean` (`ns_leray_hopf_viscous_dissipation`, `ym_os_gram_2x2_and_ns_lamb_zero_work`) |
| **Grigori Perelman** | 2002–2003 | Proof of the Poincaré Conjecture & Geometrization (excluded from open 6/7 count) | `src/lib.rs` (`cmi-fidelity-selftest`) |
| **Stephen A. Cook**, **Leonid A. Levin**, **Grigori S. Tseitin**, **Theodore Baker, John Gill & Robert Solovay**, **Armin Haken**, **Alasdair Urquhart**, **Carsten Lund, Lance Fortnow, Howard Karloff & Noam Nisan**, **Alexander A. Razborov & Steven Rudich**, **Scott Aaronson & Avi Wigderson**, **Martin Davis, Hilary Putnam, George Logemann & Donald Loveland**, **Robert E. Tarjan** | 1962–2009 | P vs NP (`OPEN`), Cook–Levin NP-completeness, Tseitin/PHP resolution lower bounds, relativization / natural-proofs / algebrization barriers, sum-check protocol, DPLL & 2-SAT | `MillenniumFrontierSublemmas.lean` (`sumcheck_f17_and_php_witnesses`, `tseitin_k4_odd_charge_unsat_and_ns_zero_work`, `php_4_into_3_no_injection`) |
| **Julius Petersen**, **Alexander Lubotzky, Ralph Phillips & Peter Sarnak**, **Miroslav Fiedler** | 1898–1988 | Petersen graph, Ramanujan expanders, Fiedler algebraic connectivity $\lambda_2$ | `MillenniumFrontierSublemmas.lean` (`petersen_ramanujan_spectrum_and_girth`), `src/structural.rs` |
| **John Leech**, **Andrew M. Odlyzko & Neil J. A. Sloane**, **Vladimir I. Levenshtein**, **Oleg R. Musin**, **Maryna Viazovska**, **Henry Cohn, Abhinav Kumar, Stephen D. Miller, Danylo Radchenko & Maryna Viazovska** | 1967–2017 | Sphere packing & kissing numbers in 4D ($24$), 5D ($40 \le k(5) \le 44$ `OPEN`), 8D ($E_8$, $240$), and 24D (Leech, $196{,}560$) | `TupaEpistemicCoreInvariants.lean` (`d5_root_kissing_40_angle_cert`), `MillenniumFrontierSublemmas.lean` (`e8_kissing_240_angle_cert`, `leech_24d_kissing_196560_cert`) |
| **Jacques Hadamard**, **Raymond E. A. C. Paley**, **Levent Alpöge et al.** | 1893–2026 | Hadamard matrices, Paley Type-I construction, post-2026 open orders $\ge 2000$ (after order 668 settled) | `HumanityEnvironmentInvariants.lean` (`flora_box_hadamard_h12_orthogonal_norm`), `TupaEpistemicCoreInvariants.lean` (`paley_hadamard_single_bit_flip_detect`) |
| **Tibor Radó**, **Shen Lin**, **bbchallenge / Coq $BB(5)$ Contributors** | 1962–2024 | Busy Beaver function ($BB(1..5)$ proved; $BB(6)$ Antihydra `OPEN`) | Companion combinatorics & computability lab |
| **Ronald L. Rivest, Adi Shamir & Leonard Adleman** | 1978 | RSA public-key cryptosystem | `MillenniumFrontierSublemmas.lean` (`rsa143_bezout_and_all_143_residues_roundtrip`) |
| **Adi Shamir** | 1979 | Threshold $(t,n)$ polynomial secret sharing | `OnlineLearningStatisticalBounds.lean` (`shamir_3of5_f17_lagrange_and_forgery_detection`) |
| **Oded Regev**, **Roberto Avanzi, Joppe Bos, Léo Ducas, Eike Kiltz, Tancrède Lepoint, Vadim Lyubashevsky, John M. Schanck, Peter Schwabe, Gregor Seiler & Damien Stehlé** | 2005–2024 | Learning With Errors (LWE) & CRYSTALS-Kyber / NIST FIPS 203 (ML-KEM, $q = 3329$) | `MillenniumFrontierSublemmas.lean` (`pq_lwe_kyber_decryption_margin`) |
| **Claude E. Shannon**, **Leon G. Kraft** & **Brockway McMillan** | 1948–1956 | Source coding & Kraft–McMillan prefix-free code inequality | `MillenniumFrontierSublemmas.lean` (`kraft_mcmillan_prefix_code_and_mutant`) |

---

## 3. Quantum Foundations, Particle Physics, Relativity, Astrophysics & Cosmology

| Researchers / Authors | Year(s) | Contribution Used | Where Used |
| :--- | :--- | :--- | :--- |
| **John S. Bell**, **John F. Clauser, Michael A. Horne, Abner Shimony & Richard A. Holt**, **Boris S. Tsirelson** | 1964–1980 | Bell/CHSH local hidden-variable ceiling $|S| \le 2$ & Tsirelson quantum bound $2\sqrt{2}$ | `TupaFamilyCoreInvariants.lean` (`chsh_lhv_exhaustive_16`) |
| **N. David Mermin** & **Asher Peres** | 1990 | Mermin–Peres $3\times 3$ Magic Square state-independent contextuality proof | `OpenQuestionsPhysicsAndNature.lean` (`mermin_peres_no_classical_valuation_int`) |
| **William K. Wootters & Wojciech H. Zurek**, **Dennis Dieks** | 1982 | Quantum no-cloning theorem | `OpenQuestionsPhysicsAndNature.lean` (`wootters_zurek_no_cloning_orthogonality`) |
| **Andrew M. Steane**, **A. Robert Calderbank & Peter W. Shor**, **Raymond Laflamme et al.**, **Emanuel Knill & Raymond Laflamme** | 1996–1997 | Steane `[[7,1,3]]` CSS code, `[[5,1,3]]` Laflamme code, quantum Singleton bound | `OpenQuestionsPhysicsAndNature.lean` (`steane_css_and_logical_algebra`, `qec_singleton_bound_and_laflamme_saturation`) |
| **William Kingdon Clifford** & **Wolfgang Pauli** | 1878, 1927 | Pauli spin matrices & Clifford algebra $(\mathbf{v}\cdot\boldsymbol{\sigma})^2 = \|\mathbf{v}\|^2 I_2$ | `OpenQuestionsPhysicsAndNature.lean` (`pauli_clifford_vector_square_norm`) |
| **Chen-Ning Yang & Robert L. Mills**, **David J. Gross & Frank Wilczek**, **H. David Politzer**, **Konrad Osterwalder & Robert Schrader**, **Kenneth G. Wilson**, **Michael Creutz**, **A. D. Kennedy & B. J. Pendleton** | 1954–1985 | Non-Abelian gauge theory, QCD asymptotic freedom, OS reflection positivity, lattice gauge heatbath | `TupaFamilyCoreInvariants.lean`, `MillenniumFrontierSublemmas.lean` |
| **Stephen L. Adler**, **John S. Bell & Roman Jackiw**, **Claude Bouchiat, John Iliopoulos & Philippe Meyer**, **Gerard 't Hooft** | 1969–1976 | Standard Model chiral gauge anomaly cancellation & $B - L$ symmetry | `TupaFamilyCoreInvariants.lean`, `OpenQuestionsPhysicsAndNature.lean` (`sm_gauge_anomaly_cancellation_exact`, `standard_model_b_minus_l_conservation_and_mutant`) |
| **Martinus J. G. Veltman**, **Dario Buttazzo, Giuseppe Degrassi, Pier Paolo Giardino, Gian F. Giudice, Filippo Sala, Alberto Salvio & Alessandro Strumia**, **Particle Data Group (PDG)** | 1981–2024 | Veltman electroweak quadratic-divergence sum rule & Higgs vacuum metastability | `OpenQuestionsPhysicsAndNature.lean` (`sm_veltman_ew_noncancellation_exact`, `susy_quadratic_cancellation_and_little_hierarchy`, `ew_vacuum_metastability_threshold_monotone`) |
| **Roberto D. Peccei & Helen R. Quinn**, **Andrei D. Sakharov**, **Masataka Fukugita & Tsutomu Yanagida**, **Ettore Majorana** | 1937–1986 | Strong CP axion, Sakharov baryogenesis conditions, leptogenesis, Majorana fermions | Companion open-questions particle-symmetry audit |
| **Hendrik A. Lorentz**, **Albert Einstein**, **Hermann Minkowski**, **Karl Schwarzschild**, **Alexander Friedmann**, **Arthur S. Eddington**, **Johannes Kepler**, **Pierre-Simon Laplace** | 1619–1926 | Special/General Relativity, Minkowski invariance, Schwarzschild photon sphere, Friedmann curvature, Eddington limit, Kepler/Laplace resonance | `OpenQuestionsPhysicsAndNature.lean` (`lorentz_boost_*`, `schwarzschild_*`, `friedmann_*`, `eddington_*`, `kepler_*`) |
| **Roy P. Kerr**, **Demetrios Christodoulou**, **Remo Ruffini**, **Stephen W. Hawking**, **Jacob D. Bekenstein**, **Roger Penrose**, **Lajos Diósi**, **Don N. Page**, **Geoffrey Penington**, **Ahmed Almheiri, Netta Engelhardt, Donald Marolf & Henry Maxfield** | 1963–2020 | Kerr mass-area formula, Hawking area theorem, cosmic censorship, Page curve & island rule, Penrose–Diósi decoherence bound | `OpenQuestionsPhysicsAndNature.lean` (`christodoulou_ruffini_kerr_mass_formula`, `hawking_area_ceiling_and_cosmic_censorship`), companion `Lx8Equilibrium.lean` |
| **Lluís Bel**, **George F. R. Ellis**, **Roy Maartens & Bruce A. Bassett**, **L. Filipe O. Costa & José Natário**, **G. V. Skrotskii**, **Bahram Mashhoon**, **Sergei M. Kopeikin**, **Mauro Sereno**, **David B. Malament**, **Richard Schoen & Shing-Tung Yau**, **Edward Witten**, **Hermann Bondi** | 1957–2012 | Bel tidal decomposition, gravitoelectromagnetism, Skrotskii–Mashhoon polarization rotation & far-field cancellation audit, conformal null structure, positive energy | `OpenQuestionsPhysicsAndNature.lean` (`casimir_decca_exclusion_and_skrotskii_achromatic`), companion `BipartiteTheorems.lean` |
| **Ricardo S. Decca et al.**, **Clifford M. Will**, **T. A. Wagner et al. (Eöt-Wash)**, **J. G. Williams, S. G. Turyshev & D. H. Boggs**, **Pierre Touboul et al. (MICROSCOPE)**, **P. Asenbaum et al.**, **T. Bothwell et al.**, **Thibault Damour & John F. Donoghue**, **Sougato Bose et al.**, **Chiara Marletto & Vlatko Vedral** | 2007–2024 | Casimir/Yukawa fifth-force bounds, WEP & clock-redshift constraints, BMV gravitationally induced entanglement | `OpenQuestionsPhysicsAndNature.lean`, companion WEP & QG-adjacency audits |
| **LIGO / Virgo / KAGRA Collaborations** (`GW150914`, `GW170817`, `GW250114`), **Event Horizon Telescope Collaboration**, **Planck Collaboration**, **DESI Collaboration**, **Adam G. Riess et al. (SH0ES)**, **ACT Collaboration**, **DES Collaboration**, **TDCOSMO Collaboration**, **CERN CLOUD / LHCb / ALPHA / ATLAS / CMS Collaborations**, **Fermilab Muon $g-2$ Collaboration** | 2016–2026 | Empirical astrophysical, cosmological, and CERN particle/aerosol benchmarks | `TupaFamilyCoreInvariants.lean` (`desi_cpl_phantom_crossing_exact`), `OpenQuestionsPhysicsAndNature.lean`, companion corpus |

---

## 4. Chemistry, Thermodynamics, Climate, Earth, Biology & Structural Biophysics

| Researchers / Authors | Year(s) | Contribution Used | Where Used |
| :--- | :--- | :--- | :--- |
| **J. Willard Gibbs**, **William H. Bragg & William L. Bragg**, **Harold W. Kroto, J. R. Heath, S. C. O'Brien, R. F. Curl & R. E. Smalley**, **Alan L. Mackay** | 1876–1985 | Gibbs free energy, Bragg diffraction, $C_{60}$ fullerene pentagon count, Mackay icosahedron | `TupaFamilyCoreInvariants.lean`, `MillenniumFrontierSublemmas.lean`, `OpenQuestionsPhysicsAndNature.lean` |
| **Sadi Carnot**, **Émile Clapeyron**, **Rudolf Clausius**, **Josef Stefan & Ludwig Boltzmann**, **Gustav Kirchhoff**, **Henry Darcy**, **Albert Betz**, **Frederick W. Lanchester**, **Nikolai Joukowsky**, **William Shockley & Hans-Joachim Queisser**, **Sean Twomey**, **Mikhail Budyko**, **William D. Sellers** | 1824–1977 | Carnot monotonicity, Clausius–Clapeyron moisture amplification, Stefan–Boltzmann $T^4$, Kirchhoff nodal conservation, Darcy flow, Betz $16/27$ ceiling, Shockley–Queisser limit, Budyko–Sellers Snowball Earth | `HumanityEnvironmentInvariants.lean`, `TupaFamilyCoreInvariants.lean`, `OpenQuestionsPhysicsAndNature.lean` |
| **G. H. Hardy**, **Wilhelm Weinberg**, **Sten Wahlund**, **Ronald A. Fisher**, **Manfred Eigen**, **Leonor Michaelis & Maud L. Menten**, **G. E. Briggs & J. B. S. Haldane**, **Max Kleiber**, **Geoffrey B. West, James H. Brown & Brian J. Enquist**, **Alan L. Hodgkin & Andrew F. Huxley** | 1908–1997 | Hardy–Weinberg & Wahlund identities, Fisher variance theorem, Eigen error threshold, Michaelis–Menten enzyme kinetics, Kleiber $3/4$ law, membrane ion homeostasis | `TupaFamilyCoreInvariants.lean`, `OpenQuestionsPhysicsAndNature.lean` |
| **William O. Kermack & Anderson G. McKendrick**, **Edward H. Simpson**, **Raymond L. Lindeman**, **George M. Byram**, **C. P. Yaglou & D. Minard**, **Joan A. Kleypas et al.**, **Christopher A. Lipinski et al.** | 1927–2001 | SIR compartmental conservation & herd immunity, Simpson biodiversity index, Lindeman 10% trophic law, Byram wildfire intensity, WBGT heat index, aragonite saturation, Lipinski Rule of 5 | `HumanityEnvironmentInvariants.lean`, `OpenQuestionsPhysicsAndNature.lean` |
| **Stuart A. Kauffman, Wim Hordijk & Mike Steel**, **Yoshiki Kuramoto**, **Tsuneji Rikitake** | 1958–2015 | Autocatalytic RAF sets, Kuramoto neural synchrony, Rikitake chaotic geodynamo | Companion `openq-life-and-mind` lab |
| **Valerio Mariani, Marco Biasini, Alessandro Barbato & Torsten Schwede**, **John Jumper et al. (AlphaFold2)**, **Josh Abramson et al. (AlphaFold3)**, **Martin Buttenschoen, Garrett M. Morris & Charlotte M. Deane (PoseBusters)**, **Sankar Basu, Claudio Mirabello & Björn Wallner (DockQ v2)**, **Berthold K. P. Horn**, **Yang Zhang & Jeffrey Skolnick (TM-score)**, **Richard A. Engh & Robert Huber**, **Christopher J. Williams, Simon C. Lovell, Jane S. Richardson & David C. Richardson (MolProbity)**, **Wolfgang Kabsch & Christian Sander (DSSP)**, **A. Shrake & J. A. Rupley**, **Ivet Bahar, Turkan Haliloglu, Ali Rana Atılgan, Eran Eyal, Robert L. Jernigan**, **Gunnar von Heijne**, **Andrei & Mikhail Lomize (OPM/PPM)**, **Tanja Kortemme & David Baker**, **Raphael Guerois, Jens Erik Nielsen & Luis Serrano (FoldX)**, **Duncan J. Watts & Steven H. Strogatz**, **Ulrik Brandes**, **Sebastian Salentin & Michael Schroeder (PLIP)**, **DNDi (Drugs for Neglected Diseases initiative)** | 1973–2025 | Complete 3D biomolecular verification suite (see [`../paper/paper.bib`](../paper/paper.bib) for all 59 biophysics citations) | `src/structural.rs`, `src/anm.rs`, `src/allostery.rs`, `src/membrane.rs`, `src/stability.rs`, `src/electrostatics.rs`, `src/ppi.rs`, `HumanityEnvironmentInvariants.lean` |
| **WHO**, **IPCC**, **NOAA Coral Reef Watch**, **FAO**, **ICRP**, **ISO (7243 / 17665)**, **ASCE 7 / Eurocode 8**, **FEMA P-646**, **AASHTO LRFD**, **IEEE 1547**, **Prabha Kundur**, **AABB**, **ICAO Annex 6**, **UL 9540A / IEC 62619**, **FAA / EASA**, **UNISIG / ERA (ETCS)**, **ASHRAE 170**, **RTCA (TCAS II)** | 1959–2025 | Public-health, environmental, civil, power-grid, medical, rail, and aviation safety standards formalized as exact arithmetic envelopes | `OpenQuestionsPhysicsAndNature.lean` |

---

## 5. Economics, Game Theory, Social Systems, Distributed Computing & AI Systems

| Researchers / Authors | Year(s) | Contribution Used | Where Used |
| :--- | :--- | :--- | :--- |
| **John von Neumann**, **John F. Nash Jr.**, **James W. Friedman**, **Robert Axelrod** | 1928–1984 | Minimax saddle equilibrium, Nash equilibrium, Folk Theorem / Grim-Trigger reciprocity | `TupaFamilyCoreInvariants.lean`, `OnlineLearningStatisticalBounds.lean` |
| **William Vickrey**, **Edward H. Clarke**, **Theodore Groves**, **Duncan K. Foley**, **Hal R. Varian**, **Kenneth J. Arrow** | 1951–1974 | VCG second-price truthfulness, proportional envy-free fair division, Arrow impossibility audit | `OnlineLearningStatisticalBounds.lean`, companion social-choice lab |
| **Peter Turchin**, **Richard M. Goodwin** | 1967, 2003 | Structural-Demographic secular cycles & Goodwin macroeconomic cycle invariant | Companion social/economics lab |
| **Leslie Lamport, Robert Shostak & Marshall Pease**, **Miguel Castro & Barbara Liskov** | 1982, 1999 | Byzantine Fault Tolerance ($n \ge 3f + 1$) & PBFT quorum overlap | `HumanityEnvironmentInvariants.lean`, `TupaFamilyCoreInvariants.lean`, `SovereignSystemsContainment.lean` |
| **Gordon V. Cormack, Charles L. A. Clarke & Stefan Buettcher** | 2009 | Reciprocal Rank Fusion (RRF, $k = 60$) | `SovereignSystemsContainment.lean` (`rrf_rank_strict_monotonicity`) |
| **Yaniv Leviathan, Matan Kalman & Yossi Matias**, **Charlie Chen et al.** | 2023 | Lossless speculative decoding speedup condition | `SovereignSystemsContainment.lean` (`speculative_decoding_speedup_monotone`) |
| **Lianmin Zheng et al. (SGLang)**, **Georgi Gerganov (ggml / GGUF)** | 2023–2024 | RadixAttention prefix caching & GGUF v2/v3 tensor header invariants | `SovereignSystemsContainment.lean` |
| **Aleksandr M. Lyapunov** | 1892 | Lyapunov stability & basin contraction | `SovereignSystemsContainment.lean` (`lyapunov_basin_strict_contraction`) |
| **Nick Bostrom**, **Tom Everitt et al.** | 2014–2016 | Wireheading & frozen-evaluator containment framing | `SovereignSystemsContainment.lean` (`rsi_containment_non_self_modifying_fail_closed`) |
| **IETF** (RFC 1918, RFC 2104, RFC 3927) | 1996–2005 | Private/link-local SSRF IPv4 ranges & HMAC authentication replay windows | `SovereignSystemsContainment.lean` |

---

## 6. Lx8 Labs Authorship & AI-Assisted Formalization Disclosure

- **Original Architecture, Formalization, Verification & Publication:** **Alexei Lemos Cavalcante Ferreira** ([ORCID 0009-0009-0139-3700](https://orcid.org/0009-0009-0139-3700)), **Lx8 Labs** (Berlin, Germany · [lx8labs.com](https://lx8labs.com)).
- **AI Assistance Disclosure (per [`CONTRIBUTING.md`](../CONTRIBUTING.md)):** AI coding and formalization assistants were used during proof drafting, docstring curation, and test scaffolding. Every theorem in `lean/` is independently machine-checked by the deterministic official **Lean `4.34.1` kernel** (`lake build`, `0` `sorry`, `0` custom axioms), and the compiled Rust/WebAssembly verifier contains zero generative-AI dependencies.
