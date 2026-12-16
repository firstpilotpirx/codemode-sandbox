## 1. Version and help

Files: rust-toolchain.toml, rustfmt.toml, app/app/, app/e2e/
Needs: none

- [x] 1.1 Create both workspaces (design D1): toolchain pin, `app/app/Cargo.toml` with version 0.0.0, lints, license and `publish = false`, an empty `codemode-sandbox` binary, and the `app/e2e` cucumber harness that takes the program's path and the expected version from the environment
- [x] 1.2 Red: E2E scenario "The user asks for the version", and a unit test of the command definition
- [x] 1.3 Red: E2E scenario "The user types an unknown command" (message on the error stream, points to the list, non-zero exit code), and an integration test that runs the binary
- [x] 1.4 Green: `cli.rs` and `main.rs` with clap make "The user asks for the version" pass, for `--version` and `version`
- [x] 1.5 Green: "The user types an unknown command" passes; help, version and error texts match `mock/cli.page.yaml`
- [x] 1.6 Commit the group

## 2. The gate

Files: justfile, scripts/, ast-grep/, tests/gate_fixtures/, .githooks/, .editorconfig, .gitignore, .gitleaks.toml, .jscpd.json, _typos.toml, .markdownlint-cli2.yaml, app/app/deny.toml, app/app/clippy.toml, app/app/.config/, app/e2e/deny.toml, app/e2e/clippy.toml, metrics/
Needs: 1

- [x] 2.1 Install the tools the matrix names at its exact versions where they are missing or differ (cargo-nextest, trufflehog, markdownlint-cli2, lychee, shfmt, miri)
- [x] 2.2 Copy and configure the fitting tools with the `adopt-check-tools` skill (its steps 1–4 only; no own branch, commit or PR), no CI file and no mutation tests
- [x] 2.3 Fit the checks to the nested workspaces (design D3): workspace paths, `QA_ROOT` per check, both workspaces for format, lint, typecheck, `deny` and `toml`, the workspace-root case of `check-toolchain-parity.sh`, `spikes/` and generated files left out of code and text checks but not of the secret scans or the link check (which reads every Markdown file)
- [x] 2.4 Write the `justfile` recipes of design D5 but `release`: `test-one`, `test`, `e2e`, `check`, `hooks`; the machine lock only where it exists; `test-one` fails when no test ran
- [ ] 2.5 Write the hooks of design D6 and change `check-hooks-installed.sh` with its fixture pair to demand them and no write hook; do not install them yet
- [x] 2.6 Write the two `deny.toml` files of design D8, each exception with `# WHY: … (#N)`, N = 2, the pull request of this change
- [x] 2.7 Commit the group

## 3. Texts of a public repository

Files: LICENSE-MIT, LICENSE-APACHE, README.md, CONTRIBUTING.md, SECURITY.md
Needs: none

- [x] 3.1 Add both license texts from the official sources; compare the Apache text with its source byte for byte
- [x] 3.2 Write `README.md` (design D9): what is true today, build from source, `## License` last with the contribution clause word for word
- [x] 3.3 Write `CONTRIBUTING.md` (build, check, propose a change) and `SECURITY.md` (private vulnerability reporting, no email address)
- [x] 3.4 Commit the group

## 4. Release command

Files: justfile, scripts/release.sh
Needs: 1, 2, 3

- [ ] 4.1 Write `scripts/release.sh` and `just release [--dry-run]` (design D7)
- [ ] 4.2 Prove the refusals without a tag or an upload: a dirty tree, a branch other than `main`, an existing tag in a scratch clone
- [ ] 4.3 Commit the group

## 5. Instructions, proof and the whole gate

Files: AGENTS.md, .claude/kit.yaml, openspec/config.yaml, docs/decisions/, openspec/changes/project-foundation/assets/, justfile, scripts/, tests/gate_fixtures/, app/
Needs: 1, 2, 3, 4

- [ ] 5.1 Replace every "set by `project-foundation`" in `AGENTS.md` and fill `.claude/kit.yaml` and `openspec/config.yaml` (layout, commands, test locations, version file, release command); `AGENTS.md` names the two project decisions on hooks and test licenses, recorded in `docs/decisions/`
- [ ] 5.2 Install the git hooks with `just hooks`
- [ ] 5.3 Plant one breach per stage, one of them under `app/app/apps/` for the architecture rules, see the stage fail, remove it; record stage, breach and failing line in `assets/gate-proof.md`
- [ ] 5.4 Run `just check` until it passes, then `just release --dry-run`; check the archive's content and its SHA-256 file
- [ ] 5.5 No version bump: no release
- [ ] 5.6 Commit the group

## Manual checks

The owner turns on private vulnerability reporting in the repository settings (Settings → Advanced Security). Nothing else: the GitHub topics are set from the session after the merge.
