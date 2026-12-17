# Design

## Context

See proposal.md for the motivation. The program today only parses arguments (`app/app/apps/codemode-sandbox`); there is
no component yet. This document is written from [the design notes](assets/design-notes.md) and
[ADR-003](../../../../docs/decisions/ADR-003-sandbox-runtime.md). Where they differ, this document says so and wins.

What binds the approach:

- The owner chose the `microsandbox` library, not the `msb` command (ADR-003): `=0.8.5`, `default-features = false`,
  features `local` and `net` only.
- `core/` may not use serde, tokio, files or processes: `ast-grep/rules/core-purity.yml` refuses them.
- A Unix socket path on macOS has at most 104 bytes.
- Standard output of `serve` carries the MCP protocol only.

## Goals / Non-Goals

**Goals:** one thin path through every part, with the parts cut so that the five later changes add to them.

**Non-Goals:** waiting VMs, rules, a call log, key storage, project folders, other languages, HTTP sources. No settings
commands: the user edits the file.

## Interface mock

[The terminal output and the agent's answers](mock/cli.page.yaml): `setup`, the errors of `serve`, the help, and what
the agent reads from each of the three actions. The owner agreed to it on 2026-12-17, with this design.

## Decisions

### D1. Two components

`app/app/components/scripts` and `app/app/components/sources`, one library crate each. The program wires them.

| Component | Use cases (`core/application`) | Primary adapters | Secondary adapters |
| --- | --- | --- | --- |
| `scripts` | `RunScriptUseCase`, `SearchFunctionsUseCase`, `DescribeFunctionsUseCase`, `PrepareRuntimeUseCase`, `CleanUpSandboxesUseCase` | `agent/mcpstdio` (the MCP server), `preparation/cli` (`setup`) | `sandbox/microsandbox`, `channel/vsock` (the host's end), `runtime/http` (download), `functions/gateway` |
| `sources` | `CallFunctionUseCase`, `ListFunctionsUseCase`, `ReadLimitsUseCase`, `CloseSourcesUseCase` | `functions/gateway` | `source/mcpstdio` (MCP client), `settings/filesystem` (TOML) |

- `scripts` reaches `sources` only through `functions/gateway`. `sources` owns the settings file, so its gateway also
  gives the limits. This replaces "settings" under `access` in AGENTS.md § Layout: `access` does not exist yet, and one
  strict file has one reader. `call-control` adds its commands and rules to that file's owner or moves it. Task 7.2
  corrects the line.
- Rejected: one component. Connected sources have their own data and lifecycle, and `remote-sources` and `call-control`
  change only that side.

### D2. JSON stays text in `core/`

The arguments and the answer of a call, and a tool's input schema, pass through `sources` and its gateway as checked
JSON text (`JsonTextValueObject`). Only `scripts` takes a schema apart: its adapter `functions/gateway` maps the text to
`SchemaValueObject`, our own small tree, and `scripts/core/domain` turns that tree into a Python signature. So the
printers for other languages (`sdk-languages-and-vm-pool`) find their place beside it, and the tree exists once. It
handles `$ref` (by path and to itself), `anyOf`, `enum`, a missing schema and optional parameters. What it cannot express
becomes `Any` with the original text beside it, and never stops the other functions of the source.

- Rejected: `serde_json` in `core/`. The purity rule refuses it, and the rule is worth more than one mapper.

### D3. The agent's entry

`rmcp` `=3.13.0` without default features, with `client`, `server`, `transport-io` and `transport-child-process`. Three
tools, as in the design notes: `search_functions`, `describe_functions` (1–20 names), `run_script` (`language`, only
`python`; `code`; optional `timeout_seconds`). The tool list is written by hand, without the macro feature. `run_script`
shows a 6-line example with a loop and `print` in its description.

- Search is word matching in `core/domain`: names split at `_`, `-` and capitals, a word in the name counts more than in
  the description, ties in alphabetical order, at most 20 answers. No index and no embedding: 40 to some hundred
  functions are read in memory.
- The closest names for a misspelled function come from the edit distance.

### D4. Result

Exit code 0 is the only success. The output is read as a stream; after `result_bytes` (64 KiB) bytes are counted but not
kept. Of the error stream the last 8 KiB are kept. Notes of the program (empty, cut) are a second text part, apart from
the script's output. A cut never splits a UTF-8 character.

### D5. The sandbox port

`SandboxService` in `scripts/core/application`: `create`, `run`, `destroy`, `remove_left_over`. Outcome of `run`:
ended with a code, time limit reached, sandbox lost. Only `adapters/secondary/sandbox/microsandbox` names the library's
types. Each VM: `disable_network()`, security profile "restricted", user 1000, 1 CPU, 512 MiB, ephemeral, **attached**
(it ends when our program is killed), `max_duration` = time limit + 30 s, the image by digest.

- **Pull policy "never"**, not "if missing" as the design notes say: the spec forbids any fetch while a script waits.
- **The time limit** runs from the start of the script, not of the VM. At the limit the VM is destroyed, which ends every
  process of the script.

### D6. A fixed set of VM names

A VM is named after a slot: `cms-1`, `cms-2`, … The program takes the lowest slot whose lock file
`run/<n>/lock` it can lock, and holds the lock as long as the VM lives. The system frees the lock when the program dies,
`kill -9` included.

- Clean-up at start: every slot whose lock can be taken is abandoned, so its VM, its saved state and its socket are
  removed. A slot that is locked belongs to a running program and is left alone.
- Why: ADR-003 found 4 empty files left for every new VM name. The set grows only to the highest number of scripts that
  ever ran at once.
- Rejected: `cms-<process id>-<start time>-<random>` of the design notes: a new name per VM, and a check of process ids
  that the lock makes unnecessary.

### D7. Files

All in `~/.codemode-sandbox/` (mode 0700), or the folder `CODEMODE_SANDBOX_HOME` names. The variable exists for the
tests and for users with a long home path; the program refuses a folder whose socket paths would pass 104 bytes.

| Path | Holds |
| --- | --- |
| `settings.toml` | sources and limits |
| `runtime/0.8.5/` | `bin/msb`, `lib/`, the library's own data, `ready.toml` |
| `run/<n>/` | `lock` and `s`, the socket of one VM |

### D8. `setup`

1. Download the release file of microsandbox 0.8.5 with `reqwest` (already in the dependency graph) into a staging
   folder, compare its SHA-256, unpack it and rename it into place.
2. Start one VM with pull policy "if missing", which fetches the image by its digest, and run a one-line script.
3. Write `ready.toml` with the hash and the digest, last.

Colors come from `owo-colors`, the matrix's library. While a step works, its line is rewritten with the amount fetched,
by a carriage return; no spinner library. No colors when the output is no terminal, with `NO_COLOR` or with `TERM=dumb`;
`FORCE_COLOR` switches them on, whatever the others say.

Address, hash and digest are in `runtime.toml`, compiled into the program. `ready.toml` with the same values means
prepared: `setup` then fetches nothing, and `run_script` needs it to start. With a wrong hash nothing is unpacked.

- **Licenses:** the owner allowed on 2026-12-17 that `setup` downloads `libkrunfw` (GPL-2.0-only and LGPL-2.1-only parts)
  from the microsandbox release. We neither ship nor host it; `setup` names the licenses and the origin. ADR-003's open
  point is closed with this.

### D9. Channel

Each VM has its own Unix socket, joined to guest port 5000. The socket a call arrives on says which script it belongs
to. One connection per call: one JSON line in, one JSON line out. Limits on the host: request 1 MiB, answer 16 MiB, 16
calls at once per script; past a limit the script gets an error that names it. The socket accepts nothing after the
script ended.

### D10. Python SDK

Two files without dependencies, compiled into the program and put into the VM at its creation: `sdk.py` and `runner.py`.
The runner compiles the agent's code under the name `script.py` and runs it with `sdk` and `ToolError` already defined.
So the line numbers are the agent's own, and a forgotten import costs nothing; `from sdk import sdk` works too.

- `sdk.github.search_issues(query="…")`: names are resolved when called, keyword arguments only. A parameter whose name
  Python cannot write is passed as `**{"page-size": 5}`, and `describe_functions` prints that form. A source or a function whose name Python cannot
  write, such as the keyword `import`, is shown as `getattr(sdk.github, "import")(…)`.
- `ToolError` has `function`, `kind` and the source's message.
- The runner removes its own frames from a traceback.
- The two files are fixed. Only what the agent reads, the signatures, is generated from the source's schemas. AGENTS.md
  § Parts calls the whole SDK generated; task 7.2 corrects it.

### D11. Names and answers

As in the design notes: function id = source name + `.` + tool name with every character outside letters, digits and `_`
replaced by `_`, the second of two equal ones gets `_2`. The answer is `structuredContent` when there is one; else a
single text part, parsed only when it is an object or a list; else the list of parts. The text `123` stays text.

### D12. Settings

The entries of the design notes, read with `toml_edit` (its errors carry the place in the file) and
`deny_unknown_fields`, at the start and again at each action. `serve` stops on a mistake at its start; later a mistake
fails only the action. A changed source is restarted, a removed one is ended. `env` refuses a name that contains `TOKEN`,
`KEY`, `SECRET` or `PASSWORD`; an error never repeats a value.

Also refused: two sources with one name; a source name that does not start with an ASCII letter or `_`, or holds anything
but ASCII letters, digits and `_` (a Python keyword is allowed and shown as in D10); a limit of 0, in the settings and in the
agent's request; `timeout_seconds` above `max_timeout_seconds`. When the settings name only a maximum below 120 seconds,
the usual limit becomes that maximum.

### D13. Source processes

A source starts at the first action that needs it, gets `PATH`, `HOME`, `LANG` and its own entries, never the whole
environment, and runs in its own process group, so that its children end with it. A dead source is started again once per
call. Every call has `call_timeout_seconds`, which is cut to what is left of the script's own limit.

### D14. The end of `serve`

Closed standard input, SIGTERM and SIGINT end it the same way: no new work, VMs destroyed, sources ended, then exit. The
clean-up of D6 runs at the start, before the first action is answered. Logs go to the error stream.

### D15. Dependency exceptions

`app/app/deny.toml` gets exactly what ADR-003 lists: three licenses for one named crate each, six advisories, and a
`skip` for each duplicate crate that the final dependency graph still holds, each with its reason. A finding ADR-003 does
not list stops the work and goes to the owner.

The scenario runner `cucumber` now tests this workspace too, and brings the unmaintained `humantime`. The owner decided on
2026-12-17: `app/app/deny.toml` gets `[graph] exclude-dev = true`, so it judges only what users receive, as ADR-002 says,
and gets no exception for a test library. Rejected: an `ignore` for `humantime`, which would also hide it in the program.
Task 7.3 records both in ADR-002.

`microsandbox` brings the color crate `yansi` (through `sea-orm`, `ouroboros`, `ouroboros_macro` and
`proc-macro2-diagnostics`). It works only while the program is built and colors nothing the user sees, but
`scripts/check-one-color-library.sh` (R-112) refuses it. The owner decided on 2026-12-17: the check lets `yansi` pass only
when `proc-macro2-diagnostics` is its one dependent in `Cargo.lock`, the way it already treats `console` under `cucumber`;
any other dependent, the project's own crates included, still fails. Task 7.3 records it in ADR-003.

The owner decided on 2026-12-17: `[graph] targets = ["aarch64-apple-darwin"]`, as `app/e2e/deny.toml` has. ADR-003
measured this target only; the other platforms bring two more licenses and ten more duplicates, all in crates the
program for the Mac never holds. A build for another platform must widen this line first. Task 7.3 records it in ADR-003.

`env_logger`, if a crate here needs it, comes without default features: its default time stamps bring a second version of
`jiff` beside the one of `rmcp`, a duplicate ADR-003 does not list.

### D16. Tests

A small MCP server of our own, `components/sources/examples/test_source.rs`, plays the source, over the same stdio as a
real one: echo, slow answer, error, huge answer, self-referring schema, sudden end, a parameter Python cannot write, and
30 issues. Component tests and E2E scenarios start this one program.

- **Exception to "no mocks in E2E"** (`testing-e2e-rust.md`): the real GitHub needs the owner's key and changes every
  day. The owner agreed to it with this design on 2026-12-17; task 7.2 lists it in AGENTS.md. The built program, the VM, the channel and the MCP transport are real; only the service at the far end is ours.
- **The real GitHub** is checked once before the merge, by the acceptance check below, not by the gate.
- E2E scenarios with a VM share one folder under `/tmp`, prepared by `setup` once per run, and run one after another.
  This run is the scenario "The first preparation", so the gate needs the network.
- "A script tries the network" first proves that the same script succeeds in a VM whose network is on. That control lives
  in the adapter's integration test, which builds its own VM with the library. The shipped adapter has no switch.

| Capability | Scenario | Level |
| --- | --- | --- |
| `script-running` | A script returns a short result | E2E |
| `script-running` | A script prints nothing | slice |
| `script-running` | A very long result is cut | slice |
| `script-running` | A script has an error | E2E |
| `script-running` | A source refuses a call and the script does not handle it | slice |
| `script-running` | A script handles a source error | slice |
| `script-running` | The sandbox dies during a script | component |
| `script-running` | A script never ends | E2E |
| `script-running` | The agent asks for more time than allowed | slice |
| `script-running` | A script tries the network | E2E |
| `script-running` | A script looks for the key | E2E |
| `script-running` | Nothing stays for the next script | E2E |
| `script-running` | Two scripts at the same time | component and E2E |
| `script-running` | The agent disconnects in the middle of a script | E2E |
| `script-running` | The program was killed before | component and E2E |
| `script-running` | The first preparation | slice (the texts of `setup`) and E2E |
| `script-running` | A fetched file is not the known one | component |
| `script-running` | Preparing again | component |
| `script-running` | A script before the preparation | E2E |
| `function-discovery` | The agent searches by words | slice |
| `function-discovery` | Nothing matches | slice |
| `function-discovery` | A source is not available | component |
| `function-discovery` | The agent reads two functions | slice |
| `function-discovery` | The agent names a function that does not exist | slice |
| `function-discovery` | A function has parameters the program cannot express | unit and slice |
| `source-connection` | A script calls a source | component |
| `source-connection` | A source ends unexpectedly | component |
| `source-connection` | A source does not answer | component |
| `source-connection` | The program ends | E2E |
| `source-connection` | The settings hold a mistake | slice |
| `source-connection` | There are no settings yet | E2E |
| `source-connection` | A key stands in the settings | slice |
| `source-connection` | A mistake while the program runs | slice |

Function size: `scripts/check-complexity-ratchet.sh` (R-136) holds each new function to the record's highest value, 3, and
each `?`, closure, loop and condition counts. The owner decided on 2026-12-17 to split the functions. Rejected: writing
the record anew from this code, which would raise the limit to 11. Split by meaning (a named step, a lookup, a combinator
in place of a branch), not by line count; a step that needs several values gets its own type.

### D17. Acceptance check before the merge

The agent runs it, on this Mac, with the built program:

1. Download the official `github-mcp-server` from its GitHub release into a temporary folder. Give it the key of the
   owner's signed-in `gh` program through the environment; it runs read-only. Neither the key nor the folder is kept.
2. Claude Code, started with this one MCP server, gets one question that needs a loop over GitHub issues, and answers it
   through one script.
3. 50 runs, failures and time limits included: no VM, no source process and no socket is left.

## Risks / Trade-offs

- [The program grows to about 50 MiB and a clean build takes minutes] → accepted with ADR-003.
- [microsandbox is a beta] → exact version, one adapter; an update reruns the probes.
- [Its `db/` folder grows, why is unknown] → the 50 runs of D17 measure it; the figure goes into ADR-003.
- [A VM after the Mac slept was never checked] → a VM lives only as long as one script here; it matters for waiting VMs.
- [GitHub's read-only mode is the only guard until `call-control`] → the settings example and the README say so.
- [The gate needs the network and grows by the download] → once per run; a lost network fails with a clear message.
