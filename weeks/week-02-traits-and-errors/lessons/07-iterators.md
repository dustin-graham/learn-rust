# Lesson 7: Iterators

## What you will learn

- Explain the `Iterator` trait and why iterators are lazy.
- Choose between `iter()`, `iter_mut()`, and `into_iter()`.
- Chain adapters (`map`, `filter`, `flat_map`, `scan`, `zip`, ...) and consumers (`collect`, `fold`, `sum`, ...).
- Implement `Iterator` for your own type.
- Write an extension trait that adds an adapter to every iterator.

## One method: `next`

```text
// Simplified from the standard library.
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // ... plus about 75 default methods built on `next`.
}
```

That is nearly the whole trait. `next` returns `Some(item)` until the iterator is exhausted, then `None`. Every adapter is a default method on top of `next`. `Item` is an associated type: an iterator yields one kind of item.

## Three ways to iterate a collection

```rust
fn main() {
    let mut weights = vec![60, 80, 100];

    // iter(): yields &T. The Vec is borrowed and still usable.
    let total: i32 = weights.iter().sum();
    assert_eq!(total, 240);

    // iter_mut(): yields &mut T. Change elements in place.
    for w in weights.iter_mut() {
        *w += 5;
    }
    assert_eq!(weights, vec![65, 85, 105]);

    // into_iter(): yields T. The Vec is consumed.
    let labels: Vec<String> = weights.into_iter().map(|w| format!("{w} kg")).collect();
    assert_eq!(labels[0], "65 kg");
    // weights is gone here.
}
```

A `for` loop calls `into_iter()` on what you give it. So `for w in &v` iterates `&T`, `for w in &mut v` iterates `&mut T`, and `for w in v` consumes `v`. The trait behind this is `IntoIterator`. Accept `impl IntoIterator<Item = T>` in your functions so callers can pass a `Vec`, an array, a slice iterator, or a chain.

## Laziness

Adapters do nothing until a consumer pulls items.

```rust
fn main() {
    let mut calls = 0;
    let doubled = (1..=3).map(|x| {
        calls += 1;
        x * 2
    });
    // Nothing has run yet. `doubled` is just a struct describing the work.
    let v: Vec<i32> = doubled.collect();
    assert_eq!(v, vec![2, 4, 6]);
    assert_eq!(calls, 3);
}
```

A chain like `.filter(..).map(..).take(5)` compiles into one loop. There is no intermediate `Vec` per step. With monomorphization and inlining, iterator code usually compiles to the same machine code as a hand-written loop.

> **Pitfall:** An adapter chain with no consumer does nothing. The compiler warns: `unused Map that must be used ... iterators are lazy and do nothing unless consumed`. If you want side effects only, use a `for` loop or `for_each`.

> **Coming from Kotlin/Java/Swift:** Rust iterators behave like Kotlin `Sequence`, Java `Stream`, or Swift `LazySequence`. They are not eager like Kotlin's `List.map`. Unlike Java streams, a Rust iterator is a plain struct on the stack. There is no allocation unless you `collect`.

## The adapters you will use daily

```rust
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Set {
    exercise: &'static str,
    kg: f64,
    reps: u32,
}

fn main() {
    let sets = vec![
        Set { exercise: "squat", kg: 100.0, reps: 5 },
        Set { exercise: "bench", kg: 60.0, reps: 8 },
        Set { exercise: "squat", kg: 110.0, reps: 3 },
    ];

    // filter + map + sum
    let squat_volume: f64 = sets
        .iter()
        .filter(|s| s.exercise == "squat")
        .map(|s| s.kg * f64::from(s.reps))
        .sum();
    assert_eq!(squat_volume, 830.0);

    // max_by with a float key (f64 is not Ord, so no max_by_key)
    let heaviest = sets.iter().max_by(|a, b| a.kg.total_cmp(&b.kg)).unwrap();
    assert_eq!(heaviest.kg, 110.0);

    // enumerate: index + item
    let numbered: Vec<String> = sets
        .iter()
        .enumerate()
        .map(|(i, s)| format!("{}. {}", i + 1, s.exercise))
        .collect();
    assert_eq!(numbered[2], "3. squat");

    // fold into a map
    let reps_by_exercise = sets.iter().fold(HashMap::new(), |mut acc, s| {
        *acc.entry(s.exercise).or_insert(0) += s.reps;
        acc
    });
    assert_eq!(reps_by_exercise["squat"], 8);

    // any / all / position / find
    assert!(sets.iter().any(|s| s.reps >= 8));
    assert_eq!(sets.iter().position(|s| s.exercise == "bench"), Some(1));

    // zip + windows: weight change between consecutive sets
    let kgs: Vec<f64> = sets.iter().map(|s| s.kg).collect();
    let deltas: Vec<f64> = kgs.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(deltas, vec![-40.0, 50.0]);
    let pairs: Vec<(u32, u32)> = (1..).zip(sets.iter().map(|s| s.reps)).collect();
    assert_eq!(pairs[0], (1, 5));

    // flat_map: one item to many
    let plates: Vec<u32> = [2_u32, 3].iter().flat_map(|&n| std::iter::repeat_n(20, n as usize)).collect();
    assert_eq!(plates.len(), 5);

    // scan: running state, one output per input
    let running: Vec<u32> = sets
        .iter()
        .scan(0, |total, s| {
            *total += s.reps;
            Some(*total)
        })
        .collect();
    assert_eq!(running, vec![5, 13, 16]);
}
```

Read the [`Iterator` docs](https://doc.rust-lang.org/std/iter/trait.Iterator.html) once from top to bottom. Knowing what exists is half the skill. Notice the closure signatures: `filter` gets `&Self::Item`, so on `iter()` the closure sees `&&Set`. Auto-deref hides this for field access and method calls. With patterns you sometimes write `|&&x|` or `|x| **x`.

### `collect` is generic over the target

`collect` builds any type that implements `FromIterator`. Tell it the target with a type annotation or turbofish.

```rust
use std::collections::{BTreeSet, HashMap};

fn main() {
    let words = ["squat", "bench", "squat"];

    let unique: BTreeSet<&str> = words.iter().copied().collect();
    assert_eq!(unique.len(), 2);

    let lengths: HashMap<&str, usize> = words.iter().map(|w| (*w, w.len())).collect();
    assert_eq!(lengths["bench"], 5);

    let joined = words.iter().map(|w| w.to_uppercase()).collect::<Vec<_>>().join(",");
    assert_eq!(joined, "SQUAT,BENCH,SQUAT");

    // Collecting Results: stops at the first Err.
    let parsed: Result<Vec<u32>, _> = ["1", "2", "x"].iter().map(|s| s.parse::<u32>()).collect();
    assert!(parsed.is_err());

    let ok: Option<Vec<u32>> = ["1", "2"].iter().map(|s| s.parse().ok()).collect();
    assert_eq!(ok, Some(vec![1, 2]));
}
```

## Implementing `Iterator`

Write a struct that holds the state. Implement `next`. Every adapter then works on it.

```rust
/// Yields the plates per side for a warm-up ramp: 20, 40, 60, ... up to `top`.
struct Ramp {
    next: u32,
    step: u32,
    top: u32,
}

impl Iterator for Ramp {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.next > self.top {
            return None;
        }
        let current = self.next;
        self.next += self.step;
        Some(current)
    }
}

fn main() {
    let ramp = Ramp { next: 20, step: 20, top: 100 };
    assert_eq!(ramp.collect::<Vec<_>>(), vec![20, 40, 60, 80, 100]);

    let big: u32 = Ramp { next: 20, step: 20, top: 100 }.filter(|w| *w >= 60).sum();
    assert_eq!(big, 240);
}
```

> **Pitfall:** After `next` returns `None`, the trait does not require it to keep returning `None`. Most iterators do anyway. If you rely on it for an arbitrary iterator, call `.fuse()`. When you write an iterator, make it return `None` forever once done. That is what users expect.

Two optional methods are worth knowing. `size_hint` lets `collect` pre-allocate. Implementing `DoubleEndedIterator` (`next_back`) enables `.rev()`.

## Returning iterators

Return `impl Iterator<Item = T>` to hide the adapter type:

```rust
fn heavy_sets(kgs: &[f64], min: f64) -> impl Iterator<Item = f64> {
    kgs.iter().copied().filter(move |&kg| kg >= min)
}

fn main() {
    let kgs = [40.0, 100.0, 120.0];
    assert_eq!(heavy_sets(&kgs, 100.0).count(), 2);
}
```

The returned iterator borrows `kgs`. In edition 2024, `impl Trait` in return position automatically captures the lifetimes of the arguments, so no extra annotation is needed. (Older code writes `+ '_` here. Lesson 8 explains.) The `move` is needed for `min`: the closure must own its copy, since `min` dies when the function returns.

## Extension traits: your own adapter

You cannot add methods to `Iterator`. You can add a trait with a blanket impl for every iterator.

```rust
trait EveryNth: Iterator + Sized {
    fn every_nth(self, n: usize) -> std::iter::StepBy<Self> {
        self.step_by(n)
    }
}

impl<I: Iterator> EveryNth for I {}

fn main() {
    let v: Vec<u32> = (0..10).every_nth(3).collect();
    assert_eq!(v, vec![0, 3, 6, 9]);
}
```

`impl<I: Iterator> EveryNth for I {}` is a **blanket impl**: one impl for every type that meets the bound. The `Sized` supertrait is needed because `every_nth` takes `self` by value. The `itertools` crate is built this way. Exercise 5.5 writes a real adapter, with its own struct, the same way.

## Further reading

- [The Rust Book, ch. 13.2: Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [std::iter module](https://doc.rust-lang.org/std/iter/index.html): read the module docs, then skim every method of `Iterator`.
- [Rust by Example: Iterator::any and friends](https://doc.rust-lang.org/rust-by-example/fn/closures/closure_examples.html)

## Key points

- `Iterator` has one required method, `next`. Everything else is a default method.
- `iter()` yields `&T`, `iter_mut()` yields `&mut T`, `into_iter()` yields `T` and consumes.
- Adapters are lazy and allocation-free. Nothing runs until a consumer pulls.
- `collect` builds any `FromIterator` type, including `Result<Vec<_>, _>` and `HashMap`.
- Implement `Iterator` for your own state machines. Add adapters with extension traits and blanket impls.
