# Spec Delta

## Purpose

Lets a feature such as issue tracking be added to AgentOS without changing the core, and holds every feature to the same rules.

## ADDED Requirements

### Requirement: Modules declare what they offer
A module SHALL declare its operations and its kinds of event. Each operation SHALL state its name, input, output and the permission it needs. Each kind of event SHALL state its default attention level.

#### Scenario: Undeclared event
- **WHEN** a module records a kind of event that it did not declare
- **THEN** the operation fails and nothing is saved

### Requirement: Conflicting declarations stop the server
AgentOS SHALL refuse to start when two declarations share a name or when an operation needs a permission that nobody declared.

#### Scenario: Duplicate operation
- **WHEN** two modules declare an operation with the same name
- **THEN** AgentOS does not start, and says which modules and which name

### Requirement: Access is checked before a module runs
AgentOS SHALL check the actor's permission and the operation's input before the module's code runs.

#### Scenario: Refused operation
- **WHEN** an actor without permission asks for a module's operation
- **THEN** the module is never called

### Requirement: Modules keep to their own records
A module SHALL NOT read or change another module's records. It SHALL reach them only through the other module's operations or events.

#### Scenario: Module left out
- **WHEN** AgentOS is built without one of its modules
- **THEN** the other modules still work

### Requirement: The core works alone
The core SHALL work with no module present and SHALL NOT refer to one.

#### Scenario: No modules
- **WHEN** AgentOS starts without any module
- **THEN** companies, projects, permissions, events and attention levels all work
