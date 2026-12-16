## ADDED Requirements

### Requirement: Changing sources, rules and keys

The program SHALL offer commands to add, list, check and remove sources, to add, list and remove rules, and to store and remove keys. Every command SHALL have a text form for people and a JSON form for programs. A change SHALL keep the user's own comments in the settings.

#### Scenario: Adding and checking a source

- **GIVEN** a working source
- **WHEN** the user adds it and checks it
- **THEN** the program shows which functions it has and which of them a script may call now

#### Scenario: A source that does not work

- **GIVEN** a source whose program does not exist
- **WHEN** the user checks it
- **THEN** the program says what it tried to start and what went wrong, and the run counts as failed

#### Scenario: A comment in the settings

- **GIVEN** a settings file with comments of the user
- **WHEN** the user adds a rule by command
- **THEN** the comments are still there

#### Scenario: A rule for a function that does not exist

- **GIVEN** a connected source
- **WHEN** the user adds a rule for a misspelled function
- **THEN** the program refuses, offers the closest names and changes nothing

#### Scenario: Removing a source

- **GIVEN** a source with rules and a key
- **WHEN** the user removes it
- **THEN** its rules and its key are removed with it, and the program lists what it removed
