# Week 1 Challenges

**What you will learn**

- How to apply the week's patterns to problems with no starter code and no tests.
- How to write your own tests from a problem statement, edge cases first.
- How to argue correctness and complexity out loud, as in a live interview.
- How ownership shapes an API when nobody hands you the signature.

These are harder than the exercises. Do them after the exercises, in a scratch crate (`cargo new --lib week01-challenges` outside the repository, or a `challenges` module of your own). Pick at least two: start with the ones marked **Interview classic**. Everything else is **Stretch**: do it if the week leaves time, or come back to it during interview preparation in week 6.

For each challenge:

1. Write the signature first. Choose `&[T]`, `&mut [T]`, `&str`, `String`, `Option`, `Result` deliberately.
2. Write the tests next: normal case, empty input, one element, extremes.
3. Write the brute force in a comment with its complexity. Then write the better version.
4. Time-box: 45 minutes. If you are stuck, write down where, and move on. Come back tomorrow.

---

## Algorithms

### C1. Rotate in place (Interview classic)

Rotate a slice to the right by `k` steps, in place.

```text
[1, 2, 3, 4, 5, 6, 7], k = 3  =>  [5, 6, 7, 1, 2, 3, 4]
```

- Target: O(n) time, O(1) extra space.
- `k` may be larger than the length. The slice may be empty.
- Do not use `rotate_right`. After you finish, read its documentation and compare.

<details><summary>Nudge</summary>

Reversing the whole slice, then reversing two parts, does it. Why does that work? Draw it.
</details>

### C2. Merge into the front

You get `a: &mut Vec<i32>` and `b: &[i32]`, both sorted. Merge `b` into `a` so `a` is sorted.

- First version: allocate a new `Vec` and two-pointer merge. O(n + m) time and space.
- Second version: `a.resize(a.len() + b.len(), 0)` and merge **from the back** with three indexes. O(n + m) time, no extra buffer.
- Explain why merging from the front would overwrite data you still need.

### C3. Container with most water (Interview classic)

Given heights `h: &[u32]`, choose `i < j` to maximize `(j - i) * min(h[i], h[j])`. Return the maximum as `u64`.

```text
[1, 8, 6, 2, 5, 4, 8, 3, 7]  =>  49
```

- Target: O(n) time, O(1) space, with two pointers from the ends.
- The hard part is the proof. Why is it safe to move the pointer at the *shorter* line? Write the argument in a doc comment.
- Why `u64` and not `u32` for the result?

### C4. Three-sum (Stretch)

Return every unique triplet `[a, b, c]` from `nums` with `a + b + c == 0`. Each triplet sorted ascending; the list of triplets sorted.

- Target: O(n²) time. Sort first (you may take `Vec<i32>` by value and sort it), then fix one element and run two-sum on a sorted range.
- Skip duplicates without a `HashSet`. That is the real test.
- What is the brute-force complexity? Can you beat O(n²) by much? (Look up the 3SUM conjecture after you finish.)

### C5. Group anagrams

```text
["eat", "tea", "tan", "ate", "nat", "bat"]  =>  [["eat","tea","ate"], ["tan","nat"], ["bat"]]
```

- Inputs are lowercase ASCII.
- Version A: the key is the word's bytes, sorted. What is the cost per word?
- Version B: the key is a `[u8; 26]` count array. Arrays of `Hash` types implement `Hash`, so `HashMap<[u8; 26], Vec<String>>` works. What is the cost per word now?
- Can you return `Vec<Vec<&str>>` that borrows from the input instead of copying the words? What does the signature look like? (You will need a lifetime annotation: `fn group<'a>(words: &[&'a str]) -> Vec<Vec<&'a str>>`. Week 2 explains it.)
- Make the output order deterministic for your tests without relying on `HashMap` order.

### C6. Longest consecutive run

Given unsorted `nums: &[i32]`, return the length of the longest run of consecutive integers.

```text
[100, 4, 200, 1, 3, 2]  =>  4   // 1, 2, 3, 4
```

- Sorting gives O(n log n). Do it in O(n) with a `HashSet`.
- The trick: only start counting at a number whose predecessor is not in the set. Prove the total work is O(n).
- What happens with `i32::MAX` in the input? Make sure `x + 1` cannot overflow.

### C7. Minimum window substring (hard, Stretch)

Given `s` and `t`, return the shortest substring of `s` that contains every character of `t` (with multiplicity). Return `""` if none.

```text
s = "ADOBECODEBANC", t = "ABC"  =>  "BANC"
```

- Target: O(|s| + |t|) with a variable sliding window and a count map.
- Return `&str`, a slice of `s`. Track byte offsets with `char_indices()` so the answer is correct for Unicode.
- Keep a single `missing: usize` counter so each step is O(1). Explain the invariant.

---

## Design katas

### K1. Plate calculator

A lifter wants a total load in grams on a bar of known weight. Plates come in pairs, one per side.

```text
target = 100_000 g, bar = 20_000 g, plates = [25_000, 20_000, 15_000, 10_000, 5_000, 2_500, 1_250]
=> per side: [25_000, 15_000]
```

- Design the types. Is `plates` a slice of `u32`? A struct with counts per size? What about a limited number of each plate?
- Return `Result<Vec<u32>, PlateError>`. Design `PlateError` as an enum: target below bar weight, odd remainder, impossible with available plates. Include the data a UI would need to show a helpful message.
- Greedy works for standard plates. Find a plate set where greedy fails. What algorithm would you need then? (Hint: this is the coin change problem.)

### K2. Parse workout notation

Parse lines such as:

```text
Back Squat 5x5 @ 100kg
Bench Press 3x8 @ 72.5kg
Pull-up 3x10
```

into `Vec<PlannedLine>` where `PlannedLine { name: String, sets: u8, reps: u16, load_grams: Option<u32> }`.

- Convert kilograms to integer grams without floats: parse `"72.5"` as whole and fractional parts. Reject more than three decimal places.
- Errors: `enum ParseError { ... }` with the **line number** and the bad fragment. Collect *all* errors, not just the first. How does the return type change?
- Take `&str` input. Decide which output fields borrow and which own. Justify it.
- This is the seed of the M3 CLI. Keep it.

### K3. Fixed-size history

Write a struct `RecentLoads` that remembers the last `N` loads in grams (`N` chosen at construction) without `VecDeque`.

- Methods: `new(capacity: usize) -> Self`, `push(&mut self, grams: u32)`, `len(&self) -> usize`, `average(&self) -> Option<u32>`, `latest(&self) -> Option<u32>`.
- Store a `Vec<u32>` and a write index; wrap with `%`.
- `push` must be O(1). `average` may be O(N). Can you make `average` O(1) too? What must you store, and what overflow risk appears?
- What should `new(0)` do? Choose between panicking and returning `Option<Self>`. Write down why.
- Clippy will ask for `is_empty` next to `len` (`len_without_is_empty`). Add it.

### K4. Remove the clones

This function compiles and works. It also clones far too much. Rewrite it so it performs **no** `String` allocations except the ones in the returned `Vec`. Keep the signature's meaning; you may change parameter types.

```rust
use std::collections::HashMap;

pub fn exercises_above(
    log: Vec<(String, u32)>,
    min_grams: u32,
    aliases: HashMap<String, String>,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for entry in log.clone() {
        let name = entry.0.clone();
        let grams = entry.1;
        let canonical = match aliases.clone().get(&name) {
            Some(c) => c.clone(),
            None => name.clone(),
        };
        if grams >= min_grams && !out.contains(&canonical.clone()) {
            out.push(canonical.clone());
        }
    }
    out
}

fn main() {
    let log = vec![("squat".to_string(), 140_000), ("bp".to_string(), 100_000)];
    let mut aliases = HashMap::new();
    aliases.insert("bp".to_string(), "bench press".to_string());
    assert_eq!(
        exercises_above(log, 100_000, aliases),
        ["squat", "bench press"]
    );
}
```

- Should the parameters be owned or borrowed? `&[(String, u32)]`, `&HashMap<String, String>`?
- `out.contains` makes the loop O(n²). Fix that too, but keep the output order.
- Count the allocations before and after. Explain each one that remains.

---

## Key points

- Write the signature and the tests before the body. The signature is a design decision.
- State the brute force and its cost first. Then name the pattern that beats it.
- Prove pointer-moving algorithms: say which candidates each move rules out.
- Errors are enums with the data a caller needs. Collecting all errors changes the return type.
- Most clones disappear when parameters borrow and only the output owns.
