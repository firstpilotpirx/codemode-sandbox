#!/usr/bin/env bash
# R-083: a URL, host, port, credential or machine path as a string literal in Rust sources
# Fits: rust
#
# R-083 — No hardcoded environment-specific values in core/ and adapters/.
#
# URLs, hostnames, ports, credentials and environment-specific paths belong in
# configuration. A literal one compiled into `core/**` or `adapters/**` is a
# deployment decision frozen into the binary.
#
# Only string literals are inspected. A URL in a doc comment is a citation,
# and prose is not configuration.
#
# Scope: `components/*/src/**` and `apps/*/src/**`. Test fixtures under
# `tests/` are out: a recorded response is data, and the fixture files say
# where they came from.
#
# Vacuous: no source files → exit 0.
#
# per-file: *.rs
#
# Paths on argv replace the tree walk, which is how `qa.sh --file` runs this on
# one freshly written file. They arrive absolute; every exclusion above still
# applies to them.
#
# Usage: scripts/check-env-literals.sh [file ...]
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"

violations=0
scanned=0

declare -a FORBIDDEN=(
  'https?://[^"]+|scheme-qualified URL'
  '\bwss?://[^"]+|websocket endpoint'
  '\blocalhost\b|localhost'
  '\b127\.0\.0\.1\b|loopback address'
  '\b0\.0\.0\.0\b|wildcard bind address'
  '\b(1?[0-9]{1,2}|2[0-4][0-9]|25[0-5])(\.(1?[0-9]{1,2}|2[0-4][0-9]|25[0-5])){3}\b|IPv4 literal'
  '\b[a-z0-9-]+\.(com|org|net|io|xyz|dev|sh|app|cloud|finance)\b|hostname'
  '(^|:)(8[0-9]{3}|30[0-9]{2}|5432|6379|27017|9090)$|service port'
  '/Users/[A-Za-z0-9._-]+|developer home directory'
  '/home/[A-Za-z0-9._-]+|developer home directory'
  '^/(etc|var|opt|srv)/|absolute system path'
  '\$\{?[A-Z][A-Z0-9_]{2,}\}?|environment variable name'
)

readonly CREDENTIAL_KEYS='\b(api[_-]?key|secret|password|passwd|private[_-]?key|mnemonic|seed[_-]?phrase|bearer|access[_-]?token)\b[^"\n]{0,40}[:=][[:space:]]*r?#*\\?"'

string_literals() {
  perl -ne '
    next if m{^\s*//};
    s{(?<!:)//[^\n]*$}{};
    my $line = $.;
    while (m{r?\#*"((?:[^"\\]|\\.)*)"}g) {
      my $s = $1;
      next if $s eq q{};
      print "$line:$s\n";
    }
  ' "$1"
}

while IFS= read -r -d '' file; do
  rel="${file#"${project_root}/"}"
  scanned=$((scanned + 1))

  literals="$(string_literals "${file}")"
  [[ -n "${literals}" ]] || continue

  for entry in "${FORBIDDEN[@]}"; do
    pattern="${entry%|*}"
    what="${entry##*|}"
    hits="$(printf '%s\n' "${literals}" | sed 's/^[0-9]*://' | grep -nE "${pattern}" || true)"
    [[ -n "${hits}" ]] || continue
    echo "[R-083] ${rel}: ${what} in a string literal"
    printf '%s\n' "${literals}" | grep -E "${pattern}" | head -5 | sed 's/^/    /'
    violations=$((violations + 1))
  done

  creds="$(grep -nEi "${CREDENTIAL_KEYS}" "${file}" 2>/dev/null | grep -vE '^[0-9]+:[[:space:]]*//' || true)"
  if [[ -n "${creds}" ]]; then
    echo "[R-083] ${rel}: credential-shaped assignment"
    printf '%s\n' "${creds}" | head -5 | sed 's/^/    /'
    violations=$((violations + 1))
  fi
done < <(
  if [ $# -gt 0 ]; then
    printf '%s\0' "$@"
  else
    find "${project_root}/components" "${project_root}/apps" \
      -path '*/target' -prune -o \
      -path '*/tests/*' -prune -o \
      -path '*/src/*' -type f -name '*.rs' -print0 2>/dev/null
  fi
)

if [[ "${scanned}" -eq 0 ]]; then
  echo "[ OK ] R-083: no source under components/*/src or apps/*/src (vacuous)"
  exit 0
fi

if [[ "${violations}" -gt 0 ]]; then
  echo "[FAIL] R-083: ${violations} environment-specific literal(s)"
  exit 1
fi

echo "[ OK ] R-083: no environment-specific literals (${scanned} file(s))"
exit 0
