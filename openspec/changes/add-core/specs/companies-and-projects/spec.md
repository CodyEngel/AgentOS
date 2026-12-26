# Spec Delta

## Purpose

Gives all work a place to live: a company holds projects, and other features file their records under one or both.

## ADDED Requirements

### Requirement: Companies
AgentOS SHALL let a permitted actor create and rename companies. Two companies SHALL NOT share a name, ignoring letter case, unless one of them is archived.

#### Scenario: Name already used
- **WHEN** an actor creates a company named "acme" while "Acme" exists and is not archived
- **THEN** the request is refused and says that the name is taken

### Requirement: Projects
Every project SHALL belong to exactly one company and have a name, a Markdown description and a status. Two projects in one company SHALL NOT share a name, ignoring letter case, unless one of them is archived.

#### Scenario: New project
- **WHEN** an actor creates a project with only a name
- **THEN** the project exists in that company with an empty description and the status Planned

#### Scenario: Same name in another company
- **WHEN** an actor creates a project whose name is used only in another company
- **THEN** the project is created

### Requirement: Project status
A project's status SHALL be one of Planned, Active, Paused, Done or Canceled. A permitted actor MAY change it from any status to any other.

#### Scenario: Reopened project
- **WHEN** an actor changes a project from Done to Active
- **THEN** the project is Active and the history shows both changes

### Requirement: Archiving instead of deleting
Companies and projects SHALL be archived and never deleted. An archived one SHALL be readable, SHALL refuse edits to itself and to everything filed under it, and SHALL be restorable.

#### Scenario: Work under an archived company
- **WHEN** an actor edits a project whose company is archived
- **THEN** the request is refused and says that the company is archived

#### Scenario: Restore into a taken name
- **WHEN** an actor restores a project whose name another project in the same company has taken since
- **THEN** the request is refused until one of them is renamed

### Requirement: Edits do not overwrite each other
An edit to a company or project SHALL name the revision that the actor last read. AgentOS SHALL refuse the edit when the record has changed since then.

#### Scenario: Two agents edit one description
- **WHEN** two agents read the same project and both save a new description
- **THEN** the first is saved, and the second is refused and told to read the project again
