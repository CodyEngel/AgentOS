# change-control Specification

## Purpose

Keeps a reviewed record of what AgentOS must do and why, by making that record part of every pull request.

## Requirements

### Requirement: Every pull request carries a change
The repository check SHALL fail a branch that differs from `main` unless the branch adds or edits a file inside an OpenSpec change, active or archived. The size of the branch SHALL NOT matter.

#### Scenario: Code without a change
- **WHEN** a branch edits code or documentation and no OpenSpec change
- **THEN** the check fails and says that the branch has no change

#### Scenario: Small fix
- **WHEN** a branch fixes one line and adds a short change that describes the fix
- **THEN** the check passes

#### Scenario: Work on a change that is already merged
- **WHEN** a branch implements part of a change that is on `main` and ticks its tasks
- **THEN** the check passes

#### Scenario: Finished change
- **WHEN** a branch only archives a change
- **THEN** the check passes, because the archived change is part of the branch

#### Scenario: Dropped change
- **WHEN** a branch deletes a change that will not be built and touches nothing else
- **THEN** the check passes

#### Scenario: Deletion used as cover
- **WHEN** a branch edits code and its only edit to a change is deleting it
- **THEN** the check fails

### Requirement: Specs and changes are well formed
The repository check SHALL fail when OpenSpec's strict validation reports a problem in a spec, a change or the project schema, or when an archived change has unfinished tasks.

#### Scenario: Requirement without a scenario
- **WHEN** a change adds a requirement that has no scenario
- **THEN** the check fails and names the change

#### Scenario: Archived too early
- **WHEN** a change is archived while one of its tasks is not ticked
- **THEN** the check fails and names the change

### Requirement: A change without spec edits says so
A change that edits no spec SHALL declare that it alters no behavior.

#### Scenario: Refactor
- **WHEN** a change has no spec edits and sets `skip_specs: true`
- **THEN** the check accepts it

#### Scenario: Forgotten spec
- **WHEN** a change has no spec edits and no such declaration
- **THEN** the check fails

### Requirement: A change accounts for its decisions
Each proposal SHALL either list the ADRs that the change requires or give a reason for needing none. The ADRs it lists SHALL match the ADRs that the change contains.

#### Scenario: No decision needed
- **WHEN** a proposal gives a reason for having no ADR
- **THEN** the check accepts the change without one

#### Scenario: Nothing said
- **WHEN** a proposal neither lists an ADR nor gives a reason
- **THEN** the check fails and names the proposal

#### Scenario: Listed but not written
- **WHEN** a proposal lists an ADR that has no file
- **THEN** the check fails and names the missing file

#### Scenario: Written but not listed
- **WHEN** a change contains an ADR that its proposal does not list
- **THEN** the check fails and names the ADR

### Requirement: ADRs are complete
Every ADR SHALL state its status, context, decision, the options considered and the consequences.

#### Scenario: Missing section
- **WHEN** an ADR has no section for the options considered
- **THEN** the check fails and names the file and the section

### Requirement: Accepted ADRs outlive their change
Archiving a change SHALL move its ADRs to the folder of accepted ADRs.

#### Scenario: ADR left behind
- **WHEN** an archived change still contains an ADR
- **THEN** the check fails and says where the file belongs

#### Scenario: Replaced decision
- **WHEN** a new ADR replaces an accepted one
- **THEN** the older file stays, and its status links to the new one
