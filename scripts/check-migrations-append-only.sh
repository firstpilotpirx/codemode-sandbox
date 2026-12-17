#!/usr/bin/env bash
# R-172: an applied migration file edited or deleted since the merge base
# Fits: any
#
#
# check-migrations-append-only.sh — R-172: a migration, once on the base
# branch, is never edited or deleted; a change adds a new migration instead.
#
# The base is `QA_BASE` when set, else the merge base of HEAD with
# `origin/main`, `origin/master`, `main` or `master`, the first that exists,
# else HEAD itself (a fresh repository). The working tree, staged changes
# included, is compared with it.
#
# Folders: every `db/changelog/`, `migrations/` and `drizzle/` folder at any
# depth. An added file passes; a modified, deleted or renamed one fails and
# is named. Drizzle's `meta/_journal.json` and snapshots are rewritten by
# `drizzle-kit generate` on every new migration, so `drizzle/meta/` is skipped.
#
# Usage: scripts/check-migrations-append-only.sh
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

migration_base() {
  local candidate
  if [ -n "${QA_BASE:-}" ]; then
    printf '%s' "${QA_BASE}"
    return 0
  fi
  for candidate in origin/main origin/master main master; do
    if git rev-parse --verify --quiet "${candidate}^{commit}" >/dev/null; then
      git merge-base HEAD "${candidate}" && return 0
    fi
  done
  git rev-parse --verify --quiet HEAD
}

if ! git rev-parse --verify --quiet HEAD >/dev/null 2>&1; then
  printf '[ OK ] R-172: no commit yet, so no applied migration\n'
  exit 0
fi

base="$(migration_base)"
violations=0
while IFS=$'\t' read -r status path; do
  [ -n "${status}" ] || continue
  case "/${path}" in
    */drizzle/meta/*) continue ;;
    */db/changelog/* | */migrations/* | */drizzle/*) ;;
    *) continue ;;
  esac
  case "${status}" in
    M*) printf '[R-172] %s: an applied migration was edited; add a new migration instead\n' "${path}" ;;
    D*) printf '[R-172] %s: an applied migration was deleted; add a new migration that reverts it\n' "${path}" ;;
    *) continue ;;
  esac
  violations=$((violations + 1))
done < <(git diff --name-status --no-renames "${base}" --)

if [ "${violations}" -gt 0 ]; then
  printf '[FAIL] R-172: %s applied migration(s) changed since %s\n' "${violations}" "$(git rev-parse --short "${base}")"
  exit 1
fi
printf '[ OK ] R-172: every migration on the base is unchanged\n'
