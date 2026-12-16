#!/usr/bin/env bash
# run-miri.sh — R-166: the tests of each crate whose src/ holds `unsafe` run under miri
#
# Usage: scripts/run-miri.sh <nightly toolchain>
set -euo pipefail

toolchain="${1:?usage: scripts/run-miri.sh <nightly toolchain>}"
cd "$(dirname "${BASH_SOURCE[0]}")/.."

crates=0
while IFS= read -r manifest; do
  grep -q '^\[package\]' "${manifest}" || continue
  grep -rqw --include='*.rs' unsafe "$(dirname "${manifest}")/src" 2>/dev/null || continue
  crates=$((crates + 1))
  cargo "+${toolchain}" miri test --manifest-path "${manifest}"
done < <(find app/app -name target -prune -o -name Cargo.toml -print | LC_ALL=C sort)

[ "${crates}" -gt 0 ] || echo "no crate with unsafe: nothing to run under miri"
