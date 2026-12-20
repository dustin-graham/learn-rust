# Week 2 exercises (crate `week02`)

## What you will learn

- Implement traits, generic functions, and trait objects.
- Write the standard and conversion traits by hand.
- Build error types, closures, iterators, and borrowed views.
- Model values with newtypes, typestate, and `serde`.
- Implement classic data structures and algorithms in idiomatic Rust.

## How to work

Every exercise is a stub whose body is `todo!()`. The doc comment above it states the task, examples, constraints, and difficulty. The tests at the bottom of each file define "done".

```bash
cargo test -p week02 generics        # one module
cargo test -p week02 ex2_3           # one exercise (test names start with exN_M)
cargo test -p week02                 # everything
```

Until you implement a stub, its tests fail with `not yet implemented`. That is expected.

Some modules start with `#![allow(unused_variables, dead_code)]`. Delete that line when you finish the module and fix any warnings it reveals. Run `cargo clippy -p week02 --all-targets` before you move on.

A few stubs cannot use a bare `todo!()`, because `todo!()` does not implement `Iterator` or `FnMut`. Those stubs wrap it in a closure or `std::iter::from_fn`. Replace the whole body.

Exercises 7.2 and 7.5 also ask you to add `#[serde(...)]` attributes. Their tests fail until you do, even though the code compiles.

Exercises marked **Stretch** (4.4, 7.4, 8.8) are optional this week. Do them if you finish early, or come back in week 6.

Do not look up solutions. If you are stuck for more than 20 minutes, open one hint, then try again for 20 minutes before opening the next.

## Exercise list

| # | Module | Exercise | Difficulty | Lesson |
|---|---|---|---|---|
| 1.1 | `generics` | `Shape` for `Circle` and `Rect`, default `describe` | ★☆☆ | 1 |
| 1.2 | `generics` | `total_area` over `&[Box<dyn Shape>]` | ★☆☆ | 2 |
| 1.3 | `generics` | `largest<T: Shape>` | ★★☆ | 1, 2 |
| 1.4 | `generics` | `Projection` trait: associated types, default `replay` | ★★☆ | 2 |
| 2.1 | `std_traits` | `Display` and `FromStr` for `Weight` | ★★☆ | 3, 4 |
| 2.2 | `std_traits` | Hand-written `Ord` for `Version` | ★★☆ | 3 |
| 2.3 | `std_traits` | Case-insensitive `PartialEq` and `Hash` for `Tag` | ★★☆ | 3 |
| 2.4 | `std_traits` | `TryFrom<i64> for Reps`, `From<Reps> for u16` | ★☆☆ | 4 |
| 2.5 | `std_traits` | `count_containing` with `AsRef<str>` | ★☆☆ | 4 |
| 2.6 | `std_traits` | `NonEmpty<T>` with `Deref<Target = [T]>` | ★★☆ | 4 |
| 3.1 | `errors` | `ConfigError`: `Display` and `source` by hand | ★☆☆ | 5 |
| 3.2 | `errors` | `parse_set` with `?` and `#[from]` | ★★☆ | 5 |
| 3.3 | `errors` | `parse_log` with line-number context | ★★☆ | 5, 7 |
| 3.4 | `errors` | `summarize` with a boxed application error | ★★☆ | 5 |
| 4.1 | `closures` | `make_counter` returning `impl FnMut` | ★☆☆ | 6 |
| 4.2 | `closures` | `Router` storing `Box<dyn Fn>` | ★★☆ | 6 |
| 4.3 | `closures` | Generic `retry` with `FnMut` | ★★☆ | 6 |
| 4.4 | `closures` | `Lazy<T, F: FnOnce() -> T>` (Stretch) | ★★★ | 6 |
| 5.1 | `iterators` | `volume_by_exercise` with `fold` | ★☆☆ | 7 |
| 5.2 | `iterators` | `top_words` pipeline | ★★☆ | 7 |
| 5.3 | `iterators` | `Fibonacci` iterator that stops before overflow | ★☆☆ | 7 |
| 5.4 | `iterators` | `running_max` returning `impl Iterator` | ★★☆ | 7 |
| 5.5 | `iterators` | `Pairwise` adapter and extension trait | ★★★ | 7 |
| 6.1 | `lifetimes` | `split_key_value` with elided lifetimes | ★☆☆ | 8 |
| 6.2 | `lifetimes` | `longest_common_prefix<'a>` | ★★☆ | 8 |
| 6.3 | `lifetimes` | `Tokenizer<'a>` yielding `&'a str` | ★★★ | 7, 8 |
| 6.4 | `lifetimes` | `ConfigView<'a>` returning `&'a str` | ★★☆ | 8 |
| 7.1 | `modeling` | `Email::parse` | ★☆☆ | 9 |
| 7.2 | `modeling` | `Load` (integer grams) with `#[serde(try_from)]` | ★★☆ | 9, 10 |
| 7.3 | `modeling` | Typestate `Plan<Draft>` / `Plan<Published>` / `Plan<Archived>` | ★★☆ | 9 |
| 7.4 | `modeling` | `validate_set` collecting all errors (Stretch) | ★★★ | 9 |
| 7.5 | `modeling` | Adjacently tagged `SessionEvent`, stable names | ★★☆ | 10 |
| 8.1 | `dsa` | `balanced` brackets | ★☆☆ | fundamentals |
| 8.2 | `dsa` | `eval_rpn` | ★★☆ | fundamentals |
| 8.3 | `dsa` | `TwoStackQueue<T>` | ★★☆ | fundamentals |
| 8.4 | `dsa` | `merge_sort` (stable) | ★★☆ | fundamentals |
| 8.5 | `dsa` | In-place `quicksort` | ★★★ | fundamentals |
| 8.6 | `dsa` | `lower_bound` binary search | ★★☆ | fundamentals |
| 8.7 | `dsa` | `Bst<T>`: insert, contains, height, min, in-order | ★★☆ | fundamentals |
| 8.8 | `dsa` | `Expr` tree: `eval` and `size` (Stretch) | ★★☆ | fundamentals |

40 exercises, 3 of them Stretch. Several tests use `proptest`: they run hundreds of generated cases and print a minimal failing input if your code is wrong.

## Hints

### Module 1: `generics`

**1.1**
<details><summary>Hint</summary>

`describe` is a default method: call `self.name()`, `self.area()`, and `self.perimeter()`. Use `{:.2}` for two decimals.

</details>

**1.2**
<details><summary>Hint</summary>

`shapes.iter()` yields `&Box<dyn Shape>`. Calling `.area()` on it auto-derefs through the `Box`. Finish with `.sum()`.

</details>

**1.3**
<details><summary>Hint</summary>

Keep an `Option<&T>` for the best so far. Replace it only when the new area is *strictly* greater, so ties keep the first. `Iterator::max_by` returns the *last* maximum on ties, so it does not fit directly.

</details>

**1.4**
<details><summary>Hint 1</summary>

`fold(init, f)` takes a closure `f(acc, item) -> acc`. `Self::apply` already has the right shape: `(Self::State, &Self::Event) -> Self::State`. You can pass it by name.

</details>
<details><summary>Hint 2</summary>

Convert `u32` to `i64` with `i64::from(n)`, not `as`.

</details>

### Module 2: `std_traits`

**2.1**
<details><summary>Hint 1 (Display)</summary>

Work in tenths of a kilogram. Adding half a step before integer division rounds half up. Watch the `u32::MAX` test: adding anything to it overflows. Widen to `u64` first.

</details>
<details><summary>Hint 2 (FromStr)</summary>

Trim. Check for empty. Find where the unit starts: `s.trim_end_matches(|c: char| c.is_ascii_alphabetic())` gives you the number part, and its length tells you where to `split_at`. Match the unit with `match unit.trim() { "kg" => ..., "lb" => ..., other => ... }`.

</details>
<details><summary>Hint 3</summary>

Parse the number as `f64` and map the error to `InvalidNumber`. Reject non-finite and negative numbers. Round the gram value, then check it against `u32::MAX` *before* you cast: `as u32` saturates silently.

</details>

**2.2**
<details><summary>Hint</summary>

Tuples are `Ord`: `(self.major, self.minor, self.patch).cmp(&(other.major, ...))`. Chain with `.then_with(|| match (&self.pre, &other.pre) { ... })` and handle the four `Option` combinations.

</details>

**2.3**
<details><summary>Hint</summary>

`str::eq_ignore_ascii_case` for equality. For hashing, loop over `self.0.bytes()` and call `state.write_u8(b.to_ascii_lowercase())`. Why might you also write a terminator byte at the end? (Think about hashing a pair of tags in a tuple.)

</details>

**2.4**
<details><summary>Hint</summary>

`(1..=100).contains(&value)`. Inside the range, the cast to `u16` cannot lose data, but `u16::try_from(value)` plus a range pattern is cleaner: `Ok(n @ 1..=100)`.

</details>

**2.5**
<details><summary>Hint</summary>

Each item is an `S`. `.as_ref()` turns it into a `&str`. Which `str` method checks for a substring, and which iterator method counts the matches?

</details>

**2.6**
<details><summary>Hint</summary>

`head` can index with `[0]` safely: the constructors guarantee at least one element. That is the point of the type. For the comment: what would `list.clear()` do if `DerefMut<Target = Vec<T>>` existed?

</details>

### Module 3: `errors`

**3.1**
<details><summary>Hint</summary>

`match self` in both methods. In `source`, return `Some(source)` for `Invalid { source, .. }`. A `&ParseIntError` coerces to `&(dyn Error + 'static)`.

</details>

**3.2**
<details><summary>Hint 1</summary>

`input.trim().split_once(" x ")` returns `Option<(&str, &str)>`. Convert `None` to an error with `.ok_or_else(|| ParseSetError::BadFormat(..))?`.

</details>
<details><summary>Hint 2</summary>

`str::strip_suffix("kg")` returns `Option<&str>`. After that, `w.trim().parse::<f64>()?` converts the `ParseFloatError` through `#[from]` automatically.

</details>

**3.3**
<details><summary>Hint</summary>

Call `enumerate` *before* you filter out blank and comment lines, so line numbers stay right. Turn each `parse_set` error into a `LineError` with `map_err`. Then `collect()` into a `Result`.

</details>

**3.4**
<details><summary>Hint</summary>

`let sets = parse_log(input)?;` boxes the `LineError`. For the empty case: `return Err("log is empty".into());`. Format volume with `{:.1}`.

</details>

### Module 4: `closures`

**4.1**
<details><summary>Hint</summary>

The closure must own a mutable copy of the counter. Make it a local variable, then capture it with `move`. Return the value from *before* you add `step`.

</details>

**4.2**
<details><summary>Hint</summary>

`on`: `self.routes.push((prefix.into(), Box::new(handler)))`. `dispatch`: `iter().find_map(...)` with `input.strip_prefix(prefix.as_str())`. Call the boxed closure like a function: `handler(rest.trim())`.

</details>

**4.3**
<details><summary>Hint</summary>

The parameter must be `mut op` to call an `FnMut`. Change the signature's `op` to `mut op`: that does not change the function's type. Loop over `1..=max_attempts` and remember the last error, or use `loop` with a counter.

</details>

**4.4**
<details><summary>Hint 1</summary>

Both fields are `Option`s. Which one is `Some` before the first `get`, and which one after?

</details>
<details><summary>Hint 2</summary>

`Option::take` moves the initializer out and leaves `None` behind. Now you own it and can call it. `Option::get_or_insert_with` does most of the work in one call. Borrow `self.init` and `self.value` as separate fields so the borrow checker sees two disjoint borrows.

</details>

### Module 5: `iterators`

**5.1**
<details><summary>Hint</summary>

`BTreeMap::entry(..).or_insert(0.0)` returns a `&mut f64` you can add to. The key must be an owned `String`, so clone the exercise name. Convert `reps` with `f64::from`.

</details>

**5.2**
<details><summary>Hint</summary>

`text.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty())`. Count in a `HashMap<String, usize>`. Collect into a `Vec`, `sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)))`, then `truncate(n)`.

</details>

**5.3**
<details><summary>Hint</summary>

`?` works on `Option` inside `next`: it returns `None` when the current value is gone. After you take the current value, shift the pair forward. Build the new "next" with `checked_add`, which gives `None` on overflow. Trace it by hand for the last two values.

</details>

**5.4**
<details><summary>Hint</summary>

`scan` takes a starting state and a closure `|state, item| -> Option<output>`. Pick a starting state that any `i32` beats or ties. The closure updates the state through `&mut` and returns a copy of it.

</details>

**5.5**
<details><summary>Hint 1</summary>

`pairwise` just builds the struct: `Pairwise { iter: self, prev: None }`.

</details>
<details><summary>Hint 2</summary>

In `next`: if `prev` is `None`, fill it from `self.iter.next()?`. Then get `current` with `self.iter.next()?`. `Option::replace` swaps in `current.clone()` and returns the old previous value.

</details>

### Module 6: `lifetimes`

**6.1**
<details><summary>Hint</summary>

`let (key, value) = line.split_once('=')?;`. Trim both. Return `None` if the key is empty.

</details>

**6.2**
<details><summary>Hint</summary>

Handle the empty list with `split_first` and `let else`. Start with the full length of the first word. For each other word, shrink that length to the number of leading bytes that match (`zip` and `take_while` help). Return a sub-slice of the first word, not of the slice.

</details>

**6.3**
<details><summary>Hint 1</summary>

Work on `let rest = &self.input[self.pos..];`. Skip whitespace with `trim_start()` and compute the new start offset from the length difference.

</details>
<details><summary>Hint 2</summary>

If the first char is a delimiter, the token is 1 byte long. Otherwise find the end with `rest.find(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ','))`. Slice `self.input`, not `rest`, so the result is `&'a str`. Slicing with byte offsets from `find` is always on a char boundary.

</details>

**6.4**
<details><summary>Hint</summary>

`parse`: `source.lines().filter_map(split_key_value).collect()`. `get`: search `self.entries.iter().rev()` and copy the `&'a str` out with `*v`. `keys`: `self.entries.iter().map(|(k, _)| *k)`.

</details>

### Module 7: `modeling`

**7.1**
<details><summary>Hint</summary>

`s.matches('@').count() != 1` detects the `AtSign` case. Then `split_once('@')`. For the domain: `domain.find('.')` is not enough (`"a.b."`?). Check that *some* `.` is at an index `i` with `0 < i < len - 1`, with `char_indices().any(...)`.

</details>

**7.2**
<details><summary>Hint</summary>

`from_kg`: one range check on `kg` catches negatives and values over 1000. NaN fails every comparison, so check `is_finite` too. Round *after* converting to grams. `TryFrom<u32>` only needs the upper bound. Don't forget the attribute on the struct.

</details>

**7.3**
<details><summary>Hint</summary>

Every constructor writes `state: PhantomData`. A transition moves the fields into a new struct: `Plan { name: self.name, exercises: self.exercises, state: PhantomData }`. On failure, `return Err(self)`.

</details>

**7.4**
<details><summary>Hint 1</summary>

Keep one `Vec` of errors. Turn each field into an `Option` of its valid type: `Some` when it parses, `None` after you push its error. Do not use `?`: it would stop at the first error.

</details>
<details><summary>Hint 2</summary>

RPE: multiply by 2. It is valid if the result has no fractional part (`h.fract() == 0.0`) and is in `2.0..=20.0`. `Option<f64>` maps to `Option<Rpe>`; track "invalid" separately from "absent". At the end, `match (load, reps, rpe)` with a guard `if errors.is_empty()`.

</details>

**7.5**
<details><summary>Hint</summary>

The enum attribute is in the doc comment. For `plan_id`, look at the attribute table in Lesson 10: you need one attribute for reading and one for writing. `event_type` is a `match` with `{ .. }` patterns.

</details>

### Module 8: `dsa`

**8.1**
<details><summary>Hint</summary>

Push the *expected closing* bracket when you see an opener. On a closer, `pop()` and compare with `Some(c)`.

</details>

**8.2**
<details><summary>Hint</summary>

Try `tok.parse::<i64>()` first; on success, push. Otherwise check the operator. Pop the right operand first: `let (Some(r), Some(l)) = (stack.pop(), stack.pop()) else { ... }`. Use `checked_add` and friends with `.ok_or(RpnError::Overflow)?`. Check division by zero before `checked_div`.

</details>

**8.3**
<details><summary>Hint</summary>

Refill `outbox` from `inbox` only when `outbox` is empty. Why would refilling at any other time break FIFO order? `len` counts both stacks.

</details>

**8.4**
<details><summary>Hint</summary>

Base case: `len <= 1` returns `items.to_vec()`. Split with `split_at(len / 2)`, recurse, then merge with two indices. Take from the left on ties (`if right[j] < left[i]` takes right, else left).

</details>

**8.5**
<details><summary>Hint 1</summary>

Base case: `len <= 1`. Swap the middle element to the end. Lomuto: `store = 0`; for each `i` before the end, if `items[i] < items[last]`, swap `i` and `store` and increment `store`. Finally swap `store` and `last`.

</details>
<details><summary>Hint 2</summary>

`let (left, right) = items.split_at_mut(store);` then recurse on `left` and on `&mut right[1..]` (skip the pivot).

</details>

**8.6**
<details><summary>Hint</summary>

Keep the invariant from the fundamentals lesson: everything left of `lo` is `< target`, everything at or right of `hi` is `>= target`. Start with the whole slice. When `sorted[mid] < *target`, which bound moves, and to where? What do you return when `lo == hi`?

</details>

**8.7**
<details><summary>Hint 1 (insert)</summary>

The fundamentals lesson shows the cursor pattern for `i32`. Adapt it to `T: Ord` with `value.cmp(&node.value)`. Update `len` only when you really insert.

</details>
<details><summary>Hint 2 (height, in_order)</summary>

Write nested helper functions: `fn height<T>(node: &Option<Box<Node<T>>>) -> usize` and `fn walk<'a, T>(node: &'a Option<Box<Node<T>>>, out: &mut Vec<&'a T>)`. The lifetime on `walk` says the references in `out` point into the tree.

</details>

**8.8**
<details><summary>Hint</summary>

`Expr::Add(a, b) => a.eval()?.checked_add(b.eval()?).ok_or(EvalError::Overflow)`. `checked_neg` catches `-i64::MIN`. `checked_div` returns `None` for both `/ 0` and `i64::MIN / -1`, so test for zero first to pick the right error.

</details>
