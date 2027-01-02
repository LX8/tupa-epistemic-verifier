<!-- SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <alexei@lx8labs.com> -->
<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->
# AGENTS.md — `tupa-epistemic-verifier` (Lx8 Labs)

_Per-project agent instructions enforcing **STD-07 Testing DNA** and **STD-17 Bounded-RSI v3 (`15/15` Mayo)**._

## Project Facts

- **Role:** Zero-dependency local-first Rust/WASM severe-testing verifier (`tev`) and 30-engine meta-verifier (`LX8/tupa-epistemic-verifier`).
- **Stack:** Pure-`std` Rust (`cdylib` + `rlib`, `wasm32-unknown-unknown` compatible) + Lean `4.34.1` kernels + offline PWA.
- **Governance:** Leader Alexei Ferreira · Zero-PII · `outbound_transmitted = false` · `dark_spend_eur = 0.00` · `0/6` CMI open problems claimed solved · Human Operator Gate mandatory.

## Build, Verification & Telemetry Gates (STD-07 + STD-17 v3)

```bash
make test       # Full Rust library, binary, and integration test suite
make test-rsi   # STD-17 Bounded-RSI v3 (15/15 Mayo mutants, RSI01-RSI15)
make clippy     # Strict zero-warning Clippy gate (-D warnings)
make wasm       # wasm32-unknown-unknown release build (<420 KiB gzip)
make telemetry  # Run STD-17 tests and emit zero-PII JSON telemetry receipt
```

## Non-Overridable Invariants

- **STD-17 v3 (`LX8-STD-BOUNDED-RSI-017`):** `src/bounded_rsi.rs` enforces all 7 fail-closed laws + `RSI11` (Bailey–López de Prado deflation), `RSI12` (purged/embargoed temporal CV), `RSI13` (Fractional-Kelly + drawdown + CVaR), `RSI14` (Friston free-energy + Banach Lipschitz `< 1.000`), and `RSI15` (anti-reward-hacking Goodhart gap `<= 150 bps` + sharpness `<= 115%`) with `15/15` Mayo mutants (`S_Mayo = 1.0000`).

<!-- aimem:memory-protocol v2 -->
## Memory Protocol (`aimem`)

At conversation start, call `aimem_pretask_brief` (or `aimem_briefing`) once and use `aimem_search` (`pin_core: false`) before guessing past facts. Before shared edits, run `aimem claims --all` and `aimem claim "<scope>" --hours 2` (`--release` when finished). Never write secrets or credentials.
<!-- /aimem:memory-protocol v2 -->
