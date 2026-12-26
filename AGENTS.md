# Working on AgentOS

This guide is for anyone changing the code, agent or human. Read [docs/architecture.md](docs/architecture.md) before you decide where code goes.

## Start with a change

Every pull request carries an [OpenSpec](https://github.com/Fission-AI/OpenSpec) change, small fixes included. It says how the pull request alters what AgentOS must do, and the check fails without one.

| Folder | Holds |
| --- | --- |
| `openspec/specs/` | What AgentOS must do today |
| `openspec/adrs/` | Architecture decision records (ADRs): the accepted decisions, and why |
| `openspec/changes/` | Changes in progress, each with its proposal, spec edits, ADRs and tasks |
| `openspec/changes/archive/` | Finished changes |

1. **Read** the specs and ADRs that your work touches.
2. **Propose** with the `openspec-propose` skill, or `openspec new change <name>` and `openspec instructions`. For a small fix, a few lines in each file are enough.
3. **Build** it, and tick each task in the pull request that completes it.
4. **Archive** with the `openspec-archive-change` skill once every task is ticked, in that same pull request. This moves the spec edits to `openspec/specs/` and the ADRs to `openspec/adrs/`.

A large change can merge as a proposal first, so that it is reviewed before anyone writes code. Later pull requests then tick its tasks.

- **ADRs are required where they apply.** The `agentos` schema lists the reasons that require one, such as a new dependency or a change to permissions. `openspec instructions proposal --change <name>` shows them. A change that meets none of them says why under `## Decisions`.
- **A bug fix edits a spec.** It adds or corrects the scenario that would have caught the bug.
- **No behavior altered, no spec edit.** A refactor or a documentation edit sets `skip_specs: true` in the change's `.openspec.yaml` instead. It still needs a proposal and tasks.

Install OpenSpec with `npm install -g @fission-ai/openspec@2.4.1`, or without Node from [its releases](https://github.com/Fission-AI/OpenSpec/releases/tag/v2.4.1). It sends anonymous usage stats unless you set `OPENSPEC_TELEMETRY=0`, which the check and this repository's Claude Code settings do for you.

## Check your work

Run `cargo xtask check` before you push. CI runs the same command. It reports every failing step, and you can rerun only those by name, such as `cargo xtask check lint test`.

| Step | What it checks |
| --- | --- |
| `format` | rustfmt |
| `layers` | Each crate depends only on what `xtask/src/layers.rs` allows, and inherits the workspace lints |
| `specs` | The branch carries an OpenSpec change, and the specs, changes and ADRs are complete |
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
- **A dependency:** it needs an ADR if AgentOS ships with it. Add it to `[workspace.dependencies]` in the root `Cargo.toml` and use `name.workspace = true` in the crate. Its license must be on the list in `deny.toml`. Cargo skips releases under 7 days old.
- **An OpenSpec upgrade:** change the version and checksum in `.github/workflows/check.yml` and the version above, then run `openspec update`. It rewrites `.agents/skills`, so never edit those files. Our own rules are in `openspec/config.yaml` and `openspec/schemas/agentos`.

## This repository is public

Keep credentials, private project names and personal details out of code, tests, commits and pull requests. Nothing here deploys AgentOS, so CI needs no deploy credentials.
