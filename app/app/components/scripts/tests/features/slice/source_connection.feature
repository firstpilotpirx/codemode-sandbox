@source_connection @slice
Feature: Settings while the program runs

  Rule: Settings

    Scenario: A mistake while the program runs
      Given a running program
      When the user makes a mistake in the settings and the agent runs a script
      Then the agent gets a failure that names the file, the line and the problem
      And after the mistake is corrected the next script runs
