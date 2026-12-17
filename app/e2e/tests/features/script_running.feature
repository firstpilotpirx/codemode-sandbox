@script_running @e2e
Feature: Running scripts with the built program

  Rule: Getting ready to run

    Scenario: The first preparation
      Given a Mac without the files the program needs
      When the user runs the preparation command
      Then it ends well and a script can run

    Scenario: A script before the preparation
      Given a Mac that was never prepared
      When the agent runs a script
      Then the agent gets a failure that names the preparation command
      And nothing is fetched

  Rule: One script, one result

    Scenario: A script returns a short result
      Given the GitHub source is connected
      And a script that reads 30 issues in a loop and prints only how many are open
      When the agent runs the script
      Then the agent gets that number as a success
      And the issues themselves are not in the answer

  Rule: A failed script is a failure

    Scenario: A script has an error
      Given a script whose third line fails
      When the agent runs the script
      Then the agent gets a failure
      And the message holds the error text, the line number and what the script had printed

  Rule: Time limit

    Scenario: A script never ends
      Given the time limit is 2 seconds
      And a script that loops forever
      When the agent runs the script
      Then the agent gets a failure that names the limit within 5 seconds
      And the sandbox of the script is gone

  Rule: Isolation

    Scenario: A script tries the network
      Given a script that opens a connection to an internet address
      When the agent runs the script
      Then the connection fails inside the script

    Scenario: A script looks for the key
      Given the GitHub source uses a known test key
      When the agent runs a script that searches its environment, its files and its processes for this key
      Then the script finds nothing

    Scenario: Nothing stays for the next script
      Given a script has written a file in its sandbox
      When the agent runs a second script that looks for this file
      Then the file is not there

    Scenario: Two scripts at the same time
      Given two scripts that each take some seconds
      When the agent runs both at once
      Then both end with their own result
      And neither sees the other's files

  Rule: No leftovers

    Scenario: The agent disconnects in the middle of a script
      Given a script is running
      When the agent closes the connection
      Then the program ends
      And no sandbox of it is left

    Scenario: The program was killed before
      Given an earlier program was killed and left a sandbox, and another program is running a script
      When a new program starts
      Then the left sandbox is removed
      And the script of the other program goes on
