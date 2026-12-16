## ADDED Requirements

### Requirement: A measurement anyone can repeat

The program's repository SHALL hold a measurement that does the same tasks by single calls and by one script, on made-up data without an account, and reports tokens, steps and time.

#### Scenario: Running the measurement

- **GIVEN** the repository and a key for a model
- **WHEN** somebody runs the measurement
- **THEN** it prints for each task and each way the tokens, the steps, the time and whether the answer was right

#### Scenario: Data without a model

- **GIVEN** the repository and no key
- **WHEN** somebody runs the measurement in its dry form
- **THEN** it prints the size of what would enter the context in both ways

#### Scenario: A wrong answer

- **GIVEN** a task that one way has answered wrongly
- **WHEN** the report is made
- **THEN** the report shows it as wrong and does not count it as a gain
