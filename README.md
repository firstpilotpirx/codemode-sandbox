# codemode-sandbox

A program for your Mac that lets an AI agent write one script instead of calling tools one by one.

> **Status: early prototype.** Python scripts and local MCP servers work today.
> § What is missing lists what does not exist yet; read it before you connect anything that can change data.

## What it does

It is for developers who work with an AI agent such as Claude Code, Cursor or Codex,
and connect it to tools over [MCP](https://modelcontextprotocol.io).

- The agent connects to this program over MCP and hands over one Python script.
- The script runs in an isolated microVM and calls your MCP tools through an SDK, with loops, conditions and retries.
- Only what the script prints goes back to the model, so the data in between stays out of its context.

A call goes this way:

```text
script -> SDK -> host channel -> MCP client -> your MCP server
```

## Security

- **A microVM per script.** A script runs in its own small virtual machine, which is deleted afterwards.
- **No network.** The machine has one channel, to the program on your Mac, and nothing else.
- **Keys stay on the host.** Neither the model nor the script gets a key; the program gives it only to the MCP server
  it belongs to.

To report a security problem, see [SECURITY.md](SECURITY.md).

## Platform

macOS on Apple Silicon. Other platforms are not supported.

## Build from source

You need Rust through [rustup](https://rustup.rs); it picks up the pinned version from `rust-toolchain.toml`.

```bash
git clone https://github.com/firstpilotpirx/codemode-sandbox.git
cd codemode-sandbox/app/app
cargo build --release
./target/release/codemode-sandbox --version
```

The commands below expect `codemode-sandbox` on your `PATH`; the full path to the built file works too.

## Prepare your Mac

```bash
codemode-sandbox setup
```

Run it once. It downloads about 100 MB: the VM runtime, whose hash it checks, and the Python image. Then it runs a test
script. Everything lives in `~/.codemode-sandbox`; the variable `CODEMODE_SANDBOX_HOME` names another folder.

The VM runtime holds a Linux kernel (GPL-2.0) and libkrunfw (LGPL-2.1). It comes from the
[microsandbox](https://github.com/superradcompany/microsandbox) release, not from this project.

## Name your sources

A source is an MCP server whose tools a script may call. Write them into `~/.codemode-sandbox/settings.toml`. This
example uses the official [github-mcp-server](https://github.com/github/github-mcp-server), installed on its own:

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

- **Keep `--read-only`.** This program does not check calls against rules yet, so GitHub's own read-only mode is the only
  thing that stops a script from changing your repositories.
- **No key in this file.** `env_from` names the variable that holds the key: on the left as the source expects it, on the
  right as your environment has it. The program refuses a file that seems to hold a key.
- A change of the file counts from the agent's next action; no restart is needed.

## Connect Claude Code

```bash
claude mcp add codemode-sandbox -- codemode-sandbox serve
```

Start Claude Code from a shell that has the variables `env_from` names. The agent then gets three tools:

| Tool | What it does |
| --- | --- |
| `search_functions` | finds functions of your sources by words |
| `describe_functions` | shows how to call the functions the agent names |
| `run_script` | runs one Python script and returns what it printed, or why it failed |

Any other MCP client works too: its command is `codemode-sandbox serve`.

## What is missing

- Access rules that check each call, a call log, and safe storage for keys.
- Your project's files inside the sandbox.
- TypeScript and Bash scripts, and machines that wait ready to start faster.
- MCP servers over HTTP.
- An installer.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, check and propose a change.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work
by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or
conditions.
