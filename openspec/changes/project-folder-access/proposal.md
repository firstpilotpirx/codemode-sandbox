## Why

Many useful scripts need the project's files: search the code, compare it with an issue, count something. A host call per file would be far too slow, so the folder must be inside the VM. But a project folder also holds secrets, and a script must not read them.

## What Changes

- A script gets the project folder as files in its VM, so a search over thousands of files runs at file speed. It is a copy-on-write copy without the excluded files: it costs no disk space and holds nothing to leak.
- Reading only by default; writing needs a separate permission per folder. Changes reach the real folder only after the script succeeded.
- Only the folders named in the settings are visible; nothing else of the Mac is.
- Inside them an exclusion list hides files. It ships with `.env`, `*.pem`, key files and `.git/config`; the user can add to it. An excluded file can be neither read nor overwritten, and no symlink, hard link or other letter case gets around it.
- CLI commands add, list and remove a folder, its write permission and its exclusions.

Current stage: Prototype. Target stage: MVP.
Scope: folders, the write permission, exclusions and the CLI for them.
Acceptance bar: a script searches a project of 10,000 files without a host call per file, and the time is recorded; every way around an exclusion (link, second name, letter case) fails in an automated test; a write without permission fails with a clear error and leaves the folder unchanged; a symlink to a file outside the folder does not open it.
Out of scope: access to the sources (`call-control`); watching files for changes.
Interface: CLI/TUI; the error text the agent sees.

Read first: [the settled decisions, facts and traps for the design](assets/design-notes.md). The specs are written; the `design` stage starts from these notes.

## Capabilities

### New Capabilities

- `project-folders`: which folders and files a script sees, and whether it may write.

### Modified Capabilities

- `script-running`: a script starts with the allowed folders in place.

## Impact

- The sandbox component (mounts), the settings file, new CLI commands. microsandbox cannot hide files in a mount, so the filter is ours.

## Open points

- **Agreed by the owner on 2026-12-16:** the notes said the folder is mounted directly. That cannot hide secrets safely, so this change uses a copy without them (design notes D1). The speed goal stays.

Settled in the design notes: no folder is visible by default; the built-in exclusion list; a list of left-out files tells the script what is missing.
- New to the kit's tech matrix, agreed by the owner on 2026-12-16: `ignore` or `globset` for the patterns.

## Kept apart

- `call-control`: guards calls to sources on the host; this one guards files in the VM. Both edit the settings file and add commands: whoever lands second reuses the other's way. They can run at the same time.
- `sandbox-probes`: only finds out which way of hiding files works.
- `sdk-languages-and-vm-pool`: both touch how a script starts, but one adds files and the other languages and waiting VMs; whichever lands second makes folders work with the pool.
- `public-launch`: describes these folders in the skill and the documentation, once they work.

## Release

SemVer: MINOR — new capability.
Target version: 0.3.0. Changes may land in another order: if `main` already has this version or a later one when the run starts, take the next MINOR and correct this line first.
