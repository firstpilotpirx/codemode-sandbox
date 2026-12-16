## ADDED Requirements

### Requirement: Remote sources

The program SHALL connect sources over Streamable HTTP and over the older HTTP with SSE. A script SHALL NOT notice which way a source is connected.

#### Scenario: The same script, three ways

- **GIVEN** one test source reachable as a local process, over Streamable HTTP and over HTTP with SSE
- **WHEN** a script calls the same function on each
- **THEN** the three answers are equal

#### Scenario: The way is found by itself

- **GIVEN** a remote source that speaks only the older way
- **WHEN** the user adds it by its address
- **THEN** the program finds the working way and the source can be called

#### Scenario: An address without encryption

- **GIVEN** a source address that starts with http and is not this Mac
- **WHEN** the user adds it
- **THEN** the program refuses and says why

#### Scenario: A remote source with a key

- **GIVEN** a remote source that wants a fixed key, and the stored key
- **WHEN** a script calls it
- **THEN** the source gets the key in the form its settings name, and the script gets the answer without seeing the key

### Requirement: Trouble with a remote source

A slow, broken or overloaded source SHALL give the script a clear error within the call's time limit. The program SHALL NOT repeat a call by itself when the source may already have carried it out.

#### Scenario: The source asks to slow down

- **GIVEN** a source that answers "too many requests" with a short waiting time
- **WHEN** a script calls it
- **THEN** the program waits that long once and then delivers the answer

#### Scenario: The connection breaks during a writing call

- **GIVEN** a source whose connection breaks after the call was sent
- **WHEN** a script calls a function that writes
- **THEN** the script gets an error that says the call may have been carried out, and the source got it once

#### Scenario: The session has ended

- **GIVEN** a source that has forgotten the session
- **WHEN** a script calls it
- **THEN** the program connects anew and the script gets its answer
