## Why

Python alone does not fit every script: models write TypeScript well against typed functions, and for a short filter Bash with `jq` and `grep` is the shortest way. Starting a VM for each script also adds a wait to every run; a VM that is ready beforehand removes it.

## What Changes

- **TypeScript SDK**: `sdk.jira.search({...})`, with types generated from the source's JSON Schema. No separate SDK for JavaScript.
- **Bash**: a console command, `tool jira.search '{"jql":"..."}'`, whose output goes straight into `jq` and `grep`. A failed call gives a non-zero exit code, so a pipeline does not hide it.
- The agent names the script's language when it runs one; the function descriptions are shown in that language's form.
- All three languages behave the same: the same functions, the same errors, the same limits, and a failed script is never reported as successful.
- **VM pool**: 1–2 clean VMs wait ready. After a script its VM is deleted and a new one starts in the background; a VM is never used twice. The settings set the number, zero included.

Current stage: Prototype. Target stage: MVP.
Scope: two more SDK languages and the pool.
Acceptance bar: the same task written in Python, TypeScript and Bash gives the same result and the same error for a refused or failed call; a file left by one script is not there for the next; start time with and without a waiting VM and the memory of a waiting VM are measured and recorded; after the program ends, normally or by a crash, no VM is left; 200 scripts in a row, some at the same time, show no growth in memory or VM count.
Out of scope: Go, Java and Rust, and installing packages (`plain-code-runs`); sharing one VM between scripts.
Interface: CLI/TUI (the pool setting); the MCP run action the agent sees.

## Capabilities

### New Capabilities

- `vm-pool`: clean VMs ready before a script arrives.

### Modified Capabilities

- `script-running`: scripts in TypeScript and Bash beside Python.
- `function-discovery`: descriptions in the form of the chosen language.

## Impact

- The SDK generator (now with three outputs), the VM image or images, the sandbox component, the settings.

## Open points

- The TypeScript runtime in the VM (Node, Deno or Bun). Proposed: decide in design by image size, start time and running TypeScript with no build step.
- One image with all languages or one per language. Proposed: one image for the three, since the pool does not know the next script's language.
- Snapshots or plain waiting VMs. Proposed: whichever `sandbox-probes` measured as faster and stable on macOS.

## Kept apart

- `first-script-path`: proves the circle in one language first.
- `plain-code-runs`: other languages without the SDK and with package downloads; it uses the images and the pool from here.
- `project-folder-access`: both touch how a script starts, but one adds files and the other languages and waiting VMs; whichever lands second makes folders work with the pool.

## Release

SemVer: MINOR — new capabilities.
Target version: 0.4.0.
