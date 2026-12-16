## Why

The whole design rests on facts about microsandbox and macOS that nobody has checked. If one of them is false, the sandbox part must change before code is built on it. Small probes are cheap; a wrong foundation is not.

Checked on 2026-12-16 by reading, not by running: microsandbox v0.8.5 (2026-12-11), Apache-2.0, Rust, about 9,500 stars, a beta with breaking changes. `design.md` lists what its documents and source say; part of the first guesses was wrong (a separate program starts the VM, files cannot be hidden in a mount).

## What Changes

Each probe is a small throwaway program or script with a recorded pass or fail, the exact versions and the measured numbers:

1. **Closed network**: nothing inside the VM reaches the internet, the local network or the Mac, by any kind of socket.
2. **One channel to the host**: fast enough, loses nothing, many calls at once.
3. **Project folder without its secrets**: a quick copy-on-write copy of the folder without the excluded files appears inside a running VM; time for 10,000 and 100,000 files.
4. **Why covering files inside the VM is not enough**: the proof, for the record.
5. **Start time and memory** of a cold and of a waiting VM.
6. **Clean-up** after normal work, a killed host program and a sleeping Mac.
7. **The VM runtime from a plain download** into a new empty folder, in the owner's own account.
8. **Dependencies**: does the library build on our Rust version, and do all its licenses fit our list?

The result is one decision record in the repository: pass or fail per probe, the numbers, the pinned versions, and for each failure the replacement.

Current stage: Idea. Target stage: PoC.
Scope: the eight probes of `design.md` and the decision record.
Acceptance bar: every probe has a pass or fail, or a number, that can be rerun by one command; each fail has a chosen way out, or a clear "stop, ask the owner".
Out of scope: product code; Linux and Windows; comparing other VM libraries, unless a probe fails.
Interface: none.

## Capabilities

None: experiments and a decision record, no product behavior.

## Impact

- New: a `spikes/` folder kept out of the product workspace and its checks; a decision record under `docs/decisions/`.
- `AGENTS.md` § What this project is, when a probe changes a fact stated there.

## Open points

- All probes run alone in the owner's own account; no extra macOS account is made (owner's decision of 2026-12-16).
- If the network cannot be closed completely: stop and ask the owner.

## Kept apart

- `project-foundation`: the product's layout and checks; independent of these answers, so both can run at the same time.
- `first-script-path`: the product code that uses the answers.
- `project-folder-access`: builds the hidden-files layer whose way this change picks.

## Release

SemVer: no release — no product behavior.
Target version: 0.0.0.
