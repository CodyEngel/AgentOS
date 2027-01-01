# Spec Delta

## Purpose

Sorts events by how much they need the owner, so that the owner is interrupted only when a person is needed and can still look up the rest.

## ADDED Requirements

### Requirement: Three levels
Every event SHALL have one of three attention levels: Needs me, Good to know, or Behind the scenes. An event SHALL be Behind the scenes unless its kind's default or one of the owner's rules says otherwise.

#### Scenario: Routine change
- **WHEN** an agent edits a project's description
- **THEN** the event is Behind the scenes and the owner can still find it in the history

#### Scenario: Finished project
- **WHEN** a project's status changes to Done
- **THEN** the event is Good to know

### Requirement: Agents cannot choose a level
An agent or plugin SHALL NOT set or change the level of an event. An operation that tries SHALL be refused.

#### Scenario: Everything is urgent
- **WHEN** an agent submits a level with an operation
- **THEN** the operation is refused

### Requirement: The owner's rules
The owner SHALL be able to set the level for a kind of event, everywhere or in one company or one project. When several rules match, project SHALL win over company, and company over everywhere. Only the owner SHALL change rules.

#### Scenario: Quieter project
- **WHEN** a kind of event is Good to know everywhere and Behind the scenes in one project
- **THEN** events of that kind in that project are Behind the scenes

#### Scenario: Changed rule
- **WHEN** the owner changes a rule
- **THEN** later events follow it, and earlier events keep the level they had

### Requirement: Needs me items
Each event at the Needs me level SHALL open an item, or update the open item that shares its key. An item SHALL say what is needed and SHALL stay open until someone closes it.

#### Scenario: Unanswered item
- **WHEN** an item has been open for a month
- **THEN** it is still open

### Requirement: Asking the owner
A permitted agent SHALL be able to ask the owner a question or for an approval, stating what is needed and what it recommends. An ask SHALL always be at the Needs me level, whatever the owner's rules say, so that no agent waits on an ask that nobody sees.

#### Scenario: No recommendation
- **WHEN** an agent asks without saying what it recommends
- **THEN** the ask is refused and says what is missing

### Requirement: Repeated reasons share an item
An item MAY carry a key that names its cause. While an item with that key is open in the same company, another with the same key SHALL update it instead of opening a second one.

#### Scenario: Failure that repeats
- **WHEN** the same failure is reported five times with one key
- **THEN** the owner sees one open item, with the latest report

#### Scenario: Failure that returns
- **WHEN** the item was closed and the failure is reported again
- **THEN** a new item opens

### Requirement: Closing an item
The owner SHALL be able to close an item, with an answer or without one. The actor that opened an item SHALL be able to withdraw it. The actor that opened it SHALL be able to read the answer.

#### Scenario: Agent reads the answer
- **WHEN** the owner answers an agent's question
- **THEN** the item closes and the agent can read the answer

#### Scenario: Another agent closes it
- **WHEN** an agent tries to close an item that another agent opened
- **THEN** the request is refused
