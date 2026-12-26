# Spec Delta

## Purpose

Keeps one permanent, ordered record of what happened, which history, notifications, live updates and plugins all read.

## ADDED Requirements

### Requirement: Every change leaves an event
Every operation that changes something SHALL record at least one event. The change and its events SHALL be saved together or not at all.

#### Scenario: Save fails
- **WHEN** saving fails partway through an operation
- **THEN** neither the change nor any of its events is kept

#### Scenario: Nothing changed
- **WHEN** an actor sets a project to the status it already has
- **THEN** no event is recorded

### Requirement: What an event says
An event SHALL state its kind, when it happened, the actor, the worker name if one was given, the record it is about, its attention level, and the company and project if it has them. It SHALL hold enough detail to describe the change without looking up the record.

#### Scenario: Renamed project
- **WHEN** a project is renamed twice
- **THEN** each event shows the name before and after that change

### Requirement: Events are permanent
AgentOS SHALL offer no way to edit or delete an event. A correction SHALL be a new event.

#### Scenario: Mistaken change
- **WHEN** an actor reverses a change made by mistake
- **THEN** the history shows both the mistake and the reversal

### Requirement: Events have one order
Events SHALL have one order across the installation, and a reader SHALL see them in it. A reader SHALL be able to continue from the last event it saw without missing or repeating one.

#### Scenario: Reader reconnects
- **WHEN** a reader stops, ten events are recorded, and the reader continues from its last position
- **THEN** it receives those ten events in order, once each

### Requirement: Reading events needs access
A reader SHALL receive only events from companies it may read. Events that belong to no company SHALL be visible to the owner only.

#### Scenario: Agent limited to one company
- **WHEN** an agent that may read one company reads the event log
- **THEN** it receives that company's events and no sign of the others

### Requirement: Events hold no secrets
An event SHALL NOT contain a password, token, key or other credential.

#### Scenario: Grant issued
- **WHEN** the owner issues a grant
- **THEN** the event names the actor, permissions and companies, and nothing that could be used to sign in
