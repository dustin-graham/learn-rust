# Behavioural and Leadership Interviews

## What you will learn

- What staff-level behavioural rounds measure and how they differ from senior rounds.
- How to structure answers with STAR, and how to make them staff-level.
- Which topics come up most and what a strong story contains for each.
- How to build and rehearse a story bank from your own experience.

## Why this round decides offers

At senior and staff level, technical skill is necessary but not enough. Many candidates pass the coding and design rounds and then fail here. Interviewers want evidence that you multiply the people around you, handle conflict maturely, and make good decisions with incomplete information.

You come from Kotlin, Swift, and Java work. Your leadership stories do not need to be about Rust. They need to be true, specific, and recent.

## STAR, and what to add for staff

**STAR** structures a story:

- **Situation:** context in two or three sentences. Team size, stakes, constraints.
- **Task:** what *you* were responsible for.
- **Action:** what *you* did, step by step. This is 60% of the answer. Say "I", not "we".
- **Result:** measurable outcome. Numbers, dates, what changed afterwards.

For staff level, add two things:

- **Scope:** show influence beyond your own team, without formal authority.
- **Reflection:** what you learned, what you would do differently, how it changed your approach. Staff candidates show self-awareness, not perfection.

Keep each story to 2–3 minutes. Interviewers will ask follow-ups; leave room for them.

### A worked example (structure only)

Use the shape, not the content. Your stories must be your own and true.

> **Situation.** Four mobile teams shipped the same offline-sync logic in Kotlin and Swift. Each had its own conflict bugs. Sync tickets were 30% of support volume.
>
> **Task.** No one owned sync. I was a senior engineer on one of the four teams. I wanted one shared, tested sync core.
>
> **Action.** I collected the last 50 sync tickets and grouped them by root cause: 70% were ordering and duplicate bugs. I built a two-week prototype of an event-log sync core with idempotent operation ids. I wrote a design doc with three options, including "keep four implementations and share a test suite". I reviewed it one-to-one with each team lead before the group meeting, so objections surfaced early. The biggest objection was release risk. I agreed to ship behind a flag, one team first, with rollback criteria we wrote together.
>
> **Result.** Two teams adopted it in one quarter. Sync tickets fell from 30% to 8% of volume. The third team declined, for a good reason I had missed: their app had no offline mode. The fourth adopted it the next quarter.
>
> **Reflection.** I would involve the support team earlier. Their ticket tags would have saved a week of analysis.

Why this reads as staff: the scope crosses teams, the author had no authority, the evidence came first, the rejected options are named, and one team's "no" is reported honestly.

> **Pitfall:** Stories that are only about technical brilliance ("I rewrote it and it was 10× faster") miss the point. Explain how you got agreement, handled risk, and brought people along.

## The core topics

Prepare at least one story for each. Many stories cover several topics; note which.

### 1. Technical direction and influence without authority

*"Tell me about a time you changed the technical direction of a team or organization."*

A strong story contains: a problem others had not framed clearly; how you gathered evidence (prototype, benchmark, incident data); a written proposal (design doc, RFC, ADR); how you handled objections; the decision process; adoption and its measurable effect.

### 2. Disagreement and conflict

*"Describe a time you strongly disagreed with a peer or manager."*

Show that you understood the other side's goals, argued with data, and committed once a decision was made ("disagree and commit"). Avoid stories where you were simply right and the other person was foolish. Interviewers look for respect and for how the relationship ended up.

### 3. Mentoring and growing others

*"How have you helped someone grow?"*

Specifics: who, where they started, what you did (pairing, delegating stretch work, reviewing designs, sponsorship), and where they ended up. Staff level: you created systems that grow many people (guilds, onboarding paths, review guidelines), not only one mentee.

### 4. Ambiguity and prioritization

*"Tell me about a project with unclear requirements."*

Show how you turned ambiguity into a plan: talking to stakeholders, defining success metrics, slicing the work, choosing what not to do, and revisiting as you learned.

### 5. Failure and incidents

*"Tell me about a significant mistake or outage you were part of."*

Own your part. Describe detection, mitigation, communication, root-cause analysis, and the systemic fixes (tests, alerts, process). Blameless framing. What you personally changed afterwards.

Staff signal: you led the response, not only fixed the bug. Say who you put in which role (incident lead, communications, investigation), when you chose to roll back instead of debugging live, and what you told stakeholders and how often. Then name the *class* of failure you removed, for example "no deploy can change two services' schemas at once any more".

### 6. Trade-offs: speed vs quality, build vs buy

*"Tell me about a time you had to ship with known technical debt."*

Show that you made the debt explicit (documented, tracked, with an owner and a trigger for paying it), and explain why it was the right call. Bonus: you came back and paid it.

### 7. Cross-team delivery

*"Describe a project that needed several teams to deliver together."*

Dependencies, alignment, communication cadence, how you handled a team that was behind, and how you kept the goal visible. Staff stories often live here.

### 8. Raising the quality bar

*"How have you improved engineering quality beyond your own code?"*

Examples: introducing CI gates, lint rules, a testing strategy, code review norms, or incident reviews. Include adoption: how you got people to want it, and how you measured the improvement.

### 9. Adopting a new technology

*"Tell me about introducing a new language, framework, or architecture."*

This is where Rust and Liftlog fit. Explain the problem it solved, how you de-risked it (pilot, success criteria, exit plan), training, and the outcome.

Interviewers for Rust roles almost always ask **"Why Rust, and why now?"** A strong answer:

- Names concrete properties you value, tied to work you have done: "Most production bugs I fixed in Kotlin services were nulls, shared mutable state, and unhandled error paths. Rust moves those to compile time."
- Shows you know the costs: learning curve, compile times, a smaller hiring pool, async complexity.
- Uses evidence from Liftlog: "Adding `SetLogged` v2 made the compiler list every match I had to update." "I wrote `unsafe` code, documented its invariants, and checked it with Miri."
- Avoids hype and avoids criticizing your current languages.

If you have no Rust adoption story from work, tell the Liftlog story as a learning project, and pair it with a technology-adoption story from your Kotlin or Swift work.

### 10. Setting technical strategy

*"Where should your team's architecture be in two years, and how would you get there?"*

Staff-only question. Show a current-state diagnosis, a target, and a sequence of steps that each deliver value on their own. Name what you would stop doing. Say how you would know the strategy is wrong.

### 11. Saying no

*"Tell me about a time you pushed back on a request."*

Show how you understood the underlying need, offered alternatives, and preserved the relationship.

## Senior vs staff signals

| Signal | Senior | Staff |
|---|---|---|
| Scope of stories | Own team, own service | Several teams, an organization, a platform |
| Influence | Persuades teammates | Aligns leaders and other teams; writes the reference document |
| Decisions | Makes good technical calls | Frames decisions for others, names trade-offs, creates decision processes |
| People | Mentors individuals | Builds systems that grow many engineers |
| Failure | Fixes the bug and the test | Fixes the class of problem and the process that allowed it |
| Business | Understands project goals | Connects technical strategy to business outcomes and cost |

## Build your story bank

1. List 10–12 situations from the last five years: projects, incidents, conflicts, people you helped.
2. For each, write a STAR outline in about 150 words, with at least one number in the Result.
3. Map stories to the eleven topics above. Fill gaps; each topic needs at least one story.
4. Rehearse out loud. Time yourself: 2–3 minutes each.
5. Prepare for follow-ups: "What would you do differently?", "What did your manager think?", "How did you measure that?", "What was the hardest moment?"

## Questions you should ask them

Interviewers judge your questions too. Good ones for staff roles:

- "What is the biggest technical risk the team faces in the next year?"
- "How are technical decisions made and recorded here?"
- "What does a staff engineer here spend their time on in a typical week?"
- "How does Rust fit into the wider stack? What drove the choice?"
- "What would make someone in this role successful after six months?"

## Key points

- Behavioural rounds decide many senior and staff offers. Prepare as seriously as for coding.
- Use STAR, say "I", quantify results, and add scope and reflection for staff level.
- Prepare one story per core topic; many stories cover several topics.
- Show influence without authority, mature conflict handling, and systemic fixes.
- Rehearse aloud and prepare for follow-up questions.
