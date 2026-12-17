#!/usr/bin/env bash
# R-069: a Rust integration test on an embedded or fake database engine
# Fits: rust
#
# R-069 — An integration test uses the real production engine.
#
# Integration / slice IT sources under **/tests/ matching
#   *_integration_test.rs  or  *_slice_integration_test.rs
#   or main.rs inside a folder named *_integration_test / *_slice_integration_test
# MUST NOT use fake / embedded DB engines. Ban crate/product name tokens:
#   pg-mem / pg_mem / pgmem
#   h2 (H2 in-memory DB / jdbc:h2 / org.h2 / h2database)
#   mongodb-memory-server / mongodb_memory_server
#
# Real engines (e.g. Testcontainers with the production image) are allowed.
# Vacuous: no subject files → exit 0.
#
# Low-FP notes:
#   - Prefer hyphen/underscore product names and Java H2 JDBC markers.
#   - Also flag bare \bh2\b (crate/product token); refine if HTTP/2 crate appears in IT.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

FAKE_ENGINE_RE='pg-mem|pg_mem|pgmem|mongodb-memory-server|mongodb_memory_server|org\.h2|jdbc:h2|h2database|(^|[^A-Za-z0-9_])h2([^A-Za-z0-9_]|$)'

violations=0
subjects=0

check_file() {
  local file="$1"
  local rel hits
  rel="${file#"${project_root}/"}"

  hits="$(grep -niE "${FAKE_ENGINE_RE}" "${file}" || true)"
  if [[ -n "${hits}" ]]; then
    echo "[R-069] Fake engine in integration test: ${rel}"
    echo "  Rule: IT MUST use the real production engine (e.g. Testcontainers); embedded substitutes are forbidden."
    echo "  Banned: pg-mem, h2 / h2database / jdbc:h2 / org.h2, mongodb-memory-server"
    echo "  Hits:"
    printf '    %s\n' "${hits//$'\n'/$'\n'    }"
    echo "  Fix: Drop the fake engine; wire Testcontainers (or equivalent) with the production image."
    violations=$((violations + 1))
  fi
}

scan_tests_dir() {
  local root="$1"
  if [[ ! -d "${root}" ]]; then
    return 0
  fi

  while IFS= read -r -d '' file; do
    local base parent
    base="$(basename "${file}")"
    parent="$(basename "$(dirname "${file}")")"
    case "${base}" in
      *_integration_test.rs) ;;
      main.rs)
        case "${parent}" in
          *_integration_test) ;;
          *) continue ;;
        esac
        ;;
      *) continue ;;
    esac
    subjects=$((subjects + 1))
    check_file "${file}"
  done < <(find "${root}" -type f \( \
    -name '*_integration_test.rs' \
    -o -name '*_slice_integration_test.rs' \
    -o \( -name 'main.rs' \( \
    -path '*/*_integration_test/main.rs' \
    -o -path '*/*_slice_integration_test/main.rs' \
    \) \) \
    \) -print0)
}

shopt -s nullglob
for component_tests in "${project_root}"/components/*/tests; do
  scan_tests_dir "${component_tests}"
done
for app_tests in "${project_root}"/apps/*/tests; do
  scan_tests_dir "${app_tests}"
done

if [[ ${violations} -gt 0 ]]; then
  echo ""
  echo "[FAIL] R-069: ${violations} IT file(s) with fake engines (subjects=${subjects})"
  exit 1
fi

echo "[ OK ] R-069: real-engine IT policy clean in ${subjects} file(s)"
exit 0
