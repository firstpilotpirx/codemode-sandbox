#!/usr/bin/env bash
# R-068: a Rust unit test file that uses a DB driver, the network or testcontainers
# Fits: rust
#
# R-068 — Unit tests are hermetic.
#
# Sibling unit test sources (*_test.rs under components/*/src/ and apps/*/src/,
# not under tests/) MUST NOT import banned non-hermetic deps used for real I/O:
#   sqlx, diesel, redis, mongodb, reqwest, tokio::net, std::net::TcpListener,
#   testcontainers
#
# Allowed: tempfile / tempdir (and other hermetic helpers) — not on the ban list.
# Vacuous: no subject files → exit 0.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

BANNED_RE='(^|[^A-Za-z0-9_])(sqlx|diesel|redis|mongodb|reqwest|testcontainers)([^A-Za-z0-9_]|$)|tokio::net|std::net::TcpListener'

violations=0
subjects=0

check_file() {
  local file="$1"
  local rel hits
  rel="${file#"${project_root}/"}"

  hits="$(grep -nE "${BANNED_RE}" "${file}" || true)"
  if [[ -n "${hits}" ]]; then
    echo "[R-068] Non-hermetic import/use in unit test: ${rel}"
    echo "  Rule: Unit tests MUST NOT use DB drivers, real network I/O, or testcontainers."
    echo "  Banned: sqlx, diesel, redis, mongodb, reqwest, tokio::net, std::net::TcpListener, testcontainers"
    echo "  Allowed: tempfile / tempdir (hermetic FS)."
    echo "  Hits:"
    printf '    %s\n' "${hits//$'\n'/$'\n'    }"
    echo "  Fix: Replace with in-memory fakes/mocks; keep I/O out of *_test.rs."
    violations=$((violations + 1))
  fi
}

scan_tree() {
  local root="$1"
  if [[ ! -d "${root}" ]]; then
    return 0
  fi

  while IFS= read -r -d '' file; do
    if [[ "${file}" == */tests/* ]]; then
      continue
    fi
    subjects=$((subjects + 1))
    check_file "${file}"
  done < <(find "${root}" -type f -name '*_test.rs' -print0)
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
  echo "[FAIL] R-068: ${violations} unit test file(s) with non-hermetic deps (subjects=${subjects})"
  exit 1
fi

echo "[ OK ] R-068: hermetic unit tests in ${subjects} file(s)"
exit 0
