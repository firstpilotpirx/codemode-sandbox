#!/usr/bin/env bash
# R-080: a comment is only a file or doc header or a short bounded justification
# Fits: rust
#
# R-080 — code carries the meaning; a comment is a last resort.
#
# A comment inside a body is an explanation that was not turned into a name.
# The rule keeps two things and refuses the rest.
#
# Kept, because it is the unit's documentation and a caller reads it: the file
# or module header — `//!` in Rust, the `#` block above the first executable
# line of a script — and the doc block on a declaration, `///`.
#
# Kept, because the code cannot hold it: a justification recording an external
# constant, a protocol quirk, a platform bug or a clause of the specification.
# It opens with `SAFETY:` where the language demands one and `WHY:` otherwise,
# runs to at most 3 lines, and there are at most 3 in a file. A unit needing a
# fourth is a unit whose job is not clear.
#
# Refused: everything else. A `//` or `#` line below the header, a trailing
# `// …` after code, a `/* … */` block. The rationale goes into the unit's
# documentation or into `openspec/`, which outranks both.
#
# A line is read character by character before a trailing `//` or `/*` on it is
# believed, because `"https://…"` inside a string is not a comment and a check
# that cannot tell the difference teaches people to stop writing URLs. A double
# quote opens a string until its unescaped partner, and a character literal —
# including the one holding a quote — is stepped over whole, so a lifetime is
# not mistaken for either.
#
# Scope: every .rs and .sh file in the repository, plus the committed git
#        hooks, excluding target/, .git/ and SKIPPED_FOLDERS.
# Vacuous: no such file → exit 0.
#
# per-file: *.rs *.sh
#
# Usage: scripts/check-comments.sh [file ...]
#
# SCAN is an awk program, not shell:
# shellcheck disable=SC2016
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

readonly SKIPPED_FOLDERS=(spikes .worktrees .claude/worktrees)
readonly MAX_JUSTIFICATION_LINES=3
readonly MAX_JUSTIFICATIONS_PER_FILE=3

readonly SCAN='
function report(line, message) {
  printf "[R-080] %s:%d: %s\n", name, line, message
  violations++
}
function close_run() {
  if (run_lines > max_lines) {
    report(run_start, "justification runs " run_lines " lines, budget " max_lines)
  }
  run = 0
  run_lines = 0
}
function outside_string(text, marker,    i, n, ch, in_string) {
  n = length(text)
  in_string = 0
  for (i = 1; i <= n; i++) {
    ch = substr(text, i, 1)
    if (in_string) {
      if (ch == "\\") { i++; continue }
      if (ch == "\"") { in_string = 0 }
      continue
    }
    if (ch == "\"") { in_string = 1; continue }
    if (ch == apostrophe) {
      if (substr(text, i + 1, 1) == "\\" && substr(text, i + 3, 1) == apostrophe) { i += 3 }
      else if (substr(text, i + 2, 1) == apostrophe) { i += 2 }
      continue
    }
    if (substr(text, i, 2) == marker) { return i }
  }
  return 0
}
BEGIN {
  apostrophe = sprintf("%c", 39)
  violations = 0
  runs = 0
  run = 0
  run_lines = 0
  header = rust ? 0 : 1
  if (rust) {
    doc_re = "^[[:space:]]*//[/!]"
    comment_re = "^[[:space:]]*//"
    marker_re = "^[[:space:]]*//[[:space:]]*(SAFETY|WHY):"
  } else {
    comment_re = "^[[:space:]]*#"
    marker_re = "^[[:space:]]*#[[:space:]]*(SAFETY|WHY):"
  }
}
header == 1 {
  if ($0 ~ /^[[:space:]]*$/ || $0 ~ comment_re) next
  header = 0
}
{
  if (rust && $0 ~ doc_re) { close_run(); next }
  if ($0 ~ marker_re) {
    close_run()
    run = 1
    run_start = FNR
    run_lines = 1
    runs++
    if (runs > max_runs) {
      report(FNR, "justification number " runs " in one file, budget " max_runs)
    }
    next
  }
  if ($0 ~ comment_re) {
    if (run == 1) { run_lines++; next }
    report(FNR, "comment that is neither documentation nor a SAFETY:/WHY: justification")
    next
  }
  close_run()
  if (!rust) next
  if (outside_string($0, "//") > 0) {
    report(FNR, "trailing comment after code")
    next
  }
  if (outside_string($0, "/*") > 0) {
    report(FNR, "block comment")
  }
}
END { close_run(); exit(violations > 0 ? 1 : 0) }'

scan_file() {
  local file="$1" rust=0
  case "${file}" in *.rs) rust=1 ;; esac
  awk -v name="${file#"${project_root}/"}" -v rust="${rust}" \
    -v max_lines="${MAX_JUSTIFICATION_LINES}" -v max_runs="${MAX_JUSTIFICATIONS_PER_FILE}" \
    "${SCAN}" "${file}"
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
      -type f \( -name '*.rs' -o -name '*.sh' \) -print0 2>/dev/null
    find "${project_root}/.githooks" -type f -print0 2>/dev/null
  fi
)

if [ ${#files[@]} -eq 0 ]; then
  echo "[ OK ] R-080: no source files (vacuous)"
  exit 0
fi

violations=0
for file in "${files[@]}"; do
  scan_file "${file}" || violations=$((violations + 1))
done

if [ "${violations}" -gt 0 ]; then
  echo "[FAIL] R-080: ${violations} file(s) explain in comments what the code should say"
  exit 1
fi

echo "[ OK ] R-080: ${#files[@]} file(s), no comment standing in for a name"
exit 0
