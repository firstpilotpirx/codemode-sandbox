# ADR-002: The end-to-end tests have their own dependency exceptions

## Status

Accepted, 2026-12-16.

## Context

`cargo deny` checks licenses, advisories and duplicate versions against one list. The scenario runner `cucumber` 0.23.0
needs crates that list refuses. No user receives them: they are built only to test the program.

## Decision

Each workspace has its own `deny.toml`:

- `app/app/deny.toml` judges what users receive, with no exception.
- `app/e2e/deny.toml` is the same list, judges test dependencies too and only for `aarch64-apple-darwin`, and has three
  exceptions, each with its reason beside it:
  - the license `BlueOak-1.0.0`, for `synthez`, `synthez-core` and `synthez-codegen` only;
  - a second version of `syn`;
  - the advisory RUSTSEC-2026-0542: `humantime` is unmaintained and has no upgrade.

## Alternatives

- The license in the shared list: rejected, it would admit it into the shipped program too.
- Another scenario runner: rejected, this one is the runner of the shared rules.

## Consequences

- A new exception goes into `app/e2e/deny.toml` only, and only with the owner's yes.
- When `cucumber` drops one of these crates, its exception goes too.
