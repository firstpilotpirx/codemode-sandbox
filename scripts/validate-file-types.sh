#!/usr/bin/env bash
# R-171, R-172, R-174: the validators of API descriptions, migrations, infrastructure files, docs and scripts
# Fits: any
#
#
# validate-file-types.sh <stage> — run every validator of one file-type stage
# of `tech-matrix.md` § File-type validators, each only when the project holds
# its file type:
#
#   api         OpenAPI: Spectral, `oasdiff breaking` against the base;
#               AsyncAPI: Spectral, `asyncapi validate`, `asyncapi diff`
#               against the base; `.proto`: `buf lint`, `buf format`,
#               `buf breaking` against the base (R-171)
#   migrations  `check-migrations-append-only.sh`, squawk and sqlfluff on the
#               `*.sql` of every migration folder, `drizzle-kit check` (R-172)
#   infra       hadolint, actionlint, zizmor, kubeconform, kube-linter,
#               `docker compose config` (R-174)
#   docs        markdownlint-cli2, lychee (local links), shfmt,
#               `just --fmt --check` (R-174)
#
# Each tool runs at the exact version below; a missing or other version fails
# naming the install command (R-139). A type the project lacks prints `skip`.
# The base is `QA_BASE` when set, else the merge base with `origin/main`,
# `origin/master`, `main` or `master`, else HEAD.
#
# TOOLS holds one row per tool: tool, version, version command and install
# command, tab-separated.
#
# Functions:
#   require <tool>                    the tool at its pinned version, or a
#                                     failure naming the install
#   tracked <pathspec...>             tracked and new files matching any pathspec,
#                                     outside SKIPPED_FOLDER
#   run <rule> <label> <command...>   runs one validator; a failure names the label
#   at_base <file> <out>              the file's content on the base; false when
#                                     the file is new
#
# SKIPPED_FOLDER holds throwaway probes; only the link check reads it.
# SHFMT_STYLE is the scripts' layout: two spaces, indented case arms, a binary
# operator at the start of the next line.
#
# A list of paths is passed one path per word: repository paths hold no spaces.
# shellcheck disable=SC2086
#
# Usage: scripts/validate-file-types.sh api|migrations|infra|docs
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly SKIPPED_FOLDER="spikes"
readonly SHFMT_STYLE="-i 2 -ci -bn"

readonly TOOLS="spectral	6.17.1	spectral --version	npm install --global @stoplight/spectral-cli@6.17.1
oasdiff	1.42.0	oasdiff --version	go install github.com/oasdiff/oasdiff@v1.42.0
asyncapi	6.3.1	asyncapi --version	npm install --global @asyncapi/cli@6.3.1
buf	1.76.0	buf --version	go install github.com/bufbuild/buf/cmd/buf@v1.76.0
squawk	2.74.0	squawk --version	uv tool install squawk-cli==2.74.0
sqlfluff	4.6.0	sqlfluff --version	uv tool install sqlfluff==4.6.0
hadolint	2.15.1	hadolint --version	curl -fsSL -o ~/.local/bin/hadolint https://github.com/hadolint/hadolint/releases/download/v2.15.1/hadolint-<os>-<arch> && chmod +x ~/.local/bin/hadolint
actionlint	1.7.12	actionlint --version	go install github.com/rhysd/actionlint/cmd/actionlint@v1.7.12
zizmor	1.33.1	zizmor --version	uv tool install zizmor==1.33.1
kubeconform	0.8.0	kubeconform -v	go install github.com/yannh/kubeconform/cmd/kubeconform@v0.8.0
kube-linter	0.8.3	kube-linter version	go install golang.stackrox.io/kube-linter/cmd/kube-linter@v0.8.3
markdownlint-cli2	0.24.2	markdownlint-cli2 --help	npm install --global markdownlint-cli2@0.24.2
lychee	0.24.2	lychee --version	cargo install lychee --version 0.24.2 --locked
shfmt	3.15.0	shfmt --version	go install mvdan.cc/sh/v3/cmd/shfmt@v3.15.0
just	1.59.0	just --version	cargo install just --version 1.59.0 --locked"

failures=0
fail() {
  printf '%s\n' "$*"
  failures=$((failures + 1))
}

require() {
  local row version check install
  row="$(grep -m1 "^$1	" <<<"${TOOLS}")"
  version="$(cut -f2 <<<"${row}")"
  check="$(cut -f3 <<<"${row}")"
  install="$(cut -f4 <<<"${row}")"
  if ! grep -qF "${version}" <<<"$(${check} 2>&1 || true)"; then
    fail "$1 ${version} missing: ${install}"
    return 1
  fi
}

tracked() {
  git ls-files -co --exclude-standard -- "$@" ":(exclude)${SKIPPED_FOLDER}" 2>/dev/null | LC_ALL=C sort -u
}

run() {
  local rule="$1" label="$2" output
  shift 2
  if ! output="$("$@" 2>&1)"; then
    fail "[${rule}] ${label}"
    printf '%s\n' "${output}" | sed 's/^/    /'
  fi
}

skip() { printf 'skip  %s\n' "$*"; }

base_ref() {
  local candidate
  if [ -n "${QA_BASE:-}" ]; then
    printf '%s' "${QA_BASE}"; return 0
  fi
  for candidate in origin/main origin/master main master; do
    if git rev-parse --verify --quiet "${candidate}^{commit}" >/dev/null; then
      git merge-base HEAD "${candidate}" && return 0
    fi
  done
  git rev-parse --verify --quiet HEAD || true
}

at_base() {
  [ -n "${base}" ] && git cat-file -e "${base}:$1" 2>/dev/null && git show "${base}:$1" >"$2"
}

work="$(mktemp -d "${TMPDIR:-/tmp}/validate-file-types.XXXXXX")"
trap 'rm -rf "${work}"' EXIT

stage_api() {
  local file old openapi asyncapi proto
  openapi="$(tracked '*.yaml' '*.yml' '*.json' | xargs grep -lE '^[[:space:]]*"?openapi"?[[:space:]]*:' 2>/dev/null || true)"
  asyncapi="$(tracked '*.yaml' '*.yml' '*.json' | xargs grep -lE '^[[:space:]]*"?asyncapi"?[[:space:]]*:' 2>/dev/null || true)"
  proto="$(tracked '*.proto')"
  if [ -n "${openapi}${asyncapi}" ] && require spectral; then
    while IFS= read -r file; do
      [ -n "${file}" ] && run R-171 "${file}: Spectral findings" spectral lint --fail-severity=warn "${file}"
    done <<<"${openapi}${asyncapi:+$'\n'}${asyncapi}"
  fi
  if [ -z "${openapi}" ]; then skip "OpenAPI (no openapi file)"; elif require oasdiff; then
    while IFS= read -r file; do
      old="${work}/base-$(basename "${file}")"
      at_base "${file}" "${old}" || continue
      run R-171 "${file}: breaking change against the base" oasdiff breaking "${old}" "${file}" --fail-on ERR
    done <<<"${openapi}"
  fi
  if [ -z "${asyncapi}" ]; then skip "AsyncAPI (no asyncapi file)"; elif require asyncapi; then
    while IFS= read -r file; do
      run R-171 "${file}: invalid AsyncAPI" asyncapi validate "${file}"
      old="${work}/base-$(basename "${file}")"
      at_base "${file}" "${old}" || continue
      run R-171 "${file}: breaking change against the base" asyncapi diff "${old}" "${file}" --type breaking
    done <<<"${asyncapi}"
  fi
  if [ -z "${proto}" ]; then skip "buf (no .proto file)"; elif require buf; then
    run R-171 "buf lint" buf lint
    run R-171 "buf format: run buf format -w" buf format --diff --exit-code
    [ -z "${base}" ] || run R-171 "buf breaking against the base" buf breaking --against ".git#ref=${base}"
  fi
}

stage_migrations() {
  local sql
  run R-172 "migrations changed since the base" "${script_dir}/check-migrations-append-only.sh"
  sql="$(tracked '*.sql' | grep -E '(^|/)(db/changelog|migrations|drizzle)/' || true)"
  if [ -z "${sql}" ]; then skip "squawk, sqlfluff (no migration *.sql)"; else
    if require squawk; then run R-172 "squawk: dangerous Postgres operation" squawk ${sql}; fi
    if require sqlfluff; then run R-172 "sqlfluff findings" sqlfluff lint --dialect "${SQLFLUFF_DIALECT:-postgres}" ${sql}; fi
  fi
  if [ -n "$(tracked 'drizzle.config.*')" ]; then
    run R-172 "drizzle-kit check: migration history inconsistent" pnpm exec drizzle-kit check
  fi
}

stage_infra() {
  local dockerfiles workflows compose kube file
  dockerfiles="$(tracked 'Dockerfile' '*/Dockerfile' '*.Dockerfile' 'Dockerfile.*' '*/Dockerfile.*')"
  workflows="$(tracked '.github/workflows/*.yml' '.github/workflows/*.yaml')"
  compose="$(tracked 'compose.yaml' 'compose.yml' 'docker-compose.yaml' 'docker-compose.yml' '*/compose.yaml' '*/compose.yml' '*/docker-compose.yaml' '*/docker-compose.yml')"
  kube="$(tracked '*.yaml' '*.yml' | grep -v '^\.github/' | grep -v '/templates/' | xargs grep -l '^apiVersion:' 2>/dev/null | xargs grep -l '^kind:' 2>/dev/null || true)"
  if [ -z "${dockerfiles}" ]; then skip "hadolint (no Dockerfile)"; elif require hadolint; then run R-174 "hadolint findings" hadolint ${dockerfiles}; fi
  if [ -z "${workflows}" ]; then skip "actionlint, zizmor (no workflow)"; else
    if require actionlint; then run R-174 "actionlint findings" actionlint ${workflows}; fi
    if require zizmor; then run R-174 "zizmor findings" zizmor --offline ${workflows}; fi
  fi
  if [ -z "${kube}" ]; then skip "kubeconform, kube-linter (no Kubernetes file)"; else
    if require kubeconform; then run R-174 "kubeconform: invalid Kubernetes file" kubeconform -strict -summary ${kube}; fi
    if require kube-linter; then run R-174 "kube-linter findings" kube-linter lint ${kube}; fi
  fi
  if [ -z "${compose}" ]; then skip "docker compose config (no compose file)"; else
    while IFS= read -r file; do
      run R-174 "${file}: invalid compose file" docker compose -f "${file}" config --quiet
    done <<<"${compose}"
  fi
}

stage_docs() {
  local markdown linked shell justfiles file
  markdown="$(tracked '*.md')"
  linked="$(git ls-files -co --exclude-standard -- '*.md' | LC_ALL=C sort -u)"
  shell="$(tracked '*.sh' '*.bash')"
  justfiles="$(tracked 'justfile' 'Justfile' '*/justfile' '*.just')"
  if [ -z "${markdown}" ]; then skip "markdownlint-cli2, lychee (no Markdown)"; else
    if require markdownlint-cli2; then run R-174 "markdownlint-cli2 findings" markdownlint-cli2 ${markdown}; fi
    if require lychee; then run R-174 "lychee: broken link" lychee --offline --no-progress ${linked}; fi
  fi
  if [ -z "${shell}" ]; then skip "shfmt (no shell script)"; elif require shfmt; then run R-174 "shfmt: run shfmt -w ${SHFMT_STYLE}" shfmt -d ${SHFMT_STYLE} ${shell}; fi
  if [ -z "${justfiles}" ]; then skip "just --fmt (no justfile)"; elif require just; then
    while IFS= read -r file; do
      run R-174 "${file}: run just --fmt" just --fmt --check --justfile "${file}"
    done <<<"${justfiles}"
  fi
}

base="$(base_ref)"
case "${1:-}" in
  api) stage_api ;;
  migrations) stage_migrations ;;
  infra) stage_infra ;;
  docs) stage_docs ;;
  *)
    printf 'usage: validate-file-types.sh api|migrations|infra|docs\n' >&2
    exit 2
    ;;
esac

if [ "${failures}" -gt 0 ]; then
  printf '[FAIL] %s: %s validator failure(s)\n' "$1" "${failures}"
  exit 1
fi
printf '[ OK ] %s: every validator passed\n' "$1"
