Every behavior task is test-first (`tdd` skill). The level and the place of each scenario's test: design.md § D16.

## 1. Workspace, dependencies and their exceptions

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/app/deny.toml`, `app/app/.config/nextest.toml`,
`app/app/components/scripts/Cargo.toml`, `app/app/components/scripts/src/lib.rs`, `app/app/components/sources/Cargo.toml`,
`app/app/components/sources/src/lib.rs`, `scripts/check-one-color-library.sh`,
`tests/gate_fixtures/check-one-color-library/`
Needs: none

- [x] 1.1 Add the crates `scripts` and `sources` with the folders of design D1, one module file per layer, and every
      dependency of D3, D8, D12 and D16 at an exact version in `[workspace.dependencies]`; `microsandbox` as in design
      § Context. Each crate's own `Cargo.toml` names a dependency in the group that first uses it
- [x] 1.2 Write the exceptions of D15 and `exclude-dev` into `deny.toml`, each with its reason; `cargo deny check` passes. A finding
      ADR-003 does not list is a blocker for the owner
- [x] 1.3 Leave the cucumber targets out of nextest (`default-filter`)
- [x] 1.4 Red: in the fixtures of `check-one-color-library`, a clean `Cargo.lock` where only `proc-macro2-diagnostics` needs
      `yansi`, and a violating one where a crate of the project needs it too; `scripts/check-gate-fixtures.sh` fails on
      the clean one
- [x] 1.5 Green: the narrow exemption for `yansi` (D15); the check passes on `app/app`
- [x] 1.6 Commit the group

## 2. Sources: settings, connection, calls

Files: `app/app/components/sources/src/core/`, `app/app/components/sources/src/adapters/`,
`app/app/components/sources/src/sources_config.rs`, `app/app/components/sources/tests/`,
`app/app/components/sources/examples/`
Needs: 1

- [x] 2.1 Write the test source of D16 (`examples/test_source.rs`)
- [x] 2.2 Red: unit tests for function ids (characters, two equal names) and for the choice of the answer's form (D11)
- [x] 2.3 Green: the domain types of `sources` and the answer mapper
- [x] 2.4 Red: slice "The settings hold a mistake" and "A key stands in the settings"; integration test of the settings
      file
- [x] 2.5 Green: `TomlSettingsRepository` (D12); no error repeats a value
- [x] 2.6 Red: integration test of the MCP client against the test source; component "A script calls a source"
- [x] 2.7 Green: the MCP client over stdio, `CallFunctionUseCase`, `ListFunctionsUseCase` and the gateway
- [x] 2.8 Red: component "A source ends unexpectedly" and "A source does not answer"
- [x] 2.9 Green: one new start per call, the waiting time of a call (D13)
- [x] 2.10 Red: component "A source is not available", a changed and a removed source, and the environment a source gets
- [x] 2.11 Green: start at first need, restart after a change, the chosen environment, the process group
- [x] 2.12 Commit the group
- [x] 2.13 Split the functions of `sources` to at most 3 branches (D16, R-136), the tests staying green; commit

## 3. Scripts: the rules in `core/`

Files: `app/app/components/scripts/src/core/`
Needs: 1

- [x] 3.1 Red: unit tests for the search (words, order, at most 20) and for the closest names
- [x] 3.2 Green: the search and the closest names (D3)
- [x] 3.3 Red: unit tests for the Python signature: required and optional, `enum`, `anyOf`, `$ref` by path and to itself,
      no schema, a name Python cannot write
- [x] 3.4 Green: `SchemaValueObject` and the signature (D2)
- [x] 3.5 Red: unit tests for the result: exit code 0 only, empty, cut at a whole character, the end of the error stream
- [x] 3.6 Green: the result types (D4)
- [x] 3.7 Red: unit tests of `RunScriptUseCase`, `SearchFunctionsUseCase`, `DescribeFunctionsUseCase`,
      `PrepareRuntimeUseCase` and `CleanUpSandboxesUseCase` with fakes: the order of steps, every error path, the sandbox
      destroyed after each outcome
- [x] 3.8 Green: the ports and the five use cases
- [x] 3.9 Commit the group
- [x] 3.10 Split the functions of `scripts` to at most 3 branches (D16, R-136), the tests staying green; commit

## 4. Scripts: the agent's entry

Files: `app/app/components/scripts/src/adapters/primary/`,
`app/app/components/scripts/src/adapters/secondary/functions/`, `app/app/components/scripts/tests/cucumber_integration.rs`,
`app/app/components/scripts/tests/features/slice/`, `app/app/components/scripts/tests/steps/`
Needs: 2, 3

- [x] 4.1 Red: integration test of the MCP server with a real MCP client; only the protocol on standard output
- [x] 4.2 Green: the MCP server with the three tools and their descriptions (D3)
- [x] 4.3 Red: slice "The agent searches by words", "Nothing matches", "The agent reads two functions", "The agent names a
      function that does not exist" and "A function has parameters the program cannot express"
- [x] 4.4 Green: `search_functions` and `describe_functions` over the gateway
- [x] 4.5 Red: slice "A script prints nothing", "A very long result is cut", "The agent asks for more time than allowed",
      "A source refuses a call and the script does not handle it", "A script handles a source error" and "A mistake while
      the program runs"
- [x] 4.6 Green: `run_script` and its answers, word for word as in the mock
- [x] 4.7 Red: integration test and slice of the `setup` texts of the mock, colored and plain
- [x] 4.8 Green: the command-line adapter of `setup`
- [x] 4.9 Commit the group

## 5. Scripts: the sandbox, the channel and the runtime

Files: `app/app/components/scripts/src/adapters/secondary/sandbox/`,
`app/app/components/scripts/src/adapters/secondary/channel/`,
`app/app/components/scripts/src/adapters/secondary/runtime/`, `app/app/components/scripts/src/guest/`,
`app/app/components/scripts/tests/` (only the `*_integration_test.rs` files of the adapters in the three folders above)
Needs: 3

- [x] 5.1 Red: integration tests of the download: a right file, a changed file, a second run that fetches nothing
- [x] 5.2 Green: the download with its hash, the unpacking and `ready.toml` (D8)
- [x] 5.3 Red: integration tests of the sandbox with a real VM: output as a stream, exit code, time limit, a lost VM, no
      network with the control whose network is on, nothing fetched
- [x] 5.4 Green: the microsandbox adapter (D5)
- [x] 5.5 Red: integration tests of the slots: lowest free one, a live one left alone, an abandoned one removed
- [x] 5.6 Green: the slots and the clean-up (D6)
- [x] 5.7 Red: integration tests of the channel: one call, 16 at once, each limit, nothing after the end
- [x] 5.8 Green: the host's end of the channel (D9)
- [x] 5.9 Red: integration tests of the SDK in a real VM: a call, `ToolError`, line numbers, a forgotten import, an
      unwritable parameter name
- [x] 5.10 Green: `sdk.py` and `runner.py` (D10)
- [x] 5.11 Commit the group

## 6. The program, component and end-to-end scenarios

Files: `app/app/apps/codemode-sandbox/`, `app/app/components/scripts/src/scripts_config.rs`,
`app/app/components/scripts/tests/features/component/`, `app/app/components/scripts/tests/steps/`, `app/e2e/`,
`scripts/run-e2e.sh`, `scripts/file-types.tsv`
Needs: 4, 5

- [x] 6.1 Red: the help text of the mock and its two new commands
- [x] 6.2 Green: `serve` and `setup` wired in the program; the line "cannot run scripts yet" is gone
- [x] 6.3 Red: component "The sandbox dies during a script", "Two scripts at the same time", "The program was killed
      before", "A fetched file is not the known one" and "Preparing again"
- [x] 6.4 Green: make them pass
- [x] 6.5 Red: E2E "The first preparation", "A script before the preparation" and "There are no settings yet"; the shared
      folder and the test source of D16 in `scripts/run-e2e.sh`
- [x] 6.6 Green: make them pass
- [x] 6.7 Red: E2E "A script returns a short result", "A script has an error" and "A script never ends"
- [x] 6.8 Green: make them pass
- [x] 6.9 Red: E2E "A script tries the network", "A script looks for the key", "Nothing stays for the next script" and "Two
      scripts at the same time"
- [x] 6.10 Green: make them pass
- [x] 6.11 Red: E2E "The agent disconnects in the middle of a script", "The program was killed before" and "The program
      ends"
- [x] 6.12 Green: the one way to end of D14
- [x] 6.13 Commit the group

## 7. Documents and version

Files: `README.md`, `AGENTS.md`, `docs/decisions/ADR-002-test-dependency-licenses.md`,
`docs/decisions/ADR-003-sandbox-runtime.md`, `app/app/Cargo.toml`, `app/app/Cargo.lock`
Needs: 1, 2, 3, 4, 5, 6

- [x] 7.1 README: preparing, an example of the settings with GitHub in its read-only mode, connecting Claude Code
- [x] 7.2 AGENTS.md: what the program does now, the lifecycle stage (Prototype), the two components and the owner of the
      settings in § Layout, the fixed SDK file with generated signatures in § Parts, the E2E exception of D16
- [x] 7.3 ADR-003: the owner's yes of 2026-12-17 to downloading `libkrunfw`, in place of the open point, and to
      `yansi` under `proc-macro2-diagnostics` and to judging Apple Silicon only (D15). ADR-002: test
      libraries of `app/app` are not judged, and ADR-003's exceptions stand in `app/app/deny.toml`
- [x] 7.4 Run `kit version-bump first-script-path` (0.1.0)
- [x] 7.5 Commit the group

Manual checks by the user: none. The agent runs the acceptance check of design D17 before the merge.
