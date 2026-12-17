## Why

The idea is worth something only if one full circle works: the agent sends a script, the script calls a real MCP tool from inside a VM, and the model gets one result. Building this thinnest path first shows whether the parts fit and gives every later change a place to attach to.

## What Changes

- The program runs as an MCP server over stdio, so any MCP client (Claude Code, Cursor, Codex) can connect to it. It offers three actions:
  1. find SDK functions by words;
  2. show the description of the chosen functions only, never the whole set, to save context;
  3. run a script.
- A script runs in a fresh microVM with no network, which is deleted afterwards. The only way out is the channel to the host that `sandbox-probes` chose.
- A Python SDK inside the VM: `sdk.github.search_issues(...)`. The signatures the agent reads are generated from the source's tool descriptions (JSON Schema); the SDK file itself is fixed and finds a function when it is called. Each call goes to the host, which makes the real MCP call.
- One kind of source: a local MCP server over stdio, GitHub's first, named in a settings file. The key is given to the source by the host and never enters the VM.
- Success returns one result: what the script printed to standard output. A failure returns the error text with the script line, so the model can fix the script and send it again. A failed script is never reported as successful.
- A script timeout that the settings can change; no hard 10-second limit. A script that hangs is stopped and its VM deleted.
- A `setup` command downloads the pinned VM runtime (`msb` and `libkrunfw` of microsandbox), checks its hash and fetches the Python image. The program itself needs no special signature: `msb` starts the VM and is already signed.

Current stage: PoC. Target stage: Prototype.
Scope: one agent connection, one VM per script, Python, local stdio sources, errors and timeout.
Acceptance bar: from Claude Code, one Python script calls a GitHub tool in a loop, filters the answers and returns one short result; a script with an error comes back as a failure with a usable message; a script that tries the network fails; a search of the VM's files, environment and process list finds no key; after 50 runs, failures and timeouts included, no VM is left running.
Out of scope: access rules, safe key storage and the call log (`call-control`); project files (`project-folder-access`); TypeScript, Bash and waiting VMs (`sdk-languages-and-vm-pool`); HTTP sources (`remote-sources`).
Interface: CLI/TUI (the `serve` and `setup` commands and their messages) and the three MCP actions the agent sees.

Read first: [the settled decisions, facts and traps for the design](assets/design-notes.md). The specs are written; the `design` stage starts from these notes.

## Capabilities

### New Capabilities

- `script-running`: running a script in a fresh isolated VM, its result, its errors and its timeout.
- `function-discovery`: finding SDK functions and reading only the needed descriptions.
- `source-connection`: connecting an MCP server as a source and calling its tools from a script.

## Impact

- New components for the sandbox, the SDK, the sources and the MCP entry; microsandbox sits behind the project's own port with an exact pinned version.
- Dependencies: microsandbox at the version the probes pinned; `rmcp` (the MCP library the kit's Rust stack reserves) for both the server and the client side.

## Open points

None that blocks. Settled in the design notes; the owner may overrule:

- One VM per script, so nothing leaks from one run to the next.
- The key comes from the host's environment until `call-control` adds the key storage; the settings file refuses a key.
- Until `call-control` lands, GitHub runs in its own read-only mode.
- All files live in `~/.codemode-sandbox/`.

Decided by the owner on 2026-12-17: `setup` may download `libkrunfw` (GPL-2.0-only and LGPL-2.1-only parts) from the
microsandbox release; the program neither ships nor hosts it.

Approved by the owner on 2026-12-17, with the design: the end-to-end tests use the project's own small MCP server as the
source, an exception to the rule "E2E without mocks" (design D16).

Decided by the owner on 2026-12-17: the one-color-library check (R-112) lets `yansi` pass, only while microsandbox's
dependencies alone bring it (design D15).

Decided by the owner on 2026-12-17: `cargo deny` judges the program's libraries for Apple Silicon only (design D15).

Decided by the owner on 2026-12-17: the complexity record (R-136) is not raised; every function is split to at most 3
branches (design D16).

## Kept apart

- `call-control`, `project-folder-access`, `sdk-languages-and-vm-pool`, `remote-sources`: each widens this path in one direction; this change stays thin so a wrong fit shows early.
- `sandbox-probes`: answers the questions before this code is written.
- `project-foundation`: layout, checks and license, with no product behavior; it can run beside the probes.
- `one-command-install`: how a user gets the program; this change only builds it on the owner's machine.

## Release

SemVer: MINOR — the first capability.
Target version: 0.1.0.
