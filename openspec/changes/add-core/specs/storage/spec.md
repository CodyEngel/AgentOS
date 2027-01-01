# Spec Delta

## Purpose

States what AgentOS guarantees about saved data, so that the database can be replaced without changing how anything behaves.

## ADDED Requirements

### Requirement: Saved means saved
Once AgentOS reports that an operation succeeded, its changes SHALL survive a crash or restart of the server.

#### Scenario: Crash after success
- **WHEN** the server is killed right after an operation succeeds
- **THEN** the change and its events are there when it starts again

### Requirement: All or nothing
Each operation SHALL save all of its changes or none. Other readers SHALL NOT see part of an operation.

#### Scenario: Reading during a save
- **WHEN** a reader looks at a project while an operation is changing it
- **THEN** it sees the project entirely before or entirely after the change

### Requirement: Simultaneous writes
Operations that arrive together SHALL each succeed or be refused for a stated reason. A write SHALL NOT be lost, and SHALL NOT fail only because another write is in progress.

#### Scenario: Many agents at once
- **WHEN** fifty agents each create a different project at the same moment
- **THEN** all fifty projects exist

### Requirement: Every database behaves the same
Every storage adapter SHALL pass one shared test suite that covers the guarantees in this spec.

#### Scenario: New adapter
- **WHEN** a contributor adds an adapter for another database
- **THEN** the suite runs against it without changes to the suite

### Requirement: Upgrades keep data
A newer version of AgentOS SHALL update an older database when it starts, without losing data. A failed update SHALL leave the database as it was.

#### Scenario: Older database
- **WHEN** a new version starts with a database from any earlier release
- **THEN** it updates the database, and every record is still there

#### Scenario: Newer database
- **WHEN** an old version starts with a database that a newer version has updated
- **THEN** it refuses to start and changes nothing
