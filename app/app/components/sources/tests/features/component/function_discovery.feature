@function_discovery @component
Feature: Discovery of functions

  Rule: Finding functions

    Scenario: A source is not available
      Given two sources, one of which cannot start
      When the agent searches for a function
      Then the functions of the working source are found
      And the answer names the source that is missing and why
