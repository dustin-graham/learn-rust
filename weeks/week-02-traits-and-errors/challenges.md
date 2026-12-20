# Week 2 challenges

## What you will learn

- Apply traits, generics, and lifetimes to open-ended problems without starter code.
- Practise interview-style algorithm problems on stacks, queues, sorting, and trees.
- Make and defend API design decisions in writing.

These are harder than the exercises. There is no starter code and no test suite: write your own tests first, including at least one `proptest` property per challenge. Create a scratch crate (`cargo new --lib week02-challenges`) outside the course workspace, or add a `challenges` module to your own copy of the exercises crate.

Pick at least one this week. Treat the rest as **Stretch**: return to them during week 6 interview preparation. Do the ones marked **Interview** under a 45-minute timer, talking out loud.

## Algorithms

### 1. Min stack (Interview, ★★☆)

Build `MinStack<T: Ord>` with `push`, `pop`, `peek`, and `min`, all O(1). `min` returns the smallest element currently on the stack.

Then answer: what does your `min` return, `&T` or `T`? What does each choice force on callers or on `T`? Could you avoid storing a second copy of each element?

### 2. Daily temperatures with a monotonic stack (Interview, ★★☆)

Given daily best estimated 1RMs in grams, `&[u32]`, return for each day how many days until a strictly better 1RM, or 0 if none. Target O(n). The naive solution is O(n²): write it too, and use it as the oracle in a property test.

### 3. Sliding window maximum (Interview, ★★★)

Given `&[i32]` and a window size `k`, return the maximum of every window. Target O(n) with a `VecDeque` of indices. Then make it generic: `fn window_max<T: Ord + Copy>(..)`. Then make it an iterator adapter: `values.iter().copied().window_max(k)`, with an extension trait.

### 4. K-way merge (★★★)

Merge `k` sorted `Vec<T>` into one sorted `Vec<T>`. First do it by repeated two-way merges. Then do it with a divide-and-conquer split. State the complexity of both in terms of `n` total elements and `k` lists. (Week 3 adds the heap-based version.)

### 5. Search a rotated sorted array (Interview, ★★☆)

A sorted slice was rotated at an unknown pivot: `[30, 40, 50, 10, 20]`. Find a target in O(log n). Write the invariant of your loop as a comment before writing the loop.

### 6. Validate a BST and find the k-th smallest (Interview, ★★☆)

Using a tree of `Option<Box<Node<T>>>`:

- `is_bst(&root) -> bool`. The classic bug is checking only parent-child pairs. Pass bounds down the recursion.
- `kth_smallest(&root, k) -> Option<&T>` with an explicit stack instead of recursion. Then implement `Iterator` for an in-order iterator struct that borrows the tree (`InOrder<'a, T>`). Your `kth_smallest` becomes `iter().nth(k)`.

### 7. Delete from a BST (★★★)

Add `remove(&mut self, value: &T) -> Option<T>` to your `Bst<T>`. Handle the three cases: leaf, one child, two children (replace with the in-order successor). The borrow checker will push back. Use `Option::take` and the cursor pattern from the fundamentals lesson. Property-test it against `BTreeSet`.

## Design katas

### 8. A units library (★★☆)

Design `Mass` with `Kilograms` and `Pounds` so that:

- you cannot add kilograms to pounds without converting,
- `Kilograms(100.0) + Kilograms(2.5)` works through `std::ops::Add`,
- conversion is explicit: `Pounds::from(kg)`,
- `Display` prints `"100.0 kg"` and `"220.5 lb"`.

Then try a generic version: `Mass<U: Unit>` with `PhantomData<U>` and a `Unit` trait that has an associated constant `GRAMS_PER_UNIT`. Write a paragraph: which version would you ship, and why?

### 9. An error-reporting function (★★☆)

Write `fn report(err: &dyn std::error::Error) -> String` that walks the `source()` chain and prints:

```text
error: invalid set on line 3
caused by: invalid reps
caused by: invalid digit found in string
```

Test it with a three-level chain built from `thiserror` types. Then explain why `anyhow` prints `{:#}` on one line and `{:?}` on several.

### 10. Zero-copy CSV view (★★★)

Write `struct CsvView<'a>` that parses CSV text into rows of `&'a str` fields without allocating per field. Support quoted fields containing commas. Fields with escaped quotes (`""`) cannot be a plain sub-slice: return `Cow<'a, str>` for those. (Week 3 covers `Cow` in depth. Read [its docs](https://doc.rust-lang.org/std/borrow/enum.Cow.html) and try.)

Write down the trade-off: what did zero-copy cost you in API ergonomics?

### 11. Typestate builder for a workout plan command (★★☆)

Build `DraftPlanCommandBuilder` so that `.build()` compiles only after both `.plan_id(..)` and `.name(..)` were called, in any order. Use type parameters for "set" and "unset" (`Missing`, `Present<T>`). Compare with a runtime builder that returns `Result`. Which one would you use in a public library, and why?

## Key points

- Write the property test, with a naive oracle, before the clever solution.
- State loop invariants in comments before you write the loop.
- Every design kata ends in a short written trade-off. Practise that: senior interviews grade the reasoning, not just the code.
