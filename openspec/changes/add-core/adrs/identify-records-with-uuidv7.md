# Identify records with UUIDv7

- **Status:** Proposed
- **Date:** 2026-12-26

## Context

Every record needs an ID that never changes. Records are created by several modules, may be exported and imported, and may one day live in another database. Issues also need a short readable ID with a prefix that the owner can change.

## Decision

Every record has a [UUIDv7](https://www.rfc-editor.org/rfc/rfc9562#name-uuid-version-7), which starts with the time it was created. In code, each kind of record has its own ID type, so one can't be passed where another belongs. The core gets the time and the random part from outside, so that it stays free of input and output.

A readable ID such as `ABC-123` is a label that the tracking module adds. It is never used to link records. The order of events comes from a number that the database assigns, not from their IDs.

## Options considered

- **Numbers counted by the database.** They are small and fast, but they clash when data is imported, and they reveal how many records exist.
- **Random UUIDs (version 4).** They have no order, which spreads new rows across the index and slows it as it grows.
- **ULID.** It gives the same benefits, but it is not an IETF standard and databases support it less.

## Consequences

- A prefix can change without touching any link.
- Two installations can be merged without clashing IDs.
- IDs are too long to type, and each reveals when its record was created.
