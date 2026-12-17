@source_connection @slice
Feature: Settings of sources

  Rule: Settings

    Scenario: The settings hold a mistake
      Given a settings file with an unknown entry
      When the program starts
      Then it stops with a message that names the file, the line and the unknown entry

    Scenario: A key stands in the settings
      Given a settings file that holds the value of a key
      When the program starts
      Then it stops with a message that says how to give a key instead
      And the message does not repeat the value
