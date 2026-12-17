# script-running Specification

## Purpose

How a script the agent sends runs in its own sandbox without a network or keys, what the agent gets back, and how a Mac
is prepared for it.

## Requirements

### Requirement: One script, one result

The program SHALL run a script that the agent sends and SHALL return what the script printed to its standard output as the one result; the program MAY add short notes of its own, kept apart from it. Nothing a source answered SHALL reach the agent unless the script printed it.

#### Scenario: A script returns a short result

- **GIVEN** the GitHub source is connected
- **AND** a script that reads 30 issues in a loop and prints only how many are open
- **WHEN** the agent runs the script
- **THEN** the agent gets that number as a success
- **AND** the issues themselves are not in the answer

#### Scenario: A script prints nothing

- **GIVEN** a script that ends well and prints nothing
- **WHEN** the agent runs the script
- **THEN** the agent gets a success that says the script printed nothing

#### Scenario: A very long result is cut

- **GIVEN** a script that prints more than the result limit
- **WHEN** the agent runs the script
- **THEN** the agent gets the beginning of the result up to the limit
- **AND** the answer says that it was cut, how long the whole result was, and to print less

### Requirement: A failed script is a failure

The program SHALL report a script as failed whenever it did not end by itself with a success code: an error in the script, a stop by the time limit, a lost sandbox. It SHALL NOT report a failed script as a success, even when the script printed something before.

#### Scenario: A script has an error

- **GIVEN** a script whose third line fails
- **WHEN** the agent runs the script
- **THEN** the agent gets a failure
- **AND** the message holds the error text, the line number and what the script had printed

#### Scenario: A source refuses a call and the script does not handle it

- **GIVEN** a source that answers a call with an error
- **WHEN** the agent runs a script that makes this call
- **THEN** the agent gets a failure
- **AND** the message holds the source's own error text and the name of the function

#### Scenario: A script handles a source error

- **GIVEN** a source that answers one of three calls with an error
- **WHEN** the agent runs a script that catches the error and prints the other two answers
- **THEN** the agent gets a success with the two answers

#### Scenario: The sandbox dies during a script

- **GIVEN** a script is running
- **WHEN** its sandbox stops unexpectedly
- **THEN** the agent gets a failure that says the sandbox was lost, not the script's fault
- **AND** the next script runs normally

### Requirement: Time limit

The program SHALL stop a script that runs longer than its time limit. The limit of a script with the SDK SHALL be 120 seconds unless the settings or the agent's request set another one; the agent's request SHALL NOT exceed the maximum in the settings.

#### Scenario: A script never ends

- **GIVEN** the time limit is 2 seconds
- **AND** a script that loops forever
- **WHEN** the agent runs the script
- **THEN** the agent gets a failure that names the limit within 5 seconds
- **AND** the sandbox of the script is gone

#### Scenario: The agent asks for more time than allowed

- **GIVEN** the settings allow at most 10 minutes
- **WHEN** the agent runs a script with a limit of one hour
- **THEN** the agent gets a refusal that names the maximum, and the script does not start

### Requirement: Isolation

A script SHALL have no network and SHALL see neither keys nor any file of the Mac that the user did not allow. Each script SHALL get a fresh sandbox that is deleted afterwards.

#### Scenario: A script tries the network

- **GIVEN** a script that opens a connection to an internet address
- **WHEN** the agent runs the script
- **THEN** the connection fails inside the script

#### Scenario: A script looks for the key

- **GIVEN** the GitHub source uses a known test key
- **WHEN** the agent runs a script that searches its environment, its files and its processes for this key
- **THEN** the script finds nothing

#### Scenario: Nothing stays for the next script

- **GIVEN** a script has written a file in its sandbox
- **WHEN** the agent runs a second script that looks for this file
- **THEN** the file is not there

#### Scenario: Two scripts at the same time

- **GIVEN** two scripts that each take some seconds
- **WHEN** the agent runs both at once
- **THEN** both end with their own result
- **AND** neither sees the other's files

### Requirement: No leftovers

The program SHALL leave no sandbox behind: not after a success, a failure or a time limit, and not after its own end. At start it SHALL remove sandboxes left by a program that was killed, and SHALL NOT touch those of another running program.

#### Scenario: The agent disconnects in the middle of a script

- **GIVEN** a script is running
- **WHEN** the agent closes the connection
- **THEN** the program ends
- **AND** no sandbox of it is left

#### Scenario: The program was killed before

- **GIVEN** an earlier program was killed and left a sandbox, and another program is running a script
- **WHEN** a new program starts
- **THEN** the left sandbox is removed
- **AND** the script of the other program goes on

### Requirement: Getting ready to run

The program SHALL fetch what it needs to run scripts by one command, SHALL use a fetched file only when its hash is the known one, and SHALL NOT fetch anything while a script waits.

#### Scenario: The first preparation

- **GIVEN** a Mac without the files the program needs
- **WHEN** the user runs the preparation command
- **THEN** it ends well and a script can run

#### Scenario: A fetched file is not the known one

- **GIVEN** a server that delivers a changed file
- **WHEN** the user runs the preparation command
- **THEN** it fails with a message that names the file, and the file is not used

#### Scenario: Preparing again

- **GIVEN** everything is already there
- **WHEN** the user runs the preparation command again
- **THEN** it ends well and fetches nothing

#### Scenario: A script before the preparation

- **GIVEN** a Mac without the files the program needs
- **WHEN** the agent runs a script
- **THEN** the agent gets a failure that names the preparation command, and nothing is fetched
