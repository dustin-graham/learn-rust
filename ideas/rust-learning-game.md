# A Rust learning game for idle moments

**What this is**

- Ideas for a phone game that helps you learn Rust in 1–5 minute gaps.
- The game adds to the course. It does not replace lessons, exercises or the capstone.
- This is ideation only. Nothing here is built yet.

## Ground rules for every idea

1. **The game makes you think. It never writes code for you.** The course rule is "type every line yourself." So the game asks you to predict, judge, and explain. It never hands you a solution to an exercise.
2. **One thumb.** Taps, swipes and short drags. No typing code on a phone keyboard.
3. **Short rounds.** A round takes 1–5 minutes. You can stop at any card.
4. **Real compiler truth.** When the game says "this fails with E0502," that comes from real `rustc` output. The output is captured at build time with Docker, as the blueprint already does. No compiler runs on the phone.
5. **No spoilers.** Content is tagged by week. By default you only see weeks you have started. The existing progress data in `localStorage` can drive this.
6. **No exercise solutions.** The repo rule "never put solutions in the repo" still holds. Game content comes from lessons, reviews and new puzzles, not from `exercises/`.

## What the course already gives us

A quick count of content that a game can reuse today:

- **48 `rust,compile_fail` blocks** in 29 lesson files. Most have the real error text next to them. Common codes: E0277 (trait bound not met), E0599, E0499, E0382, E0502, E0597, E0373, E0038.
- **About 200 self-check questions** in the `review.md` files. Answers are already inside `<details>`.
- **Senior interview questions** in each review, with "what a strong answer contains."
- **Liftlog docs:** `capstone/docs/domain.md`, `event-catalog.md`, `commands.md`, `example-scenarios.md`.
- **A code-review exercise** in `interview-prep/code-review.md`, with bugs tagged by severity.

The site loads every markdown file at build time with `import.meta.glob`. A small build step can turn these files into game decks.

---

## Idea 1: Borrow Court ("Will it compile?")

**Core loop.** A short snippet appears. Swipe right for "compiles," left for "does not compile." If it fails, tap the line the compiler blames, then pick the error code from three choices. The real `rustc` message then shows, with one sentence of "why."

- **Skills:** ownership, moves, borrowing, NLL, lifetimes, trait bounds, `Send`/`Sync`, object safety.
- **Weeks:** 1–4 mostly. Week 6 for `unsafe` and macro cases.
- **Why it beats flashcards:** You commit to a verdict before you see the answer. Three small decisions per card (compiles? which line? which code?) give partial credit. This trains the instinct you use every day: "the borrow checker will hate this line."
- **Content:** Start with the 48 `compile_fail` blocks. Add "near-miss" twins: the same snippet with one change that makes it compile (for example, the `println!` moved above `push`). Every snippet is checked with `cargo check --message-format=json` in Docker at build time. The JSON gives the exact line, span and code.
- **Effort:** **S** for the first version from existing blocks. **M** with twins and the Docker pipeline.
- **In the site:** A new `#/play/court` route. Score and per-card history go in `localStorage` next to course progress and are part of Export.

## Idea 2: Error Decoder (read rustc backwards)

**Core loop.** You see only a real `rustc` error: code, message, labels and `help:` lines. The source is hidden. Pick which of four snippets produced it. Then pick the best fix from three options, each written as a one-line description, not code.

- **Skills:** reading compiler errors fast. This is the skill that most separates seniors from juniors in Rust.
- **Weeks:** 1–4, plus week 5 (`axum` handler bound errors are famous E0277 walls).
- **Why it beats flashcards:** It reverses the usual direction. You learn what each label (`---- immutable borrow occurs here`) means in code. Long E0277 errors become puzzles, not noise.
- **Content:** The same build-time `rustc` output as Idea 1. Distractor snippets are hand-written to be close, for example E0499 against E0502. Fix options are hand-written.
- **Effort:** **S** once Idea 1's pipeline exists. It is mostly a second mode on the same deck.
- **In the site:** A mode inside Borrow Court.

## Idea 3: Lifetime Lanes (borrow timeline puzzle)

**Core loop.** Code lines stack top to bottom. Each borrow shows as a colored bar from where it starts to its last use. Overlapping red bars are errors. You fix the level with a few moves: drag a line up or down, tap to add a `{ }` scope, or tap a value to `.clone()` it. Fewer moves earn more stars. Each move costs something: `.clone()` costs a star, because the course teaches that cloning to calm the borrow checker is a smell.

- **Skills:** NLL, `&` vs `&mut` overlap, moves vs copies, lifetimes in structs, `RefCell` borrows at runtime (later levels), lock guards held across `.await` (week 4 levels).
- **Weeks:** 1 (lesson 04), 2 (lesson 08), 3 (lessons 03 and 05), 4 (lesson 08).
- **Why it beats flashcards:** You *see* a borrow's lifetime. That is the mental model the course wants you to build. Puzzle games with a move budget are very replayable.
- **Content:** Hand-written levels as small `.rs` files with markup comments. A build step runs `rustc` on the start state and on the target state, to prove the start fails and a solution compiles. Borrow bars are hand-marked or computed from `rustc` spans. Thirty good levels is a solid launch.
- **Effort:** **L.** The drag interaction and the bar layout are the work. The content is slow to write well.
- **In the site:** `#/play/lanes`. Stars per level in `localStorage`.

## Idea 4: Idiom Duel

**Core loop.** Two snippets do the same job. Tap the one a senior reviewer would approve. Then tap the reason from three choices, for example "needless `clone`," "`&String` param should be `&str`," "`unwrap` in library code." Ten duels make a round.

- **Skills:** idioms, Clippy lints, API guidelines, error-handling design (`thiserror` vs `anyhow`), iterator style, `impl Trait` vs `dyn Trait`, `Cow`, `#[non_exhaustive]`.
- **Weeks:** 2, 3, 5, 6. Strongest for interview prep.
- **Why it beats flashcards:** It is the code-review round of the interview in miniature. The "reason" step stops lucky guesses. Both snippets compile, so taste decides, not syntax.
- **Content:** Mostly hand-written pairs, drawn from the course's `> **Idiom:**` and `> **Pitfall:**` callouts. Run `cargo clippy` on both sides at build time. When Clippy flags one side, show the real lint name as a bonus fact.
- **Effort:** **S** for the game. Content is the cost: about 40 good pairs to start.
- **In the site:** `#/play/duel`.

## Idea 5: Interview Round (review questions as a timed panel)

**Core loop.** A question from a `review.md` appears with a 60-second timer. Say your answer in your head or out loud. Then a list of 6–8 claims appears. Tick the claims a strong answer must contain. Some are traps that sound right but are wrong. A spaced-repetition schedule brings weak questions back sooner.

- **Skills:** explaining Rust out loud: ownership, `Send`/`Sync`, `Pin`, cancellation safety, at-least-once delivery, upcasting, and more.
- **Weeks:** all six. The senior interview questions shine here.
- **Why it beats flashcards:** Plain cards let you think "yeah, I knew that." Ticking claims, with traps, checks you really did. The timer copies interview pressure. The traps are taken from real misconceptions, like "`Rc` is thread-safe if you never mutate it."
- **Content:** Questions and answers are generated from the `review.md` files at build time, since the answers are already in `<details>`. The claim lists and traps are hand-written per question, maybe 3–4 true and 2–3 false. Start with the 60 senior interview questions.
- **Effort:** **S** for the engine and spaced repetition. **M** for writing good traps.
- **In the site:** `#/play/interview`. It can also link back to the lesson each answer cites, since answers already say "(Lesson 02)."

## Idea 6: Night Shift at the Liftlog Gym (story campaign)

**Core loop.** You are the on-call engineer for the Liftlog gym app. Each shift is a short chapter with 3–5 tickets. A ticket shows a stream of events and a command. You pick what `decide` returns: which events, or which domain error. Other tickets ask you to predict a projection's state after a replay, or to spot why a projection double-counted after a retry.

- **Skills:** event sourcing thinking: `decide` and `evolve`, typed domain errors, expected revision and optimistic concurrency, idempotent projections, at-least-once delivery, upcasting old event versions, snapshots.
- **Weeks:** 1–2 for `decide`/`evolve` on pure types. 3–4 for stores, revisions and subscriptions. 5–6 for read models, checkpoints and upcasting.
- **Why it beats flashcards:** It is a story with characters, a growing gym and escalating incidents. It drills the capstone's domain rules, so your weekend build gets easier. It never shows Rust code you must write; it asks about behavior, which you then build yourself.
- **Content:** Hand-written chapters based on `capstone/docs/domain.md`, `event-catalog.md` and `example-scenarios.md`. Scenarios could be partly generated from `example-scenarios.md` if its given-when-then format is regular. Unlock chapters as capstone milestones are ticked off.
- **Effort:** **M–L.** The engine is simple: cards with choices. The writing is the work.
- **In the site:** `#/play/gym`. Chapter progress in `localStorage`, unlocked by M1–M6 progress.

## Idea 7: Signature Builder

**Core loop.** A function body is shown with its signature blanked out. You build the signature from tiles: `&`, `&mut`, `'a`, `impl Iterator<Item = …>`, `Box<dyn …>`, `+ Send + 'static`, `-> Result<_, E>`. Submit. The game says "compiles" or shows the real error your choice would cause.

- **Skills:** lifetime annotations and elision, `impl Trait` vs `dyn Trait`, generic bounds, `Send + 'static` for `tokio::spawn`, `?Sized`, error types.
- **Weeks:** 2 (lessons 01, 02, 08), 3 (lessons 05, 08), 4 (lessons 02, 07).
- **Why it beats flashcards:** Every wrong answer gives the real compiler feedback for that exact choice, like a tiny playground. You learn by trying, as with the real compiler, but in seconds.
- **Content:** Hand-written puzzles with a small, fixed tile set. At build time, a script enumerates every tile combination (keep it under ~50 per puzzle) and runs `rustc` on each. The phone only looks up the stored result.
- **Effort:** **M.** The enumeration script and Docker runs are the main work.
- **In the site:** `#/play/signature`.

---

## How the pieces fit in `site/`

All ideas share one shell. Build it once.

- **Route:** a "Play" entry in the sidebar, with `#/play/<game>` routes. On phones the play screen is full-width with large tap targets.
- **Deck format:** JSON decks in `site/src/game/decks/`, built before `vite build`. Each card has an id, a week tag, a lesson link, and its content.
- **Build pipeline:**
  1. A Node script reads course markdown and pulls out `compile_fail` blocks, error blocks and review Q&A.
  2. A Docker step (`rust:1`, as in the blueprint) runs `cargo check --message-format=json` and `cargo clippy` on puzzle files in a new `game/puzzles/` folder. It writes the diagnostics to JSON.
  3. Vite imports the JSON. The phone never compiles anything.
- **Progress:** store game state under its own `localStorage` key. Include it in Export and Import. Use course progress to unlock weeks.
- **Offline and PWA:** the site has no web manifest or service worker today. Adding both makes "Add to Home Screen" work and lets the game run on a plane or in a gym basement. `vite-plugin-pwa` is the easy route; it is a new dev dependency.
- **"Daily set":** a 5-card mix across games, picked by spaced repetition. This is the one-tap entry for idle moments.

## Recommendation

**Build first: Borrow Court (Idea 1, with Error Decoder as its second mode) and Interview Round (Idea 5).**

Reasons:

- **Content exists.** 48 `compile_fail` blocks and about 200 review questions are already written. You can play on day one.
- **They train the core skills.** Reading the borrow checker and explaining Rust out loud are what the interview tests.
- **Small builds.** Both are card games: one shell, swipes and taps. Each is size S.
- **They set up the shared parts.** The deck format, the `rustc`-at-build-time pipeline, the spaced-repetition scheduler and the PWA shell all get built here. Every later idea reuses them.
- **They respect the one rule.** You predict and explain. The game never writes code for you.

**Next, if the first two stick:** Lifetime Lanes (Idea 3) is the most distinctive game and the best teacher of the borrow model, but it is the biggest build. Night Shift (Idea 6) is the most fun if you like story, and it pays off directly in the capstone.

## Decisions (2026-12-19)

- Build Borrow Court (with Error Decoder) and Interview Round first.
- Offline play: yes. The site becomes an installable PWA, so you can read and play on the phone.
- Layout adapts from desktop and tablet down to phone size.
- Content unlocks by week. Every card links back to the lesson to read when you are stuck. Setup and toolchain material (week 1, lesson 1) is left out.
- A Docker `rustc` step in the site build is fine.
- No streaks or daily goals for now.

## Status

Borrow Court, Error Decoder and Interview Round are built into `site/` under the **Play** link (`#/play`).

- Decks: `site/scripts/build-decks.mjs` reads the lessons and reviews and checks every snippet with `rustc` in Docker.
- Game code: `site/src/game/` (decks, scheduler and storage, screens).
- Game state travels with Export, Import and Reset.

## Open questions (answered above)

1. Which ideas do you want to pursue? Is the recommendation right for you?
2. Phone only, or should the play screens also work well on desktop?
3. Is offline play important? If yes, may we add `vite-plugin-pwa` as a dev dependency?
4. Should content unlock by week progress (no spoilers), or should everything be open?
5. Is a Docker `rustc` step in the site build acceptable? It makes `npm run build` need Docker, unless the generated JSON is committed.
6. Do you want streaks or daily goals, or should the game stay low-pressure?
7. For Night Shift: should chapters unlock with capstone milestones M1–M6?
