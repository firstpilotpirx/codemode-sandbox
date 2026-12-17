@script_running @slice
Feature: Running scripts

  Rule: One script, one result

    Scenario: A script prints nothing
      Given a script that ends well and prints nothing
      When the agent runs the script
      Then the agent gets a success that says the script printed nothing

    Scenario: A very long result is cut
      Given a script that prints more than the result limit
      When the agent runs the script
      Then the agent gets the beginning of the result up to the limit
      And the answer says that it was cut, how long the whole result was, and to print less

  Rule: A failed script is a failure

    Scenario: A source refuses a call and the script does not handle it
      Given a source that answers a call with an error
      When the agent runs a script that makes this call
      Then the agent gets a failure
      And the message holds the source's own error text and the name of the function

    Scenario: A script handles a source error
      Given a source that answers one of three calls with an error
      When the agent runs a script that catches the error and prints the other two answers
      Then the agent gets a success with the two answers

  Rule: Time limit

    Scenario: The agent asks for more time than allowed
      Given the settings allow at most 10 minutes
      When the agent runs a script with a limit of one hour
      Then the agent gets a refusal that names the maximum
      And the script does not start

  Rule: Getting ready to run

    Scenario: The first preparation
      Given a Mac without the files the program needs
      When the user runs the preparation command
      Then it ends well and a script can run

    Scenario: A fetched file is not the known one
      Given a server that delivers a changed file
      When the user runs the preparation command
      Then it fails with a message that names the file
      And the file is not used

    Scenario: Preparing again
      Given everything is already there
      When the user runs the preparation command
      Then it ends well and fetches nothing
