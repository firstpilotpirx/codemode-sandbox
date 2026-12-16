## ADDED Requirements

### Requirement: Installing with one command

The program SHALL be installed by one command, without administrator rights and without a dialog of macOS, and the first script SHALL run right after.

#### Scenario: A fresh Mac account

- **GIVEN** a Mac with Apple Silicon and an account that never had the program
- **WHEN** the user runs the install command
- **THEN** the program is installed and has run a test script in a sandbox
- **AND** the output names the next step: connecting an agent

#### Scenario: The place is not on the search path

- **GIVEN** the folder of the program is not on the user's search path
- **WHEN** the user runs the install command
- **THEN** the output shows the one line to add and to which file, and changes no shell file by itself

#### Scenario: An unsupported computer

- **GIVEN** an Intel Mac or a Linux computer
- **WHEN** the user runs the install command
- **THEN** it says that only Macs with Apple Silicon are supported, and changes nothing

### Requirement: Safe downloads

The installer SHALL compare every downloaded file with its known hash before it uses the file, and a failure SHALL leave what was installed before as it was.

#### Scenario: A changed file

- **GIVEN** a download that differs from the published one
- **WHEN** the user runs the install command
- **THEN** it stops with a message that names the file, and the installed version still works

#### Scenario: The connection breaks

- **GIVEN** a working installed version
- **WHEN** the connection breaks during an update
- **THEN** the installed version still works, and no half file is left

### Requirement: Updating and removing

Running the install command again SHALL bring the newest version and keep settings, keys and log. The program SHALL have a command that removes it and says what stays.

#### Scenario: An update

- **GIVEN** an installed older version with settings, a key and a log
- **WHEN** the user runs the install command again
- **THEN** the new version runs with the same settings, key and log

#### Scenario: An update while an agent is connected

- **GIVEN** a connected agent
- **WHEN** the user updates the program
- **THEN** the running program goes on working until the agent disconnects

#### Scenario: Removing

- **GIVEN** an installed program
- **WHEN** the user removes it
- **THEN** the program, its sandboxes and its images are gone
- **AND** settings, keys and log stay and the output says where, and how to remove them too

#### Scenario: Removing everything

- **GIVEN** an installed program with keys
- **WHEN** the user removes it with all data
- **THEN** nothing of it is left, the keys in the key store included

#### Scenario: Removing while an agent is connected

- **GIVEN** a connected agent
- **WHEN** the user removes the program
- **THEN** the program refuses, names what is still running, and removes nothing

#### Scenario: The agents forget the program

- **GIVEN** Claude Code and Cursor connected to the program, each with another server too
- **WHEN** the user removes the program
- **THEN** both no longer list the program, and their other servers are unchanged
