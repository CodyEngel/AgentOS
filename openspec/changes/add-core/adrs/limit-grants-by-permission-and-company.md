# Limit every grant by permission and company

- **Status:** Proposed
- **Date:** 2026-12-26

## Context

Agents act without supervision, read text written by strangers, and may work for one company of several. A mistake or a hijacked agent should reach as little as possible. There is one owner, and no team to manage.

## Decision

Everything is refused unless a grant allows it. A grant gives one actor a list of permissions in a list of companies, or in every company. Core and modules declare the permissions. An operation is allowed only when a single grant covers both its permission and its company.

Only the owner issues and revokes grants, and no grant can pass that right on.

## Options considered

- **Roles, such as reader or editor.** They are easier to assign, but each module would have to fit its operations into them. They can be added later as named sets of permissions.
- **Limits for each project or record.** They are tighter, but the owner would have to extend them each time an agent starts something new.
- **Trusting every agent fully.** There would be nothing to set up, but one hijacked agent could reach every company.

## Consequences

- An agent for one company can't see that the others exist.
- An agent can't be limited to one project. If that is needed, a grant can gain a project list without changing the ones already issued.
- The owner has to choose permissions for each new agent, so the dashboard should suggest a sensible set.
