@program_info @e2e
Feature: Version and help

  Background:
    Given the program is built

  Scenario Outline: The user asks for the version
    When the user asks for its version with the <way>
    Then the program prints its name and the version of the release it was built from

    Examples:
      | way     |
      | option  |
      | command |

  Scenario: The user types an unknown command
    When the user runs a command that does not exist
    Then the program says that the command is unknown and how to see the list
    And the run counts as failed
