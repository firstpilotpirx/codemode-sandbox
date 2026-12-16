# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Facts, read on 2026-12-16 (they change fast: check again at the start)

| Service | Address | Sign-in | Notes |
| --- | --- | --- | --- |
| GitHub | `https://api.githubcopilot.com/mcp/`, or the local `github-mcp-server stdio` | personal token; OAuth only with an own registered app | `--read-only` for the local one. Keep the local one as the default |
| GitLab | `https://gitlab.com/api/v4/mcp` | OAuth, registers the program by itself; scope `mcp`; or a fine-grained personal token | header `X-Gitlab-Mcp-Server-Read-Only: true`; marks its functions; the group's owner must allow MCP |
| Jira | Atlassian Rovo MCP on `mcp.atlassian.com`; the pages name `/v1/mcp`, `/v1/mcp/authv2` and `/v2/mcp` | OAuth 2.1, or an API token if the admin allows it | find out which path is current; the old SSE address was switched off on 2026-06-30 |
| Slack | `https://mcp.slack.com/mcp` | needs an own Slack app with client id **and** secret; no self-registration | the workspace admin approves the app; reading scopes `search:read.*`, `*:history`, `users:read` |
| Gmail | `https://gmailmcp.googleapis.com/mcp/v1`; `/mcp/v1self` has no sending functions | needs an own Google Cloud OAuth client with "Use this client for an AI-powered agent" | scope `gmail.readonly`; use `/mcp/v1self` in the ready entry |

Sources: the documentation of [GitLab](https://docs.gitlab.com/user/model_context_protocol/mcp_server/), [Slack](https://docs.slack.dev/ai/slack-mcp-server/), [Gmail](https://developers.google.com/workspace/gmail/api/guides/configure-mcp-server), [Atlassian](https://support.atlassian.com/atlassian-rovo-mcp-server/docs/configuring-oauth-2-1) and [GitHub](https://github.com/github/github-mcp-server).

## Decisions

**D1. Streamable HTTP and OAuth come from `rmcp`**, features `transport-streamable-http-client-reqwest` and `auth`. It does discovery, PKCE, self-registration, an app registered by hand, and renewal. Connect with its automatic lifecycle mode, so that servers of MCP 2026-07-28 and older ones both work.

**D2. HTTP with SSE is ours to write.** `rmcp` 3.x has no client for it. A small adapter implements `rmcp`'s transport trait: open the event stream with GET, wait for the event `endpoint`, send each message by POST to that address, read the answers from the stream. The address from `endpoint` must have the same origin as the source: otherwise a server could send the key elsewhere.

**D3. Choosing the way**: `transport = "http"`, `"sse"` or left out. Left out: try Streamable HTTP; on the status 400, 404 or 405 to the first message try SSE. Remember the result in `state/`.

**D4. The sign-in**: `source sign-in <name>` opens the browser and listens on `127.0.0.1` with a free port; `redirect_port` in the settings fixes it for services that want the exact address. Check `state` and, when sent, `iss`. The page that comes back loads nothing from outside. `serve` never opens a browser by itself: it only returns the error with the command.

**D5. Own apps.** We put no client id and no secret into a public repository. For Slack and Gmail the user makes their own app; `docs/` has a guide for each, with the exact fields, and the secret goes through `key set`. **Check first** whether Slack and Google accept `http://127.0.0.1:<port>` as the return address; if one does not, stop and ask the owner about that service only, and go on with the others.

**D6. Tokens** are one Keychain entry per source, behind `rmcp`'s credential store. Renewal happens under a file lock for each source, and the entry is read again after getting the lock: many services accept a renewal token only once, so two programs renewing at the same time would end the sign-in. Tokens go through the same cutting-out as keys.

**D7. Repeating.** Repeat by itself only: a connection that was never made, "session not found", status 429 or 503 with `Retry-After` up to 20 s, once, and status 401: renew under the lock, repeat once; a second 401 is the error "sign in again". Nothing else.

**D8. Ready entries** in the program as data: address, way, scopes, list of reading functions. `source add slack` uses one. The list only fills in for a missing mark; it never overrules a mark that says "writes".

**D9. Settings of a remote source.** With a key (the key itself is in the Keychain, stored by `key set gitlab token`):

```toml
[[sources]]
name = "gitlab"
url = "https://gitlab.com/api/v4/mcp"
transport = "http"                       # "sse", or left out
auth = { type = "bearer", key = "token" }  # or { type = "basic", user = "…", key = "…" }, { type = "header", name = "…", key = "…" }
headers = { X-Gitlab-Mcp-Server-Read-Only = "true" }   # never a secret
```

With the user's own app (`key set slack client_secret`): `auth = { type = "oauth", client_id = "…", client_secret_key = "client_secret", scopes = ["…"], redirect_port = 8765 }`. Without `client_id` the program registers itself. A source has either `command` or `url`. By command: `source add <name> --url … --auth …`; `source add slack` alone takes the ready entry and asks for what is missing.

**D10. Ready entries start read-only at the service too** (scope, header or flag). Writing then needs two things: a wider access at the service and a rule. The user widens it by `source add <name> --writing`, which changes scope, header or flag of the ready entry and asks for a new sign-in. The error of a refused call says which of the two is missing. Check that Gmail's `/mcp/v1self` has the label functions; their scope is wider than `gmail.readonly`.

**D11. Tests** use a local server of our own for both ways and for OAuth, with short token life. The five real services are a manual run: the owner signs in, the agent then calls one reading function of each and one writing function that must be refused.

## Traps

- Google ends the sign-in of an app in "testing" state after 7 days: the guide and the error text say it.
- Do not follow a redirect of a source to another origin with the key in the request.
- `Authorization` headers must never reach a log, not even at the debug level of the HTTP library.
- The Atlassian server counts calls against the site's Rovo credits: keep the manual run small.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `source-connection` | The same script, three ways | component |
| `source-connection` | The way is found by itself | component |
| `source-connection` | An address without encryption | slice |
| `source-connection` | The source asks to slow down | component |
| `source-connection` | The connection breaks during a writing call | component |
| `source-connection` | The session has ended | component |
| `source-sign-in` | First sign-in | component with a test server, manual run with the five services |
| `source-sign-in` | The user declines | component |
| `source-sign-in` | Nobody answers | component |
| `source-sign-in` | Renewal during work | component |
| `source-sign-in` | Two programs renew at once | component |
| `source-sign-in` | The sign-in has ended for good | component |
| `source-sign-in` | A source that needs the user's own app | slice |
| `access-rules` | A known service without marks | slice |
| `access-rules` | A new function of a known service | slice |
| `source-connection` | A remote source with a key | component |
| `access-rules` | Allowing a known service to write | slice |
