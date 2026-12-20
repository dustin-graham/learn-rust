# Lesson 06: Structs, `impl`, and Methods

**What you will learn**

- How to define named-field structs, tuple structs, and unit structs.
- How to write associated functions (constructors) and methods in `impl` blocks.
- What `&self`, `&mut self`, and `self` mean for the caller.
- How `#[derive(...)]` gives you `Debug`, `Clone`, `PartialEq`, and `Default` for free.
- How private fields protect invariants.

## Defining a struct

```rust
#[derive(Debug)]
struct WorkingSet {
    weight_kg: f64,
    reps: u32,
}

fn main() {
    let set = WorkingSet {
        weight_kg: 100.0,
        reps: 5,
    };
    println!("{} kg x {}", set.weight_kg, set.reps);
    println!("{set:?}"); // WorkingSet { weight_kg: 100.0, reps: 5 }
    println!("{set:#?}"); // pretty, multi-line
}
```

A struct is plain data. It has no constructor, no inheritance, and no hidden fields. The struct owns its fields: when the struct is dropped, its fields are dropped.

`#[derive(Debug)]` asks the compiler to write the code that formats the struct with `{:?}`. Add it to nearly every type you define.

> **Coming from Kotlin:** This is close to a `data class`, minus the automatic `equals`, `hashCode`, and `copy`. You opt into each with `derive`. There are no classes and no inheritance in Rust. Shared behaviour comes from traits (week 2).

### Field init shorthand and struct update syntax

```rust
#[derive(Debug, Clone)]
struct PlannedExercise {
    name: String,
    sets: u32,
    reps: u32,
    rest_seconds: u32,
}

fn main() {
    let name = String::from("squat");
    let sets = 5;
    let base = PlannedExercise {
        name, // shorthand for `name: name`
        sets,
        reps: 5,
        rest_seconds: 180,
    };
    let lighter = PlannedExercise {
        name: String::from("front squat"),
        reps: 8,
        ..base.clone() // remaining fields from a clone of `base`
    };
    println!("{base:?}");
    println!(
        "{}: {}x{}, rest {}s",
        lighter.name, lighter.sets, lighter.reps, lighter.rest_seconds
    );
}
```

`..other` fills in the remaining fields. It *moves* those fields out of `other`. If any moved field is not `Copy` (like `name`), `other` becomes partly unusable. Here we clone `base` to keep it whole.

> **Pitfall:** `..base` without `.clone()` would compile here, because only `Copy` fields (`sets`, `rest_seconds`) are taken from `base`. Change which fields you set explicitly and it might start moving `name`. Be deliberate.

## Tuple structs and unit structs

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Kilograms(f64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SetNumber(u32);

#[derive(Debug)]
struct Bodyweight; // a unit struct: no fields

fn main() {
    let load = Kilograms(102.5);
    let n = SetNumber(3);
    println!("{} kg, set {}", load.0, n.0);
    println!("{:?}", Bodyweight);
}
```

A **tuple struct** has unnamed fields. A one-field tuple struct is the **newtype pattern**. `Kilograms` and `f64` have the same memory layout, but the compiler will not let you mix them up. You will use newtypes for ids in the capstone this week. Week 2 covers the pattern in depth.

A **unit struct** has no data. It is useful as a marker type.

## `impl` blocks: associated functions and methods

Behaviour lives in an `impl` block, separate from the data.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct WorkingSet {
    weight_kg: f64,
    reps: u32,
}

impl WorkingSet {
    // Associated function: no `self`. Called as `WorkingSet::new(...)`.
    fn new(weight_kg: f64, reps: u32) -> Self {
        Self { weight_kg, reps }
    }

    // Method: takes `&self`. Called as `set.volume()`.
    fn volume(&self) -> f64 {
        self.weight_kg * f64::from(self.reps)
    }

    // Method that changes the value: takes `&mut self`.
    fn add_rep(&mut self) {
        self.reps += 1;
    }
}

fn main() {
    let mut set = WorkingSet::new(100.0, 5);
    set.add_rep();
    println!("{} kg total", set.volume());
}
```

- `Self` is an alias for the type the `impl` is for.
- `new` is a convention, not a keyword. Rust has no constructors. Any associated function that returns `Self` is one.
- A type can have several `impl` blocks. You will see this with trait implementations in week 2.

> **Coming from Swift:** `&mut self` is Swift's `mutating func`. Associated functions are `static func`. The difference: Rust makes the receiver's ownership explicit, and the caller's `let` vs `let mut` decides whether `&mut self` methods are callable.

## The three receivers

The first parameter decides what the method may do and what the caller gives up.

| Receiver | Means | Caller needs | After the call |
|---|---|---|---|
| `&self` | Read the value | any binding | value unchanged |
| `&mut self` | Change the value | a `let mut` binding | value maybe changed |
| `self` | Take ownership | any binding | value is moved (gone) |

`self` by value is for methods that consume or transform the value:

```rust
#[derive(Debug, Default)]
struct Workout {
    sets: Vec<(f64, u32)>,
}

impl Workout {
    fn add(&mut self, weight_kg: f64, reps: u32) {
        self.sets.push((weight_kg, reps));
    }

    fn set_count(&self) -> usize {
        self.sets.len()
    }

    // Consumes the workout and hands its data to the caller.
    fn into_sets(self) -> Vec<(f64, u32)> {
        self.sets
    }
}

fn main() {
    let mut w = Workout::default();
    w.add(100.0, 5);
    w.add(110.0, 3);
    println!("{} sets", w.set_count());
    let sets = w.into_sets();
    println!("{sets:?}");
    // w.set_count(); // error[E0382]: borrow of moved value: `w`
}
```

> **Idiom:** Name conversions by cost and ownership. `as_*` is a cheap borrow (`as_str`). `to_*` creates a new value from a borrow (`to_string`). `into_*` consumes `self` (`into_sets`). The [API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html#ad-hoc-conversions-follow-as_-to_-into_-conventions-c-conv) define this.

### Method calls borrow automatically

`set.volume()` is sugar for `WorkingSet::volume(&set)`. The compiler adds `&`, `&mut`, or `*` as needed. This is why you rarely write `(&set).volume()`.

That convenience hides borrows. Keep it in mind when you read errors:

```rust,compile_fail
#[derive(Debug, Default)]
struct Workout {
    sets: Vec<u32>,
}

impl Workout {
    fn first(&self) -> &u32 {
        &self.sets[0]
    }
    fn add(&mut self, reps: u32) {
        self.sets.push(reps);
    }
}

fn main() {
    let mut w = Workout::default();
    w.add(5);
    let first = w.first(); // shared borrow of `w`
    w.add(3);              // mutable borrow of `w`
    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `w` as mutable because it is also borrowed as immutable
  --> src/main.rs:19:5
   |
18 |     let first = w.first(); // shared borrow of `w`
   |                 - immutable borrow occurs here
19 |     w.add(3);              // mutable borrow of `w`
   |     ^^^^^^^^ mutable borrow occurs here
20 |     println!("{first}");
   |                ----- immutable borrow later used here
```

`first` returns a reference into `w`, so `w` stays borrowed while `first` is alive. Copy the value out (`let first = *w.first();`) and the error goes away.

## Deriving common behaviour

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct WorkingSet {
    weight_kg: f64,
    reps: u32,
}

fn main() {
    let a = WorkingSet {
        weight_kg: 60.0,
        reps: 10,
    };
    let b = a; // Copy
    assert_eq!(a, b); // PartialEq + Debug (assert_eq! prints both on failure)
    let empty = WorkingSet::default(); // 0.0 kg, 0 reps
    println!("{empty:?}");
}
```

| Derive | Gives you | Needs every field to have it |
|---|---|---|
| `Debug` | `{:?}` formatting | yes |
| `Clone` | `.clone()` | yes |
| `Copy` | implicit copies | yes, and `Clone` too |
| `PartialEq` | `==`, `!=` | yes |
| `Eq` | marks `==` as a full equivalence | yes; floats are not `Eq` because `NaN != NaN` |
| `Default` | `T::default()` | yes |
| `Hash` | use as `HashMap` key | yes |

Week 2 explains each trait. For now: derive `Debug` always, `Clone` and `PartialEq` usually, and the rest when you need them.

> **Pitfall:** You cannot derive `Eq` or `Hash` for a struct with an `f64` field. If you need a weight as a map key, store it in grams as an integer, or wrap it in a newtype with your own rules.

## Private fields protect invariants

Fields are private to their module by default. Lesson 09 covers modules. For now, know that code in other modules can only use what you mark `pub`.

```rust
mod counter {
    #[derive(Debug)]
    pub struct RepCounter {
        count: u32, // private
        goal: u32,  // private
    }

    impl RepCounter {
        pub fn new(goal: u32) -> Self {
            Self { count: 0, goal }
        }
        pub fn count(&self) -> u32 {
            self.count
        }
        pub fn increment(&mut self) -> bool {
            self.count += 1;
            self.count >= self.goal
        }
    }
}

fn main() {
    let mut c = counter::RepCounter::new(2);
    c.increment();
    println!("{}", c.count());
    // c.count = 100; // error[E0616]: field `count` of struct `RepCounter` is private
}
```

Callers cannot set `count` to an invalid value. The type keeps its own rules. This is how you will protect aggregate state in the capstone.

> **Idiom:** Getters are named after the field: `count()`, not `get_count()`. Setters, when you need them, are `set_count()`.

When a type has a `new()` that takes no arguments, Clippy asks you to also implement `Default` (`new_without_default`). `#[derive(Default)]` usually satisfies it.

## Methods versus free functions

Not every function needs to be a method. Use a method when the function is clearly "about" one value and reads or changes its fields. Use a free function when it combines several values equally, or when it is a pure transformation. The capstone's `decide` and `evolve` are free functions: they take a state and a command or event, and neither is "the" receiver.

Read more: [The Rust Book, chapter 5](https://doc.rust-lang.org/book/ch05-00-structs.html), [Rust by Example: structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html).

Now do exercises 4.1–4.5.

## Key points

- Structs are plain data. Behaviour goes in `impl` blocks. There are no constructors, only associated functions such as `new`.
- `&self` reads, `&mut self` changes, `self` consumes. The receiver tells the caller what they give up.
- Method calls borrow automatically, so a returned reference keeps the whole struct borrowed.
- Derive `Debug` always. Derive `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`, `Hash` when the fields allow and you need them.
- Fields are private by default. Private fields plus methods protect invariants.
- Use tuple structs (newtypes) to give distinct types to values like ids and units.
