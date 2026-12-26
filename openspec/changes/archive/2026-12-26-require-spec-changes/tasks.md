# Tasks

## 1. Workflow

- [x] 1.1 Add OpenSpec with its agent skills, and turn usage stats off in the check and in Claude Code. Verify that `openspec list` works from the repository root
- [x] 1.2 Add the `agentos` schema with an ADR template and the reasons that require one. Verify with `openspec schema validate agentos`
- [x] 1.3 Describe the workflow and the installation in `AGENTS.md`, and link them from `README.md`

## 2. Enforcement

- [x] 2.1 Add the `specs` step to `cargo xtask check`. Verify with unit tests for each rule on changes and ADRs
- [x] 2.2 Install a pinned OpenSpec in CI and give the check the commit to compare with. Verify that the `check` job passes on this pull request
- [x] 2.3 Verify on a scratch branch that a code edit without a change fails, and that the same edit with a change passes
