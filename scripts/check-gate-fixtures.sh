#!/usr/bin/env bash
# R-129: every check fails on its planted violation fixture and passes on its clean one
# Fits: any
#
# R-129 — every check is proven able to fail.
#
# A check nobody has seen fail is indistinguishable from a check that is
# switched off. Every other script under `scripts/` reports zero violations
# today; that is either because the repository is clean or because the script
# looks in the wrong place, and from the outside the two are the same line of
# output. This one tells them apart.
#
# Each check owns a pair of trees under `tests/gate_fixtures/<check>/`:
#
#   violation/   one planted breach of the rule. Running the check against
#                this tree must fail, and must say the thing `expect.txt`
#                says it will — a check that fails for an unrelated reason
#                has still not been proven to see the breach.
#   clean/       the same tree with the breach removed. Running the check
#                against it must pass, which is what keeps a check from
#                earning its violation half by failing on everything.
#
# A check is pointed at a tree by `QA_ROOT`, which every check reads in place
# of the repository root. The trees are copied to a scratch directory before a
# run, because a check is entitled to write nothing and this way it cannot.
#
# Fixture files carry a trailing `.fixture`, stripped on copy. A fixture is
# deliberately broken code in a repository whose gate scans every file it can
# find, and `bad_name.rs` under `tests/` would be a violation of the real
# repository rather than of the fixture's. The suffix makes the planted breach
# invisible to everything except this harness. It goes on directories too when a
# check keys on a directory name — R-019 flags every `migrations/` in the tree,
# so a fixture's is `migrations.fixture/`. Stripping runs depth-first, so a
# suffixed directory and the suffixed files inside it both come out named right.
#
# A check that compares with git history (a merge base) gets its history from
# a `fixture-setup.sh` at the tree's root: the harness runs it in the fresh
# repository, then deletes it, before the check runs.
#
# A check with no pair needs a row in `tests/gate_fixtures/exempt.tsv` saying
# why — the same bargain `rules.tsv` strikes with a rule the gate cannot
# enforce. The exemptions are the checks whose subject is this repository
# itself (its git configuration, its `qa.sh`, its registry): pointing them at
# a copied tree would prove nothing about the thing they actually inspect.
#
# Vacuous: never. Every check-*.sh is either paired or exempt.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"

readonly FIXTURES="${project_root}/tests/gate_fixtures"
readonly EXEMPT="${FIXTURES}/exempt.tsv"
SELF="$(basename "${BASH_SOURCE[0]}")"
readonly SELF

violations=0
fail() {
  echo "[R-129] $*"
  violations=$((violations + 1))
}

[[ -d "${FIXTURES}" ]] || {
  echo "[R-129] tests/gate_fixtures/ is missing"; exit 1
}

exempt_rows=""
if [[ -f "${EXEMPT}" ]]; then
  exempt_rows="$(grep -vE '^[[:space:]]*(#|$)' "${EXEMPT}" || true)"
fi

exempt_names=""
while IFS= read -r row; do
  [[ -n "${row}" ]] || continue
  name="$(cut -f1 <<<"${row}")"
  reason="$(cut -f2 <<<"${row}")"
  [[ -n "${reason}" && "${reason}" != "${row}" ]] \
    || fail "${name} is exempt in exempt.tsv but the row carries no reason"
  [[ -f "${script_dir}/${name}" ]] \
    || fail "exempt.tsv exempts ${name}, which is not a check in scripts/"
  if [[ -d "${FIXTURES}/${name%.sh}" ]]; then
    fail "${name} is exempt in exempt.tsv and also has fixtures; it cannot be both"
  fi
  exempt_names="${exempt_names}${name}"$'\n'
done <<<"${exempt_rows}"

materialize() {
  local tree="$1" work="$2"
  cp -R "${tree}/." "${work}/"
  while IFS= read -r staged; do
    [[ -n "${staged}" ]] || continue
    mv "${staged}" "${staged%.fixture}"
  done < <(find "${work}" -name '*.fixture' | LC_ALL=C sort -r)
  git init -q "${work}" >/dev/null 2>&1 || true
  if [[ -f "${work}/fixture-setup.sh" ]]; then
    (cd "${work}" && bash fixture-setup.sh) >/dev/null
    rm "${work}/fixture-setup.sh"
  fi
  git -C "${work}" add -A >/dev/null 2>&1 || true
}

run_against() {
  local checker="$1" tree="$2" work rc=0 output
  work="$(cd "$(mktemp -d "${TMPDIR:-/tmp}/qa-fixture.XXXXXX")" && pwd -P)"
  materialize "${tree}" "${work}"
  output="$(cd "${work}" && QA_ROOT="${work}" "${checker}" 2>&1)" || rc=$?
  rm -rf "${work}"
  printf '%s\n%s\n' "${rc}" "${output}"
}

probe_pair() {
  local checker="$1" group="$2" name="$3" expect="${2}/expect.txt"
  local result rc output wanted missed=0

  result="$(run_against "${checker}" "${group}/violation")"
  rc="$(head -1 <<<"${result}")"
  output="$(tail -n +2 <<<"${result}")"

  if [[ "${rc}" -eq 0 ]]; then
    echo "[R-129] ${name}: passed its own violation fixture, so nothing proves it can see the breach"
    printf '%s\n' "${output}" | sed 's/^/        /'
  else
    while IFS= read -r wanted; do
      [[ -n "${wanted}" ]] || continue
      case "${wanted}" in \#*) continue ;; esac
      if ! grep -qF -- "${wanted}" <<<"${output}"; then
        echo "[R-129] ${name}: failed its violation fixture, but never said '${wanted}' — it may be failing for another reason"
        missed=1
      fi
    done <"${expect}"
    [[ "${missed}" -eq 0 ]] || printf '%s\n' "${output}" | sed 's/^/        /'
  fi

  result="$(run_against "${checker}" "${group}/clean")"
  rc="$(head -1 <<<"${result}")"
  output="$(tail -n +2 <<<"${result}")"

  if [[ "${rc}" -ne 0 ]]; then
    echo "[R-129] ${name}: failed its own clean fixture, so its violation half proves nothing"
    printf '%s\n' "${output}" | sed 's/^/        /'
  fi
}

paired=0
exempted=0

probes="$(mktemp -d "${TMPDIR:-/tmp}/qa-fixture-probes.XXXXXX")"
trap 'rm -rf "${probes}"' EXIT
probed=""

for checker in "${script_dir}"/check-*.sh; do
  [[ -f "${checker}" ]] || continue
  name="$(basename "${checker}")"
  [[ "${name}" != "${SELF}" ]] || continue

  if grep -qxF "${name}" <<<"${exempt_names}"; then
    exempted=$((exempted + 1))
    continue
  fi

  group="${FIXTURES}/${name%.sh}"
  if [[ ! -d "${group}" ]]; then
    fail "${name} has neither fixtures under tests/gate_fixtures/${name%.sh}/ nor a row in exempt.tsv"
    continue
  fi

  missing=0
  for tree in violation clean; do
    [[ -d "${group}/${tree}" ]] || {
      fail "${name}: tests/gate_fixtures/${name%.sh}/${tree}/ is missing"
      missing=1
    }
  done
  [[ -f "${group}/expect.txt" ]] || {
    fail "${name}: tests/gate_fixtures/${name%.sh}/expect.txt is missing"
    missing=1
  }
  [[ "${missing}" -eq 0 ]] || continue

  paired=$((paired + 1))
  probed="${probed}${name}"$'\n'
  probe_pair "${checker}" "${group}" "${name}" >"${probes}/${name}" 2>&1 &
done

wait

while IFS= read -r name; do
  [[ -n "${name}" ]] || continue
  [[ -s "${probes}/${name}" ]] || continue
  cat "${probes}/${name}"
  violations=$((violations + $(grep -c '^\[R-129\] ' "${probes}/${name}" || true)))
done <<<"${probed}"

for group in "${FIXTURES}"/*/; do
  [[ -d "${group}" ]] || continue
  name="$(basename "${group}").sh"
  [[ -f "${script_dir}/${name}" ]] \
    || fail "tests/gate_fixtures/$(basename "${group}")/ has fixtures for ${name}, which is not a check in scripts/"
done

if [[ "${violations}" -gt 0 ]]; then
  echo "[FAIL] R-129: ${violations} fixture failure(s)"
  exit 1
fi

echo "[ OK ] R-129: ${paired} check(s) proven able to fail, ${exempted} exempt"
exit 0
