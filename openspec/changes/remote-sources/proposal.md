## Why

The first path reaches only MCP servers that run on the Mac over stdio. Most services people work with offer a remote MCP server that asks for a sign-in. The owner decided that all MCP transports are supported, and the value shows only when one script joins several services: issues from Jira, mail from Gmail, a post to Slack.

## What Changes

- Sources over **Streamable HTTP**, the current remote transport, and then over the old **HTTP + SSE**, for servers that still use it. stdio keeps working; a script does not see the difference.
- **OAuth sign-in**: a CLI command opens the browser, the user signs in, the tokens go to the key storage and are refreshed without the user. A key works as well, where a service gives one. When a sign-in has ended, the script and the user get a clear message with the command to sign in again.
- The first set of sources is checked for real: **Gmail, Jira, GitHub, GitLab, Slack**. Any other MCP server is added the same way, with no code for it.
- Ready rule sets for these five, reading only by default.
- A slow, broken or rate-limited source gives a clear error within a time limit; it never hangs the script.

Current stage: Prototype. Target stage: MVP.
Scope: the two HTTP transports, OAuth, the five sources.
Acceptance bar: one script reads from at least two of the five services and returns one result; each of the five is connected once for real and its reading tools work; a token refresh happens in the middle of work with no user action; no token is found in the VM, the settings or the log; an MCP server outside the list connects with settings only.
Out of scope: our own MCP servers for these services; services with no MCP server; sharing sign-ins between machines.
Interface: CLI/TUI (the sign-in command and its messages); the browser page that says the sign-in is done.

## Capabilities

### New Capabilities

- `source-sign-in`: signing in to a source in the browser and keeping the sign-in alive.

### Modified Capabilities

- `source-connection`: two more transports, time limits and clear source errors.
- `access-rules`: ready rule sets for the five services.

## Impact

- The MCP client side on the host, the key storage (tokens), the settings file, the CLI.

## Open points

- Which MCP server to use for each service, the vendor's own or a community one, and how each signs in. Proposed: the vendor's own where it exists; check all five at the start, because this changes fast.
- Services that do not let an unknown program register itself for OAuth. Proposed: the user creates their own OAuth client, with a short guide; no shared client secret in the public repository.
- The real check needs the owner's accounts. Proposed: the owner signs in once per service; automated tests use a local test server.

## Kept apart

- `call-control`: the key storage and the rules that this change fills.
- `public-launch`: recipes for these services.

## Release

SemVer: MINOR — new capabilities.
Target version: 0.6.0.
