#!/usr/bin/env bash
# R-096: every registry rule has a verdict in rules.tsv and every check script has a rule
# Fits: any
#
# R-096 — every rule has a verdict, every check has a rule.
#
# `enforcement-spec.md` opens with a binding contract: every rule MUST be
# mechanically enforceable, and a rule the tools cannot express MUST be flagged
# as a gap rather than quietly demoted to something an agent is asked to
# remember. This is the check that makes that contract a contract. Without it
# the registry is a document, and a document cannot fail.
#
# Four comparisons, none of which anything else makes:
#
#   registry → ledger   a rule with no recorded verdict fails. A rule added
#                       upstream turns this repository red until somebody
#                       decides what it means here — which is the point.
#   ledger → registry   a verdict for a rule that does not exist fails, so a
#                       renumbering cannot leave a row pointing at nothing.
#   ledger → disk       the named check must exist, be executable, and name the
#                       rule itself. Otherwise this file would be a claim about
#                       the gate rather than a description of it.
#   disk → ledger       every `scripts/check-*.sh` must be named by some row, so
#                       a check cannot exist without a rule that justifies it,
#                       and every rule id a script prints must be registered.
#
# The ledger is `scripts/rules.tsv`; its header explains the verdicts.
#
# The registry is the project's own `docs/enforcement-spec.md` (`RULE_REGISTRY`
# names another file). A project with no registry of its own has nothing to
# compare yet: the check passes with a note, never against the kit's registry.
#
# Vacuous: no registry → exit 0.
set -euo pipefail

project_root="${QA_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
script_dir="${project_root}/scripts"

readonly REGISTRY="${RULE_REGISTRY:-${project_root}/docs/enforcement-spec.md}"
readonly LEDGER="${script_dir}/rules.tsv"

if [[ ! -f "${REGISTRY}" ]]; then
  echo "[ OK ] R-096: no rule registry at ${REGISTRY#"${project_root}/"} (vacuous)"
  exit 0
fi
[[ -f "${LEDGER}" ]] || {
  echo "[R-096] ${LEDGER#"${project_root}/"} is missing"; exit 1
}

violations=0
fail() {
  echo "[R-096] $*"
  violations=$((violations + 1))
}

id_pattern_for() { printf '(^|[^0-9A-Za-z-])%s([^0-9]|$)' "$1"; }

registry_ids="$(grep -oE '^#### R-[0-9]{3}' "${REGISTRY}" | awk '{print $2}' | LC_ALL=C sort)"
registered="$(printf '%s\n' "${registry_ids}" | sed '/^$/d' | wc -l | tr -d ' ')"

while IFS= read -r duplicate; do
  [[ -n "${duplicate}" ]] || continue
  fail "${duplicate} is registered more than once in enforcement-spec.md"
done < <(printf '%s\n' "${registry_ids}" | LC_ALL=C uniq -d)

rows="$(grep -vE '^[[:space:]]*(#|$)' "${LEDGER}" || true)"
ledger_ids="$(printf '%s\n' "${rows}" | cut -f1 | sed '/^$/d' | LC_ALL=C sort)"

while IFS= read -r duplicate; do
  [[ -n "${duplicate}" ]] || continue
  fail "${duplicate} has more than one row in rules.tsv"
done < <(printf '%s\n' "${ledger_ids}" | LC_ALL=C uniq -d)

while IFS= read -r id; do
  [[ -n "${id}" ]] || continue
  fail "${id} is registered in enforcement-spec.md but has no verdict in rules.tsv"
done < <(LC_ALL=C comm -23 <(printf '%s\n' "${registry_ids}" | LC_ALL=C uniq) \
  <(printf '%s\n' "${ledger_ids}" | LC_ALL=C uniq))

while IFS= read -r id; do
  [[ -n "${id}" ]] || continue
  fail "rules.tsv records a verdict for ${id}, which enforcement-spec.md does not hold"
done < <(LC_ALL=C comm -13 <(printf '%s\n' "${registry_ids}" | LC_ALL=C uniq) \
  <(printf '%s\n' "${ledger_ids}" | LC_ALL=C uniq))

named_checks=""
counted=0

while IFS= read -r row; do
  [[ -n "${row}" ]] || continue
  counted=$((counted + 1))

  fields="$(awk -F'\t' '{print NF}' <<<"${row}")"
  [[ "${fields}" -ge 3 && "${fields}" -le 4 ]] \
    || {
      fail "row '${row}' has ${fields} tab-separated field(s); 3 or 4 are expected"; continue
    }

  id="$(cut -f1 <<<"${row}")"
  verdict="$(cut -f2 <<<"${row}")"
  check="$(cut -f3 <<<"${row}")"
  reason="$(cut -f4 <<<"${row}")"

  case "${verdict}" in
    enforced | new | vacuous | gap | out-of-scope) ;;
    *)
      fail "${id}: '${verdict}' is not one of enforced, new, vacuous, gap, out-of-scope"
      continue
      ;;
  esac

  case "${verdict}" in
    vacuous | gap | out-of-scope)
      [[ -n "${reason}" ]] || fail "${id}: a ${verdict} verdict must carry a reason"
      ;;
  esac

  case "${check}" in
    -)
      case "${verdict}" in
        gap | out-of-scope) ;;
        *) fail "${id}: a ${verdict} verdict names no check; only gap and out-of-scope may" ;;
      esac
      ;;
    "cargo clippy")
      if ! grep -qE "$(id_pattern_for "${id}")" "${project_root}/clippy.toml" "${project_root}/Cargo.toml"; then
        fail "${id}: enforced by clippy, but neither clippy.toml nor Cargo.toml names it"
      fi
      ;;
    *)
      path="${project_root}/${check}"
      if [[ ! -f "${path}" ]]; then
        fail "${id}: names ${check}, which does not exist"
        continue
      fi
      [[ -x "${path}" ]] || fail "${id}: ${check} is not executable, so the runner refuses to run"
      grep -qE "$(id_pattern_for "${id}")" "${path}" \
        || fail "${id}: ${check} exists but never mentions ${id}"
      named_checks="${named_checks}${check}"$'\n'
      ;;
  esac
done <<<"${rows}"

named_checks="$(printf '%s' "${named_checks}" | sed '/^$/d' | LC_ALL=C sort -u)"

for path in "${script_dir}"/check-*.sh; do
  [[ -f "${path}" ]] || continue
  rel="${path#"${project_root}/"}"
  grep -qxF "${rel}" <<<"${named_checks}" \
    || fail "${rel} is run by the gate but no rule in rules.tsv claims it"
done

while IFS= read -r mentioned; do
  [[ -n "${mentioned}" ]] || continue
  grep -qxF "${mentioned}" <<<"${registry_ids}" \
    || fail "${mentioned} is named by a gate script but is not registered in enforcement-spec.md"
done < <(
  grep -rhoE 'R-[0-9]{3}' "${script_dir}"/check-*.sh "${script_dir}"/run-*.sh \
    "${script_dir}"/qa.sh "${script_dir}"/lib/*.sh 2>/dev/null \
    | LC_ALL=C sort -u
)

if [[ "${violations}" -gt 0 ]]; then
  echo "[FAIL] R-096: ${violations} rule/check mismatch(es)"
  exit 1
fi

tally() { printf '%s\n' "${rows}" | cut -f2 | grep -cx "$1" || true; }

echo "[ OK ] R-096: ${registered} rule(s), ${counted} verdict(s) — $(tally enforced) enforced, $(tally new) new, $(tally vacuous) vacuous, $(tally gap) gap, $(tally out-of-scope) out of scope"
exit 0
