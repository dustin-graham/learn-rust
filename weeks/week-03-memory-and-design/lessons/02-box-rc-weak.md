# Lesson 2 — `Box`, `Rc`, and `Weak`

**What you will learn**

- When to reach for `Box<T>`: recursive types, trait objects, and large or unsized values.
- How `Rc<T>` gives one value several owners, and what it costs.
- Why `Rc` cycles leak memory, and how `Weak<T>` breaks them.
- The `Rc` helper functions you use in real code: `ptr_eq`, `make_mut`, `into_inner`.

## `Box<T>`: one owner, on the heap

`Box<T>` is a pointer to a heap allocation that it owns. It is exactly one
pointer wide (for sized `T`). When the box drops, it drops the `T` and frees
the memory. You use a `Box` for three reasons.

### 1. Recursive types

An enum's size is the size of its largest variant. A type that contains
itself directly would be infinitely large:

```rust,compile_fail
enum Expr {
    Num(i64),
    Add(Expr, Expr),
}

fn main() {}
```

```text
error[E0072]: recursive type `Expr` has infinite size
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
3 |     Add(Box<Expr>, Box<Expr>),
```

A `Box` has a fixed size, so the recursion stops:

```rust
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b), // &Box<Expr> auto-derefs to &Expr
    }
}

fn main() {
    let e = Expr::Add(Box::new(Expr::Num(2)), Box::new(Expr::Num(3)));
    println!("{}", eval(&e));
}
```

Collections also break recursion. `struct Node { children: Vec<Node> }` is
fine: the `Vec` stores its elements on the heap.

### 2. Trait objects

`dyn Trait` is unsized (lesson 1), so you need a pointer to own one.
`Box<dyn Trait>` is the owning choice: `Vec<Box<dyn Projection>>`,
`Box<dyn Error + Send + Sync>`, `Box<dyn Fn(&str) -> String>`.

### 3. Large values and unsized buffers

Moving a `Box` copies 8 bytes, not the whole value. `Box<[T]>` and `Box<str>`
are like `Vec<T>` and `String` without spare capacity. They are 16 bytes
instead of 24 and signal "this will not grow".

### Moving out of a box

`*boxed` moves the value out of a `Box` (and frees the allocation). This works
only for `Box`; for other smart pointers `*` gives you a place you can borrow
from, not move from.

```rust
fn main() {
    let boxed: Box<String> = Box::new(String::from("Front Squat"));
    let name: String = *boxed; // moves out; `boxed` is gone
    println!("{name}");
}
```

> **Coming from Java/Kotlin:** every object reference in Java is roughly a
> `Box` plus garbage collection plus sharing. In Rust you choose each part.
> `Box` alone gives you indirection with one owner and no counting.

## `Rc<T>`: shared ownership on one thread

Sometimes a value has no single natural owner. A catalog entry is used by many
plans. A persistent list shares its tail with older versions. `Rc<T>`
(reference counted) lets several handles own one heap value. The value is
dropped when the last handle drops.

```rust
use std::rc::Rc;

#[derive(Debug)]
struct Exercise {
    name: String,
}

struct PlannedExercise {
    exercise: Rc<Exercise>,
    sets: u8,
}

fn main() {
    let squat = Rc::new(Exercise { name: "Back Squat".into() });

    let monday = PlannedExercise { exercise: Rc::clone(&squat), sets: 5 };
    let friday = PlannedExercise { exercise: Rc::clone(&squat), sets: 3 };

    println!("owners: {}", Rc::strong_count(&squat)); // 3
    println!("{} x{} / x{}", monday.exercise.name, monday.sets, friday.sets);

    drop(monday);
    println!("owners: {}", Rc::strong_count(&squat)); // 2
}
```

**How it works.** `Rc::new` allocates one block that holds a strong count, a
weak count, and the value. `Rc::clone` increments the strong count and copies
the pointer. It never clones the `Exercise`. Drop decrements; at zero the value
is dropped.

> **Idiom:** write `Rc::clone(&x)`, not `x.clone()`. Both do the same thing,
> but the first tells readers "cheap pointer copy", not "deep clone".

### What `Rc` does not give you

1. **No mutation.** `Rc<T>` only hands out `&T`. Many owners plus `&mut` would
   break the aliasing rules. To mutate shared data, put a `Cell` or `RefCell`
   inside (lesson 3).
2. **No threads.** The count is a plain integer, not atomic. `Rc` is `!Send`;
   the compiler stops you from moving it to another thread. `Arc<T>` is the
   thread-safe version with atomic counts (lesson 3, week 4).

> **Coming from Swift:** `Rc` is ARC without the atomics, and `Weak` is a
> `weak` reference. Swift makes every class reference atomic and counted.
> Rust makes you opt in, and lets you choose the cheaper non-atomic version
> when you stay on one thread.

### Useful `Rc` functions

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(vec![1, 2, 3]);
    let b = Rc::clone(&a);
    assert!(Rc::ptr_eq(&a, &b)); // same allocation?

    // make_mut: clone-on-write. Clones the Vec only if it is shared.
    let mut c = Rc::clone(&a);
    Rc::make_mut(&mut c).push(4); // shared, so this clones first
    assert_eq!(*a, vec![1, 2, 3]);
    assert_eq!(*c, vec![1, 2, 3, 4]);

    // into_inner: take the value out if this is the last strong handle.
    drop(b);
    let v: Option<Vec<i32>> = Rc::into_inner(a);
    assert_eq!(v, Some(vec![1, 2, 3]));
    println!("ok");
}
```

`Rc::make_mut` gives cheap snapshots: share freely, clone only when someone
writes. `Rc::into_inner` lets you tear down a structure without recursion
(exercise 3.3).

## Cycles leak

Reference counting cannot free a cycle. If A owns B and B owns A, both counts
stay above zero forever. Rust calls this a **memory leak**, and it is *safe*:
leaking breaks no memory-safety rule. It is still a bug.

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    next: RefCell<Option<Rc<Node>>>,
}

fn main() {
    let a = Rc::new(Node { next: RefCell::new(None) });
    let b = Rc::new(Node { next: RefCell::new(Some(Rc::clone(&a))) });
    *a.next.borrow_mut() = Some(Rc::clone(&b)); // a -> b -> a

    println!("a strong = {}", Rc::strong_count(&a)); // 2
    println!("b strong = {}", Rc::strong_count(&b)); // 2
} // both drop to 1, never 0: leaked
```

> **Coming from Java/Kotlin:** a tracing GC collects cycles. `Rc` does not.
> Design ownership so that it forms a tree (or a DAG), and use `Weak` for any
> pointer that goes "back up".

## `Weak<T>`: a non-owning handle

`Rc::downgrade(&rc)` creates a `Weak<T>`. It increments the weak count, not
the strong count, so it does not keep the value alive. To use it, call
`upgrade()`. You get `Some(Rc<T>)` if the value still exists, else `None`.

The classic use is a tree where parents own children and children point back:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn node(name: &str) -> Rc<Node> {
    Rc::new(Node {
        name: name.to_string(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn main() {
    let plan = node("Push/Pull/Legs");
    let legs = node("Legs");
    *legs.parent.borrow_mut() = Rc::downgrade(&plan);
    plan.children.borrow_mut().push(Rc::clone(&legs));

    let parent_name = legs.parent.borrow().upgrade().map(|p| p.name.clone());
    println!("{parent_name:?}"); // Some("Push/Pull/Legs")
    println!("plan strong={} weak={}", Rc::strong_count(&plan), Rc::weak_count(&plan)); // 1, 1

    drop(plan); // the only strong handle: plan is freed
    println!("{:?}", legs.parent.borrow().upgrade().map(|p| p.name.clone())); // None
}
```

Other common uses: caches that must not keep entries alive, observer lists
(exercise 3.9), and "back-references" from a child to a registry.

> **Pitfall:** `Rc<RefCell<...>>` graphs are easy to start and hard to
> maintain. Every access needs `borrow()`, cycles need care, and bugs show up
> as run-time panics or leaks. For graphs, prefer an **arena with indices**
> (fundamentals section 5, exercises 3.37–3.39).

## Choosing

| You need | Use |
|---|---|
| One owner, heap allocation, recursion, or `dyn` | `Box<T>` |
| Many owners, one thread, read-only | `Rc<T>` |
| Many owners, one thread, mutation | `Rc<RefCell<T>>` or `Rc<Cell<T>>` |
| A link that must not keep the target alive | `Weak<T>` |
| Many owners across threads | `Arc<T>` (+ `Mutex`/`RwLock`) |

## Further reading

- [The Book, ch. 15: Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [std::rc](https://doc.rust-lang.org/std/rc/index.html)
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/) — the persistent stack chapter matches exercise 3.3.

## Key points

- `Box<T>` is single ownership on the heap. Use it for recursive types, trait objects, and unsized buffers.
- `Rc<T>` counts owners on one thread. Cloning it copies a pointer, never the value.
- `Rc` gives only shared access. Combine it with `Cell` or `RefCell` to mutate.
- Strong cycles leak. Point "up" or "back" with `Weak<T>` and `upgrade()` when you need it.
- For graph-shaped data, an arena with indices usually beats `Rc<RefCell<T>>`.
