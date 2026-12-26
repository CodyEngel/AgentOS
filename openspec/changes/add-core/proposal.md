# Proposal

## Why

Every AgentOS feature needs the same foundation: who is acting, what they may touch, which company and project it belongs to, what happened, and whether the owner should hear about it. Settling this first lets issue tracking, docs and connected services be built side by side without each inventing its own version.

## What Changes

- The `core` crate gains actors, companies, projects, permissions, events and attention levels.
- The `app` crate gains the interface that a module implements, and the storage port that a database adapter implements.
- The SQLite adapter stores the core's records, and a shared test suite checks it.

Nothing here can be reached from outside yet. The server, sign-in, API, MCP server, CLI, dashboard and issue tracking are separate changes that build on this one.

## Capabilities

### New Capabilities

- `actors`: who can act in AgentOS, and how each action is attributed.
- `companies-and-projects`: the two levels that all work is filed under.
- `permissions`: what an actor may do, and in which companies.
- `events`: the permanent record of what happened.
- `attention`: which events reach the owner, and the items that wait for an answer.
- `modules`: how a feature such as issue tracking plugs into the core.
- `storage`: what AgentOS guarantees about saved data, whichever database holds it.

### Modified Capabilities

None.

## Decisions

- `keep-issues-out-of-the-core`: issue tracking is a module, while companies and projects are part of the core.
- `store-data-in-sqlite`: SQLite comes first, behind an adapter compiled into the server.
- `log-events-beside-state`: current state lives in tables, with an event log written in the same step.
- `commit-each-operation-as-one-batch`: an operation reads, decides, then saves everything at once.
- `declare-operations-in-modules`: a module declares each operation once, and shared code checks and serves it.
- `limit-grants-by-permission-and-company`: access is refused unless a grant allows it.
- `identify-records-with-uuidv7`: every record has a time-ordered ID that carries no meaning.

## Impact

- Crates: `core`, `app` and `adapters/sqlite`. The layer rules let the adapter use `core`.
- New dependencies: `serde`, `serde_json` and `uuid` in the portable crates, `sqlx` and Tokio in the SQLite adapter, and `proptest` for tests.
