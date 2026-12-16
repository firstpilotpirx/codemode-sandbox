# Proof that every stage of the gate can fail

On 2026-12-17 one breach per stage was planted in a scratch clone of the branch, the stage was run as `scripts/qa.sh` runs it, and the breach was removed. Before planting, every stage passed but two: `toml` (the layout of `app/e2e/deny.toml`, used as its proof below) and `architecture rules` (the hooks are not installed yet).

`program` stands for `app/app/apps/codemode-sandbox`.

| Stage | Breach | Failing line |
| --- | --- | --- |
| format check | a badly spaced function in `program/src/main.rs` | ``error: recipe `format` failed``, with the diff `-fn  planted( ) {}` |
| secrets | a made-up AWS key in a new file | `RuleID: aws-access-token`, `leaks found: 1` |
| secrets-history | a made-up database password, committed and removed in the next commit | `Detector Type: Postgres`, `unverified_secrets: 1` |
| file-types | a tracked file `planted.xyz` | `[R-155] no validator for ".xyz" (first seen: planted.xyz)` |
| editorconfig | a tab and a trailing space in a YAML file | `1: trailing whitespace`, `2: wrong indent style found (tabs instead of spaces)` |
| lint | `unwrap()` in `program/src/cli.rs` | ``error: used `unwrap()` on a `Result` value`` |
| typecheck | a function that returns text as a number | `error[E0308]: mismatched types` |
| doc | a doc link to a type that does not exist | ``error: unresolved link to `NoSuchThing` `` |
| complexity | an empty source file | `[R-141] program/src/planted.rs: the analyzer cannot read it` |
| machete | an unused dependency in the program's `Cargo.toml` | `cargo-machete found the following unused dependencies in app/app: … anyhow` |
| unsafe-count | an `unsafe` block in `program/src/cli.rs` | `[R-144] codemode-sandbox rose from 0 to 1 unsafe use(s)` |
| semver | a library crate tagged as released, then one public function removed | `failure function_missing: pub fn removed or renamed` |
| modules | two modules that import each other's function | `[R-148] module cycle in codemode-sandbox: … left … right` |
| typos | a misspelled "the" in `README.md` | a finding at the planted line of `./README.md` |
| recipes | an unquoted variable in a script | `SC2086 (info): Double quote to prevent globbing and word splitting` |
| dup | the same 14-line function in two files | `jscpd found too many duplicates (4.0%) over threshold (0.0%)` |
| magic | a bare number in a multiplication | ``error[no-magic-numbers]: magic number: name it as a `const` (R-082)`` |
| ast-grep | a parameter of type `&dyn Any` | `error[no-dyn-any]: dyn Any or a downcast hides the type` |
| toml | inline arrays in `app/e2e/deny.toml` (real, not planted); unsorted dependencies | `taplo: the file is not properly formatted`; `error: Dependencies for codemode-sandbox are not sorted` |
| sql-types | a `double precision` column in a migration under `app/app/components/` | `[R-161] …/V1__planted.sql:1: double precision column without "-- WHY:"` |
| api | in an OpenAPI file: a path removed since the base; two operations with one id | `[R-171] openapi.yaml: breaking change against the base … api-path-removed-without-deprecation`; `[R-171] openapi.yaml: Spectral findings … operation-operationId-unique` |
| migrations | an edited migration that was applied before | `[R-172] …/V1__planted.sql: an applied migration was edited`; on a planted `DROP TABLE`: `[R-172] squawk: dangerous Postgres operation … ban-drop-table`, `[R-172] sqlfluff findings` |
| infra | a compose file with an unknown key | `[R-174] compose.yaml: invalid compose file` |
| docs | a link to a missing page in `README.md` | `[R-174] lychee: broken link` |
| deny | the license of the program set to one outside the list | `error[rejected]: failed to satisfy license requirements` |
| architecture rules | a test inside `program/src/main.rs` and a file `program/src/PlantedName.rs` | `[R-072] Forbidden #[test] in production source: apps/codemode-sandbox/src/main.rs`; `[FAIL] R-052: Rust source basename must be snake_case.rs`; `[R-071] Missing sibling unit test file` |
| unit tests | a wrong expected command list in `program/src/cli_test.rs` | `FAIL … cli::cli_test::lists_the_version_and_help_commands` |
| ignored tests | an ignored test that fails | `FAIL … cli::cli_test::planted` |
| miri | a test that reads past the end of a vector | `error: Undefined Behavior: memory access failed` |
| e2e tests | the `version` command prints `9.9.9` | `printed "codemode-sandbox 9.9.9", expected version 0.0.0` |
| build | code that does not compile in a release build only | `error: planted`, `error: could not compile` |
| coverage | a 40-line function that no test runs | `TOTAL … 50.00%` of lines, ``error: recipe `coverage` failed`` |

The architecture breach sits under `app/app/apps/`, so those checks read the nested workspace and do not pass on nothing. Each `scripts/check-*.sh` also has its own violation and clean tree in `tests/gate_fixtures/`.

## Limits

- `api` and the SQL linters of `migrations`: the repository has no API description and no SQL, so their tools are not installed on this Mac; the proof used them from a scratch folder. AsyncAPI and `.proto` files were not planted: no change plans any. The first such file makes the stage demand its tool.
- `modules`: the tool sees imports (`use`) and signatures. A cycle made only by full paths inside function bodies, or only by constants, passes.
- `semver`: on version 0.0.x every change counts as allowed, so the stage judges only from 0.1.0 on; the breach was planted on 0.1.0. It also fails when the variable `GIT_CEILING_DIRECTORIES` names a folder outside the repository's path.
