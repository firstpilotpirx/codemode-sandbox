# Design

## Context

The repository holds only agent instructions and planning documents; see proposal.md for the motivation. Nine later changes build inside the folders and run the commands this change names. `sandbox-probes` runs at the same time and adds `spikes/` with throwaway code in several languages.

The kit's check scripts (`~/.claude/templates/check-scripts/`) expect the Cargo workspace at the repository root. Here it sits in `app/app/`, so an unchanged copy finds no code and passes without checking anything.

## Goals / Non-Goals

**Goals:**

- One command proves the work is good, and it is known that every check in it can fail.
- The folder names and commands stay the same for all later changes.
- A visitor of the repository reads only what is true today.

**Non-Goals:**

- No `components/*` crate, port or adapter: the first one comes with `first-script-path`.
- No wave runner (`full-check.sh`): the gate of one small binary is short. `qa.sh` is the one entry point.
- No signing: the linker's ad-hoc signature is enough on Apple Silicon.

## Interface mock

[The terminal output of the program](mock/cli.page.yaml): help, version and the answer to an unknown command. The owner saw it with the scope question on 2026-12-16.

## Decisions

### D1. Layout

System name `app` (`~/.claude/rules-custom/architecture-rust.md` § 2).

| Path | Holds |
| --- | --- |
| `rust-toolchain.toml`, `justfile`, `.editorconfig`, `rustfmt.toml` | shared by both workspaces |
| `app/app/` | the Cargo workspace; `version` in `[workspace.package]` of its `Cargo.toml` is the version file |
| `app/app/apps/codemode-sandbox/` | the binary: argument parsing and wiring only |
| `app/app/components/` | created by later changes: `scripts` (the agent's entry, running scripts, the sandbox), `sources` (connected MCP servers, function catalog, keys), `access` (rules, call log, settings). No empty crate now |
| `app/e2e/` | its own workspace: cucumber scenarios on the built binary |
| `scripts/`, `ast-grep/`, `tests/gate_fixtures/` | the gate and the proof that each check can fail |
| `docs/decisions/` | decision records |
| `spikes/` | throwaway probes of `sandbox-probes`, outside both workspaces and outside the gate |

Rejected: the workspace at the repository root. It would fit the templates unchanged, but the kit's layout keeps workspaces as siblings under the system folder, and the owner's notes settled it.

### D2. The program

- `clap` `=4.6.10` (derive) parses the arguments. `src/cli.rs` holds the command definition, `src/main.rs` only runs it.
- Commands: `version` and `help`; options `--version` and `--help`. No command at all prints the help and fails with exit code 2, as an unknown command does.
- The error for an unknown command is clap's own: it names the command and points to `--help`, on the error stream.
- Colors are clap's: none in a pipe, with `NO_COLOR` or with `TERM=dumb`. No color crate is added until a command prints its own text.

Rejected: parsing by hand (every later command would pay for it); only `--version` with no `version` command (then "unknown command" has no command list to point to).

### D3. The checks fit the nested workspaces

- The tools, versions and configs come from the `adopt-check-tools` skill and the tables of `tech-matrix.md` and `tech-matrix-rust.md`. Rust 1.99.0 is pinned once, at the repository root, so both workspaces use it.
- `scripts/lib/qa-stages.sh` gets two values: `APP_WORKSPACE=app/app` and `E2E_DIR=app/e2e`. Cargo stages run in `app/app`. Format, lint, typecheck, `deny` and `toml` run in `app/e2e` too: test code is code.
- Checks that look for `apps/*` and `components/*` get `QA_ROOT=app/app`, the switch every check already reads. Checks over the whole repository keep the root.
- `check-toolchain-parity.sh` skips a manifest that is only a workspace root (`[workspace]` with no `[package]`): it is where the conventions are declared, not a member.
- Code checks skip `spikes/`; the secret scans do not.
- markdownlint and typos skip the generated OpenSpec skills and commands under `.claude/` and the planning documents under `openspec/changes/`. This narrows R-174 ("every `*.md`"): the first are overwritten by every OpenSpec update, the second are working notes; the owner accepted it at the design gate on 2026-12-16. The link check (lychee) reads every Markdown file.
- The Markdown line limit (MD013) is 120 characters instead of the tool's default 80, the owner's decision of 2026-12-17; table rows are exempt, as they cannot wrap.
- Stages that find nothing to check (no library crate, no `unsafe`, no migration) stay and say so.

Rejected: passing the checks an unchanged root, as they would pass on nothing; a private fork of the checks, as kit updates would be lost.

### D4. Every check is proved able to fail

- Each `scripts/check-*.sh` owns a violation and a clean tree in `tests/gate_fixtures/`, run by `check-gate-fixtures.sh` on every gate. The checks whose subject is this repository itself stand in `exempt.tsv` with their reason.
- The same proof is needed for the nested layout: a breach planted under `app/app/apps/` must fail the gate, not only a fixture tree.
- For every other stage (format, lint, deny, secrets and so on) one breach is planted by hand once. The table of stage, breach and the failing line goes to `assets/gate-proof.md` of this change.

### D5. Commands

| Command | Does |
| --- | --- |
| `just test-one <name>` | the unit, integration or E2E test whose name holds `<name>`; fails when none ran |
| `just test` | every unit and integration test |
| `just e2e` | builds the program and runs the scenarios on it |
| `just check` | `scripts/qa.sh`, the whole gate |
| `just hooks` | installs the git hooks, once per clone |
| `just release [--dry-run]` | § D7 |

Public recipes that build or test run under `~/.claude/bin/with-machine-lock` when it exists and without it otherwise: a contributor has no agent-kit. `.claude/kit.yaml` gets `version_file`, `build_inputs`, `after_edit: just test`, `after_group: just test`, `before_merge: just check` and `release.command: just release`; `AGENTS.md` names the same commands.

### D6. Git hooks

- `pre-commit` runs gitleaks on the staged files only; `commit-msg` checks the Conventional Commits form. There is no `pre-push` hook.
- No hook after an agent's write: `hook-post-write.sh` is not copied. `qa.sh --file <path>` stays for a check of one file by hand.
- The full gate runs once per change, before the merge.

The kit's R-128 runs the whole gate on every commit and push. `AGENTS.md` § How to verify a change says the checks run once per change, and the proposal asks the hook only for secrets; the project's own decision wins, and the owner accepted it at the design gate on 2026-12-16. Agents commit planning documents many times a day, each such commit would wait for a full build. `check-hooks-installed.sh` is changed to demand what this section says.

### D7. Release on this Mac only

`scripts/release.sh` behind `just release`:

1. refuses a dirty tree, a branch other than `main` and an existing tag;
2. runs the gate;
3. builds `--release` for `aarch64-apple-darwin`;
4. packs `codemode-sandbox-v<version>-aarch64-apple-darwin.tar.gz` (binary, both licenses, README) into `dist/` and writes the `.sha256` file;
5. tags and uploads both files with `gh release create`.

`--dry-run` does steps 1–4; a wrong branch or an existing tag is then only a warning, because it runs on the work branch. This change runs only the dry run.

### D8. Dependencies of the tests

- Two `deny.toml` files. `app/app/deny.toml` is the kit's allow-list unchanged: it judges what users receive.
- `app/e2e/deny.toml` judges test dependencies too (`include-dev`), only for `aarch64-apple-darwin`, the one platform the project supports. It is the same list with exceptions for `cucumber` `=0.23.0`, the kit's scenario runner, which no user receives: license `BlueOak-1.0.0` for exactly `synthez`, `synthez-core` and `synthez-codegen`; two versions of `syn`; advisory RUSTSEC-2026-0542 (`humantime`, unmaintained) if it applies. Each carries its reason and the number of this change's pull request, `# WHY: … (#N)`. The owner accepted the exceptions at the design gate on 2026-12-16.

Rejected: adding the license to the shared allow-list, which would admit it into the shipped program too; a runner other than the kit's.

### D9. License, README and community files

- Both full texts are copied from the official sources, the Apache text unchanged. `LICENSE-MIT` names "Aleksandr Volkov", year 2026. Every package states `license = "MIT OR Apache-2.0"` and `publish = false`, since crates.io is put off.
- README says only what is true today: what the program will do, "early, not usable yet", macOS on Apple Silicon, build from source. No install command, no numbers, no feature that does not exist. Its last section is `## License` with the contribution clause of `tech-matrix.md` § Open-source license, word for word.
- `SECURITY.md` points to GitHub's private vulnerability reporting and gives no email address. It is off today; the owner turns it on.
- GitHub topics: `mcp`, `ai-agents`, `code-mode`, `sandbox`, `microvm`, `macos`, `apple-silicon`, `rust`; set after the merge.

### D10. Never

- No `.github/workflows/` and no other CI file, even if a template brings one. No mutation tests.
- No local path, employer or email address in any file: the repository is public.

## Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `program-info` | The user asks for the version | E2E |
| `program-info` | The user types an unknown command | E2E |

Below them: a unit test of the command definition and an integration test that runs the binary from inside the workspace, which also gives the coverage stage something to measure. The expected version reaches the E2E step from `Cargo.toml` through an environment variable, never as a literal.

## Risks / Trade-offs

- [A check looks in the wrong folder and passes on nothing] → the planted breach under `app/app/apps/` of D4.
- [A changed kit script drifts from the kit] → changes stay at the top of each file as values; the two logic changes are named in D3 and D6.
- [`AGENTS.md` is edited by `sandbox-probes` too] → this change fills only the placeholder sections and the layout; the later merge keeps both.
- [`core.hooksPath` is shared by all worktrees of the clone] → a branch without `.githooks/` runs no hook, so other sessions are not stopped; hooks are installed in the last task group.
- [Private reports do not arrive until the owner turns them on] → listed as a manual step, and `SECURITY.md` asks for no public issue.
