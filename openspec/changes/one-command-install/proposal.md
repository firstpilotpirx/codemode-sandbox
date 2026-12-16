## Why

Success criterion 1 is "installed by one command, first script within 5 minutes". Besides the program it needs a separate VM runtime and an image, which no user should have to know about. The owner decided: no brew and no paid Apple certificate.

## What Changes

- `curl -fsSL https://…/install.sh | sh` installs the program:
  1. checks that this is a Mac on Apple Silicon, and says so plainly when it is not;
  2. downloads the archive from GitHub Releases and compares its SHA-256;
  3. puts the program into `~/.local/bin`, with no `sudo`;
  4. fetches the VM runtime and the image, compares their hashes, and runs a test script in a sandbox;
  5. prints the next step: how to connect an agent.
- Running it again updates the program; the settings, keys and log stay. One command removes the program, and says what it leaves behind.
- A failed or broken download changes nothing that was installed before.
- For people with Rust: `cargo install`, then the program's own setup command.
- A command that connects the program to an agent (Claude Code, Cursor, Codex), or prints the exact lines for it.

Current stage: Prototype. Target stage: MVP.
Scope: install, update, remove and connect, on macOS with Apple Silicon.
Acceptance bar: on a Mac account that never had the program, one command installs it and the first script runs within 5 minutes; a changed archive is refused; an Intel Mac and Linux get a clear message and no change; update and removal work as described.
Out of scope: Homebrew, a paid certificate and notarization, Linux, Windows, updates without asking.
Interface: CLI/TUI (the install script's output and the connect command).

Read first: [the settled decisions, facts and traps for the design](assets/design-notes.md). The specs are written; the `design` stage starts from these notes.

## Capabilities

### New Capabilities

- `installation`: installing, updating and removing the program.
- `agent-connection`: connecting the program to an agent.

## Impact

- `install.sh`, the local release command (it uploads the archive, its hash and the script), the README's install section.

## Open points

- **For the owner, during the change:** publishing to crates.io cannot be undone, so the owner does it or says yes to it. Without that yes the change lands without `cargo install`.

Settled in the design notes: no signing step is needed (the notes assumed one); the script's address is the latest GitHub release; runtime and image are downloaded at install.

## Kept apart

- `project-foundation`: holds the local release command; this change adds what a user runs.
- `public-launch`: the full documentation and the agent skills.
- `first-script-path`: makes the program useful and signs it in the local build; this change brings it to a user's Mac.

## Release

SemVer: MINOR — new capability.
Target version: 0.5.0. Changes may land in another order: if `main` already has this version or a later one when the run starts, take the next MINOR and correct this line first.
