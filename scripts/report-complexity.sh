#!/usr/bin/env bash
# report-complexity.sh — R-141: complexity figures of every function in app/
#
# Prints path, function, cyclomatic, cognitive and maintainability index, one
# function per line. A file the analyzer returns no figures for fails the run.
# The limits live elsewhere: clippy holds the cognitive one,
# check-complexity-ratchet.sh the cyclomatic one.
#
# Usage: scripts/report-complexity.sh
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

failed=0
while IFS= read -r file; do
  figures="$(rust-code-analysis-cli --metrics --output-format json --paths "${file}")"
  if [ -z "${figures}" ]; then
    printf '[R-141] %s: the analyzer cannot read it\n' "${file}" >&2
    failed=1
    continue
  fi
  jq -r --arg file "${file}" '
    .. | objects | select(.kind == "function" and .name != "<anonymous>")
    | [$file, .name, .metrics.cyclomatic.sum, .metrics.cognitive.sum, (.metrics.mi.mi_original | floor)]
    | @tsv' <<<"${figures}"
done < <(find app -name target -prune -o -name '*.rs' -print | LC_ALL=C sort)

exit "${failed}"
