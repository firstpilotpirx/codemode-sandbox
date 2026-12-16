## ADDED Requirements

### Requirement: Signing in with the browser

The program SHALL sign the user in to a source in the browser, keep the sign-in in the Mac's key store and renew it without the user.

#### Scenario: First sign-in

- **GIVEN** a source that asks for a sign-in
- **WHEN** the user signs in by command and agrees in the browser
- **THEN** the browser page says that it is done
- **AND** the source can be called

#### Scenario: The user declines

- **GIVEN** a source that asks for a sign-in
- **WHEN** the user declines in the browser
- **THEN** the command ends with a message that says so, and nothing is stored

#### Scenario: Nobody answers

- **GIVEN** an open sign-in page
- **WHEN** 5 minutes pass
- **THEN** the command ends and says that the sign-in was not finished

#### Scenario: Renewal during work

- **GIVEN** a sign-in that runs out in the middle of a script
- **WHEN** the script makes its next call
- **THEN** the call is answered, without the user

#### Scenario: Two programs renew at once

- **GIVEN** two running programs with the same sign-in, which has run out
- **WHEN** both make a call
- **THEN** both calls are answered and the sign-in stays valid

#### Scenario: The sign-in has ended for good

- **GIVEN** a sign-in that the service has withdrawn
- **WHEN** a script calls the source
- **THEN** the error says that the user must sign in again and shows the command

#### Scenario: A source that needs the user's own app

- **GIVEN** a service that does not accept unknown programs
- **WHEN** the user signs in without naming an app
- **THEN** the program says that this service needs an own app, and names the guide
