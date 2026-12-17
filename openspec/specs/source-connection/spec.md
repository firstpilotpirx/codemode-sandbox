# source-connection Specification

## Purpose

How the program connects the MCP servers a user names in the settings, gives each its own key and passes the calls of a
script to them.

## Requirements

### Requirement: Connecting a local source

The program SHALL start each local source named in the settings as its own process, SHALL give it its key and SHALL
end it when the program ends. A source SHALL get only the key meant for it.

#### Scenario: A script calls a source

- **GIVEN** a source named in the settings
- **WHEN** a script calls one of its functions
- **THEN** the source gets the call with the script's parameters and the script gets the answer

#### Scenario: A source ends unexpectedly

- **GIVEN** a source whose process has died
- **WHEN** a script calls one of its functions
- **THEN** the source is started again once and the call is answered, or the script gets an error that names the source

#### Scenario: A source does not answer

- **GIVEN** a source that never answers
- **WHEN** a script calls one of its functions
- **THEN** the script gets an error that names the source and the waiting time, before the script's own time limit

#### Scenario: The program ends

- **GIVEN** a connected source
- **WHEN** the agent disconnects
- **THEN** the process of the source is gone

### Requirement: Settings

The program SHALL read its sources and limits from one settings file and SHALL name the file, the line and the problem
when it cannot use it. It SHALL start without sources and say how to add one.

#### Scenario: The settings hold a mistake

- **GIVEN** a settings file with an unknown entry
- **WHEN** the program starts
- **THEN** it stops with a message that names the file, the line and the unknown entry

#### Scenario: There are no settings yet

- **GIVEN** no settings file
- **WHEN** the agent searches for a function
- **THEN** the answer says that no source is connected and how to add one

#### Scenario: A key stands in the settings

- **GIVEN** a settings file that holds the value of a key
- **WHEN** the program starts
- **THEN** it stops with a message that says how to give a key instead, without repeating the value

#### Scenario: A mistake while the program runs

- **GIVEN** a running program
- **WHEN** the user makes a mistake in the settings and the agent runs a script
- **THEN** the agent gets a failure that names the file, the line and the problem
- **AND** after the mistake is corrected the next script runs
