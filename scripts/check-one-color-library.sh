#!/usr/bin/env bash
# R-112: a second terminal color crate in Cargo.lock or a raw ANSI escape in Rust sources
# Fits: rust
#
# R-112 — One color library per project.
#
# R-ID map (enforced here):
#   R-112 — exactly one CLI color library on the Cargo dependency graph
#           (owo-colors only per tech-matrix-rust.md); raw ANSI CSI literals
#           in product Rust sources under apps/ and components/ are forbidden.
#
# Allowed on the graph: owo-colors and its non-color-lib transitive helpers
# (supports-color, is-terminal, …). Alternate CLI color crates fail the check.
#
# A banned crate passes only while the one named crate needs it and nothing else does:
# `console` under the scenario runner `cucumber` (a test library), `yansi` under
# `proc-macro2-diagnostics` (runs while the program is built, colors nothing a user sees;
# ADR-003, owner's decision of 2026-12-17).
# dependents_of prints the crates of lock file $1 that need crate $2, sorted, space-separated.
# A dependency line reads ` "yansi",` or, when the graph holds two versions, ` "yansi 1.0.1",`.
#
# Scope:
#   - Cargo.lock package names (workspace lockfile at repo root)
#   - apps/*/src/**/*.rs and components/*/src/**/*.rs (incl. sibling *_test.rs)
# Vacuous: no Cargo.lock and no src trees → exit 0.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

violations=0
lock_subjects=0
ansi_subjects=0

fail() {
  echo "[FAIL] $*"
  violations=$((violations + 1))
}

BANNED_COLOR_CRATES=(
  colored
  nu-ansi-term
  ansi_term
  ansi-term
  yansi
  termion
  console
  termcolor
  colorful
  color-eyre
  ansi_colours
  ansi-colours
)

dependents_of() {
  local lock="$1" crate="$2"
  awk -v crate="${crate}" '
    /^name = "/ {
      pkg = $0
      sub(/^name = "/, "", pkg)
      sub(/".*/, "", pkg)
    }
    /^[[:space:]]+"/ {
      dep = $0
      sub(/^[[:space:]]+"/, "", dep)
      sub(/[ "].*/, "", dep)
      if (dep == crate) print pkg
    }
  ' "${lock}" | LC_ALL=C sort -u | paste -sd ' ' -
}

is_exempt_crate() {
  local lock="$1" name="$2" only_dependent
  case "${name}" in
    console) only_dependent="cucumber" ;;
    yansi) only_dependent="proc-macro2-diagnostics" ;;
    *) return 1 ;;
  esac
  [[ "$(dependents_of "${lock}" "${name}")" == "${only_dependent}" ]]
}

is_banned_crate() {
  local name="$1"
  local banned
  for banned in "${BANNED_COLOR_CRATES[@]}"; do
    if [[ "${name}" == "${banned}" ]]; then
      return 0
    fi
  done
  return 1
}

check_cargo_lock() {
  local lock="${project_root}/Cargo.lock"
  local name

  if [[ ! -f "${lock}" ]]; then
    echo "R-112: no Cargo.lock (skip dependency-set check)"
    return 0
  fi

  while IFS= read -r name; do
    [[ -z "${name}" ]] && continue
    lock_subjects=$((lock_subjects + 1))
    if is_banned_crate "${name}"; then
      if is_exempt_crate "${lock}" "${name}"; then
        continue
      fi
      fail "R-112: banned color crate '${name}' present in Cargo.lock (allowed CLI color crate: owo-colors only)"
    fi
  done < <(
    awk '
      /^name = "/ {
        line=$0
        sub(/^name = "/, "", line)
        sub(/".*/, "", line)
        print line
      }
    ' "${lock}" | LC_ALL=C sort -u
  )
}

ANSI_LITERAL_RE='\\x1b\[|\\u\{1b\}\[|\\\\x1b\['

check_ansi_literals() {
  local roots=()
  local path rel

  shopt -s nullglob
  for d in "${project_root}"/apps/*/src "${project_root}"/components/*/src; do
    [[ -d "${d}" ]] && roots+=("${d}")
  done
  shopt -u nullglob

  if [[ ${#roots[@]} -eq 0 ]]; then
    echo "R-112: no apps/*/src or components/*/src (skip ANSI grep)"
    return 0
  fi

  while IFS= read -r -d '' path; do
    if grep -nE "${ANSI_LITERAL_RE}" "${path}" >/dev/null 2>&1; then
      rel="${path#"${project_root}/"}"
      while IFS= read -r hit; do
        ansi_subjects=$((ansi_subjects + 1))
        fail "R-112: raw ANSI CSI literal in ${rel}: ${hit}"
      done < <(grep -nE "${ANSI_LITERAL_RE}" "${path}" || true)
    fi
  done < <(
    find "${roots[@]}" -type f -name '*.rs' -print0 2>/dev/null | LC_ALL=C sort -z
  )
}

check_cargo_lock
check_ansi_literals

if [[ ${violations} -gt 0 ]]; then
  echo ""
  echo "[FAIL] R-112: ${violations} violation(s) (lock_packages_scanned=${lock_subjects}, ansi_hits=${ansi_subjects})"
  exit 1
fi

echo "[ OK ] R-112: owo-colors-only dependency set; no raw ANSI CSI in apps/components src (lock_packages=${lock_subjects})"
exit 0
