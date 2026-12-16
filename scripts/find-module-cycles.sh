#!/usr/bin/env bash
# find-module-cycles.sh — R-148: no dependency cycle between a crate's modules
#
# `cargo modules --acyclic` counts a method's use of its own type as a cycle
# and ignores the filters, so the module-to-module edges go through tsort,
# which names the cycle.
#
# Usage: scripts/find-module-cycles.sh
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../app/app"

failed=0
crates=0
while IFS=$'\t' read -r package kind target; do
  crates=$((crates + 1))
  select=(--lib)
  [ "${kind}" = lib ] || select=(--bin "${target}")
  graph="$(cargo modules dependencies --package "${package}" "${select[@]}" \
    --no-fns --no-types --no-traits --no-owns --no-externs --no-sysroot)"
  edges="$(sed -n 's/^ *"\([^"]*\)" -> "\([^"]*\)".*/\1 \2/p' <<<"${graph}")"
  if ! cycle="$(tsort <<<"${edges}" 2>&1 >/dev/null)" || [ -n "${cycle}" ]; then
    printf '[R-148] module cycle in %s:\n%s\n' "${package}" "${cycle}" >&2
    failed=1
  fi
done < <(cargo metadata --locked --no-deps --format-version 1 \
  | jq -r '.packages[] | .name as $package | .targets[] | select(.kind[0] == "lib" or .kind[0] == "bin") | [$package, .kind[0], .name] | @tsv')

[ "${failed}" -eq 0 ] || exit 1
printf '[ OK ] R-148: no module cycle in %s crate(s)\n' "${crates}"
