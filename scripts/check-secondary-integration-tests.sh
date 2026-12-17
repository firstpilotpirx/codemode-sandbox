#!/usr/bin/env bash
# R-062, R-063: every secondary adapter has an integration test
# Fits: rust
#
# R-062 — IT per secondary adapter (Rust `*_integration_test.rs` or folder crate) (ARCH-TEST).
# R-062 — language-generic secondary IT pairing (Rust form is R-062).
# R-063 — No IT for trivial types (exempt from the required subject set).
#
# Every secondary adapter under components/*/src/adapters/secondary/ that
# implements a core port MUST have either:
#   - tests/<stem>_integration_test.rs
#   - tests/<stem>_integration_test/main.rs
# at the crate-root tests/ directory (e.g. components/<component>/tests/).
#
# Subjects: .rs files under secondary/ that contain a non-std trait impl
# (`impl <Trait> for <Type>`) — i.e. they implement a core port.
#
# Exemptions:
#   - mod.rs, *_test.rs
#   - Null-pattern adapters (stem `null_*` or containing `_null_`)
#   - Helpers that do not implement a port (no non-std `impl Trait for Type`)
#   - R-063 trivial suffixes: Entity, Document, Mapper, Config, Properties,
#     Request, Response, Dto, Message, Event, Exception, Error, Command,
#     Query, Row (matched as snake_case file-stem endings)
#
# Vacuous: no secondary subjects → exit 0.
# Fail red with clear paths if a secondary port impl exists without IT.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

is_r063_trivial() {
  local stem="$1"
  case "${stem}" in
    *_entity | *_document | *_mapper | *_config | *_properties | \
      *_request | *_response | *_dto | *_message | *_event | \
      *_exception | *_error | *_command | *_query | *_row)
      return 0
      ;;
  esac
  return 1
}

is_null_pattern() {
  local stem="$1"
  case "${stem}" in
    null_* | *_null | *_null_*) return 0 ;;
  esac
  return 1
}

has_core_port_impl() {
  local file="$1"
  perl -ne '
    BEGIN { our $hit = 0 }
    next if /^\s*\/\//;
    next if /^\s*\*/;
    if (/\bimpl\b(.+?)\bfor\b/) {
      my $mid = $1;
      $mid =~ s/<[^>]*>//g;
      $mid =~ s/!//g;
      $mid =~ s/^\s+|\s+$//g;
      next if $mid eq "";
      my ($trait) = $mid =~ /([A-Za-z_][A-Za-z0-9_]*)$/;
      next unless defined $trait;
      next if $trait =~ /^(?:
        Display|Debug|Default|Clone|Copy|PartialEq|Eq|PartialOrd|Ord|Hash|
        From|Into|TryFrom|TryInto|AsRef|AsMut|Deref|DerefMut|FromStr|Error|
        Iterator|IntoIterator|Send|Sync|Unpin|Any|Borrow|BorrowMut|Drop|
        Fn|FnMut|FnOnce|Add|Sub|Mul|Div|Rem|Neg|Not|BitAnd|BitOr|BitXor|
        Shl|Shr|Index|IndexMut|Fmt|ToString|ToOwned|Borrow|Product|Sum
      )$/x;
      $hit = 1;
    }
    END { exit($hit ? 0 : 1) }
  ' "${file}"
}

is_secondary_subject() {
  local file="$1"
  local base stem
  base="$(basename "${file}")"
  stem="${base%.rs}"

  case "${base}" in
    mod.rs | *_test.rs) return 1 ;;
  esac

  if is_null_pattern "${stem}"; then
    return 1
  fi

  if is_r063_trivial "${stem}"; then
    return 1
  fi

  if has_core_port_impl "${file}"; then
    return 0
  fi

  return 1
}

crate_tests_dir() {
  local file="$1"
  local rel="${file#"${project_root}/"}"
  local crate_rel
  crate_rel="$(printf '%s\n' "${rel}" | cut -d/ -f1-2)"
  printf '%s/%s/tests\n' "${project_root}" "${crate_rel}"
}

violations=0
subjects=0

scan_secondary() {
  local secondary_root="$1"
  if [[ ! -d "${secondary_root}" ]]; then
    return 0
  fi

  while IFS= read -r -d '' file; do
    if ! is_secondary_subject "${file}"; then
      continue
    fi
    subjects=$((subjects + 1))

    local base stem tests_dir rel
    base="$(basename "${file}")"
    stem="${base%.rs}"
    tests_dir="$(crate_tests_dir "${file}")"
    rel="${file#"${project_root}/"}"

    local it_file="${tests_dir}/${stem}_integration_test.rs"
    local it_folder_main="${tests_dir}/${stem}_integration_test/main.rs"
    local rel_it="${it_file#"${project_root}/"}"
    local rel_it_folder="${it_folder_main#"${project_root}/"}"

    if [[ ! -f "${it_file}" && ! -f "${it_folder_main}" ]]; then
      echo "[R-062] Missing secondary integration test for: ${rel}"
      echo "  Expected: ${rel_it}"
      echo "       or: ${rel_it_folder}"
      echo "  Rule: Every secondary adapter implementing a core port MUST have tests/<stem>_integration_test.rs or tests/<stem>_integration_test/main.rs."
      echo "  Fix: Create ${rel_it} (flat file) or ${rel_it_folder} (folder crate; real infra / testcontainers; no mocks for the SUT)."
      violations=$((violations + 1))
    fi
  done < <(find "${secondary_root}" -type f -name '*.rs' -print0)
}

shopt -s nullglob
for secondary in "${project_root}"/components/*/src/adapters/secondary; do
  scan_secondary "${secondary}"
done

if [[ ${violations} -gt 0 ]]; then
  echo ""
  echo "[FAIL] R-062: ${violations} secondary adapter(s) missing *_integration_test.rs or *_integration_test/main.rs (subjects=${subjects})"
  exit 1
fi

if [[ ${subjects} -eq 0 ]]; then
  echo "[ OK ] R-062: no secondary port-impl subjects (vacuous)"
  exit 0
fi

echo "[ OK ] R-062: all ${subjects} secondary port-impl subject(s) have IT (flat file or folder crate)"
exit 0
