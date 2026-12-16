#!/usr/bin/env bash
# R-091, R-092, R-094, R-095, R-153, R-155, R-160, R-161, R-162, R-164, R-166, R-171, R-172, R-174: the Rust gate's stages, their commands and the summary
# Fits: rust
#
# qa-stages.sh — the one list of stages `qa.sh` runs.
#
# Sourced only. `qa.sh` runs the stages one after another and reads QA_STAGES
# from here; it may not add, drop or reorder a stage on its own.
#
# Stage order is `architecture-rust.md` § QA script stages, with the project's
# own `check-*.sh` scripts as the architecture-rules stage before the tests
# (`quality.md` stage 8). Every stage always runs: no flag skips one (R-095).
#
# The libtest targets (unit tests and plain `tests/*.rs` integration tests) run
# under cargo-nextest, whose `.config/nextest.toml` gives every test a 5-minute
# hang limit.
# Nextest runs no doctests, so `cargo test --doc` runs them; the cucumber
# targets (`harness = false`, which nextest cannot run) run under `cargo test`
# inside a 300-second perl alarm, the same hang limit (macOS has no `timeout`).
#
# The code sits below the repository root, so two values say where (both
# relative to the root):
#   APP_WORKSPACE  the Cargo workspace of the program
#   E2E_DIR        the Cargo workspace of the end-to-end tests
#
# NESTED_CHECKS are the check scripts that look for `apps/` and `components/`
# directly under their root: they get QA_ROOT=APP_WORKSPACE. Every other check
# reads the whole repository.
#
# QA_STAGES is the order every report prints in; the static-analysis recipes
# are the ones `tech-matrix-rust.md` § Static Analysis Stack names. The `magic`
# recipe runs every ast-grep rule of the stack: no-magic-numbers (R-082),
# test-without-assert (R-156), domain-primitive-field (R-160) and
# serde-deny-unknown (R-162). `sql-types` runs `check-sql-types.sh` (R-161).
# `ast-grep` tests and runs the structural rule set (R-164); `toml`, `doc` and
# `miri` check the Cargo files, the docs and the crates with `unsafe` (R-166).
# `api`, `migrations`, `infra` and `docs` run `validate-file-types.sh <stage>`
# (R-171, R-172, R-174): each validator runs only on a file type the project has.
#
# Functions:
#   qa_check <script> [file ...]
#                       one check script, with the root it looks under
#   qa_checks           every executable whole-repository check script next to
#                       qa.sh, but those with a stage of their own
#   qa_require_nextest  cargo-nextest at the stack's version, or a FAIL that
#                       names the install command
#   qa_hang_limit       runs a command, killed after QA_HANG_SECONDS
#   qa_in_app           runs a command in APP_WORKSPACE
#   qa_has_lib          true when a crate of APP_WORKSPACE has a src/lib.rs
#   qa_unit             libtest targets under nextest (none yet is a pass),
#                       doctests when a library crate exists, then the
#                       cucumber integration target when the workspace has one
#   qa_ignored          every #[ignore] test; none is skipped, so zero is a pass
#   qa_e2e              builds the program and runs the scenarios on it
#   qa_has_tests        true when APP_WORKSPACE holds a test or a .feature file
#   qa_coverage         just coverage; a project with no test yet passes with a
#                       note, the 80 % floor applies from its first test
#   qa_stage <name>     runs one stage's command in the project root
#   qa_stage_dir <name> the folder that holds one stage's record
#   qa_run <name>       runs a stage and records its status, seconds and output
#   qa_clean            wipes every build cache, so a stale artifact cannot pass
#   qa_fix              auto-formats and applies the fixes clippy can make
#   qa_json_string      the text as a JSON string literal
#   qa_summary <json:0|1> <started>
#                       prints every stage and the final line; returns 0 only
#                       when every stage passed

readonly APP_WORKSPACE="app/app"
readonly E2E_DIR="app/e2e"

readonly NESTED_CHECKS="check-dedicated-unit-test-files.sh
check-env-literals.sh
check-hermetic-unit-tests.sh
check-json-mode-plain.sh
check-no-float.sh
check-no-inline-tests.sh
check-one-color-library.sh
check-path-case.sh
check-real-engine-integration-tests.sh
check-secondary-integration-tests.sh"

readonly QA_HANG_SECONDS=300
readonly QA_NEXTEST_VERSION="0.9.152"

QA_STAGES=(
  "format check"
  "secrets"
  "secrets-history"
  "file-types"
  "editorconfig"
  "lint"
  "typecheck"
  "doc"
  "complexity"
  "machete"
  "unsafe-count"
  "semver"
  "modules"
  "typos"
  "recipes"
  "dup"
  "magic"
  "ast-grep"
  "toml"
  "sql-types"
  "api"
  "migrations"
  "infra"
  "docs"
  "deny"
  "architecture rules"
  "unit tests"
  "ignored tests"
  "miri"
  "e2e tests"
  "build"
  "coverage"
)

qa_check() {
  local checker="$1" name
  shift
  name="$(basename "${checker}")"
  if grep -qxF "${name}" <<<"${NESTED_CHECKS}"; then
    QA_ROOT="${PWD}/${APP_WORKSPACE}" "${checker}" "$@"
  elif [ "${name}" = check-complexity-ratchet.sh ]; then
    APP_DIR="${APP_WORKSPACE}" "${checker}" "$@"
  else
    "${checker}" "$@"
  fi
}

qa_in_app() {
  (cd "${APP_WORKSPACE}" && "$@")
}

qa_checks() {
  local checker failed=0 ran=0
  for checker in "${QA_SCRIPT_DIR}"/check-*.sh; do
    [ -x "${checker}" ] || continue
    case "$(basename "${checker}")" in
      check-file-types.sh | check-sql-types.sh | check-migrations-append-only.sh) continue ;;
    esac
    ran=$((ran + 1))
    qa_check "${checker}" || failed=$((failed + 1))
  done
  if [ "${ran}" -eq 0 ]; then
    printf 'no scripts/check-*.sh found: the architecture-rules stage checks nothing\n'
    return 1
  fi
  [ "${failed}" -eq 0 ]
}

qa_require_nextest() {
  cargo nextest --version 2>/dev/null | grep -qF " ${QA_NEXTEST_VERSION} " && return 0
  printf 'cargo-nextest %s missing: cargo install cargo-nextest --version %s --locked\n' \
    "${QA_NEXTEST_VERSION}" "${QA_NEXTEST_VERSION}"
  return 1
}

qa_hang_limit() {
  perl -e 'alarm shift; exec @ARGV or die "exec $ARGV[0]: $!\n"' -- "${QA_HANG_SECONDS}" "$@"
}

qa_has_lib() {
  find "${APP_WORKSPACE}" -name target -prune -o -name lib.rs -path '*/src/*' -print | grep -q .
}

qa_unit() {
  qa_require_nextest || return 1
  qa_in_app cargo nextest run --workspace --locked --no-tests=pass || return 1
  if qa_has_lib; then
    qa_in_app cargo test --workspace --locked --doc || return 1
  fi
  if find "${APP_WORKSPACE}" -name target -prune \
    -o -name cucumber_integration.rs -path '*/tests/*' -print | grep -q .; then
    qa_in_app qa_hang_limit cargo test --workspace --locked --test cucumber_integration
  fi
}

qa_ignored() {
  qa_require_nextest || return 1
  qa_in_app cargo nextest run --workspace --locked --run-ignored only --no-tests=pass
}

qa_e2e() {
  "${QA_SCRIPT_DIR}/run-e2e.sh"
}

qa_has_tests() {
  grep -rqE --include='*.rs' --exclude-dir=target '#\[([a-z_]+::)?test\b' "${APP_WORKSPACE}" \
    || find "${APP_WORKSPACE}" -name target -prune -o -name '*.feature' -print | grep -q .
}

qa_coverage() {
  if ! qa_has_tests; then
    printf 'no test yet: nothing to cover; the 80 %% floor applies from the first test\n'
    return 0
  fi
  just coverage
}

qa_stage() {
  case "$1" in
    "format check") just format ;;
    secrets | secrets-history | editorconfig) just "$1" ;;
    "file-types") "${QA_SCRIPT_DIR}/check-file-types.sh" ;;
    api | migrations | infra | docs) "${QA_SCRIPT_DIR}/validate-file-types.sh" "$1" ;;
    lint | typecheck | complexity | machete | unsafe-count | semver | modules | typos | recipes | dup | magic | ast-grep | toml | doc | miri | sql-types | deny)
      just "$1"
      ;;
    "coverage") qa_coverage ;;
    "architecture rules") qa_checks ;;
    "unit tests") qa_unit ;;
    "ignored tests") qa_ignored ;;
    "e2e tests") qa_e2e ;;
    "build") qa_in_app cargo build --workspace --locked --release ;;
    *)
      printf 'qa-stages: unknown stage: %s\n' "$1"
      return 2
      ;;
  esac
}

qa_stage_dir() {
  printf '%s/%s' "${QA_RECORDS}" "$(printf '%s' "$1" | tr -c '[:alnum:]' '-')"
}

qa_run() {
  local name="$1" begin output rc dir
  begin=$(date +%s)
  output="$(qa_stage "${name}" 2>&1)" && rc=0 || rc=$?
  dir="$(qa_stage_dir "${name}")"
  mkdir -p "${dir}"
  if [ "${rc}" -eq 0 ]; then printf OK >"${dir}/status"; else printf FAIL >"${dir}/status"; fi
  printf '%s' "$(($(date +%s) - begin))" >"${dir}/elapsed"
  printf '%s' "${output}" >"${dir}/output"
}

qa_clean() {
  qa_in_app cargo clean && (cd "${E2E_DIR}" && cargo clean)
}

qa_fix() {
  local workspace
  for workspace in "${APP_WORKSPACE}" "${E2E_DIR}"; do
    (cd "${workspace}" && cargo fmt --all \
      && cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged) || return 1
  done
}

qa_json_string() {
  local text="$1"
  text="${text//\\/\\\\}"
  text="${text//\"/\\\"}"
  text="${text//$'\t'/\\t}"
  text="${text//$'\r'/\\r}"
  text="${text//$'\n'/\\n}"
  printf '"%s"' "$(printf '%s' "${text}" | LC_ALL=C tr -d '\000-\010\013\014\016-\037')"
}

qa_summary() {
  local json="$1" started="$2"
  local name dir status elapsed passed=0 failed=0 first=1 total
  local -a failures=()

  [ "${json}" = 1 ] && printf '{"stages":['
  for name in "${QA_STAGES[@]}"; do
    dir="$(qa_stage_dir "${name}")"
    if [ -f "${dir}/status" ]; then
      status="$(cat "${dir}/status")"
      elapsed="$(cat "${dir}/elapsed")"
    else
      status=FAIL
      elapsed=0
      mkdir -p "${dir}"
      printf 'stage did not run' >"${dir}/output"
    fi
    if [ "${status}" = OK ]; then
      passed=$((passed + 1))
    else
      failed=$((failed + 1))
      failures+=("${name}")
    fi
    if [ "${json}" = 1 ]; then
      [ "${first}" = 1 ] || printf ','
      first=0
      printf '{"name":%s,"status":"%s","seconds":%s' "$(qa_json_string "${name}")" "${status}" "${elapsed}"
      [ "${status}" = OK ] || printf ',"output":%s' "$(qa_json_string "$(cat "${dir}/output")")"
      printf '}'
    elif [ "${status}" = OK ]; then
      qa_report_line OK "${name}" "${elapsed}"
    else
      qa_report_line FAIL "${name}" "${elapsed}" "$(cat "${dir}/output")" "${dir}/output"
    fi
  done

  total=$(($(date +%s) - started))
  if [ "${json}" = 1 ]; then
    printf '],"passed":%s,"failed":%s,"seconds":%s}\n' "${passed}" "${failed}" "${total}"
  elif [ "${failed}" -eq 0 ]; then
    printf '\n%s%sOK%s: %s stages passed (%ss total)\n' "${BOLD}" "${GREEN}" "${OFF}" "${passed}" "${total}"
  else
    printf '\n%s%sFAIL%s: %s passed, %s failed (%ss total)\n' "${BOLD}" "${RED}" "${OFF}" "${passed}" "${failed}" "${total}"
    printf '%s  failed: %s%s\n' "${DIM}" "${failures[*]}" "${OFF}"
  fi
  [ "${failed}" -eq 0 ]
}
