#!/usr/bin/env bash
# release.sh — checks, builds, packs, tags and uploads one release, all on this Mac
#
#   1. refuses a dirty tree, a branch other than main, an existing tag and the
#      version 0.0.0, which means "nothing to release yet"
#   2. runs the whole gate
#   3. builds the program for Apple Silicon
#   4. packs it with both licenses and the README into dist/, beside its
#      SHA-256 file
#   5. pushes the tag and uploads both files to GitHub
#
# With --dry-run it stops after step 4, and a wrong branch or an existing tag
# is only a warning, like the version 0.0.0: the dry run belongs on a work branch.
#
# The home folder is cut out of the paths the compiler writes into the program,
# and the archive names no local user: both files are public.
#
# Usage: scripts/release.sh [--dry-run]
set -euo pipefail

readonly TARGET="aarch64-apple-darwin"
readonly PROGRAM="codemode-sandbox"
readonly RELEASE_BRANCH="main"
readonly NO_SUCH_REF=2
readonly UNRELEASED_VERSION="0.0.0"

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"
cd "${project_root}"

refuse() {
  printf 'release.sh: %s\n' "$*" >&2
  exit 1
}

refuse_or_warn() {
  [ "${dry_run}" = 1 ] || refuse "$*"
  printf 'release.sh: warning: %s\n' "$*" >&2
}

has_remote_tag() {
  local rc=0
  git ls-remote --exit-code origin "refs/tags/$1" >/dev/null || rc=$?
  [ "${rc}" -eq 0 ] || [ "${rc}" -eq "${NO_SUCH_REF}" ] \
    || refuse "cannot ask origin whether the tag $1 exists"
  [ "${rc}" -eq 0 ]
}

dry_run=0
case "${1:-}" in
  "") ;;
  --dry-run) dry_run=1 ;;
  *)
    printf 'Usage: scripts/release.sh [--dry-run]\n' >&2
    exit 2
    ;;
esac

version="$("${script_dir}/app-version.sh")"
tag="v${version}"
name="${PROGRAM}-${tag}-${TARGET}"
branch="$(git rev-parse --abbrev-ref HEAD)"

[ -z "$(git status --porcelain)" ] || refuse "the tree has uncommitted changes"
[ "${branch}" = "${RELEASE_BRANCH}" ] \
  || refuse_or_warn "on the branch ${branch}, not ${RELEASE_BRANCH}"
[ "${version}" != "${UNRELEASED_VERSION}" ] \
  || refuse_or_warn "the version ${UNRELEASED_VERSION} means nothing to release yet"
if git rev-parse --quiet --verify "refs/tags/${tag}" >/dev/null || has_remote_tag "${tag}"; then
  refuse_or_warn "the tag ${tag} exists already"
fi

"${script_dir}/qa.sh"

export RUSTFLAGS="--remap-path-prefix=${HOME}=/build"
(cd app/app && cargo build --locked --release --target "${TARGET}")
target_dir="$(cd app/app && cargo metadata --locked --no-deps --format-version 1 | jq -r .target_directory)"
binary="${target_dir}/${TARGET}/release/${PROGRAM}"
if grep -qaF "${HOME}/" "${binary}"; then
  refuse "the program holds a path of this machine"
fi

work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
mkdir -p "${work}/${name}" dist
cp "${binary}" LICENSE-MIT LICENSE-APACHE README.md "${work}/${name}/"
COPYFILE_DISABLE=1 tar --no-xattrs --uid 0 --gid 0 --uname '' --gname '' \
  -czf "dist/${name}.tar.gz" -C "${work}" "${name}"
(cd dist && shasum -a 256 "${name}.tar.gz" >"${name}.tar.gz.sha256")
printf 'packed dist/%s.tar.gz and its .sha256 file\n' "${name}"

if [ "${dry_run}" = 1 ]; then
  printf 'dry run: no tag, no upload\n'
  exit 0
fi

git tag --annotate "${tag}" --message "${PROGRAM} ${version}"
git push origin "refs/tags/${tag}"
gh release create "${tag}" "dist/${name}.tar.gz" "dist/${name}.tar.gz.sha256" \
  --verify-tag --title "${tag}" --generate-notes
