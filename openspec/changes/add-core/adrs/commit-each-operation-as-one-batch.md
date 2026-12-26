# Commit each operation as one batch

- **Status:** Proposed
- **Date:** 2026-12-26

## Context

An operation has to check rules against saved data and then save its changes with their events, all or nothing. Many agents work at once. Holding a database transaction open while code runs is the usual way, but Cloudflare's D1 has no such transaction. It offers [a batch of statements that is saved whole or not at all](https://developers.cloudflare.com/d1/worker-api/d1-database/).

## Decision

An operation has three steps:

1. Read what it needs.
2. Decide, in a plain function with no input or output, which writes and events follow.
3. Hand all of them to storage as one batch.

A write to an existing record names the revision that was read. If the record has changed since, storage refuses the whole batch.

## Options considered

- **An open transaction passed through the code.** It is familiar, but rules out D1, and on SQLite it makes every other writer wait while the code runs.
- **One lock around every operation.** It is simple, but it also blocks operations that have nothing to do with each other, and works only within one process.

## Consequences

- The rules can be tested thoroughly without a database.
- An operation can't read its own unsaved writes, so it has to work everything out before saving.
- Two agents that edit the same record at the same time see a refusal and must read it again.
- On D1, an update that matches no row doesn't cancel its batch, so an adapter there needs another way to refuse an outdated revision. The shared storage tests cover this case.
