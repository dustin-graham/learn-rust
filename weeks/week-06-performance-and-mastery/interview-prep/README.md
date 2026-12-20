# Interview Preparation — Senior and Staff Rust Roles

## What you will learn

- What senior and staff Rust interview loops contain and what each round measures.
- The difference between the senior bar and the staff bar.
- How to practise each round alone, with the files in this folder.
- How to present Liftlog as your portfolio project.

## The typical loop

Most companies hiring senior or staff Rust engineers run four to six rounds:

| Round | Length | What it measures | Practise with |
|---|---|---|---|
| Language deep dive | 45–60 min | Do you understand Rust's model, or only its syntax? | [rust-deep-dive.md](rust-deep-dive.md) |
| Live coding | 45–60 min | Can you produce correct, idiomatic code under time pressure while talking? | [live-coding.md](live-coding.md) |
| System design | 45–60 min | Can you turn a vague problem into a sound, evolvable design? | [system-design.md](system-design.md), [../fundamentals.md](../fundamentals.md) part 4 |
| Code review | 30–45 min | Do you find what matters first, and explain it well? | [code-review.md](code-review.md) |
| Behavioural / leadership | 45–60 min | How do you work with people, handle conflict, and drive outcomes? | [behavioral.md](behavioral.md) |
| Project deep dive | 30–60 min | Can you explain your own decisions and their trade-offs? | Your Liftlog capstone and ADRs |

Some companies merge rounds or add a take-home. The skills are the same.

## Senior vs staff: what changes

Both levels must write correct, idiomatic Rust. The difference is **scope** and **judgement**.

| Dimension | Senior | Staff |
|---|---|---|
| Scope | Owns a service or a major component | Owns outcomes across several teams or systems |
| Technical depth | Explains how Rust features work and when to use them | Explains why they are designed that way and where they break down |
| Design | Produces a sound design for a given problem | Questions the problem, shapes requirements, plans migration and evolution |
| Trade-offs | Names trade-offs when asked | Volunteers them, quantifies them, and states what would change the decision |
| Code review | Finds bugs and explains fixes | Finds systemic causes and changes patterns, tooling, or guidelines |
| Influence | Mentors teammates | Sets technical direction; writes the doc everyone else builds on |
| Ambiguity | Clarifies and executes | Turns an ambiguous business problem into a technical strategy |

In every round, staff candidates are expected to **drive**: they set the agenda, check in with the interviewer, and manage time.

## How to practise alone

You study without a partner, so simulate pressure:

1. **Speak out loud.** For deep-dive questions, answer aloud before opening the outline. Record yourself on your phone for a few questions and listen back. Cut filler.
2. **Time everything.** Live-coding problems have time limits. Use a timer and stop when it rings. Write down what you would have done next.
3. **Write on a blank file.** No IDE completion for live coding practice. Use a plain editor and `cargo check` only when you would naturally compile.
4. **Draw designs on paper** first, then write a one-page summary. Score it with the rubric in [system-design.md](system-design.md).
5. **Review your answers a day later.** Mark questions you could not answer cleanly and repeat them.

## A five-day plan for this folder

| Day | Activity |
|---|---|
| 1 | Deep dive questions 1–28 aloud. Live-coding problems 1 and 2 under time. |
| 2 | Deep dive questions 29–56 aloud (46–56 are staff-level follow-ups). Live-coding problems 3 and 4. |
| 3 | Read the worked Liftlog design and the rubric. Then system design prompt 1 (event-sourced) on paper, 45 minutes. Code review exercise. |
| 4 | System design prompt 2. Behavioural: write five STAR stories. Live-coding problems 5 and 6. |
| 5 | System design prompt 3. Mock "project deep dive" on Liftlog: explain each ADR in two minutes. Remaining live-coding problems. |

Repeat weak areas in the following weeks.

## Liftlog as your portfolio

Interviewers often ask "tell me about something you built". Prepare a 5-minute walkthrough:

1. **The problem:** an event-sourced workout tracker with planning and training contexts.
2. **The architecture:** hexagonal workspace, functional core (`decide`/`evolve`), KurrentDB, Postgres read models.
3. **Two hard problems you solved:** for example, idempotent projections with transactional checkpoints, and schema evolution with upcasting.
4. **One decision you would change:** and why. This shows judgement.
5. **The numbers:** rehydration benchmarks (with and without `session_snapshot-<uuid>` snapshots), CI time, test counts.

Keep the repository clean: green CI, ADRs, a README with a quick start. Interviewers do look.

## Key points

- Loops test depth, coding, design, review, and behaviour. Practise each one deliberately.
- Staff candidates drive: they shape the problem, quantify trade-offs, and plan evolution.
- Practise out loud and under time. Reading answers is not practice.
- Prepare Liftlog as a five-minute story with decisions, numbers, and one regret.
