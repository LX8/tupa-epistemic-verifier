# Tupã Epistemic Verifier (`tupa-epistemic-verifier` · CLI `tev`)

[![Live Browser Verifier](https://img.shields.io/badge/Live_Playground-lx8labs.com%2Fverifier-0ea5e9)](https://lx8labs.com/verifier/) [![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24476043.svg)](https://doi.org/10.5281/zenodo.24476043) [![GitHub Marketplace](https://img.shields.io/badge/Marketplace-Tup%C3%A3%20Epistemic%20Verifier-2ea44f?logo=github)](https://github.com/marketplace/actions/tupa-epistemic-verifier) [![ORCID](https://img.shields.io/badge/ORCID-0009--0009--0139--3700-A6CE39)](https://orcid.org/0009-0009-0139-3700) [![CI](https://github.com/LX8/tupa-epistemic-verifier/actions/workflows/ci.yml/badge.svg)](https://github.com/LX8/tupa-epistemic-verifier/actions/workflows/ci.yml) [![REUSE status](https://img.shields.io/badge/REUSE-3.3%20compliant-2563eb)](./REUSE.toml) [![Code of Conduct](https://img.shields.io/badge/Code_of_Conduct-Contributor_Covenant_2.1-6366f1)](./CODE_OF_CONDUCT.md)

**Read this documentation in Asian & global languages:** **English** · [中文 (Mandarin)](./docs/i18n/README.zh.md) · [हिन्दी (Hindi)](./docs/i18n/README.hi.md) · [Bahasa Indonesia](./docs/i18n/README.id.md) · [日本語 (Japanese)](./docs/i18n/README.ja.md) · [한국어 (Korean)](./docs/i18n/README.ko.md) · [Plain-English Website Guide (EN / PT-BR / DE / 中文 / ES / FR)](https://lx8labs.com/guide/)

```text
╔════════════════════════════════════════════════════════════════════════════════════╗
║       ▄▄█▀▀▀▀              TUPÃ EPISTEMIC VERIFIER (`tev` v0.21.1) · Lx8 Labs      ║
║      ██                    Contraponto × Tupã Science × Uirapuru Verification Loop ║
║       ▀█▄▄  ▄██▀▀          ─────────────────────────────────────────────────────── ║
║        ▄▄██▀  ▀▀█▄         [PASS] 100% Offline · 0 External Crates · Pure std Rust ║
║                  ██        30/30 Self-Tested Engines · 533/533 Fake Cheats Caught  ║
║            ▄▄▄▄█▀▀         300 Lean 4.34.1 Proofs · De-Biased & Peaceful Science   ║
╚════════════════════════════════════════════════════════════════════════════════════╝
```

**A fast, joyful, offline scientific fact-checker, anti-"leanslop" Lean 4 CI referee & zero-Mathlib Lean 4.34.1 theorem package (`tupa-epistemic-verifier`, CLI shorthand `tev`) running in pure Rust & WebAssembly — zero dependencies, zero cloud uploads, zero GPU required (`v0.21.1`, `AGPL-3.0-or-later`).**

> **Live Zero-Upload Website & Discoveries:** Try 20 client-side checks + all 30/30 SSOT engines in your browser at **[lx8labs.com/verifier/](https://lx8labs.com/verifier/)** (short alias `/tev/`) and browse all 12 audited open-science records at **[lx8labs.com/discoveries/](https://lx8labs.com/discoveries/)**.
> **Plain-English Certified Solutions Atlas (165 Solutions · 1,207 Checks · 73 Lean 4 Modules / 864 Zero-Axiom Theorems · 70/70 Live Kernels):** Read every machine-checked proof, exact-integer safety bound, everyday analogy, and honest scientific limit at **[lx8labs.com/solutions/](https://lx8labs.com/solutions/)** — or offline in [`docs/CERTIFIED_SOLUTIONS_ATLAS.md`](./docs/CERTIFIED_SOLUTIONS_ATLAS.md) and zero-CDN interactive [`docs/certified-solutions-atlas.html`](./docs/certified-solutions-atlas.html) (`SHA-256` `a470b10ef80f05ce`, `0/6` Clay Millennium solved, `0/155` open questions closed).
> **Name Disambiguation:** Canonical package name is **`tupa-epistemic-verifier`** (by **Lx8 Labs**); `tev` is strictly a local CLI alias and is **unrelated** to `Tom94/tev` (HDR image viewer), the crates.io `tev` Steam utility, biological TEV protease, or TeV physics.

**Lokale Open-Source-Prüfbank gegen KI-Halluzinationen, Zitationsfälschungen, fehlerhafte Proteinstrukturen und nicht-reproduzierbare Datenanalysen — ohne Cloud-Zwang, ohne GPU und ohne Datenabfluss.**

---

## Why Is This Software Genuinely Good? (In Plain Words)

AI models are wonderful creative partners, yet they can sound 100% confident when a math proof hides a subtle shortcut or a 3D drug molecule has colliding atoms. **`tev`** (`tupa-epistemic-verifier`) acts like an honest, ultra-fast pocket lab scale on your own computer:

1. **Catches AI "Fake Homework" in ~15 ms:** Recursively scans entire Lean 4 repositories (`tev ./my-lean-repo -c Challenge.lean` + reusable GitHub Action [`action.yml`](./action.yml)) for hidden escape hatches (`sorry`, `admit`, `axiom`, `native_decide`, combined `@[inline, implemented_by]`, post-declaration `attribute [implemented_by]`, `@[csimp]`, `@[export]`, `Lean.ofReduceBool`/`ofReduceNat`/`trustCompiler`, `macro_rules`/`addDecl`/`initialize`) that easily fool `grep sorry`, locks solution theorem goalposts against a trusted `Challenge.lean`, and ships a self-contained [`lean/`](./lean/) package by **Lx8 Labs** (`9` standalone modules · **`300` kernel-checked Lean `4.34.1` theorems** compiling in `< 15 s` with `0 sorry`, `0` custom axioms, and `0` Mathlib downloads — explained in plain English in [`lean/HUMAN_READABLE_PROOFS.md`](./lean/HUMAN_READABLE_PROOFS.md), [`lean/RESEARCH_ATTRIBUTIONS.md`](./lean/RESEARCH_ATTRIBUTIONS.md), and [`lean/OPEN_QUESTIONS_AND_SOLUTIONS_CATALOG.md`](./lean/OPEN_QUESTIONS_AND_SOLUTIONS_CATALOG.md)).
2. **Checks AlphaFold 3 (`v3.0.5`), AFDB `v6`, AlphaFold Kinome (Dec 2026), Dunbrack `ipSAE2`, Seismic/Wildfire/Tsunami, Maternal/Pediatric Triage, WHO Air/Water & `ISO 7243 WBGT`, Clean-Energy `48V` Microgrids, Post-Quantum `ML-KEM`/Shamir, NTD Resistance $\Delta\Delta G$, All 27 Knowledge Areas, Bioacoustics, Civil/Water Safety, Agro-CRISPR & Civic/SLM-Tutor 100% Offline:** Audits modern co-folding inputs, summary rankings (`0.8*ipTM + 0.2*pTM + 0.5*disorder - 100*clash`), directional PAE `ipSAE2` interfaces, covalent `bondedAtomPairs`, AFDB `v6` (`>241M` structures), AlphaFold Kinome (`>154M` `pSer`/`pThr` sites), **23 biophysics batteries** (`6/6` DNDi targets), **Seismic, Wildfire, Tsunami & Levee Evacuation Guard** (`tev quake` / `tev wildfire` / `tev tsunami`: `ASCE 7` base-shear `SF >= 1.30`, `Byram` wildfire intensity & `2.5x` firebreak, mobility-debiased tsunami arrival & `FEMA P-646` vertical refuge, `USACE` `0.90 m` levee freeboard & `3f+1` non-suppressible sirens), **Maternal/Neonatal Emergency & Pediatric Triage Guard** (`tev maternal [case.json]`: WHO E-MOTIVE PPH Shock Index + `MgSO4` toxicity, ILCOR/NRP `21%` Golden-Minute/preterm `ROP` `SpO2`/Apgar, WHO pediatric weight-band dual-cap + AAP isotonic `4-2-1` IV fluids, ABO/Rh crossmatch & MST/maternal equity), **Climate-Health Environmental Guard** (`tev climate [env.json]`: WHO 2021 air + Wells–Riley ventilation, `ISO 7243` outdoor `WBGT` + `>= 31 °C` lethal wet-bulb stop-work, WHO zero-`E. coli`/As/Pb/NO3 water & exact ocean `[H+]`/`Omega_arag`), **Clean-Energy Microgrid, `48V LiFePO4`, Shockley–Queisser PV & Carnot Verifier** (`tev grid [microgrid.json]`: `33.7%` SQ PV + cold `V_oc`, `LiFePO4` sub-zero plating lock, Carnot heat-pump/vaccine cold-chain, `N-1` reserve & copper `I^2 R` drop), **Post-Quantum Civic Cryptography** (`tev pqc` / `tev shamir`: NIST FIPS 203 `ML-KEM-512/768/1024` `q=3329` NTT root `17` & LWE `|e|<832` margin + exact `GF(2^31-1)` Shamir `(t,n)` threshold recovery & forgery detection with zero central key escrow), **Neglected-Disease Drug-Resistance $\Delta\Delta G$ & Global-South `CRISPR` Guides** (`tev ntd [assay.json]` + `--export-kit <dir>`), **All 27 Human-Knowledge Disciplines (`0` out-of-scope)** (`tev knowledge` / `tev pad`), **`Uirapuru-Bioacoustics`** (`tev forest`), **6-Pillar Scientific De-Biasing** (`tev bias`), **WMO `EW4All` Civil & Water Safety** (`tev dam`), **Cold-Chain-Free `CRISPR`, Aflatoxin `B1` & Solar Green `NH3`** (`tev agro`), **Civic `MES` Participatory Budgeting, Archival/Creator Sovereignty & UNESCO Offline SLM-Tutor** (`tev civic` / `tev tutor` / `tev archive`), and a **6-Language 8-Tab Offline School/Clinic PWA** (`tev pwa`: `<420 KiB` gzipped `wasm-release`).
3. **Tests *Itself* With 533 Planted Cheats ("Who Checks the Checker?"):** `tev check` (`verify-verifiers`) secretly feeds **`533` adversarial errors and cheats** across all **`30/30` engines** — biomolecular physics (`115`), All 27 Knowledge Areas & Lx8 Covenant (`20`), 6-Pillar Scientific De-Biasing (`18`), 2026 Universe/Biosphere/Health/Reasoning (`18`), Humanity/Environment (`18`), 6-Language 8-Tab Offline PWA (`18`), Next-Gen AlphaFold/Co-Folding (`16`), Civic `MES`/Archival/Creator/SLM-Tutor (`16`), Post-Quantum FIPS 203 `ML-KEM` & Shamir `M31` (`16`), Clean-Energy `48V LiFePO4`/Shockley–Queisser/Carnot Microgrids (`16`), Climate-Health WHO Air/Water, `ISO 7243 WBGT` & Ocean `pH` (`16`), Maternal/Neonatal PPH, NICU, Pediatric Dual-Cap & ABO/Rh (`16`), Seismic/Wildfire/Tsunami/Levee Disaster Resilience (`16`), Exact-`i128` Frontier Math & Solution Certifier (`D_4/D_5/E_8` kissing, Paley Hadamard, `BB(6)` Antihydra 40-step macro, Golomb `G_8`, Ramsey `R(3,3)/R(3,4)`, `16`), Quantum Materials/Superconductivity (`LK-99`/BCS/Meissner), DFT Hull/Phonon/Perovskite, Civilian D-T Fusion Wall-Plug `Q_eng` & Faraday Battery Ceiling (`16`), Fault-Tolerant Quantum Computing (`[[n,k,d]]` Singleton, Below-Threshold Surface Code, Bravyi–Kitaev 15-to-1 Magic State, Bell–Tsirelson, Holevo/BBBV, Lindblad `T2<=2T1` & Landauer, `16`), Open-Science Biostatistics & Reproducibility (GRIM impossible means, Bayes base-rate PPV, Bonferroni p-hacking, 80% Cohen-$d$ power, CONSORT/ITT attrition, Kaplan–Meier monotonicity, CI containment & NNT/ARR honesty, `16`), Astrophysics, Orbital Mechanics & Peaceful Space Safety (Kepler's 3rd Law, Vis-Viva escape, Fluid Roche tidal limit, Habitable Zone, Schwarzschild ISCO, Kerr spin `|a*|<1`, Eddington ceiling, Tsiolkovsky rocket law, FCC/ESA 5-year LEO de-orbit & OST-1967 zero-ASAT, `16`), Information Theory, Differential Privacy & Peaceful AI Safety (Kraft–McMillan prefix codes, Shannon source/capacity ceilings, Nyquist anti-aliasing, DPI, Laplace DP & composition, $k$-anonymity, EEOC 4/5ths fairness, Chouldechova, zero benchmark contamination, ECE calibration & peaceful human-override firewall, `16`), Transmission Power Grid Stability & Civilian Nuclear/Radiation Safety (Swing RoCoF, N-1 contingency, 2nd-law storage, sub-prompt reactivity, Way–Wigner decay heat, containment $\mathrm{H}_2 < 4\%$ LFL, inverse-square & HVL shielding, ICRP-103 `1/20 mSv` & IAEA civilian `<=20%` LEU non-proliferation, `16`), NTD Resistance $\Delta\Delta G$ & `CRISPR` Guide Conservation (`15`), WMO `EW4All` Dam/Flood/Water (`14`), Cold-Chain-Free CRISPR/Aflatoxin/Solar `NH3` (`14`), Clay Millennium statement fidelity (`12`), Lean 4 anti-"leanslop" & Challenge-lock (`12`), rainforest bioacoustics (`12`), FIPS `SHA-256`/citations (`8`), exact-`i128` 6-category findings (`6`), distributed verification mesh (`5`), and public brief epistemic guards (`4`) — proving **100%** detection ($S_{\mathrm{Mayo}} = 1.0000$) in milliseconds before sealing a `SHA-256` receipt.
4. **Zero Dependency Bloat — Built to Last Decades:** `[dependencies]` in `Cargo.toml` is completely empty (`100%` Rust `std`, `0` `unsafe` blocks), compiling natively and to **`82/82` live WebAssembly (`wasm32`) exports** (`<420 KiB` gzipped via `--profile wasm-release`) for browsers — immune to crate/npm supply-chain attacks and dependency rot.
5. **Fun 3-Letter CLI (`tev`), Beginner-Welcoming & Strictly Peaceful:** Auto-detects `.lean` files, Lean folders, `.cif`/`.pdb` molecules, and `.wav` rainforest recordings with no subcommand required, explains every verdict in plain English (`tev why`), and enforces an unbreakable peaceful-only / zero-weapons / life-protecting ethical covenant ([`ETHICS.md`](./ETHICS.md)).

### How Open Discovery, Adversarial Verification & Human-Readable Proofs Work Together

Our open-science verification loop publishes **only universal scientific solutions, open safety checks, and human-readable proofs** — never proprietary company IP (symbolized by the 180°-symmetric **Contraponto** Möbius curves above):

- **1. Open Scientific Discovery:** Formulates falsifiable mathematical, biophysical, climate, clean-energy, and humanitarian hypotheses grounded in peer-reviewed primary literature.
- **2. `tev` (The Adversarial Referee):** Tries to break every theorem, power-grid/nuclear/radiation safety audit, info-theory/DP/fairness/AI-safety audit, orbital/astrophysics/space-safety record, clinical-trial stats/GRIM/Bayes/CONSORT report, quantum QEC/Bell/Landauer claim, superconductor/DFT/fusion/battery claim, `.cif` protein structure, AlphaFold/Boltz-2 bundle, seismic/wildfire/tsunami plan, maternal/pediatric triage case, climate-health record, 48V microgrid, PQC/Shamir vault, NTD resistance assay, rainforest recording, dam/flood stream, CRISPR/grain record, civic budget/tutor lesson, and 27-discipline claim offline with **`533` planted cheats** while locking strict epistemic humility (`0/6` Millennium prizes solved, `0/155` open questions closed, `0.5/11` Bipartite speculation freeze).
- **3. Human-Readable Proof Reporting:** Translates raw W3C RO-Crate `SHA-256` receipts and all **`300` zero-Mathlib Lean `4.34.1` theorems** ([`lean/HUMAN_READABLE_PROOFS.md`](./lean/HUMAN_READABLE_PROOFS.md)) into clear, plain-language explanations anyone can audit offline — with zero proprietary company IP and mandatory human review (`outbound=false`).

> New to verification concepts like *falsifiers* or *mutation testing*? Read our kid-friendly glossary at **[lx8labs.com/guide/](https://lx8labs.com/guide/)**.

## How Is This Different From Lean 4 (and Why Use Both)?

**Both Lean 4 and `tupa-epistemic-verifier` are 100% deterministic** — only the *upstream AI/LLM* (or noisy empirical data) is probabilistic. They solve complementary layers rather than competing:

- **Lean 4** proves *deductive mathematical theorems* (`∀ x, P(x)`) inside a minimal type-theory kernel. `tupa-epistemic-verifier` **uses** Lean 4 directly by shipping [`lean/`](./lean/) (`300/300` zero-Mathlib Lean `4.34.1` theorems across `9` modules, `63` zero-axiom, `0 sorry`, `0` custom axioms).
- **`tupa-epistemic-verifier`** wraps the **trust boundary and real-world verification layer around Lean 4**:
  1. **Audits Lean proofs for hidden cheats** (`sorry`, `admit`, custom `axiom`, `native_decide`, combined `@[inline, implemented_by]`, post-declaration `attribute [implemented_by]`, `@[csimp]`, `@[extern]`, `unsafe`, `Lean.ofReduceBool`/`trustCompiler`, `skipKernelTC`, `MVarId.assign`, `macro_rules`/`addDecl`/`initialize`) and locks **statement fidelity** (`Challenge.lean` signature lock via `audit-lean-project --challenge`, `12/12` Lean + `12/12` CMI mutants);
  2. **Audits empirical scientific files** Lean cannot parse (`.cif`/`.pdb` 3D protein geometry, power-grid/nuclear/radiation safety, info-theory/DP/fairness/AI-safety audits, orbital/astrophysics/space-safety records, clinical-trial GRIM/Bayes/CONSORT summaries, seismic/wildfire/tsunami plans, maternal/pediatric triage cases, FIPS 203 `ML-KEM` & Shamir civic vaults, NTD resistance assays & `CRISPR` guide alignments, `.wav` rainforest ecoacoustics, `EW4All` dam/flood telemetry, `CRISPR`/grain/solar `NH3`, civic `MES` ballots, school-tutor STEM lessons, and `PAD` medicine strips in milliseconds, offline in Rust/Wasm);
  3. **Meta-verifies itself** with **`533/533` adversarial mutants across `30/30` engines** ($S_{\mathrm{Mayo}} = 1.0000$) and seals results into tamper-evident **W3C RO-Crate 1.1 `SHA-256`** (+ `CARE`/Nagoya anti-biopiracy) audit receipts.

See **[docs/TUPA_VS_LEAN4.md](./docs/TUPA_VS_LEAN4.md)** for the full side-by-side comparison table.

---

## Try It in 30 Seconds (`tev`)

Both the short 3-letter **`tev`** binary and full **`tupa-epistemic-verifier`** binary work identically:

**Option A — Install with Homebrew (macOS / Linux):**
```bash
brew tap LX8/tap
brew install tupa-epistemic-verifier
tev why                                         # Contraponto emblem + plain-English tour
tev check                                       # proves 30/30 engines · 533/533 cheats caught
tev manifest                                    # canonical SSOT JSON (30/533/82/300)
tev nuclear                                     # Swing RoCoF, N-1, Sub-Prompt, Way-Wigner & ICRP-103
tev ai                                          # Kraft, Shannon, Nyquist, DP Laplace & EEOC 4/5ths
tev orbit                                       # Kepler 3rd Law, Roche, Kerr/ISCO, Tsiolkovsky & LEO
tev stats                                       # GRIM means, Bayes PPV, Bonferroni, Power & CONSORT
tev quantum                                     # QEC Singleton, Surface, 15-to-1 Magic, Bell & Landauer
tev fusion                                      # BCS/Meissner, DFT hull/phonon, D-T Q_eng & LFP
tev kissing                                     # exact i128 D4/D5/E8, Paley, BB(6), Golomb & Ramsey
tev quake                                       # ASCE 7 Seismic SF, Byram wildfire, tsunami & levee
tev maternal                                    # WHO E-MOTIVE PPH, NICU ROP/Apgar, 4-2-1 IV & ABO/Rh
tev climate                                     # WHO Air/Water, ISO 7243 WBGT heat & ocean pH
tev grid                                        # 48V LiFePO4, Shockley-Queisser PV, Carnot & N-1
tev pqc                                         # NIST FIPS 203 ML-KEM & Shamir 3-of-5 zero-escrow
tev ntd                                         # DNDi Malaria S108N resistance ddG & CRISPR guide
tev civic                                       # Civic MES budgeting, archival/creator seal & SLM tutor
tev agro                                        # cold-chain-free CRISPR, Aflatoxin B1 & solar NH3
tev bias                                        # 6-pillar scientific & clinical de-biasing audit
tev dam                                         # WMO EW4All 3f+1 dam, ACI flood & NRW water guard
tev explain AF-P9WGR1-F1-model_v6.cif           # auto-loads metadata/PAE + 3D drug dossier
```

**Option B — Build & run `tev` from source (only needs Rust — zero external downloads):**
```bash
cargo test --release                            # runs all release unit + CLI integration tests
cargo run --release --bin tev -- why            # Contraponto emblem + plain-English tour
cargo run --release --bin tev -- status         # unified 29-engine & 295-proof dashboard
cargo run --release --bin tev -- check          # proves 29/29 engines · 517/517 cheats caught
cargo run --release --bin tev -- ai             # Kraft, Shannon, Nyquist, DP Laplace & EEOC 4/5ths
cargo run --release --bin tev -- orbit          # Kepler 3rd Law, Roche, Kerr/ISCO, Tsiolkovsky & LEO
cargo run --release --bin tev -- stats          # GRIM means, Bayes PPV, Bonferroni, Power & CONSORT
cargo run --release --bin tev -- quantum        # QEC Singleton, Surface, 15-to-1 Magic, Bell & Landauer
cargo run --release --bin tev -- fusion         # BCS/Meissner, DFT hull/phonon, D-T Q_eng & LFP
cargo run --release --bin tev -- kissing        # exact i128 D4/D5/E8, Paley, BB(6), Golomb & Ramsey
cargo run --release --bin tev -- quake          # ASCE 7 Seismic SF, Byram wildfire, tsunami & levee
cargo run --release --bin tev -- maternal       # PPH Shock Index, NICU ROP/Apgar, 4-2-1 IV & ABO/Rh
cargo run --release --bin tev -- climate        # WHO Air/Water, ISO 7243 WBGT heat & ocean pH
cargo run --release --bin tev -- grid           # 48V LiFePO4, Shockley-Queisser PV, Carnot & N-1
cargo run --release --bin tev -- pqc            # NIST FIPS 203 ML-KEM & Shamir M31 zero-escrow vault
cargo run --release --bin tev -- ntd            # NTD resistance ddG, CRISPR guide & `--export-kit <dir>`
cargo run --release --bin tev -- civic          # Civic MES budget, archival/creator seal & SLM tutor
cargo run --release --bin tev -- knowledge      # all 27 disciplines (0 out-of-scope) + `tev pad <card.json>`
cargo run --release --bin tev -- agro           # cold-chain-free CRISPR, Aflatoxin B1 & solar NH3
cargo run --release --bin tev -- bias           # 6-pillar de-biasing (`tev bias <study.json>`)
cargo run --release --bin tev -- dam            # WMO EW4All 3f+1 dam, ACI flood & NRW water safety
cargo run --release --bin tev -- forest         # rainforest chainsaw, wildfire & NDSI guard
cargo run --release --bin tev -- pwa            # 6-language 8-tab offline PWA + 3D DNDi & Civic/PQC
cargo run --release --bin tev -- af3            # AF3 v3.0.5, AFDB v6, AF-Kinome & ipSAE2 audit
cargo run --release --bin tev -- explain model.cif  # full plain-English biology & 3D pocket dossier
cargo run --release --bin tev -- pulse          # 2026 Universe, Biosphere, Health & AI Logic
cargo run --release --bin tev -- ./lean -j      # auto-detects folder -> recursive Lean 4 audit
cargo run --release --bin tev -- earth          # 18/18 exact-i128 Humanity & Environment proofs
cd lean && lake build                           # checks all 295/295 zero-Mathlib Lean 4.34.1 theorems
```

**Option C — Drop into any GitHub Actions workflow ([GitHub Marketplace](https://github.com/marketplace/actions/tupa-epistemic-verifier)):**
```yaml
- uses: LX8/tupa-epistemic-verifier@v0.21.0
  with:
    mode: audit-lean-project                    # also: audit-alphafold, audit-disaster, audit-maternal, audit-climate, audit-grid, audit-pqc, audit-ntd, audit-civic, audit-agro, audit-ew4all, audit-bias, audit-knowledge, audit-bioacoustics, audit-pwa, audit-assembly, verify-verifiers
    target: ./my-lean-project
    challenge: ./my-lean-project/Challenge.lean
```

---

## What It Checks — At a Glance

| Pillar | What it checks (plain words) | Short `tev` / Canonical CLI commands |
| :--- | :--- | :--- |
| **1. AI Math & Lean 4 Proofs** | Catches "leanslop" proof shortcuts (`sorry`, `admit`, `axiom`, `native_decide`, combined/post-decl `implemented_by`, `@[csimp]`, `@[extern]`, `ofReduceBool`/`trustCompiler`, `macro_rules`/`addDecl`/`initialize`), locks `Challenge.lean` theorem signatures across whole repos, checks `Statement.lean` alignment (`12/12` Lean + `12/12` CMI mutants), independently certifies exact-`i128` kissing (`D_4/D_5/E_8`), Paley Hadamard, `BB(6)` Antihydra 40-step macro, Golomb `G_8` & Ramsey colorings (`16/16` traps), and ships `295/295` zero-Mathlib Lean `4.34.1` theorems across `9` modules in [`lean/`](./lean/) (plain-English guide in [`lean/HUMAN_READABLE_PROOFS.md`](./lean/HUMAN_READABLE_PROOFS.md)). | `tev ./dir -c Challenge.lean`, `tev File.lean`, `tev kissing`, `tev hadamard`, `tev golomb`, `tev stmt`, `tev cmi`, `tev earth`, `tev proofs`, `tev math` (`audit-lean-project`, `audit-math`, `prove-humanity`, `prove-findings`) |
| **2. Meta-Verification, Info/AI Safety, Astrophysics, Biostatistics, Quantum QEC, Fusion/DFT, Disaster, Maternal/Pediatric, Climate-Health, Clean-Grid, PQC, NTDs, De-Biasing, EW4All, Agro & Civic** | Verifies all `29/29` engines against `517/517` adversarial mutants ($S_{\mathrm{Mayo}} = 1.0000$), admits all `27/27` knowledge disciplines (`0` out-of-scope, `20/20` Covenant/PAD/Arts/CARE traps), audits 6-pillar de-biasing (`18/18` traps), 6-language 8-tab offline PWA (`18/18` traps, `<420 KiB` gzip WASM), Information Theory, Differential Privacy & Peaceful AI Safety (Kraft–McMillan, Shannon source/capacity, Nyquist, DPI, Laplace DP & composition, $k$-anonymity, EEOC 4/5ths fairness, Chouldechova, zero contamination, ECE & human-override rights firewall, `16/16` traps), Astrophysics, Orbital Mechanics & Peaceful Space Safety (Kepler's 3rd Law, Vis-Viva, Fluid Roche, Habitable Zone, Schwarzschild ISCO, Kerr Spin, Eddington, Tsiolkovsky & OST-1967 5-Year LEO, `16/16` traps), Open-Science Biostatistics & Reproducibility (GRIM, Bayes base-rate PPV, Bonferroni, Power, CONSORT/ITT, KM, CI & NNT, `16/16` traps), Fault-Tolerant Quantum Computing (`[[n,k,d]]` Singleton, Surface Threshold, Bravyi–Kitaev 15-to-1 Magic State, Bell–Tsirelson, Holevo/BBBV, Lindblad `T2<=2T1` & Landauer, `16/16` traps), Quantum Materials/BCS/Meissner (`LK-99`), DFT hull/phonon, Civilian D-T Fusion `Q_eng` & Faraday battery ceilings (`16/16` traps), Exact-`i128` Frontier Math Certifier (`16/16` traps), Seismic/Wildfire/Tsunami/Levee evacuation (`16/16` traps), Maternal/Neonatal PPH Shock Index, NICU ROP/Apgar, pediatric dual-cap & ABO/Rh (`16/16` traps), Climate-Health WHO air/water, `ISO 7243 WBGT` & ocean `[H+]` (`16/16` traps), Clean-Energy `48V LiFePO4`/Shockley–Queisser/Carnot microgrids (`16/16` traps), Civic `MES`/archival/SLM-Tutor (`16/16` traps), Post-Quantum FIPS 203 `ML-KEM` & Shamir `M31` zero-escrow vaults (`16/16` traps), NTD drug-resistance $\Delta\Delta G$ & Global-South `CRISPR` guides (`15/15` traps + `--export-kit`), WMO `EW4All` dam/flood/water (`14/14` traps), Agro-CRISPR/Aflatoxin/`NH3` (`14/14` traps), and rainforest bioacoustics (`12/12` traps). | `tev why`, `tev status`, `tev check`, `tev ai`, `tev orbit`, `tev stats`, `tev quantum`, `tev fusion`, `tev kissing`, `tev quake`, `tev maternal`, `tev climate`, `tev grid`, `tev pqc`, `tev shamir`, `tev ntd`, `tev civic`, `tev tutor`, `tev archive`, `tev knowledge`, `tev pad`, `tev agro`, `tev bias`, `tev dam`, `tev forest`, `tev pwa`, `tev pulse`, `tev mesh`, `tev brief` |
| **3. AlphaFold Next & 3D Molecules** | Audits AlphaFold 3 (`v3.0.5` inputs, covalent `bondedAtomPairs`, `ranking_score`), Dunbrack `ipSAE`/`ipSAE2` PAE interfaces, AFDB `v6` (`>241M` isoforms & IDR gate), AlphaFold Kinome (`pSer`/`pThr` `ETD@10` & 3D `Mg2+`/`ADP`), `Boltz-2.1`/`OpenFold3`/`IsoDDE` licenses (`16/16` mutants), zero-flag biological & 3D drug-discovery dossiers (`tev explain`), plus `.cif`/`.pdb` chemistry, clashes, H-bonds, pockets, binding, electrostatics, stability, membranes, allostery, and 3D motion (`115/115` mutants). | `tev explain`, `tev af3`, `tev kinome`, `tev model.cif`, `tev info`, `tev chem`, `tev hbond`, `tev plif`, `tev quality`, `tev dyn`, `tev pocket`, `tev ppi`, `tev elec`, `tev stab`, `tev mem`, `tev allo`, `tev anm`, `tev ens` |
| **4. Scoring, Receipts & Speed** | Calibrated probability scoring (`LogSumExp`, Tsallis-$q$), Vovk/CTW compression, Doyle truth maintenance, ISO 7064 ORCID checks, W3C RO-Crate 1.1 `SHA-256` manifests, and lock-free multi-core shard verification (`5.93×` on 6C/12T). | `compress`, `ro-crate`, `audit-shard`, `bench-spatial`, `bench-parallel` |

---

<details>
<summary><strong>All CLI Quickstart Commands (27 commands)</strong></summary>

```bash
cargo test --release
cargo run --release
cargo run --release -- riemann-audit
cargo run --release -- audit-lean-project ./lean --json
cargo run --release -- audit-lean-statement path/to/Statement.lean --json
cargo run --release -- structural-selftest
cargo run --release -- bench-spatial --residues 1863
cargo run --release -- bench-parallel --entries 48 --residues 1024
cargo run --release -- audit-protein path/to/AF-model.cif --ref path/to/pdb-ref.cif --spatial
cargo run --release -- audit-complex path/to/model.cif --ref path/to/ref.cif --ligand 641 --chain A --json
cargo run --release -- audit-interface path/to/multimer.cif --ref path/to/ref.cif --chains A,B --json
cargo run --release -- audit-nucleic path/to/rna_complex.cif --chain P --ref path/to/ref.cif --protein-chain A --json
cargo run --release -- inspect-mmcif path/to/assembly.cif --json
cargo run --release -- audit-assembly path/to/assembly.pdb --ref path/to/ref.pdb --ro-crate ro-crate-metadata.json --json
cargo run --release -- audit-ensemble path/to/2JP1.cif --chain A --json
cargo run --release -- audit-chemistry path/to/3KS3.cif --ro-crate chem-ro-crate.json --json
cargo run --release -- audit-hbond path/to/1UBQ.cif --ro-crate hbond-ro-crate.json --json
cargo run --release -- audit-interactions path/to/6OIM.cif --ligand MOV --ro-crate plif-ro-crate.json --json
cargo run --release -- audit-quality path/to/1UBQ.cif --ro-crate quality-ro-crate.json --json
cargo run --release -- audit-dynamics path/to/4AKE.cif --ro-crate dynamics-ro-crate.json --json
cargo run --release -- audit-pocket path/to/1HSG.cif --ligand MK1 --require-druggable --ro-crate pocket-ro-crate.json --json
cargo run --release -- audit-ppi path/to/1BRS.cif --chains A:D --ro-crate ppi-ro-crate.json --json
cargo run --release -- audit-electrostatics path/to/1LYZ.cif --chain A --ph 7.4 --ro-crate elec-ro-crate.json --json
cargo run --release -- audit-stability path/to/2LZM.cif --chain A --mutation A:L99A,A:K16A --ro-crate stab-ro-crate.json --json
cargo run --release -- audit-membrane path/to/1C3W.cif --require-transmembrane --ro-crate mem-ro-crate.json --json
cargo run --release -- audit-allostery path/to/6OIM.cif --chain A --source A:95 --target A:32 --ro-crate allo-ro-crate.json --json
cargo run --release -- audit-anm path/to/4AKE.cif --chain A --target path/to/1AKE.cif --target-chain A --ro-crate anm-ro-crate.json --json
cargo run --release -- ro-crate path/to/artifact.cif --out ro-crate-metadata.json
cargo run --release -- audit-shard path/to/models.cif --assembly --threads 4 --json
```

</details>

<details>
<summary><strong>Full Scientific Benchmarks, Wave 1–80 Physics Methods & Literature Citations (For Researchers)</strong></summary>

### 1. Lean 4 Anti-"Leanslop", Challenge-Lock & Trust-Boundary Auditing
Strips comments/strings, parses bracketed `@[...]` and post-declaration `attribute [...]` blocks, detects soundness/compiler-trust holes (`sorry`, `admit`, `axiom`, `native_decide`, combined/post-decl `implemented_by`, `@[csimp]`, `@[extern]`, `@[export]`, `unsafe`, `skipKernelTC`, `Lean.ofReduceBool`/`ofReduceNat`/`trustCompiler`) and elaborator bypasses (`MVarId.assign`, `kexactB`, `kcopy`, `macro_rules`, `addDecl`, `addAndCompile`, `initialize`), locks solution theorem signatures recursively against a trusted `Challenge.lean` (`audit-lean-project`), extracts `Statement.lean` custom definitions/imports/SHA-256 for human mathematical alignment review (`lsernau/grh-lean` entry boundary: `4` custom defs extracted in `1.12 ms`, `5/5` `Challenge.lean` theorems locked against `Main.lean` in `14.88 ms`), audits Clay Millennium statement fidelity (`12/12` CMI + `12/12` Lean mutants), checks `lean-toolchain` advisories, and enforces multi-kernel (`leanprover/comparator` + `nanoda`) demarcation.

### 2. Biomolecular & Biophysical Verification Suite (`.cif` / `.pdb` Bit-Identical Parity)
- **3D ANM / pfANM Motion & Conformational Transitions (`audit-anm`, `src/anm.rs`):** Atilgan 2001 / Eyal 2006 $O(N)$ `SpatialVoxelGrid3D` $3N \times 3N$ Hessian & Yang–Song–Jernigan 2009 $r_{ij}^{-2}$ `--pfanm` with cache-contiguous BLAS-2 Householder+QL eigensolver, exact 6 rigid-body zero-mode nullity guard, Brüschweiler 1995 collectivity $\kappa_k$, Eyal $3 \times 3$ thermal ellipsoid anisotropy $A_i$, Hinsen 1998 deformation-energy hinges, and Tama & Sanejouand 2001 Horn-aligned `--target` overlap $\mathrm{CO}(m)$. Verified live on `4AKE↔1AKE` (`7.13 Å` RMSD: `I_1=0.799`, `CO(3)=0.852`, `CO(10)=0.966`, `r=+0.809`, `ρ=+0.840`, hinge `GLY10` `Z=+8.48`), `1GGG↔1WDN` (`CO(10)=0.942` in `4.56 s`), `1OMP↔1ANF` (`CO(10)=0.957`, hinge `TRP230` `Z=+8.00`), and `1UBQ` (`ρ=+0.701` in `155.8 ms`).
- **Allosteric Communication & RIN Small-World Topology (`audit-allostery`, `src/allostery.rs`):** Heavy-atom contact RIN ($d \le 4.5\,\text{\AA}$), Watts–Strogatz 1998 / Atilgan 2004 small-world index $\sigma$, exact Kirchhoff pseudoinverse $\Gamma^+$ `DCCM` & Chennubhotla–Bahar 2007 commute times, Brandes 2001 / del Sol 2006 betweenness hubs ($Z_B \ge 2.0$), and Sethi 2009 $-\ln|C_{ij}|$ pathways. Verified on `6OIM` (`sigma=5.62`, hub `LYS16` `Z=+3.71`), `4AKE` (`sigma=6.29`, hub `ARG119` `Z=+7.45`), `1BE9` (`sigma=4.37` in `94 ms`), and `1UBQ` (`sigma=3.18`).
- **Transmembrane Bilayer Positioning (`audit-membrane`, `src/membrane.rs`):** Ray-escaped $O(N)$ Shrake–Rupley exterior lipid-facing surface, Lomize 2012 $S^2$ normal/thickness $D \in [20, 38]\,\text{\AA}$ optimization minimizing Moon–Fleming 2011 / Hessa 2007 + Wimley–White 1996 $\Delta G_{\text{transfer}}$, Killian–von Heijne 2000 `TRP`/`TYR` belt enrichment, von Heijne 1986 positive-inside rule. Verified on `1C3W` (`D=24.0 Å`, $\Delta G=-25.11\,\text{kcal/mol}$, `225 ms`), `1BL8` (`-40.36 kcal/mol`), `2OMF` (`-18.13 kcal/mol`), and soluble negative controls `1UBQ` (`+6.71`) & `1LYZ` (`+10.79 kcal/mol`, `exit 2` under `--require-transmembrane`).
- **Folding Stability & Alanine Scanning (`audit-stability`, `src/stability.rs`):** 4-term $\Delta\Delta G_{\text{fold}}$ combining Eriksson 1992 cavity + Kellis/Fersht 1988 hydrophobic transfer (Tien 2013 RSA), Guerois/FoldX 2002 steric/disulfide/charge desolvation, Kortemme & Baker 2002 H-bond/salt-bridge networks, and Pace & Scholtz 1998 conformational strain. Verified on `2LZM` (`L99A +3.07`, `F153A +3.26` vs. `K16A -0.37 kcal/mol`, `31 ms`), `1BRS A` (`32 ms`), `1LYZ` (`4` disulfides `22 ms`), and `1UBQ` (`8.6 ms`).
- **Electrostatics, pI, Macrodipole & SAP Developability (`audit-electrostatics`, `src/electrostatics.rs`):** Henderson–Hasselbalch bisection $\mathrm{pI}$, Felder 2007 $SO(3)$-invariant macrodipole, Honig–Nicholls 1995 Debye–Hückel $\Phi$ / Raybould 2019 TAP patches, Chennamsetty 2009 `SAP`. Verified on `1UBQ` (`pI=7.02`, `dev=0.988`, `7.7 ms`), `1LYZ` (`pI=10.87`), `1BRS A`/`D`, `1URN A`, and `1CRN` (`60.4%` hydrophobic flag in `3.1 ms`).
- **Reference-Free PPI Biophysics (`audit-ppi`, `src/ppi.rs`):** Lawrence–Colman 1993 Shape Complementarity $S_c$, Shrake–Rupley $\mathrm{BSA}_{\text{int}}$, Eisenberg–McLachlan 1986 / PDBePISA $\Delta^i G$, Fleming–Rose $\Delta\mathrm{BUNS}_{\text{int}}$, Jones–Thornton gap index. Verified on `1BRS` (`3/3` biological dimers separated from crystal contacts), `1HSG` (`1,816.9 Å²`, `Sc=0.522`), `4HHB`, `1VFB`, and `1UBQ` monomer (`0` interfaces `exit 2`).
- **Blind 3D Pockets & Druggability (`audit-pocket`):** Hendlich 1997 LIGSITE 7-axis PSP enclosure, Connolly voxel grid, SiteMap/Fpocket/DoGSiteScorer $D \in [0,1]$. Verified Rank #1 recovery on `1HSG` (`DCC=0.483 Å`, `D=0.970`), `4TZK` (`D=0.965`), `6OIM` (`D=0.951`), `1CA2` (`D=0.870`), and `1UBQ` (`0` pockets).
- **GNM Dynamics, Quality, H-Bonds, PLIF, Chemistry & Ensembles:** Bahar/Haliloglu 1997 `GNM` & Fiedler $\lambda_2$ (`audit-dynamics`), Plaxco `RCO` / Halle–Lin `WCN` / `pLDDT` (`audit-quality`), Kabsch–Sander DSSP + SASA + `BUNS` (`audit-hbond`), covalent/non-covalent `PLIF` + `BSA` + halogen bonds (`audit-interactions`), MolProbity `Cβ`/`χ1`/disulfides + CheckMyMetal BVS (`audit-chemistry`), IRLS Horn `SO(3)` ensembles (`audit-ensemble`), CASP15–16 `lDDT-PLI`/`BiSyRMSD`/`DockQ v2`/`QS-score`/`lDDT-RNA` + PoseBusters `PB-Valid` (`audit-assembly`, `audit-complex`, `audit-interface`, `audit-nucleic`, `audit-shard`).
- **AlphaFold Next Ecosystem & Live Zero-Flag 3D Biology Dossiers (`tev explain`, `tev af3`, `tev kinome`, `src/alphafold_next.rs`):** Enforces Abramson et al. (*Nature* 2024) / AF3 `v3.0.5` ranking consistency & covalent `bondedAtomPairs`, Dunbrack (2025) `ipSAE` / late-2026 `ipSAE2` directional PAE scoring (`PAE < 10 Å`, ligand `d_0 = 2.0 Å`, rescuing disordered-tail binders `0.214 → 0.703`), Varadi et al. (*NAR* 2024) / EMBL-EBI AFDB `v6` post-June-2026 schema & IDR docking guard, Dec-2026 AlphaFold Kinome (`pSer`/`pThr`-only abstention on `pTyr`, `ETD@10`, `Mg2+`/`ADP` triad, `CC-BY-NC-4.0`), and MIT `Boltz-2` / Apache-2.0 `OpenFold3` vs. closed `IsoDDE` provenance (`16/16` mutants + `8/8` Lean `4.34.1` theorems in `lean/AlphaFoldCofoldingInvariants.lean`). Live zero-flag `tev explain` AFDB `v6` dossiers: **Tuberculosis *M. tuberculosis* InhA (`P9WGR1`, `269` AAs)** in `274.7 ms` (`pLDDT 94.19`, single rigid domain `mean PAE 3.88 Å`, `81.1% < 5 Å`, `ipSAE_min 0.9299`, Rank #1 pocket `1,275.4 Å³` / `D=0.967`, #1 Brandes hub `MET147 Z=+5.62` + `ILE21 Z=+3.79` + `LYS165 Z=+3.35`); **Chagas *Trypanosoma cruzi* Cruzipain (`P25779`, `467` AAs)** in `485.1 ms` (`pLDDT 87.94`, multi-domain flexible-hinge layout `mean PAE 14.99 Å`, `39.0% < 5 Å`, `ipSAE_min 0.9282`, `9/9` druggable pockets, top Brandes hubs `THR347 Z=+7.15`, `GLU344 Z=+6.46`, `THR349 Z=+6.08` pinpointing the exact `337–361` inter-domain linker).
- **Performance & Provenance:** $O(N)$ flat-CSR `SpatialVoxelGrid3D` (`9.1×–16.8×` single-core speedup), lock-free `std::thread::scope` (`5.93×` on 6C/12T), W3C RO-Crate 1.1 + `CARE`/Nagoya anti-biopiracy manifests (`ro-crate`), **`87/87` release tests**, **`533/533` meta-verifier mutants across `30/30` engines (`S_Mayo = 1.0000`)**, **`82/82` WASM C-ABI exports (`408.3 KiB` gzipped)**.

</details>

## Key Scientific References & Primary Literature

Every mathematical rule, scoring formula, and biophysical check in `tev` is anchored to peer-reviewed literature (complete machine-readable bibliographies in [`paper/paper.bib`](./paper/paper.bib), [`lean/research_attributions.bib`](./lean/research_attributions.bib), and [`lean/RESEARCH_ATTRIBUTIONS.md`](./lean/RESEARCH_ATTRIBUTIONS.md)):

| Domain | Primary Literature & Verified Identifiers |
| :--- | :--- |
| **Formal Proofs & Epistemology** | de Moura & Ullrich, *The Lean 4 Theorem Prover* (CADE 28, [10.1007/978-3-030-79876-5\_37](https://doi.org/10.1007/978-3-030-79876-5_37)); Mayo, *Statistical Inference as Severe Testing* (Cambridge Univ. Press 2018, [10.1017/9781107286184](https://doi.org/10.1017/9781107286184)); Doyle, *JTMS* (*Artif. Intell.* 1979, [10.1016/0004-3702(79)90008-0](https://doi.org/10.1016/0004-3702(79)90008-0)); Soiland-Reyes et al., *W3C RO-Crate 1.1* (*Data Science* 2022, [10.3233/DS-210053](https://doi.org/10.3233/DS-210053)). |
| **AlphaFold 3, AFDB v6, `ipSAE` & Open Co-Folding** | Jumper et al., *AlphaFold2* (*Nature* 2021, [10.1038/s41586-021-03819-2](https://doi.org/10.1038/s41586-021-03819-2)); Abramson et al., *AlphaFold 3* (*Nature* 2024, [10.1038/s41586-024-07487-w](https://doi.org/10.1038/s41586-024-07487-w)); Varadi et al., *AlphaFold DB* (*Nucleic Acids Res.* 2024, [10.1093/nar/gkad1011](https://doi.org/10.1093/nar/gkad1011)); Dunbrack, *Rēs ipSAE loquunt* (bioRxiv 2025, [10.1101/2025.02.10.637595](https://doi.org/10.1101/2025.02.10.637595)); Passaro, Corso, Wohlwend et al., *Boltz-2* (bioRxiv 2025, [10.1101/2025.06.14.659707](https://doi.org/10.1101/2025.06.14.659707)). |
| **3D Structure, Docking & Global-Health Targets** | Mariani et al., *lDDT* (*Bioinformatics* 2013, [10.1093/bioinformatics/btt473](https://doi.org/10.1093/bioinformatics/btt473)); Buttenschoen et al., *PoseBusters* (*Chem. Sci.* 2024, [10.1039/D3SC04185A](https://doi.org/10.1039/D3SC04185A)); Mirabello & Wallner, *DockQ v2* (*Bioinformatics* 2024, [10.1093/bioinformatics/btae586](https://doi.org/10.1093/bioinformatics/btae586)); Atılgan et al., *ANM* (*Biophys. J.* 2001, [10.1016/S0006-3495(01)76033-X](https://doi.org/10.1016/S0006-3495(01)76033-X)); Rozwarski et al., *M. tuberculosis InhA–Isoniazid–NADH* (*Science* 1998, [10.1126/science.279.5347.98](https://doi.org/10.1126/science.279.5347.98)). |
| **Scoring, Online Learning & Design** | Brier (*Mon. Weather Rev.* 1950); Gneiting & Raftery (*JASA* 2007); Krogh & Vedelsby (*NeurIPS* 1995); Herbster & Warmuth (*Mach. Learn.* 1998); Ramdas, Grünwald, Vovk & Shafer (*Stat. Sci.* 2023); Gibbs & Candès (*NeurIPS* 2021); Tymoczko, *The Geometry of Musical Chords* (*Science* 2006, [10.1126/science.1126287](https://doi.org/10.1126/science.1126287), visual inspiration for the Contraponto emblem). |

See [docs/USAGE.md](./docs/USAGE.md) for full CLI flags, exit-code semantics, and Rust library API examples, and [paper/paper.md](./paper/paper.md) for the JOSS software manuscript draft.

## License, Legal Scope & Governance

- **FSFE REUSE 3.3 Compliant ([REUSE.toml](./REUSE.toml)):** Executable Rust/WebAssembly code (`src/**`, `Cargo.toml`, `.github/**`) is licensed under **GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`, [LICENSE](./LICENSE))**; the JOSS manuscript (`paper/**`) under `CC-BY-4.0`; documentation under `CC-BY-SA-4.0`; and metadata manifests ([CITATION.cff](./CITATION.cff), [codemeta.json](./codemeta.json)) under `CC0-1.0`.
- **Security, EU CRA & Non-Clinical Boundary:** See [SECURITY.md](./SECURITY.md) (90-day vulnerability disclosure, EU Cyber Resilience Act Recital 18 non-commercial open-source scope, non-clinical / non-MDR-2017/745 disclaimer, GPLv3 §§ 15–16 warranty notice).
- **Five-Layer Ethics Scope:** See [ETHICS.md](./ETHICS.md).
- **Contributing & DCO 1.1:** See [CONTRIBUTING.md](./CONTRIBUTING.md) for zero-dependency std Rust rules, `git commit -s` DCO sign-off, and AI-assisted contribution disclosure.

## Project & Community

- **Plain-English Start-Here Guide & Glossary:** [lx8labs.com/guide/](https://lx8labs.com/guide/)
- **Open Empirical Study Bundles & Preprints:** [lx8-tupa-science.web.app/papers/](https://lx8-tupa-science.web.app/papers/)
- **Lx8 Labs:** [lx8labs.com/research](https://lx8labs.com/research/) · [LinkedIn](https://www.linkedin.com/company/lx8labs) · [YouTube](https://www.youtube.com/@lx8labs)
