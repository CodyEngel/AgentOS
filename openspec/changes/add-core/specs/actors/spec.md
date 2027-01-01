# Spec Delta

## Purpose

Identifies who is acting in AgentOS, so that every change can be traced to a person, an agent, a plugin or AgentOS itself.

## ADDED Requirements

### Requirement: Kinds of actor
Every actor SHALL be exactly one of these kinds: the owner, an agent, a plugin, or AgentOS itself. An actor's kind SHALL NOT change.

#### Scenario: Background work
- **WHEN** AgentOS changes something on its own, such as expiring a record
- **THEN** the change is attributed to AgentOS and not to the owner

### Requirement: One owner
An installation SHALL have exactly one owner. The owner SHALL NOT be deactivated.

#### Scenario: Second owner
- **WHEN** an actor asks to add another owner
- **THEN** the request is refused

### Requirement: Only the owner manages actors
Only the owner SHALL add, rename or deactivate agents and plugins.

#### Scenario: Agent adds an agent
- **WHEN** an agent asks to add another agent
- **THEN** the request is refused and nothing is added

### Requirement: Deactivated actors keep their history
A deactivated actor SHALL be refused every operation. Its name SHALL stay on everything it did.

#### Scenario: Reading old history
- **WHEN** the owner reads an event from an agent that has since been deactivated
- **THEN** the event still shows that agent's name

### Requirement: Worker names
An agent MAY give a worker name with an operation, and AgentOS SHALL record it on the events that the operation causes. This tells apart several sessions that share one sign-in. A worker name SHALL NOT affect what the agent may do.

#### Scenario: Two sessions of one agent
- **WHEN** two sessions share one agent and give different worker names
- **THEN** the history shows which of them made each change
