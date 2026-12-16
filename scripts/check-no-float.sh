#!/usr/bin/env bash
# R-088: no float type, literal or cast under core/
# Fits: rust
#
#
# check-no-float.sh — R-088: no floating point anywhere under `core/`.
#
# Domain values are exact. An amount is a ratio of integers with a fixed-point
# scale, and the moment one passes through an `f64` the last digits stop being
# the caller's. `clippy::float_arithmetic` catches the arithmetic;
# this catches the type, the literal and the cast, which clippy allows as long
# as nothing is computed with them.
#
# `core/` only: an adapter that formats a chart or reads a config may have a
# perfectly good reason for a float. The core never does.
#
# Comments are stripped before matching. The modules that hold the arithmetic
# explain at length why there is no `f64` on any path, and a check that cannot
# tell an explanation from an occurrence teaches people to stop explaining.
#
# per-file: *.rs
#
# Usage: scripts/check-no-float.sh [root-or-file ...]
#        default roots: every `src/core/` under components/, apps/, infra/
#
# A path on argv is still judged by the rule's scope. `qa.sh --file` passes
# whatever was written, and an adapter is not this check's business, so a path
# outside `src/core/` is dropped rather than reported.
#
# STRIP_COMMENTS is an awk program, not shell:
# shellcheck disable=SC2016
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly STRIP_COMMENTS='
{
  line = $0
  if (in_block) {
    at = index(line, "*/")
    if (at == 0) { print NR ":"; next }
    line = substr(line, at + 2)
    in_block = 0
  }
  while ((opens = index(line, "/*")) > 0) {
    rest = substr(line, opens + 2)
    shuts = index(rest, "*/")
    if (shuts == 0) { line = substr(line, 1, opens - 1); in_block = 1; break }
    line = substr(line, 1, opens - 1) substr(rest, shuts + 2)
  }
  sub(/\/\/.*$/, "", line)
  print NR ":" line
}'

roots=()
if [ $# -gt 0 ]; then
  for given in "$@"; do
    case "$given" in
      */src/core | */src/core/*) roots+=("$given") ;;
    esac
  done
  if [ ${#roots[@]} -eq 0 ]; then
    printf '[ OK ] R-088: nothing under src/core/ among the given paths (vacuous)\n'
    exit 0
  fi
else
  while IFS= read -r directory; do
    roots+=("$directory")
  done < <(find components apps infra kernel -maxdepth 4 -type d -path '*/src/core' 2>/dev/null | LC_ALL=C sort)
fi

[ ${#roots[@]} -gt 0 ] || {
  printf '[ OK ] R-088: no core roots to check (vacuous)\n'; exit 0
}

violations=0

for root in "${roots[@]}"; do
  while IFS= read -r source; do
    if hits="$(awk "$STRIP_COMMENTS" "$source" | grep -E '(^|[^A-Za-z0-9_])f(32|64)([^A-Za-z0-9_]|$)')"; then
      while IFS= read -r hit; do
        printf '[R-088] float in core: %s:%s\n' "$source" "${hit%%:*}" >&2
        violations=$((violations + 1))
      done <<<"$hits"
    fi
  done < <(find "$root" -type f -name '*.rs' | LC_ALL=C sort)
done

if [ "$violations" -gt 0 ]; then
  printf '[FAIL] R-088: %s violation(s) — see spec Requirement 17\n' "$violations" >&2
  exit 1
fi
printf '[ OK ] R-088: no floating point under core/\n'
