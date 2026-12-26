# Proposal

## Why

Agents will write most of AgentOS, often several at once. Without a record of what the system must do and why it was built that way, each one works from its own guess, and the reasons behind past choices disappear into old conversations.

## What Changes

- Specs, changes and architecture decision records (ADRs) live in `openspec/`, managed with OpenSpec.
- A project schema, `agentos`, adds ADRs to OpenSpec's default workflow.
- **BREAKING** for contributors: `cargo xtask check` fails a branch that carries no OpenSpec change. Small fixes are included.
- A change must include an ADR for each decision that needs one, or say why it needs none.
- Contributors need the OpenSpec command line tool.

## Capabilities

### New Capabilities

- `change-control`: how a change to AgentOS is proposed, recorded and checked before it can merge.

### Modified Capabilities

None.

## Decisions

- `track-changes-with-openspec`: specs and changes are kept in the repository with OpenSpec, and every pull request carries one.
- `keep-adrs-beside-specs`: ADRs are part of each change and move to one lasting folder when it is archived.

## Impact

`xtask` gains a `specs` step, which runs inside the `check` job that `main` already requires. CI installs OpenSpec. No AgentOS crate changes.
