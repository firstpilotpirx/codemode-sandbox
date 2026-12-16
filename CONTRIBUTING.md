# Contributing

The project is at an early stage and its plan still changes.
Open an issue before you write code, so that your work fits the plan.

## Build

You need a Mac with Apple Silicon, Rust through [rustup](https://rustup.rs) and [just](https://just.systems).
The Rust version is pinned in `rust-toolchain.toml`; rustup installs it for you.

```bash
cd app/app
cargo build --release
```

The program is then at `app/app/target/release/codemode-sandbox`.

## Check

There is no CI: every build and every check runs on your own machine. Run the commands from the repository root.

| Command | Does |
| --- | --- |
| `just hooks` | installs the git hooks, once per clone |
| `just test-one <name>` | runs the tests whose name holds `<name>` |
| `just test` | runs every unit and integration test |
| `just e2e` | builds the program and runs the end-to-end scenarios on it |
| `just check` | runs every check; it must pass before a change is merged |

When a check needs a tool you do not have, it fails and prints the install command.

## Propose a change

1. Open an issue that says what you want to change and why.
2. A change of behavior is planned first, with [OpenSpec](https://github.com/Fission-AI/OpenSpec):
   its proposal, specs, design and tasks live in `openspec/changes/`.
3. Work on a branch and write the failing test before the code.
4. Write commit messages in the [Conventional Commits](https://www.conventionalcommits.org) form,
   for example `feat: add a command`.
5. Run `just check`, then open a pull request that says which checks you ran.

Do not add a CI workflow: builds, checks and releases run locally by decision.

Report a security problem privately, as [SECURITY.md](SECURITY.md) says, never in an issue.

## License of your contribution

Your contribution is dual licensed under MIT and Apache-2.0, as the [README](README.md#license) says.
