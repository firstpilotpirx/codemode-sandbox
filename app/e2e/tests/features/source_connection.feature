@source_connection @e2e
Feature: Sources of the built program

  Rule: Connecting a local source

    Scenario: The program ends
      Given a connected source
      When the agent disconnects
      Then the process of the source is gone

  Rule: Settings

    Scenario: There are no settings yet
      Given no settings file
      When the agent searches for a function
      Then the answer says that no source is connected and how to add one
