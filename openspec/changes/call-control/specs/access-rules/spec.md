## ADDED Requirements

### Requirement: Reading is allowed, writing needs a rule

Without a rule, the program SHALL let a script call a function that its source marks as read-only and SHALL refuse every other function, also one without a mark. A refused call SHALL NOT reach the source.

#### Scenario: A reading function without rules

- **GIVEN** a new source and no rules
- **WHEN** a script calls a function marked as read-only
- **THEN** the script gets the answer

#### Scenario: A writing function without rules

- **GIVEN** a new source and no rules
- **WHEN** a script calls a function that is not marked as read-only
- **THEN** the script gets an error that names the function and the command that would allow it
- **AND** the source never sees the call

#### Scenario: A source changes its mark later

- **GIVEN** a function that was not marked as read-only when the source was added
- **WHEN** the source starts to mark it as read-only
- **THEN** the function stays refused until the user checks the source again

#### Scenario: A function loses its mark

- **GIVEN** a function that was marked as read-only when the source was added
- **WHEN** the source stops marking it
- **THEN** the next call of it without a rule is refused

### Requirement: Rules of the user

A rule SHALL allow or deny one function or all functions of a source, and MAY hold only for given parameter values. A deny rule SHALL win over an allow rule. A rule with a value SHALL match only when the call holds exactly this value.

#### Scenario: Writing to one channel only

- **GIVEN** a rule that allows posting to the channel "team-news" only
- **WHEN** a script posts to "team-news"
- **THEN** the message is posted

#### Scenario: Writing to another channel

- **GIVEN** a rule that allows posting to the channel "team-news" only
- **WHEN** a script posts to "general"
- **THEN** the script gets an error that names the rule's condition
- **AND** nothing is posted

#### Scenario: The parameter is missing

- **GIVEN** a rule that allows posting to the channel "team-news" only
- **WHEN** a script posts without naming a channel
- **THEN** the call is refused

#### Scenario: Deny beats allow

- **GIVEN** a rule that allows all functions of a source and one that denies deleting
- **WHEN** a script deletes something in this source
- **THEN** the call is refused

#### Scenario: Reading can be denied too

- **GIVEN** a rule that denies a reading function
- **WHEN** a script calls it
- **THEN** the call is refused

#### Scenario: A rule changes between two scripts

- **GIVEN** a running program
- **WHEN** the user adds a rule that allows a function
- **THEN** the next script may call it, with no restart
