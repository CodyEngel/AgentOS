# Design

## Context

`core`, `app` and `adapters/sqlite` exist but are empty. `core` and `app` must compile to WebAssembly, with no async runtime and no input or output. [docs/architecture.md](../../../docs/architecture.md) has the full crate layout.

## Goals / Non-Goals

**Goals:**
- A foundation that the tracking, docs and services modules can be built on at the same time.
- Every rule in the specs is testable without a database.

**Non-Goals:**
- Anything that listens on a network, and how an actor proves who it is. Callers hand `app` an actor that sign-in will later establish.
- Search, background jobs, files, encrypted secrets and exports. Each port arrives with the first feature that uses it.
- Delivering events to plugins, and notifying the owner.

## Decisions

The lasting choices are in the seven ADRs that the proposal lists.

### An operation, start to finish

```mermaid
sequenceDiagram
    participant W as Way in
    participant A as app
    participant M as Module or core
    participant S as Storage
    W->>A: operation, actor, worker name, input
    A->>A: check permission and input
    A->>M: run
    M->>S: read
    M->>M: decide
    M->>S: save one batch: writes and events
    S-->>W: result, or a refusal with its reason
```

### Where things live

| Crate | Gains |
| --- | --- |
| `core` | A type for each record and ID, and the rules as plain functions: may this actor do this, what level does this event get, is this change allowed |
| `app` | The storage port, the clock and randomness ports, the module interface, the operations on core records, and the storage test suite with an in-memory adapter |
| `adapters/sqlite` | Tables, queries and migrations for the core's records |

### Choices inside this change

- **Storage is split by module.** A module defines its own reads and its own kind of write. The save call takes one module's writes and a list of events, so a module has no way to write another's records.
- **Storage calls return boxed futures.** The server can then hold modules and adapters in lists, without `core` or `app` choosing an async runtime.
- **Times are milliseconds since 1970, in UTC.** That needs no date library in the core. Showing a local time is up to the dashboard.
- **Refusals are values with a reason.** They are: not permitted, not found, invalid input, conflict, and archived. The ways in turn each into their own form.
- **Event details are JSON with a version number for each kind.** A new field keeps the version, and any other change raises it.

### Permissions the core declares

| Permission | Allows |
| --- | --- |
| `company.read` | Reading a company, its projects and its events |
| `company.write` | Renaming, archiving and restoring a company. Creating one also needs a grant for every company. |
| `project.write` | Creating, editing, archiving and restoring projects |
| `owner.ask` | Opening items for the owner, reading the answers to its own, and withdrawing them |

Managing actors, grants and attention rules has no permission, because only the owner can do it.

### Levels the core's events start with

| Level | Events |
| --- | --- |
| Needs me | A question or an approval request |
| Good to know | Company created, project created, project done, project canceled |
| Behind the scenes | Everything else |

### SQLite

- Write-ahead logging with full sync, strict tables and foreign keys are on.
- One connection writes and a small pool reads, so writes queue inside the server and don't fail as busy.
- Unique indexes back the rules on names and on keys of open items, so two simultaneous requests can't both pass.
- The database assigns each event its position when it is saved. Writes take turns, so a reader never sees a later event before an earlier one.
- The schema version is stored in the file. Migrations run in one transaction, after which the server accepts requests.

## Risks / Trade-offs

- [The module interface is a guess until a module uses it] → It is internal and starts small. Issue tracking follows directly and will test it.
- [Full sync makes each save slower] → A few dozen agents write far less often than a disk can sync, and losing a saved change is worse.
- [Rules that only the code enforces can be missed] → Property tests generate random actors, grants and operations, and compare the result with a simple model of the rules.
