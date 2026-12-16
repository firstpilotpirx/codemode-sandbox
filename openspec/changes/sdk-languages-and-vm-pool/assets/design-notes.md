# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Decisions

**D1. No image of our own.** The sandbox stays the official `python` slim image of 0.1.0, pinned by digest; it already has Bash, `grep`, `sed` and `coreutils`. What is missing is put beside it, by `codemode-sandbox setup`, with the hash compiled into the program:
- Node, current LTS: the official archive for `linux-arm64` from nodejs.org;
- `jq`: the static `linux-arm64` program from its GitHub release;
- our helper `tool` (D2), carried inside our program.

They lie in `runtime/<version>/tools/` and are mounted read-only at `/opt/cms` in each VM, with `/opt/cms/bin` on the path. So nothing has to be built with Docker, and our release passes on no GPL programs (an image of ours would, with the duty to offer their source). Try first that Node starts in the slim image: it may miss `libatomic`; then take the full `python` image of the same version.

**D2. The guest helper.** Node has no `AF_VSOCK`, and Bash has no sockets of its own. So there is one small static Linux program written in Rust, `tool` (target `aarch64-unknown-linux-musl`, its own crate in the workspace, pure Rust so that it links on macOS with `rust-lld`; its vsock code is compiled for Linux only, with a stub for macOS, so that the checks of the workspace pass on the Mac). Build order of a release: helper, then the program that carries it:
- `tool <source.function> '<json>'` makes one call: JSON on the standard output, an error on the error stream with exit code 1, a wrong use with exit code 2. `-` reads the JSON from standard input, for values too long or too awkward for a command line.
- `tool --bridge` listens on the Unix socket `/run/cms/sdk.sock` and passes each connection to the host channel. The host starts it before a TypeScript script.
Python keeps its direct way. The protocol of 0.1.0 does not change.

**D3. TypeScript** runs as an ES module directly with Node, which removes the types itself: top-level `await` works, `enum`, `namespace` and parameter properties do not; the tool description says so. `import { sdk, ToolError } from "sdk"`; `await sdk.jira.search({...})` through a `Proxy`. An unhandled rejection ends Node with a non-zero code: keep it so.

**D4. Bash** runs with `set -euo pipefail` in front of the script. Without it a failed call inside a pipeline would look like a success, and the rule "a failed script is never a success" would break.

**D5. Describing.** `describe_functions` gets an optional `language`, default `python`. One model of a function in `core/`, three printers. Bash shows the command with an example JSON and the list of parameters.

**D6. Pool.** Port `SandboxPool` in `core/application`, pure logic with an injected clock: `take()`, `refill()`, `expire()`. States of a sandbox: starting, waiting, running, gone. Take checks with `ping` (1 s limit) and goes on to the next one. After a script: destroy first, refill after. Filling starts at the first `search_functions` or `run_script`, never at the connection: Claude Code starts every MCP server in every session, and each waiting VM costs memory. At most 5 scripts at the same time (a setting); others wait in order.

**D7. What is fixed at the VM's start** (image, CPU, memory, channel, mounts) belongs to the pool's key; a change of these settings throws waiting VMs away. Everything else (sources, rules, folders, time limit) is read when the script starts. `max_duration` of a waiting VM = waiting time + the highest allowed time limit + 30 s.

**D8. No snapshots and no forks.** A waiting VM already removes the start time; snapshots are new in microsandbox and bring their own clean-up. Look at them again only if the record of `sandbox-probes` shows a waiting VM above 300 MB.

**D9. Measure** and put into `docs/decisions/`: time from request to first output with 0 and 1 waiting VMs (20 runs, middle and worst), memory of a waiting VM.

## Traps

- The clock of a VM that waited while the Mac slept can be wrong. Check it at `take()`; if it is off by more than 2 s, use another VM.
- The E2E test of 200 scripts takes minutes: put it into the stage for slow tests of `just check`, with its own time limit, not into `just test`.
- Keep the line numbers right in TypeScript and Bash errors too; text put in front of the script must not shift them.
- The helper is a second binary: license list, `cargo deny` and the version of the release must cover it.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `script-running` | The same task in each language | E2E |
| `script-running` | A refused call in each language | E2E |
| `script-running` | A failed call in the middle of a Bash pipeline | E2E |
| `script-running` | A type mistake in TypeScript | E2E |
| `script-running` | An unknown language | slice |
| `function-discovery` | The same function in three forms | slice |
| `vm-pool` | A script finds a waiting sandbox | component and E2E |
| `vm-pool` | More scripts than waiting sandboxes | component |
| `vm-pool` | A waiting sandbox has died | component |
| `vm-pool` | The settings or a source changed | component |
| `vm-pool` | The agent only connects | E2E |
| `vm-pool` | A long pause | component |
| `vm-pool` | Two hundred scripts | E2E |
| `vm-pool` | Too many at once | component |
