#!/usr/bin/env bash
# R-071, R-060: every implementation file has a sibling <stem>_test.rs
# Fits: rust
#
# R-071, R-060 — Sibling unit test file per Rust impl (ARCH-TEST).
#
# Every non-exempt Rust implementation file under components/*/src/ and
# apps/*/src/ MUST have a sibling <stem>_test.rs in the same directory.
#
# R-060 asks for the same pairing over `core/**` alone, and the registry says so
# itself: "Broader than R-060, which pairs only core/ classes". A tree that
# satisfies R-071 satisfies R-060 by construction, so this is the one check for
# both — a second pass over a subset could only ever agree with this one.
# R-060 exempts interfaces; the pure-trait exemption below is that exemption.
#
# Exemptions:
#   - *_test.rs (test files themselves)
#   - mod.rs, lib.rs, main.rs
#   - *_port.rs (application port traits)
#   - pure trait-only modules (contain trait definitions; no struct/enum/impl)
#
# Vacuous: no subject files → exit 0.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

is_pure_trait_module() {
  local file="$1"
  local code_lines
  code_lines="$(grep -vE '^[[:space:]]*//' "${file}" || true)"

  if ! printf '%s\n' "${code_lines}" | grep -qE \
    '^[[:space:]]*(pub(\([^)]*\))?[[:space:]]+)?trait[[:space:]]+[[:alpha:]_][[:alnum:]_]*'; then
    return 1
  fi
  if printf '%s\n' "${code_lines}" | grep -qE \
    '(^|[[:space:]])(struct|enum|impl)[[:space:]]'; then
    return 1
  fi
  return 0
}

is_exempt() {
  local file="$1"
  local base
  base="$(basename "${file}")"

  case "${base}" in
    *_test.rs | mod.rs | lib.rs | main.rs) return 0 ;;
    *_port.rs) return 0 ;;
  esac

  if is_pure_trait_module "${file}"; then
    return 0
  fi
  return 1
}

violations=0
subjects=0

scan_tree() {
  local root="$1"
  if [[ ! -d "${root}" ]]; then
    return 0
  fi

  while IFS= read -r -d '' file; do
    if is_exempt "${file}"; then
      continue
    fi
    subjects=$((subjects + 1))
    local test_file="${file%.rs}_test.rs"
    if [[ ! -f "${test_file}" ]]; then
      local rel="${file#"${project_root}/"}"
      local rel_test="${test_file#"${project_root}/"}"
      echo "[R-071] Missing sibling unit test file for: ${rel}"
      echo "  Expected: ${rel_test}"
      echo "  Rule: Every Rust implementation file MUST have a sibling <stem>_test.rs."
      echo "  Fix: Create ${rel_test} with #[test] cases for this module."
      violations=$((violations + 1))
    fi
  done < <(find "${root}" -type f -name '*.rs' -print0)
}

shopt -s nullglob
for component_src in "${project_root}"/components/*/src; do
  scan_tree "${component_src}"
done
for app_src in "${project_root}"/apps/*/src; do
  scan_tree "${app_src}"
done

if [[ ${violations} -gt 0 ]]; then
  echo ""
  echo "[FAIL] R-071/R-060: ${violations} file(s) missing sibling *_test.rs (subjects=${subjects})"
  exit 1
fi

echo "[ OK ] R-071/R-060: all ${subjects} subject file(s) have sibling *_test.rs"
exit 0
