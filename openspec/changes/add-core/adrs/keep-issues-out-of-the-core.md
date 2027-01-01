# Keep issues out of the core

- **Status:** Proposed
- **Date:** 2026-12-26

## Context

AgentOS starts with project management, but it is meant to run whole companies. Whatever sits in the core is something every later feature has to depend on and work around.

## Decision

The core holds only what every feature shares: actors, companies, projects, permissions, events and attention levels. Issue tracking is a module on top of it, like the docs index and connected services.

Companies and projects stay in the core because permissions are limited by company, and because issues, docs and attention rules are all filed under them.

## Options considered

- **A core built around issues.** It is simpler today, but docs and services would depend on the tracker for no reason of their own.
- **Companies and projects in a module too.** The core would be smaller still. Permissions would then need a general idea of scope that the module fills in, and every other module would depend on that one.

## Consequences

- AgentOS can run without issue tracking, and a different tracker could replace it.
- A project's progress count can't come from the core. The tracking module has to supply it.
- Something that two modules need has to be moved into the core or offered as an operation, which takes a deliberate change.
