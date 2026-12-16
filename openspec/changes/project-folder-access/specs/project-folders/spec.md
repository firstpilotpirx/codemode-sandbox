## ADDED Requirements

### Requirement: Only named folders

A script SHALL see only the folders the user named, each under its own name, and nothing else of the Mac. Without a named folder it SHALL see none.

#### Scenario: Searching a project

- **GIVEN** a named folder with 10,000 files
- **WHEN** a script searches all files for a word
- **THEN** the script finds every place
- **AND** no call to the host is made per file

#### Scenario: No folder is named

- **GIVEN** settings without a folder
- **WHEN** a script lists the place for project folders
- **THEN** it finds nothing there, and the description for the agent says how a folder is added

#### Scenario: A link out of the folder

- **GIVEN** a named folder with a symbolic link to a file outside it
- **WHEN** a script opens the link
- **THEN** the file cannot be opened

#### Scenario: The folder does not exist any more

- **GIVEN** a named folder that was deleted
- **WHEN** the agent runs a script
- **THEN** the agent gets a failure that names the folder, before the script starts

### Requirement: Excluded files

Files that match the exclusion list SHALL NOT reach the sandbox in any way: not their content, not under another name, not in another letter case, not through a link. The list SHALL start with the usual secret files and the user SHALL be able to add to it. The script SHALL be able to see which names were left out.

#### Scenario: Reading an excluded file

- **GIVEN** a named folder with a file of secrets on the exclusion list
- **WHEN** a script searches the whole sandbox for a word that stands only in this file
- **THEN** the script finds nothing

#### Scenario: Other letter case

- **GIVEN** an excluded name and a file with the same name in capital letters
- **WHEN** a script looks for either
- **THEN** neither is in the sandbox

#### Scenario: A second name for the same file

- **GIVEN** an excluded file that has a second name by a hard link
- **WHEN** a script opens the second name
- **THEN** it is not in the sandbox

#### Scenario: The script asks what is missing

- **GIVEN** a named folder with two excluded files
- **WHEN** a script reads the list of left-out files
- **THEN** it gets the two names and the rule that excluded each

#### Scenario: The settings of a nested repository

- **GIVEN** a named folder that holds another Git repository with a token in its settings
- **WHEN** a script searches the whole sandbox for the token
- **THEN** the script finds nothing

### Requirement: Writing needs permission

A folder SHALL be read-only unless the user allowed writing to it. When writing is allowed, the changes of a script SHALL reach the real folder only after the script succeeded, all together, and SHALL NOT overwrite what changed on the Mac meanwhile.

#### Scenario: Writing without permission

- **GIVEN** a named folder without the permission to write
- **WHEN** a script writes a file into it
- **THEN** the write fails inside the script and the real folder is unchanged

#### Scenario: A successful script with changes

- **GIVEN** a folder with the permission to write
- **WHEN** a script changes one file, adds one and deletes one, and succeeds
- **THEN** the real folder holds the three changes
- **AND** the agent's answer lists them

#### Scenario: A failed script with changes

- **GIVEN** a folder with the permission to write
- **WHEN** a script changes a file and then fails
- **THEN** the real folder is unchanged

#### Scenario: The user edited the same file meanwhile

- **GIVEN** a running script that has changed a file
- **WHEN** the user changes the same file on the Mac and the script succeeds
- **THEN** the user's version stays
- **AND** none of the script's changes is applied, and the agent gets a failure that names the file

#### Scenario: Writing an excluded name

- **GIVEN** a folder with the permission to write
- **WHEN** a script creates a file whose name is on the exclusion list
- **THEN** none of the changes is applied and the agent gets a failure that names the file

#### Scenario: A link to a file of the Mac

- **GIVEN** a folder with the permission to write
- **WHEN** a script replaces a file with a link to a file outside the folder and succeeds
- **THEN** none of the changes is applied and the agent gets a failure that names the link
- **AND** nothing of the file outside is in the folder

#### Scenario: Planting a Git hook

- **GIVEN** a folder with the permission to write that is a Git repository
- **WHEN** a script adds a hook to the repository
- **THEN** none of the changes is applied and the agent gets a failure that names the file

### Requirement: Folder commands

The program SHALL offer commands to add, list and remove a folder, to allow or forbid writing, and to add and remove exclusions.

#### Scenario: Adding a folder

- **GIVEN** a project on the Mac
- **WHEN** the user adds it by command
- **THEN** the program says under which name scripts see it, that it is read-only, and how many files are left out

#### Scenario: Adding a dangerous folder

- **GIVEN** the user's home folder
- **WHEN** the user adds it by command
- **THEN** the program refuses and says why

#### Scenario: Removing a default exclusion

- **GIVEN** the built-in exclusion list
- **WHEN** the user removes one of its entries for a folder
- **THEN** the program does it and warns which files scripts can now read
