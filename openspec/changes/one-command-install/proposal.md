## Why

Success criterion 1 is "installed by one command, first script within 5 minutes". The program needs a signature with a special right to start a VM, which no user should have to know about. The owner decided: no brew and no paid Apple certificate.

## What Changes

- `curl -fsSL https://…/install.sh | sh` installs the program:
  1. checks that this is a Mac on Apple Silicon, and says so plainly when it is not;
  2. downloads the archive from GitHub Releases and compares its SHA-256;
  3. puts the program into `~/.local/bin`, with no `sudo`;
  4. signs it ad hoc with the `com.apple.security.hypervisor` right (`codesign -s - --entitlements …`);
  5. checks that the program starts and can start a VM, then prints the next step: how to connect an agent.
- Running it again updates the program; the settings, keys and log stay. One command removes the program, and says what it leaves behind.
- A failed or broken download changes nothing that was installed before.
- For people with Rust: `cargo install`, with the signing step explained or done by the program.
- A command that connects the program to an agent (Claude Code, Cursor, Codex), or prints the exact lines for it.

Current stage: Prototype. Target stage: MVP.
Scope: install, update, remove and connect, on macOS with Apple Silicon.
Acceptance bar: on a Mac account that never had the program, one command installs it and the first script runs within 5 minutes; a changed archive is refused; an Intel Mac and Linux get a clear message and no change; update and removal work as described.
Out of scope: Homebrew, a paid certificate and notarization, Linux, Windows, updates without asking.
Interface: CLI/TUI (the install script's output and the connect command).

## Capabilities

### New Capabilities

- `installation`: installing, updating and removing the program.
- `agent-connection`: connecting the program to an agent.

## Impact

- `install.sh`, the local release command (it uploads the archive, its hash and the script), the README's install section.

## Open points

- The script's address. Proposed: the raw file of the latest GitHub Release, so no site is needed.
- Where the VM image comes from. Proposed: downloaded at install with its hash checked, so the first script does not wait for it.
- Publishing to crates.io, which `cargo install codemode-sandbox` needs; the name was free on 2026-12-16. Proposed: publish with this change. A published version cannot be deleted, so the owner confirms it first.

## Kept apart

- `project-foundation`: holds the local release command; this change adds what a user runs.
- `public-launch`: the full documentation and the agent skills.
- `first-script-path`: makes the program useful and signs it in the local build; this change brings it to a user's Mac.

## Release

SemVer: MINOR — new capability.
Target version: 0.5.0.
