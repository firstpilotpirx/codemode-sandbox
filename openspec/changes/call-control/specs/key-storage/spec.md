## ADDED Requirements

### Requirement: Keys stay on the host

The program SHALL keep keys in the Mac's own key store and SHALL give a key only to the source it belongs to. A key SHALL NOT appear in the sandbox, the settings, the log, an error, the program's output or an answer to the agent.

#### Scenario: Storing a key

- **GIVEN** a source that needs a key
- **WHEN** the user stores the key by typing it at a hidden prompt
- **THEN** the source can be called
- **AND** the key is not shown and not in the settings

#### Scenario: A key as a command argument

- **GIVEN** a source that needs a key
- **WHEN** the user puts the key into the command line
- **THEN** the program refuses, says why and how to store it, and does not repeat the key

#### Scenario: A source sends the key back

- **GIVEN** a source whose answer contains its own key
- **WHEN** a script calls it and prints the answer
- **THEN** the script sees a placeholder in place of the key

#### Scenario: The key store is locked or refuses

- **GIVEN** a stored key that the Mac does not release
- **WHEN** a script calls the source
- **THEN** the script gets an error that says the key is not available and what the user can do

#### Scenario: Removing a key

- **GIVEN** a stored key
- **WHEN** the user removes it
- **THEN** the key is gone from the key store and calls to the source say that a key is missing
