# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Decisions

**D1. A filtered copy-on-write copy, not a direct mount.** microsandbox cannot hide files in a mount (issue 1326 is open). Covering them inside the VM is not safe: the Mac's disk ignores letter case, so a covered `.env` opens as `.ENV`, and a hard link is a second way in. So the host makes a copy with `clonefile` (APFS shares the data; no bytes are copied) that simply lacks the excluded files. What is not there cannot leak. The planning notes said "mounted directly" so that a search does not make one host call per file; the copy keeps this. If issue 1326 is solved one day, the adapter can be replaced.

**D2. Where.** Each VM gets two empty host folders, `~/.codemode-sandbox/run/<id>/read` and `…/write`, mounted at its start as `/project/read` (read-only mount) and `/project/write`. When a script arrives, the host puts the copy `<folder name>` into the one that fits, so waiting VMs stay possible. The answer to the agent and the function descriptions name the paths. All of it is deleted with the VM.

**D3. Building the copy**, in this order: (1) resolve the folder to its real path; (2) walk it without following symbolic links; (3) match every relative path against the exclusions, ignoring letter case; an excluded folder is not entered; (4) collect device and inode number of excluded files that have more than one name, and leave out every other file with the same number; (5) clone files one by one, copy symbolic links as links, skip sockets, pipes and devices. Never clone the whole tree and delete afterwards: the secrets would be in the VM for a moment.

**D4. Patterns** follow `.gitignore` form (crate `ignore` or `globset`). Built in: `.env`, `.env.*`, `*.pem`, `*.key`, `*.p12`, `*.pfx`, `id_rsa*`, `id_ecdsa*`, `id_ed25519*`, `.netrc`, `.npmrc`, `.pypirc`, `**/.git/config`, `**/.git/credentials`, `**/.git/modules/**/config`, `**/.git/**/config.worktree` (a pattern with a slash in the middle holds only at the top without `**/`; nested repositories have tokens too), `.aws/`, `.ssh/`, `.gnupg/`, `.kube/`. `.env.example`, `.env.sample` and `.env.template` stay visible. A worktree's `.git` is a file and stays.

**D5. Writing back.** The script is hostile: assume it prepared the copy to trick the host. Remember size, change time and inode of each file at the copy. After exit code 0, in this order:
1. Destroy the VM, so that nothing changes the copy any more.
2. Compare. Open every entry of the copy without following links (`O_NOFOLLOW`, relative to the opened parent folder). If the script made or changed a symbolic link, a hard link or a special file: refuse everything. Otherwise a link to a key on the Mac would be read by the host and copied into the project.
3. For each changed, new or deleted path check: the exclusions; nothing in or named `.git` (a script could plant a Git hook that later runs on the Mac); it stays inside the folder; no part of the real way is a symbolic link; the real file is still as remembered. Any problem: apply nothing.
4. Apply: write to a temporary name beside the target, then rename. If the disk fails in the middle, stop; the agent gets a failure that lists what was applied and what was not.
5. Delete the copy.
The applied files are listed in the answer and on the error stream, and in the call log when `call-control` has landed.

**D6. Settings**: `[[folders]] name, path, write = false, exclude = […], include = […]`. Refuse `/`, the home folder, anything that contains `~/.codemode-sandbox`, and `~/Library`. A missing folder is an error, not an empty folder.

**D7. The list of left-out files** is `/project/read/.left-out.txt` (path and pattern), written by the host.

**D8. Limits**: 200,000 files per folder in the settings; past it the failure says which subfolder is the largest and how to exclude it. The folder on another disk than `~/.codemode-sandbox` cannot be cloned: copy up to 1 GB, above that a failure with the reason.

## Traps

- File names are bytes and may be in different Unicode forms; compare after lowering the case and normalising both sides.
- Files in the copy belong to the Mac's user; the script runs as user 1000. Test reading and writing as that user with the library's default ownership mode.
- Build files stay writable when the user allows writing, and the user may run them later. The command that allows writing says this.
- The exclusion tests must first fail against a copy without the filter.
- This change and `sdk-languages-and-vm-pool` can run at the same time. Whoever lands second makes a script from a waiting VM see its folders and adds that scenario.
- The commands here must work without `call-control`; if it landed first, use its way of editing the settings.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `project-folders` | Searching a project | E2E |
| `project-folders` | No folder is named | slice |
| `project-folders` | A link out of the folder | E2E |
| `project-folders` | The folder does not exist any more | slice |
| `project-folders` | Reading an excluded file | E2E |
| `project-folders` | Other letter case | integration and E2E |
| `project-folders` | A second name for the same file | integration and E2E |
| `project-folders` | The script asks what is missing | slice |
| `project-folders` | Writing without permission | E2E |
| `project-folders` | A successful script with changes | E2E |
| `project-folders` | A failed script with changes | E2E |
| `project-folders` | The user edited the same file meanwhile | component |
| `project-folders` | Writing an excluded name | component |
| `project-folders` | Adding a folder | E2E |
| `project-folders` | Adding a dangerous folder | slice |
| `project-folders` | Removing a default exclusion | slice |
| `project-folders` | A link to a file of the Mac | integration and E2E |
| `project-folders` | Planting a Git hook | component |
| `project-folders` | The settings of a nested repository | integration |
| `script-running` | A file changed just before | E2E |
