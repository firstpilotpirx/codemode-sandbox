## Why

A working program is not yet useful to others: an agent must know how to write scripts for it, a person must be able to set it up without reading the code, and the promised gain must be a number anyone can check. Success criteria from the planning notes: measurable gain in tokens and time, documentation with ready recipes, clear errors, and work with any agent, not only Claude.

## What Changes

- **Skill 1, writing scripts**: teaches the agent when one script beats single tool calls, how to find functions, how to write scripts in the three SDK languages, how to read an error and fix the script, and how to run plain code.
- **Skill 2, setup through the agent**: connects an MCP server, changes rules, folders and exclusions by the program's own commands. It shows the user each widening of access before doing it, and never asks for a key in the chat.
- Both skills are in the open `SKILL.md` format and come with the program.
- **Documentation**: first script in 5 minutes, settings, rules, the security model with its limits said openly, all commands, common errors.
- **Recipes**: "Jira summary" and "sorting mail", each a script with the rules it needs.
- **Measurements**: the same tasks done by single tool calls and by one script; tokens, steps and time; a command that repeats the measurement.
- **Comparison** with pctx, UTCP code-mode and mcp-server-code-execution-mode, with facts and dates, and a fair "when not to use this": Anthropic's API already has programmatic tool calling, and Claude Code, Cloudflare or Docker may build this in. Credit to the [Cloudflare](https://blog.cloudflare.com/code-mode/) and [Anthropic](https://www.anthropic.com/engineering/code-execution-with-mcp) articles that described the idea.
- README: from "early" to the real state, with the numbers and the install command.

Current stage: MVP. Target stage: Beta.
Scope: two skills, documentation, recipes, measurements, comparison.
Acceptance bar: a person who never saw the project installs it and runs a first script within 5 minutes by the documentation alone; Claude Code and one other agent solve both recipes with skill 1 and repair a script that fails at first; the measurement runs by one command and the README's numbers come from it; each claim about another project has a date and a link.
Out of scope: a website, posts and announcements, a GUI, version 1.0.
Interface: CLI/TUI (installing the skills, the measurement command); the documentation pages.

Read first: [the settled decisions, facts and traps for the design](assets/design-notes.md). The specs are written; the `design` stage starts from these notes.

## Capabilities

### New Capabilities

- `agent-skills`: the two skills and how they are installed.
- `gain-measurement`: the repeatable comparison of single calls with one script.

## Impact

- New: `skills/`, the documentation, recipes, the measurement. Edited: `README.md`, the install step, to include the skills.

## Open points

- **Needs the owner:** a yes to the cost of the measurement before it runs, and which second agent to check with (Codex by default).

Settled in the design notes: what each skill must say, made-up data for the measurement, Markdown documentation in the repository, what the security page must admit.

## Kept apart

- `project-foundation`: the first, short README and the license.
- `one-command-install`: the install itself; this change adds the skills to it.
- `project-folder-access`: builds the folders and exclusions that this change only describes.
- `plain-code-runs`: builds the plain code runs that this change only describes.
- `remote-sources`: builds the sources that the recipes use.

## Release

SemVer: MINOR — new capabilities.
Target version: 0.8.0. Changes may land in another order: if `main` already has this version or a later one when the run starts, take the next MINOR and correct this line first.
