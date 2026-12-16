#!/usr/bin/env bash
# R-131, R-135, R-137, R-138, R-165: file, public method, field and folder budgets clippy has no lint for
# Fits: rust
#
# R-165 — the four size budgets clippy has no lint for, in one stage.
#
# R-ID map (enforced here):
#   R-131 — no source file exceeds 300 code lines.
#   R-135 — no type exposes more than 35 public methods or associated
#           functions.
#   R-137 — no struct or enum variant declares more than 12 named fields.
#   R-138 — no folder holds more than 2000 code lines in the files directly
#           inside it; subfolders count on their own.
#
# The other four budgets are the linter's job and are configured in
# `clippy.toml`: R-130 function length (`too_many_lines`), R-132 parameters
# (`too_many_arguments`), R-133 nesting (`excessive_nesting`), R-134 cognitive
# complexity (`cognitive_complexity`). Running this script does not replace
# `cargo clippy`; `qa.sh` runs both.
#
# A **code line** is a physical line that is neither blank nor comment-only —
# the same count clippy's `too_many_lines` reports, so the number here and the
# number clippy prints are the same number.
#
# What R-135 counts: `pub fn`, `pub const fn`, `pub async fn` and
# `pub unsafe fn` declared inside an `impl` block, tallied per type across
# every `impl` block for that type in the repository. Methods a type gets by
# implementing somebody else's trait are not counted — they are the trait's
# surface, and the trait is what a caller learns.
#
# Scope: every .rs file in the repository, excluding target/, .git/,
#        node_modules/ and SKIPPED_FOLDERS. Tests included: a 400-line test file is a table that
#        wants splitting just as much as a 400-line module.
# Vacuous: no .rs anywhere → exit 0.
#
# per-file: *.rs
#
# What R-137 counts: the `name: Type` lines of a braced struct or enum variant
# body, one field per line as rustfmt writes them. A tuple struct is not
# counted.
#
# Paths on argv replace the tree walk, which is how `qa.sh --file` runs this on
# one freshly written file. R-131 and R-137 are exact either way — a file's
# length and a type's fields are properties of the file. R-138 sums only the
# files given, and R-135 is not exact either: a type whose impl blocks are spread over
# several files is tallied only across the files given, so the per-file answer
# can be short. It can therefore miss a breach, never invent one, and the whole
# gate tallies the repository.
#
# Usage: scripts/check-size-limits.sh [file ...]
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

readonly SKIPPED_FOLDERS=(spikes .worktrees .claude/worktrees)
MAX_FILE_CODE_LINES=300
MAX_PUBLIC_METHODS=35
MAX_FIELDS=12
MAX_FOLDER_CODE_LINES=2000

violations=0
files_scanned=0

fail() {
  echo "[FAIL] $*"
  violations=$((violations + 1))
}

code_lines() {
  grep -cvE '^[[:space:]]*(//.*)?$' "$1" || true
}

skipped=()
for folder in "${SKIPPED_FOLDERS[@]}"; do
  skipped+=(-path "${project_root}/${folder}" -o)
done

files=()
while IFS= read -r -d '' file; do
  files+=("${file}")
done < <(
  if [ $# -gt 0 ]; then
    printf '%s\0' "$@"
  else
    find "${project_root}" \
      \( "${skipped[@]}" -name target -o -name .git -o -name node_modules \) -prune -o \
      -type f -name '*.rs' -print0 | LC_ALL=C sort -z
  fi
)

if [[ ${#files[@]} -eq 0 ]]; then
  echo "[ OK ] R-131/R-135/R-137/R-138: no .rs files (vacuous)"
  exit 0
fi

folder_sums=""
for file in "${files[@]}"; do
  files_scanned=$((files_scanned + 1))
  lines="$(code_lines "${file}")"
  folder_sums="${folder_sums}${lines}"$'\t'"$(dirname "${file}")"$'\n'
  if [[ ${lines} -gt ${MAX_FILE_CODE_LINES} ]]; then
    fail "R-131 ${file#"${project_root}/"}: ${lines} code lines, budget ${MAX_FILE_CODE_LINES}"
    echo "  split the file; with R-054 in force this is one type doing several jobs"
  fi
done

while IFS=$'\t' read -r lines folder; do
  [[ -n "${folder}" ]] || continue
  if [[ ${lines} -gt ${MAX_FOLDER_CODE_LINES} ]]; then
    fail "R-138 ${folder#"${project_root}/"}/: ${lines} code lines, budget ${MAX_FOLDER_CODE_LINES}"
    echo "  split the folder into modules by responsibility"
  fi
done < <(printf '%s' "${folder_sums}" | awk -F'\t' '{ sum[$2] += $1 } END { for (f in sum) print sum[f] "\t" f }' | LC_ALL=C sort)

field_counts() {
  awk '
    function strip(text) {
      sub(/\/\/.*$/, "", text)
      gsub(/"([^"\\]|\\.)*"/, "\"\"", text)
      return text
    }
    function push(name, kind) {
      depth_stack++
      open_at[depth_stack] = depth
      type_of[depth_stack] = name
      kind_of[depth_stack] = kind
    }
    FNR == 1 { depth = 0; depth_stack = 0 }
    {
      line = strip($0)
      top = depth_stack
      if (top > 0 && kind_of[top] == "fields" && depth == open_at[top] + 1 &&
          line ~ /^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?[A-Za-z_][A-Za-z0-9_]*[[:space:]]*:([^:]|$)/) {
        count[type_of[top]]++
      }
      if (line ~ /\{[[:space:]]*$/) {
        if (match(line, /(^|[[:space:]])struct[[:space:]]+[A-Za-z_][A-Za-z0-9_]*/)) {
          name = substr(line, RSTART, RLENGTH)
          sub(/^.*struct[[:space:]]+/, "", name)
          push(FILENAME ": " name, "fields")
        } else if (match(line, /(^|[[:space:]])enum[[:space:]]+[A-Za-z_][A-Za-z0-9_]*/)) {
          name = substr(line, RSTART, RLENGTH)
          sub(/^.*enum[[:space:]]+/, "", name)
          push(FILENAME ": " name, "variants")
        } else if (top > 0 && kind_of[top] == "variants" && depth == open_at[top] + 1 &&
                   match(line, /^[[:space:]]*[A-Z][A-Za-z0-9_]*/)) {
          name = substr(line, RSTART, RLENGTH)
          gsub(/[[:space:]]/, "", name)
          push(type_of[top] "::" name, "fields")
        }
      }
      opened = gsub(/\{/, "{", line)
      closed = gsub(/\}/, "}", line)
      depth += opened - closed
      while (depth_stack > 0 && depth <= open_at[depth_stack]) depth_stack--
    }
    END { for (name in count) print count[name] "\t" name }
  ' "$@"
}

while IFS=$'\t' read -r count name; do
  [[ -n "${name}" ]] || continue
  if [[ ${count} -gt ${MAX_FIELDS} ]]; then
    fail "R-137 ${name#"${project_root}/"}: ${count} fields, budget ${MAX_FIELDS}"
    echo "  two records share the type; name them apart and nest one in the other"
  fi
done < <(field_counts "${files[@]}" | LC_ALL=C sort -rn)

public_surface() {
  awk '
    function type_name(text,   name) {
      sub(/^impl[[:space:]]*(<[^>]*>)?[[:space:]]*/, "", text)
      sub(/[[:space:]]*\{.*$/, "", text)
      sub(/[[:space:]]+where[[:space:]].*$/, "", text)
      if (text ~ /[[:space:]]for[[:space:]]/) return ""
      name = text
      sub(/<.*$/, "", name)
      gsub(/^[[:space:]]+|[[:space:]]+$/, "", name)
      return name
    }
    function indent_of(text) {
      match(text, /^[[:space:]]*/)
      return RLENGTH
    }
    FNR == 1 { current = "" }
    /^[[:space:]]*impl[[:space:]<]/ {
      current = type_name($0)
      impl_indent = indent_of($0)
      next
    }
    current != "" && /^[[:space:]]*\}/ && indent_of($0) <= impl_indent {
      current = ""
      next
    }
    current != "" && /^[[:space:]]*pub[[:space:]]+((const|async|unsafe)[[:space:]]+)*fn[[:space:]]/ {
      count[current]++
    }
    END { for (name in count) print count[name], name }
  ' "$@"
}

while read -r count name; do
  [[ -n "${name}" ]] || continue
  if [[ ${count} -gt ${MAX_PUBLIC_METHODS} ]]; then
    fail "R-135 ${name}: ${count} public methods, budget ${MAX_PUBLIC_METHODS}"
    echo "  the type is doing several jobs; split it or move behind a narrower port"
  fi
done < <(public_surface "${files[@]}" | LC_ALL=C sort -rn)

if [[ ${violations} -gt 0 ]]; then
  echo "[FAIL] size-limits: ${violations} violation(s) (${files_scanned} file(s) scanned)"
  exit 1
fi

echo "[ OK ] R-131/R-135/R-137/R-138: every file under ${MAX_FILE_CODE_LINES} code lines, every type under ${MAX_PUBLIC_METHODS} public methods and ${MAX_FIELDS} fields, every folder under ${MAX_FOLDER_CODE_LINES} code lines (${files_scanned} file(s) scanned)"
exit 0
