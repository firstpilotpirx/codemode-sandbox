#!/usr/bin/env bash
# R-155: a tracked file type with no validator row in scripts/file-types.tsv
# Fits: any
#
#
# check-file-types.sh — R-155: every file type in the repository has a validator.
#
# The agent adds a new kind of file (a `.toml`, a `.sql`, a `Dockerfile`) and
# nothing reads it but the program that loads it at run time. This check lists
# every type git tracks and fails on one that no stage of the gate validates,
# so a new type stays red until someone names its validator.
#
# The key of a file:
#   - its base name when it has no dot after the first character
#     (`Dockerfile`, `justfile`, `LICENSE`) or starts with a dot
#     (`.editorconfig`, `.gitignore`);
#   - else its last extension with the dot (`.rs`, `.toml`, `.yml`).
#
# The table `scripts/file-types.tsv` holds one row per key:
#   key<TAB>validator stage
# Blank lines and lines starting with `#` are comments. A row with an empty
# stage is a failure too: naming a type without its validator proves nothing.
#
# SKIPPED_FOLDER holds throwaway probes in any language: its files need no row.
#
# Files come from `git ls-files`; outside a git checkout (a fixture tree) every
# file under the root but `.git/` counts.
#
# Usage: scripts/check-file-types.sh
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly TABLE="scripts/file-types.tsv"
readonly SKIPPED_FOLDER="spikes"

[ -f "${TABLE}" ] || {
  printf '[FAIL] R-155: %s is missing\n' "${TABLE}" >&2; exit 1
}

violations=0
known=""
row=0
while IFS= read -r entry || [ -n "${entry}" ]; do
  row=$((row + 1))
  case "${entry}" in '' | '#'*) continue ;; esac
  key="${entry%%$'\t'*}"
  stage=""
  [ "${key}" = "${entry}" ] || stage="${entry#*$'\t'}"
  if [ -z "${stage//[[:space:]]/}" ]; then
    printf '[R-155] %s:%s: "%s" names no validator stage\n' "${TABLE}" "${row}" "${key}" >&2
    violations=$((violations + 1))
  fi
  known="${known}${key}"$'\n'
done <"${TABLE}"

list_files() {
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1 \
    && [ "$(git rev-parse --show-toplevel)" = "$(pwd -P)" ]; then
    git ls-files -- . ":(exclude)${SKIPPED_FOLDER}"
  else
    find . -name .git -prune -o -type f -print | sed 's|^\./||'
  fi
}

file_key() {
  local name="${1##*/}"
  case "${name}" in
    .*) printf '%s' "${name}" ;;
    *.*) printf '.%s' "${name##*.}" ;;
    *) printf '%s' "${name}" ;;
  esac
}

missing=""
while IFS= read -r path; do
  [ -n "${path}" ] || continue
  key="$(file_key "${path}")"
  grep -qxF -- "${key}" <<<"${known}" && continue
  grep -qxF -- "${key}" <<<"${missing}" && continue
  missing="${missing}${key}"$'\n'
  printf '[R-155] no validator for "%s" (first seen: %s): add a row to %s\n' "${key}" "${path}" "${TABLE}" >&2
  violations=$((violations + 1))
done < <(list_files | LC_ALL=C sort)

if [ "${violations}" -gt 0 ]; then
  printf '[FAIL] R-155: %s file type(s) without a validator\n' "${violations}" >&2
  exit 1
fi
printf '[ OK ] R-155: every tracked file type has a validator\n'
