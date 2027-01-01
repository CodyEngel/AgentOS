# Spec Delta

## Purpose

Decides what each actor may do and in which companies, so that an agent or plugin gets only the access it was given.

## ADDED Requirements

### Requirement: Refused unless granted
AgentOS SHALL refuse an operation unless the actor is the owner, is AgentOS itself, or holds a grant that allows it. A refused operation SHALL change nothing.

#### Scenario: New agent
- **WHEN** an agent without a grant asks for any operation
- **THEN** the operation is refused and names the missing permission

### Requirement: What a grant allows
A grant SHALL name one actor, the permissions it gives, and either a list of companies or every company. It SHALL allow an operation only when it covers both the permission and the company involved.

#### Scenario: Wrong company
- **WHEN** an agent may edit projects in one company and edits a project in another
- **THEN** the operation is refused

#### Scenario: Two partial grants
- **WHEN** one grant covers the permission in another company, and a second covers this company without the permission
- **THEN** the operation is refused, because grants do not combine

#### Scenario: Every company
- **WHEN** a grant covers every company and a new company is created
- **THEN** the grant covers the new company too

### Requirement: Hidden companies stay hidden
A record in a company that the actor may not read SHALL look the same to that actor as a record that does not exist. Lists SHALL leave such records out.

#### Scenario: Guessing an ID
- **WHEN** an agent asks for a project in a company it may not read
- **THEN** the answer is the same as for an ID that was never used

### Requirement: Only the owner manages access
Only the owner SHALL issue and revoke grants. No grant SHALL give the right to do so.

#### Scenario: Agent widens its access
- **WHEN** an agent asks for a grant for itself or for another actor
- **THEN** the request is refused, whatever grants the agent holds

### Requirement: Revoking takes effect at once
A revoked grant SHALL allow nothing from the next operation on.

#### Scenario: Revoked during a session
- **WHEN** the owner revokes a grant while its agent is working
- **THEN** the agent's next operation that needs the grant is refused
