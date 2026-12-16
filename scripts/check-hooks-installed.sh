#!/usr/bin/env bash
# R-128: the two git hooks of this project are installed, and no hook runs the gate
# Fits: any
#
#
# check-hooks-installed.sh — R-128, as this project decided it.
#
# The full gate runs once per change, before the merge. The hooks guard only
# what cannot be taken back later: a secret in the history and a commit message
# of the wrong form. This asserts that:
#
#   1. `core.hooksPath` points at the committed hooks directory. A repository
#      where it is unset runs `.git/hooks`, which a clone creates empty.
#   2. `pre-commit` and `commit-msg` exist and are executable. Git skips a
#      non-executable hook without a word.
#   3. `pre-commit` scans the staged changes with gitleaks, and `commit-msg`
#      refuses free text and accepts a Conventional Commit.
#   4. There is no `pre-push` hook and no hook after an agent's write.
#   5. The single-file mode exists, for a check of one file by hand.
#
# The failure message names `scripts/install-hooks.sh` — a check that reports a
# problem without its one-command fix has only made the day worse.
#
# Vacuous: not a git repository → exit 0. Nothing can be installed into a
# checkout that is not one, and a tarball of the sources is not a violation.
#
# Usage: scripts/check-hooks-installed.sh
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly HOOKS_DIR=".githooks"
readonly INSTALLER="scripts/install-hooks.sh"
readonly REQUIRED_HOOKS=("pre-commit" "commit-msg")
readonly UNWANTED_HOOK="${HOOKS_DIR}/pre-push"
readonly AGENT_SETTINGS=".claude/settings.json"

violations=0
fail() {
  echo "[R-128] $*"
  violations=$((violations + 1))
}

accepts() {
  "${HOOKS_DIR}/commit-msg" <(printf '%s\n' "$1") >/dev/null 2>&1
}

if ! git rev-parse --git-dir >/dev/null 2>&1; then
  echo "[ OK ] R-128: not a git checkout, so there are no hooks to install (vacuous)"
  exit 0
fi

configured="$(git config --get core.hooksPath || true)"
if [ "${configured}" != "${HOOKS_DIR}" ]; then
  if [ -z "${configured}" ]; then
    fail "core.hooksPath is unset, so no hook ever runs — install them with \`${INSTALLER}\`"
  else
    fail "core.hooksPath is \"${configured}\", not \"${HOOKS_DIR}\" — install the repository's own hooks with \`${INSTALLER}\`"
  fi
fi

for hook in "${REQUIRED_HOOKS[@]}"; do
  path="${HOOKS_DIR}/${hook}"
  if [ ! -f "${path}" ]; then
    fail "${path} is missing, so nothing guards ${hook}"
  elif [ ! -x "${path}" ]; then
    fail "${path} is not executable, and git skips a hook it cannot run — \`${INSTALLER}\` fixes this"
  fi
done

if [ -f "${HOOKS_DIR}/pre-commit" ]; then
  grep -qE '^gitleaks git .*--staged' "${HOOKS_DIR}/pre-commit" \
    || fail "${HOOKS_DIR}/pre-commit never scans the staged changes with gitleaks"
  if grep -qE '^[^#]*qa\.sh' "${HOOKS_DIR}/pre-commit"; then
    fail "${HOOKS_DIR}/pre-commit runs scripts/qa.sh; the gate runs once per change, not on every commit"
  fi
fi

if [ -x "${HOOKS_DIR}/commit-msg" ]; then
  if accepts "some free text"; then
    fail "${HOOKS_DIR}/commit-msg accepts a message that is not a Conventional Commit"
  fi
  accepts "feat(parser): keep the last line" \
    || fail "${HOOKS_DIR}/commit-msg refuses a Conventional Commit"
fi

[ ! -e "${UNWANTED_HOOK}" ] \
  || fail "${UNWANTED_HOOK} exists; the gate runs once per change, before the merge, not on a push"

if [ -f "${AGENT_SETTINGS}" ] && grep -q '"PostToolUse"' "${AGENT_SETTINGS}"; then
  fail "${AGENT_SETTINGS} registers a hook after a write; this project has none"
fi

grep -q -- '--file' scripts/qa.sh \
  || fail "scripts/qa.sh has no --file mode, so one file cannot be checked by hand"

if [ "${violations}" -gt 0 ]; then
  echo "[FAIL] R-128: ${violations} hook problem(s) — \`${INSTALLER}\` installs the git hooks"
  exit 1
fi

echo "[ OK ] R-128: hooks installed (${REQUIRED_HOOKS[*]}), single-file mode available"
exit 0
