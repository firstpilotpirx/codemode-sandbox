# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Decisions

**D1. Parts.** Two components in `app/app/components/`: `scripts` (the agent's MCP entry, running scripts, the sandbox port) and `sources` (settings of sources, function catalog, MCP client). `scripts` reaches `sources` only through a gateway adapter. The app wires both.

**D2. The agent's entry.** `codemode-sandbox serve` is an MCP server on standard input and output, built with `rmcp` (version of the tech matrix; it speaks MCP 2026-07-28 and older versions). Three tools, no more:

| Tool | Input | Output |
| --- | --- | --- |
| `search_functions` | `query`, optional `source` | names `source.function` with one line each |
| `describe_functions` | `names` (1–20) | a Python signature and a parameter list per function |
| `run_script` | `language` (only `python` now), `code`, optional `timeout_seconds` | the script's standard output, or an error result (`isError: true`) |

The tool descriptions are the agent's only manual until the skills exist: each says in a few lines when to use it, and `run_script` shows a 6-line example with a loop and `print`.

**D3. Result.** Standard output is the result; exit code 0 is the only success. Output limit 64 KiB, kept in the settings. On failure the answer holds the last 8 KiB of the error stream and the output so far. Read the output as a stream and stop keeping bytes after the limit: a script that prints without end must not fill the host's memory.

**D4. Sandbox port** in `scripts/core/application`: `create(spec) → id`, `run(id, command, time limit) → exit code and output`, `destroy(id)`, `list own`. Only the adapter `secondary/sandbox/microsandbox` names microsandbox types. Each VM is built as in D2 of the `sandbox-probes` design, plus `max_duration` = time limit + 30 s as a safety net, and `pull_policy` "if missing". Name: `cms-<host process id>-<its start time>-<random>`, the same for `run/<id>/`, so the clean-up knows the owner; it removes left `run/` folders too.

**D5. Runtime files.** Everything lives in `~/.codemode-sandbox/` (mode 0700), chosen short because a Unix socket path on macOS has at most 104 bytes: `settings.toml`, `runtime/<version>/` (`msb`, `libkrunfw` and `home/` as `MSB_HOME`, so two versions never share state), `run/<id>/` (the socket of one VM). `codemode-sandbox setup` downloads the pinned microsandbox release file, compares the SHA-256 that is compiled into the program, unpacks it and pulls the image. `serve` without the runtime answers every `run_script` with "run `codemode-sandbox setup`"; it never downloads by itself. Our program needs no hypervisor signature: `msb` has it.

**D6. Channel.** Each VM has its own Unix socket, joined to guest port 5000 (`vsock`). The socket a call arrives on tells which script it belongs to; nothing the script says about itself is trusted. One connection per call: one JSON line with `function` and `arguments`, one JSON line back with `ok` or `error` (`kind`, `message`). Limits on the host: request 1 MiB, answer 16 MiB, 16 calls at once per script; past a limit the script gets an error that names it.

**D7. Python SDK** is one file without dependencies, put into the VM at creation; it uses `socket.AF_VSOCK` of the standard library. `from sdk import sdk`, then `sdk.github.search_issues(query="…")`: names are resolved when called, keyword arguments only. A parameter whose name Python cannot write (`from`, `page-size`) is passed as `**{"from": …}`, and `describe_functions` prints this form for it; the test server has such a function. An error of the source raises `ToolError` with `function`, `kind` and the message; not caught, it ends the script with a failure. Put `from sdk import sdk, ToolError` before the script by yourself so a forgotten import does not cost a round trip, and keep the line numbers of the agent's script right.

**D8. Names.** Function id = source name from the settings + `.` + tool name with every character outside letters, digits and `_` replaced by `_`. Two tools of a source that end up equal: the second gets `_2`. Keep the source's real name for the call.

**D9. Answers.** The value the script gets: `structuredContent` when the tool sends it; else one text part, parsed as JSON only when it is an object or a list; else the list of parts. Never turn the text `123` into a number.

**D10. Schemas.** JSON Schema to a Python signature in pure code under `core/`. Handle `$ref` (also by path and to itself), `anyOf`, `enum`, missing schema, optional parameters. What cannot be expressed becomes `Any` with the original text beside it; one difficult tool never blocks the others (pctx had both bugs).

**D11. Settings** `settings.toml`, read with `deny_unknown_fields`, at each of the three actions, so a change needs no restart. A mistake made while the program runs gives an error with file and line for this action, and the program goes on. A source whose entry changed is restarted, a removed one is ended:

```toml
[limits]
timeout_seconds = 120
max_timeout_seconds = 600
result_bytes = 65536

[[sources]]
name = "github"
command = ["github-mcp-server", "stdio", "--read-only"]
env_from = { GITHUB_PERSONAL_ACCESS_TOKEN = "GITHUB_PERSONAL_ACCESS_TOKEN" }
call_timeout_seconds = 30
```

`env_from` names variables of the host's environment; a plain `env` is allowed for values that are not secret and refuses names that contain `TOKEN`, `KEY`, `SECRET` or `PASSWORD`. A source process gets `PATH`, `HOME`, `LANG` and its own entries, never the whole environment.

**D12. GitHub source** in real use: the official [github-mcp-server](https://github.com/github/github-mcp-server) with `--read-only`, since nothing checks calls before `call-control`. Tests use a small MCP server of our own, written for the tests, with tools for: echo, slow answer, error, huge answer, self-referring schema, sudden end.

## Traps

- Standard output of `serve` carries the MCP protocol only. One stray print breaks every client: logs go to the error stream.
- A tool error of the source comes as a normal answer with `isError: true`, not as a protocol error. Treat both as errors.
- Claude Code and Cursor each start their own `serve`, often several at once. They share `~/.codemode-sandbox/`: clean up only VMs whose host process is gone (process id and its start time, since ids are reused).
- End on a closed standard input, SIGTERM and SIGINT, each time destroying VMs and source processes. `kill -9` cannot be caught: `max_duration` and the clean-up at start cover it.
- "The connection fails inside the script" must be tested with a script that would succeed if the network were on; otherwise the test passes for a wrong reason.
- Tests that start real VMs belong to the adapter integration and E2E levels; slice and component tests use a fake sandbox that runs the script's SDK calls.

## Test levels

Unit tests of the classes under `core/` come on top of these.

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
| `script-running` | The first preparation | E2E |
| `script-running` | A fetched file is not the known one | component |
| `script-running` | Preparing again | component |
| `script-running` | A script before the preparation | E2E |
