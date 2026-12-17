## Context

Read from microsandbox v0.8.5 (docs, source, issues) on 2026-12-16. **Read, not run**: the probes prove it on a real Mac.

| Fact | Source |
| --- | --- |
| The Rust crate does not start a VM itself. It starts a separate program, `msb`, which needs the library `libkrunfw` of the same version. Only `msb` needs the macOS hypervisor right. | `docs/sdk/setup.mdx`, `docs/security/isolation.mdx` |
| The published `msb` for macOS already carries an ad-hoc signature with that right. Our program needs no special signature. | `.github/workflows/release-macos.yml` |
| Both paths can be set with `MSB_PATH` and `MSB_LIBKRUNFW_PATH`, the data folder with `MSB_HOME` (default `~/.microsandbox`). | `docs/sdk/setup.mdx` |
| The network is switched off with `SandboxBuilder::disable_network()`. | `docs/security/hardening.mdx` |
| The host channel exists: `SandboxBuilder::vsock(host_socket_path, port)` joins a Unix socket on the host to an `AF_VSOCK` port at CID 2 in the VM; at most 256 connections. | `docs/networking/host-sockets.mdx` |
| Two bugs of that channel were fixed before v0.8.5: lost last bytes when the host closes early (issue 1753), a stall after 256 KiB (issue 1878). | issues |
| Hiding files inside a mounted folder is **not supported**: issue 1326 is open. | issues |
| A read-only mount is enforced on the host side too. | `docs/security/filesystem.mdx` |
| A VM started by the library stops when the program ends; its saved state stays until `destroy()`. An attached VM watches a pipe to its parent and ends when the pipe closes, so `kill -9` should end it too; a detached VM has no such watch. | `docs/sandboxes/lifecycle.mdx`, `crates/runtime/lib/runner/vm.rs` |
| `ephemeral(true)` makes the runtime itself delete the saved state when the VM ends. | `sdk/rust/lib/sandbox/builder.rs` |
| The host sets the VM's clock about once a minute and after a jump of the host's clock, so also after sleep. | `docs/changelog/2026-05-29.mdx` |
| `msb` has flags for all we need: `--no-net`, `--vsock`, `--user`, `--security`, `--volume`, `--max-duration`, `--no-stdin`. | `docs/cli/sandbox-commands.mdx` |
| **The two ways close the network differently.** The library's `disable_network()` leaves the VM with no network card. `msb --no-net` keeps the card and denies all traffic by a policy on the host; no flag or settings file removes the card. | `sdk/rust/lib/sandbox/builder.rs`, `crates/cli/lib/commands/common.rs`, `crates/runtime/lib/runner/vm.rs` |

v0.9.0 is a release candidate: use the newest stable, 0.8.5.

**Measured** on 2026-12-16 and 2026-12-17 (`docs/decisions/ADR-003-sandbox-runtime.md`), where the runs disprove or narrow the table above:

| Read | Measured |
| --- | --- |
| `kill -9` should end an attached VM | Library: yes, after 0.12 s. Program: no, `msb run` lives on and keeps the VM; it ends only when the VM's command reads a pipe our program holds. |
| `ephemeral(true)` deletes the saved state | Library: yes. `msb create` has no such flag: the state stays until `msb rm`. |
| `msb --no-net` denies all traffic | The VM reaches nothing outside, as far as tried, but the network stack in the `msb` process itself answers DNS ("no such name") and port 80 (`403 Forbidden`). |
| A VM leaves nothing when it ends | Four empty files stay in `run/` for each new VM name, both ways. |
| — | Under `restricted`, root in the VM lacks only `CAP_SYS_ADMIN`, so it cannot mount anything over a file. |
| — | `msb exec` starts a dead VM again and answers from the new one. |

Run on 2026-12-16 with `cargo deny` 0.20.2 on a scratch manifest (`microsandbox` 0.8.5, features `local` and `net`, with `rmcp` 3.13.0, target `aarch64-apple-darwin`, the allow-list of `tech-matrix-rust.md`):

| Finding | Count | Which |
| --- | --- | --- |
| License outside the list | 3 | `notify` (CC0-1.0), `option-ext` (MPL-2.0), `webpki-roots` (CDLA-Permissive-2.0) |
| Advisory | 6 | 5 unmaintained (`astral-tokio-tar`, `basic-toml`, `bincode`, `chrono`, `proc-macro-error2`); 1 bug in `curve25519-dalek` that needs AVX-512, which no Apple processor has |
| Crate in two or three versions | 24; **measured by probe 8: 27** | `rand`, `base64`, `nix` and others |

Probe 8 also measured: 535 packages with the library and 172 without it. The way without it has 1 advisory, `chrono`, brought by a default feature of `rmcp`.

## Decisions

**D1. One Cargo project `spikes/sandbox-probes/`**, outside the product workspaces (its own empty `[workspace]` table), one subcommand per probe, plus `all`. Each prints `PASS`, `FAIL` or a measured number, and exits non-zero on `FAIL`. Crate: `microsandbox` `=0.8.5`, `default-features = false`, features `local` and `net` (the defaults pull in cloud and download code), behind this project's own Cargo feature `library`, so the project also builds without it. Its own short `MSB_HOME` under `~/.codemode-sandbox-probe`, never `~/.microsandbox`.

The runtime comes from the release file `microsandbox-darwin-aarch64.tar.gz` of v0.8.5, SHA-256 `5dc0644162ea8793f9e6e37c5162315d7b727f0adbf4019147f7734d191fdbe9` (equal in `checksums.sha256` and in the GitHub release data). A wrong hash stops the setup before anything is unpacked.

**D2. The VM of every probe is built the way the product will build it**: image `docker.io/library/python:3.14.11-slim` pinned by digest `sha256:03d49e06b761277805c529646a538515c22d7b1e2240fc62b704b0e027a2ae2e`, network off, user `1000:1000`, security profile restricted, 1 CPU, 512 MiB, one vsock route on port 5000, ephemeral (library way only: `msb create` has no such flag), a `max_duration`.

**D3. Two ways behind one small interface.** A probe asks for a VM (start, run a command, stop) and does not know which way serves it. `--way library|program|both` picks; the default is `both`, and each result line names its way.

| Way | Start | Run a command |
| --- | --- | --- |
| library | `Sandbox::builder(..).create()` | `exec` |
| program | `msb create` with the flags of D2 (a detached VM); `msb run` for a VM attached to the caller | `msb exec --no-stdin` |

**D4. Probes and pass conditions**

| # | Probe | Ways | Pass |
| --- | --- | --- | --- |
| 1 | Network closed | both | From inside, as user and as root: a TCP connection to `1.1.1.1:443`, to the Mac's LAN address and to a listener on the Mac's `127.0.0.1`, a UDP packet to a listener on the Mac's LAN address, a DNS lookup, and `AF_VSOCK` connections to CID 2 on ports other than 5000 and to CIDs 0, 1 and 3: all fail, and the Mac's listeners saw nothing. Test vsock and plain sockets separately: libkrun can carry ordinary sockets over vsock when a VM has no network card. For the program way also the gateway address of the VM's network card, on ports 53, 80 and 443, as root. The list of network cards is recorded for each way. |
| 2 | Host channel | both | 64 connections at once, each sends and gets 5 MiB with equal hashes; the host closes right after its last byte and nothing is lost; one more transfer of 16 MiB, the largest answer of `first-script-path`, arrives whole; the socket path is under 104 bytes (the macOS limit). MiB per second is recorded. |
| 3 | Folder copy | library | Walk a project of 10,000 and of 100,000 files, leave out the excluded ones and `clonefile` the rest **one by one** (never the whole tree: the product must not do that) into a folder the VM already has mounted: the files appear in the VM without a restart; time for each. Target: under 2 s for 10,000. Read-only mount: a write from inside fails also as root. |
| 4 | Why not cover files in the VM | library | With `.env` covered by an empty file inside the VM, is it still readable as `.ENV` or through a hard link? Expected: yes, because the Mac's disk ignores letter case. Record the result: it is the reason for probe 3. |
| 5 | Start time and memory | both | 20 runs: cold start to first Python output; the same from a waiting VM; memory of the `msb` process while waiting. Numbers only: median, smallest, largest. |
| 6 | Clean-up | both | 100 VMs created and destroyed: no process and no growing folder left. `kill -9` of the host program: does the VM end by itself, and how soon? For the program way both an attached and a detached VM. After the Mac sleeps and wakes: does the VM still answer, is its clock right within 2 s of the Mac's after 90 s? |
| 7 | Runtime from a download | both | In the owner's own account (owner's decision of 2026-12-16: no extra macOS account), with a new empty `MSB_HOME`: `msb` and `libkrunfw` fetched by `curl` start a VM with no dialog. It also works beside a second runtime folder of another version (v0.8.4); `~/.microsandbox` is neither created nor changed. |
| 8 | Dependencies | both | The project builds on the pinned Rust. `cargo deny` with the full `deny.toml` of `tech-matrix-rust.md`, `rmcp` included, runs once with the library and once without it: the list of offending licenses, advisories and duplicate versions for each; clean build time and binary size for each. |

Probes 3 and 4 test the mount and the Mac's disk, which are the same `msb` process in both ways, so one way is enough.

**D5. Mac sleep.** No probe puts the Mac to sleep. `sleep-watch` keeps one VM per way, notices a jump of the clock between two ticks and then checks the VM; it writes its result to a file that the record quotes. It starts as soon as it is built and runs in the background. Without a sleep before the record is written, the record says "not checked" and names the command.

**D6. Measurements** run alone on the machine, under the machine lock, because other sessions build at the same time; each record of a number names the Mac model and the macOS version.

**D7. The result** is `docs/decisions/ADR-003-sandbox-runtime.md` (`project-foundation` keeps decision records as Markdown in that folder): one row per probe and way (result, number, command to rerun), the pinned versions and SHA-256, the way the owner chose, and "use this" for the channel, folders, waiting VMs and clean-up.

**The owner chooses the way after seeing the results** (owner's words of 2026-12-16: this is research, the decision comes after it). The run stops with the results and a recommendation, made in this order:

1. A way that fails probe 1 is never recommended. When only the program passes, it needs the owner's yes to a network card with all traffic denied; without it no way is chosen.
2. Both pass: recommend the program when probes 2, 6 and 7 pass its way and its cold start is at most 300 ms slower, because it keeps about 600 packages and the license exceptions out of our program. The question names its price: the owner decided that the sandbox has no network of its own, and a network card with denied traffic is not that.
3. Otherwise recommend the library. Its price: the 3 licenses need the owner's yes, each duplicate crate no upstream release can remove becomes a `[bans] skip`, and each advisory an `ignore`, all with a written reason.

**The owner chose the library on 2026-12-17**, with the 3 licenses, and gave a reason of his own: the product needs more control over the VM from its own code. Only the program way fails probe 1, so point 3 applied.

**D8. When a probe fails**

- 1 fails for both ways: stop and ask the owner. "No network" is the main promise.
- 1 passes one way only: the results and the recommendation go to the owner (D7).
- 2 fails: try the host-driven file and command channel of microsandbox; record the speed.
- 3 is too slow: try one clone per project refreshed before each run; still too slow: stop and ask the owner.
- 6, the VM outlives `kill -9`: the product sets `max_duration` on every VM and cleans up at start.
- 8 with the library chosen: ask the owner; a license joins the list only with the owner's yes.

**D9. Tests.** No spec scenario exists, so no Gherkin. The test-first step of each probe with a pass condition is its control run; probe 5 gives numbers only and has none. A control run is the same probe against a condition that must fail (network left on, a wrong hash, a writable mount, a VM that is not destroyed) which prints `FAIL`; only then the real condition is built. Each control stays in the code as `--control`, so the proof can be repeated.

## Risks

- The numbers are from one Mac (MacBookPro18,2, 64 GB, macOS 27.2.1); another Mac gives other numbers.
- Probe 1 proves that the tried ways out are closed, not that none exists.
- microsandbox is a beta: the record holds for 0.8.5 only, and an update reruns `all`.

## Question 5 of the planning notes is answered

pctx v1.0.0 (2026-11-02), read on 2026-12-16: the 10-second limit is gone (120 s by default, can be changed); stdio and HTTP sources work; sign-in is still only a fixed token or header, no OAuth; scripts run in a Deno isolate, TypeScript only; no per-call access rules. The reasons to build our own stand. No probe is needed.

## Traps

- A probe that only prints "ok" proves nothing: each one with a pass condition must first be seen failing (D9).
- Do not move probe code into the product; the product is written test-first from the decision record.
