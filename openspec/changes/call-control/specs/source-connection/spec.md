## ADDED Requirements

### Requirement: A change of a key takes effect at once

The program SHALL use a new or removed key for the next call, without a restart of the program.

#### Scenario: The key is replaced while the source runs

- **GIVEN** a running program and a source that has started with its old key
- **WHEN** the user stores a new key
- **THEN** the next call of a script uses the new key

#### Scenario: The key is removed while the source runs

- **GIVEN** a running program and a source that has started with its key
- **WHEN** the user removes the key
- **THEN** the next call of a script is refused and says that the key is missing
