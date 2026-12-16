# Design notes

Settled on 2026-12-16 from the owner's notes and the sources named here. The `design` stage writes `design.md` from this file: it keeps every decision and every trap, adds the interface mock and may add detail. Where the decision record of `sandbox-probes` or the merged code says otherwise, that wins: change the design first, then code.

## Decisions

**D1. Skills** in `skills/codemode-scripts/SKILL.md` and `skills/codemode-setup/SKILL.md`, each under 200 lines, built into the program and written by `codemode-sandbox skills install claude|codex|cursor|--path <folder>`. A marker with a hash in the file tells whether the user changed it. The program keeps the folders it wrote to in `state/`; `setup`, which every update runs, renews unchanged skills there, and `uninstall` removes them. Commands in the text are tested: a test reads every command from the skills and the documentation and runs it with `--help`.

**D2. What the script skill must say**: when a script pays off (three calls and more, or a large answer of which little is needed) and when not; search, describe, write, run; print only the result; handle an error per item; first look at one item's shape, then loop; what each failure message means; plain code and packages. One full example per SDK language.

**D3. What the setup skill must say**: read the state first (`source list --json`, `rule list --json`); one change at a time; the narrowest rule that does the job; keys only through the hidden prompt, which the user runs in a terminal; never edit the settings file directly. It also tells the limit: an agent with a shell could change the rules by itself, so the yes of the user matters.

**D4. Documentation** as Markdown in `docs/`: start in 5 minutes, sources, rules, folders, scripts, plain code, commands, security, problems. The security page names what is protected, from whom, and what is not: an agent with a shell on the Mac; an allowed writing function used wrongly; a source that lies about its marks; a hole in the VM layer; package names as a way out.

**D5. Recipes**: "Jira summary" (reads only) and "sorting mail" (reads, then labels; needs a rule for the label function only, and the wider Gmail access of `remote-sources` D10). Each: the request to the agent, the rules, an example script, what the result looks like, with made-up data.

**D6. Measurement** in its own folder outside the product, with the test server of `first-script-path` serving made-up data: summary over 200 issues, joining issues with mails, a search over project files. Each task has a known right answer. Five runs per way, the middle value and the range. Runner: a small Rust program that calls the Claude API with one named model and the key from the environment. Both ways get the same system prompt and the same sources; the single-call way gets all tool descriptions, as an agent would. Tokens are the usage numbers of the API, one step is one model request. The test server gets new functions for made-up issues and mails. The report names model, date and versions. It is started by hand only, since it costs money: it is not part of `just check`, and the owner says yes to the cost first.

**D7. Comparison.** Facts read on 2026-12-16, to be read again before writing:

| Project | Facts |
| --- | --- |
| [pctx](https://github.com/portofcontext/pctx) | Rust, MIT, v1.0.0 of 2026-11-02, 293 stars; TypeScript in a Deno isolate; stdio and HTTP sources; tokens and headers, also from the Keychain; no OAuth, no rules per call; limit 120 s, can be changed |
| [UTCP code-mode](https://github.com/universal-tool-calling-protocol/code-mode) | MPL-2.0, 1,781 stars, last change 2026-08-25 |
| [mcp-server-code-execution-mode](https://github.com/elusznik/mcp-server-code-execution-mode) | GPL-3.0, 346 stars, last change 2025-12-05 |

Write what each does well too. Only claims with a link and a date; no open security report as an argument unless it was tried on the current version.

**D8. README** in this order: one sentence, the numbers with a link to the measurement, install, a 10-line example, how it is isolated, what it does not protect from, comparison, license.

## Traps

- No real names, mails, issues or company names in any example, picture or test data.
- The numbers in the README come from the report file only. If the gain is small or a task is worse with a script, the README says so.
- "First script within 5 minutes by the documentation alone" is checked with a fresh agent session that gets nothing but the README.

## Test levels

Unit tests of the classes under `core/` come on top of these.

| Capability | Scenario | Level |
| --- | --- | --- |
| `agent-skills` | A task over many items | manual run by the agent, recorded |
| `agent-skills` | A script that fails at first | manual run by the agent, recorded |
| `agent-skills` | One single call | manual run by the agent, recorded |
| `agent-skills` | Adding a service | manual run by the agent, recorded |
| `agent-skills` | Allowing to write | manual run by the agent, recorded |
| `agent-skills` | The user sends a key in the chat | manual run by the agent, recorded |
| `agent-skills` | Installing for Claude Code | E2E |
| `agent-skills` | A skill the user has changed | slice |
| `gain-measurement` | Running the measurement | manual run |
| `gain-measurement` | Data without a model | E2E |
| `gain-measurement` | A wrong answer | slice |
| `agent-skills` | The examples of the skill work | E2E |
| `agent-skills` | The commands of the skill exist | E2E |
| `agent-skills` | An update renews the skills | E2E |
