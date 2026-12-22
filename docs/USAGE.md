# Usage & API Guide (`tev` / `tupa-epistemic-verifier v0.21.0`)

`tupa-epistemic-verifier` (short 3-letter binary: **`tev`**) builds cleanly with zero external crates (`[dependencies]` is empty, `0` `unsafe`) on Linux, macOS, Windows, and `wasm32-unknown-unknown` (`82/82` stable `extern "C"` WebAssembly exports, `<420 KiB` gzipped via `--profile wasm-release`), ships a reusable GitHub Action ([`action.yml`](../action.yml)), a 6-language 8-tab offline Science & Mother-Tongue PWA (`tev pwa`), an Open Tropical University Kit (`tev ntd --export-kit`), a canonical SSOT manifest (`tev manifest`), and a standalone zero-Mathlib Lean `4.34.1` Lake package (`lean/`, `300/300` kernel-checked theorems across `9` modules, `63` zero-axiom, `0 sorry`, `0` custom axioms), or installs on macOS/Linux via Homebrew (`brew tap LX8/tap && brew install tupa-epistemic-verifier`). For a side-by-side comparison with Lean 4, see [TUPA_VS_LEAN4.md](./TUPA_VS_LEAN4.md).

## 1. Everyday Short Commands (`tev`) & Full CLI Quickstart

```bash
# Run full deterministic release test suite (87/87 unit + WASM + CLI + Lean Lake receipt tests)
cargo test --release

# Plain-English tour, Contraponto emblem, SSOT manifest & unified executive dashboard
tev why                                         # why `tev` is trusted & how Tupã Science + Uirapuru work
tev status --json                               # unified 30/30-engine, 300-theorem Lean & brief dashboard
tev manifest                                    # canonical SSOT JSON (30/30 · 533/533 · 82 WASM · 300 Lean)

# Run the 30/30-engine adversarial meta-verifier (533/533 mutants killed, S_Mayo = 1.0000)
tev check --json                                # alias for `tupa-epistemic-verifier verify-verifiers --json`

# Frontier Physics, Nuclear/Grid, Info/AI-Safety, Astro, Clinical Stats, Quantum, Materials, Frontier Math & All 27 Disciplines
tev nuclear --json                              # Swing RoCoF, N-1, Sub-Prompt, Way-Wigner, HVL, ICRP-103 & IAEA LEU
tev ai --json                                   # Kraft, Shannon-Hartley, Nyquist, DP Laplace, EEOC 4/5ths & Rights
tev orbit --json                                # Kepler 3rd Law, Roche, Habitable Zone, ISCO/Kerr & 5yr LEO
tev stats --json                                # GRIM, Bayes PPV, Bonferroni, 80% Power, CONSORT/ITT & NNT
tev quantum --json                              # QEC Singleton, Surface Code, 15-to-1 Magic, Bell-Tsirelson & Landauer
tev fusion --json                               # BCS/Meissner (LK-99), DFT hull/phonon, D-T Q_eng & Faraday battery
tev kissing --json                              # Exact-i128 D4/D5/E8 kissing, Paley Hadamard, BB(6), Golomb & Ramsey
tev knowledge --json                            # 27/27 disciplines in-scope + PAD + Contraponto/Euclid + CARE
tev quake [case.json] --json                    # ASCE 7 Seismic SF, Byram wildfire, tsunami & levee freeboard
tev maternal [case.json] --json                 # WHO E-MOTIVE PPH, NICU ROP/Apgar, pediatric dual-cap & ABO/Rh
tev climate [env.json] --json                   # WHO Air/Water, Wells-Riley, ISO 7243 WBGT & ocean pH
tev grid [microgrid.json] --json                # 48V LiFePO4, Shockley-Queisser PV, Carnot COP & N-1 grid
tev pqc [vault.json] --json                     # NIST FIPS 203 ML-KEM & Shamir GF(2^31-1) zero-escrow vault
tev ntd [assay.json] --json                     # NTD drug-resistance ddG (Boltzmann IC50) & Global-South CRISPR guide
tev ntd --export-kit ./tropical-uni-kit         # USB-ready Open Tropical University NTD & 6-language PWA kit
tev civic [record.json] --json                  # Civic MES budgeting (EJR-1), archival/creator seal & SLM tutor
tev tutor [lesson.json] --json                  # UNESCO offline SLM rational math, stoichiometry & SI dims check
tev archive [record.json] --json                # Leiden [...] lacuna, radiocarbon interval & creator consent
tev pad [card.json] --json                      # Weaver & Lieberman PAD fake-medicine card + fiducial camera check
tev agro [field.json] --json                    # cold-chain-free CRISPR, Codex Aflatoxin B1 grain & solar green NH3
tev bias [study.json] --json                    # 6-pillar de-biasing (Monk MST 1-10 SpO2, Simpson, bRo5, NDSI)
tev dam [telemetry.json] --json                 # WMO EW4All 3f+1 dam/slope FS, ACI flash-flood & NRW water grid
tev forest [recording.wav] --json               # Uirapuru chainsaw comb, wildfire 3f+1 & tropical NDSI guard
tev pwa --export ./offline-school-pack          # 6-language 8-tab offline PWA + 3D DNDi, Safety & Civic/Tutor

# Audit AlphaFold 3 v3.0.5, AFDB v6, AlphaFold Kinome (Dec 2026), Dunbrack ipSAE2 & Boltz-2.1/OpenFold3
tev af3                                         # 16/16 AlphaFold-Next severe-testing battery
tev explain AF-P9WGR1-F1-model_v6.cif           # zero-flag sibling auto-discovery + 4-section 3D biology dossier
tev explain AF-P25779-F1-model_v6.cif -j        # full machine-readable JSON biology, PAE & druggability dossier
tev af3 model.cif -i fold_input.json --summary summary.json -p confidences.json [--commercial]
tev kinome site_prediction.json                 # pSer/pThr-only domain, ETD@10, 3D Mg2+/ADP & CC-BY-NC guard

# Audit 2026 Universe Physics, Planetary Biosphere, Global-Health & Multi-Model Reasoning (6 pillars, 18/18 mutants)
tev pulse --json                                # alias for `audit-physics-2026 --json`

# Recursively audit an entire Lean 4 project (anti-leanslop + optional Challenge.lean signature lock)
tev ./lean -j                                   # auto-detects folder -> `audit-lean-project`
tev ./my-proof -c ./my-proof/Challenge.lean -j  # locks solution signatures against Challenge.lean

# Run 18/18 exact-i128 Humanity & Environment proofs + export byte-identical Lean 4.34.1 spec
tev earth -j                                    # alias for `prove-humanity --json`
cargo run --release -- export-lean-humanity lean/HumanityEnvironmentInvariants.lean

# Machine-check all 300/300 zero-Mathlib Lean 4.34.1 theorems offline (< 15 s, zero Mathlib download)
(cd lean && lake build)

# Run 6-category exact-i128 Tupã Family findings suite, K12 mesh & Uirapuru publicity gates
tev proofs -j                                   # alias for `prove-findings --json`
tev mesh -j                                     # alias for `audit-family-mesh --json`
tev brief -j                                    # alias for `audit-publicity-brief --json`

# Audit an untrusted Lean 4 file (auto-discovers sibling lean-toolchain)
tev lean/HumanityEnvironmentInvariants.lean -j  # auto-detects `.lean` -> `audit-lean`

# Offline biomolecular, HPC, CASP16, CAPRI, RNA/DNA, assembly, Engh-Huber/omega, PDB/ensemble, chemistry, DSSP/SASA, PLIF, quality, GNM dynamics, pocket, PPI, electrostatics/SAP, folding-stability, transmembrane bilayer, allosteric RIN & 3D ANM/pfANM battery (115/115 mutants, S_Mayo = 1.0000)
cargo run --release -- structural-selftest

# Reproducible O(N^2) vs 3D spatial voxel SoA & multi-core lock-free work-stealing benchmarks
cargo run --release -- bench-spatial --residues 1863
cargo run --release -- bench-parallel --entries 48 --residues 1024

# Audit an AlphaFold / Boltz / RFdiffusion mmCIF file (Mariani lDDT-Ca + Horn SO(3) RMSD + Zhang-Skolnick TM-score)
cargo run --release -- audit-protein AF-P47992-F1-model_v6.cif --ref pdb_00002jp1.cif --ref-chain A --spatial

# Audit a protein-ligand mmCIF complex (Cordero 2008 topology + PoseBusters PB-Valid + 3D shape/ESP) or vs. crystal (CASP16 lDDT-PLI/BiSyRMSD)
cargo run --release -- audit-ligand pdb_00004tzk.cif --ligand 641 --chain A --json
cargo run --release -- audit-complex pred_complex.cif --ref crystal_complex.cif --ligand 641 --chain A --json

# Audit a multi-chain protein-protein dimer interface (CAPRI/DockQ v2 + Bertoni QS-score + inter-chain clashes)
cargo run --release -- audit-interface pred_dimer.cif --ref pdb_00002hhb.cif --chains A,B --json

# Audit an RNA/DNA chain (lDDT-RNA 30A + C3' TM-score + Leontis-Westhof cWW pairs) & protein-nucleic interface (lDDT-PNI)
cargo run --release -- audit-nucleic pdb_00001urn.cif --chain P --ref pdb_00001urn.cif --protein-chain A --json

# Zero-flag multi-entity mmCIF/PDB inventory & universal macromolecular assembly + heavy clashscore + auto RO-Crate 1.1 audit
cargo run --release -- inspect-mmcif pdb_00002hhb.cif --json
cargo run --release -- audit-assembly 4TZK.pdb --ref 4TZK.pdb --ro-crate ro-crate-metadata.json --json

# Audit a multi-model NMR / MD / Boltz-2 / AlphaFold3 conformational ensemble (.cif or .pdb: IRLS core-weighted RMSF, mode-collapse & dual-state metamorphic recall)
cargo run --release -- audit-ensemble 2JP1.cif --chain A --ref-a stateA.cif --ref-b stateB.cif --json

# Audit all-atom MolProbity Cbeta/L-chirality, side-chain chi1 rotamers, CYS disulfides & CheckMyMetal Brown-Altermatt BVS metal coordination (.cif or .pdb)
cargo run --release -- audit-chemistry 1CA2.cif --ro-crate chem-ro-crate.json --json

# Audit Kabsch-Sander DSSP H-bonds/Q3, Shrake-Rupley O(N) SASA/RSA, Fleming-Rose BUNS & Barlow-Thornton salt bridges (.cif or .pdb)
cargo run --release -- audit-hbond 1UBQ.cif --ro-crate hbond-ro-crate.json --json

# Audit PLIF protein-ligand interactions (H-bonds, hydrophobic, pi-stacking, cation-pi, halogen, covalent warheads & pocket BSA)
cargo run --release -- audit-interactions 6OIM.cif --ligand MOV --ro-crate plif-ro-crate.json --json

# Audit structure quality: Plaxco RCO, Lin/Halle WCN packing, Parthasarathy B-factor/pLDDT calibration, occupancy/gaps & floating high-pLDDT hallucinations
cargo run --release -- audit-quality 1UBQ.cif --ro-crate quality-ro-crate.json --json

# Audit GNM elastic-network dynamics, Fiedler spectral hinges/domains & Flory Rg/asphericity/prolateness shape
cargo run --release -- audit-dynamics 4AKE.cif --ro-crate dynamics-ro-crate.json --json

# Audit ligand-free 3D binding pockets, sealed hollow-core voids & SiteMap/DoGSiteScorer druggability (with optional blind ligand recovery)
cargo run --release -- audit-pocket 1HSG.cif --ligand MK1 --require-druggable --ro-crate pocket-ro-crate.json --json

# Audit reference-free protein-protein interfaces: Lawrence-Colman Sc, PDBePISA Delta^iG & BSA, Fleming-Rose Delta-BUNS, salt bridges & Jones-Thornton gap index
cargo run --release -- audit-ppi 1BRS.cif --chains A:D --ro-crate ppi-ro-crate.json --json

# Audit protein electrostatics, disulfide-aware pI, 3D macrodipole, screened Debye-Huckel surface potential & Chennamsetty SAP developability
cargo run --release -- audit-electrostatics 1LYZ.cif --chain A --ph 7.4 --ionic-strength 0.15 --ro-crate elec-ro-crate.json --json

# Audit protein folding stability (Delta-Delta-G) & whole-chain computational alanine scan (with optional --mutation & --gate-destabilizing CI block)
cargo run --release -- audit-stability 2LZM.cif --chain A --mutation A:L99A,A:M102A,A:K16A --ro-crate stab-ro-crate.json --json

# Audit transmembrane bilayer positioning (OPM/PPM), transfer Delta-G, aromatic snorkeling belt & von Heijne positive-inside rule
cargo run --release -- audit-membrane 1C3W.cif --require-transmembrane --ro-crate mem-ro-crate.json --json

# Audit allosteric communication, RIN small-world topology, exact GNM DCCM/commute time, Brandes hubs & Sethi shortest allosteric pathways
cargo run --release -- audit-allostery 6OIM.cif --chain A --source A:95 --target A:32 --ro-crate allo-ro-crate.json --json

# Audit 3D Anisotropic Network Model (ANM / --pfanm), mode collectivity, Hinsen hinges & apo-holo conformational transition overlap
cargo run --release -- audit-anm 4AKE.cif --chain A --target 1AKE.cif --target-chain A --min-co10 0.50 --ro-crate anm-ro-crate.json --json

# Emit a fail-closed W3C RO-Crate 1.1 JSON-LD provenance manifest (with optional CARE + Nagoya PIC/MAT seal)
cargo run --release -- ro-crate pdb_00001urn.cif --out ro-crate-metadata.json
cargo run --release -- ro-crate ethnobotany.json --indigenous-dsi --care-authority "Community Council" --tk-label "TK-Attribution" --nagoya-pic-mat "PIC-MAT-2026-01" --out ro-crate-metadata.json

# Audit concatenated multi-entry mmCIF shards in parallel (protein chain mode OR zero-flag --assembly mode with auto RO-Crate)
cargo run --release -- audit-shard models_shard.cif --ref refs_shard.cif --chain A --json
cargo run --release -- audit-shard models_shard.cif --assembly --threads 4 --ro-crate shard-ro-crate.json --json

# Universal 5-order Vovk/CTW compression + FIPS 180-4 SHA-256 provenance digest
cargo run --release -- compress path/to/dataset.csv
```

### Exit Codes (Fail-Closed CI Semantics)
- `0`: All deterministic physical, cryptographic, or trust-boundary checks passed.
- `1`: I/O or CLI argument error.
- `2`: Verification gate held or failed (e.g., Lean 4 soundness hole / pending external kernel replay, severe protein/ligand steric clash, covalent chain break, or static-model overconfidence `|pLDDT/100 - lDDT-Ca| > 0.25`).

## 2. Rust Library API Example

```rust
use tupa_epistemic_verifier::{
    audit_protein_backbone, compare_model_vs_pdb_lddt_ca,
    parse_mmcif_backbone_chain, run_ligand_severe_testing_battery,
    run_protein_severe_testing_battery, sha256_hex,
};

fn verify_model_pair(af_cif: &str, pdb_cif: &str) {
    let model = parse_mmcif_backbone_chain(af_cif, Some("A"));
    let exp = parse_mmcif_backbone_chain(pdb_cif, Some("A"));
    let geom = audit_protein_backbone(&model);
    let cmp = compare_model_vs_pdb_lddt_ca(&model, &exp, 15.0).expect("aligned overlap");
    println!(
        "sha256={} lddt_ca={:.4} abs_cal_err={:.4} clashes={}",
        sha256_hex(af_cif.as_bytes()),
        cmp.lddt_ca,
        cmp.abs_calibration_error,
        geom.steric_clashes_ca
    );
    assert!(run_protein_severe_testing_battery(false, false).passed);
    assert!(run_ligand_severe_testing_battery(false, false).passed);
}
```

## 3. Epistemic Boundaries
Passing `audit-protein`, `audit-ligand`, or `audit-lean` checks deterministic geometry, calibration, or static syntax/replay conditions only. It **never** validates clinical pathogenicity, dynamic conformational completeness, binding affinity ($K_d$/$\mathrm{IC}_{50}$), or physical truth without wet-lab or independent kernel validation.
