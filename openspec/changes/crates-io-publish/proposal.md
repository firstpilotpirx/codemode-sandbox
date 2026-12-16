## Why

People who write Rust often install tools with `cargo install <name>`. That works only for programs published on crates.io, the public catalog of Rust packages. The install script already covers everybody, so this is a wish, not a need: the owner decided on 2026-12-16 to do it as the very last task.

## What Changes

- `cargo install codemode-sandbox`, then `codemode-sandbox setup`, gives the same working program as the install script.
- The README names this as the second way to install.
- A release also prepares the packages for crates.io; the owner publishes them by one command.

Current stage: MVP. Target stage: MVP.
Scope: the packages on crates.io and the second way to install.
Acceptance bar: the dry run of publishing passes for the whole workspace; a program installed from the prepared packages runs a script in Python, TypeScript and Bash; after the owner has published, `cargo install codemode-sandbox` works on this Mac.
Out of scope: other catalogs (npm, Homebrew); a stable public library interface.
Interface: none.

## Capabilities

### Modified Capabilities

- `installation`: installing with `cargo install` beside the install script.

## Impact

- The `Cargo.toml` files (description, license, repository, versions of our own crates), the local release command, the README's install section.
- The guest helper is a Linux program that the main program carries inside itself. `cargo install` builds on the user's Mac, where the Linux target is usually missing: the published package must hold the ready-built helper, or `setup` must download it and check its hash. Settle this in the design.
- crates.io limits the size of a package (10 MB when this was written); check the packages against it.

## Open points

- **Needs the owner:** publishing. A published version can be withdrawn from new use but never deleted, and the name stays taken. The run stops after the dry run; the owner signs in to crates.io and publishes. Never publish without the owner's yes, and never ask for the crates.io key.
- Every crate of the workspace that the program uses must be published too. Proposed: names with the prefix `codemode-sandbox-`, marked in their description as internal parts.
- Check at the start that the names are still free.

## Kept apart

- `one-command-install`: the main way to install; it is complete without this change.
- `public-launch`: the launch does not wait for crates.io.

## Release

SemVer: MINOR — a new way to install.
Target version: 0.9.0. If `main` already has this version or a later one when the run starts, take the next MINOR and correct this line first.
