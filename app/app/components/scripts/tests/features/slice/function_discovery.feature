@function_discovery @slice
Feature: Discovery of functions

  Rule: Finding functions

    Scenario: The agent searches by words
      Given a GitHub source with 40 functions
      When the agent searches for "issue search"
      Then the function that searches issues is among the first three
      And the answer holds names and one-line descriptions, no parameters

    Scenario: Nothing matches
      Given a connected source
      When the agent searches for "zebra"
      Then the answer says that nothing matches and names the connected sources

  Rule: Reading descriptions

    Scenario: The agent reads two functions
      Given a connected source
      When the agent asks for the description of two functions
      Then the answer describes these two and no other function

    Scenario: The agent names a function that does not exist
      Given a connected source
      When the agent asks for the description of a misspelled function
      Then the answer says it does not exist and offers the closest names

    Scenario: A function has parameters the program cannot express
      Given a source with a function whose parameter description refers to itself
      When the agent asks for its description
      Then the function is described, with the difficult part shown as any value
      And all other functions of the source stay usable
