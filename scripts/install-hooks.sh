#!/usr/bin/env bash
# R-128: points git at the hooks the repository carries
# Fits: any
#
#
# install-hooks.sh — R-128: point git at the hooks this repository carries.
#
# `core.hooksPath` rather than copies into `.git/hooks`: a copy is a fork the
# moment the committed hook changes, and nobody diffs `.git/`. One setting, and
# every clone runs the hooks that are in the tree it cloned.
#
# Idempotent by construction — it sets a value and makes files executable, both
# of which are already true on the second run. Run it as often as you like.
#
# Usage: scripts/install-hooks.sh
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"
cd "${project_root}"

readonly HOOKS_DIR=".githooks"

git rev-parse --git-dir >/dev/null 2>&1 \
  || {
    echo "install-hooks.sh: not a git repository" >&2; exit 1
  }

[ -d "${HOOKS_DIR}" ] \
  || {
    echo "install-hooks.sh: ${HOOKS_DIR}/ is missing" >&2; exit 1
  }

chmod +x "${HOOKS_DIR}"/* 2>/dev/null || true

previous="$(git config --local --get core.hooksPath || true)"
git config --local core.hooksPath "${HOOKS_DIR}"

if [ "${previous}" = "${HOOKS_DIR}" ]; then
  echo "[ OK ] hooks already installed: core.hooksPath = ${HOOKS_DIR}"
else
  echo "[ OK ] hooks installed: core.hooksPath = ${HOOKS_DIR}"
  [ -n "${previous}" ] && echo "       (was ${previous})"
fi

for hook in "${HOOKS_DIR}"/*; do
  [ -f "${hook}" ] || continue
  printf '       %s\n' "${hook}"
done

exit 0
