# Store data in SQLite behind an adapter

- **Status:** Proposed
- **Date:** 2026-12-26

## Context

AgentOS is self-hosted, for one owner and a few dozen agents. It should run for years at little cost and without a paid service. Other databases should stay possible, including on hosts such as Cloudflare Workers.

## Decision

Data lives in one SQLite file, used through `sqlx`, which checks each query against the schema when the code is compiled. The database sits behind a storage port in `app`. An adapter implements that port, is compiled into the server, and is chosen in the configuration.

The adapter crate may depend on `core`, `app` and the modules, because it holds the SQL for each of them.

## Options considered

- **PostgreSQL first.** It allows several servers and heavy write traffic, but every self-hoster would have to run or rent a database server.
- **The database as a plugin.** Plugins run on top of a server that needs its database before it can load one. Queries could not be checked when the code is compiled, either.
- **`rusqlite`.** It is a smaller library made for SQLite, but it doesn't check queries at compile time and can't serve a later PostgreSQL adapter.

## Consequences

- An installation is one program and one file, and a backup is a copy of that file.
- Only one server can use the database, and writes take turns.
- Each further database repeats every module's SQL and migrations, so one is added only when someone needs it.
- `sqlx` brings the Tokio runtime into the adapter. `core` and `app` stay free of it.
