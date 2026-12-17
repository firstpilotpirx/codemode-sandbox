# codemode-sandbox

A program for your Mac that will let an AI agent write one script instead of calling tools one by one.

> **Status: early, not usable yet.** Today the program only prints its version and its help.
> Everything under "What it will do" is the plan, not a feature you can use.

## What it will do

It is for developers who work with an AI agent such as Claude Code, Cursor or Codex,
and connect it to tools over [MCP](https://modelcontextprotocol.io).

- The agent will connect to this program over MCP and hand over one script.
- The script will run in an isolated microVM and call your MCP tools through an SDK, with loops, conditions and retries.
- Only the final result will go back to the model, so the data in between stays out of its context.

A call will go this way:

```text
script -> SDK -> host channel -> access rules -> MCP client -> your MCP server
```

## Security idea

This is the design the project is built to; none of it exists in code yet.

- **A microVM per script.** A script runs in its own small virtual machine, which is deleted afterwards.
- **No network.** The machine has one channel, to the program on your Mac, and nothing else.
- **Keys stay on the host.** Neither the model nor the script sees a key; the program adds it to the real call.
- **Every call is checked** against your access rules before it leaves your Mac.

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
