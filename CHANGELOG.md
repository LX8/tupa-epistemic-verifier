<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Changelog

All notable changes to `tupa-epistemic-verifier` are documented in this file.
The project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html), FSFE [REUSE 3.3](https://reuse.software/), and Mayo severe-testing power $S_{\mathrm{Mayo}} = 1.0000$ across planted negative-control mutants.

## [0.13.0] — 2026-12-02

### Added
- **Modular Protein Electrostatics, pI, 3D Macrodipole & SAP Developability Auditor (`src/electrostatics.rs`, CLI `audit-electrostatics`):**
  - Disulfide-aware Henderson–Hasselbalch titration curve $Q(\mathrm{pH})$ and exact 64-step bisection isoelectric point ($\mathrm{pI}$), excluding disulfide-bonded `CYS SG--SG` from free-thiol ionization.
  - **Felder et al. (2007)** $SO(3)$-invariant 3D center-of-mass macrodipole moment ($\boldsymbol{\mu}$ in Debye, `10.1093/nar/gkm307`), catching neutral-net-charge hemispheric bipolar charge segregation.
  - **Honig & Nicholls (1995)** screened Debye–Hückel electrostatic surface potential $\Phi(\mathbf{x})$ ($k_B T / e$, $\ell_B = 7.135\,\text{\AA}$, $I = 150\,\mathrm{mM}$) on exact $O(N)$ `SpatialVoxelGrid3D` Shrake–Rupley Connolly surface dots, plus **Raybould et al. (2019)** TAP positive/negative electrostatic patch fractions (`10.1126/science.7761829`, `10.1073/pnas.1810576116`).
  - **Chennamsetty et al. (2009)** / **Black & Mould (1991)** Spatial Aggregation Propensity (`SAP`, $R = 5.0\,\text{\AA}$) and hydrophobic core-inversion guard (`10.1073/pnas.0904191106`, `10.1016/0003-2697(91)90045-U`).
  - **Battery #19 (`95/95` severe-testing mutants killed, $S_{\mathrm{Mayo}} = 1.0000$)** and **17th live WebAssembly C-ABI export** (`wasm_protein_developability_score`, `wasm_verifier_version_hex() = 0x000D_0000`).
  - Live RCSB PDB validation (`100%` `.cif`/`.pdb` bit-parity): Ubiquitin `1UBQ` (`pI=7.02`, `max_SAP=0.402` at `VAL70`, `dev=0.988`), Lysozyme `1LYZ` (`4` disulfides, `pI=10.87`, `Q=+7.83e`, `dev=0.984`), Barnase `1BRS A` (`pI=9.16`) vs. Barstar `1BRS D` (`pI=4.45`), U1A `1URN A` (`pI=10.34`, `dipole=329.3 D`, `+patch=234 Å²`), and water-insoluble Crambin `1CRN` (`60.4%` hydrophobic surface, `core_inv=+0.101`, fail-closed exit `2`).

## [0.12.0] — 2026-12-02

### Added
- **Modular Reference-Free Protein–Protein Interface Biophysics Auditor (`src/ppi.rs`, CLI `audit-ppi`):** Zero-dependency verifier for multimeric assemblies and *de novo* designed binders requiring no crystal reference:
  - Heavy-atom Connolly solvent-excluded contact-surface **Lawrence & Colman (1993) Shape Complementarity ($S_c$)** with smooth Blinn/Grant–Pickup molecular-skin gradient normals and $O(N)$ `SpatialVoxelGrid3D` acceleration.
  - Exact single-pass $O(N_{\text{iface}})$ Shrake–Rupley interface Buried Surface Area ($\mathrm{BSA}_{\text{int}}$) and **Eisenberg & McLachlan (1986) / PDBePISA Krissinel & Henrick (2007)** solvation free energy ($\Delta^i G_{\text{solv}}$, $\Delta^i G_{\text{total}}$ with H-bond & salt-bridge enthalpy compensation).
  - **Fleming & Rose (2005)** newly buried unsatisfied polar atom detector ($\Delta\mathrm{BUNS}_{\text{int}}$), Barlow–Thornton inter-chain salt bridges, catalytic dyad-aware like-charge repulsion guard, and **Jones & Thornton (1996)** $1.0\,\text{\AA}$ interstitial gap volume / gap index ($V_{\text{gap}} / \mathrm{BSA}_{\text{int}}$).
  - **Battery #18 (`90/90` severe-testing mutants killed, $S_{\mathrm{Mayo}} = 1.0000$)** and **16th live WebAssembly C-ABI export** (`wasm_ppi_interface_plausibility_score`, `wasm_verifier_version_hex() = 0x000C_0000`).
  - Live blind RCSB PDB validation with 100% `.cif`/`.pdb` bit-parity across `1BRS` (Barnase–Barstar), `1HSG` (HIV-1 Protease homodimer), `4HHB` (Deoxyhemoglobin tetramer), `1VFB` (D1.3 Antibody–Lysozyme), and `1UBQ` (monomer negative control).

## [0.11.0] — 2026-12-02
- Cache-vectorized BLAS-2 Householder+QL eigensolver + $O(N)$ `SpatialVoxelGrid3D` Kirchhoff contact construction (`audit-dynamics`) and ligand-free 3D binding-pocket, hollow-core void, and druggability auditor (`audit-pocket`, Hendlich 1997 / Fpocket 2009 / SiteMap 2009 / DoGSiteScorer 2012; `85/85` mutants, `15/15` WASM).

## [0.5.1] — 2026-12-01

### Added
- **Wave 66 (Zero-Dependency Legacy PDB v3.3 Auto-Parser & Multi-Model Conformational Ensemble Auditor):**
  - Pure-`std` `is_legacy_pdb_format`, `pdb_to_mmcif_normalized`, and zero-allocation `ensure_mmcif` (`Cow<'_, str>`) wired transparently into all 10 structural entry points (`inspect-mmcif`, `audit-protein`, `audit-ligand`, `audit-complex`, `audit-interface`, `audit-nucleic`, `audit-assembly`, `audit-ensemble`) so every command seamlessly accepts both `.cif` and legacy fixed-column `.pdb` v3.3 files (including `MODEL`/`ENDMDL`, `ATOM`/`HETATM`, prime nucleic atoms, and element inference). Verified live on legacy RCSB `4TZK.pdb` (`1/1` protein + `2/2` `NAD`/`641` PB-Valid + `0.00` heavy-atom clashscore across `2,061` atoms in `98.2 ms`).
  - Multi-model conformational ensemble verifier (`parse_ensemble_backbones`, `audit_conformational_ensemble`, CLI `audit-ensemble`) supporting NMR, MD, Boltz-2, and AlphaFold3 ensembles: all-vs-all Horn (1987) $SO(3)$ pairwise RMSD & medoid selection, 3-iteration IRLS core-weighted Horn $SO(3)$ alignment (`w_i = 1/(1+(d_i/2)^2)`), per-residue `RMSF` (`rigid_core < 1.5 Å` vs. `flexible_IDR > 3.0 Å`), generative AI mode-collapse detection (`max_pairwise_rmsd < 0.10 Å`), per-frame physical hygiene, and dual-state metamorphic fold-switch recall (`--ref-a` / `--ref-b`) + optional fail-closed `--ro-crate` emission. Verified live with exact `.cif`/`.pdb` parity on 20-model NMR Human XCL1 `2JP1` (`medoid=model_9`, `mean_pair_RMSD=3.162 Å`, `mean_RMSF=1.527 Å`, `max_RMSF=9.261 Å`, `75.0%` rigid core, `20.0%` flexible IDR, `20/20` clean in `92.0 ms`).
  - **Live WebAssembly Export #9 (`wasm_ensemble_rmsf_class`):** Upgraded `wasm_verifier_version_hex` → `0x0005_0100`, `wasm_structural_severe_testing_selftest(0)` → `55` (`11` batteries × `5` mutants, $S_{\mathrm{Mayo}} = 1.0000$, `495 KB` release `.wasm`), and `31/31` unit & CLI integration tests (`-D warnings`).

## [0.5.0] — 2026-12-01

### Added
- **Lean 4 Statement-Surface Auditor (`audit-lean-statement` — `d50c139`, `3293b70`):** Extracts custom definitions, `noncomputable` declarations, imports, axioms, and SHA-256 digests from trusted `Statement.lean` files while failing closed on non-Mathlib imports, hidden axioms, or `sorry`/`admit` loopholes and locking semantic faithfulness to `STATIC_CLEAN_PENDING_HUMAN_STATEMENT_ALIGNMENT` (empirical `1.42 ms` audit of `anthropics/formal-math/vp-vnp/Statement.lean`).
- **Wave 58 (EuroHPC WP1 — `54ec798`):** Flat CSR `SpatialVoxelGrid3D` + `SoaCoords3D` Structure-of-Arrays coordinate layout, 13-offset half-shell cell traversal, and $O(N)$ `HashMap` diagonal-voting sequence alignment (`16.80×` single-core `lDDT-Cα` speedup at `N = 2,500` with `0.00e0` bit-parity vs. brute force) + `bench-spatial` CLI & `--spatial` flag.
- **Wave 59 (EuroHPC WP2 — `f92bd62`):** Zero-copy `split_mmcif_datablocks` concatenated shard splitter + pure-`std` lock-free work-stealing (`std::thread::scope` + `AtomicUsize`) parallel batch & shard verifiers (`audit_protein_batch_parallel`, `audit_mmcif_shard_stream_parallel`; `5.93×` on 6C/12T = `8,858 pairs/s`, `98.8%` physical-core efficiency, `0.00e0` diff; deterministic `wasm32` fallback) + `bench-parallel` & `audit-shard` CLI subcommands.
- **Wave 60 (CASP16 / OpenStructure / PoseBusters — `d994333`):** Pure-`std` Horn (1987) `SO(3)` unit-quaternion superposition (`4×4` cyclic Jacobi eigensolver, guaranteed $\det R = +1.0$, closing mirror-enantiomer blindspots), multi-seed iteratively refined Zhang & Skolnick (2004) `TM-score`, OpenStructure CASP15–16 `lDDT-PLI` ($R_0 = 6.0\text{ \AA}$) + pocket-aligned ligand `RMSD`, and PoseBusters (Buttenschoen et al., *Chem. Sci.* 2024) `PB-Valid` physical checks (`0.75×` Bondi VdW clashes, covalent bond bounds, `3×3` Jacobi $\le 0.25\text{ \AA}$ ring planarity) + `audit-complex` CLI subcommand.
- **Wave 61 (Cordero 2008 Covalent Topology, Raw-mmCIF Ring Perception & Symmetry-Corrected `BiSyRMSD`):** Named `HETATM` parser (`label_atom_id` alignment across shuffled AlphaFold3/Boltz-2/PDB atom orders), Cordero et al. (2008) single-bond covalent-radius bond-graph inference and dimensionless bond-order chordless 5/6-ring detection wired into both `audit-complex` and `audit-ligand` (eliminating false-positive internal VdW clashes on real RCSB PDB complexes such as `4TZK` ligands `641`/`NAD` while automatically catching warped aromatic rings and crushed covalent bonds on raw `.cif` files without manual topology input), and element-typed bounded graph-automorphism symmetry correction (`BiSyRMSD` + symmetry-aware `lDDT-PLI`: forgives 180°-rotated benzene while catching 180°-flipped pyridine).
- **Wave 62 (CAPRI/`DockQ v2` + `QS-score` Multi-Chain Interface Auditing & `--json` CI Receipts — `3da9b60`):** Multi-chain heavy-atom mmCIF parser (`list_mmcif_polymer_chains`, `parse_mmcif_chain_heavy_residues`), exact Basu & Wallner (2016) / Mirabello & Wallner (2024) `DockQ v2` (`fnat`, `fnonnat`, `iRMSD`, receptor-superposed `LRMSD` via Horn `SO(3)` `det R = +1.0`, CAPRI quality tiers, automatic homodimer `(A,B)/(B,A)` chain-swap resolution), Bertoni et al. (2017) `QS-score` (`CB`/`CA` `<= 12.0 Å` piecewise Gaussian weights), inter-chain steric clash guard (`< 2.0 Å`), `audit-interface` CLI subcommand (verified live on real RCSB PDB `2HHB` Hemoglobin α:β `55/55` contacts & `2QKE` KaiB `65/65` contacts), and machine-readable `--json` (`tupa.audit-receipt.v1`) output across `structural-selftest`, `audit-protein`, `audit-ligand`, `audit-complex`, `audit-interface`, and `audit-shard`.
- **Wave 63 (RNA/DNA Nucleic-Acid `lDDT-RNA` / Watson–Crick `cWW` / Protein–NA `lDDT-PNI` & W3C RO-Crate 1.1 Emitter — `90e8b93`):** Pure-`std` RNA/DNA mmCIF parser (`list_mmcif_nucleic_chains`, `parse_mmcif_nucleic_chain`), phosphodiester `O3'–P` continuity & intra-chain `C3'`/`P` clash auditing, Leontis & Westhof (2001) canonical `cWW` Watson–Crick base-pair detection (`C1'–C1'` `[8.5, 12.5] Å`, `N9–N1` `[5.5, 10.5] Å`), CASP15 superposition-free `lDDT-RNA` (`R_0 = 30.0 Å`, Kretsch et al. 2023) + Horn `SO(3)` `C3'` `TM-score` & `WC F1`, Protein–Nucleic-Acid `lDDT-PNI` (`R_0 = 6.0 Å`, `fnat`, `< 2.0 Å` clashes) — verified live on real RCSB PDB `1EHZ` (Yeast tRNA^Phe, `19/19` `cWW` pairs) & `1URN` (U1A protein–RNA complex, `lDDT-PNI = 1.0000`, `27/27` contacts, `0` clashes) — plus fail-closed W3C RO-Crate 1.1 JSON-LD emitter (`ro-crate` CLI + `build_ro_crate_metadata_json`).
- **Wave 64 (Universal Zero-Flag Multi-Entity Macromolecular Assembly Auditor — `12f4c92`):** Pure-`std` mmCIF entity discovery (`inspect_mmcif_entities`, `inspect-mmcif` CLI) and single-pass multi-entity assembly verification (`audit_macromolecular_assembly`, `audit-assembly` CLI) automatically auditing every protein polymer chain, interacting PPI dimer (`DockQ v2` + `QS-score`), RNA/DNA chain (`lDDT-RNA`, `C3' TM-score`, `cWW` pairs), protein–nucleic interface (`lDDT-PNI`), and non-solvent `HETATM` ligand (filtering `HOH`/`SO4`/`EDO`/`GOL`/buffers while preserving cofactors and organometallics like `NAD`/`HEM` under Cordero 2008 topology + PoseBusters `PB-Valid` + `lDDT-PLI`/`BiSyRMSD`) with fail-closed receipts — verified live zero-flag on real RCSB PDB `4TZK` (`1` protein + `2/2` ligands `NAD`/`641`), `2HHB` (`4` proteins + `5/5` PPI dimers + `4/4` `HEM` heme cofactors), and `1URN` (`3` proteins + `3/3` PPI + `3` RNA chains + `3/3` PNI interfaces).
- **Wave 65 (Engh–Huber 1991 Backbone Geometry, Peptide $\omega$ Planarity, $O(N)$ Heavy-Atom Clashscore & Parallel Multi-Entity Assembly Shard Verifier):** Exact IUPAC peptide $\omega$ torsion (`CA–C–N–CA`) classifier distinguishing canonical `trans` (`|ω| > 150°`), biologically allowed `cis-PRO`, unphysical `cis-nonPRO`, and severely `twisted` (`30° ≤ |ω| ≤ 150°`) peptide bonds plus Engh & Huber (1991) covalent backbone bounds (`N–Cα = 1.458 Å`, `Cα–C = 1.525 Å`, `C–N = 1.329 Å`, verified live on RCSB `4TZK`: `trans=267`, `0` outliers, `max_dev=0.028 Å`), $O(N)$ `SpatialVoxelGrid3D` all-heavy-atom `MolProbity`-style clashscore (`audit_mmcif_heavy_atom_clashscore`), lock-free multi-core universal assembly shard verifier (`audit_mmcif_assembly_shard_parallel`, CLI `audit-shard --assembly`, verified live across concatenated RCSB `4TZK`+`2HHB`+`1URN` in `258.4 ms` with `0.00` clashscore), and automatic fail-closed `--ro-crate <path>` W3C RO-Crate 1.1 emission on `audit-assembly` and `audit-shard --assembly`.
- **Live WebAssembly C-ABI Exports (`525ac22`):** Eight `#[no_mangle] pub extern "C"` WASM exports (`wasm_verifier_version_hex`, `wasm_structural_severe_testing_selftest`, `wasm_tm_score_d0`, `wasm_dockq_score`, `wasm_wc_c1_distance_ok`, `wasm_peptide_omega_class`, `wasm_logsumexp_ce_two_class_bits`, `wasm_tsallis_two_class_bits`) verified live inside `WebAssembly.instantiate` (`447 KB` release `.wasm`, `50/50` mutants).
- **End-to-End CLI Integration Suite (`525ac22`):** `tests/cli_integration.rs` verifying `--help`, `structural-selftest` (`50/50` mutants killed, $S_{\mathrm{Mayo}} = 1.0000$, text + `--json`), `bench-spatial`, `bench-parallel`, `audit-ligand`, `audit-complex`, `audit-interface`, `audit-nucleic`, `inspect-mmcif`, `audit-assembly` (`--ro-crate` + clashscore pass `--json` + fail-closed `exit 2`), `ro-crate` (valid W3C RO-Crate 1.1 + invalid ORCID fail-closed `exit 2`), and `audit-shard` (chain mode + de-novo `--assembly` parallel shard pass/quarantine).
- **CI Hardening & Changelog:** Upgraded `.github/workflows/ci.yml` to compile `wasm32-unknown-unknown --release --lib`, execute all 8 WASM exports in Node.js `WebAssembly.instantiate` (including fail-closed sabotage check and `50/50` selftest parity), and smoke-test `bench-spatial` and `bench-parallel`.

### Changed
- Unified CLI version banners via `env!("CARGO_PKG_VERSION")` and upgraded default self-check to run all 10 biomolecular/HPC/CAPRI/nucleic-acid/assembly/omega batteries (`50/50` mutants).
- Updated `Cargo.toml`, `CITATION.cff`, `codemeta.json`, `REUSE.toml`, `README.md`, `docs/USAGE.md`, `paper/paper.md`, and `paper/paper.bib` (with Crossref-verified DOIs for Horn 1987, Engh & Huber 1991, Leontis & Westhof 2001, Zhang & Skolnick 2004, Cordero et al. 2008, Basu & Wallner 2016, Bertoni et al. 2017, Williams et al. 2018, Kretsch et al. 2023, Robin et al. 2023, Buttenschoen et al. 2024, and Mirabello & Wallner 2024) to `0.5.0`.

## [0.4.0] — 2026-11-27

### Added
- Zero-dependency mmCIF `_atom_site` backbone & `HETATM` ligand parsers, IUPAC $(\phi, \psi)$ dihedrals, covalent $\mathrm{C}_\alpha$ continuity & steric clash audits, superposition-free Mariani (2013) `lDDT-Cα` vs. `pLDDT` calibration, Grant–Pickup Gaussian 3D shape Tanimoto, Coulombic ESP Hodgkin/Tanimoto, directional 3D pharmacophore overlap, and $SO(3)$-invariant signed tetrahedral chirality guards (`audit-protein`, `audit-ligand`, `structural-selftest`).
- FSFE REUSE 3.3 compliance (`REUSE.toml`, `LICENSES/`), `codemeta.json`, `SECURITY.md`, `ETHICS.md`, DCO 1.1, pure-Rust manifest parity verifier (`74a81b8`), and JOSS paper + Inara `draft-pdf.yml` workflow (`bd31b04`).

## [0.3.0] — 2026-11-20

### Added
- Lean 4 formal-proof trust-boundary auditor (`audit-lean`, `riemann-audit`) with comment-aware static scanning (`sorry`, `native_decide`, `axiom`, `kexactB`, `MVarId.assign`) and `zeta23` (`arXiv:2608.13637v2`) vs. pending RH/GRH demarcation (`1d2c59d`).
- Archived Zenodo software DOI `10.5281/zenodo.24476044`, `CITATION.cff`, and `CONTRIBUTING.md`.

## [0.2.0] — 2026-11-20

### Added
- Universal 5-order Vovk/CTW stream compressor CLI (`compress`) with FIPS 180-4 SHA-256 provenance digest and synthetic DOI/arXiv hallucination blocker (`c050770`).

## [0.1.0] — 2026-11-20

### Added
- Initial clean-room zero-dependency `GPL-3.0-or-later` Rust release (`1b14006`): LogSumExp calibrated cross-entropy, bounded Tsallis $q$-proper scoring, $\sqrt{\mathrm{JSD}}$ and Fisher–Rao metrics, Doyle JTMS grounded retraction, and ISO 7064 ORCID check-digit verification.
