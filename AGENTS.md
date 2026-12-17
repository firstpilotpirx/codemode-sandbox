# codemode-sandbox — AI agent instructions

## Project rules

Engineering rules and skills are global (`~/.claude/`, installed from agent-kit). The rule index in
`~/.claude/rules/index.md` is always loaded; individual rules are lazy-loaded from `~/.claude/rules-custom/` when their
trigger fires.

### Tech Stack & Workflow

- **Primary language:** Rust. Use the `~/.claude/rules-custom/*-rust.md` variants (architecture, naming-conventions,
  tech-matrix, testing-unit/integration/e2e) wherever a rule links to a per-language file.
- **Change workflow:** OpenSpec (`openspec/` directory, `opsx:*` commands/skills — `new`, `continue`, `apply`, `verify`,
  `archive`, etc.). All feature/change work goes through OpenSpec artifacts, not ad-hoc research/design/plan/implement
  docs.
- **Sources of truth, in order:** (1) the specification — the OpenSpec artifacts under `openspec/`; (2) the code.
  Nothing else outranks them.
- **No glossary.** The project keeps no vocabulary document of any kind. A term that needs defining is defined in the
  spec that uses it; a name that needs deciding is decided in that capability's spec and design artifacts.

## What this project is

A program on the developer's Mac that an AI agent (Claude Code, Cursor, Codex) connects to over MCP. Instead of calling
tools one by one, the agent writes one script; the script runs in an isolated microVM, calls the connected MCP servers
through an SDK (loops, conditions, retries) and only the final result goes back to the model. It saves tokens and steps,
keeps intermediate data out of the context, and neither the model nor the script ever sees a key. Second use: run any
code without the SDK, to check a hypothesis or a library's behavior.

Today `codemode-sandbox setup` prepares the Mac and `codemode-sandbox serve` is the MCP server: an agent finds functions,
reads their descriptions and runs a Python script in a microVM of its own, which calls local MCP servers over stdio.
Access rules, the call log, key storage, project files, other languages, waiting VMs and HTTP sources are not there yet;
the plan is the backlog (`kit backlog`).

### Decided by the owner

Do not reopen these without the owner.

| Topic | Decision |
| --- | --- |
| Host language | Rust |
| Where it runs | only locally, no cloud; first only macOS on Apple Silicon |
| Sandbox | a microVM through the [microsandbox](https://github.com/superradcompany/microsandbox) library (libkrun inside); not Docker, not an in-process isolate |
| Who starts the sandbox | the host; the agent only hands over a script through MCP; microsandbox's own agent skill is not used |
| Sandbox network | none of its own; one channel, to the host only |
| Keys | only on the host |
| SDK languages | TypeScript, Python, Bash (no separate JavaScript SDK) |
| Languages without the SDK | Go, Java, Rust, TypeScript, Python, Bash; no C or C++ for now |
| MCP transports to sources | all: stdio, Streamable HTTP, the old HTTP + SSE |
| Interface | CLI, settings file, agent skills, call log; no GUI |
| Install | `curl -fsSL https://…/install.sh \| sh`; no brew, no paid Apple certificate |
| crates.io (`cargo install`) | later: only after everything is built, tested and its bugs are fixed, and only when the owner brings it up; until then no change is filed for it (draft proposal: commit `c10cfd1`) |
| Builds and releases | only on the owner's machine; no GitHub Actions or other CI; GitHub stores code and finished files |
| License | `MIT OR Apache-2.0` |

### Parts

| Part | Job |
| --- | --- |
| MCP server | the agent's entry: find SDK functions, show their description, run a script |
| VM pool | keeps 1–2 clean VMs; a VM is deleted after its script and a new one starts in the background |
| SDK | a fixed file in the sandbox that passes each call to the host and finds a function when it is called; only the signatures the agent reads are generated, from the MCP tools' JSON Schema |
| Access rules | checks every call before it leaves the host |
| MCP client | connects to the sources, adds the key, makes the real call |
| Keys | keys and OAuth tokens |
| Call log | which script called what, parameters, outcome, errors, time |
| CLI and settings | MCP servers, rules, folders, exclusions |

A call goes: script → SDK → host channel → access rules → MCP client → source. Two rules hold everywhere: a failed
script is never reported as successful, and every microsandbox call stays behind this project's own port, because the
library is a beta with breaking changes and must be replaceable (pin its exact version).

**Product lifecycle stage:** Prototype.

### Layout

| Path | Holds |
| --- | --- |
| `app/app/` | the Cargo workspace; `version` in `[workspace.package]` of its `Cargo.toml` is the version file |
| `app/app/apps/codemode-sandbox/` | the binary: argument parsing and wiring only |
| `app/app/components/scripts/` | the agent's entry, running scripts, the sandbox and its channel, the Python SDK, `setup`; reaches `sources` only through its gateway |
| `app/app/components/sources/` | connected MCP servers, their functions, and the settings file with its limits, which only this component reads |
| `app/app/components/access/` | not there yet; a later change creates it for the rules and the call log |
| `app/e2e/` | its own workspace: end-to-end scenarios on the built binary |
| `justfile`, `scripts/`, `ast-grep/`, `metrics/` | the check and release commands, their rules and recorded figures |
| `tests/gate_fixtures/` | the proof that each check script can fail |
| `docs/decisions/` | decision records, `ADR-NNN-<title>.md` |
| `spikes/` | throwaway probes, outside both workspaces and the code checks; the secret scans and the link check read it |

Project decisions that differ from the kit's rules:

- Git hooks check only secrets and the commit message: [ADR-001](docs/decisions/ADR-001-git-hooks.md).
- The end-to-end tests have their own license and dependency exceptions:
  [ADR-002](docs/decisions/ADR-002-test-dependency-licenses.md).
- The end-to-end tests use this project's own small MCP server
  (`app/app/components/sources/examples/test_source.rs`) as the source, an exception to "E2E without mocks": the real
  GitHub needs the owner's key and changes every day. The program, the VM, the channel and the MCP transport are real.
- The program uses the `microsandbox` crate, never the `msb` command, to run VMs; the crate brings three
  approved licenses, plus advisory and duplicate-version exceptions with written reasons:
  [ADR-003](docs/decisions/ADR-003-sandbox-runtime.md).

## Workflow — OpenSpec

Every feature, bug fix and behavior change runs through the stages below, in order. Changes without behavior change
(typos, formatting, renames, docs, dependency bumps) skip stages 1–3 and 6–7; they still go through a branch, the
checks, a PR and a merge.

| # | Stage | How | Done when |
| --- | --- | --- | --- |
| 1 | Explore (always) | `/opsx:explore` | the idea is clear and the scope settled; no files written |
| 2 | Propose | `/opsx:new`, then `/opsx:continue` per artifact (proposal → specs → design → tasks) | `kit proposal-lint <name>` and `openspec validate <name>` pass; the `plan-reviewer` agent answers `RESULT: PASS` |
| 3 | Approval | show the proposal to the user | the user approved it — **stop and wait**; no code before this |
| 4 | Branch | `kit branch <type>/<name>` (`feat`, `fix`, `chore`) | |
| 5 | Apply | `/opsx:apply`, test-first (§ TDD) | every task in `tasks.md` is checked; one commit per task group (`kit ship`) |
| 6 | Verify | `/opsx:verify`; then the `spec-test-reviewer` agent once, only for a change that is not small | no CRITICAL issues; for a reviewed change, `RESULT: PASS` |
| 7 | Archive | `/opsx:archive`, then commit | specs merged into `openspec/specs/`, change in `openspec/changes/archive/` |
| 8 | Full check | `kit verify` (§ How to verify a change) | passes on the final commit |
| 9 | Pull request | `kit pr` | the PR body lists the checks that ran |
| 10 | Manual run | the user, only for the areas `manual_run` in `.claude/kit.yaml` lists | the user confirmed it works |
| 11 | Merge | `kit land` | the change is on `main` and the main checkout is updated |
| 12 | Release | the release command of § Release, when `kit release-needed` names a version | tag `vX.Y.Z` and its release exist |

- Stages 4–12 are pre-authorized: commit, push, open the PR, squash-merge, tag and release without asking.
- Skills (agent-kit): `/create-change` files a change for later; `/proceed-change <name>` runs every stage, stopping
  only at the gates picked at start.

## TDD

Every behavior change in stage 5 is test-first (`tdd` skill):

1. **Red** — write the test for the new behavior and run only it; it fails because the behavior is missing.
2. **Green** — write the smallest code that makes it pass.
3. **Refactor** — clean up with the test green.

- `tasks.md` lists the Red task before the Green task for each behavior.
- A bug fix starts with a test that reproduces the bug.

## Gherkin

Each `.feature` scenario matches a spec scenario by meaning (`~/.claude/rules-custom/gherkin.md`); the design of each
change names the test level of every scenario.

| Level | Place | Runs with |
| --- | --- | --- |
| Unit | `*_test.rs` beside the code it tests | `just test` |
| Integration | `tests/*_integration_test.rs` of the crate | `just test` |
| E2E | `app/e2e/tests/features/<capability>.feature`, steps in `app/e2e/tests/steps/<capability>.rs` | `just e2e` |

## How to verify a change

| When | Command |
| --- | --- |
| At TDD Red and Green, on the new test | `just test-one <name>`: the unit, integration or E2E test whose name holds `<name>`; fails when none ran |
| Once per change, after the last task group | `kit verify` in the background; it runs the level `kit checks-needed` names, `just test` or `just check` |
| Before merge | `just check`, the whole gate (`scripts/qa.sh`) |

No check after an edit or a task group beyond the tests `tdd` writes; the checks run once per change.

## Release

The version file is `app/app/Cargo.toml`, `version` in `[workspace.package]` (SemVer, `~/.claude/rules-custom/semver.md`).

- Every change with behavior change states its bump and target version in the proposal and bumps the version in its last
  task group; `kit version-check <name>` checks both.
- A change without behavior change states "no release" and leaves the version alone.
- Version 0.0.0 means nothing to release yet: `just release` refuses it, and the first release is 0.1.0.
- After `kit land`, when `kit release-needed` names a version, run `just release` on `main`: it runs the gate, builds
  for Apple Silicon, packs, tags and uploads, all on this Mac. `just release --dry-run` stops before the tag.
