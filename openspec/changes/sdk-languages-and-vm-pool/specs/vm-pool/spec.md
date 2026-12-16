## ADDED Requirements

### Requirement: Waiting sandboxes

The program SHALL keep the number of clean sandboxes the settings name ready for the next script, 1 unless set otherwise. A sandbox SHALL run one script only. With the number 0 each script SHALL start its own.

#### Scenario: A script finds a waiting sandbox

- **GIVEN** one sandbox is waiting
- **WHEN** the agent runs a script
- **THEN** the script starts without the start time of a sandbox
- **AND** a new sandbox gets ready in the background

#### Scenario: More scripts than waiting sandboxes

- **GIVEN** one sandbox is waiting
- **WHEN** the agent runs three scripts at once
- **THEN** all three run, two of them after the start of their own sandbox

#### Scenario: A waiting sandbox has died

- **GIVEN** a waiting sandbox that no longer answers
- **WHEN** the agent runs a script
- **THEN** the script runs in another sandbox and the agent sees no error

#### Scenario: The settings or a source changed

- **GIVEN** a sandbox that has waited since before the change
- **WHEN** the agent runs a script
- **THEN** the script runs with the new settings

### Requirement: No cost while nobody works

The program SHALL start no sandbox before the agent uses it the first time and SHALL remove waiting sandboxes after 10 minutes without a script.

#### Scenario: The agent only connects

- **GIVEN** a new program
- **WHEN** the agent connects and does nothing
- **THEN** no sandbox is started

#### Scenario: A long pause

- **GIVEN** one sandbox is waiting
- **WHEN** 10 minutes pass without a script
- **THEN** the waiting sandbox is removed, and the next script still runs

### Requirement: Steady over many scripts

The program SHALL run many scripts one after another and at the same time without growing in memory or in the number of sandboxes.

#### Scenario: Two hundred scripts

- **GIVEN** the program is running
- **WHEN** the agent runs 200 scripts, up to 5 at a time
- **THEN** all results are right
- **AND** afterwards there are only the waiting sandboxes, and the program's memory is close to what it was after the first 20

#### Scenario: Too many at once

- **GIVEN** the limit of scripts at the same time is reached
- **WHEN** the agent runs one more
- **THEN** it waits for a free place, and its waiting does not count as its run time
