#!/usr/bin/env bash
# run-e2e.sh — builds the program and runs the scenarios of app/e2e on it
#
# The scenarios read the program's path from SUT_BIN, the version it must
# report from EXPECTED_VERSION and the folder of this run from E2E_HOME. The
# folder is short, since a socket path has at most 104 bytes, and holds the
# test source; the scenarios prepare the program in it, which needs the
# network. A hung run is killed after HANG_SECONDS; the builds are outside that
# limit. At the end every process whose command names the folder is killed, and
# one that the scenarios left makes the run fail.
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
cargo build --locked --package sources --example test_source
built="$(cargo metadata --locked --no-deps --format-version 1 | jq -r .target_directory)/debug"
SUT_BIN="${built}/codemode-sandbox"
export SUT_BIN

cd "${project_root}/app/e2e"
cargo test --locked --test cucumber_e2e --no-run

E2E_HOME="$(mktemp -d /tmp/cms-e2e.XXXXXX)"
export E2E_HOME
clean_up() {
  pkill -KILL -f "${E2E_HOME}" || true
  rm -rf "${E2E_HOME}"
}
trap clean_up EXIT
cp "${built}/examples/test_source" "${E2E_HOME}/test_source"

run=(cargo test --locked --test cucumber_e2e)
if [ $# -gt 0 ]; then
  pattern="$(perl -e '$_ = shift; s/([][\\.^\$*+?(){}|])/\\$1/g; print' -- "$1")"
  run+=(-- --name "${pattern}")
fi

perl -e 'alarm shift; exec @ARGV or die "exec $ARGV[0]: $!\n"' -- "${HANG_SECONDS}" "${run[@]}"

if left="$(pgrep -fl "${E2E_HOME}")"; then
  printf 'run-e2e: the scenarios left processes running:\n%s\n' "${left}" >&2
  exit 1
fi
