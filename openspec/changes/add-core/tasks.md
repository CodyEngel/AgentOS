# Tasks

The groups are built in this order, in the pull request that proposes this change, once the proposal is reviewed. The change is archived there before it merges.

## 1. Core types and rules

- [ ] 1.1 Add the ID, time, actor, company, project, grant, event and attention types to `core`. Verify that passing one kind of ID as another doesn't compile
- [ ] 1.2 Add the rules for permissions, companies and projects as plain functions. Verify each scenario in the `actors`, `permissions` and `companies-and-projects` specs with a test that names it
- [ ] 1.3 Add the rules for attention levels and items. Verify each scenario in the `attention` spec that needs no storage
- [ ] 1.4 Check permissions and attention rules against a simple model with property tests
- [ ] 1.5 Allow `serde`, `serde_json` and `uuid` in the layer rules for `core` and `app`. Verify that `cargo xtask check layers wasm` passes

## 2. Storage port and its tests

- [ ] 2.1 Add the storage, clock and randomness ports to `app`
- [ ] 2.2 Add the storage test suite, covering the `storage` and `events` specs except for restarts and upgrades
- [ ] 2.3 Add the in-memory adapter for tests. Verify that it passes the suite

## 3. Operations and modules

- [ ] 3.1 Add the module interface and the startup checks. Verify the `modules` spec with two small test modules
- [ ] 3.2 Add the permission and input checks that run before every operation. Verify that a refused operation never reaches the module
- [ ] 3.3 Add the operations on actors, grants, companies, projects, events, attention rules and items. Verify the scenarios left over from group 1 through these operations

## 4. SQLite adapter

- [ ] 4.1 Allow the adapter to use `core` in the layer rules, and add the tables and queries with `sqlx`. Verify that a query that doesn't match the schema fails to compile, in CI as well
- [ ] 4.2 Run the storage test suite against the adapter
- [ ] 4.3 Test a restart after a killed process, fifty simultaneous writers, and a database from a newer version
- [ ] 4.4 Add a test that upgrades a saved copy of each released schema, starting with this one

## 5. Finish

- [ ] 5.1 Run every core operation against SQLite in one integration test, with no module present
- [ ] 5.2 Update `docs/architecture.md` to match what was built, and verify that its links work
