<!--
SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com>
SPDX-License-Identifier: CC-BY-SA-4.0
-->

# Changelog

All notable changes to `tupa-epistemic-verifier` are documented in this file.
The project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html), FSFE [REUSE 3.3](https://reuse.software/), and Mayo severe-testing power $S_{\mathrm{Mayo}} = 1.0000$ across planted negative-control mutants.

## [0.5.0] — 2026-11-30

### Added
- **Wave 58 (EuroHPC WP1 — `54ec798`):** Flat CSR `SpatialVoxelGrid3D` + `SoaCoords3D` Structure-of-Arrays coordinate layout, 13-offset half-shell cell traversal, and $O(N)$ `HashMap` diagonal-voting sequence alignment (`16.80×` single-core `lDDT-Cα` speedup at `N = 2,500` with `0.00e0` bit-parity vs. brute force) + `bench-spatial` CLI & `--spatial` flag.
- **Wave 59 (EuroHPC WP2 — `f92bd62`):** Zero-copy `split_mmcif_datablocks` concatenated shard splitter + pure-`std` lock-free work-stealing (`std::thread::scope` + `AtomicUsize`) parallel batch & shard verifiers (`audit_protein_batch_parallel`, `audit_mmcif_shard_stream_parallel`; `5.93×` on 6C/12T = `8,858 pairs/s`, `98.8%` physical-core efficiency, `0.00e0` diff; deterministic `wasm32` fallback) + `bench-parallel` & `audit-shard` CLI subcommands.
- **Wave 60 (CASP16 / OpenStructure / PoseBusters — `d994333`):** Pure-`std` Horn (1987) `SO(3)` unit-quaternion superposition (`4×4` cyclic Jacobi eigensolver, guaranteed $\det R = +1.0$, closing mirror-enantiomer blindspots), multi-seed iteratively refined Zhang & Skolnick (2004) `TM-score`, OpenStructure CASP15–16 `lDDT-PLI` ($R_0 = 6.0\text{ \AA}$) + pocket-aligned ligand `RMSD`, and PoseBusters (Buttenschoen et al., *Chem. Sci.* 2024) `PB-Valid` physical checks (`0.75×` Bondi VdW clashes, covalent bond bounds, `3×3` Jacobi $\le 0.25\text{ \AA}$ ring planarity) + `audit-complex` CLI subcommand.
- **Wave 61 (Cordero 2008 Covalent Topology, Raw-mmCIF Ring Perception & Symmetry-Corrected `BiSyRMSD`):** Named `HETATM` parser (`label_atom_id` alignment across shuffled AlphaFold3/Boltz-2/PDB atom orders), Cordero et al. (2008) single-bond covalent-radius bond-graph inference and dimensionless bond-order chordless 5/6-ring detection wired into both `audit-complex` and `audit-ligand` (eliminating false-positive internal VdW clashes on real RCSB PDB complexes such as `4TZK` ligands `641`/`NAD` while automatically catching warped aromatic rings and crushed covalent bonds on raw `.cif` files without manual topology input), and element-typed bounded graph-automorphism symmetry correction (`BiSyRMSD` + symmetry-aware `lDDT-PLI`: forgives 180°-rotated benzene while catching 180°-flipped pyridine).
- **Wave 62 (CAPRI/`DockQ v2` + `QS-score` Multi-Chain Interface Auditing & `--json` CI Receipts — `3da9b60`):** Multi-chain heavy-atom mmCIF parser (`list_mmcif_polymer_chains`, `parse_mmcif_chain_heavy_residues`), exact Basu & Wallner (2016) / Mirabello & Wallner (2024) `DockQ v2` (`fnat`, `fnonnat`, `iRMSD`, receptor-superposed `LRMSD` via Horn `SO(3)` `det R = +1.0`, CAPRI quality tiers, automatic homodimer `(A,B)/(B,A)` chain-swap resolution), Bertoni et al. (2017) `QS-score` (`CB`/`CA` `<= 12.0 Å` piecewise Gaussian weights), inter-chain steric clash guard (`< 2.0 Å`), `audit-interface` CLI subcommand (verified live on real RCSB PDB `2HHB` Hemoglobin α:β `55/55` contacts & `2QKE` KaiB `65/65` contacts), and machine-readable `--json` (`tupa.audit-receipt.v1`) output across `structural-selftest`, `audit-protein`, `audit-ligand`, `audit-complex`, `audit-interface`, and `audit-shard`.
- **Wave 63 (RNA/DNA Nucleic-Acid `lDDT-RNA` / Watson–Crick `cWW` / Protein–NA `lDDT-PNI` & W3C RO-Crate 1.1 Emitter — `90e8b93`):** Pure-`std` RNA/DNA mmCIF parser (`list_mmcif_nucleic_chains`, `parse_mmcif_nucleic_chain`), phosphodiester `O3'–P` continuity & intra-chain `C3'`/`P` clash auditing, Leontis & Westhof (2001) canonical `cWW` Watson–Crick base-pair detection (`C1'–C1'` `[8.5, 12.5] Å`, `N9–N1` `[5.5, 10.5] Å`), CASP15 superposition-free `lDDT-RNA` (`R_0 = 30.0 Å`, Kretsch et al. 2023) + Horn `SO(3)` `C3'` `TM-score` & `WC F1`, Protein–Nucleic-Acid `lDDT-PNI` (`R_0 = 6.0 Å`, `fnat`, `< 2.0 Å` clashes) — verified live on real RCSB PDB `1EHZ` (Yeast tRNA^Phe, `19/19` `cWW` pairs) & `1URN` (U1A protein–RNA complex, `lDDT-PNI = 1.0000`, `27/27` contacts, `0` clashes) — plus fail-closed W3C RO-Crate 1.1 JSON-LD emitter (`ro-crate` CLI + `build_ro_crate_metadata_json`).
- **Wave 64 (Universal Zero-Flag Multi-Entity Macromolecular Assembly Auditor):** Pure-`std` mmCIF entity discovery (`inspect_mmcif_entities`, `inspect-mmcif` CLI) and single-pass multi-entity assembly verification (`audit_macromolecular_assembly`, `audit-assembly` CLI) automatically auditing every protein polymer chain, interacting PPI dimer (`DockQ v2` + `QS-score`), RNA/DNA chain (`lDDT-RNA`, `C3' TM-score`, `cWW` pairs), protein–nucleic interface (`lDDT-PNI`), and non-solvent `HETATM` ligand (filtering `HOH`/`SO4`/`EDO`/`GOL`/buffers while preserving cofactors and organometallics like `NAD`/`HEM` under Cordero 2008 topology + PoseBusters `PB-Valid` + `lDDT-PLI`/`BiSyRMSD`) with fail-closed receipts — verified live zero-flag on real RCSB PDB `4TZK` (`1` protein + `2/2` ligands `NAD`/`641`), `2HHB` (`4` proteins + `5/5` PPI dimers + `4/4` `HEM` heme cofactors), and `1URN` (`3` proteins + `3/3` PPI + `3` RNA chains + `3/3` PNI interfaces).
- **Live WebAssembly C-ABI Exports (`525ac22`):** Seven `#[no_mangle] pub extern "C"` WASM exports (`wasm_verifier_version_hex`, `wasm_structural_severe_testing_selftest`, `wasm_tm_score_d0`, `wasm_dockq_score`, `wasm_wc_c1_distance_ok`, `wasm_logsumexp_ce_two_class_bits`, `wasm_tsallis_two_class_bits`) verified live inside `WebAssembly.instantiate` (`419 KB` release `.wasm`, `45/45` mutants).
- **End-to-End CLI Integration Suite (`525ac22`):** `tests/cli_integration.rs` verifying `--help`, `structural-selftest` (`45/45` mutants killed, $S_{\mathrm{Mayo}} = 1.0000$, text + `--json`), `bench-spatial`, `bench-parallel`, `audit-ligand`, `audit-complex`, `audit-interface`, `audit-nucleic`, `inspect-mmcif`, `audit-assembly` (protein+RNA+ligand pass `--json` + warped-ligand/solvent-only fail-closed `exit 2`), `ro-crate` (valid W3C RO-Crate 1.1 + invalid ORCID fail-closed `exit 2`), and `audit-shard`.
- **CI Hardening & Changelog:** Upgraded `.github/workflows/ci.yml` to compile `wasm32-unknown-unknown --release --lib`, execute all 7 WASM exports in Node.js `WebAssembly.instantiate` (including fail-closed sabotage check and `45/45` selftest parity), and smoke-test `bench-spatial` and `bench-parallel`.

### Changed
- Unified CLI version banners via `env!("CARGO_PKG_VERSION")` and upgraded default self-check to run all 9 biomolecular/HPC/CAPRI/nucleic-acid/assembly batteries (`45/45` mutants).
- Updated `Cargo.toml`, `CITATION.cff`, `codemeta.json`, `REUSE.toml`, `README.md`, `docs/USAGE.md`, `paper/paper.md`, and `paper/paper.bib` (with verified DOIs for Horn 1987, Leontis & Westhof 2001, Zhang & Skolnick 2004, Cordero et al. 2008, Basu & Wallner 2016, Bertoni et al. 2017, Kretsch et al. 2023, Robin et al. 2023, Buttenschoen et al. 2024, and Mirabello & Wallner 2024) to `0.5.0`.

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
