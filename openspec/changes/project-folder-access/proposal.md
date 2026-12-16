## Why

Many useful scripts need the project's files: search the code, compare it with an issue, count something. A host call per file would be far too slow, so the folder must be inside the VM. But a project folder also holds secrets, and a script must not read them.

## What Changes

- The project folder is mounted straight into the VM, so a search over thousands of files runs at file speed.
- Reading only by default; writing needs a separate permission per folder.
- Only the folders named in the settings are visible; nothing else of the Mac is.
- Inside them an exclusion list hides files. It ships with `.env`, `*.pem`, key files and `.git/config`; the user can add to it. A hidden file can be neither read nor overwritten, and no symlink, hard link, rename or other letter case gets around it.
- CLI commands add, list and remove a folder, its write permission and its exclusions.

Current stage: Prototype. Target stage: MVP.
Scope: folders, the write permission, exclusions and the CLI for them.
Acceptance bar: a script searches a project of 10,000 files without a host call per file, and the time is recorded; every way around an exclusion that `sandbox-probes` tried fails, in an automated test; a write without permission fails with a clear error and leaves the folder unchanged; a symlink to a file outside the folder does not open it.
Out of scope: access to the sources (`call-control`); copying files back from the VM by other ways; watching files for changes.
Interface: CLI/TUI; the error text the agent sees.

## Capabilities

### New Capabilities

- `project-folders`: which folders and files a script sees, and whether it may write.

### Modified Capabilities

- `script-running`: a script starts with the allowed folders in place.

## Impact

- The sandbox component (mounts), the settings file, new CLI commands. If microsandbox cannot hide files, a filter layer of our own, as the probe's decision record says.

## Open points

- Which folder a script sees when the settings name none. Proposed: none; the skill and the error text say how to add one.
- The full default exclusion list. Proposed: the four from the notes plus `.env.*`, `*.key`, `*.p12`, `id_*`, `.netrc`, `.npmrc`, `.aws/`, `.ssh/`.
- Does an excluded file look missing or give "no access"? Proposed: "no access" that names the exclusion, so the model does not hunt for the file.

## Kept apart

- `call-control`: guards calls to sources on the host; this one guards files in the VM. No shared code path, so both can run at the same time.
- `sandbox-probes`: only finds out which way of hiding files works.
- `sdk-languages-and-vm-pool`: both touch how a script starts, but one adds files and the other languages and waiting VMs; whichever lands second makes folders work with the pool.
- `public-launch`: describes these folders in the skill and the documentation, once they work.

## Release

SemVer: MINOR — new capability.
Target version: 0.3.0.
