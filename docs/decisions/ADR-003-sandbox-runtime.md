# ADR-003: The sandbox runs through the microsandbox library

## Status

Accepted, 2026-12-17. It holds for microsandbox 0.8.5 only: an update reruns the probes.

## Context

microsandbox can be used in two ways: the **library** (its Rust crate inside our program) or the **program** (our
program runs `msb` as a command). Both start the VM through the same `msb` program and its library `libkrunfw`. Eight
probes in `spikes/sandbox-probes/` tried both on a real Mac.

### What was tested

| Item | Value |
| --- | --- |
| Run | `all`, once, from an empty home, 2026-12-16T23:47:17Z to 2026-12-17T00:12:33Z; every line is in [the output](../../spikes/sandbox-probes/results/2026-12-17.txt) |
| Second run | download, network, channel, folder, cover and clean-up with stricter checks, then the control of each; 2026-12-17T07:13:05Z to 07:27:31Z, load 17.9 at the start; [the output](../../spikes/sandbox-probes/results/2026-12-17-second-run.txt) |
| Mac | MacBookPro18,2, Apple M1 Max, 64 GB, macOS 27.2.1 |
| Runtime | `microsandbox-darwin-aarch64.tar.gz` of v0.8.5, SHA-256 `5dc0644162ea8793f9e6e37c5162315d7b727f0adbf4019147f7734d191fdbe9` |
| Image | `docker.io/library/python@sha256:03d49e06b761277805c529646a538515c22d7b1e2240fc62b704b0e027a2ae2e` (Python 3.14.11) |
| Rust, MCP library | rustc 1.99.0, `rmcp` 3.13.0 |

**Read every time and speed as rough.** Other projects kept the Mac busy: the load (1-minute average, 10 cores) was 64
when the first run started, and the tables name it again where the run recorded it.

The second run gave the same PASS and FAIL for every check. A review had found that some checks could say PASS when
they tested nothing, so they were made stricter first.

### Results

The command is what follows `cargo run --release --locked --` in `spikes/sandbox-probes/`. The run printed FAIL for
probe 1 (program way), probe 6 (both ways) and probe 8 (both ways).

| Probe | Library | Program | Command |
| --- | --- | --- | --- |
| 1 Closed network | PASS: every target, as user and as root; the VM has no working network card | **FAIL**: the VM has a card, `eth0`; TCP 1.1.1.1:80 and the gateway's port 80 answer `403 Forbidden`, DNS to 1.1.1.1 and to the gateway answers "no such name"; the other targets pass, and the Mac's listeners saw nothing | `network` |
| 2 Host channel | PASS: 64 connections at once, 5 MiB each way, and one answer of 16 MiB, nothing lost | PASS, the same | `channel` |
| 3 Project folder copy | PASS: files appear in the running VM, excluded ones do not, a read-only mount holds against root | not run: the mount is the same in both ways | `folder` |
| 4 Covering files in the VM | Leak seen, as expected: a covered `.env` is readable as `.ENV`, as `.Env` and through a hard link | not run, the same reason | `cover` |
| 5 Start time and memory | numbers below | numbers below | `time` |
| 6 After 100 VMs | PASS: no process, saved VM or socket left; **FAIL**: 4 empty files stay in `run/` for each new VM name | the same, PASS and **FAIL** | `cleanup` |
| 6 `kill -9` of our program, attached VM | PASS: the VM ends after 0.12 s, its saved state is gone | **FAIL**: still runs after 60 s; PASS after 0.10 s when the VM's command reads a pipe our program holds | `cleanup` |
| 6 `kill -9` of our program, detached VM | **FAIL**: still runs after 60 s | **FAIL**: still runs after 60 s | `cleanup` |
| 6 A lifetime of 15 s ends such a VM | PASS: 15.2 s, saved state gone | PASS: 15.2 s and 15.4 s, saved state stays | `cleanup` |
| 6 After the Mac slept | not checked | not checked | `sleep-watch` |
| 7 Runtime from a plain download | PASS, also beside v0.8.4; `~/.microsandbox` is not created | PASS, the same | `download` |
| 8 Dependencies | **FAIL**: 3 licenses outside the list, 6 advisories, 27 crates in more than one version; 535 packages | **FAIL**: 1 advisory (`chrono`, brought by `rmcp`); 172 packages | `dependencies` |

| Number, median (smallest to largest) | Library | Program | Load |
| --- | --- | --- | --- |
| Channel, 64 connections, VM to Mac | 324 MiB/s (259 to 346) | 400 MiB/s (375 to 417) | not recorded |
| Channel, 64 connections, Mac to VM | 292 MiB/s (256 to 363) | 316 MiB/s (233 to 362) | not recorded |
| Channel, one answer of 16 MiB | 174 MiB/s (74 to 202) | 291 MiB/s (111 to 364) | not recorded |
| Copy of 10,000 files, one at a time | 1.80 s (1.37 to 2.25) | not run | not recorded |
| Copy of 10,000 files, 8 at a time | 0.69 s (0.60 to 0.84) | not run | not recorded |
| Copy of 100,000 files, one at a time | 17.31 s (16.60 to 20.47) | not run | not recorded |
| Copy of 100,000 files, 8 at a time | 8.26 s (7.71 to 14.79) | not run | not recorded |
| Second run: channel, 64 connections, VM to Mac | 358 MiB/s (357 to 389) | 408 MiB/s (385 to 411) | 18 at the start |
| Second run: channel, 64 connections, Mac to VM | 352 MiB/s (341 to 394) | 357 MiB/s (352 to 372) | 18 at the start |
| Second run: channel, one answer of 16 MiB | 561 MiB/s (475 to 677) | 400 MiB/s (108 to 533) | 18 at the start |
| Second run: copy of 10,000 files, one at a time | 1.25 s (1.14 to 1.45) | not run | 18 at the start |
| Second run: copy of 10,000 files, 8 at a time | 0.48 s (0.46 to 0.55) | not run | 18 at the start |
| Second run: copy of 100,000 files, one at a time | 12.22 s (11.54 to 14.20) | not run | 18 at the start |
| Second run: copy of 100,000 files, 8 at a time | 5.01 s (4.79 to 5.13) | not run | 18 at the start |
| Cold start to Python output, attached | 334.3 ms (322.4 to 368.1) | 376.3 ms (345.8 to 467.7) | 197 at the start |
| Cold start to Python output, detached | 337.1 ms (325.5 to 370.5) | 384.1 ms (365.8 to 407.8) | 197 at the start |
| Waiting VM to Python output, attached | 42.7 ms (36.9 to 49.1) | 59.7 ms (51.0 to 68.1) | 197 at the start |
| Waiting VM, memory (footprint), attached | 92.1 MiB (91.8 to 94.4) | 93.3 MiB (92.9 to 93.6), and 37.0 MiB for `msb run` | 197 at the start |
| Clean release build, one run | 329.8 s | 59.4 s | library 73, program 104 |
| Size of the probes as one program | 65.2 MiB | 1.9 MiB | — |

For one answer of 16 MiB the first run took the sixth of ten values, so its 174 and 291 MiB/s are slightly high. The
second run takes the true median.

### What differs from what we had read

1. `msb --no-net` does not stay silent. The network stack inside the `msb` process itself answers DNS and port 80. Its
   source says that denied traffic is never sent on; no packet capture confirms it.
2. `msb create` has no flag for a VM that deletes its saved state; that state stays until `msb rm`.
3. A VM attached to `msb run` outlives our program, because `msb run` lives on.
4. Root in the VM keeps every Linux capability but `CAP_SYS_ADMIN`, under the `restricted` profile too. It can add an
   address to a card and open raw packet sockets. In the program way only the policy on the host stops it.
5. Root cannot cover a file from inside the VM: the mount is refused. Probe 4 covered `.env` with a second mount made by
   the runtime instead, and the secret leaks all the same.
6. `msb exec` starts a dead VM again without a word and answers from the new one.
7. The copy is not the whole cost of a folder. The first walk through it in the VM took another 1.08 to 2.41 s for
   10,000 files and 12.23 to 27.35 s for 100,000 (load not recorded); in the second run 0.81 to 1.46 s and 6.90 to
   9.01 s.
8. Duplicate crates are 27, not 24. With `rmcp` without its `chrono` feature, `cargo deny` finds nothing in the program
   way; that build was not compiled.
9. `cargo deny` does not see inside the downloaded runtime. The `libkrunfw` repository names GPL-2.0-only and
   LGPL-2.1-only, and the release file holds no license text.

## Decision

The product uses the **library**, `microsandbox` `=0.8.5` with the features `local` and `net` only. The owner chose it
on 2026-12-17 after seeing the results:

- The program way fails probe 1. The sandbox has no network of its own, and a card that answers is not that. Only the
  library's `disable_network()` starts a VM without the card.
- The product needs more control, and managing the VM from our own code is preferable to calling a ready program (the
  owner's reason). The gain is control over the VM's settings, such as having no network card. It is not the absence of
  a ready binary: the library starts the same `msb` program with `libkrunfw`.

### The price: exceptions to the dependency rules

The owner approved three licenses on 2026-12-17, each for one crate, and no other. The same question named the six
advisories and the 27 duplicates as part of the price:

| License | Crate |
| --- | --- |
| CC0-1.0 | `notify` |
| MPL-2.0 | `option-ext` |
| CDLA-Permissive-2.0 | `webpki-roots` |

The change that adds the library to the product writes these exceptions into `app/app/deny.toml`, each with its reason:

- The three approved licenses, for the named crates only.
- Six advisories, all brought by `microsandbox` (`chrono` by `rmcp` too). Unmaintained: `astral-tokio-tar`
  (RUSTSEC-2026-0440), `basic-toml` (RUSTSEC-2026-0374), `bincode` (RUSTSEC-2025-0141), `chrono` (RUSTSEC-2026-0543)
  and `proc-macro-error2` (RUSTSEC-2026-0173). A vulnerability: `curve25519-dalek` (RUSTSEC-2026-0620); as we
  read its advisory, the bug needs AVX-512, which no Apple processor has.
- A `skip` for each of the 27 duplicate crates that no upstream release can remove. The output lists them with their
  versions.

The owner decided two more on 2026-12-17, with the change that adds the library:

- The check for one color library (`scripts/check-one-color-library.sh`) lets `yansi` pass, only while
  `proc-macro2-diagnostics` is its one dependent in `Cargo.lock`. `microsandbox` brings it through `sea-orm`, `ouroboros`
  and `ouroboros_macro`; it works only while the program is built and colors nothing the user sees.
- `app/app/deny.toml` judges the libraries for `aarch64-apple-darwin` only, the platform measured here. Other platforms
  bring two more licenses and ten more duplicates, in crates the program for the Mac never holds. A build for another
  platform must widen this line first.

### Use this

| For | Use |
| --- | --- |
| Network | `disable_network()` on every VM; no setting may turn it off |
| Host channel | one vsock route on port 5000 to a Unix socket on the Mac, its path under 104 bytes |
| Project folder | start the VM with the folder already mounted read-only, then `clonefile` the wanted files one by one into it, 8 at a time; never cover a secret inside the VM |
| Waiting VMs | keep them: a waiting VM answers in about 43 ms, a cold one in about 334 ms, for about 92 MiB each (load 197) |
| Clean-up | see the failures of probe 6 below |

### What follows from each FAIL

- **Probe 1, program way:** the way is rejected. The `msb` command is not a fallback while the rule "no network of its
  own" stands.
- **Probe 6, VMs that outlive our program:** start attached VMs only, never detached ones. Set `max_duration` on every
  VM, and remove what an earlier run left when the program starts.
- **Probe 6, files that stay:** reuse a small fixed set of VM names. 20 more VMs under one name added no file. The
  library's `db/` folder still grew by 3,328 KiB in that step; why, and whether it goes on, is not known.
- **Probe 8:** the library breaks our dependency rules as they stand, so the product cannot pass its own gate until the
  exceptions above are written.

## Alternatives

- The program way: rejected. It keeps 363 packages and every license exception out of our program, but it fails probe 1.
- Covering secret files inside the VM: rejected, probe 4 shows the leak.
- One `clonefile` of the whole folder: never tried, because it would copy the secrets too.

## Consequences

- Every call to microsandbox stays behind the project's own port, and its version stays exact.
- The program grows by tens of MiB, and a clean build takes minutes. With version 0.1.0 it has 71 MiB.
- The product's 50 runs on 2026-12-17 (10 with GitHub calls, 10 failures, 10 time limits) left no VM, source process or
  socket. The runtime folder grew by 2,364 KiB in them; why is still open.
- The owner allowed on 2026-12-17 that `codemode-sandbox setup` downloads `libkrunfw`, with its GPL-2.0-only and
  LGPL-2.1-only parts, from the microsandbox release. This project neither ships nor hosts it, and `setup` names the
  licenses and the origin. Shipping or hosting it would need a new decision.

### Not checked

- A VM after the Mac slept: whether it still answers and whether its clock is right. The watcher runs and had seen no
  sleep by 2026-12-17T07:26Z, as its own file `~/.codemode-sandbox-probe/sleep-watch.txt` says. To see its
  result: `cargo run --release --locked -- sleep-watch`.
- Times and speeds on a quiet Mac. The lock kept only this repository's other runs away.
- "No dialog" of probe 7 is concluded, not watched: the files carry no quarantine mark, and the VM started with nobody
  clicking.
- Probe 1 did not try hand-made raw frames, IPv6 to the Mac or to the gateway, other machines on the local network, or
  most vsock ports above 65,600.
- With the network left on, these checks of probe 1 still found nothing, so they were never seen failing: the IPv6
  address, the VM's own 127.0.0.1, the Unix socket path, vsock CIDs 0, 1 and 3, vsock datagrams, and the gateway's TCP
  ports 80 and 443. The same holds for the links out of the project and the 2 s target in probe 3, the socket path
  length in probe 2, the sockets left and the 15 s lifetime in probe 6, and in probe 7 the v0.8.4 runtime beside ours
  and the untouched `~/.microsandbox`.
- Copies or hard links of a secret under another name. The copy leaves files out by name, so it would take them along.
- `kill -9` of our program while a script runs in the VM.
- `rmcp` with its OAuth feature, and the old HTTP + SSE transport.
- `sleep-watch --stop`. Every control printed the FAIL it must print (second run). Probe 8 has no control run of its own
  there: its control is the library way, which fails in the first run.
- Any other Mac, macOS version or microsandbox version. Probe 1 proves that the tried ways out are closed, not that none
  exists.
