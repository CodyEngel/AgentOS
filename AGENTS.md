# Working on AgentOS

This guide is for anyone changing the code, agent or human. Read [docs/architecture.md](docs/architecture.md) before you decide where code goes.

## Check your work

Run `cargo xtask check` before you push. CI runs the same command. It reports every failing step, and you can rerun only those by name, such as `cargo xtask check lint test`.

| Step | What it checks |
| --- | --- |
| `format` | rustfmt |
| `layers` | Each crate depends only on what `xtask/src/layers.rs` allows, and inherits the workspace lints |
| `lint` | Clippy, with warnings as errors |
| `test` | Unit, integration and documentation tests |
| `docs` | Documentation builds with no broken links |
| `wasm` | The portable crates compile to WebAssembly |
| `dependencies` | Licenses, known vulnerabilities, and where crates come from |

## Rules the checks enforce

- **No unsafe code.** The lint can't be overridden.
- **No calls that can crash outside tests.** Return an error instead of using `unwrap`, `expect`, `panic!` or `[index]`, and use checked arithmetic.
- **Lint exceptions need a reason.** Use `#[expect(lint, reason = "...")]`, which fails once it is no longer needed. `#[allow]` is rejected.
- **Every public item is documented.**
- **Fix the cause.** Don't loosen a check to make a change pass. A change to a check belongs in its own pull request.

## Adding things

- **A crate:** copy the `Cargo.toml` of a crate beside it, then add a rule to `xtask/src/layers.rs`.
- **A dependency:** add it to `[workspace.dependencies]` in the root `Cargo.toml` and use `name.workspace = true` in the crate. Its license must be on the list in `deny.toml`. Cargo skips releases under 7 days old.

## This repository is public

Keep credentials, private project names and personal details out of code, tests, commits and pull requests. Nothing here deploys AgentOS, so CI needs no deploy credentials.
