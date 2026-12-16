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
| A VM started by the library stops when the program ends; its saved state stays until `destroy()`. What happens after `kill -9` is not stated. | `docs/sandboxes/lifecycle.mdx` |

v0.9.0 is a release candidate: use the newest stable 0.8.x.

## Decisions

**D1. One Cargo project `spikes/sandbox-probes/`**, outside the product workspaces, one subcommand per probe, plus `all`. Each prints `PASS`, `FAIL` or a measured number, and exits non-zero on `FAIL`. Crate: `microsandbox`, exact version, `default-features = false`, features `local` and `net` (the defaults pull in cloud and download code). Use its own short `MSB_HOME` under `~/.codemode-sandbox-probe`, never `~/.microsandbox`. Get `msb` and `libkrunfw` from the release file `microsandbox-darwin-aarch64.tar.gz` and compare with `checksums.sha256`.

**D2. The VM of every probe is built the way the product will build it**: `python` slim image pinned by digest, `disable_network()`, user `1000:1000`, `SecurityProfile::Restricted`, 1 CPU, 512 MiB, one vsock route on port 5000.

**D3. Probes and pass conditions**

| # | Probe | Pass |
| --- | --- | --- |
| 1 | Network closed | From inside, as user and as root: a TCP connection to `1.1.1.1:443`, to the Mac's LAN address and to a listener on the Mac's `127.0.0.1`, a UDP packet, a DNS lookup, and `AF_VSOCK` connections to CID 2 on ports other than 5000 and to CIDs 0, 1 and 3: all fail. Test vsock and plain sockets separately: libkrun can carry ordinary sockets over vsock when a VM has no network card. |
| 2 | Host channel | 64 connections at once, each sends and gets 5 MiB with equal hashes; the host closes right after its last byte and nothing is lost; the socket path is under 104 bytes (the macOS limit). |
| 3 | Folder copy | Walk a project of 10,000 and of 100,000 files, leave out the excluded ones and `clonefile` the rest **one by one** (never the whole tree: the product must not do that) into a folder the VM already has mounted: the files appear in the VM without a restart; time for each. Target: under 2 s for 10,000. Read-only mount: a write from inside fails also as root. |
| 4 | Why not cover files in the VM | With `.env` covered by an empty file inside the VM, is it still readable as `.ENV` or through a hard link? Expected: yes, because the Mac's disk ignores letter case. Record the result: it is the reason for probe 3. |
| 5 | Start time and memory | 20 runs: cold start to first Python output; the same from a waiting VM; memory of the `msb` process while waiting. Numbers only. |
| 6 | Clean-up | 100 VMs created and destroyed: no process and no growing folder left. `kill -9` of the host program: does the VM end by itself, and how soon? After the Mac sleeps and wakes: does the VM still answer, is its clock right? |
| 7 | Runtime from a download | In the owner's own account (owner's decision of 2026-12-16: no extra macOS account), with a new empty `MSB_HOME`: `msb` and `libkrunfw` fetched by `curl` start a VM with no dialog. It also works beside a second runtime folder of another version; never create or change `~/.microsandbox`. |
| 8 | Dependencies | The crate builds on the pinned Rust; `cargo deny` with the full `deny.toml` of `tech-matrix-rust.md` passes with `microsandbox` and `rmcp` together, or the list of offending licenses and of duplicate versions that need a `skip`; build time and binary size. |

**D4. The result** is `docs/decisions/` record 001: one row per probe (result, number, command to rerun), the pinned versions and SHA-256, and "use this" for the channel, folders, waiting VMs and clean-up.

**D5. When a probe fails**

- 1 fails: stop and ask the owner. "No network" is the main promise.
- 2 fails: try the host-driven file and command channel of the library; record the speed.
- 3 is too slow: try one clone per project refreshed before each run; still too slow: stop and ask the owner.
- 6, the VM outlives `kill -9`: the product sets `max_duration` on every VM and cleans up at start.
- 8 finds a license outside the list: ask the owner; a license joins the list only with the owner's yes.

## Question 5 of the planning notes is answered

pctx v1.0.0 (2026-11-02), read on 2026-12-16: the 10-second limit is gone (120 s by default, can be changed); stdio and HTTP sources work; sign-in is still only a fixed token or header, no OAuth; scripts run in a Deno isolate, TypeScript only; no per-call access rules. The reasons to build our own stand. No probe is needed.

## Traps

- A probe that only prints "ok" proves nothing: each one must first be seen failing (probe 1 with the network left on, probe 2 with a wrong hash).
- Do not move probe code into the product; the product is written test-first from the decision record.
