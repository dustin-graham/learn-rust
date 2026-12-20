//! Small `unsafe` building blocks. Lessons: `lessons/04-unsafe-in-depth.md` and
//! `lessons/05-unsafecell-and-miri.md`.
//!
//! Rules for this module (and for `ring_buffer` and `mini_vec`):
//! - Every `unsafe { ... }` block has a `// SAFETY:` comment that names the
//!   invariant it relies on and why it holds here.
//! - Every `unsafe fn` has a `# Safety` section in its doc comment.
//! - The tests must pass under Miri: `cargo +nightly miri test -p week06 unsafe_basics`.

#![allow(unused_variables, dead_code)]

use std::cell::UnsafeCell;

/// Exercise U1 — view a `&[u32]` as bytes.
///
/// Difficulty: ★☆☆
///
/// Return a byte slice that covers the same memory as `values`
/// (`4 * values.len()` bytes, native endianness). No copying.
///
/// Use `std::slice::from_raw_parts`. Your SAFETY comment must explain:
/// - why the pointer is valid and aligned for `u8`,
/// - why every byte is initialized (hint: `u32` has no padding),
/// - why the returned lifetime is tied to `values`.
///
/// Then answer for yourself: why would the same function be unsound for
/// `&[(u8, u32)]`?
pub fn u32s_as_bytes(values: &[u32]) -> &[u8] {
    todo!("U1")
}

/// Exercise U2 — your own `split_at_mut`.
///
/// Difficulty: ★★☆
///
/// Split `slice` into `[0, mid)` and `[mid, len)`, both mutable.
/// Panic if `mid > slice.len()` (check this before any `unsafe`).
///
/// The borrow checker rejects the safe version (`&mut slice[..mid]` and
/// `&mut slice[mid..]` at the same time). Explain in your SAFETY comment why
/// the two halves never overlap, and use `as_mut_ptr`, `add`, and
/// `std::slice::from_raw_parts_mut`.
pub fn split_at_mut<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    todo!("U2")
}

/// Exercise U3 — `MyCell<T>`: a minimal `Cell` built on `UnsafeCell`.
///
/// Difficulty: ★★☆
///
/// `MyCell<T>` allows mutation through `&MyCell<T>`. It is sound because it
/// never hands out a reference to the inside: `get` copies the value out and
/// `set`/`replace` move values in and out.
///
/// `UnsafeCell<T>` is `!Sync`, so `MyCell<T>` is `!Sync` automatically. Write a
/// comment that explains why adding `unsafe impl Sync` would be unsound.
pub struct MyCell<T> {
    value: UnsafeCell<T>,
}

impl<T> MyCell<T> {
    pub fn new(value: T) -> MyCell<T> {
        todo!("U3")
    }

    /// Replaces the value and returns the old one.
    pub fn replace(&self, value: T) -> T {
        todo!("U3")
    }

    /// Sets the value and drops the old one.
    pub fn set(&self, value: T) {
        todo!("U3")
    }

    pub fn into_inner(self) -> T {
        todo!("U3")
    }
}

impl<T: Copy> MyCell<T> {
    pub fn get(&self) -> T {
        todo!("U3")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn u1_bytes_cover_the_values() {
        let values = [1u32, 0x0102_0304];
        let bytes = u32s_as_bytes(&values);
        assert_eq!(bytes.len(), 8);
        assert_eq!(&bytes[0..4], &1u32.to_ne_bytes());
        assert_eq!(&bytes[4..8], &0x0102_0304u32.to_ne_bytes());
    }

    #[test]
    fn u1_empty() {
        assert!(u32s_as_bytes(&[]).is_empty());
    }

    #[test]
    fn u2_split_and_mutate_both_halves() {
        let mut data = [1, 2, 3, 4, 5];
        let (left, right) = split_at_mut(&mut data, 2);
        left[0] = 10;
        right[0] = 30;
        assert_eq!(left, &[10, 2]);
        assert_eq!(right, &[30, 4, 5]);
        assert_eq!(data, [10, 2, 30, 4, 5]);
    }

    #[test]
    fn u2_edges() {
        let mut data = [1, 2, 3];
        let (l, r) = split_at_mut(&mut data, 0);
        assert!(l.is_empty());
        assert_eq!(r.len(), 3);
        let (l, r) = split_at_mut(&mut data, 3);
        assert_eq!(l.len(), 3);
        assert!(r.is_empty());
    }

    #[test]
    #[should_panic]
    fn u2_mid_out_of_bounds_panics() {
        let mut data = [1, 2, 3];
        let _ = split_at_mut(&mut data, 4);
    }

    #[test]
    fn u3_get_set_replace() {
        let cell = MyCell::new(5);
        let shared = &cell;
        shared.set(6);
        assert_eq!(cell.get(), 6);
        assert_eq!(cell.replace(7), 6);
        assert_eq!(cell.into_inner(), 7);
    }

    #[test]
    fn u3_set_drops_old_value() {
        let tracker = Rc::new(());
        let cell = MyCell::new(Some(Rc::clone(&tracker)));
        assert_eq!(Rc::strong_count(&tracker), 2);
        cell.set(None);
        assert_eq!(Rc::strong_count(&tracker), 1);
    }
}
