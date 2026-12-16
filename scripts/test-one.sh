#!/usr/bin/env bash
# test-one.sh — runs the unit, integration or E2E test whose name holds <name>
#
# A name that matches no test and no scenario fails: a typo must not look like
# a passed test. The scenario runner passes when nothing matches, so the
# scenario names are looked up in the .feature files first.
#
# Usage: scripts/test-one.sh <name>
set -euo pipefail

readonly NEXTEST_NO_TESTS_RUN=4

name="${1:-}"
[ -n "${name}" ] || {
  echo "usage: scripts/test-one.sh <name>" >&2
  exit 2
}

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"

ran=0
status=0
(cd "${project_root}/app/app" && cargo nextest run --workspace --locked --no-tests=fail -- "${name}") || status=$?
case "${status}" in
  0) ran=1 ;;
  "${NEXTEST_NO_TESTS_RUN}") ;;
  *) exit "${status}" ;;
esac

scenarios="$(grep -rhE '^[[:space:]]*(Scenario|Scenario Outline|Example):' "${project_root}/app/e2e/tests/features" | sed -E 's/^[^:]*:[[:space:]]*//')"
if grep -qF -- "${name}" <<<"${scenarios}"; then
  "${script_dir}/run-e2e.sh" "${name}"
  ran=1
fi

if [ "${ran}" -eq 0 ]; then
  printf 'test-one: no test and no scenario has "%s" in its name\n' "${name}" >&2
  exit 1
fi
