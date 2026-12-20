# Lesson 05: `String` and `&str`

**What you will learn**

- The difference between `String` (owned, growable) and `&str` (a borrowed slice of UTF-8).
- Why `&str` is the right parameter type, and how `&String` turns into `&str`.
- Why you cannot index a string with `s[0]`, and how to work with bytes, `char`s, and byte offsets.
- The everyday string API: building, splitting, trimming, parsing, comparing.
- How to choose between `String` and `&str` for fields, parameters, and return values.

## Two string types

| | `String` | `&str` |
|---|---|---|
| Ownership | Owns its bytes | Borrows bytes owned by someone else |
| Storage | Heap buffer (pointer, length, capacity) | Pointer and length (a fat pointer) |
| Mutable? | Yes, if the binding is `mut` | No |
| Typical source | `String::from`, `format!`, `to_string()`, reading input | String literals, slices of a `String` |

Both always hold valid UTF-8. The compiler and standard library guarantee it.

```rust
fn main() {
    let literal: &str = "squat"; // points into the program binary
    let owned: String = String::from("bench"); // heap allocation
    let slice: &str = &owned[1..3]; // "en": borrows from `owned`
    println!("{literal} {owned} {slice}");
}
```

A string literal has type `&'static str`. `'static` means it lives for the whole program. It is baked into the executable.

`&str` is a string slice. It relates to `String` exactly as `&[T]` relates to `Vec<T>`.

> **Coming from Kotlin/Java/Swift:** Those languages have one string type. Rust splits it in two because ownership matters: who frees the bytes? `String` frees them. `&str` never does. Swift's `Substring` is the closest relative of `&str`.

## Take `&str`, return `String`

A function that only reads text should take `&str`:

```rust
fn shout(s: &str) -> String {
    let mut out = s.to_uppercase();
    out.push('!');
    out
}

fn main() {
    let owned = String::from("lift");
    println!("{}", shout("go")); // &'static str
    println!("{}", shout(&owned)); // &String coerces to &str
    println!("{}", shout(&owned[1..])); // a slice
}
```

`&owned` has type `&String`. The compiler converts it to `&str` automatically. This is called **deref coercion**. Week 2 explains the `Deref` trait behind it.

A `&str` parameter accepts literals, `String`s, and slices. A `&String` parameter accepts only `String`s. That is why Clippy flagged `&String` in lesson 04.

A function that builds new text returns `String`. It cannot return `&str` to a local `String`; that reference would dangle.

> **Idiom:** Parameters: `&str`. Return values that create text: `String`. Struct fields: `String` (the struct should own its data). Week 2 shows structs that hold `&str` with lifetimes, and why they are rarer.

## Creating and growing a `String`

```rust
fn main() {
    let a = String::from("dead");
    let b = "lift".to_string();
    let c: String = "s".into();
    let d = "x".to_owned();

    let mut name = String::new();
    name.push_str(&a); // append a &str
    name.push_str(&b);
    name.push('!'); // append a char
    println!("{name} {c} {d}");

    let label = format!("{a}{b} x {}", 5); // the most flexible option
    let joined = ["squat", "bench", "deadlift"].join(", ");
    println!("{label} / {joined}");
}
```

`String::from`, `to_string`, `to_owned`, and `into` all allocate a new `String` from a `&str`. Pick one style. `to_string` and `String::from` are the most common.

The `+` operator works but has an odd signature: `String + &str -> String`. It moves the left side.

```rust
fn main() {
    let a = String::from("pull");
    let b = String::from("up");
    let c = a + "-" + &b; // `a` is moved; `b` is borrowed
    println!("{c} {b}");
}
```

Prefer `format!` when you combine more than two pieces. It is clearer and does not move anything.

## Strings are UTF-8 bytes

`len()` returns the number of **bytes**, not characters.

```rust
fn main() {
    let s = "héllo";
    assert_eq!(s.len(), 6); // 'é' takes 2 bytes
    assert_eq!(s.chars().count(), 5); // 5 chars
    for (byte_index, c) in s.char_indices() {
        println!("{byte_index}: {c}");
    }
}
```

This prints byte offsets `0, 1, 3, 4, 5`. The `é` occupies bytes 1 and 2.

### No indexing by position

```rust,compile_fail
fn main() {
    let s = String::from("squat");
    let first = s[0];
    println!("{first}");
}
```

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:19
  |
3 |     let first = s[0];
  |                   ^ string indices are ranges of `usize`
```

Why? A UTF-8 position is a byte offset, and byte 0 might be half of a character. Finding the *n*th character is O(n), and Rust refuses to hide that cost behind `[]`.

Use one of these instead:

```rust
fn main() {
    let s = "élan";
    let first_char = s.chars().next(); // Some('é')
    let third_char = s.chars().nth(2); // Some('a'): O(n)
    let first_byte = s.as_bytes()[0]; // 0xC3: a u8
    let prefix = &s[..2]; // "é": byte range
    println!("{first_char:?} {third_char:?} {first_byte:#x} {prefix}");
}
```

> **Pitfall:** Slicing with a byte range that cuts a character in half panics at runtime: `&"élan"[..1]` panics with "byte index 1 is not a char boundary". Use `char_indices()` to find safe offsets, or `s.is_char_boundary(i)` to check. Exercise 3.4 makes you do this right.

> **Coming from Java/Kotlin:** `String.length()` counts UTF-16 code units, which is also not the number of characters. Rust is honest about bytes. Neither counts "user-perceived characters" (grapheme clusters). `"🏋️"` is two `char`s in Rust. Use the `unicode-segmentation` crate if you need graphemes.

### ASCII fast paths

Many inputs are ASCII. Methods with `ascii` in their name are cheaper and do not allocate:

```rust
fn main() {
    let unit = "KG";
    assert!(unit.eq_ignore_ascii_case("kg"));
    assert!(unit.is_ascii());
    let mut code = String::from("abc");
    code.make_ascii_uppercase(); // in place, no allocation
    assert_eq!(code, "ABC");
}
```

`to_lowercase()` and `to_uppercase()` handle all of Unicode and return a new `String`.

## The everyday API

Most string work is slicing and splitting. These methods return `&str` slices that borrow from the original. They do not allocate.

```rust
fn main() {
    let line = "  Bench Press, 100x5 ";

    let trimmed = line.trim(); // "Bench Press, 100x5"
    let (name, set) = trimmed.split_once(", ").unwrap();
    let words: Vec<&str> = name.split_whitespace().collect();

    assert_eq!(name, "Bench Press");
    assert_eq!(set, "100x5");
    assert_eq!(words, ["Bench", "Press"]);
    assert!(trimmed.starts_with("Bench"));
    assert!(set.contains('x'));
    assert_eq!(set.find('x'), Some(3)); // a byte offset

    let reps: u32 = set[4..].parse().unwrap();
    assert_eq!(reps, 5);

    for (i, l) in "one\ntwo\r\nthree".lines().enumerate() {
        println!("{i}: {l}"); // handles \n and \r\n
    }

    let fixed = set.replace('x', " × "); // allocates a new String
    println!("{fixed}");
}
```

`parse()` converts text to any type that implements `FromStr`: integers, floats, `bool`, and more. It returns a `Result`, because parsing can fail. `unwrap()` crashes on failure. Lesson 08 shows how to handle errors properly.

The `Vec<&str>` above borrows from `line`. Collecting slices is cheap: no text is copied.

> **Idiom:** Chain slicing methods and allocate once at the end. `s.trim().to_lowercase()` allocates once. `s.to_string().trim().to_string()` allocates twice for nothing.

## Comparing strings

`==` compares content. It works across `String` and `&str`:

```rust
fn main() {
    let owned = String::from("row");
    assert!(owned == "row");
    assert!("row" == owned);
    assert!(owned.as_str() == "row");
    assert!("apple" < "banana"); // lexicographic by bytes
}
```

You cannot `match` a `String` directly against literals. Match on `s.as_str()`:

```rust
fn category(name: &str) -> &'static str {
    match name {
        "squat" | "lunge" => "legs",
        "bench" => "chest",
        _ => "other",
    }
}

fn main() {
    let input = String::from("squat");
    println!("{}", category(input.as_str()));
    println!("{}", category(&input)); // same thing
}
```

## Choosing the type

| Situation | Use |
|---|---|
| Function parameter you only read | `&str` |
| Function that builds new text | return `String` |
| Function that returns part of its input | return `&str` (it borrows from the input) |
| Struct field | `String` |
| Constant text | `&'static str` or `const NAME: &str = "..."` |
| Collecting pieces of a borrowed input | `Vec<&str>` |
| Storing pieces beyond the input's life | `Vec<String>` |

Other string types exist for special cases: `OsString` and `PathBuf` for operating-system strings and paths, `CString` for C interop, and `Cow<str>` for "borrowed or owned" (week 3). You do not need them this week.

Read more: [The Rust Book, chapter 8.2](https://doc.rust-lang.org/book/ch08-02-strings.html), [std::string::String](https://doc.rust-lang.org/std/string/struct.String.html), [primitive str](https://doc.rust-lang.org/std/primitive.str.html).

Now do exercises 3.1–3.5.

## Key points

- `String` owns a growable UTF-8 buffer. `&str` borrows a UTF-8 slice from somewhere else.
- Take `&str` parameters. `&String` coerces to `&str` automatically.
- `len()` counts bytes. Use `chars()` for characters and `char_indices()` for safe byte offsets.
- You cannot index a string by position. Slicing on a non-boundary byte panics.
- Splitting and trimming return borrowed slices and do not allocate. `format!`, `to_string`, and `to_lowercase` do.
- Struct fields should usually be `String`, so the struct owns its data.
