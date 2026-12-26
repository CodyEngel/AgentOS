# Log events beside the current state

- **Status:** Proposed
- **Date:** 2026-12-26

## Context

History, attention levels, live updates and plugins all need to know what happened. The dashboard and agents mostly need to know how things are now.

## Decision

Ordinary tables hold the current state. Every operation that changes them also adds events to a log that is never edited, in the same step. All four readers use that log. State is never rebuilt from it.

## Options considered

- **Event sourcing,** where state is worked out from the events. It guarantees that the two agree, but every query needs a prepared view, and old events must stay readable by new code forever.
- **A separate history table for each feature.** Each reader would have to know every table, and they would drift apart.
- **Database triggers.** They can't miss a change, but they don't know which agent acted or why, and each database writes them differently.

## Consequences

- Queries and migrations stay ordinary SQL.
- A mistake in the code could make an event disagree with the change it describes. The shared path that saves both, and its tests, guard against that.
- The log grows forever. If its size becomes a problem, moving old events elsewhere needs its own decision.
