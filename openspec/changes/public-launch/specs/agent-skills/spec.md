## ADDED Requirements

### Requirement: The skill for writing scripts

The program SHALL bring a skill with which an agent solves a task over several sources by one script, and repairs a script that failed.

#### Scenario: A task over many items

- **GIVEN** an agent with the skill and a connected source
- **WHEN** the user asks for a summary over 50 items
- **THEN** the agent uses one script, not 50 calls
- **AND** the summary is right

#### Scenario: A script that fails at first

- **GIVEN** an agent with the skill and a function whose answer looks different from what one expects
- **WHEN** the user asks for a task that needs this function
- **THEN** the agent reads the error, changes the script and solves the task

#### Scenario: One single call

- **GIVEN** an agent with the skill
- **WHEN** the user asks for one thing that one small call answers
- **THEN** the agent does not write a needless loop or a second script

#### Scenario: The examples of the skill work

- **GIVEN** the test source
- **WHEN** each example script of the skill is run
- **THEN** each ends well with the result the skill states

### Requirement: The skill for the setup

The program SHALL bring a skill with which an agent sets the program up for the user. It SHALL show the user every widening of access and wait for a yes, and SHALL NOT take a key in the chat.

#### Scenario: Adding a service

- **GIVEN** an agent with the skill
- **WHEN** the user asks to connect a service
- **THEN** the agent adds and checks it
- **AND** it asks the user to type the key or to sign in themselves

#### Scenario: Allowing to write

- **GIVEN** an agent with the skill
- **WHEN** the user asks that scripts may post to one channel
- **THEN** the agent shows the exact rule, waits for a yes and adds no wider rule

#### Scenario: The user sends a key in the chat

- **GIVEN** an agent with the skill
- **WHEN** the user writes a key into the chat
- **THEN** the agent does not use it, and says how to store a key and to replace this one

#### Scenario: The commands of the skill exist

- **GIVEN** the installed program
- **WHEN** each command the setup skill names is asked for its help
- **THEN** each is known, and none of them takes a key as an argument

### Requirement: Installing the skills

The program SHALL install its skills for an agent by one command, SHALL renew them with an update and SHALL NOT overwrite a skill the user changed.

#### Scenario: Installing for Claude Code

- **GIVEN** Claude Code without the skills
- **WHEN** the user installs the skills
- **THEN** Claude Code finds both

#### Scenario: A skill the user has changed

- **GIVEN** an installed skill with changes of the user
- **WHEN** the user installs the skills again
- **THEN** the changed file stays, and the program says so and how to replace it

#### Scenario: An update renews the skills

- **GIVEN** an older version with installed skills the user has not changed
- **WHEN** the user updates the program
- **THEN** the skills are those of the new version
