## ADDED Requirements

### Requirement: Every call is recorded

The program SHALL record every script and every call it made or was refused: time, script, function, parameters, outcome, error text and duration. Keys SHALL be cut out. Answers of the sources SHALL NOT be recorded.

#### Scenario: A script with three calls

- **GIVEN** a script that makes two allowed calls and one refused call
- **WHEN** the user looks at this script in the log
- **THEN** the log shows the three calls in order with their outcome and duration
- **AND** it shows no answer of a source

#### Scenario: The log cannot be written

- **GIVEN** a full disk
- **WHEN** a script calls a function
- **THEN** the call is refused with an error that says the log cannot be written

#### Scenario: The log reaches its size limit

- **GIVEN** a log at its size limit
- **WHEN** a script makes a call
- **THEN** the call is recorded
- **AND** the oldest entries are gone and the log is within its limit
