#!/usr/bin/env bash
# R-122, R-123: one rust-toolchain.toml at the root, every member inherits the workspace lints and profile
# Fits: rust
#
# R-122, R-123 — Build conventions and toolchain pinned identically everywhere.
#
# R-122  build-convention profiles applied to one root apply to every root
# R-123  the build-wrapper version is identical across all roots
#
# The registry states these for repositories with several independent build
# roots — a Gradle app beside a pnpm frontend beside a load-test project. Cargo
# gives them a sharper form, because a workspace has one place where these
# things are allowed to be said:
#
#   R-123  `rust-toolchain.toml` at the workspace root pins the toolchain for
#          every member. A second one anywhere else overrides it silently for
#          that directory, so the check is: exactly one, at the root.
#   R-122  `[profile.*]` in a member manifest is ignored by Cargo with a
#          warning — the profile that actually applies is the workspace's. A
#          member that declares one has a convention that looks applied and is
#          not. Likewise `[lints]`: a member must inherit the workspace's
#          (`workspace = true`) rather than keep a private set, or the lint
#          budget differs per crate.
#
# A manifest that is only a workspace root (`[workspace]`, no `[package]`) is
# where the conventions are declared, not a member: it is skipped wherever it
# sits. SKIPPED_FOLDERS hold no code of this gate.
#
# A root of another kind (a `package.json` or a `gradlew` beside `Cargo.toml`)
# is named in the output, not failed: its own stack checks its parity.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

readonly SKIPPED_FOLDERS=(spikes .worktrees .claude/worktrees)
violations=0

skipped=()
for folder in "${SKIPPED_FOLDERS[@]}"; do
  skipped+=(-path "${project_root}/${folder}" -o)
done

pins=()
while IFS= read -r pin; do
  pins+=("${pin}")
done < <(
  find "${project_root}" \( "${skipped[@]}" -name target \) -prune \
    -o \( -name 'rust-toolchain.toml' -o -name 'rust-toolchain' \) -print | LC_ALL=C sort
)

if [[ ${#pins[@]} -eq 0 ]]; then
  echo "[R-123] no rust-toolchain.toml — the toolchain is whatever each machine happens to have"
  violations=$((violations + 1))
else
  root_pin=""
  for pin in "${pins[@]}"; do
    rel="${pin#"${project_root}/"}"
    case "${rel}" in
      rust-toolchain.toml | rust-toolchain)
        root_pin="${pin}"
        ;;
      *)
        echo "[R-123] ${rel} overrides the workspace toolchain for its directory"
        violations=$((violations + 1))
        ;;
    esac
  done

  if [[ -z "${root_pin}" ]]; then
    echo "[R-123] a toolchain pin exists but not at the workspace root"
    violations=$((violations + 1))
  else
    channel="$(awk -F'"' '/^[[:space:]]*channel[[:space:]]*=/ {print $2; exit}' "${root_pin}")"
    if [[ -z "${channel}" ]]; then
      echo "[R-123] ${root_pin#"${project_root}/"} names no channel"
      violations=$((violations + 1))
    elif [[ "${channel}" == stable || "${channel}" == beta || "${channel}" == nightly ]]; then
      echo "[R-123] the toolchain is pinned to '${channel}', which is a moving target; exact-versions.md wants a version"
      violations=$((violations + 1))
    else
      echo "  toolchain pinned to ${channel}"
    fi
  fi
fi

members=0
while IFS= read -r manifest; do
  rel="${manifest#"${project_root}/"}"
  if grep -qE '^\[workspace\]' "${manifest}" && ! grep -qE '^\[package\]' "${manifest}"; then
    continue
  fi
  members=$((members + 1))

  if grep -qE '^\[profile\.' "${manifest}"; then
    echo "[R-122] ${rel} declares a [profile.*] section; Cargo ignores it and the workspace profile applies instead"
    violations=$((violations + 1))
  fi

  if grep -qE '^\[lints' "${manifest}"; then
    if ! grep -qE '^\[lints\]' "${manifest}" || ! grep -qE '^workspace[[:space:]]*=[[:space:]]*true' "${manifest}"; then
      echo "[R-122] ${rel} keeps a private lint set instead of inheriting the workspace's"
      violations=$((violations + 1))
    fi
  else
    echo "[R-122] ${rel} inherits no lints; add [lints] workspace = true"
    violations=$((violations + 1))
  fi
done < <(
  find "${project_root}" \( "${skipped[@]}" -name target \) -prune -o -name Cargo.toml -print | LC_ALL=C sort
)

while IFS= read -r foreign; do
  rel="${foreign#"${project_root}/"}"
  echo "  ${rel} is a build root of another kind; its own stack checks its parity"
done < <(
  find "${project_root}" -maxdepth 3 \
    \( "${skipped[@]}" -name node_modules -o -name target -o -name .git \) -prune -o \
    -type f \( -name 'package.json' -o -name 'gradlew' -o -name 'pyproject.toml' -o -name 'go.mod' \) -print 2>/dev/null
)

if [[ "${violations}" -gt 0 ]]; then
  echo "[FAIL] R-122/R-123: ${violations} parity violation(s)"
  exit 1
fi

echo "[ OK ] R-122/R-123: one toolchain pin, ${members} member(s) inheriting the workspace's conventions"
exit 0
