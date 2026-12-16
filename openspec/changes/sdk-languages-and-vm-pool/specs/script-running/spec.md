## ADDED Requirements

### Requirement: Three languages, one behavior

The program SHALL run scripts with the SDK in Python, TypeScript and Bash. The same task SHALL give the same result, the same errors and the same limits in each of them.

#### Scenario: The same task in each language

- **GIVEN** a connected source and one task written in Python, TypeScript and Bash
- **WHEN** the agent runs the three scripts
- **THEN** the three results are equal

#### Scenario: A refused call in each language

- **GIVEN** a call that the rules or the source refuse
- **WHEN** the agent runs a script in each language that makes this call and does not handle the error
- **THEN** each script is reported as failed with the same error text

#### Scenario: A failed call in the middle of a Bash pipeline

- **GIVEN** a Bash script that sends the answer of a failing call into a filter
- **WHEN** the agent runs the script
- **THEN** the script is reported as failed

#### Scenario: A type mistake in TypeScript

- **GIVEN** a TypeScript script that passes a text where a number is expected
- **WHEN** the agent runs the script
- **THEN** the source's own answer to the wrong value reaches the agent; there is no separate type check

#### Scenario: An unknown language

- **GIVEN** a running program
- **WHEN** the agent asks for a language the program does not offer
- **THEN** the agent gets a refusal that lists the languages
