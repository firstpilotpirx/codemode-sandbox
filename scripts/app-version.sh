#!/usr/bin/env bash
# app-version.sh — prints the program's version, read from the version file
#
# The version file is `app/app/Cargo.toml`, `version` in `[workspace.package]`.
#
# Usage: scripts/app-version.sh
set -euo pipefail

project_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly VERSION_FILE="${project_root}/app/app/Cargo.toml"

version="$(awk -F'"' '/^\[/ { section = $0 } section == "[workspace.package]" && /^version = / { print $2; exit }' "${VERSION_FILE}")"

if [ -z "${version}" ]; then
  echo "app-version.sh: no version in [workspace.package] of app/app/Cargo.toml" >&2
  exit 1
fi
printf '%s\n' "${version}"
