# Tupã Epistemic Verifier (`tupa-epistemic-verifier`)

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24476043.svg)](https://doi.org/10.5281/zenodo.24476043) [![ORCID](https://img.shields.io/badge/ORCID-0009--0009--0139--3700-A6CE39)](https://orcid.org/0009-0009-0139-3700) [![CI](https://github.com/LX8/tupa-epistemic-verifier/actions/workflows/ci.yml/badge.svg)](https://github.com/LX8/tupa-epistemic-verifier/actions/workflows/ci.yml) [![REUSE status](https://img.shields.io/badge/REUSE-3.3%20compliant-2563eb)](./REUSE.toml)

**Local-First Open-Source Severe-Testing Verifier for Scientific Provenance, AI Formal Proofs, and Biomolecular Structures (`Rust` / `WebAssembly`, Zero Dependencies, `GPL-3.0-or-later`)**

**Lokale Open-Source-Prüfbank gegen KI-Halluzinationen, Zitationsfälschungen, fehlerhafte Proteinstrukturen und nicht-reproduzierbare Datenanalysen — ohne Cloud-Zwang, ohne GPU und ohne Datenabfluss.**

---

## Overview / Überblick

`tupa-epistemic-verifier` (`v0.5.0`) is a zero-dependency, 100% Rust standard-library (`wasm32-unknown-unknown` C-ABI exports + native CLI) severe-testing engine designed for independent researchers, computational biologists, and open-science maintainers:

1. **AI-Generated Lean 4 Formal-Proof Soundness & Trust-Boundary Auditor (`audit-lean`, `riemann-audit`):** Strips comments/strings, detects soundness holes (`sorry`, `admit`, `axiom`, `native_decide`, `@[extern]`, `unsafe`, `skipKernelTC`) and elaborator bypasses (`MVarId.assign`, `kexactB`, `kcopy`), checks `lean-toolchain` advisories, and enforces multi-kernel (`leanprover/comparator` + `nanoda`) demarcation.
2. **Biomolecular Structure, Spatial/Parallel HPC & Global Fold Auditor (`audit-protein`, `audit-shard`, `bench-spatial`, `bench-parallel`):** Zero-dependency mmCIF `_atom_site` backbone & concatenated shard-stream parser, exact IUPAC $(\phi,\psi)$ Ramachandran geometry, $O(N)$ flat-CSR 3D spatial voxel cell-list + SoA Mariani (2013) $\mathrm{lDDT\text{-}C}_\alpha$ (`0.00e0` bit-parity, `9.1x–16.8x` single-core speedup), lock-free `std::thread::scope` multi-core work-stealing (`5.93x` on 6C/12T), and exact Horn (1987) unit-quaternion $SO(3)$ superposition (`det(R) = +1`, closing the distance-only mirror-enantiomer blindspot) with multi-seed Zhang–Skolnick (2004) `TM-score`.
3. **CASP16 `lDDT-PLI`, `BiSyRMSD`, PoseBusters `PB-Valid`, CAPRI/`DockQ v2`, `QS-score`, RNA/DNA & Universal Assembly Auditor (`inspect-mmcif`, `audit-assembly`, `audit-ligand`, `audit-complex`, `audit-interface`, `audit-nucleic`, `ro-crate`, `structural-selftest`, `--json`):** Zero-flag multi-entity mmCIF discovery (`inspect-mmcif`) and full macromolecular assembly auditing (`audit-assembly` — automatically checking all protein chains, PPI dimers, RNA/DNA strands, PNI contacts, and non-solvent ligands in one pass, verified live on RCSB `4TZK`, `2HHB`, and `1URN`), OpenStructure CASP15–16 superposition-free `lDDT-PLI` ($R_0 = 6.0\,\text{\AA}$) + automorphism `BiSyRMSD`, Cordero (2008) covalent topology & chordless planar 5/6-rings on raw mmCIFs, PoseBusters (*Chem. Sci.* 2024) `PB-Valid`, CAPRI/`DockQ v2` & Bertoni (2017) `QS-score` multi-chain protein–protein interfaces, CASP15 `lDDT-RNA` ($R_0 = 30\,\text{\AA}$) + `C3'` `TM-score` + Leontis–Westhof `cWW` Watson–Crick pairs + Protein–NA `lDDT-PNI`, Grant–Pickup 3D shape/ESP/pharmacophores & tetrahedral chirality, W3C RO-Crate 1.1 JSON-LD manifests (`ro-crate`), and `--json` (`tupa.audit-receipt.v1`) CI receipts (`45/45` severe-testing mutants killed, $S_{\mathrm{Mayo}} = 1.0000$).
4. **Proper Scoring, Universal Coding & Non-Monotonic Truth Maintenance (`compress`, default self-check):** Calibrated `LogSumExp` cross-entropy, bounded Savage–Bregman Tsallis-$q$ scores, 5-order Vovk/CTW compression, Doyle non-monotonic JTMS (`0` zombie truths), FIPS 180-4 SHA-256 provenance, ISO 7064 ORCID validation, and synthetic DOI/arXiv blocking.

## Quick Verification

```bash
cargo test --release
cargo run --release
cargo run --release -- riemann-audit
cargo run --release -- structural-selftest
cargo run --release -- bench-spatial --residues 1863
cargo run --release -- bench-parallel --entries 48 --residues 1024
cargo run --release -- audit-protein path/to/AF-model.cif --ref path/to/pdb-ref.cif --spatial
cargo run --release -- audit-complex path/to/model.cif --ref path/to/ref.cif --ligand 641 --chain A --json
cargo run --release -- audit-interface path/to/multimer.cif --ref path/to/ref.cif --chains A,B --json
cargo run --release -- audit-nucleic path/to/rna_complex.cif --chain P --ref path/to/ref.cif --protein-chain A --json
cargo run --release -- inspect-mmcif path/to/assembly.cif --json
cargo run --release -- audit-assembly path/to/assembly.cif --ref path/to/ref.cif --json
cargo run --release -- ro-crate path/to/artifact.cif --out ro-crate-metadata.json
cargo run --release -- audit-shard path/to/models.cif --ref path/to/refs.cif --chain A --json
```

See [docs/USAGE.md](./docs/USAGE.md) for full CLI flags, exit-code semantics, and Rust library API examples, and [paper/paper.md](./paper/paper.md) for the JOSS software manuscript draft.

## License, Legal Scope & Governance

- **FSFE REUSE 3.3 Compliant ([REUSE.toml](./REUSE.toml)):** Executable Rust/WebAssembly code (`src/**`, `Cargo.toml`, `.github/**`) is licensed under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`, [LICENSE](./LICENSE))**; the JOSS manuscript (`paper/**`) under `CC-BY-4.0`; documentation under `CC-BY-SA-4.0`; and metadata manifests ([CITATION.cff](./CITATION.cff), [codemeta.json](./codemeta.json)) under `CC0-1.0`.
- **Security, EU CRA & Non-Clinical Boundary:** See [SECURITY.md](./SECURITY.md) (90-day vulnerability disclosure, EU Cyber Resilience Act Recital 18 non-commercial open-source scope, non-clinical / non-MDR-2017/745 disclaimer, GPLv3 §§ 15–16 warranty notice).
- **Five-Layer Ethics Scope:** See [ETHICS.md](./ETHICS.md).
- **Contributing & DCO 1.1:** See [CONTRIBUTING.md](./CONTRIBUTING.md) for zero-dependency std Rust rules, `git commit -s` DCO sign-off, and AI-assisted contribution disclosure.

## Project & Community

- **Open Empirical Study Bundles & Preprints:** [lx8-tupa-science.web.app/papers/](https://lx8-tupa-science.web.app/papers/)
- **LX8 Labs:** [lx8labs.com/research](https://lx8labs.com/research/) · [LinkedIn](https://www.linkedin.com/company/lx8labs) · [YouTube](https://www.youtube.com/@lx8labs)
