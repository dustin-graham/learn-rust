# Week 3 Challenges

**What you will learn**

- To design data structures where ownership is the hard part, not the algorithm.
- To compare two or three implementations of the same idea and argue the trade-offs.
- To practise the graph and heap patterns that show up in senior interviews.

These problems have no starter code and no tests. Create a scratch crate
(`cargo new --lib w3-challenges`) outside the course workspace. Write your own
tests first. Each challenge lists what "done" means. Pick at least three and
budget about 4–5 hours. Challenges marked **Stretch** go beyond the week's
time budget: do them only after the capstone milestone is done.

## 1. A doubly linked list, three ways (★★★)

Build a `Deque<T>` with `push_front`, `push_back`, `pop_front`, `pop_back`,
`peek_front`, `len`, and an iterator that walks front to back.

1. With `Rc<RefCell<Node<T>>>` forward links and `Weak` back links.
2. With an arena: `Vec<Node<T>>` with `Option<u32>` `prev`/`next` indices and a free list.
3. (Read only, do not write yet.) Read the `std::collections::LinkedList`
   source and note where it uses raw pointers. Week 6 returns to it.

**Done when:** both versions pass the same test suite (write it once as a
macro or a generic test function), and you can explain in five sentences
which is faster, which is easier to get right, and why `iter()` is so much
harder to write for version 1.

## 2. Parallel build plan (★★☆)

Given tasks and dependencies (`Vec<(task, depends_on)>`), return the tasks
grouped into **levels**: level 0 has no dependencies, level 1 depends only on
level 0, and so on. All tasks in one level could run in parallel. Report a
cycle as an error that names at least one task on it.

**Done when:** O(V + E), tested on a diamond, a chain, a forest, and a cycle.
Then extend it: each task has a duration; compute the minimum total time with
unlimited workers (the critical path).

## 3. Word ladder (★★☆)

Given a start word, an end word, and a dictionary, find the length of the
shortest transformation sequence that changes one letter at a time, where
every intermediate word is in the dictionary.

**Done when:** you have a BFS solution, then a faster one that precomputes
"wildcard buckets" (`h*t` → `[hat, hit, hot]`) instead of comparing every
pair. State both complexities.

## 4. A* on a weighted grid (★★★, Stretch)

Extend exercise 3.29: each cell has a cost 1–9 to enter. Find the cheapest
path with Dijkstra, then with A* using Manhattan distance as the heuristic.
Count how many nodes each one pops.

**Done when:** both return the same cost on random grids (write a property
test with `proptest`), and you can explain why the heuristic must never
overestimate.

## 5. A string interner (★★☆)

Exercise names repeat millions of times in an event log. Write an `Interner`
that maps each distinct `&str` to a `Symbol(u32)` and back.

- `intern(&mut self, s: &str) -> Symbol`, `resolve(&self, sym: Symbol) -> &str`.
- Store each string once. Avoid storing it twice (once as a key, once in a `Vec`).

**Done when:** you have measured memory for 1,000,000 interned names drawn
from 200 distinct ones, versus a `Vec<String>`. Then answer: why can
`resolve` return `&str` tied to `&self`, but not `&'static str`? What would you
need to change to return `&'static str` safely, and what does it cost?

## 6. A typed arena that hands out references (★★★, Stretch)

Exercise 3.37 hands out `Id`s. Some programs (compilers, parsers) prefer
plain references: `fn alloc(&self, value: T) -> &T`. Note the `&self`.

Try it with only safe code first, for example a `RefCell<Vec<Vec<T>>>` of
chunks that are never resized. It will not quite work. Find out why. Then read the docs of the `typed-arena` crate (do not add
it) and explain the one `unsafe` step it needs and why it is sound.

**Done when:** you can explain, in writing, the lifetime `'arena` in
`struct Node<'arena> { children: Vec<&'arena Node<'arena>> }`, and why it
lets you build cyclic graphs of references whose nodes all die together.

## 7. Branded indices (★★★, Stretch)

An `Id` from one arena works on any other arena of the same type. Make that
a compile error. Two approaches to research and try:

1. A phantom type parameter per arena (`Arena<T, Tag>`, `Id<Tag>`) with a
   unique marker type per instance.
2. "Generativity" with an invariant lifetime brand: `Arena<'id, T>` and
   `Id<'id>`, where `'id` is made invariant with
   `PhantomData<fn(&'id ()) -> &'id ()>`, and each arena is created inside a
   closure `with_arena(|arena| { ... })`.

**Done when:** a test file shows the misuse failing to compile (use a
`compile_fail` doc test), and you can explain why invariance (lesson 5) is
essential for approach 2.

## 8. Design kata: plugin points (★★☆)

Liftlog wants "PR detectors": rules that look at a logged set and may emit a
`PersonalRecordSet` notification (heaviest weight, most reps at a weight,
best estimated 1RM, most volume in a session). Use the capstone's Epley rule:
`e1rm = w * (1 + reps / 30)` for `reps >= 2`, and `e1rm = w` for one rep.

Write the same feature three ways: an enum of detector kinds, a generic
`Detector` trait used with static dispatch, and `Vec<Box<dyn Detector>>`.

**Done when:** you have a one-page comparison: lines of code, how to add a
fifth rule, how a third-party crate could add a rule, testability, and which
you would ship. Defend your choice as you would in a design review.

## 9. API review (★★☆)

Take your capstone `liftlog-domain` crate from week 2. Walk the
[API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html)
item by item. For each public type, record which common traits it implements
and which it should.

**Done when:** you have a list of at least eight concrete changes, each with
the guideline ID, and you have applied the ones that do not change behaviour.

## Key points

- Ownership design is a skill. Writing the same structure two ways teaches more than writing it once.
- Indices, references with an arena lifetime, and `Rc` each fit a different lifetime story.
- Always state complexity and test against a simple reference implementation.
