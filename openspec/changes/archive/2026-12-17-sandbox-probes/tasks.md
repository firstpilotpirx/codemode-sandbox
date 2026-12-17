# Tasks

## 1. Project, runtime and two ways

Files: spikes/sandbox-probes/, .gitignore
Needs: none

- [x] 1.1 Create the Cargo project `spikes/sandbox-probes/` outside every workspace, with the `library` feature, the subcommands, `--way` and `--control` (D1); verify: it builds with and without `library`
- [x] 1.2 Red: `setup --control` with a wrong SHA-256 must stop before unpacking; verify: it prints `FAIL` and the runtime folder stays empty
- [x] 1.3 Green: `setup` fetches the v0.8.5 runtime with `curl`, checks its SHA-256 and unpacks it into its own `MSB_HOME` (D1); verify: `msb --version` from that folder prints 0.8.5
- [x] 1.4 Build the VM of D2 behind the interface of D3 for both ways; verify: a Python hello runs both ways
- [x] 1.5 Probe 7, control first: with no `msb` in the folder it prints `FAIL`; then from an empty folder and beside a v0.8.4 runtime; verify: `PASS` for both ways and `~/.microsandbox` is untouched
- [x] 1.6 Commit the group with `kit ship`

## 2. Network and channel

Files: spikes/sandbox-probes/
Needs: 1

- [x] 2.1 Red: probe 1 with `--control` (network left on) reaches the listeners; verify: it prints `FAIL`
- [x] 2.2 Green: probe 1 with the network off, all targets of D4, as user and as root, both ways; verify: one result line per target and way
- [x] 2.3 Red: probe 2 with `--control` (one changed byte) sees unequal hashes; verify: it prints `FAIL`
- [x] 2.4 Green: probe 2, 64 connections of 5 MiB each way and one of 16 MiB, the host closing right after its last byte, both ways; verify: result and MiB per second
- [x] 2.5 When probe 1 fails for both ways: stop and report to the owner (D8); verify: the outcome is stated in the group's report
- [x] 2.6 Commit the group with `kit ship`

## 3. Project folder

Files: spikes/sandbox-probes/
Needs: 2

- [x] 3.1 Red: probe 3 with `--control` (no exclusions, writable mount) finds the secret file and can write; verify: it prints `FAIL`
- [x] 3.2 Green: probe 3 with `clonefile` per file for 10,000 and 100,000 files into a mounted folder, and the read-only write test as root; verify: result and time for each size
- [x] 3.3 Probe 4: read a covered `.env` as `.ENV` and through a hard link, with an uncovered run as control; verify: the result is printed for each path
- [x] 3.4 Commit the group with `kit ship`

## 4. Time, memory and clean-up

Files: spikes/sandbox-probes/
Needs: 3

- [x] 4.1 `sleep-watch` of D5, with a simulated clock jump as control; start it in the background; verify: its result file exists and says "waiting" or holds a result
- [x] 4.2 Probe 5, 20 runs, both ways, under the machine lock; verify: median, smallest and largest for cold start, waiting VM and memory
- [x] 4.3 Red: probe 6 with `--control` (one VM left running) finds the leftover; verify: it prints `FAIL`
- [x] 4.4 Green: probe 6 with 100 VMs and with `kill -9` of the host program, attached and detached, both ways; verify: results and the time until the VM ends
- [x] 4.5 Commit the group with `kit ship`

## 5. Dependencies

Files: spikes/sandbox-probes/
Needs: 4

- [x] 5.1 Probe 8: `cargo deny` with and without `library`, `rmcp` included, clean build time and binary size; the run with the library is the control, known to fail; verify: both lists and all four numbers are printed
- [x] 5.2 Commit the group with `kit ship`

## 6. Decision record

Files: spikes/sandbox-probes/README.md, docs/decisions/, AGENTS.md
Needs: 5

- [x] 6.1 Run `all` once from an empty home under the machine lock; verify: its output file holds every probe and way
- [x] 6.2 Show the owner the results and the recommendation of D7 and wait for the choice; verify: the choice is written in the record with its date
- [x] 6.3 Write `docs/decisions/ADR-003-sandbox-runtime.md` from that output, with the way the owner chose and the sleep result or "not checked"; verify: every number in it is in an output file under `spikes/sandbox-probes/results/`, the sleep result in the watcher's own file
- [x] 6.4 Write `spikes/sandbox-probes/README.md`: how to run, what it leaves on the disk, how to remove it; verify: the listed commands run
- [x] 6.5 Update `AGENTS.md` § What this project is where a probe changed a fact, and its "Sandbox" and "Sandbox network" rows when the program way is chosen; verify: each changed line matches a row of the record
- [x] 6.6 Remove the VMs and runtime folders the probes made; verify: no `msb` process of the probes runs and `~/.codemode-sandbox-probe` is gone (kept while `sleep-watch` still waits)
- [x] 6.7 No version bump: no release
- [x] 6.8 Commit the group with `kit ship`

Manual checks by the user: none.
