## Why

The repository is public on GitHub but holds only agent instructions: no code layout, no check commands, no license, no README. Every later change needs a workspace to build in and one command that says the work is good. A visitor needs to see what the project is, that it is early, and under which license it may be used. The owner, 2026-12-16 (translated): "include the repository initialization, the readme, the license; this is an open project".

## What Changes

- The Rust workspace in the hexagonal layout (design D1), with one program, `codemode-sandbox`, that so far only prints its version and help, and a separate workspace for end-to-end tests.
- One check command that runs every check of the kit's Rust stack (format, lint, static analysis, architecture rules, secrets, licenses of dependencies, all test levels, release build, coverage), and a short command for one test. The pre-commit hook scans for secrets, and a second hook checks the form of the commit message.
- One release command that runs on the owner's machine: checks, build for Apple Silicon, archive with its SHA-256 file, tag, GitHub Release. No GitHub Actions or other CI file.
- `LICENSE-MIT` and `LICENSE-APACHE` from the official texts, and `MIT OR Apache-2.0` in every package manifest.
- `README.md`: what the program does and for whom, how it works in a few lines, the security idea (microVM, no network, keys stay on the host), the platform (macOS on Apple Silicon), an honest "early, not usable yet" status, how to build from source, and the license section with the contribution clause.
- `CONTRIBUTING.md` (how to build, check and propose a change) and `SECURITY.md` (how to report a vulnerability privately): the product is a security boundary, so a reporter needs a private way in.
- GitHub repository topics; the description is already set.
- `AGENTS.md`, `.claude/kit.yaml` and `openspec/config.yaml`: the real layout, check commands, test locations, version file and release command instead of "set by `project-foundation`".

Current stage: Idea. Target stage: PoC.
Scope: repository layout, checks, local release command, license, README and the two community files.
Acceptance bar: on a clean clone the check command passes and the built program prints its version; each check is proved able to fail; GitHub shows the dual license and the README; no placeholder is left in the agent instructions; no CI workflow exists.
Out of scope: any sandbox, MCP or SDK code; the install script (`one-command-install`); full user documentation (`public-launch`); publishing to crates.io or npm.
Interface: CLI/TUI (version and help only).

Read first: [the settled decisions, facts and traps for the design](assets/design-notes.md). The specs are written; the `design` stage starts from these notes.

## Capabilities

### New Capabilities

- `program-info`: the program tells its version and its commands.

## Impact

- New: the Cargo workspaces, `justfile`, `scripts/`, tool configs, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE`, `CONTRIBUTING.md`, `SECURITY.md`.
- Edited: `AGENTS.md`, `.claude/kit.yaml`, `openspec/config.yaml`.

## Open points

Settled in `design.md`; the owner may overrule:

- The name in `LICENSE-MIT` is "Aleksandr Volkov", as in the commits.
- Security reports go through GitHub's private vulnerability reporting; the owner switches it on in the repository settings.
- No release from this change: the first one is 0.1.0 of `first-script-path`.

The owner answered "Accept" to the design gate on 2026-12-16, which showed this proposal, the specs and the design with "no release, stays 0.0.0".

## Kept apart

- `sandbox-probes`: throwaway experiments that answer whether the approach works; they need no workspace and can run at the same time.
- `one-command-install`: needs a program worth installing.
- `public-launch`: the full documentation describes features that do not exist yet.
- `first-script-path`: the first product code; this change ends where the checks pass on an empty program.

## Release

SemVer: no release — the program has no useful behavior yet. For this change alone this replaces `AGENTS.md` § Release ("every change with behavior change … bumps the version") and the "no release" rule of `openspec/config.yaml`: a release of a program that only prints its version would mislead a visitor.
Target version: 0.0.0.
