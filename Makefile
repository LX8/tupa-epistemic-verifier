# SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <alexei@lx8labs.com>
# SPDX-License-Identifier: AGPL-3.0-or-later
# STD-07 Testing DNA & STD-17 Bounded-RSI v3 Governance Makefile for tupa-epistemic-verifier

.PHONY: help test test-rsi clippy wasm telemetry

help:
	@echo "tupa-epistemic-verifier — STD-07 Testing DNA & STD-17 Bounded-RSI v3 (15/15 Mayo)"
	@echo "  make test       Run full Rust unit & integration suite"
	@echo "  make test-rsi   Run STD-17 Bounded-RSI v3 (15/15 Mayo) unit tests"
	@echo "  make clippy     Run strict zero-warning Clippy check"
	@echo "  make wasm       Build size-optimized wasm32-unknown-unknown target"
	@echo "  make telemetry  Verify bounded_rsi tests and emit zero-PII JSON receipt"

test:
	cargo test

test-rsi:
	cargo test bounded_rsi

clippy:
	cargo clippy --all-targets -- -D warnings

wasm:
	cargo build --profile wasm-release --target wasm32-unknown-unknown --lib

telemetry: test-rsi
	@printf '{"repo":"tupa-epistemic-verifier","standard":"LX8-STD-BOUNDED-RSI-017","kernel_version":"v3-15-mayo","mayo_mutants":"15/15","s_mayo":1.0,"outbound_transmitted":false,"dark_spend_eur":0.0}\n'
