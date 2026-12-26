# Design

## Context

`cargo xtask check` is the one command that contributors and CI run, and the ruleset on `main` requires the `check` job that runs it. OpenSpec validates the shape of specs and changes, but it doesn't look at pull requests and doesn't know what an ADR is.

## Goals / Non-Goals

**Goals:**
- One command still gives the same answer locally and in CI.
- No new merge rule to maintain on GitHub.

**Non-Goals:**
- Judging whether a spec or a reason is any good. That is for review.

## Decisions

The lasting choices are in the ADRs `track-changes-with-openspec` and `keep-adrs-beside-specs`.

- **A step in `cargo xtask check`, not a separate job.** The step inherits the merge rule. A separate job would need its own rule and could not be run locally.
- **Compare with `main`, not with the pull request's API.** Git answers offline. In CI, GitHub's test merge commit has `main` as its first parent, so the checkout needs a depth of 2 and no token. A base that can't be found is an error, not a pass.
- **Uncommitted files count.** An agent can run the check before it commits.
- **The proposal lists the ADRs.** A list or a reason can be checked. A missing folder alone could mean either "not needed" or "forgotten".
- **OpenSpec comes from its release archive in CI, pinned by checksum.** `cargo-deny` is installed the same way, and CI stays free of Node.

## Risks / Trade-offs

- The check can see that a change is present, not that it matches the code → the change is in the diff, where a reviewer sees both.
- OpenSpec marks its schema commands as experimental → the version is pinned, and an upgrade is a pull request like any other.
- Updating OpenSpec rewrites `.agents/skills` → no edits are made there. Project rules live in `openspec/config.yaml` and the schema.
