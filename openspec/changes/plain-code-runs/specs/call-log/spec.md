## ADDED Requirements

### Requirement: Downloads and network checks are recorded

The log SHALL show every package download and every network check, also the refused ones.

#### Scenario: A run with packages

- **GIVEN** a run that downloaded two packages and was refused one address
- **WHEN** the user looks at this run in the log
- **THEN** the log shows the three requests with their outcome
