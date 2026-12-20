//! A fixed-capacity ring buffer over `MaybeUninit<T>`: a safe API over unsafe code.
//! Lesson: `lessons/05-unsafecell-and-miri.md`.
//!
//! Done means:
//! 1. All tests pass: `cargo test -p week06 ring_buffer`.
//! 2. All tests pass under Miri: `cargo +nightly miri test -p week06 ring_buffer`.
//! 3. Every `unsafe` block has a `// SAFETY:` comment.
//!
//! ## Invariants (write them down before you write code)
//!
//! - `buf.len()` is the capacity and is never 0.
//! - `head < capacity` (when the capacity is non-zero).
//! - `len <= capacity`.
//! - The slots at logical positions `0..len` are initialized. Logical position
//!   `i` lives at physical index `(head + i) % capacity`.
//! - Every other slot is uninitialized and must never be read or dropped.
//!
//! Each method must keep all invariants true when it returns, and also if it
//! panics halfway. Unsafe code may only *rely* on them because every safe
//! method *maintains* them. That is what "sound" means for this type.

#![allow(unused_variables, dead_code)]

use std::mem::MaybeUninit;

pub struct RingBuffer<T> {
    buf: Box<[MaybeUninit<T>]>,
    head: usize,
    len: usize,
}

impl<T> RingBuffer<T> {
    /// Exercise R1 — construction and queries.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Panics if `capacity == 0`. Allocates exactly once.
    /// Hint: `Box::new_uninit_slice`.
    pub fn with_capacity(capacity: usize) -> RingBuffer<T> {
        todo!("R1")
    }

    pub fn capacity(&self) -> usize {
        todo!("R1")
    }

    pub fn len(&self) -> usize {
        todo!("R1")
    }

    pub fn is_empty(&self) -> bool {
        todo!("R1")
    }

    pub fn is_full(&self) -> bool {
        todo!("R1")
    }

    /// Exercise R2 — `push` and `pop` (FIFO).
    ///
    /// Difficulty: ★★☆
    ///
    /// `push` returns `Err(value)` when full, so the caller gets the value back.
    /// `pop` removes the oldest value.
    ///
    /// Hint: `MaybeUninit::write` and `MaybeUninit::assume_init_read`.
    /// After `assume_init_read`, the slot is logically uninitialized again.
    /// Update `head`/`len` so you never read it twice.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        todo!("R2")
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!("R2")
    }

    /// Exercise R3 — `peek` and `push_overwrite`.
    ///
    /// Difficulty: ★★☆
    ///
    /// `peek` borrows the oldest value. `push_overwrite` always succeeds: when
    /// full, it evicts and returns the oldest value.
    pub fn peek(&self) -> Option<&T> {
        todo!("R3")
    }

    pub fn push_overwrite(&mut self, value: T) -> Option<T> {
        todo!("R3")
    }

    /// Exercise R4 — iterate oldest to newest without consuming.
    ///
    /// Difficulty: ★★☆
    pub fn iter(&self) -> Iter<'_, T> {
        Iter { ring: self, pos: 0 }
    }
}

/// Borrowing iterator. `pos` is a logical position in `0..ring.len`.
pub struct Iter<'a, T> {
    ring: &'a RingBuffer<T>,
    pos: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        todo!("R4")
    }
}

/// Exercise R5 — drop the values that are still inside.
///
/// Difficulty: ★★☆
///
/// `Box<[MaybeUninit<T>]>` frees the memory but never drops a `T`.
/// You must drop exactly the initialized slots, each exactly once.
/// Simplest correct version: `while self.pop().is_some() {}`. Then try a
/// faster one with `assume_init_drop` and check it under Miri.
impl<T> Drop for RingBuffer<T> {
    fn drop(&mut self) {
        todo!("R5")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn r1_new_is_empty() {
        let ring: RingBuffer<u8> = RingBuffer::with_capacity(3);
        assert_eq!(ring.capacity(), 3);
        assert_eq!(ring.len(), 0);
        assert!(ring.is_empty());
        assert!(!ring.is_full());
    }

    #[test]
    #[should_panic]
    fn r1_zero_capacity_panics() {
        let _ring: RingBuffer<u8> = RingBuffer::with_capacity(0);
    }

    #[test]
    fn r2_fifo_order_and_full() {
        let mut ring = RingBuffer::with_capacity(2);
        assert_eq!(ring.push(1), Ok(()));
        assert_eq!(ring.push(2), Ok(()));
        assert!(ring.is_full());
        assert_eq!(ring.push(3), Err(3));
        assert_eq!(ring.pop(), Some(1));
        assert_eq!(ring.pop(), Some(2));
        assert_eq!(ring.pop(), None);
    }

    #[test]
    fn r2_wraps_around_many_times() {
        let mut ring = RingBuffer::with_capacity(3);
        for i in 0..100 {
            ring.push(i).unwrap();
            if i % 2 == 1 {
                // FIFO order must survive `head` wrapping past the end.
                assert_eq!(ring.pop(), Some(i - 1));
                assert_eq!(ring.pop(), Some(i));
            }
        }
        assert!(ring.is_empty());
    }

    #[test]
    fn r2_owned_values_move_in_and_out() {
        let mut ring = RingBuffer::with_capacity(2);
        ring.push(String::from("squat")).unwrap();
        ring.push(String::from("bench")).unwrap();
        assert_eq!(ring.pop().as_deref(), Some("squat"));
        ring.push(String::from("deadlift")).unwrap();
        assert_eq!(ring.pop().as_deref(), Some("bench"));
        assert_eq!(ring.pop().as_deref(), Some("deadlift"));
    }

    #[test]
    fn r3_peek_and_overwrite() {
        let mut ring = RingBuffer::with_capacity(2);
        assert_eq!(ring.peek(), None);
        assert_eq!(ring.push_overwrite(1), None);
        assert_eq!(ring.push_overwrite(2), None);
        assert_eq!(ring.push_overwrite(3), Some(1));
        assert_eq!(ring.peek(), Some(&2));
        assert_eq!(ring.len(), 2);
    }

    #[test]
    fn r4_iter_oldest_to_newest_after_wrap() {
        let mut ring = RingBuffer::with_capacity(3);
        for i in 1..=5 {
            ring.push_overwrite(i);
        }
        let seen: Vec<i32> = ring.iter().copied().collect();
        assert_eq!(seen, vec![3, 4, 5]);
    }

    struct DropCounter(Rc<Cell<usize>>);

    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn r5_drops_remaining_values_exactly_once() {
        let drops = Rc::new(Cell::new(0));
        {
            let mut ring = RingBuffer::with_capacity(4);
            for _ in 0..6 {
                let _evicted = ring.push_overwrite(DropCounter(Rc::clone(&drops)));
            }
            assert_eq!(drops.get(), 2, "two values were evicted and dropped");
            drop(ring.pop());
            assert_eq!(drops.get(), 3);
        }
        assert_eq!(
            drops.get(),
            6,
            "the three left inside are dropped with the ring"
        );
    }

    #[test]
    fn r5_zero_sized_types() {
        let mut ring = RingBuffer::with_capacity(2);
        ring.push(()).unwrap();
        ring.push(()).unwrap();
        assert_eq!(ring.push(()), Err(()));
        assert_eq!(ring.pop(), Some(()));
    }
}
