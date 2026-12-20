# ADR Template

## What you will learn

- The parts of an Architecture Decision Record (ADR).
- How to write one that a reviewer can check in five minutes.

Copy the block below into a new file named `NNNN-short-title.md`. Number ADRs in order. Never edit an accepted ADR to change its decision. Write a new ADR that supersedes it, and set the old one's status to "Superseded by NNNN".

Keep it to one page. Write for a new teammate who joins in a year.

```markdown
# NNNN. Title as a short decision statement

- Status: Proposed | Accepted | Superseded by NNNN | Deprecated
- Date: YYYY-MM-DD
- Deciders: names or roles

## Context

What problem do we face? What forces are in play: requirements, constraints,
team skills, deadlines? State facts, not the answer.

## Decision

We will ... (one or two sentences, active voice).

Then the details a reader needs to apply the decision.

## Options considered

### Option A (chosen)
- Good: ...
- Bad: ...

### Option B
- Good: ...
- Bad: ...

## Consequences

- What becomes easier.
- What becomes harder.
- What we must now do (follow-up work, new rules, monitoring).
- When we should revisit this decision.
```

## Key points

- One decision per ADR. Title it as the decision.
- Context holds facts. Decision holds the choice. Consequences hold the cost.
- List the options you rejected and why. That is the part people need later.
- ADRs are append-only, like events.
