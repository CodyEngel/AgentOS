# Track every change with OpenSpec

- **Status:** Accepted
- **Date:** 2026-12-26

## Context

AgentOS is written mostly by agents that start without memory of earlier work. They need one current description of what the system does, and reviewers need to see how each pull request alters it. The record has to be open source, readable without a paid service, and close enough to the code to be checked with it.

## Decision

Specs live in `openspec/specs/`, and each change is a folder in `openspec/changes/` that says how it alters them. OpenSpec provides the format, the validation and the agent skills. Every pull request carries a change, with no exemption for small ones, and `cargo xtask check` enforces it.

## Options considered

- **GitHub Spec Kit.** It writes one spec for each feature branch, and those specs don't build up into a description of the whole system.
- **BMAD-METHOD.** It passes documents between agent roles, which is more process than a project with one owner needs.
- **Kiro or Tessl.** Their specs are tied to their own products.
- **A convention of our own.** It would fit exactly, but we would design and maintain the format, the validation and the agent instructions.
- **Exempting small fixes.** It saves a few lines on each fix, but someone has to decide what counts as small, and the specs drift with every wrong call.

## Consequences

- An agent can read what AgentOS must do without reading its history.
- Even a one-line fix needs a short proposal and a task list.
- Contributors install one more tool. Its standalone builds need no Node.
- OpenSpec collects anonymous usage stats unless told not to. The check and this repository's Claude Code settings turn that off, and anyone running it elsewhere must do so themselves.
- The files are plain Markdown, so leaving OpenSpec would cost the tooling and not the specs.
