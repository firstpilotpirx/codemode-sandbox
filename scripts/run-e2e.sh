#!/usr/bin/env bash
# run-e2e.sh — builds the program and runs the scenarios of app/e2e on it
#
# The scenarios read the program's path from SUT_BIN and the version it must
# report from EXPECTED_VERSION. A hung run is killed after HANG_SECONDS; the
# builds are outside that limit.
#
# Usage: scripts/run-e2e.sh          every scenario but those tagged @wip
#        scripts/run-e2e.sh <name>   the scenarios whose name holds <name>
set -euo pipefail

readonly HANG_SECONDS=300

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"

EXPECTED_VERSION="$("${script_dir}/app-version.sh")"
export EXPECTED_VERSION

cd "${project_root}/app/app"
cargo build --locked
SUT_BIN="$(cargo metadata --locked --no-deps --format-version 1 | jq -r .target_directory)/debug/codemode-sandbox"
export SUT_BIN

cd "${project_root}/app/e2e"
cargo test --locked --test cucumber_e2e --no-run

run=(cargo test --locked --test cucumber_e2e)
if [ $# -gt 0 ]; then
  pattern="$(perl -e '$_ = shift; s/([][\\.^\$*+?(){}|])/\\$1/g; print' -- "$1")"
  run+=(-- --name "${pattern}")
fi

perl -e 'alarm shift; exec @ARGV or die "exec $ARGV[0]: $!\n"' -- "${HANG_SECONDS}" "${run[@]}"
