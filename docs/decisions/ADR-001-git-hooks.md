# ADR-001: Git hooks check only secrets and the commit message

## Status

Accepted, 2026-12-16.

## Context

The shared rules this project takes its checks from run the whole gate on every commit and every push, and a quick check
after every file an agent writes. Here, planning documents are committed many times a day, and each such commit would
wait for a full build.

## Decision

- `pre-commit` scans the staged changes for secrets and does nothing else.
- `commit-msg` demands the Conventional Commits form.
- There is no `pre-push` hook and no hook after a write.
- The whole gate, `just check`, runs once per change, before the merge.

`scripts/check-hooks-installed.sh` holds the project to this.

## Alternatives

- The whole gate on every commit and push: rejected, it makes every small commit wait for minutes.
- No hooks: rejected, a secret in the history of a public repository cannot be taken back.

## Consequences

- A commit on a work branch may be broken; the merge is where the work must be good.
- The hooks run only after `just hooks`, once per clone; `just check` fails until then.
