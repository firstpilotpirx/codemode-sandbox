#!/usr/bin/env bash
# count-unsafe.sh — R-144: the `unsafe` uses of our own crates never rise
#
# cargo-geiger counts the unsafe functions, expressions, impls, traits and
# methods of each crate of app/app; `metrics/unsafe.tsv` records the count per
# crate (crate, count). A crate above its record fails, a crate with no record
# has a record of zero, and a lower count must be written back.
#
# cargo-geiger wipes the build folder it uses, so it gets its own: in the shared
# one every later stage would build all dependencies again. Its report holds the
# crates the judged one depends on too; a crate an earlier report holds is read
# from there.
#
# Usage: scripts/count-unsafe.sh [--write]
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
readonly RECORD="metrics/unsafe.tsv"

report_of() {
  local manifest="$1" output
  output="$(CARGO_TARGET_DIR="app/app/target/geiger" cargo geiger --quiet --locked --output-format Json --manifest-path "${manifest}" 2>&1)" || {
    printf '%s\n' "${output}" >&2
    return 1
  }
  grep '^{"packages"' <<<"${output}"
}

count_in() {
  local name="$1" reports="$2"
  jq -ers --arg name "${name}" '
    [.[].packages[] | select(.package.id.name == $name)
    | [.unsafety.used, .unsafety.unused | .[].unsafe_] | add][0]' <<<"${reports}"
}

measured=""
reports=""
while IFS=$'\t' read -r name manifest; do
  if ! count="$(count_in "${name}" "${reports}")"; then
    reports="${reports}$(report_of "${manifest}")"$'\n'
    count="$(count_in "${name}" "${reports}")"
  fi
  measured="${measured}${name}"$'\t'"${count}"$'\n'
done < <(cargo metadata --locked --no-deps --format-version 1 --manifest-path app/app/Cargo.toml \
  | jq -r '.packages[] | [.name, .manifest_path] | @tsv' | LC_ALL=C sort)

if [ "${1:-}" = "--write" ]; then
  mkdir -p "$(dirname "${RECORD}")"
  printf '%s' "${measured}" >"${RECORD}"
  echo "wrote ${RECORD}"
  exit 0
fi

failed=0
while IFS=$'\t' read -r name count; do
  [ -n "${name}" ] || continue
  recorded="$(awk -F'\t' -v name="${name}" '$1 == name { print $2 }' "${RECORD}")"
  recorded="${recorded:-0}"
  printf '%s: %s unsafe use(s), record %s\n' "${name}" "${count}" "${recorded}"
  if [ "${count}" -gt "${recorded}" ]; then
    printf '[R-144] %s rose from %s to %s unsafe use(s)\n' "${name}" "${recorded}" "${count}" >&2
    failed=1
  elif [ "${count}" -lt "${recorded}" ]; then
    printf '[R-144] %s fell to %s unsafe use(s): run scripts/count-unsafe.sh --write\n' "${name}" "${count}" >&2
    failed=1
  fi
done <<<"${measured}"

exit "${failed}"
