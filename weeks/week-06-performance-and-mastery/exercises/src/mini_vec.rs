//! `MiniVec<T>`: a growable vector over raw allocation (`std::alloc`).
//! Lessons: `lessons/04-unsafe-in-depth.md`, `lessons/05-unsafecell-and-miri.md`.
//! Deeper reading: the Rustonomicon chapter "Implementing Vec".
//!
//! **Stretch.** Exercises V1–V4 repeat the `ring_buffer` skills (raw memory,
//! drop bookkeeping, Miri) with manual allocation added. Do them if you have
//! time after the core exercises, or as Miri practice before an interview.
//!
//! Done means: tests pass normally and under Miri
//! (`cargo +nightly miri test -p week06 mini_vec`), and every `unsafe` block
//! has a `// SAFETY:` comment.
//!
//! ## Invariants
//!
//! - `T` is not zero-sized (`new` asserts this; ZSTs need special handling).
//! - If `cap == 0`, `ptr` is `NonNull::dangling()` and nothing is allocated.
//! - If `cap > 0`, `ptr` came from the global allocator with
//!   `Layout::array::<T>(cap)`.
//! - `len <= cap`, and slots `0..len` are initialized.

#![allow(unused_variables, dead_code)]

use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct MiniVec<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
    /// Tells the compiler (and drop check) that we own `T` values.
    _owns: PhantomData<T>,
}

// SAFETY: TODO (part of exercise V1). Explain why sending a `MiniVec<T>` to
// another thread is fine when `T: Send`. A raw pointer is `!Send` by default
// only because the compiler cannot know who owns the pointee.
unsafe impl<T: Send> Send for MiniVec<T> {}
// SAFETY: TODO (part of exercise V1). Explain why `&MiniVec<T>` may be shared
// across threads when `T: Sync`.
unsafe impl<T: Sync> Sync for MiniVec<T> {}

impl<T> MiniVec<T> {
    /// Exercise V1 — `new`, `push`, and growth.
    ///
    /// Difficulty: ★★★
    ///
    /// - `new` does not allocate. It panics if `T` is zero-sized.
    /// - `push` doubles the capacity when full (start at 4). Use
    ///   `std::alloc::alloc` for the first allocation and `std::alloc::realloc`
    ///   after that. Build layouts with `Layout::array::<T>(n)` and treat a
    ///   layout error as capacity overflow (panic).
    /// - If the allocator returns null, call `std::alloc::handle_alloc_error`.
    /// - Amortized O(1) per push. Why is doubling enough? See `fundamentals.md`.
    pub fn new() -> MiniVec<T> {
        todo!("V1")
    }

    pub fn push(&mut self, value: T) {
        todo!("V1")
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Exercise V2 — `pop`.
    ///
    /// Difficulty: ★★☆
    ///
    /// Moves the last value out with `ptr::read`. Does not shrink.
    pub fn pop(&mut self) -> Option<T> {
        todo!("V2")
    }

    /// Exercise V3 — slices.
    ///
    /// Difficulty: ★★☆
    ///
    /// `slice::from_raw_parts` needs a non-null, aligned pointer even for an
    /// empty slice. Why does `NonNull::dangling()` satisfy that?
    pub fn as_slice(&self) -> &[T] {
        todo!("V3")
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        todo!("V3")
    }
}

impl<T> Default for MiniVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Exercise V4 — drop the elements, then free the buffer.
///
/// Difficulty: ★★☆
///
/// Order matters: drop the `len` initialized values first
/// (`ptr::drop_in_place` on the slice), then `dealloc` with the same layout
/// you allocated with. Do not deallocate when `cap == 0`.
impl<T> Drop for MiniVec<T> {
    fn drop(&mut self) {
        todo!("V4")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn v1_new_does_not_allocate() {
        let (v, allocations) = crate::alloc_count::count_allocations(MiniVec::<u64>::new);
        assert_eq!(allocations, 0);
        assert_eq!(v.capacity(), 0);
        assert!(v.is_empty());
    }

    #[test]
    #[should_panic]
    fn v1_zero_sized_types_panic() {
        let _v: MiniVec<()> = MiniVec::new();
    }

    #[test]
    fn v1_push_grows_by_doubling() {
        let mut v = MiniVec::new();
        let mut caps = Vec::new();
        for i in 0..20u32 {
            v.push(i);
            caps.push(v.capacity());
        }
        assert_eq!(v.len(), 20);
        caps.dedup();
        assert_eq!(caps, vec![4, 8, 16, 32]);
    }

    #[test]
    fn v1_amortized_allocations() {
        let mut v = MiniVec::new();
        let ((), allocations) = crate::alloc_count::count_allocations(|| {
            for i in 0..1000u64 {
                v.push(i);
            }
        });
        // 4, 8, 16, ..., 1024: nine allocations, not a thousand.
        assert_eq!(allocations, 9);
    }

    #[test]
    fn v2_pop_lifo() {
        let mut v = MiniVec::new();
        v.push(String::from("a"));
        v.push(String::from("b"));
        assert_eq!(v.pop().as_deref(), Some("b"));
        assert_eq!(v.pop().as_deref(), Some("a"));
        assert_eq!(v.pop(), None);
    }

    #[test]
    fn v3_slices() {
        let mut v = MiniVec::new();
        assert!(v.as_slice().is_empty());
        for i in 1..=5 {
            v.push(i);
        }
        v.as_mut_slice()[0] = 10;
        assert_eq!(v.as_slice(), &[10, 2, 3, 4, 5]);
        assert_eq!(v.as_slice().iter().sum::<i32>(), 24);
    }

    struct DropCounter(Rc<Cell<usize>>);

    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn v4_drops_every_element_once() {
        let drops = Rc::new(Cell::new(0));
        {
            let mut v = MiniVec::new();
            for _ in 0..10 {
                v.push(DropCounter(Rc::clone(&drops)));
            }
            drop(v.pop());
            assert_eq!(drops.get(), 1);
        }
        assert_eq!(drops.get(), 10);
    }

    #[test]
    fn v4_is_send_when_t_is_send() {
        fn assert_send<S: Send>(_: &S) {}
        let v: MiniVec<u8> = MiniVec::new();
        assert_send(&v);
        let handle = std::thread::spawn(move || v.len());
        assert_eq!(handle.join().unwrap(), 0);
    }
}
