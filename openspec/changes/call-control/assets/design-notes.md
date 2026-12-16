# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Decisions

**D1. A third component `access`** holds rules, the log and the settings commands. The check sits on the host between the sandbox channel and the MCP client, in one place: there is one function that makes a source call, and it takes only an approved call (a type that only the rule check can create), so a later change cannot forget the check.

**D2. Rules in `settings.toml`**, in any order:

```toml
[[rules]]
effect = "allow"            # or "deny"
source = "slack"
function = "post_message"   # "*" = all functions of the source
where = { channel = "C0123" }   # optional, all must match
```

Order of judging: a matching deny → refuse; a matching allow → pass; the read-only mark → pass; else refuse. `where` compares JSON values exactly, dotted names reach into objects, no patterns and no guessing between `1` and `"1"`. `deny` with `where` on a missing parameter matches too (the safe side). A call with a parameter the function's schema does not name is refused when its only permission is an allow rule with `where`: it could be a second spelling of the channel.

**D3. Read-only mark** = the MCP annotation `readOnlyHint: true`. It is the source's own claim, so `source add` and `source check` save the list of marked functions beside the source (`state/` folder, not the settings); a function that gains the mark later counts as writing until the next check, and one that loses it counts as writing at once: reading = marked in the saved list **and** marked now. `key set` runs the check too, since a source may not start without its key. A source without a saved list (from 0.1.0, or written by hand) gets one at its first connection.

**D4. Keys** in the macOS Keychain (crate `security-framework`, which can also open a named keychain file). The variable `CODEMODE_SANDBOX_KEYCHAIN` names another keychain file; E2E tests set it to a temporary keychain they create, so the built program is tested without the login keychain. Service `codemode-sandbox`, account = source name and variable. A settings entry then names only that a key is needed: `keys = ["GITHUB_PERSONAL_ACCESS_TOKEN"]`; `env_from` of 0.1.0 keeps working. `key set <source> <name>` reads a hidden prompt, or standard input when it is not a terminal. A local source gets its key in its environment when it starts. `key set` and `key remove` raise a number in `state/`; before each call the program compares it and, on a change, restarts the source or refuses when the key is gone. This works across several running programs. Hold keys in a type whose `Debug` prints `***`.

**D5. Cutting keys out** happens in one place, on everything that leaves the MCP client and on everything written to the log: the key itself and its Base64 and URL-encoded forms, for keys of 8 characters and more, also across the borders of a long answer.

**D6. Log** as JSON lines in `~/.codemode-sandbox/log/calls.jsonl`, mode 0600, one line per event, each line written with a single append so that several running programs do not mix lines. Limit 50 MB in the settings for both files together: at half of it the file becomes `calls.1.jsonl`, which replaces the older one. Append and change of file happen under one file lock, with the size read again under the lock; otherwise two programs could both rename and lose the older part. Of a script keep its id, language, SHA-256 and length, not its text. Parameters longer than 4 KiB are cut. "No log, no call": the entry is written before the call, the outcome after it.

**D7. Commands**: `source add|list|check|remove`, `rule add|list|remove`, `key set|remove`, `log` (latest scripts) and `log <script id>`. `--json` on each. Settings are changed with `toml_edit`, written to a temporary file and renamed, under a file lock.

## Traps

- **An agent with a shell on the Mac can run these commands itself.** The rules hold against scripts and against the MCP entry, which has no action that changes them; they do not hold against an agent the user lets run any command. Say this openly in the README; do not write "the model cannot change the rules".
- The Keychain ties access to the program's signature. Ours changes with every build, so macOS asks again after an update. Say it in the message and in the README; do not weaken the entry's protection to avoid the dialog.
- `serve` runs without a window: a Keychain dialog may stay unseen. Use a waiting limit of 60 s, then the error of the scenario "The key store is locked or refuses".
- Automated tests never touch the user's real login keychain: use a fake behind the port in slice and component tests, and a temporary keychain in the adapter and E2E tests (D4).
- A refused call is an error the script can catch. The log must show the refusal even when the script caught it.
- Do not ask the user anything in the middle of a run: there is no confirmation step.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `access-rules` | A reading function without rules | component |
| `access-rules` | A writing function without rules | component |
| `access-rules` | A source changes its mark later | component |
| `access-rules` | Writing to one channel only | component |
| `access-rules` | Writing to another channel | component |
| `access-rules` | The parameter is missing | unit and component |
| `access-rules` | Deny beats allow | unit and component |
| `access-rules` | Reading can be denied too | unit |
| `access-rules` | A rule changes between two scripts | component |
| `key-storage` | Storing a key | E2E |
| `key-storage` | A key as a command argument | slice |
| `key-storage` | A source sends the key back | component |
| `key-storage` | The key store is locked or refuses | component |
| `key-storage` | Removing a key | E2E |
| `call-log` | A script with three calls | E2E |
| `call-log` | The log cannot be written | component |
| `call-log` | The log reaches its size limit | component |
| `settings-commands` | Adding and checking a source | E2E |
| `settings-commands` | A source that does not work | slice |
| `settings-commands` | A comment in the settings | slice |
| `settings-commands` | A rule for a function that does not exist | slice |
| `settings-commands` | Removing a source | slice |
| `source-connection` | The key is replaced while the source runs | component |
| `source-connection` | The key is removed while the source runs | component |
| `access-rules` | A function loses its mark | component |
