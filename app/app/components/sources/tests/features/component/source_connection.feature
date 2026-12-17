@source_connection @component
Feature: Connection of sources

  Rule: Connecting a local source

    Scenario: A script calls a source
      Given a source named in the settings
      When a script calls one of its functions
      Then the source gets the call with the script's parameters and the script gets the answer

    Scenario: A source ends unexpectedly
      Given a source whose process has died
      When a script calls one of its functions
      Then the source is started again and the call is answered

    Scenario: A source does not answer
      Given a source that never answers
      When a script calls one of its functions
      Then the script gets an error that names the source and the waiting time
      And the error comes before the script's own time limit
