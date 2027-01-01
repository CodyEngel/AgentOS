# Keep ADRs beside the specs and require them where they apply

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

A spec says what AgentOS does, not why that was chosen over something else. OpenSpec's default workflow keeps decisions in each change's design document, which is filed away in the archive when the change ships. A later agent would not find them, and would reopen settled questions.

## Decision

A project schema, `agentos`, adds ADRs to OpenSpec's workflow. A change writes its ADRs in its own `adrs/` folder, and archiving it moves them to `openspec/adrs/`, just as its requirements move to `openspec/specs/`.

An ADR is required when the change meets one of the reasons listed in the schema, such as a new dependency or a change to permissions, and is left out otherwise. Every proposal either lists its ADRs or says why it needs none.

ADRs are named after the decision and have no number.

## Options considered

- **Decisions in `design.md` only,** as OpenSpec does by default. They would be hard to find once the change is archived.
- **An ADR in every change.** Most fixes decide nothing, and empty records would bury the real ones.
- **ADRs as an optional extra.** Nobody could tell a change that needed none from one that forgot.
- **Writing straight to a lasting `docs/adr/` folder.** Decisions still under review would sit among the accepted ones.
- **Numbered files.** Parallel branches would pick the same number.

## Consequences

- `openspec/adrs/` holds the decisions in force and the ones they replaced.
- The check catches a missing answer but can't tell whether a reason for having no ADR is right. Reviewers need to read it.
- The schema is a copy of OpenSpec's default, so improvements to that default have to be brought over by hand.
