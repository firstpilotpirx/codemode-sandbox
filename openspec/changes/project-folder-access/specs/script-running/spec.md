## ADDED Requirements

### Requirement: Folders are ready when the script starts

A script SHALL find its allowed folders as they were on the Mac when the script started.

#### Scenario: A file changed just before

- **GIVEN** a named folder in which the user has just changed a file
- **WHEN** the agent runs a script that reads this file
- **THEN** the script sees the new content
