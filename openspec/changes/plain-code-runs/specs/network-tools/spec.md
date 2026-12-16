## ADDED Requirements

### Requirement: Checking ports of allowed addresses

The program SHALL offer a function that tells which ports of an address are open, only for addresses and ports the user allowed. Without such a permission the function SHALL refuse every address.

#### Scenario: An allowed address

- **GIVEN** the user allowed one address with two ports
- **WHEN** a script checks this address
- **THEN** the script learns which of the two ports are open

#### Scenario: Another address

- **GIVEN** the user allowed one address
- **WHEN** a script checks another one
- **THEN** the check is refused and nothing is sent to that address

#### Scenario: A name that points elsewhere

- **GIVEN** an allowed name that now leads to an address inside the local network which the user did not allow
- **WHEN** a script checks the name
- **THEN** the check is refused
