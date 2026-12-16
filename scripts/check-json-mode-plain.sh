#!/usr/bin/env bash
# R-111: a --json CLI mode with no test that its stdout holds no ANSI escape
# Fits: rust
#
# R-111 — JSON mode is plain.
#
# R-ID map (enforced here):
#   R-111 — when a user-facing `--json` CLI mode exists, stdout must contain
#           no ANSI escape codes (terminal-output.md / enforcement-spec).
#
# Behavior:
#   - If apps/*/src and components/*/src/adapters/primary do not advertise
#     `--json` (`"--json"`, `'--json'` or clap `long = "json"`) → OK (vacuous).
#   - If they do → FAIL unless a test under the sibling ../e2e/, apps/*/tests or
#     components/*/tests runs with `--json` and asserts stdout has no ESC
#     (`\u{1b}` / `\x1b`).
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

violations=0
json_flag_hits=0

fail() {
  echo "[FAIL] $*"
  violations=$((violations + 1))
}

JSON_FLAG_RE='"--json"|'"'"'--json'"'"'|long[[:space:]]*=[[:space:]]*"json"'

scan_json_flag_hits() {
  local roots=()
  local d path rel

  shopt -s nullglob
  for d in "${project_root}"/apps/*/src; do
    [[ -d "${d}" ]] && roots+=("${d}")
  done
  for d in "${project_root}"/components/*/src/adapters/primary; do
    [[ -d "${d}" ]] && roots+=("${d}")
  done
  shopt -u nullglob

  if [[ ${#roots[@]} -eq 0 ]]; then
    return 0
  fi

  while IFS= read -r -d '' path; do
    if grep -nE "${JSON_FLAG_RE}" "${path}" >/dev/null 2>&1; then
      rel="${path#"${project_root}/"}"
      while IFS= read -r hit; do
        json_flag_hits=$((json_flag_hits + 1))
        echo "R-111: --json advertisement: ${rel}:${hit}"
      done < <(grep -nE "${JSON_FLAG_RE}" "${path}" || true)
    fi
  done < <(
    find "${roots[@]}" -type f -name '*.rs' -print0 2>/dev/null | LC_ALL=C sort -z
  )
}

has_json_plain_ansi_test() {
  local roots=()
  local d path

  shopt -s nullglob
  for d in \
    "${project_root}"/../e2e/tests \
    "${project_root}"/apps/*/tests \
    "${project_root}"/components/*/tests; do
    [[ -d "${d}" ]] && roots+=("${d}")
  done
  shopt -u nullglob

  if [[ ${#roots[@]} -eq 0 ]]; then
    return 1
  fi

  while IFS= read -r -d '' path; do
    if ! grep -qE "${JSON_FLAG_RE}" "${path}"; then
      continue
    fi
    if grep -qE '\\u\{1b\}|\\x1b|contains\(.\\u\{1b\}' "${path}"; then
      return 0
    fi
  done < <(
    find "${roots[@]}" -type f -name '*.rs' -print0 2>/dev/null
  )
  return 1
}

scan_json_flag_hits

if [[ ${json_flag_hits} -eq 0 ]]; then
  echo "[ OK ] R-111: vacuous — no user-facing --json CLI flag/mode in apps or primary adapters yet"
  exit 0
fi

echo "R-111: --json CLI flag/mode detected (${json_flag_hits} hit(s))"

if has_json_plain_ansi_test; then
  echo "[ OK ] R-111: --json present and a paired no-ANSI JSON stdout test was found"
  exit 0
fi

fail "R-111: --json is advertised but no test asserts JSON stdout has no ANSI/ESC (add e2e/IT probe; see script header FUTURE)"
echo "[FAIL] R-111: ${violations} violation(s)"
exit 1
