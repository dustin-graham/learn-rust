# Lesson 8: Lifetimes

## What you will learn

- Explain what a lifetime annotation means and what it does not mean.
- Apply the three elision rules, and know when you must write lifetimes yourself.
- Write structs that hold references, and their `impl` blocks.
- Read the common lifetime errors: E0106, E0597, E0515.
- Understand `'static` and edition 2024's capture rules for `impl Trait`.

## What a lifetime is

Every reference is valid for some region of the program: its **lifetime**. The borrow checker makes sure no reference outlives the value it points to. Most of the time it infers lifetimes on its own.

A lifetime annotation, like `'a`, does not change how long anything lives. It *describes a relationship* between references, so the compiler can check both sides of a function call.

```rust
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    let a = String::from("deadlift");
    let result;
    {
        let b = String::from("row");
        result = longer(&a, &b);
        assert_eq!(result, "deadlift");
    }
    // `result` is not used after `b` dies, so this compiles.
}
```

Read the signature as: "the returned reference is valid as long as *both* inputs are valid". The caller picks a concrete `'a`: the overlap of the two borrows. Inside the function, the compiler checks that you only return something that lives that long.

Without annotations, the compiler cannot know whether the result borrows from `x` or `y`:

```rust,compile_fail
fn longer(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {}
```

```text
error[E0106]: missing lifetime specifier
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
```

> **Coming from Kotlin/Swift/Java:** There is no equivalent. A GC or ARC keeps any referenced object alive as long as someone points at it. Rust has no runtime tracking. Instead, signatures state which inputs an output borrows from, and the compiler proves it at compile time. Think of `'a` as a generic parameter, but for *scopes* instead of types.

## Elision: when you can leave them out

The compiler fills in lifetimes in function signatures using three rules:

1. Each reference parameter gets its own lifetime.
2. If there is exactly one input lifetime, every output reference gets it.
3. If one parameter is `&self` or `&mut self`, every output reference gets the lifetime of `self`.

If the rules do not determine every output lifetime, you must write them.

```rust
// Rule 2: one input, so the output borrows from `line`.
fn first_word(line: &str) -> &str {
    line.split_whitespace().next().unwrap_or("")
}

struct Log {
    lines: Vec<String>,
}

impl Log {
    // Rule 3: the output borrows from `self`, not from `prefix`.
    fn find(&self, prefix: &str) -> Option<&str> {
        self.lines.iter().map(|s| s.as_str()).find(|l| l.starts_with(prefix))
    }
}

fn main() {
    assert_eq!(first_word("  squat 5x5"), "squat");
    let log = Log { lines: vec!["squat 100".into(), "bench 60".into()] };
    assert_eq!(log.find("be"), Some("bench 60"));
}
```

> **Pitfall:** Rule 3 is a guess, and sometimes wrong. If a method returns data that borrows from an *argument* or from data `self` merely points to, write the lifetime explicitly. The `ConfigView::get` example below shows this.

## Three errors you will see

**E0597: borrowed value does not live long enough.** A reference outlives its owner.

```rust,compile_fail
fn main() {
    let r;
    {
        let name = String::from("squat");
        r = &name;
    }
    println!("{r}");
}
```

```text
error[E0597]: `name` does not live long enough
```

**E0515: cannot return reference to local variable.** The function's locals die when it returns.

```rust,compile_fail
fn label(kg: u32) -> &'static str {
    let s = format!("{kg} kg");
    &s
}

fn main() {}
```

```text
error[E0515]: cannot return reference to local variable `s`
```

The fix is to return the owned value: `-> String`. Annotations never extend a lifetime. If the data dies, no annotation can save the reference.

**E0106: missing lifetime specifier.** Shown above. Decide which input the output borrows from, and say so.

## Structs that hold references

A struct that stores a reference needs a lifetime parameter. It says: "an instance cannot outlive the data it borrows".

```rust
struct ConfigView<'a> {
    entries: Vec<(&'a str, &'a str)>,
}

impl<'a> ConfigView<'a> {
    fn parse(source: &'a str) -> Self {
        let entries = source
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(k, v)| (k.trim(), v.trim()))
            .collect();
        ConfigView { entries }
    }

    // Returns `&'a str`: borrowed from the source text, not from `self`.
    fn get(&self, key: &str) -> Option<&'a str> {
        self.entries.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }
}

fn main() {
    let text = String::from("sets = 5\nreps = 3");
    let reps = {
        let view = ConfigView::parse(&text);
        view.get("reps").unwrap()
        // `view` is dropped here, but `reps` borrows from `text`.
    };
    assert_eq!(reps, "3");
}
```

Why `-> Option<&'a str>` and not `-> Option<&str>`? With plain `&str`, rule 3 ties the result to `&self`. Then `reps` could not outlive `view`, and `main` would not compile. Writing `'a` gives callers the longer, true lifetime. This is the kind of detail that separates a good API from an annoying one.

This "view" pattern parses without copying: every string is a slice of the input. It is fast and allocation-light. The cost is the lifetime parameter, which spreads to every type that holds a `ConfigView`.

> **Idiom:** Use borrowed structs for short-lived views: parsers, tokenizers, iterators. Use owned data (`String`, `Vec`) for long-lived domain types like aggregates and events. The capstone's events own their data, because they are stored and passed between threads.

> **Pitfall:** A struct cannot hold a reference to its own field ("self-referential struct"). `struct Doc { text: String, first: &str }` with `first` pointing into `text` is not expressible with plain references. Store an index range (`first: Range<usize>`) instead.

### An iterator that borrows its input

Lifetimes and iterators meet in tokenizers:

```rust
struct Words<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

fn main() {
    let input = String::from("  squat  bench row ");
    let words: Vec<&str> = Words { rest: &input }.collect();
    assert_eq!(words, vec!["squat", "bench", "row"]);
}
```

`Item = &'a str` ties each word to the *input*, not to the `Words` struct. Note that `next` takes `&mut self` with an elided, shorter lifetime. The returned `&'a str` is longer than that borrow. That is allowed because `self.rest` is a `&'a str` you copy out of `self`.

## `'static`

`'static` means "valid for the whole program". Two cases:

- `&'static str`: a reference to data that never dies. String literals are baked into the binary, so `"squat"` is `&'static str`.
- `T: 'static` as a *bound*: the type contains no non-static references. **Owned types such as `String` and `Vec<u8>` satisfy `T: 'static`**. The bound does not mean "lives forever". It means "could live forever, because it borrows nothing".

```rust
fn store<T: std::fmt::Debug + 'static>(value: T) -> Box<dyn std::fmt::Debug> {
    Box::new(value)
}

fn main() {
    let owned = String::from("event");
    let boxed = store(owned); // fine: String borrows nothing
    assert_eq!(format!("{boxed:?}"), "\"event\"");
}
```

You meet `'static` bounds in `thread::spawn`, `Box<dyn Error + Send + Sync + 'static>`, and `tokio::spawn`. Week 3 covers `'static` and lifetime variance in depth.

> **Pitfall:** "Fixing" a lifetime error by changing a parameter to `&'static str`. It compiles for literals, then fails for every runtime string. Fix the ownership instead: return an owned value, or tie the lifetimes correctly.

## Edition 2024: `impl Trait` captures lifetimes

In edition 2024, a return-position `impl Trait` captures *all* generic parameters in scope, including every lifetime. So this compiles without annotations:

```rust
fn evens(values: &[i32]) -> impl Iterator<Item = i32> {
    values.iter().copied().filter(|v| v % 2 == 0)
}

fn main() {
    let v = vec![1, 2, 3, 4];
    assert_eq!(evens(&v).collect::<Vec<_>>(), vec![2, 4]);
}
```

Before edition 2024, you had to write `-> impl Iterator<Item = i32> + '_`. You will see `+ '_` in older code. It still compiles.

Sometimes you want to capture *less*: for example, the result does not borrow from an argument, and callers need to drop that argument early. Use precise capturing syntax, `use<...>`, to list exactly what is captured:

```rust
fn repeat_len(word: &str, times: usize) -> impl Iterator<Item = usize> + use<> {
    let n = word.len();
    std::iter::repeat_n(n, times)
}

fn main() {
    let lengths = {
        let temp = String::from("squat");
        repeat_len(&temp, 2)
        // `temp` dies here. Fine: the iterator captures nothing.
    };
    assert_eq!(lengths.collect::<Vec<_>>(), vec![5, 5]);
}
```

Remove `+ use<>` and the example fails with E0597: the compiler assumes the iterator borrows `temp`.

## Further reading

- [The Rust Book, ch. 10.3: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust Reference: Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)
- [Edition Guide: RPIT lifetime capture rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html)
- [Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md): read after this lesson.

## Key points

- A lifetime annotation describes which inputs an output borrows from. It never extends how long data lives.
- Elision: one input lifetime flows to the output; otherwise `&self` does; otherwise you write it.
- A struct holding references has a lifetime parameter. Return `&'a T` from its methods when the data comes from the source, not from `self`.
- `T: 'static` means "borrows nothing non-static". Owned types satisfy it.
- In edition 2024, `impl Trait` returns capture all lifetimes. Use `use<..>` to capture fewer.
