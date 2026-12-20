# Fundamentals 1: Complexity, Arrays, Strings, Hash Maps, Two Pointers

**What you will learn**

- How to state the time and space complexity of code, including Rust's hidden costs.
- Why contiguous arrays and slices are fast, and what amortized O(1) `push` means.
- How to treat strings as bytes or `char`s, and when each is correct.
- The three hash map patterns that solve most interview array problems.
- The two-pointer family: opposite ends, read/write, and sliding windows.

Senior interviews still include a live coding round. The problems are rarely hard. What separates candidates is a clean approach: state the brute force, name its complexity, improve it, and handle edge cases out loud. This file teaches the patterns. Module 8 of the exercises practises them.

## Big-O in one page

Big-O describes how cost grows with input size `n`, ignoring constant factors.

| Class | Name | Example |
|---|---|---|
| O(1) | constant | `v[i]`, `v.push(x)` (amortized), `map.get(k)` (average) |
| O(log n) | logarithmic | `v.binary_search(&x)` on a sorted slice, `BTreeMap::get` |
| O(n) | linear | one pass over a slice, `v.contains(&x)` |
| O(n log n) | linearithmic | `v.sort()` |
| O(n²) | quadratic | a loop inside a loop over the same data |
| O(2ⁿ) | exponential | trying every subset |

Rules of thumb:

- Sequential steps **add**: O(n) then O(n) is O(n).
- Nested steps **multiply**: a loop of `n` that calls an O(n) method is O(n²).
- Drop constants and smaller terms: O(3n + 10) is O(n).
- **Space** complexity counts extra memory you allocate, not the input itself.

### Rust makes many costs visible

In Kotlin, `list.contains(x)` inside a loop hides an O(n²). Rust has the same trap, but the type system shows more:

- `.clone()`, `.to_string()`, `.to_vec()`, `format!`, and `collect()` allocate. Inside a loop, each is a per-iteration cost.
- `&str` slicing, `split`, `trim`, and iterating `&v` do not allocate.
- `s.chars().nth(i)` is O(i), because UTF-8 has variable width. Calling it in a loop is O(n²).
- `v.insert(0, x)` and `v.remove(0)` shift every element: O(n).
- `v.contains(&x)` is a linear scan. If you call it in a loop, use a `HashSet`.

```rust
use std::collections::HashSet;

// O(n * m): `contains` scans `banned` for every name.
fn allowed_slow<'a>(names: &[&'a str], banned: &[&str]) -> Vec<&'a str> {
    names
        .iter()
        .copied()
        .filter(|n| !banned.contains(n))
        .collect()
}

// O(n + m): build a set once, then each lookup is O(1) on average.
fn allowed_fast<'a>(names: &[&'a str], banned: &[&str]) -> Vec<&'a str> {
    let banned: HashSet<&str> = banned.iter().copied().collect();
    names
        .iter()
        .copied()
        .filter(|n| !banned.contains(n))
        .collect()
}

fn main() {
    let names = ["squat", "kipping pull-up", "bench"];
    let banned = ["kipping pull-up"];
    assert_eq!(allowed_slow(&names, &banned), allowed_fast(&names, &banned));
}
```

The `<'a>` annotation says "the returned slices borrow from `names`". Week 2 explains lifetime annotations. You can ignore it for now.

## Arrays, slices, and `Vec`

A `[T; N]`, a `Vec<T>`, and a `&[T]` all store elements **contiguously**: one after another in memory. That gives you:

- O(1) indexing: the address of element `i` is `start + i * size_of::<T>()`.
- Cache-friendly scans. The CPU loads memory in 64-byte lines, so the next elements are usually already in cache. A linear scan over a `Vec<u32>` often beats a "faster" algorithm on a linked structure. Week 6 measures this.

### Amortized O(1) push

A `Vec` has a **length** (elements in use) and a **capacity** (slots allocated). When `push` finds no free slot, it allocates a larger buffer (roughly double), copies the elements, and frees the old one.

One `push` can cost O(n). But doubling means the expensive pushes are rare. Over `n` pushes, the total copying is at most about `2n` elements. So the average cost per push is O(1). That is what **amortized** means.

```rust
fn main() {
    let mut v = Vec::new();
    let mut last_cap = v.capacity();
    for i in 0..100 {
        v.push(i);
        if v.capacity() != last_cap {
            println!("len {:>3} -> capacity {}", v.len(), v.capacity());
            last_cap = v.capacity();
        }
    }
    // When you know the size up front, allocate once:
    let exact: Vec<u32> = Vec::with_capacity(100);
    assert!(exact.capacity() >= 100);
}
```

Run it. On current Rust you will see the capacity grow 4, 8, 16, 32, 64, 128. The exact growth is an implementation detail. Only "amortized O(1)" is promised.

> **Idiom:** Use `Vec::with_capacity(n)` when you know the final size. It turns many reallocations into one. Clippy cannot detect this for you.

### In-place algorithms

Interviewers often ask for O(1) extra space. In Rust that means: take `&mut [T]` (or `&mut Vec<T>`) and move elements with `swap`, assignment, and `truncate`. You cannot hold two `&mut` references into the same slice, so work with **indexes**. `v.swap(i, j)` takes indexes for exactly this reason.

## Strings as data

Lesson 05 covered the API. For algorithms, choose the representation first:

| Input | Representation | Why |
|---|---|---|
| Guaranteed ASCII (ids, DNA, most interview problems) | `s.as_bytes()` → `&[u8]` | O(1) indexing, `[u32; 26]` or `[u32; 128]` count tables |
| Any Unicode text | `s.chars()` or a `Vec<char>` | correct for `é` and `🏋` |
| Need slices of the original | `s.char_indices()` | yields valid byte offsets |

Ask the interviewer "Can I assume ASCII?" It is a good question. It shows you know UTF-8.

A fixed array is the fastest frequency table for a small alphabet:

```rust
fn letter_counts(word: &str) -> [u32; 26] {
    let mut counts = [0u32; 26];
    for b in word.bytes() {
        if b.is_ascii_lowercase() {
            counts[usize::from(b - b'a')] += 1;
        }
    }
    counts
}

fn main() {
    let c = letter_counts("deadlift");
    assert_eq!(c[usize::from(b'd' - b'a')], 2);
}
```

`b'a'` is a `u8` literal. `usize::from(u8)` is a lossless conversion, so no `as` is needed. The table is 104 bytes on the stack: no heap allocation, no hashing.

For Unicode, use a `HashMap<char, u32>` instead. Exercise 8.3 asks for the Unicode-correct version.

## Hash maps: three patterns

A `HashMap` gives O(1) average insert and lookup. Worst case is O(n) if many keys collide, which the default SipHash hasher makes very unlikely, even against hostile input. Hashing a key also has a cost proportional to its size: hashing a 1 KB `String` is not free.

Most "make it O(n)" interview answers use one of three patterns.

### 1. Seen-set: "have I met this before?"

```rust
use std::collections::HashSet;

/// Returns the first value that appears twice. O(n) time, O(n) space.
fn first_repeat(values: &[i32]) -> Option<i32> {
    let mut seen = HashSet::new();
    // `insert` returns false when the value was already present.
    values.iter().copied().find(|&v| !seen.insert(v))
}

fn main() {
    assert_eq!(first_repeat(&[3, 1, 4, 1, 5]), Some(1));
    assert_eq!(first_repeat(&[1, 2, 3]), None);
}
```

A `for` loop with an early `return` works too. Clippy prefers `find`, which says "stop at the first match" in one word.

The brute force compares every pair: O(n²) time, O(1) space. Sorting first gives O(n log n) time and changes the order. The set trades memory for time. Say this trade-off out loud in an interview.

### 2. Counting: "how many of each?"

```rust
use std::collections::HashMap;

/// The most frequent value; ties go to the smallest value. O(n) time, O(k) space
/// for k distinct values.
fn mode(values: &[i32]) -> Option<i32> {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &v in values {
        *counts.entry(v).or_insert(0) += 1;
    }
    let mut best: Option<(i32, usize)> = None;
    for (&v, &c) in &counts {
        best = match best {
            Some((bv, bc)) if bc > c || (bc == c && bv < v) => Some((bv, bc)),
            _ => Some((v, c)),
        };
    }
    best.map(|(v, _)| v)
}

fn main() {
    assert_eq!(mode(&[5, 3, 5, 3, 1]), Some(3));
    assert_eq!(mode(&[]), None);
}
```

Note the explicit tie-break. `HashMap` iteration order is random per process. Any answer that depends on it is a bug that shows up only sometimes.

### 3. Complement lookup: "have I seen what I need?"

For "find two elements that combine to a target", store what you have seen, and for each new element look up the partner it needs. This turns an O(n²) pair search into one O(n) pass. Exercise 8.4 (two-sum) is the classic instance. Look up **before** you insert, so an element never pairs with itself.

## Two pointers

Two indexes walk the data in a coordinated way. The total movement is at most `n` steps, so the algorithm is O(n), usually with O(1) extra space.

### Variant A: from both ends toward the middle

Use it on sorted data, or when the problem is symmetric (palindromes, reversal).

```rust
/// Counts pairs (i < j) with values[i] + values[j] < target.
/// `values` must be sorted ascending. O(n) time, O(1) space.
fn count_pairs_below(values: &[i32], target: i32) -> usize {
    if values.is_empty() {
        return 0;
    }
    let (mut lo, mut hi) = (0, values.len() - 1);
    let mut count = 0;
    while lo < hi {
        if values[lo] + values[hi] < target {
            // Every partner between lo+1 and hi also works with lo.
            count += hi - lo;
            lo += 1;
        } else {
            hi -= 1;
        }
    }
    count
}

fn main() {
    assert_eq!(count_pairs_below(&[1, 2, 3, 4], 6), 4); // (1,2) (1,3) (1,4) (2,3)
    assert_eq!(count_pairs_below(&[], 6), 0);
}
```

Why is it correct? When `values[lo] + values[hi] < target`, the sum with any smaller `hi` is smaller still. So `lo` pairs with all of them, and we can retire `lo`. When the sum is too large, `hi` cannot pair with any remaining `lo`, so we retire `hi`. Each step retires one index. Be ready to give this argument: interviewers ask "why does this work?"

> **Pitfall:** `values.len() - 1` on an empty slice underflows. In debug builds that panics; in release it wraps to `usize::MAX`. Guard the empty case first. This is the most common bug in Rust two-pointer code.

### Variant B: read and write pointers

A fast `read` index scans every element. A slow `write` index marks where the next kept element goes. Use it to filter or compact in place.

```rust
/// Moves all zeros to the end, keeping the order of the other values.
/// O(n) time, O(1) space.
fn move_zeros_to_end(values: &mut [i32]) {
    let mut write = 0;
    for read in 0..values.len() {
        if values[read] != 0 {
            values.swap(write, read);
            write += 1;
        }
    }
}

fn main() {
    let mut v = [0, 1, 0, 3, 12];
    move_zeros_to_end(&mut v);
    assert_eq!(v, [1, 3, 12, 0, 0]);
}
```

The invariant: everything before `write` is a kept value, in order. Clippy suggests iterators for many index loops, but not here, because we index two positions at once. Exercise 8.5 uses this variant with `truncate`.

### Variant C: sliding window

Both pointers move in the same direction and bound a **window** `[start, end]`. Keep a running summary of the window (a sum, a count, a set) and update it as elements enter and leave. That avoids recomputing each window from scratch.

- **Fixed size**: the window always holds `k` elements. Add the entering value, subtract the leaving one. Exercise 8.6.
- **Variable size**: grow `end` every step. Shrink `start` while the window breaks a rule. Exercise 8.7.

```rust
/// Length of the shortest run with sum >= target. All values are positive.
/// O(n) time: `start` and `end` each move at most n times.
fn shortest_run_reaching(values: &[u32], target: u32) -> Option<usize> {
    let mut best: Option<usize> = None;
    let mut sum = 0;
    let mut start = 0;
    for end in 0..values.len() {
        sum += values[end];
        while sum >= target {
            let len = end - start + 1;
            best = Some(best.map_or(len, |b| b.min(len)));
            sum -= values[start];
            start += 1;
        }
    }
    best
}

fn main() {
    assert_eq!(shortest_run_reaching(&[2, 3, 1, 2, 4, 3], 7), Some(2)); // [4, 3]
    assert_eq!(shortest_run_reaching(&[1, 1], 5), None);
}
```

The nested `while` looks like O(n²). It is not. `start` only moves forward, so across the whole run the inner loop executes at most `n` times. This is the amortized argument again. Expect an interviewer to probe it.

The "all values are positive" condition matters. With negative values, shrinking the window can increase the sum, and the technique breaks. Recognizing when a pattern does *not* apply is a senior skill.

## An interview routine

Use the same steps for every problem. Say them out loud.

1. **Clarify.** Input size? Sorted? Duplicates? Negative values? ASCII or Unicode? Empty input? What to return when there is no answer?
2. **Brute force.** State it and its complexity in one sentence. Do not code it unless asked.
3. **Optimize.** Name the pattern: seen-set, counting, complement, two pointers, window. State the new complexity and the trade-off.
4. **Code.** Pick types first: `&[T]` or `&mut [T]`, `Option` for "maybe no answer".
5. **Test.** Walk through a normal case and the edges: empty, one element, all equal, extremes like `i32::MAX`.

> **Coming from Kotlin/Java:** In those languages you might write `for (i in 0 until n) for (j in i+1 until n)` and move on. Rust interviewers look for the same algorithm, plus Rust fluency: slices instead of `&Vec`, no needless `clone`, overflow handled with `checked_*`, and `Option` instead of a `-1` sentinel.

Read more: [std::collections performance table](https://doc.rust-lang.org/std/collections/index.html#performance), [Vec capacity and reallocation](https://doc.rust-lang.org/std/vec/struct.Vec.html#capacity-and-reallocation).

Now do module 8 of the exercises. Write the complexity above each solution.

## Key points

- State time and space complexity for every solution. Nested loops multiply; hidden `contains`, `clone`, and `chars().nth` count.
- Contiguous data gives O(1) indexing and fast scans. `push` is amortized O(1); pre-size with `with_capacity`.
- Choose bytes or `char`s on purpose. Ask whether the input is ASCII.
- Hash maps solve "seen it?", "how many?", and "is my partner here?" in O(n) time and O(n) space.
- Two pointers (opposite ends, read/write, sliding window) give O(n) time and O(1) space. Prove the pointers only move forward.
- Guard `len() - 1` on empty input. Never rely on `HashMap` iteration order.
