#!/usr/bin/env bash
# R-072: no inline unit tests in production source
# Fits: rust
#
# R-072 — No inline unit tests in Rust production source (ARCH-TEST).
#
# Production .rs under components/*/src/ and apps/*/src/ MUST NOT contain:
#   - #[test] / #[tokio::test] bodies
#   - inline `mod tests { … }`
#   - any #[cfg(test)] block other than the canonical sibling wiring
#   - bare `mod <stem>_test;` without a matching #[path]
#
# ALLOWED (required) wiring — flexible whitespace; stem MUST match filename:
#   #[cfg(test)]
#   #[path = "<stem>_test.rs"]
#   mod <stem>_test;
#
# Excludes: *_test.rs and anything under a tests/ directory.
# Vacuous: no subject files → exit 0.
#
# per-file: *.rs
#
# Paths on argv replace the tree walk, which is how `qa.sh --file` runs this on
# one freshly written file. The exclusions above apply either way.
#
# Usage: scripts/check-no-inline-tests.sh [file ...]
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

violations=0
subjects=0

check_file() {
  local file="$1"
  local stem base rel cleaned
  base="$(basename "${file}")"
  stem="${base%.rs}"
  rel="${file#"${project_root}/"}"

  cleaned="$(
    STEM="${stem}" perl -0777 -pe '
      my $stem = $ENV{STEM};
      s{
        \#\[cfg\(test\)\]\s*
        \#\[path\s*=\s*"\Q$stem\E_test\.rs"\]\s*
        mod\s+\Q$stem\E_test\s*;
      }{}gx
    ' "${file}"
  )"

  local hit=0

  if printf '%s' "${cleaned}" | grep -qE '#\[[[:space:]]*(tokio::)?test[[:space:]]*\]'; then
    echo "[R-072] Forbidden #[test] in production source: ${rel}"
    echo "  Rule: Unit test bodies MUST live in sibling ${stem}_test.rs only."
    echo "  Fix: Move tests into ${stem}_test.rs; keep only the canonical #[path] wiring in ${rel}."
    hit=1
  fi

  if printf '%s' "${cleaned}" | grep -qE '(^|[[:space:]])mod[[:space:]]+tests([[:space:]]|;|\{)'; then
    echo "[R-072] Forbidden inline \`mod tests\` in production source: ${rel}"
    echo "  Rule: Inline test modules are forbidden; use sibling ${stem}_test.rs."
    echo "  Fix: Delete \`mod tests { … }\` and put tests in ${stem}_test.rs."
    hit=1
  fi

  if printf '%s' "${cleaned}" | grep -qE '#\[cfg\(test\)\]'; then
    echo "[R-072] Forbidden #[cfg(test)] (not the canonical sibling wiring): ${rel}"
    echo "  Allowed only:"
    echo "    #[cfg(test)]"
    echo "    #[path = \"${stem}_test.rs\"]"
    echo "    mod ${stem}_test;"
    echo "  Fix: Replace non-canonical cfg(test) blocks with the wiring above (stem must match filename)."
    hit=1
  fi

  if printf '%s' "${cleaned}" | grep -qE '(^|[[:space:]])mod[[:space:]]+[A-Za-z_][A-Za-z0-9_]*_test[[:space:]]*;'; then
    echo "[R-072] Bare \`mod *_test;\` without matching #[path] (or wrong stem): ${rel}"
    echo "  Rule: Sibling unit tests MUST use #[path = \"${stem}_test.rs\"] + mod ${stem}_test;"
    echo "  Fix: Use the canonical three-line wiring; bare mod resolves to ${stem}/${stem}_test.rs and is not allowed."
    hit=1
  fi

  if [[ ${hit} -eq 1 ]]; then
    violations=$((violations + 1))
  fi
}

consider() {
  local file="$1" base
  base="$(basename "${file}")"
  if [[ "${base}" == *_test.rs ]]; then
    return 0
  fi
  if [[ "${file}" == */tests/* ]]; then
    return 0
  fi
  if [[ "${file}" != */src/* ]]; then
    return 0
  fi
  subjects=$((subjects + 1))
  check_file "${file}"
}

scan_tree() {
  local root="$1"
  if [[ ! -d "${root}" ]]; then
    return 0
  fi

  while IFS= read -r -d '' file; do
    consider "${file}"
  done < <(find "${root}" -type f -name '*.rs' -print0)
}

shopt -s nullglob
if [ $# -gt 0 ]; then
  for given in "$@"; do
    consider "${given}"
  done
else
  for component_src in "${project_root}"/components/*/src; do
    scan_tree "${component_src}"
  done
  for app_src in "${project_root}"/apps/*/src; do
    scan_tree "${app_src}"
  done
fi

if [[ ${violations} -gt 0 ]]; then
  echo ""
  echo "[FAIL] R-072: ${violations} file(s) with inline / non-canonical unit-test wiring (subjects=${subjects})"
  exit 1
fi

echo "[ OK ] R-072: no inline unit tests in ${subjects} production file(s)"
exit 0
