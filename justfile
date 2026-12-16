# Commands of this repository. A private recipe is one stage of `just check`; its caller holds the machine lock.

set shell := ["bash", "-euo", "pipefail", "-c"]

app := "app/app"
e2e := "app/e2e"
nightly := "nightly-2026-12-01"

# Serializes heavy runs on a machine that has the lock program; empty elsewhere
lock_program := home_directory() / ".claude/bin/with-machine-lock"
lock := if path_exists(lock_program) == "true" { quote(lock_program) } else { "" }

# A copy of the pinned version beside another one the machine may need; else the one on PATH
trufflehog_pinned := home_directory() / ".local/bin/trufflehog-3.100.1"
trufflehog := if path_exists(trufflehog_pinned) == "true" { quote(trufflehog_pinned) } else { "trufflehog" }

[private]
default:
    @just --list

# Run the unit, integration or E2E test whose name holds `name`; fails when none ran
test-one name: _require-cargo-nextest
    {{ lock }} scripts/test-one.sh {{ quote(name) }}

# Run every unit and integration test
test:
    {{ lock }} just _test

# Build the program and run the end-to-end scenarios on it
e2e:
    {{ lock }} scripts/run-e2e.sh

# Run the whole gate; flags as in `scripts/qa.sh --help`
check *flags:
    {{ lock }} scripts/qa.sh {{ flags }}

# Install the git hooks, once per clone
hooks:
    scripts/install-hooks.sh

# Check, build, pack, tag and upload a release from this Mac; `--dry-run` stops before the tag
release *flags:
    {{ lock }} scripts/release.sh {{ flags }}

_require-cargo-nextest:
    @cargo nextest --version 2>/dev/null | grep -q ' 0.9.152 ' || { echo "cargo-nextest 0.9.152 missing: cargo install cargo-nextest --version 0.9.152 --locked" >&2; exit 1; }

_test: _require-cargo-nextest
    cd {{ app }} && cargo nextest run --workspace --locked --no-tests=pass

# Formatting of both workspaces
[private]
format:
    cd {{ app }} && cargo fmt --all -- --check
    cd {{ e2e }} && cargo fmt --all -- --check

# Clippy on every target of both workspaces, warnings as errors
[private]
lint:
    cd {{ app }} && cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    cd {{ e2e }} && cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

[private]
typecheck:
    cd {{ app }} && cargo check --workspace --all-targets --locked
    cd {{ e2e }} && cargo check --workspace --all-targets --locked

[private]
doc:
    cd {{ app }} && RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --document-private-items

_require-gitleaks:
    @gitleaks version 2>/dev/null | grep -qx 8.30.1 || { echo "gitleaks 8.30.1 missing: go install github.com/zricethezav/gitleaks/v8@v8.30.1" >&2; exit 1; }

# Secrets in the working tree
[private]
secrets: _require-gitleaks
    gitleaks dir --redact --no-banner --verbose .

_require-trufflehog:
    @{{ trufflehog }} --version 2>&1 | grep -q '3.100.1' || { echo "trufflehog 3.100.1 missing: download it from https://github.com/trufflesecurity/trufflehog/releases/tag/v3.100.1 to PATH or to ~/.local/bin/trufflehog-3.100.1" >&2; exit 1; }

# Secrets anywhere in the git history
[private]
secrets-history: _require-trufflehog
    {{ trufflehog }} git file://. --no-only-verified --fail --no-update

_require-editorconfig-checker:
    @editorconfig-checker --version 2>/dev/null | grep -q '4.0.2' || { echo "editorconfig-checker 4.0.2 missing: go install github.com/editorconfig-checker/editorconfig-checker/v4/cmd/editorconfig-checker@v4.0.2" >&2; exit 1; }

[private]
editorconfig: _require-editorconfig-checker
    editorconfig-checker

_require-rust-code-analysis:
    @rust-code-analysis-cli --version 2>/dev/null | grep -q ' 0.0.25' || { echo "rust-code-analysis-cli 0.0.25 missing: cargo install rust-code-analysis-cli --version 0.0.25 --locked" >&2; exit 1; }

# Cyclomatic, cognitive and maintainability figures per function; a file the tool cannot read fails
[private]
complexity: _require-rust-code-analysis
    scripts/report-complexity.sh

_require-cargo-machete:
    @cargo machete --version 2>/dev/null | grep -q '0.9.2' || { echo "cargo-machete 0.9.2 missing: cargo install cargo-machete --version 0.9.2 --locked" >&2; exit 1; }

[private]
machete: _require-cargo-machete
    cargo machete --skip-target-dir {{ app }} {{ e2e }}

_require-cargo-geiger:
    @cargo geiger --version 2>/dev/null | grep -q ' 0.14.0' || { echo "cargo-geiger 0.14.0 missing: cargo install cargo-geiger --version 0.14.0 --locked" >&2; exit 1; }

# `unsafe` uses per crate against metrics/unsafe.tsv
[private]
unsafe-count: _require-cargo-geiger
    scripts/count-unsafe.sh

_require-cargo-semver-checks:
    @cargo semver-checks --version 2>/dev/null | grep -q ' 0.51.0' || { echo "cargo-semver-checks 0.51.0 missing: cargo install cargo-semver-checks --version 0.51.0 --locked" >&2; exit 1; }

# API breaks of the library crates against the last release tag
[private]
semver: _require-cargo-semver-checks
    #!/usr/bin/env bash
    set -euo pipefail
    cd app/app
    if ! find components -name lib.rs -path '*/src/*' 2>/dev/null | grep -q .; then
      echo "no library crate: no API to compare"
      exit 0
    fi
    tag="$(git describe --tags --abbrev=0 2>/dev/null || true)"
    if [ -z "${tag}" ]; then
      echo "no release yet: no API to compare with"
      exit 0
    fi
    cargo semver-checks --workspace --baseline-rev "${tag}"

_require-cargo-modules:
    @cargo modules --version 2>/dev/null | grep -q ' 0.28.0' || { echo "cargo-modules 0.28.0 missing: cargo install cargo-modules --version 0.28.0 --locked" >&2; exit 1; }

# Dependency cycles between the modules of each crate
[private]
modules: _require-cargo-modules
    scripts/find-module-cycles.sh

_require-typos:
    @typos --version 2>/dev/null | grep -q ' 1.51.1' || { echo "typos 1.51.1 missing: cargo install typos-cli --version 1.51.1 --locked" >&2; exit 1; }

[private]
typos: _require-typos
    typos

_require-shellcheck:
    @shellcheck --version 2>/dev/null | grep -q 'version: 0.11.0' || { echo "shellcheck 0.11.0 missing: brew install shellcheck" >&2; exit 1; }

# Shellcheck over every script, git hook and bash recipe body
[private]
recipes: _require-shellcheck
    #!/usr/bin/env bash
    set -euo pipefail
    shellcheck --external-sources scripts/*.sh scripts/*/*.sh .githooks/*
    work="$(mktemp -d)"
    trap 'rm -rf "${work}"' EXIT
    while IFS= read -r recipe; do
      just --show "${recipe}" | sed -n '/^    #!/,$p' | sed 's/^    //' >"${work}/${recipe}.sh"
      shellcheck --shell bash "${work}/${recipe}.sh"
    done < <(just --dump --dump-format json | jq -r '.recipes[] | select(.shebang) | .name')

_require-jscpd:
    @jscpd --version 2>/dev/null | grep -q '5.4.2' || { echo "jscpd 5.4.2 missing: npm install --global jscpd@5.4.2" >&2; exit 1; }

# Copied code, budget in .jscpd.json
[private]
dup: _require-jscpd
    jscpd app

_require-ast-grep:
    @ast-grep --version 2>/dev/null | grep -q ' 0.51.3' || { echo "ast-grep 0.51.3 missing: cargo install ast-grep --version 0.51.3 --locked" >&2; exit 1; }

# Magic numbers, tests without asserts, primitive domain fields, Deserialize without deny_unknown_fields
[private]
magic: _require-ast-grep
    #!/usr/bin/env bash
    set -euo pipefail
    sources=()
    for folder in app/app/apps/*/src app/app/components/*/src; do
      if [ -d "${folder}" ]; then sources+=("${folder}"); fi
    done
    tests=(app/e2e/tests)
    for folder in app/app/apps/*/tests app/app/components/*/tests; do
      if [ -d "${folder}" ]; then tests+=("${folder}"); fi
    done
    ast-grep scan --rule ast-grep/no-magic-numbers.yml --error "${sources[@]}"
    ast-grep scan --rule ast-grep/test-without-assert.yml --error "${sources[@]}" "${tests[@]}"
    ast-grep scan --rule ast-grep/domain-primitive-field.yml --error "${sources[@]}"
    ast-grep scan --rule ast-grep/serde-deny-unknown.yml --error "${sources[@]}"

# The structural rules of ast-grep/rules, each proven by its own test first
[private]
ast-grep: _require-ast-grep
    ast-grep test --config ast-grep/sgconfig.yml --skip-snapshot-tests
    ast-grep scan --config ast-grep/sgconfig.yml --error app

_require-taplo:
    @taplo --version 2>/dev/null | grep -q ' 0.10.0' || { echo "taplo 0.10.0 missing: cargo install taplo-cli --version 0.10.0 --locked" >&2; exit 1; }

_require-cargo-sort:
    @cargo sort --version 2>/dev/null | grep -q ' 2.1.5' || { echo "cargo-sort 2.1.5 missing: cargo install cargo-sort --version 2.1.5 --locked" >&2; exit 1; }

# Layout of every TOML file and key order of every Cargo.toml
[private]
toml: _require-taplo _require-cargo-sort
    taplo fmt --check
    cd {{ app }} && cargo sort --check --workspace
    cd {{ e2e }} && cargo sort --check --workspace

[private]
sql-types:
    scripts/check-sql-types.sh

_require-cargo-deny:
    @cargo deny --version 2>/dev/null | grep -q ' 0.20.2' || { echo "cargo-deny 0.20.2 missing: cargo install cargo-deny --version 0.20.2 --locked" >&2; exit 1; }

# Advisories, licenses, bans and sources of both workspaces
[private]
deny: _require-cargo-deny
    cd {{ app }} && cargo deny --log-level error check
    cd {{ e2e }} && cargo deny --log-level error check

_require-miri:
    @cargo +{{ nightly }} miri --version >/dev/null 2>&1 || { echo "miri on {{ nightly }} missing: rustup toolchain install {{ nightly }} --component miri" >&2; exit 1; }

# Undefined behavior in the tests of each crate whose src/ holds `unsafe`
[private]
miri: _require-miri
    scripts/run-miri.sh {{ nightly }}

_require-cargo-llvm-cov:
    @cargo llvm-cov --version 2>/dev/null | grep -q ' 0.9.1' || { echo "cargo-llvm-cov 0.9.1 missing: cargo install cargo-llvm-cov --version 0.9.1 --locked" >&2; exit 1; }

[private]
coverage: _require-cargo-llvm-cov
    cd {{ app }} && cargo llvm-cov --workspace --locked --fail-under-lines 80
