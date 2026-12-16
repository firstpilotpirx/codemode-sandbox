## ADDED Requirements

### Requirement: Packages from known registries

Plain code SHALL be able to use packages of Maven Central, crates.io, the Go module proxy, npm and PyPI. The sandbox SHALL reach nothing else, and SHALL be able only to read from the registries.

#### Scenario: A package in each language

- **GIVEN** a program in each of Go, Java, Rust, TypeScript and Python that uses one outside package
- **WHEN** the agent runs it and names the package
- **THEN** each returns its output

#### Scenario: Another address

- **GIVEN** code that asks the package way for an address outside the five registries
- **WHEN** the agent runs it
- **THEN** the request is refused and nothing is sent to that address

#### Scenario: Sending something to a registry

- **GIVEN** code that tries to publish a package
- **WHEN** the agent runs it
- **THEN** the request is refused and the registry sees nothing

#### Scenario: A registry leads elsewhere

- **GIVEN** a registry that answers with a redirect to an unknown address
- **WHEN** code asks for a package
- **THEN** the redirect is not followed and the error names the address

#### Scenario: The second run

- **GIVEN** a program whose packages were downloaded before
- **WHEN** the agent runs it again without a connection to the internet
- **THEN** it runs

#### Scenario: A package that does not exist

- **GIVEN** a misspelled package name
- **WHEN** the agent runs the code
- **THEN** the agent gets a failure that names the package and the registry

### Requirement: Packages and private data do not mix

A run with packages SHALL have neither sources nor project folders, unless the user allowed the mix in the settings.

#### Scenario: Packages together with a folder

- **GIVEN** a named project folder and no permission to mix
- **WHEN** the agent runs code with a package that reads this folder
- **THEN** the folder is not there, and the answer says why and which setting changes it

#### Scenario: Packages together with the SDK

- **GIVEN** no permission to mix
- **WHEN** the agent asks for a script with the SDK and a package
- **THEN** the agent gets a refusal that says why and which setting changes it, and nothing runs
