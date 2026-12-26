# Declare each operation once, in its module

- **Status:** Proposed
- **Date:** 2026-12-26

## Context

The same operations will be offered through an HTTP API, an MCP server, a CLI and a dashboard. If each of them wrote its own version, their names, checks and permissions would drift apart.

## Decision

A module declares each operation once, with its name, input, output and required permission, and declares its kinds of event with their default attention levels. `app` collects the declarations when the server starts, checks the permission and the input on every call, and only then runs the module's code. The ways in serve whatever was declared and never name a module.

The interface is internal. It starts with operations and events only, and gains pages and search when the first module needs them.

## Options considered

- **Handlers written for each way in.** It gives full control over each, but a permission check could be forgotten in any of them.
- **Generating everything from an API description file.** One source for every client, but the rules would live in a file that the compiler can't check against the code.
- **Making this the plugin contract as well.** There would be one interface instead of two, but it could then never change without breaking other people's plugins.

## Consequences

- A new operation appears in every way in without more code.
- No module can skip the permission check.
- The ways in are limited to what a declaration can express, so an unusual endpoint, such as a file upload, may need the interface to grow.
- The interface is designed before the modules that use it, so expect it to change as they are built.
