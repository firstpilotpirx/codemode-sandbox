# program-info Specification

## Purpose

What the program tells about itself on the command line: its version, its list of commands and its
answer to a command it does not know.

## Requirements

### Requirement: Version and help

The program SHALL tell its version and list its commands, and SHALL refuse an unknown command
with a message on the error stream and a non-zero exit code.

#### Scenario: The user asks for the version

- **GIVEN** the program is built
- **WHEN** the user asks for its version
- **THEN** the program prints its name and the version of the release it was built from

#### Scenario: The user types an unknown command

- **GIVEN** the program is built
- **WHEN** the user runs a command that does not exist
- **THEN** the program says that the command is unknown and how to see the list
- **AND** the run counts as failed
