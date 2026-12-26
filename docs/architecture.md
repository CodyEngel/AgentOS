# Architecture

AgentOS is one Rust server with a small core. Features such as issue tracking are modules built on that core, and everything specific to a host or database sits behind an adapter. This layout is the current plan and may change as the first features are built.

```mermaid
flowchart TD
    ways["Ways in: api, mcp, web, auth"] --> app
    modules["Modules: tracking, docs, services"] --> app
    sqlite["adapters/sqlite"] --> app
    app --> core
    modules --> core
    github["plugins/github"] --> sdk["plugin-sdk"]
    sdk --> core
```

An arrow means "depends on". The exact rules are in [`xtask/src/layers.rs`](../xtask/src/layers.rs), and `cargo xtask check` enforces them.

## Crates

| Directory | Holds |
| --- | --- |
| `core` | Types and rules that every part shares: actors, companies and projects, permissions, events, attention levels |
| `app` | The ports, such as storage, jobs and files, and the interface that modules implement |
| `modules/tracking` | Issues, relations, claims and runs |
| `modules/docs` | The index of project documentation |
| `modules/services` | Connected services that agents reach through AgentOS |
| `api`, `mcp`, `web`, `auth` | The ways in: HTTP API, MCP server, dashboard and sign-in |
| `adapters/sqlite` | Storage and jobs on SQLite |
| `plugin-sdk` | The contract between AgentOS and its plugins |
| `plugins/github` | The first plugin |
| `xtask` | Development commands |

The server binary, the CLI and the desktop app are not here yet. Each will arrive with its first working feature.

## Principles

- **The core knows nothing about issues.** Issue tracking is a module like any other.
- **Modules never depend on each other.** One reaches another through its events or the operations it declares.
- **A module is part of AgentOS, and a plugin is not.** A plugin sees only `plugin-sdk`.
- **The database can be swapped.** Storage is a port in `app`, chosen in the server's configuration. SQLite comes first, and any other database must pass the same storage tests. It is an adapter and not a plugin because the server needs its database before it can load plugins.
- **The inner crates are portable.** `core`, `app`, `tracking` and `docs` compile to WebAssembly and use no async runtime or web framework, so AgentOS is not tied to one kind of host.
