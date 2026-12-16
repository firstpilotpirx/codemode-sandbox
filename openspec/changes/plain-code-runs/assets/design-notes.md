# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Decisions

**D1. Still three actions.** `run_script` gets `sdk` (default true for Python, TypeScript and Bash; always false for Go, Java and Rust, and refused if set) and `packages` (a list). `packages` together with `sdk = true` is refused unless `[packages] allow_private_data = true`. A run with `packages` sees project folders only with the same setting. A plain run without packages sees them under the same rules as an SDK script: it has no way out.

**D2. How packages are named and built.** The code is one file. The host makes the project around it:

| Language | `packages` entry | Built with |
| --- | --- | --- |
| Python | `requests==2.32.3` | `pip install --target`, wheels preferred |
| TypeScript | `zod@4.1.0` | `npm install`, then Node |
| Go | `github.com/google/uuid@v1.6.0` | `go mod init`, `go get`, `go build`, then the program (`go run` hides its exit code) |
| Rust | `serde@1.0.219` with optional `[derive]` | a `Cargo.toml`, `cargo run` |
| Java | `com.google.guava:guava:33.4.0-jre` | a `pom.xml`, Maven; without packages `java Main.java` |

A missing version means the newest; the answer names the versions used. Entries are checked against a strict form per language before they reach a file or a command: no options, no addresses, no paths.

**D3. Images**: the official `golang`, `rust` and Maven with Eclipse Temurin images, pinned by digest, pulled at the first use by the host; Python, TypeScript and Bash use the sandbox of the SDK scripts (the Python image brings `pip`, the Node archive `npm`). A pull takes longer than an agent waits: start it in the background and answer at once (scenario "The first use of a language"). `codemode-sandbox setup --language go` does it ahead.

**D4. Packages come through a read-only mirror, not a tunnel.** A normal HTTPS proxy sees only the name of the server: code could publish data to npm through it. So the host runs a small mirror for each VM: plain HTTP inside the VM at `127.0.0.1:<port>` (the helper `tool --bridge` gets a second listener joined to guest port 5001; the official images do not hold the helper, so the program carries it inside itself and the host puts it into every plain VM at creation), and the host makes its own HTTPS request. It passes **GET and HEAD only**, without the query, body, cookies or authorization of the caller, to this fixed list:

| Inside | Outside | Needs |
| --- | --- | --- |
| `/pypi/` | `pypi.org/simple/`, `files.pythonhosted.org` | rewrite file addresses in the index |
| `/npm/` | `registry.npmjs.org` | rewrite `dist.tarball` |
| `/crates/` | `index.crates.io`, `static.crates.io` | own `config.json` with `dl`; a `sparse+http` source replacement |
| `/go/` | `proxy.golang.org`, `sum.golang.org` | `GOPROXY`; the checksum database through the mirror's `/sumdb/` |
| `/maven/` | `repo.maven.apache.org/maven2` | a mirror in `settings.xml` |

**D5. The mirror's own safety**: the path must match the registry's form; redirects only to hosts in the table; the host resolves the name itself and refuses private, local and link-local addresses; limits of 500 MB per file and 2 GB per run. The tools check hashes themselves; never switch that check off.

**D6. Cache** in `~/.codemode-sandbox/packages/`: files with a version in the name stay, index pages for 10 minutes, an old index when there is no connection. 5 GB, oldest use goes first. `cache clear` empties it. The VM never sees the cache folder.

**D7. `ports.check(host, ports)`** is a built-in source named `ports`, so the log and the search treat it like any other. It counts as read-only, `[[network.allow]]` is its only permission, and a deny rule still works. The name `ports` is reserved. Commands: `network allow|list|remove`. `[[network.allow]] host = "…", ports = [..]`. The host resolves the name once, checks the address against the rule (a private address needs to be written as an address or `private = true`), and connects to that very address; 2 s per port.

**D8. Resources** of plain runs: 2 CPUs, 2 GiB, 300 s by default. They do not come from the pool; the pool holds only the SDK sandbox.

## Traps

- Install scripts of packages run code. That is accepted: the VM has no key, no source, no folder. Say it in the documentation.
- A package name asked for can itself carry data out. That is why packages and private data do not mix by default (second requirement); do not weaken it for comfort.
- `cargo`, `go` and `npm` try to reach the internet on their own (updates, telemetry, audit). Switch these off by their settings so that errors are about the user's code.
- Java and Rust need room: check that the VM's disk is large enough for a build.
- Pins in the table of D2 are examples of the form, not versions to use.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `plain-code-runs` | A program in each language | E2E |
| `plain-code-runs` | Code that does not compile | E2E |
| `plain-code-runs` | Plain code calls a source | component |
| `plain-code-runs` | A language that is not supported | slice |
| `plain-code-runs` | The first use of a language | component |
| `package-downloads` | A package in each language | E2E |
| `package-downloads` | Another address | component |
| `package-downloads` | Sending something to a registry | component |
| `package-downloads` | A registry leads elsewhere | component |
| `package-downloads` | The second run | component |
| `package-downloads` | A package that does not exist | E2E |
| `package-downloads` | Packages together with a folder | slice |
| `network-tools` | An allowed address | component |
| `network-tools` | Another address | component |
| `network-tools` | A name that points elsewhere | component |
| `call-log` | A run with packages | component |
| `package-downloads` | Packages together with the SDK | slice |
