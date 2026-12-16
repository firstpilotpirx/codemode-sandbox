## Why

After the first path works, a script can do with a source whatever its key allows: send mail, delete an issue. The product's promise is the opposite: safe by default, with no manual setup. The owner also wants to see what a script did. Access rules and the call log are also what sets this project apart from similar tools, together with the VM and local-only work.

## What Changes

- **Access rules.** The host checks every call before it leaves. Examples from the owner: "Jira: read only", "Slack: write only to channel X". A rule names the source, the tool and, when needed, a parameter value. A refused call gives the script a clear error that says which rule refused it; no script and no action of the MCP server can change the rules.
- **Keys.** A key is stored on the host by a CLI command and given only to its own source, when that source starts. Neither the model, the script, the settings file, an error message nor the log ever shows it. If a source echoes a key back, the host cuts it out before the answer enters the VM.
- **Call log.** For every script: which tools it called, parameters, outcome, errors and time. A CLI command shows the latest scripts and the calls of one script.
- **CLI for the settings.** Add, list, check and remove a source; add, list and remove a rule; store and remove a key. Every command has plain text a person reads and JSON output that an agent's skill can use.

Current stage: Prototype. Target stage: MVP.
Scope: rules, keys, log and the CLI for them, for sources of any transport.
Acceptance bar: with a new source and no rules, a reading call works and a writing call is refused with a message that names what to change; "write only to channel X" lets X through and refuses Y; a planted test key is found nowhere in the VM, the settings, the log, the errors or the model's answers; the log tells exactly what a given script called.
Out of scope: OAuth sign-in (`remote-sources`); rules for files and folders (`project-folder-access`); a GUI.
Interface: CLI/TUI; the refusal text the agent sees.

Read first: [the settled decisions, facts and traps for the design](assets/design-notes.md). The specs are written; the `design` stage starts from these notes.

## Capabilities

### New Capabilities

- `access-rules`: which calls a script may make.
- `key-storage`: storing keys on the host and using them without showing them.
- `call-log`: the record of what each script called.
- `settings-commands`: changing sources, rules and keys from the command line.

### Modified Capabilities

- `source-connection`: the key comes from the key storage instead of the environment; every call passes the rules.

## Impact

- The call path on the host between the sandbox channel and the sources; the settings file; new CLI commands.

## Open points

Settled with the proposals of the planning notes; the owner may overrule before this change starts:

- Keys live in the macOS Keychain. macOS asks once more after each update of the program.
- Reading is allowed by default, writing only by a rule; no confirmation during a run.
- The log keeps parameters with keys cut out, never answers and never the script's text.
- New to the kit's tech matrix, agreed by the owner on 2026-12-16: `security-framework` for the Keychain.

## Kept apart

- `project-folder-access`: guards files inside the VM, another mechanism. Both edit the settings file and add commands: whoever lands second reuses the other's way. They can run at the same time.
- `remote-sources`: OAuth tokens use this key storage, so it comes after.

## Release

SemVer: MINOR — new capabilities; writing calls that worked in 0.1.0 now need a rule, which pre-1.0 is a MINOR bump too.
Target version: 0.2.0. Changes may land in another order: if `main` already has this version or a later one when the run starts, take the next MINOR and correct this line first.
