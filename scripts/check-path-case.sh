#!/usr/bin/env bash
# R-052, R-053: a Rust file or module folder name that is not snake_case
# Fits: rust
#
# Path case for Rust module trees.
#
# R-ID map (enforced here):
#   R-052 — .rs file basenames under components/*/src/** and apps/*/src/**
#           must be snake_case: ^[a-z0-9_]+\.rs$ with at least one letter
#           (rejects PascalCase / kebab-case). lib.rs / main.rs / mod.rs OK.
#   R-053 — directory names under those src trees must be snake_case:
#           ^[a-z0-9_]+$ (module folders only — NOT Cargo package dirs like
#           components/order-book, which may be kebab-case per naming-conventions-rust).
#
# Scope: components/*/src and apps/*/src (prune .git / target).
# Vacuous: no src trees → exit 0.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

violations=0
file_subjects=0
dir_subjects=0

fail() {
  echo "[FAIL] $*"
  violations=$((violations + 1))
}

is_snake_rs() {
  local base="$1"
  [[ "${base}" =~ ^[a-z0-9_]+\.rs$ ]] || return 1
  [[ "${base}" =~ [a-z] ]] || return 1
  return 0
}

is_snake_dir() {
  local name="$1"
  [[ "${name}" =~ ^[a-z0-9_]+$ ]]
}

check_src_tree() {
  local src="$1"
  local rel_src="${src#"${project_root}/"}"
  local path base

  if [[ ! -d "${src}" ]]; then
    return 0
  fi

  while IFS= read -r -d '' path; do
    file_subjects=$((file_subjects + 1))
    base="$(basename "${path}")"
    if ! is_snake_rs "${base}"; then
      fail "R-052: Rust source basename must be snake_case.rs (got '${base}'): ${path#"${project_root}/"}"
    fi
  done < <(
    find "${src}" \
      \( -path '*/.git/*' -o -path '*/target/*' \) -prune -o \
      -type f -name '*.rs' -print0 2>/dev/null
  )

  while IFS= read -r -d '' path; do
    if [[ "${path}" == "${src}" ]]; then
      continue
    fi
    dir_subjects=$((dir_subjects + 1))
    base="$(basename "${path}")"
    if ! is_snake_dir "${base}"; then
      fail "R-053: module directory under ${rel_src}/ must be snake_case (got '${base}'): ${path#"${project_root}/"}"
    fi
  done < <(
    find "${src}" \
      \( -path '*/.git/*' -o -path '*/target/*' \) -prune -o \
      -type d -print0 2>/dev/null
  )
}

src_roots=()
shopt -s nullglob
for d in "${project_root}"/components/*/src; do
  src_roots+=("${d}")
done
for d in "${project_root}"/apps/*/src; do
  src_roots+=("${d}")
done

if [[ ${#src_roots[@]} -eq 0 ]]; then
  echo "[ OK ] R-052/R-053: no components/*/src or apps/*/src (vacuous)"
  exit 0
fi

for src in "${src_roots[@]}"; do
  check_src_tree "${src}"
done

if [[ ${violations} -gt 0 ]]; then
  echo ""
  echo "[FAIL] R-052/R-053: ${violations} path-case violation(s) (files=${file_subjects}, dirs=${dir_subjects})"
  exit 1
fi

echo "[ OK ] R-052/R-053: path case clean (files=${file_subjects}, dirs=${dir_subjects}, trees=${#src_roots[@]})"
exit 0
