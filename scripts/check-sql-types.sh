#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# R-161: a migration column with a wide type or without NOT NULL
# Fits: any
#
#
# check-sql-types.sh — R-161: every column gets the narrowest type for its
# data and is NOT NULL, unless a `-- WHY:` comment on its line says why not.
#
# Refused (case-insensitive, whole word), each unless `-- WHY:` is on the line:
#   json, jsonb                     a schema-less blob where columns fit
#   real, float, double precision   a float where an exact type fits (R-088)
#   money                           a locale-bound amount; use an integer of
#                                   minor units with a declared scale
#   serial, bigserial, smallserial  a hidden sequence; use an identity column
#   a column without NOT NULL or PRIMARY KEY, inside CREATE TABLE ( ... ) or
#   on an ADD COLUMN line
#
# Accepted:  shipped_at TIMESTAMPTZ, -- WHY: empty until the order ships
# Refused:   details JSONB NOT NULL,
#
# Files: every `*.sql` under a `migrations/` or `db/changelog/` folder
# outside SKIPPED_FOLDERS.
#
# Line-based: a column spread over several lines may be missed. Write one
# column per line, as the matrix samples do. squawk checks the rest of a
# migration's safety; it does not check nullability or json.
#
# per-file: *.sql
#
# Usage: scripts/check-sql-types.sh [file ...]
#        default: every migration under the project root
#
# The awk program JUDGE prints one finding per line, `<line>\t<message>`:
# shellcheck disable=SC2016
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly SKIPPED_FOLDERS=(spikes .worktrees .claude/worktrees)
readonly JUDGE='
function word(text, name) {
  return text ~ ("(^|[^a-z0-9_])" name "([^a-z0-9_]|$)")
}
{
  raw = $0
  low = tolower(raw)
  why = index(raw, "-- WHY:") > 0
  code = low
  sub(/--.*/, "", code)
  if (code ~ /^[[:space:]]*$/) next

  if (!why) {
    split("jsonb json money bigserial smallserial serial real float", wide, " ")
    for (i = 1; i <= 8; i++) {
      if (word(code, wide[i])) { printf "%d\t%s column without \"-- WHY:\"\n", NR, wide[i]; break }
    }
    if (word(code, "double[[:space:]]+precision")) printf "%d\tdouble precision column without \"-- WHY:\"\n", NR
  }

  column = 0
  if (in_table) {
    trimmed = code
    sub(/^[[:space:]]+/, "", trimmed)
    if (trimmed ~ /^\)/) {
      in_table = 0
    } else if (trimmed !~ /^(constraint|primary[[:space:]]+key|foreign[[:space:]]+key|unique|check|exclude|index|key)([^a-z0-9_]|$)/) {
      column = 1
    }
  } else if (code ~ /create[[:space:]]+table/ && code ~ /\(/) {
    rest = code
    sub(/^[^(]*\(/, "", rest)
    if (rest ~ /^[[:space:]]*$/) in_table = 1
  }
  if (code ~ /add[[:space:]]+column/) column = 1

  if (column && !why && code !~ /not[[:space:]]+null/ && code !~ /primary[[:space:]]+key/) {
    printf "%d\tcolumn without NOT NULL and without \"-- WHY:\"\n", NR
  }
}
'

judged() {
  case "$1" in
    *.sql) ;;
    *) return 1 ;;
  esac
  case "/$1" in
    */migrations/* | */db/changelog/*) return 0 ;;
    *) return 1 ;;
  esac
}

skipped=()
for folder in "${SKIPPED_FOLDERS[@]}"; do
  skipped+=(-path "./${folder}" -o)
done

files=()
if [ $# -gt 0 ]; then
  for given in "$@"; do
    if judged "${given}" && [ -f "${given}" ]; then files+=("${given}"); fi
  done
else
  while IFS= read -r found; do
    found="${found#./}"
    if judged "${found}"; then files+=("${found}"); fi
  done < <(find . \( "${skipped[@]}" -name .git -o -name node_modules -o -name build -o -name dist -o -name target -o -name .gradle \) -prune \
    -o -type f -name '*.sql' -print | LC_ALL=C sort)
fi

if [ ${#files[@]} -eq 0 ]; then
  printf '[ OK ] R-161: no migrations to check (vacuous)\n'
  exit 0
fi

violations=0
for migration in "${files[@]}"; do
  while IFS=$'\t' read -r line message; do
    [ -n "${line}" ] || continue
    printf '[R-161] %s:%s: %s\n' "${migration}" "${line}" "${message}" >&2
    violations=$((violations + 1))
  done < <(awk "${JUDGE}" "${migration}")
done

if [ "${violations}" -gt 0 ]; then
  printf '[FAIL] R-161: %s wide or nullable column(s) without a reason\n' "${violations}" >&2
  exit 1
fi
printf '[ OK ] R-161: every column in %s migration(s) is narrow and NOT NULL or explained\n' "${#files[@]}"
