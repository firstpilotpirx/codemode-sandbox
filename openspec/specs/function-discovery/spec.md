# function-discovery Specification

## Purpose

How the agent finds the functions of the connected sources by words, and reads how to call the few it needs, without
loading the whole set into its context.

## Requirements

### Requirement: Finding functions

The program SHALL let the agent search the functions of all connected sources by words and SHALL answer with names and
one-line descriptions only, best match first, at most 20.

#### Scenario: The agent searches by words

- **GIVEN** a GitHub source with 40 functions
- **WHEN** the agent searches for "issue search"
- **THEN** the function that searches issues is among the first three
- **AND** the answer holds names and one-line descriptions, no parameters

#### Scenario: Nothing matches

- **GIVEN** a connected source
- **WHEN** the agent searches for words that match nothing
- **THEN** the answer says so and names the connected sources

#### Scenario: A source is not available

- **GIVEN** two sources, one of which cannot start
- **WHEN** the agent searches for a function
- **THEN** the functions of the working source are found
- **AND** the answer names the source that is missing and why

### Requirement: Reading descriptions

The program SHALL show the full description of the functions the agent names: how to call them in the script's
language, each parameter with type, meaning and whether it is required, and the shape of the answer when the source
states it.

#### Scenario: The agent reads two functions

- **GIVEN** a connected source
- **WHEN** the agent asks for the description of two functions
- **THEN** the answer describes these two and no other function

#### Scenario: The agent names a function that does not exist

- **GIVEN** a connected source
- **WHEN** the agent asks for the description of a misspelled function
- **THEN** the answer says it does not exist and offers the closest names

#### Scenario: A function has parameters the program cannot express

- **GIVEN** a source with a function whose parameter description refers to itself
- **WHEN** the agent asks for its description
- **THEN** the function is described, with the difficult part shown as any value
- **AND** all other functions of the source stay usable
