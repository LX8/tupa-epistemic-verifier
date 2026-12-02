# Tupã Epistemic Verifier (`tupa-epistemic-verifier`)

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24476043.svg)](https://doi.org/10.5281/zenodo.24476043) [![ORCID](https://img.shields.io/badge/ORCID-0009--0009--0139--3700-A6CE39)](https://orcid.org/0009-0009-0139-3700) [![CI](https://github.com/LX8/tupa-epistemic-verifier/actions/workflows/ci.yml/badge.svg)](https://github.com/LX8/tupa-epistemic-verifier/actions/workflows/ci.yml) [![REUSE status](https://img.shields.io/badge/REUSE-3.3%20compliant-2563eb)](./REUSE.toml)

**Local-First Open-Source Severe-Testing Verifier for Scientific Provenance, AI Formal Proofs, and Biomolecular Structures (`Rust` / `WebAssembly`, Zero Dependencies, `GPL-3.0-or-later`)**

**Lokale Open-Source-Prüfbank gegen KI-Halluzinationen, Zitationsfälschungen, fehlerhafte Proteinstrukturen und nicht-reproduzierbare Datenanalysen — ohne Cloud-Zwang, ohne GPU und ohne Datenabfluss.**

---

## Overview / Überblick

`tupa-epistemic-verifier` (`v0.10.0`) is a zero-dependency, 100% Rust standard-library (`wasm32-unknown-unknown` C-ABI exports + native CLI, also installable via `brew tap LX8/tap && brew install tupa-epistemic-verifier`) severe-testing engine designed for independent researchers, computational biologists, and open-science maintainers:

1. **AI-Generated Lean 4 Formal-Proof Soundness, Statement-Surface & Trust-Boundary Auditor (`audit-lean`, `audit-lean-statement`, `riemann-audit`):** Strips comments/strings, detects soundness holes (`sorry`, `admit`, `axiom`, `native_decide`, `@[extern]`, `unsafe`, `skipKernelTC`) and elaborator bypasses (`MVarId.assign`, `kexactB`, `kcopy`), extracts `Statement.lean` custom definitions/imports/SHA-256 for human mathematical alignment review, checks `lean-toolchain` advisories, and enforces multi-kernel (`leanprover/comparator` + `nanoda`) demarcation.
2. **Biomolecular Structure, Spatial/Parallel HPC, GNM Dynamics/Flory Shape, Quality/RCO/WCN, Conformational Ensemble, Chemistry, DSSP/SASA & PLIF Protein–Ligand Auditor (`audit-protein`, `audit-dynamics`, `audit-quality`, `audit-ensemble`, `audit-chemistry`, `audit-hbond`, `audit-interactions`, `audit-shard`, `bench-spatial`, `bench-parallel`):** Zero-dependency mmCIF **and legacy PDB v3.3** auto-normalizing parsers, exact IUPAC $(\phi,\psi,\omega)$ Ramachandran & Engh–Huber geometry, **Gaussian Network Model (`GNM`, Bahar/Haliloglu 1997) elastic-network dynamics, pure-Rust Householder+QL spectral Fiedler algebraic connectivity $\lambda_2$ & hinge/domain decomposition (Fiedler 1973), and Flory polymer compactness $R_g / 2.2 N^{0.38}$ / gyration asphericity $\Delta$ & prolateness $S$ (Dima & Thirumalai 2004) (`audit-dynamics`, verified with 100% bit-identical `.cif`/`.pdb` parity on Ubiquitin `1UBQ`: `Rg=11.49 Å`, `Flory=1.008`, `r(GNM,B)=0.726`, `ρ=0.677` in `12 ms`; Crambin `1CRN`: `r=0.693`, `λ₂=0.478` in `4.1 ms`; Adenylate Kinase `4AKE`: soft hinge `λ₂=0.060`, `Q=0.403`, LID hinges `[109, 174]`, `r=0.726`, `ρ=0.740` in `114 ms`; KRAS G12C `6OIM`: `ρ=0.802` in `55 ms`)**, Structure Quality, Plaxco–Simons–Baker (1998) Relative Contact Order (`RCO`), Halle (2002) / Lin (2008) Weighted Contact Number (`WCN = \Sigma 1/r^2`), Parthasarathy–Murthy (2000) normalized B-factor Z-score, crystallographic occupancy/altloc & missing-residue gap topology, and floating high-`pLDDT` hallucination auditing (`audit-quality`, verified with 100% bit-identical `.cif`/`.pdb` parity on Ubiquitin `1UBQ`: `RCO=0.1962`, `WCN=0.6479`, `ρ(WCN,B)=-0.7176`, `28` partial-occupancy atoms in `21 ms`; Crambin `1CRN`: `RCO=0.2289`, `ρ=-0.6005` in `9.5 ms`; InhA `4TZK`: `RCO=0.0961`, `WCN=1.0708`, `ρ=-0.5632` in `84 ms`; and KRAS G12C `6OIM`: `ρ=-0.8186`, fail-closed detection of the real 3-residue Switch-II missing gap in `39 ms`), Kabsch–Sander (1983) DSSP H-bonds & `Q3` secondary structure + $O(N)$ Shrake–Rupley (1973) Fibonacci-sphere SASA / Tien (2013) hydrophobic-core RSA + Fleming–Rose (2005) buried unsatisfied polars (`BUNS`) & Barlow–Thornton (1983) salt bridges (`audit-hbond`, verified with exact `.cif`/`.pdb` parity on Ubiquitin `1UBQ`: `54` H-bonds, `H=23.7%`, `E=34.2%`, `4,888.4 Å²` SASA, `ΔRSA=+0.308`, `1.18%` BUNS, `3` salt bridges incl. `ASP52–LYS27 2.90 Å` in `39 ms`; `3KS3` `257` res in `144 ms`), non-covalent & covalent **Protein–Ligand Interaction Fingerprint (`PLIF`)** + exact pocket Buried Surface Area (`BSA`, `ligand_burial_fraction`), parallel/T-shaped $\pi$–$\pi$ stacking (McGaughey 1998), cation–$\pi$ (Gallivan 1999), Auffinger (2004) halogen $\sigma$-hole bonds, covalent warheads & reference `T_PLIF` Tanimoto (`audit-interactions`, verified live on FDA covalent KRAS G12C + Sotorasib `6OIM`/`MOV`: `CYS A:12 SG–C25 1.81 Å`, `6` H-bonds, `10` hydrophobic, `2` $\pi$–$\pi$, `1` cation–$\pi$, `BSA=524.9 Å²`, `81.6%` burial in `21 ms`; HIV-1 Protease + Indinavir `1HSG`/`MK1`: `BSA=662.7 Å²`, `88.0%` burial, `20` PLIF bits in `19 ms`; InhA + `641` `4TZK.cif`/`.pdb`: `1` halogen bond, `BSA=350.9 Å²`, exact cross-format `T_PLIF = 1.0000` in `41 ms`), MolProbity `Cβ` deviation & L-chirality inversion detection (Lovell 2003), side-chain `χ1` staggered rotamer auditing (Lovell 2000), `CYS SG–SG` disulfide geometry, CheckMyMetal Brown–Altermatt (1985) / Harding (2004) metal coordination Bond-Valence Sum (`audit-chemistry`, verified with exact `.cif`/`.pdb` parity on `3KS3` `ZN BVS=2.20` in `20 ms`, `1CA2` `ZN CN=4, BVS=2.02, 4.3°` in `11 ms`, and `1CRN` `3/3` disulfides + `0` `Cβ` + `0.00%` `χ1` in `2.9 ms`), $O(N)$ flat-CSR 3D spatial voxel cell-list + SoA Mariani (2013) $\mathrm{lDDT\text{-}C}_\alpha$ (`0.00e0` bit-parity, `9.1x–16.8x` single-core speedup), lock-free `std::thread::scope` multi-core work-stealing (`5.93x` on 6C/12T), exact Horn (1987) $SO(3)$ superposition (`det(R) = +1`) with multi-seed Zhang–Skolnick (2004) `TM-score`, and multi-model conformational ensemble auditing (`audit-ensemble`: IRLS core-weighted Horn `SO(3)` medoid/RMSF, generative mode-collapse detection, and dual-state metamorphic recall — verified with exact `.cif`/`.pdb` parity on 20-model NMR XCL1 `2JP1`: `75.0%` rigid core, `20.0%` flexible IDR in `92 ms`).
3. **CASP16 `lDDT-PLI`/`BiSyRMSD`, PoseBusters `PB-Valid`, CAPRI/`DockQ v2`, `QS-score`, RNA/DNA, Engh–Huber $\omega$ & Universal Assembly Shard Auditor (`inspect-mmcif`, `audit-assembly`, `audit-shard --assembly`, `audit-ligand`, `audit-complex`, `audit-interface`, `audit-nucleic`, `ro-crate`, `structural-selftest`, `--json`):** Zero-flag multi-entity `.cif`/`.pdb` discovery (`inspect-mmcif`), full macromolecular assembly + $O(N)$ all-heavy-atom clashscore auditing (`audit-assembly --ro-crate`, verified live on `4TZK.pdb` in `98 ms`), lock-free multi-core parallel assembly shard verification (`audit-shard --assembly`, verified live across concatenated RCSB `4TZK`+`2HHB`+`1URN` in `258 ms` with `0.00` clashscore), Engh–Huber (1991) backbone bonds & IUPAC peptide $\omega$ planarity, OpenStructure CASP15–16 `lDDT-PLI` + automorphism `BiSyRMSD`, Cordero (2008) covalent topology & chordless 5/6-rings, PoseBusters (*Chem. Sci.* 2024) `PB-Valid`, CAPRI/`DockQ v2` & Bertoni (2017) `QS-score`, CASP15 `lDDT-RNA` + `C3'` `TM-score` + Leontis–Westhof `cWW` pairs + Protein–NA `lDDT-PNI`, Grant–Pickup 3D shape/ESP/pharmacophores & tetrahedral chirality, W3C RO-Crate 1.1 JSON-LD manifests (`ro-crate`), and `--json` CI receipts (`80/80` severe-testing mutants killed, $S_{\mathrm{Mayo}} = 1.0000$; `14/14` live WASM C-ABI exports).
4. **Proper Scoring, Universal Coding & Non-Monotonic Truth Maintenance (`compress`, default self-check):** Calibrated `LogSumExp` cross-entropy, bounded Savage–Bregman Tsallis-$q$ scores, 5-order Vovk/CTW compression, Doyle non-monotonic JTMS (`0` zombie truths), FIPS 180-4 SHA-256 provenance, ISO 7064 ORCID validation, and synthetic DOI/arXiv blocking.

## Quick Verification

```bash
cargo test --release
cargo run --release
cargo run --release -- riemann-audit
cargo run --release -- audit-lean-statement path/to/Statement.lean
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
cargo run --release -- ro-crate path/to/artifact.cif --out ro-crate-metadata.json
cargo run --release -- audit-shard path/to/models.cif --assembly --threads 4 --json
```

See [docs/USAGE.md](./docs/USAGE.md) for full CLI flags, exit-code semantics, and Rust library API examples, and [paper/paper.md](./paper/paper.md) for the JOSS software manuscript draft.

## License, Legal Scope & Governance

- **FSFE REUSE 3.3 Compliant ([REUSE.toml](./REUSE.toml)):** Executable Rust/WebAssembly code (`src/**`, `Cargo.toml`, `.github/**`) is licensed under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`, [LICENSE](./LICENSE))**; the JOSS manuscript (`paper/**`) under `CC-BY-4.0`; documentation under `CC-BY-SA-4.0`; and metadata manifests ([CITATION.cff](./CITATION.cff), [codemeta.json](./codemeta.json)) under `CC0-1.0`.
- **Security, EU CRA & Non-Clinical Boundary:** See [SECURITY.md](./SECURITY.md) (90-day vulnerability disclosure, EU Cyber Resilience Act Recital 18 non-commercial open-source scope, non-clinical / non-MDR-2017/745 disclaimer, GPLv3 §§ 15–16 warranty notice).
- **Five-Layer Ethics Scope:** See [ETHICS.md](./ETHICS.md).
- **Contributing & DCO 1.1:** See [CONTRIBUTING.md](./CONTRIBUTING.md) for zero-dependency std Rust rules, `git commit -s` DCO sign-off, and AI-assisted contribution disclosure.

## Project & Community

- **Open Empirical Study Bundles & Preprints:** [lx8-tupa-science.web.app/papers/](https://lx8-tupa-science.web.app/papers/)
- **Lx8 Labs:** [lx8labs.com/research](https://lx8labs.com/research/) · [LinkedIn](https://www.linkedin.com/company/lx8labs) · [YouTube](https://www.youtube.com/@lx8labs)
