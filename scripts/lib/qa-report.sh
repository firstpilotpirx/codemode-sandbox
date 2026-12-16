#!/usr/bin/env bash
# R-092: one `[ OK | FAIL | WARN ] <stage> (<n>s)` line per stage
# Fits: any
#
# qa-report.sh — the one place that prints a stage verdict.
#
# `enforcement-spec.md` R-092 fixes the line:
#
#     [ OK | FAIL | WARN ] <stage> (<n>s)
#
# with OK suppressing the stage's output and a non-OK stage printing it once,
# indented underneath. Like `qa-color.sh`, this is a file rather than a block
# inside `qa.sh` so the format can be probed directly:
#
#   sourced   → defines `qa_report_line`
#   executed  → prints one line for the arguments given
#
# The check cannot run the gate to inspect the gate's own output, so it drives
# this file instead. That is the whole reason the printer lives on its own.
#
# Colour comes from `qa_color_palette`; when it has not run, the parameters are
# simply empty and the line is plain.

# qa_report_line <status> <stage> <seconds> [output] [log]
qa_report_line() {
  local status="$1" stage="$2" seconds="$3" output="${4:-}" log="${5:-}"
  local tag

  case "${status}" in
    OK) tag="${GREEN:-}[ OK ]${OFF:-}" ;;
    WARN) tag="${YELLOW:-}[WARN]${OFF:-}" ;;
    *)
      tag="${RED:-}[FAIL]${OFF:-}"
      status=FAIL
      ;;
  esac

  printf '%s %-24s %s(%ss)%s\n' \
    "${tag}" "${stage}" "${DIM:-}" "${seconds}" "${OFF:-}"

  [ "${status}" = OK ] && return

  [ -n "${output}" ] && printf '%s\n' "${output}" | sed 's/^/    /'

  [ -n "${log}" ] && printf '%s    full log: %s%s\n' "${DIM:-}" "${log}" "${OFF:-}"

  return 0
}

if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
  qa_report_line "${1:?status}" "${2:?stage}" "${3:?seconds}" "${4:-}" "${5:-}"
fi
