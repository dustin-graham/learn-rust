# Week 1 Exercises

**What you will learn**

- Turn each lesson into working code, one small function at a time.
- Read a failing test and let it drive your implementation.
- Feel the borrow checker on real code, not toy examples.
- State the time and space complexity of every algorithm you write.

## How to run

From the repository root or from this folder:

```bash
cargo test -p week01              # every exercise
cargo test -p week01 ownership    # one module (the module name is the filter)
cargo test -p week01 two_sum      # one test name or prefix
cargo clippy -p week01 --all-targets -- -D warnings
```

Every stub calls `todo!()`, so every test fails at first. That is expected. Your job is to make them pass, one exercise at a time.

Rules:

1. Type every line yourself. Do not paste.
2. Do not change the tests or the function signatures.
3. When you finish a module, run `cargo clippy` and fix every warning. Clippy teaches idioms.
4. Some stubs carry `#[allow(clippy::ptr_arg)]`. Delete it once your body is written; the lint will stop firing.
5. Try for 20 minutes before you open a hint. Then open one hint, not all of them.

See [docs/setup.md](../../../docs/setup.md) if `cargo` is not installed yet.

## Exercise list

Do the modules in this order. Each one follows the lesson in brackets.

| # | Module | Exercise | Difficulty | Lesson |
|---|---|---|---|---|
| 1.1 | `basics` | `celsius_to_fahrenheit` | ★☆☆ | 02 |
| 1.2 | `basics` | `sign_label` | ★☆☆ | 02 |
| 1.3 | `basics` | `fizzbuzz` | ★☆☆ | 02 |
| 1.4 | `basics` | `collatz_steps` | ★★☆ | 02 |
| 2.1 | `ownership` | `append_suffix` | ★☆☆ | 03 |
| 2.2 | `ownership` | `merge_into` | ★☆☆ | 03 |
| 2.3 | `ownership` | `total_volume` | ★☆☆ | 04 |
| 2.4 | `ownership` | `split_at_first_zero` | ★★☆ | 04 |
| 2.5 | `ownership` | `longest_non_decreasing_run` | ★★☆ | 04 |
| 3.1 | `strings` | `first_word` | ★☆☆ | 05 |
| 3.2 | `strings` | `count_vowels` | ★☆☆ | 05 |
| 3.3 | `strings` | `capitalize_words` | ★★☆ | 05 |
| 3.4 | `strings` | `truncate_chars` | ★★☆ | 05 |
| 3.5 | `strings` | `is_palindrome` | ★★☆ | 05, fundamentals |
| 4.1 | `structs` | `WorkingSet::new`, `volume` | ★☆☆ | 06 |
| 4.2 | `structs` | `WorkingSet::estimated_one_rep_max` | ★☆☆ | 06 |
| 4.3 | `structs` | `RepCounter` | ★☆☆ | 06 |
| 4.4 | `structs` | `Workout::new`, `add_set`, `set_count`, `total_volume` | ★☆☆ | 06 |
| 4.5 | `structs` | `Workout::heaviest`, `into_sets` | ★★☆ | 06 |
| 5.1 | `enums` | `is_free_weight` | ★☆☆ | 07 |
| 5.2 | `enums` | `BarLoad::to_kg` | ★☆☆ | 07 |
| 5.3 | `enums` | `transition` | ★★☆ | 07 |
| 5.4 | `enums` | `eval_rpn` | ★★★ | 07, 08 |
| 6.1 | `errors` | `average` | ★☆☆ | 08 |
| 6.2 | `errors` | `parse_reps` | ★☆☆ | 08 |
| 6.3 | `errors` | `parse_set` | ★★☆ | 08 |
| 6.4 | `errors` | `parse_sets` | ★★☆ | 08 |
| 6.5 | `errors` | `checked_volume` | ★★☆ | 08 |
| 7.1 | `collections` | `word_frequencies` | ★☆☆ | 09 |
| 7.2 | `collections` | `dedup_preserving_order` | ★☆☆ | 09 |
| 7.3 | `collections` | `group_by_muscle` | ★★☆ | 09 |
| 7.4 | `collections` | `personal_records` | ★★☆ | 09 |
| 8.1 | `algorithms` | `reverse_in_place` | ★☆☆ | fundamentals |
| 8.2 | `algorithms` | `two_sum_sorted` | ★☆☆ | fundamentals |
| 8.3 | `algorithms` | `is_anagram` | ★☆☆ | fundamentals |
| 8.4 | `algorithms` | `two_sum` | ★★☆ | fundamentals |
| 8.5 | `algorithms` | `dedup_sorted_in_place` | ★★☆ | fundamentals |
| 8.6 | `algorithms` | `max_window_sum` | ★★☆ | fundamentals |
| 8.7 | `algorithms` | `longest_unique_substring_len` | ★★★ | fundamentals |

39 exercises. A few use `Option` before lesson 08. You only need to know that `Option<T>` is either `Some(value)` or `None`. Lesson 07 shows that it is a plain enum.

## Hints

### Module 1: basics

<details><summary>Hint 1.1</summary>

Integer literals are not floats. Write `9.0`, not `9`. `celsius * 9 / 5` does not compile: Rust has no implicit `i32` to `f64` conversion.
</details>

<details><summary>Hint 1.2</summary>

`if` is an expression. Each branch is a value: `if n < 0 { "negative" } else if ... { ... } else { ... }`. No semicolons after the string literals.
</details>

<details><summary>Hint 1.3</summary>

`match (n % 3, n % 5)` with arms `(0, 0)`, `(0, _)`, `(_, 0)`, `_`. Order matters: the first matching arm wins. `n.to_string()` turns a number into a `String`. A string literal needs `.to_string()` or `String::from` too, because the return type is `String`.
</details>

<details><summary>Hint 1.4</summary>

You need two mutable locals: the current value and the step count. `while value != 1 { ... }`. You can assign an `if` expression: `value = if value % 2 == 0 { ... } else { ... };`.
</details>

### Module 2: ownership

<details><summary>Hint 2.1</summary>

Add `mut` in front of the parameter name. That changes the local binding, not the signature. `String` has a method that appends a `&str` in place. Then return the same binding.
</details>

<details><summary>Hint 2.2</summary>

`Vec` has a method that appends everything from anything you can iterate. Passing `src` to it by value moves each element. A `for` loop over `src` (not `&src`) works too.
</details>

<details><summary>Hint 2.3</summary>

Loop with `for &(weight, reps) in sets`. The `&` in the pattern copies the tuple out of the reference. Convert `reps` with `f64::from(reps)`; `as f64` also works but `from` cannot lose data, so prefer it.
</details>

<details><summary>Hint 2.4</summary>

Find the index first: `values.iter().position(|&v| v == 0)`. It returns `Option<usize>`. Then slice: `&values[..i]` and `&values[i + 1..]`. An empty slice literal is `&[]`.
</details>

<details><summary>Hint 2.5</summary>

Track two things: where the current run started, and the best run so far (start and length). A run breaks when an element is smaller than the one before it. Use "strictly longer" when you compare, so the first run wins a tie. Slice once at the end.
</details>

### Module 3: strings

<details><summary>Hint 3.1</summary>

`s.split_whitespace()` is an iterator of `&str` slices into `s`. `.next()` gives `Option<&str>`. `.unwrap_or("")` handles the empty case.
</details>

<details><summary>Hint 3.2</summary>

Iterate `s.chars()`. `c.to_ascii_lowercase()` leaves non-ASCII characters alone. `matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')` is a neat test. Finish with `.filter(...).count()`, or a counter in a `for` loop.
</details>

<details><summary>Hint 3.3</summary>

For each word: `let mut chars = word.chars();`. Take `chars.next()` for the first character. `first.to_uppercase()` is an iterator; push each `char` it yields, or call `.collect::<String>()`. Then push the lowercase of the remaining `chars`. Collect words into a `Vec<String>` and call `.join(" ")`.
</details>

<details><summary>Hint 3.4</summary>

`s.char_indices()` yields `(byte_index, char)`. Which character's byte index marks the cut? What does it mean when that character does not exist?
</details>

<details><summary>Hint 3.5</summary>

Normalize first: keep only alphanumeric `char`s and lowercase them. `char::to_lowercase` yields an iterator, so `flat_map` fits. Collect into a `Vec<char>`, then walk two indexes toward each other. Watch out: `v.len() - 1` underflows on an empty `Vec`. Bonus: do it without the `Vec`, using a forward and a reversed iterator.
</details>

### Module 4: structs

<details><summary>Hint 4.1–4.2</summary>

`&self` gives read access to fields: `self.weight_kg`. For 4.2, `match self.reps { 0 => 0.0, 1 => self.weight_kg, reps => ... }`. The last arm binds the value to a new name.
</details>

<details><summary>Hint 4.3</summary>

`increment` needs `&mut self` because it changes `count`. Return the comparison directly: `self.count >= self.goal`.
</details>

<details><summary>Hint 4.4</summary>

`Workout` derives `Default`, so `new` can be `Self::default()`. Or write `Self { sets: Vec::new() }`. `total_volume` can call `volume()` on each set and sum.
</details>

<details><summary>Hint 4.5</summary>

`heaviest`: loop over `&self.sets` and keep `Option<&WorkingSet>`. Replace the current best only when the new weight is strictly greater. That keeps the first on ties. Why not `iter().max_by(...)`? `max_by` returns the *last* maximum on ties, and `f64` is not `Ord`. Both are worth knowing.

`into_sets`: the body is one word. `self` is owned, so you can move the field out.
</details>

### Module 5: enums

<details><summary>Hint 5.1</summary>

Combine arms with `|`: `Equipment::Barbell | Equipment::Dumbbell | Equipment::Kettlebell => true`. List the other three explicitly. If a new variant appears, the compiler forces you to decide. A `_` arm hides that decision.
</details>

<details><summary>Hint 5.2</summary>

`match self { BarLoad::Kg(kg) => *kg, ... }`. `self` is `&BarLoad`, so bindings are references (`&f64`). Dereference with `*`, or let arithmetic handle it: `lb * KG_PER_LB` works on `&f64`.
</details>

<details><summary>Hint 5.3</summary>

`match (status, action)`. Bind fields in patterns: `(SessionStatus::InProgress { sets_logged }, SessionAction::LogSet) => Some(...)`. Add a guard: `(InProgress { sets_logged }, Complete) if sets_logged > 0 => ...`. End with `_ => None`. A local `use SessionStatus::*;` inside the function shortens the arms.
</details>

<details><summary>Hint 5.4</summary>

A `Vec<i64>` is your stack. Pop the right operand first, then the left. `let else` turns a failed `pop` into `return None`. The `checked_*` methods return `Option`, so `?` ends the function on overflow. What must be true about the stack when the tokens run out?
</details>

### Module 6: errors

<details><summary>Hint 6.1</summary>

Return `None` first for an empty slice; otherwise you divide by zero and get `NaN`. `usize` has no lossless `From` conversion to `f64`. Here `as f64` is acceptable: a slice length never reaches 2^53.
</details>

<details><summary>Hint 6.2</summary>

Check for emptiness after trimming. Then `match` on `parse::<u32>()`. A guard (`Ok(n) if ...`) lets you send zero to the same error as a parse failure.
</details>

<details><summary>Hint 6.3</summary>

1. Trim. Reject empty input first.
2. `split_once` returns an `Option`. Turn it into a `Result` with `ok_or`, then `?`.
3. Parse the trimmed weight as `f64`. `"NaN"` and `"inf"` parse successfully: check `is_finite()` and the sign yourself.
4. `parse_reps` reports an empty reps part as `Empty`, but `parse_set` must report `InvalidReps("")`. Use `map_err` to translate only that case, then `?`.
</details>

<details><summary>Hint 6.4</summary>

Loop version: iterate `text.lines()`, skip lines that are blank after trimming, and push each parsed set with `?`.

Iterator version: `filter`, then `map(parse_set)`, then `collect`. Collecting an iterator of `Result<T, E>` into `Result<Vec<T>, E>` stops at the first `Err`.
</details>

<details><summary>Hint 6.5</summary>

`checked_mul` and `checked_add` both return `Option<u32>`. In a function that returns `Option`, `?` unwraps `Some` or returns `None` at once. The loop body fits on one line.
</details>

### Module 7: collections

<details><summary>Hint 7.1</summary>

`word.trim_matches(|c: char| !c.is_alphanumeric())` trims from both ends only. Then `.to_lowercase()` gives a `String` you can use as the key. Check `is_empty()` before inserting.
</details>

<details><summary>Hint 7.2</summary>

`HashSet::insert` returns `true` only for a new value. Use that `bool` as the condition for pushing.
</details>

<details><summary>Hint 7.3</summary>

`entry(key).or_default()` returns `&mut Vec<String>`, and inserts an empty `Vec` the first time. You can call a method on that reference directly. If inference struggles, annotate the map: `HashMap<String, Vec<String>>`.
</details>

<details><summary>Hint 7.4</summary>

With `get_mut`: `Some(best)` gives you `&mut f64`. Compare, then assign through `*best`. With the entry API: `and_modify` updates an existing value, and `or_insert` handles a new key.

`get_mut` accepts a `&str` even though the key is `String`. That works because `String: Borrow<str>`. Week 2 explains `Borrow`.
</details>

### Module 8: algorithms

<details><summary>Hint 8.1</summary>

Two indexes, one at each end. Swap, move both inward, stop when they meet. `len - 1` underflows on an empty slice, so guard that case first.
</details>

<details><summary>Hint 8.2</summary>

`i` at the start, `j` at the end. If the sum is too small, move `i` right. If too large, move `j` left. Stop when `i == j`. Large values can overflow `i32` when added; widen with `i64::from(x)` to be safe.
</details>

<details><summary>Hint 8.3</summary>

Count up for each `char` in `a`, count down for each `char` in `b`, then check every count is zero. Early exit: if the byte lengths differ, the char counts must differ too.
</details>

<details><summary>Hint 8.4</summary>

Store each value's index in a map as you go. For each new value, ask the map for the partner it needs. `target - x` can overflow: `checked_sub` returns `None` when no `i32` partner can exist. Look up *before* you insert, so you never pair an element with itself.
</details>

<details><summary>Hint 8.5</summary>

Everything before `write` is the deduplicated prefix. A `read` index scans the rest and copies a value forward only when it differs from the last kept value. Finish with `truncate`. Handle the empty vector first.
</details>

<details><summary>Hint 8.6</summary>

Sum the first `k` values. Then for `i` in `k..len`: `sum += values[i] - values[i - k]` and track the max.
</details>

<details><summary>Hint 8.7</summary>

Keep a window start and a map from each `char` to the index where you last saw it. Use `char` positions from `enumerate()`, not byte offsets. When you meet a repeat, move the start just past the earlier occurrence, but only if that occurrence is inside the window. `"abba"` fails without that check.
</details>
