## ADDED Requirements

### Requirement: Descriptions in the script's language

The program SHALL describe a function in the form of the language the agent asks for.

#### Scenario: The same function in three forms

- **GIVEN** a connected source
- **WHEN** the agent asks for the description of one function for TypeScript, then for Bash
- **THEN** the first answer shows a typed call
- **AND** the second shows a command with its JSON
