## ADDED Requirements

### Requirement: Ready rules for known services

The program SHALL offer for Gmail, Jira, GitHub, GitLab and Slack a ready list of functions that only read, for services that do not mark them. It SHALL be used only when the user adds the service by its name.

#### Scenario: A known service without marks

- **GIVEN** a known service whose functions carry no read-only mark
- **WHEN** the user adds it by its name
- **THEN** its reading functions can be called and its writing functions are refused

#### Scenario: A new function of a known service

- **GIVEN** a known service that has got a function the ready list does not know
- **WHEN** a script calls it
- **THEN** the call is refused until the user checks the source again and the service marks the function as read-only

#### Scenario: Allowing a known service to write

- **GIVEN** a known service added for reading only, and a rule that allows one writing function
- **WHEN** a script calls this function
- **THEN** the script gets an error that says the access at the service is still read-only and names the command that widens it
