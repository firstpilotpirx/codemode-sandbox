## Why

Python alone does not fit every script: models write TypeScript well against typed functions, and for a short filter Bash with `jq` and `grep` is the shortest way. Starting a VM for each script also adds a wait to every run; a VM that is ready beforehand removes it.

## What Changes

- **TypeScript SDK**: `sdk.jira.search({...})`, with types generated from the source's JSON Schema. No separate SDK for JavaScript.
- **Bash**: a console command, `tool jira.search '{"jql":"..."}'`, whose output goes straight into `jq` and `grep`. A failed call gives a non-zero exit code, so a pipeline does not hide it.
- The agent names the script's language when it runs one; the function descriptions are shown in that language's form.
- All three languages behave the same: the same functions, the same errors, the same limits, and a failed script is never reported as successful.
- **VM pool**: 1–2 clean VMs wait ready. After a script its VM is deleted and a new one starts in the background; a VM is never used twice. The settings set the number, zero included. No VM starts before the agent uses the program, and waiting ones go away after a pause.

Current stage: Prototype. Target stage: MVP.
Scope: two more SDK languages and the pool.
Acceptance bar: the same task written in Python, TypeScript and Bash gives the same result and the same error for a refused or failed call; a file left by one script is not there for the next; start time with and without a waiting VM and the memory of a waiting VM are measured and recorded; after the program ends, normally or by a crash, no VM is left; 200 scripts in a row, some at the same time, show no growth in memory or VM count.
Out of scope: Go, Java and Rust, and installing packages (`plain-code-runs`); sharing one VM between scripts.
Interface: CLI/TUI (the pool setting); the MCP run action the agent sees.

Read first: [the settled decisions, facts and traps for the design](assets/design-notes.md). The specs are written; the `design` stage starts from these notes.

## Capabilities

### New Capabilities

- `vm-pool`: clean VMs ready before a script arrives.

### Modified Capabilities

- `script-running`: scripts in TypeScript and Bash beside Python.
- `function-discovery`: descriptions in the form of the chosen language.

## Impact

- The SDK generator (now with three outputs), the VM image or images, the sandbox component, the settings.

## Open points

None that blocks. Settled in the design notes:

- Node LTS runs TypeScript by itself, without a build step and without a type check.
- No image of our own: the official Python image plus the official Node and `jq` files, mounted read-only.
- Plain waiting VMs, no snapshots. One waits by default.
- New to the kit's tech matrix, agreed by the owner on 2026-12-16: Node LTS and `jq` inside the sandbox.

## Kept apart

- `first-script-path`: proves the circle in one language first.
- `plain-code-runs`: other languages without the SDK and with package downloads; it uses the images and the pool from here.
- `project-folder-access`: both touch how a script starts, but one adds files and the other languages and waiting VMs; whichever lands second makes folders work with the pool.

## Release

SemVer: MINOR — new capabilities.
Target version: 0.4.0. Changes may land in another order: if `main` already has this version or a later one when the run starts, take the next MINOR and correct this line first.
