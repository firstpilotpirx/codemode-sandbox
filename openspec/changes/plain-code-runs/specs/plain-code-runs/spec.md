## ADDED Requirements

### Requirement: Running code without the SDK

The program SHALL run code in Go, Java, Rust, TypeScript, Python and Bash in a clean sandbox without access to any source, and SHALL return its output, or its error text when it does not build or run.

#### Scenario: A program in each language

- **GIVEN** a small program in each of the six languages
- **WHEN** the agent runs each of them
- **THEN** each returns its output as a success

#### Scenario: Code that does not compile

- **GIVEN** a Rust program with a type mistake
- **WHEN** the agent runs it
- **THEN** the agent gets a failure with the compiler's message and the line

#### Scenario: Plain code calls a source

- **GIVEN** a connected source
- **WHEN** the agent runs code without the SDK that tries to call it
- **THEN** the call is not possible and the source sees nothing

#### Scenario: A language that is not supported

- **GIVEN** the six languages
- **WHEN** the agent asks for C
- **THEN** the agent gets a refusal that lists the languages

#### Scenario: The first use of a language

- **GIVEN** a language whose tools are not on the Mac yet
- **WHEN** the agent runs code in it
- **THEN** the agent gets an answer within its waiting time that says the tools are being downloaded and to try again
- **AND** a later run works
