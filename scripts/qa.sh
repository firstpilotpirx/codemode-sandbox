#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# R-001, R-090, R-091, R-092, R-094, R-095, R-128: the whole quality gate, one stage after another
# Fits: rust
#
# qa.sh — the one entry point for every check (`quality.md` § `qa.sh`).
#
# Runs every stage of `lib/qa-stages.sh` in order, in the project root, and
# prints one line per stage; the failing stage's output prints once under its
# line. Exit 0 only when every stage passed. No flag skips a stage or runs only
# some stages: every run runs every stage (R-095). A missing tool fails its
# stage; there is no flag that turns a FAIL into a WARN.
#
# The stages run one at a time, so the output order is the run order. Where
# the two Cargo workspaces sit is said in `lib/qa-stages.sh`.
#
# SKIPPED_FOLDER holds throwaway probes: `--file` judges nothing there.
#
# `--file` runs only the checks that can judge one file (those with a
# `per-file:` line), fast enough for every write; their globs are matched as
# patterns:
# shellcheck disable=SC2053
#
set -uo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}" || exit 2

readonly SKIPPED_FOLDER="spikes"
export QA_SCRIPT_DIR="${script_dir}"
QA_RECORDS="${project_root}/.qa"

fix=0
clean=0
json=0
color=auto
single_files=()

usage() {
  cat <<'USAGE'
qa.sh — run every quality stage across the repository.

Usage: scripts/qa.sh [--fix] [--clean] [--json] [--no-color] [--help]
       scripts/qa.sh --file <path> [--file <path> ...]

  --fix          auto-format and apply the fixes clippy can make, then check
  --clean        remove build caches first, so a stale artifact cannot pass
  --json         print one JSON object instead of the stage lines
  --no-color     plain output, no ANSI escapes
  --file <path>  judge one written file with the checks that declare
                 `# per-file: <glob>` (R-128)
  --help         this text

Flags compose: `scripts/qa.sh --clean --fix` is what an agent runs before
handing work back. No flag skips a stage: every run runs every stage.

Stages, in order:

   1. format check        just format (cargo fmt --check, both workspaces)
   2. secrets             just secrets (gitleaks on the tree)
   3. secrets-history     just secrets-history (trufflehog on the history)
   4. file-types          scripts/check-file-types.sh
   5. editorconfig        just editorconfig (editorconfig-checker)
   6. lint                just lint (clippy, -D warnings, both workspaces)
   7. typecheck, doc      just typecheck (both workspaces); just doc
                          (rustdoc, -D warnings)
   8. complexity … toml   just complexity, machete, unsafe-count, semver,
                          modules, typos, recipes, dup, magic (every
                          single ast-grep rule of the stack), ast-grep (the
                          rule set, tested first), toml (taplo, cargo-sort)
   9. sql-types           just sql-types (scripts/check-sql-types.sh)
      api … docs          scripts/validate-file-types.sh api, migrations,
                          infra, docs (each validator only on its file type)
  10. deny                just deny (cargo-deny, the one dependency scan,
                          both workspaces)
  11. architecture rules  every other scripts/check-*.sh
  12. unit tests          cargo nextest run --workspace --no-tests=pass,
                          cargo test --workspace --doc (a library crate
                          only), the cucumber
                          integration target under a 300 s alarm
  13. ignored tests, miri  cargo nextest run ... --run-ignored only;
                          just miri (each crate with unsafe)
  14. e2e tests           scripts/run-e2e.sh: builds the program, runs the
                          scenarios of app/e2e under a 300 s alarm
  15. build               cargo build --workspace --release
  16. coverage            just coverage (cargo llvm-cov, 80 % lines); passes
                          while the project has no test yet

Exit 0 only if every stage passed.
USAGE
}

while [ $# -gt 0 ]; do
  case "$1" in
    --fix)
      fix=1; shift
      ;;
    --clean)
      clean=1; shift
      ;;
    --json)
      json=1
      color=never; shift
      ;;
    --no-color)
      color=never; shift
      ;;
    --file)
      shift
      [ $# -gt 0 ] || {
        printf 'qa.sh: --file needs a path\n' >&2; exit 2
      }
      single_files+=("$1")
      shift
      ;;
    --help | -h)
      usage; exit 0
      ;;
    *)
      printf 'qa.sh: unknown argument: %s\n\n' "$1" >&2
      usage >&2; exit 2
      ;;
  esac
done

. "${script_dir}/lib/qa-color.sh"
qa_color_mode "${color}"
qa_color_palette "${QA_COLOR_MODE}"
. "${script_dir}/lib/qa-report.sh"
. "${script_dir}/lib/qa-stages.sh"

if [ ${#single_files[@]} -gt 0 ]; then
  subjects=()
  for path in "${single_files[@]}"; do
    [ -f "${path}" ] || {
      printf 'qa.sh: --file %s: no such file\n' "${path}" >&2; exit 2
    }
    subject="$(cd "$(dirname "${path}")" && pwd)/$(basename "${path}")"
    case "${subject}" in "${project_root}/${SKIPPED_FOLDER}/"*) continue ;; esac
    subjects+=("${subject}")
  done
  [ ${#subjects[@]} -gt 0 ] || {
    printf 'nothing to judge: %s/ is outside the code checks\n' "${SKIPPED_FOLDER}"
    exit 0
  }

  ran=0
  failed=0
  for checker in "${script_dir}"/check-*.sh; do
    [ -x "${checker}" ] || continue
    globs="$(sed -n 's/^#[[:space:]]*per-file:[[:space:]]*//p' "${checker}" | head -1)"
    [ -n "${globs}" ] || continue
    matched=()
    for path in "${subjects[@]}"; do
      for glob in ${globs}; do
        if [[ "$(basename "${path}")" == ${glob} ]]; then
          matched+=("${path}")
          break
        fi
      done
    done
    [ ${#matched[@]} -gt 0 ] || continue
    name="$(basename "${checker}" .sh)"
    begin=$(date +%s)
    ran=$((ran + 1))
    if output="$(qa_check "${checker}" "${matched[@]}" 2>&1)"; then
      qa_report_line OK "${name#check-}" "$(($(date +%s) - begin))"
    else
      qa_report_line FAIL "${name#check-}" "$(($(date +%s) - begin))" "${output}"
      failed=$((failed + 1))
    fi
  done

  rust_files=()
  for path in "${subjects[@]}"; do
    case "${path}" in *.rs) rust_files+=("${path}") ;; esac
  done
  if [ ${#rust_files[@]} -gt 0 ]; then
    begin=$(date +%s)
    ran=$((ran + 1))
    if output="$(rustfmt --check "${rust_files[@]}" 2>&1)"; then
      qa_report_line OK format "$(($(date +%s) - begin))"
    else
      qa_report_line FAIL format "$(($(date +%s) - begin))" "${output}"
      failed=$((failed + 1))
    fi
  fi

  if [ "${ran}" -eq 0 ]; then
    printf '%sno per-file check judges %s%s\n' "${DIM}" "${single_files[*]}" "${OFF}"
    exit 0
  fi
  if [ "${failed}" -gt 0 ]; then
    printf '\n%s%sFAIL%s: %s of %s per-file check(s) failed; scripts/qa.sh runs the rest\n' \
      "${BOLD}" "${RED}" "${OFF}" "${failed}" "${ran}"
    exit 1
  fi
  printf '\n%s%sOK%s: %s per-file check(s) passed%s; this is not the whole gate%s\n' \
    "${BOLD}" "${GREEN}" "${OFF}" "${ran}" "${DIM}" "${OFF}"
  exit 0
fi

rm -rf "${QA_RECORDS}"
mkdir -p "${QA_RECORDS}"
started=$(date +%s)

[ "${json}" = 1 ] || printf '%s%sqa%s %s%s%s\n\n' "${BOLD}" "${CYAN}" "${OFF}" "${DIM}" "${project_root}" "${OFF}"

if [ "${clean}" = 1 ]; then
  qa_clean >/dev/null 2>&1 || {
    printf 'qa.sh: --clean failed\n' >&2; exit 1
  }
fi

if [ "${fix}" = 1 ]; then
  if ! output="$(qa_fix 2>&1)"; then
    qa_report_line FAIL "auto-fix" 0 "${output}"
    exit 1
  fi
fi

for stage in "${QA_STAGES[@]}"; do
  qa_run "${stage}"
done

qa_summary "${json}" "${started}"
