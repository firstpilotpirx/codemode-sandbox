# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Decisions

**D1. Two stages.** `install.sh` is short: check `uname` (Darwin, arm64; an arm64 Mac whose shell runs under Rosetta says x86_64, so ask `sysctl -n hw.optional.arm64`), download the archive from the GitHub release, compare it with the hash written in `install.sh` itself, unpack the program to a temporary name in the target folder, run its `setup` from there, and only after success rename it to `codemode-sandbox`. So a failed download of the runtime or the image leaves the old version working. Everything harder is in `setup`, in Rust, with tests.

**D2. The program needs no signature step of ours.** The planning notes wanted `codesign` with the hypervisor right. That is not needed: the separate program `msb` starts the VM and is published already signed with this right. The Rust linker gives our program the plain ad-hoc signature every Apple Silicon program needs. Never strip, patch or re-sign `msb`: a changed file no longer starts.

**D3. `msb` and `libkrunfw` come from microsandbox's own GitHub release**, with the version and SHA-256 compiled into our program. We do not put them into our archive: `libkrunfw` contains the Linux kernel (GPL-2.0), and passing it on would bring duties for our release.

**D4. `setup`** is safe to repeat: runtime, image, a test script that prints a known text, then "connect an agent: …". Each file is downloaded to a temporary name in the target folder, checked, then renamed. A runtime of another version, with its `MSB_HOME`, stands in its own folder and is deleted when no running program uses it.

**D5. Place** `~/.local/bin/codemode-sandbox`, replaced by a rename: a running program keeps the old file. Not a write over the old file, which macOS punishes by killing the program for a broken signature.

**D6. Address.** `https://github.com/firstpilotpirx/codemode-sandbox/releases/latest/download/install.sh`; the script is uploaded with each release and holds that release's version and hash. The whole script stands in a function called in its last line, so a half download runs nothing.

**D7. `connect claude|cursor|codex`.** Claude Code: call its own command `claude mcp add --scope user`, do not edit its files. Cursor: `~/.cursor/mcp.json`. Codex: `~/.codex/config.toml`, changed with `toml_edit`. Write the full path of the program: agents do not read the shell's search path. Keep a copy of a file before changing it. Check each agent's current form in its documentation at the start.

**D8. `uninstall`** and `uninstall --all-data`. Both refuse while a `serve` of this program runs, and name its process. Both also remove the entries `connect` wrote for Claude Code, Cursor and Codex, and only those; otherwise the agents would go on starting a missing program. The second asks for a typed yes and needs `--yes` when there is no terminal.

**D9. `cargo install codemode-sandbox`** works once the crates are on crates.io, followed by `codemode-sandbox setup`. Publishing cannot be undone: the run prepares it with `cargo publish --workspace --dry-run`, and **the owner publishes**. Without the owner's yes the README names only the install script.

## Traps

- Files fetched by `curl` get no quarantine mark, those from a browser do. Test both: for a marked file the README says what to do.
- Test the installer against a local web server with a made release, by an address from an environment variable; never against the real release in an automated test.
- `sh` on macOS is an old Bash in POSIX mode: no arrays, no `[[ ]]`; check with `shellcheck -s sh`.
- E2E tests with keys use the temporary keychain of `call-control` D4, never the login keychain. macOS may ask once for the key after an update: check the key part of "An update" in the manual run on the installed program.
- "A first installation" is tested with a new empty home folder (`HOME` set for the test) in the owner's own account. No extra macOS account is made, for tests or for the manual run (owner's decision of 2026-12-16).
- Tests use their own home folder, never the owner's real `~/.codemode-sandbox`, `~/.cursor` or `~/.codex`.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `installation` | A first installation | E2E and manual run |
| `installation` | The place is not on the search path | E2E |
| `installation` | An unsupported computer | E2E |
| `installation` | A changed file | E2E |
| `installation` | The connection breaks | E2E |
| `installation` | An update | E2E |
| `installation` | An update while an agent is connected | E2E |
| `installation` | Removing | E2E |
| `installation` | Removing everything | E2E |
| `agent-connection` | Claude Code is installed | E2E |
| `agent-connection` | The agent is not installed | slice |
| `agent-connection` | It is already connected | slice |
| `agent-connection` | The agent's settings cannot be read | slice |
| `installation` | Removing while an agent is connected | E2E |
| `installation` | The agents forget the program | E2E |
