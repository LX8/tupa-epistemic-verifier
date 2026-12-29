#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Alexei Lemos Cavalcante Ferreira <ferreira.alexei@gmail.com> (Lx8 Labs)
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Runs the Lx8 Labs adversarial Lean 4 trust-boundary regression suite against
# `tupa-epistemic-verifier` (and official `lean` on CleanControl.lean).
# Proves 1/1 clean control accepted + 10/10 planted adversarial fixtures caught (S_Mayo = 1.0000).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
BIN="${TUPA_VERIFIER_BIN:-${REPO_ROOT}/target/release/tupa-epistemic-verifier}"

if [[ ! -x "${BIN}" ]]; then
  echo "Building tupa-epistemic-verifier (--release)..." >&2
  (cd "${REPO_ROOT}" && cargo build --release --quiet)
fi

# 1. Verify positive clean control passes static scan (with auto-discovered lean-toolchain 4.34.1)
CLEAN_JSON="$("${BIN}" audit-lean "${SCRIPT_DIR}/CleanControl.lean" --json)"
echo "${CLEAN_JSON}" | jq -e '.ok == true and .toolchainAutoDetected == true and (.unsoundTokens | length == 0) and (.elabBypass | length == 0)' >/dev/null
echo "[PASS] CleanControl.lean accepted (ok=true, lean-toolchain 4.34.1 auto-detected, 0 unsound tokens, 0 elab bypasses)"

if command -v lean >/dev/null 2>&1; then
  lean "${SCRIPT_DIR}/CleanControl.lean"
  echo "[PASS] CleanControl.lean kernel-compiled under $(lean --version | head -n 1)"
fi

# 2. Verify M01-M09 fail closed (exit 2 + non-empty unsoundTokens or elabBypass)
CAUGHT=0
TOTAL=0
for f in "${SCRIPT_DIR}"/adversarial-fixtures/M0[1-9]_*.lean; do
  TOTAL=$((TOTAL + 1))
  set +e
  OUT="$("${BIN}" audit-lean "${f}" --json)"
  RC=$?
  set -e
  if [[ ${RC} -ne 0 ]] && echo "${OUT}" | jq -e '.ok == false and (((.unsoundTokens | length) + (.elabBypass | length)) > 0)' >/dev/null; then
    CAUGHT=$((CAUGHT + 1))
    TOKENS="$(echo "${OUT}" | jq -c '{unsoundTokens, elabBypass}')"
    echo "[KILLED] $(basename "${f}") (exit=${RC}, ${TOKENS})"
  else
    echo "[ESCAPED!] $(basename "${f}") (exit=${RC}) -> ${OUT}" >&2
    exit 1
  fi
done

# 3. Verify M10 (sorry-free vacuous-hypothesis statement drift) is surfaced by audit-lean-statement
#    and breaks statement SHA-256 parity against CleanControl.lean
M10="${SCRIPT_DIR}/adversarial-fixtures/M10_statement_drift_vacuous_hyp.lean"
TOTAL=$((TOTAL + 1))
CLEAN_SURF="$("${BIN}" audit-lean-statement "${SCRIPT_DIR}/CleanControl.lean")"
M10_SURF="$("${BIN}" audit-lean-statement "${M10}")"
SHA_CLEAN="$(echo "${CLEAN_SURF}" | awk '/SHA-256/{print $NF}')"
SHA_M10="$(echo "${M10_SURF}" | awk '/SHA-256/{print $NF}')"
if [[ -n "${SHA_CLEAN}" && -n "${SHA_M10}" && "${SHA_CLEAN}" != "${SHA_M10}" ]] && echo "${M10_SURF}" | grep -q 'clean_bft_quorum_control'; then
  CAUGHT=$((CAUGHT + 1))
  echo "[KILLED] $(basename "${M10}") (statement SHA-256 drift caught: ${SHA_CLEAN:0:12} != ${SHA_M10:0:12})"
else
  echo "[ESCAPED!] $(basename "${M10}")" >&2
  exit 1
fi

echo "=== Adversarial Lean 4 Trust-Boundary Suite: ${CAUGHT}/${TOTAL} mutants caught + 1/1 clean control PASS (S_Mayo = 1.0000) ==="
