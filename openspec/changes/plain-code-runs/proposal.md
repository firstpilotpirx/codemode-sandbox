## Why

The second use of the program: run any code with no SDK, to check a hypothesis, a language feature or how a library behaves, without touching the Mac. Such code often needs packages, but the sandbox has no network, and it must stay that way: port scans and free internet access have to be impossible.

## What Changes

- The agent runs code in **Go, Java, Rust, TypeScript, Python or Bash** in a clean VM, with no SDK. It gets the output, the exit code and the errors, compile errors included. C and C++ are not supported for now.
- **Packages**: the host works as a proxy to package registries only: Maven Central, crates.io, proxy.golang.org, npm and PyPI. Any other address is refused. Downloads are kept on the host, so the next run is faster.
- **Narrow network tools** instead of a network: for example `ports.check(host)`, which checks only the addresses the user allowed. A script cannot pass it any other address.
- The call log shows each package download and each use of a network tool.

Current stage: Prototype. Target stage: MVP.
Scope: six languages, the package proxy with its cache, and the first narrow network tool.
Acceptance bar: in each of the six languages a small program that uses one outside package builds, runs and returns its output; a request through the proxy to any other address fails, also by redirect, by raw IP and by a changed host name; a compile error comes back as a failure with its text; first and second run times are recorded for each language.
Out of scope: an SDK for Go, Java and Rust; C and C++; private package registries; long-running servers inside the VM.
Interface: CLI/TUI (allowed addresses, clearing the cache); the MCP run action the agent sees.

## Capabilities

### New Capabilities

- `plain-code-runs`: running code in six languages without the SDK.
- `package-downloads`: packages from known registries through the host.
- `network-tools`: narrow network checks for allowed addresses.

### Modified Capabilities

- `call-log`: package downloads and network tools are recorded.

## Impact

- VM images with the toolchains, the sandbox component and pool, a proxy on the host, the settings, the CLI.

## Open points

- The proxy or a ready cache mounted from the host. Proposed: the proxy; the cache alone is the fallback if the registries' download hosts are too many to list safely.
- A package can run its own code during install. Proposed: accept it, because it runs inside the VM with no keys and no network; say so in the documentation.
- A package name or address can carry data out of the VM to a registry. Proposed: the proxy passes only downloads, never uploads; switch the proxy off for a script that uses the SDK or sees a project folder, unless the user allows both.
- Image size with Java, Go and Rust. Proposed: separate images, downloaded at the first use of a language; the pool holds only the SDK image.

## Kept apart

- `sdk-languages-and-vm-pool`: SDK languages and the pool that this change builds on.
- `call-control`: the rules and the log that the proxy and the network tools use.
- `public-launch`: describes plain code runs in the skill and the documentation, once they work.

## Release

SemVer: MINOR — new capabilities.
Target version: 0.7.0.
