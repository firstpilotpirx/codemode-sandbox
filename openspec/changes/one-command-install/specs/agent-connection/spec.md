## ADDED Requirements

### Requirement: Connecting an agent

The program SHALL connect itself to Claude Code, Cursor or Codex by one command, and SHALL show the lines to add by hand for any other agent. It SHALL NOT change other entries of the agent's settings.

#### Scenario: Claude Code is installed

- **GIVEN** Claude Code with other servers in its settings
- **WHEN** the user connects it
- **THEN** Claude Code lists the program
- **AND** the other servers are unchanged

#### Scenario: The agent is not installed

- **GIVEN** no Cursor on the Mac
- **WHEN** the user connects Cursor
- **THEN** the program says that Cursor was not found and shows the lines to add

#### Scenario: It is already connected

- **GIVEN** a connected agent
- **WHEN** the user connects it again
- **THEN** nothing is doubled and the program says it was already connected

#### Scenario: The agent's settings cannot be read

- **GIVEN** a settings file of the agent with a mistake in it
- **WHEN** the user connects the agent
- **THEN** the program changes nothing, names the mistake and shows the lines to add
