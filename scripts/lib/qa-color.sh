#!/usr/bin/env bash
# R-110: the gate's colour decision (--no-color, FORCE_COLOR, NO_COLOR, TERM, tty)
# Fits: any
#
# qa-color.sh — the one place that decides whether output is coloured.
#
# `terminal-output.md` fixes five inputs and their precedence
# (enforcement-spec.md R-110). They are gathered here, once, so that the
# decision can be probed without running a whole gate:
#
#   sourced   → defines `qa_color_mode` and `qa_color_palette`
#   executed  → prints the mode it would choose, and nothing else
#
# Precedence, highest first:
#
#   1. `--no-color` on the command line, passed in as $1 = never
#   2. FORCE_COLOR=1            — colour even into a pipe
#   3. NO_COLOR set, any value  — the cross-tool convention
#   4. TERM=dumb                — a terminal that cannot render it
#   5. stdout is not a terminal — nobody is watching
#
# FORCE_COLOR outranks NO_COLOR because it is the more specific, more
# deliberate signal: NO_COLOR is usually set once in a profile, FORCE_COLOR is
# set for one command.
#
# qa_color_mode [requested] — set QA_COLOR_MODE to "always" or "never".
# `requested` is "auto" (default), "always" or "never"; "never" is what
# `--no-color` sets and nothing overrides it.
#
# The answer is returned in a variable rather than printed because one of the
# five inputs is "is stdout a terminal". Inside `$( ... )` stdout is a pipe by
# construction, so a function that echoed its verdict would answer "never"
# every time it was asked.
#
# qa_color_palette <mode> sets the colour variables the scripts that source
# this file read, so shellcheck sees them unused here:
# shellcheck disable=SC2034

qa_color_mode() {
  local requested="${1:-auto}"

  if [ "${requested}" = never ]; then
    QA_COLOR_MODE=never; return
  fi
  if [ "${requested}" = always ]; then
    QA_COLOR_MODE=always; return
  fi

  if [ "${FORCE_COLOR:-}" = 1 ]; then
    QA_COLOR_MODE=always; return
  fi
  if [ -n "${NO_COLOR:-}" ]; then
    QA_COLOR_MODE=never; return
  fi
  if [ "${TERM:-}" = dumb ]; then
    QA_COLOR_MODE=never; return
  fi
  if [ ! -t 1 ]; then
    QA_COLOR_MODE=never; return
  fi

  QA_COLOR_MODE=always
}

qa_color_palette() {
  if [ "${1}" = always ]; then
    GREEN=$'\033[32m'
    RED=$'\033[31m'
    YELLOW=$'\033[33m'
    CYAN=$'\033[36m'
    BOLD=$'\033[1m'
    DIM=$'\033[2m'
    OFF=$'\033[0m'
  else
    GREEN=''
    RED=''
    YELLOW=''
    CYAN=''
    BOLD=''
    DIM=''
    OFF=''
  fi
}

if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
  qa_color_mode "${1:-auto}"
  printf '%s\n' "${QA_COLOR_MODE}"
fi
