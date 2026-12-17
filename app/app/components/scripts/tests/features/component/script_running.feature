@script_running @component
Feature: Running scripts with the whole component

  Rule: A failed script is a failure

    Scenario: The sandbox dies during a script
      Given a script is running
      When its sandbox stops unexpectedly
      Then the agent gets a failure that says the sandbox was lost, not the script's fault
      And the next script runs normally

  Rule: Isolation

    Scenario: Two scripts at the same time
      Given two scripts that each take some seconds
      When the agent runs both at once
      Then both end with their own result
      And neither sees the other's files

  Rule: No leftovers

    Scenario: The program was killed before
      Given an earlier program was killed and left a sandbox, and another program is running a script
      When a new program starts
      Then the left sandbox is removed
      And the script of the other program goes on

  Rule: Getting ready to run

    Scenario: A fetched file is not the known one
      Given a server that delivers a changed file
      When the user runs the preparation command
      Then it fails with a message that names the file
      And the file is not used

    Scenario: Preparing again
      Given everything is already there
      When the user runs the preparation command
      Then it ends well and fetches nothing
