#!/usr/bin/env bash
# R-127: every crate, toolchain, tool install and CI action pins one exact version
# Fits: rust
#
#
# check-exact-versions.sh — R-127: one exact version, everywhere.
#
# `.claude/rules-custom/exact-versions.md` ends its Exceptions section with the
# word "None." A caret requirement is not a version, it is a promise that some
# maintainer's idea of a compatible release will hold; a `stable` toolchain is
# whatever shipped this month; an action on `@v4` is whoever can move that tag.
# None of them survives the question "what exactly did this build use?", asked
# six months from now about a release that broke.
#
# Five arms, because those are the five ways a version enters this repository:
#
#   Cargo manifests    every requirement in every dependency table is `=X.Y.Z`,
#                      and a `git` dependency names a commit, not a branch.
#   toolchain files    `channel` is a three-part version, not a channel name.
#   install scripts    every `cargo install` carries `--version X.Y.Z --locked`.
#   container files    every `FROM` names a digest or an exact numeric tag.
#   CI workflows       every `uses:` names a 40-character commit sha.
#
# The last two have nothing to inspect yet. They are here because the day one
# appears is the day the rule matters, and a check written that day is a check
# written against the file somebody already wrote.
#
# A `{ workspace = true }` entry is not a requirement, it is a reference to one.
# The requirement it points at lives in the workspace manifest and is checked
# there, once, which is the whole reason to inherit.
#
# per-file: Cargo.toml rust-toolchain.toml rust-toolchain *.sh Dockerfile Containerfile *.dockerfile *.yml *.yaml
#
# Usage: scripts/check-exact-versions.sh [file ...]
#
# Paths on argv replace the tree walk: `qa.sh --file` passes what was written,
# and each arm takes the subset of those paths it is about. A path an arm does
# not recognise is not its problem and not a violation.
#
# SKIPPED_FOLDER holds throwaway probes; their versions are theirs.
#
# CARGO_SCAN is an awk program and the messages print backticks as text; a
# per-file pattern is a glob on purpose:
# shellcheck disable=SC2016,SC2053
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly SKIPPED_FOLDER="spikes"

subjects=0
violations=0

given=("$@")

subject_files() {
  local path pattern base

  if [ ${#given[@]} -gt 0 ]; then
    for path in "${given[@]}"; do
      base="${path##*/}"
      for pattern in "$@"; do
        case "${pattern}" in
          */*)
            [[ "${path}" == *${pattern} ]] && {
              printf '%s\n' "${path}"; break
            }
            ;;
          *)
            [[ "${base}" == ${pattern} ]] && {
              printf '%s\n' "${path}"; break
            }
            ;;
        esac
      done
    done | LC_ALL=C sort -u
    return 0
  fi

  if git rev-parse --git-dir >/dev/null 2>&1; then
    git ls-files --cached --others --exclude-standard -- "$@" ":(exclude)${SKIPPED_FOLDER}"
  else
    for pattern in "$@"; do
      find . -type f -name "${pattern##*/}" -not -path './target/*' -not -path './.git/*'
    done | sed 's|^\./||'
  fi | LC_ALL=C sort -u
}

tally() {
  local counted=0 failed=0
  read -r counted failed <<<"$1"
  subjects=$((subjects + counted))
  violations=$((violations + failed))
}

readonly CARGO_SCAN='
function strip(line,   i, c, quoted, out) {
  quoted = 0
  out = ""
  for (i = 1; i <= length(line); i++) {
    c = substr(line, i, 1)
    if (c == "\"") quoted = !quoted
    if (c == "#" && !quoted) break
    out = out c
  }
  return out
}

function quoted_value(fragment,   value) {
  value = fragment
  sub(/^[^"]*"/, "", value)
  sub(/".*$/, "", value)
  return value
}

function exact(requirement) {
  return requirement ~ /^=[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$/
}

function report(file, line, name, why) {
  printf "[R-127] %s:%d: %s — %s\n", file, line, name, why > "/dev/stderr"
  bad++
}

function requirement(file, line, name, req) {
  seen++
  if (!exact(req))
    report(file, line, name, "\"" req "\" is a range, not a version; write \"=X.Y.Z\"")
}

function is_table(s) { return s ~ /(^|\.)(dev-|build-)?dependencies$/ }
function is_entry(s) { return s ~ /(^|\.)(dev-|build-)?dependencies\.[A-Za-z0-9_.-]+$/ }

function flush(   ) {
  if (entry == "") return
  if (!inherited && !local) {
    if (repository) {
      seen++
      if (revision !~ /^[0-9a-f]{40}$/)
        report(entry_file, entry_line, entry,
               "a git dependency is pinned by `rev = \"<40-character sha>\"`, nothing else")
    } else if (version == "") {
      seen++
      report(entry_file, entry_line, entry, "names no version at all")
    } else {
      requirement(entry_file, entry_line, entry, version)
    }
  }
  entry = ""; inherited = 0; local = 0; repository = 0; revision = ""; version = ""
}

FNR == 1 { flush(); section = "" }

{
  line = strip($0)

  if (line ~ /^[[:space:]]*\[/) {
    flush()
    section = line
    sub(/^[[:space:]]*\[+/, "", section)
    sub(/\]+[[:space:]]*$/, "", section)
    if (is_entry(section)) {
      entry = section
      sub(/.*\./, "", entry)
      entry_file = FILENAME
      entry_line = FNR
    }
    next
  }

  if (line ~ /^[[:space:]]*$/) next

  if (entry != "") {
    if (line ~ /^[[:space:]]*workspace[[:space:]]*=[[:space:]]*true/) inherited = 1
    if (line ~ /^[[:space:]]*path[[:space:]]*=/) local = 1
    if (line ~ /^[[:space:]]*git[[:space:]]*=/) repository = 1
    if (match(line, /^[[:space:]]*rev[[:space:]]*=[[:space:]]*"[^"]*"/))
      revision = quoted_value(substr(line, RSTART, RLENGTH))
    if (match(line, /^[[:space:]]*version[[:space:]]*=[[:space:]]*"[^"]*"/))
      version = quoted_value(substr(line, RSTART, RLENGTH))
    next
  }

  if (!is_table(section)) next
  if (match(line, /^[[:space:]]*("[^"]*"|[A-Za-z0-9_-]+)[[:space:]]*=/) == 0) next

  name = substr(line, RSTART, RLENGTH)
  sub(/[[:space:]]*=$/, "", name)
  gsub(/^[[:space:]]*|"/, "", name)
  value = substr(line, RSTART + RLENGTH)

  if (value ~ /^[[:space:]]*"/) {
    requirement(FILENAME, FNR, name, quoted_value(value))
    next
  }

  if (value !~ /^[[:space:]]*\{/) next
  if (value ~ /(^|[^A-Za-z0-9_])workspace[[:space:]]*=[[:space:]]*true/) next
  if (value ~ /(^|[^A-Za-z0-9_])path[[:space:]]*=/) next

  if (value ~ /(^|[^A-Za-z0-9_])git[[:space:]]*=/) {
    seen++
    if (value !~ /(^|[^A-Za-z0-9_])rev[[:space:]]*=[[:space:]]*"[0-9a-f]{40}"/)
      report(FILENAME, FNR, name,
             "a git dependency is pinned by `rev = \"<40-character sha>\"`, nothing else")
    next
  }

  if (match(value, /(^|[^A-Za-z0-9_])version[[:space:]]*=[[:space:]]*"[^"]*"/)) {
    requirement(FILENAME, FNR, name, quoted_value(substr(value, RSTART, RLENGTH)))
    next
  }

  seen++
  report(FILENAME, FNR, name, "names no version at all")
}

END { flush(); printf "%d %d\n", seen, bad }'

manifests=()
while IFS= read -r manifest; do
  [ -n "${manifest}" ] && manifests+=("${manifest}")
done < <(subject_files 'Cargo.toml' '*/Cargo.toml')

if [ ${#manifests[@]} -gt 0 ]; then
  tally "$(awk "${CARGO_SCAN}" "${manifests[@]}")"
fi

while IFS= read -r toolchain; do
  [ -n "${toolchain}" ] || continue
  while IFS= read -r hit; do
    subjects=$((subjects + 1))
    channel="${hit#*\"}"
    channel="${channel%%\"*}"
    case "${channel}" in
      [0-9]*.[0-9]*.[0-9]*) ;;
      *)
        printf '[R-127] %s:%s: toolchain channel "%s" is not an exact version\n' \
          "${toolchain}" "${hit%%:*}" "${channel}" >&2
        violations=$((violations + 1))
        ;;
    esac
  done < <(grep -nE '^[[:space:]]*channel[[:space:]]*=' "${toolchain}" || true)
done < <(subject_files 'rust-toolchain.toml' '*/rust-toolchain.toml' 'rust-toolchain' '*/rust-toolchain')

while IFS= read -r script; do
  [ -n "${script}" ] || continue
  while IFS= read -r hit; do
    number="${hit%%:*}"
    command_line="${hit#*:}"
    subjects=$((subjects + 1))

    pinned=""
    if [[ "${command_line}" =~ --version[[:space:]]+([^[:space:]\"\']+) ]]; then
      pinned="${BASH_REMATCH[1]}"
    fi

    if [[ ! "${pinned}" =~ ^=?[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$ ]]; then
      printf '[R-127] %s:%s: `cargo install` without an exact `--version X.Y.Z`\n' \
        "${script}" "${number}" >&2
      violations=$((violations + 1))
    elif [[ "${command_line}" != *--locked* ]]; then
      printf '[R-127] %s:%s: `cargo install --version %s` without `--locked`\n' \
        "${script}" "${number}" "${pinned}" >&2
      violations=$((violations + 1))
    fi
  done < <(grep -nE '(^[[:space:]]*|["(]|&&[[:space:]]*|;[[:space:]]*|\|[[:space:]]*)cargo install ' "${script}" \
    | grep -v '^[0-9]*:[[:space:]]*#' || true)
done < <(subject_files '*.sh' '*/*.sh')

while IFS= read -r containerfile; do
  [ -n "${containerfile}" ] || continue
  while IFS= read -r hit; do
    subjects=$((subjects + 1))
    number="${hit%%:*}"
    reference="$(printf '%s\n' "${hit#*:}" | awk '{ for (i = 1; i <= NF; i++) if (toupper($i) == "FROM") { print $(i + 1); exit } }')"
    case "${reference}" in
      *@sha256:*) ;;
      *:[0-9]*.[0-9]*.[0-9]*) ;;
      *)
        printf '[R-127] %s:%s: base image "%s" is not a digest or an exact version tag\n' \
          "${containerfile}" "${number}" "${reference}" >&2
        violations=$((violations + 1))
        ;;
    esac
  done < <(grep -niE '^[[:space:]]*FROM[[:space:]]' "${containerfile}" || true)
done < <(subject_files 'Dockerfile' '*/Dockerfile' '*.dockerfile' 'Containerfile' '*/Containerfile')

while IFS= read -r workflow; do
  [ -n "${workflow}" ] || continue
  while IFS= read -r hit; do
    number="${hit%%:*}"
    reference="$(printf '%s\n' "${hit#*:}" | sed -E 's/.*uses:[[:space:]]*//; s/[[:space:]]+#.*$//; s/[[:space:]]*$//; s/^["'"'"']//; s/["'"'"']$//')"
    case "${reference}" in
      ./* | docker://*) continue ;;
    esac
    subjects=$((subjects + 1))
    if [[ ! "${reference##*@}" =~ ^[0-9a-f]{40}$ ]]; then
      printf '[R-127] %s:%s: action "%s" is not pinned to a 40-character commit sha\n' \
        "${workflow}" "${number}" "${reference}" >&2
      violations=$((violations + 1))
    fi
  done < <(grep -nE '^[[:space:]]*-?[[:space:]]*uses:[[:space:]]*[^[:space:]]' "${workflow}" || true)
done < <(subject_files '.github/workflows/*.yml' '.github/workflows/*.yaml')

if [ "${violations}" -gt 0 ]; then
  printf '[FAIL] R-127: %d floating version(s) — exact-versions.md, Exceptions: None\n' \
    "${violations}" >&2
  exit 1
fi

if [ "${subjects}" -eq 0 ]; then
  printf '[ OK ] R-127: no external versions to check (vacuous)\n'
  exit 0
fi

printf '[ OK ] R-127: %d external version reference(s), every one exact\n' "${subjects}"
exit 0
