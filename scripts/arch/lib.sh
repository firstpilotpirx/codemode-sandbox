#!/usr/bin/env bash
# R-129: shared helpers of the architecture checks (root, failure list)
# Fits: rust
#
# Shared helpers of the architecture checks: the tree to check and the failure list.
# Every check reads QA_ROOT in place of the repository root (R-129), and
# APP_DIR names the folder under the root that holds components/ ("." when it
# is the root).
#
# Functions:
#   fail <rule> <message>  records one breach
#   components             every component crate root
#   sources <dir>          implementation files under <dir>, tests and module
#                          roots left out
#   relative <path>        the path inside the checked tree
#   finish <check>         prints the breaches and exits 1, or exits 0
#
# A committed metrics/<check>.baseline (one number) is the count of breaches old
# code had when the check was adopted: the check passes at that count, fails
# above it, and fails below it until the lower count is written (the count only
# goes down). QA_WRITE_BASELINE=1 writes the current count.

ROOT="${QA_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"
APP="$ROOT/${APP_DIR:-.}"
FAILURES=()

fail() {
  FAILURES+=("$1: $2")
}

components() {
  find "$APP/components" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort
}

sources() {
  find "$1" -name '*.rs' ! -path '*/target/*' ! -name '*_test.rs' ! -name 'mod.rs' ! -name 'lib.rs' ! -name 'main.rs' 2>/dev/null | sort
}

relative() {
  printf '%s' "${1#"$ROOT"/}"
}

finish() {
  local baseline="$ROOT/metrics/$1.baseline" count="${#FAILURES[@]}" allowed
  if [ "${QA_WRITE_BASELINE:-}" = 1 ]; then
    mkdir -p "$ROOT/metrics"
    printf '%d\n' "$count" >"$baseline"
    printf 'wrote %d to metrics/%s.baseline\n' "$count" "$1"
    exit 0
  fi
  if [ -f "$baseline" ]; then
    allowed="$(tr -d '[:space:]' <"$baseline")"
    if [ "$count" -lt "$allowed" ]; then
      printf '%s: %d breach(es), below the baseline %d; write %d to metrics/%s.baseline\n' "$1" "$count" "$allowed" "$count" "$1" >&2
      exit 1
    fi
    [ "$count" -gt "$allowed" ] || exit 0
    printf '%s\n' "${FAILURES[@]}" >&2
    printf '%s: %d breach(es), over the baseline %d\n' "$1" "$count" "$allowed" >&2
    exit 1
  fi
  if [ "$count" -eq 0 ]; then
    exit 0
  fi
  printf '%s\n' "${FAILURES[@]}" >&2
  printf '%s: %d breach(es)\n' "$1" "${#FAILURES[@]}" >&2
  exit 1
}
