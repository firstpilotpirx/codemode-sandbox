# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Context

An empty public repository. `AGENTS.md` holds the owner's decisions. This change builds the frame that nine later changes fill, so its folder names and commands are used everywhere after it.

## Decisions

**D1. Layout** (`~/.claude/rules-custom/architecture-rust.md`, system name `app`):

| Path | Holds |
| --- | --- |
| `app/app/` | the Cargo workspace; `version` in `[workspace.package]` of its `Cargo.toml` is the version file |
| `app/app/apps/codemode-sandbox/` | the binary: argument parsing and wiring only |
| `app/app/components/` | created by later changes: `scripts` (the agent's entry, running scripts, the sandbox), `sources` (connected MCP servers, function catalog, keys), `access` (rules, call log, settings). Do not create empty crates now |
| `app/e2e/` | its own workspace: cucumber scenarios on the built binary |
| `scripts/`, `tests/gate_fixtures/` | the gate and the proof that each check can fail |
| `docs/decisions/` | decision records |
| `spikes/` | throwaway probes, outside both workspaces and outside the code and text checks |

**D2. Tools come from the kit, not from memory.** Use the `adopt-check-tools` skill; take every version from `tech-matrix.md` and `tech-matrix-rust.md`. Rust is pinned in `rust-toolchain.toml` to the version the matrix names.

**D3. Commands.** `just test-one <name>`, `just test`, `just check` (runs `scripts/qa.sh`, the whole gate) and `just release`. Put them into `.claude/kit.yaml` (`after_edit`, `after_group`, `before_merge`, `release.command`, `version_file`, `build_inputs`) and into `AGENTS.md`.

**D4. Release on this Mac only.** `just release` refuses a dirty tree, a branch other than `main` and an existing tag; then it runs the gate, builds `--release` for `aarch64-apple-darwin`, packs `codemode-sandbox-v<version>-aarch64-apple-darwin.tar.gz` (binary, both licenses, README), writes the `.sha256` file, tags, and uploads both files with `gh release create`. It must have a dry-run form that does all but the tag and the upload, and in which a wrong branch or an existing tag is only a warning: it is run on the work branch. This change runs only the dry run.

**D5. License.** Both full texts are copied from the official sources (the Apache text unchanged); the name in `LICENSE-MIT` is "Aleksandr Volkov", year 2026. README's last section is `## License` with the contribution clause of `tech-matrix.md` § Open-source license, word for word.

**D6. README says only what is true today**: what it will do, "early, not usable yet", macOS on Apple Silicon, build from source. No install command, no numbers, no feature that does not exist.

## Traps

- No `.github/workflows/` and no other CI file, even if a template brings one. No mutation tests.
- The gate must pass on a workspace with one small binary: coverage and test stages that find nothing to test must not fail the run and must not be removed.
- `SECURITY.md` points to GitHub's private vulnerability reporting. Turning that on is a repository setting: list it as a manual step for the owner, do not write an email address instead.
- Never write local paths, an employer or an email address into a file: the repository is public.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `program-info` | The user asks for the version | E2E |
| `program-info` | The user types an unknown command | E2E |
