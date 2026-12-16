## Why

The whole design rests on facts about microsandbox and macOS that nobody has checked. If one of them is false, the sandbox part must change before code is built on it. Small probes are cheap; a wrong foundation is not.

Known on 2026-11-30, to be rechecked at the start: microsandbox v0.8.3 (2026-11-26), Apache-2.0, Rust, about 9,300 stars, releases every few days, 216 open issues; its authors call it a beta with breaking changes. Its README promises a start under 100 ms, OCI images, VM snapshots and forks, an allowlist of addresses, secrets that never enter the VM, and no daemon.

## What Changes

Each probe is a small throwaway program or script with a recorded pass or fail, the exact versions and the measured numbers:

1. **Closed network with one channel.** Can the VM's network be switched off completely while one channel to the host stays? vsock is only a guess. The probe tries from inside to reach the internet, the local network and the host's own ports; all must fail.
2. **Hidden files in a mounted folder.** Can `.env`, `*.pem`, key files and `.git/config` be hidden inside a mounted project folder, by microsandbox itself or only by a layer of our own? A symlink, a hard link, a rename and a different letter case must not get around it. Is a read-only mount really read-only?
3. **Snapshot, fork and memory.** Do snapshot and fork work on macOS? Cold start time, start time from a snapshot, and the memory of a waiting VM (100–300 MB is an estimate, not a measurement).
4. **Ad-hoc signature.** Is `codesign -s -` with the `com.apple.security.hypervisor` entitlement enough to start a VM on a Mac that never saw the program, for a file downloaded by `curl`?
5. **What pctx 1.0.0 fixed.** [pctx](https://github.com/portofcontext/pctx) (Rust and Deno, MIT, v1.0.0 of 2026-11-02) is the nearest project. Its 10-second limit and missing OAuth are known from 0.7.1 only. Does 1.0.0 change the reason to build our own?

The result is one decision record in the repository: pass or fail per question, the numbers, the chosen way for the host channel, for hidden files and for the pool, the pinned microsandbox version, and for each failure the replacement.

Current stage: Idea. Target stage: PoC.
Scope: the five questions and the decision record.
Acceptance bar: every question has a pass or fail with evidence that can be rerun by one command (question 5: with links); each fail has a chosen way out, or a clear "stop, ask the owner".
Out of scope: product code; Linux and Windows; comparing other VM libraries, unless a probe fails.
Interface: none.

## Capabilities

None: experiments and a decision record, no product behavior.

## Impact

- New: a `spikes/` folder kept out of the product workspace and its checks; a decision record under `docs/decisions/`.
- `AGENTS.md` § What this project is, when a probe changes a fact stated there.

## Open points

- A clean Mac for question 4: proposed a fresh macOS user account plus the quarantine mark set by hand, and a macOS VM when that is not proof enough.
- If the network cannot be closed completely: proposed to stop and ask the owner, since "no network" is the product's main promise.

## Kept apart

- `project-foundation`: the product's layout and checks; independent of these answers, so both can run at the same time.
- `first-script-path`: the product code that uses the answers.
- `project-folder-access`: builds the hidden-files layer whose way this change picks.

## Release

SemVer: no release — no product behavior.
Target version: 0.0.0.
