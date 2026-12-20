# Lesson 10: `serde` and `proptest`

## What you will learn

- Serialize and deserialize structs and enums with `serde` and `serde_json`.
- Control the JSON shape with attributes: tagging, renaming, defaults, skipping.
- Validate on deserialize with `#[serde(try_from = "...")]`.
- Write property-based tests with `proptest`: strategies, properties, and shrinking.

## `serde` in one paragraph

[`serde`](https://serde.rs) separates *data structures* from *data formats*. Your types derive `Serialize` and `Deserialize`. A format crate, such as `serde_json`, does the encoding. The same derive works with JSON, TOML, YAML, MessagePack, and more. Everything is generated at compile time: no reflection, no runtime cost beyond the actual encoding.

```toml
# Cargo.toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Exercise {
    name: String,
    equipment: Option<String>,
    primary_muscles: Vec<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let squat = Exercise {
        name: "Back squat".into(),
        equipment: Some("barbell".into()),
        primary_muscles: vec!["quads".into(), "glutes".into()],
    };

    let json = serde_json::to_string(&squat)?;
    assert_eq!(
        json,
        r#"{"name":"Back squat","equipment":"barbell","primary_muscles":["quads","glutes"]}"#
    );

    let back: Exercise = serde_json::from_str(&json)?;
    assert_eq!(back, squat);
    Ok(())
}
```

> **Coming from Kotlin/Swift:** This is `kotlinx.serialization` with `@Serializable`, or Swift's `Codable`. Like those, the code is generated at compile time. Unlike Jackson or Gson on the JVM, there is no reflection.

`serde_json::Value` is an untyped JSON tree. Use it when the shape is unknown. The `json!` macro builds one. Prefer typed structs everywhere else.

## Shaping the JSON with attributes

Attributes go on the container (struct or enum), on variants, or on fields.

```rust
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlannedExercise {
    exercise_id: String,
    target_sets: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rest_seconds: Option<u32>,
}

fn main() {
    let p = PlannedExercise { exercise_id: "e-1".into(), target_sets: 5, rest_seconds: None };
    assert_eq!(
        serde_json::to_value(&p).unwrap(),
        json!({"exerciseId": "e-1", "targetSets": 5})
    );

    // `default` lets old JSON without the field still parse.
    let old: PlannedExercise =
        serde_json::from_str(r#"{"exerciseId":"e-1","targetSets":3}"#).unwrap();
    assert_eq!(old.rest_seconds, None);
}
```

The ones you will use most:

| Attribute | Effect |
|---|---|
| `rename_all = "camelCase"` | Rename every field (or variant). |
| `rename = "..."` | Rename one field or variant. |
| `default` | Use `Default::default()` if the field is missing. |
| `skip_serializing_if = "Option::is_none"` | Omit the field when the function returns true. |
| `deny_unknown_fields` | Reject extra fields instead of ignoring them. |
| `transparent` | Serialize a one-field struct as its inner value. |
| `try_from = "T"`, `into = "T"` | Convert through another type. |

## Enums: choosing a tag

How should `enum Event { SetLogged { .. }, SessionCompleted }` look in JSON? `serde` offers four representations. For events, **adjacent tagging** is a good fit: the type name and the payload are separate fields, just as an event store keeps them.

```rust
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
enum SessionEvent {
    SessionStarted { session_id: String },
    SetLogged { set_number: u32, reps: u32 },
    SessionCompleted,
}

fn main() {
    let e = SessionEvent::SetLogged { set_number: 1, reps: 5 };
    assert_eq!(
        serde_json::to_value(&e).unwrap(),
        json!({"type": "SetLogged", "data": {"set_number": 1, "reps": 5}})
    );
    assert_eq!(
        serde_json::to_value(SessionEvent::SessionCompleted).unwrap(),
        json!({"type": "SessionCompleted"})
    );
    let _ = SessionEvent::SessionStarted { session_id: "s-1".into() };
}
```

In KurrentDB the event type and the payload are separate fields of a stored event. Week 4 writes `"type"` into the event type and `"data"` into the body. Real capstone events also carry their aggregate id in every payload (`capstone/docs/event-catalog.md`). This example omits it to stay short.

The other options:

- **Externally tagged** (the default): `{"SetLogged": {"set_number": 1, "reps": 5}}`.
- **Internally tagged**, `#[serde(tag = "type")]`: `{"type": "SetLogged", "set_number": 1, "reps": 5}`. It does not work with tuple variants.
- **Untagged**, `#[serde(untagged)]`: no tag; serde tries each variant in order. Slow and error messages are poor. Avoid it for events.

> **Pitfall:** Event type names are stored forever. If the name comes from the Rust variant name, renaming the variant silently breaks every stored event. Pin the name: add an explicit `#[serde(rename = "SetLogged")]`, or a golden test that asserts the exact JSON. Do both in the capstone.

## Validate while deserializing

`#[derive(Deserialize)]` on a newtype with a private field would let JSON build an invalid value. That bypasses your "parse, don't validate" constructor. Route deserialization through `TryFrom` instead:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "i64", into = "i64")]
struct Reps(u16);

impl TryFrom<i64> for Reps {
    type Error = String;

    fn try_from(n: i64) -> Result<Self, Self::Error> {
        match u16::try_from(n) {
            Ok(v @ 1..=100) => Ok(Reps(v)),
            _ => Err(format!("reps must be 1 to 100, got {n}")),
        }
    }
}

impl From<Reps> for i64 {
    fn from(r: Reps) -> i64 {
        i64::from(r.0)
    }
}

fn main() {
    assert_eq!(serde_json::to_string(&Reps(5)).unwrap(), "5");
    assert_eq!(serde_json::from_str::<Reps>("8").unwrap(), Reps(8));

    let err = serde_json::from_str::<Reps>("0").unwrap_err();
    assert!(err.to_string().contains("reps must be 1 to 100"));
}
```

The `TryFrom::Error` type must implement `Display`. The message becomes the deserialization error. `into = "i64"` requires `Clone` and `From<Reps> for i64`.

## Property-based testing with `proptest`

An example test checks one input you thought of. A **property test** states a rule that must hold for *all* inputs. The framework generates hundreds of random inputs and checks the rule for each one. When it finds a failure, it **shrinks** the input to a minimal failing case.

```toml
[dev-dependencies]
proptest = "1"
```

```rust
use proptest::prelude::*;

fn encode(values: &[u8]) -> Vec<(u8, usize)> {
    let mut out: Vec<(u8, usize)> = Vec::new();
    for &v in values {
        match out.last_mut() {
            Some((last, count)) if *last == v => *count += 1,
            _ => out.push((v, 1)),
        }
    }
    out
}

fn decode(runs: &[(u8, usize)]) -> Vec<u8> {
    runs.iter().flat_map(|&(v, n)| std::iter::repeat_n(v, n)).collect()
}

proptest! {
    #[test]
    fn decode_inverts_encode(values in prop::collection::vec(any::<u8>(), 0..100)) {
        prop_assert_eq!(decode(&encode(&values)), values);
    }

    #[test]
    fn runs_never_touch_equal_values(values in prop::collection::vec(0u8..3, 0..50)) {
        let runs = encode(&values);
        for w in runs.windows(2) {
            prop_assert_ne!(w[0].0, w[1].0);
        }
    }
}

fn main() {}
```

The pieces:

- `proptest! { #[test] fn name(x in STRATEGY) { ... } }` declares a test that runs 256 cases by default.
- A **strategy** describes how to generate values. `any::<u8>()`, ranges like `0u8..3`, regexes like `"[a-z]{1,8}"`, and `prop::collection::vec(strategy, size_range)`.
- `prop_assert!` and `prop_assert_eq!` report failures so that proptest can shrink. Plain `assert!` works too, but less well.
- On failure, proptest prints the minimal input and saves the seed in `proptest-regressions/`. Commit that folder: the failing case then reruns on every test run.

### Building strategies for your types

Combine strategies with `prop_map`, tuples, and `prop_oneof!`:

```rust
use proptest::prelude::*;

#[derive(Debug, Clone, PartialEq)]
enum Command {
    AddExercise { name: String, sets: u8 },
    RemoveExercise { index: usize },
    Publish,
}

fn any_command() -> impl Strategy<Value = Command> {
    prop_oneof![
        ("[a-z]{1,10}", 1u8..=10).prop_map(|(name, sets)| Command::AddExercise { name, sets }),
        (0usize..5).prop_map(|index| Command::RemoveExercise { index }),
        Just(Command::Publish),
    ]
}

proptest! {
    #[test]
    fn sets_are_in_range(commands in prop::collection::vec(any_command(), 0..20)) {
        for c in commands {
            if let Command::AddExercise { sets, name } = c {
                prop_assert!((1..=10).contains(&sets));
                prop_assert!(!name.is_empty());
            }
        }
    }
}

fn main() {}
```

`Just(value)` is a strategy that always yields `value`. Generating *sequences of commands* like this is the core of the capstone's property tests.

### Properties worth testing

You rarely know the exact output for a random input. You know rules. Common shapes:

- **Round trip:** `decode(encode(x)) == x`. Serialization is the classic case.
- **Oracle:** your function agrees with a slow, obviously-correct version (`merge_sort(v) == { v.sort(); v }`).
- **Invariant:** after any sequence of operations, a rule still holds (a queue's length never goes negative; set numbers are unique).
- **Model-based:** your structure behaves like a simple model (`TwoStackQueue` vs `VecDeque`).
- **Determinism:** the same input always gives the same output. Event replay depends on this.

> **Pitfall:** Re-implementing the function inside the property. `prop_assert_eq!(volume(s), s.kg * s.reps)` only proves you wrote the same code twice. Test relationships, not formulas.

## Further reading

- [serde.rs](https://serde.rs): read "Attributes" and "Enum representations".
- [serde_json docs](https://docs.rs/serde_json)
- [The proptest book](https://proptest-rs.github.io/proptest/intro.html)
- [Choosing properties for property-based testing](https://fsharpforfunandprofit.com/posts/property-based-testing-2/) (F# examples; the patterns transfer directly).

## Key points

- `serde` derives generate serialization at compile time. Format crates like `serde_json` do the encoding.
- Attributes shape the JSON. For events, adjacent tagging (`tag = "type", content = "data"`) separates type name and payload.
- Event type names are a permanent contract. Pin them and test the exact JSON.
- Use `#[serde(try_from = "...")]` so deserialization cannot bypass your validated constructors.
- `proptest` checks rules over generated inputs and shrinks failures. Test round trips, oracles, invariants, and determinism.
