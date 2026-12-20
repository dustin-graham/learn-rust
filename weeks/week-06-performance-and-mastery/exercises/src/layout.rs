//! Memory layout: sizes, alignment, padding, niches, and data-oriented design.
//! Lesson: `lessons/03-data-layout-and-allocation.md`.
//!
//! Assume a 64-bit target (x86_64 or aarch64).

#![allow(unused_variables)]

/// Exercise L1 — predict sizes.
///
/// Difficulty: ★☆☆
///
/// Return the `size_of` (in bytes, 64-bit target) of each type below, in order.
/// Write integer literals. Do not call `size_of` here: the point is to predict.
/// Then run the test and explain every miss to yourself.
///
/// ```text
///  0: u8
///  1: (u8, u32)
///  2: Option<u32>
///  3: Option<Box<u64>>
///  4: &str
///  5: &[u64]
///  6: Box<dyn Fn()>
///  7: String
///  8: Option<String>
///  9: [u16; 3]
/// 10: ()
/// 11: Option<NonZeroU32>
/// ```
pub fn predicted_sizes() -> [usize; 12] {
    todo!("L1: write 12 literals")
}

/// Exercise L2 — remove padding by reordering fields.
///
/// Difficulty: ★☆☆
///
/// `#[repr(C)]` keeps field order exactly as written (it is the layout C uses,
/// and the one you need for FFI). With this order the struct is 24 bytes.
/// Reorder the fields (do not change their types) so it becomes 16 bytes.
///
/// Rule of thumb: sort fields by alignment, largest first.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PackedSet {
    pub is_warmup: bool,
    pub weight_grams: u64,
    pub reps: u16,
    pub rpe_tenths: u8,
    pub set_number: u32,
}

/// The same fields in the same order, but with the default (Rust) layout.
/// Do not change this type. The tests use it to show you what the compiler does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RustSet {
    pub is_warmup: bool,
    pub weight_grams: u64,
    pub reps: u16,
    pub rpe_tenths: u8,
    pub set_number: u32,
}

/// Exercise L3 — give `SetId` a niche.
///
/// Difficulty: ★☆☆
///
/// Set ids start at 1. Change the field type so that `Option<SetId>` is the
/// same size as `SetId` (4 bytes). Then implement `new` and `get`.
///
/// ```text
/// SetId::new(0)  == None
/// SetId::new(7).unwrap().get() == 7
/// size_of::<Option<SetId>>() == 4
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SetId(u32);

impl SetId {
    pub fn new(raw: u32) -> Option<SetId> {
        todo!("L3")
    }

    pub fn get(self) -> u32 {
        todo!("L3")
    }
}

/// Exercise L4 — shrink an enum with a large variant.
///
/// Difficulty: ★★☆
///
/// An enum is as large as its largest variant (plus a tag). One rare, large
/// variant makes every value large. Change the `Blob` variant so that
/// `size_of::<Envelope>() <= 24`, then implement the two methods.
///
/// ```text
/// Envelope::blob([1; 256]).payload_len() == 256
/// Envelope::Text("hi".into()).payload_len() == 2
/// Envelope::Ping.payload_len() == 0
/// ```
///
/// Clippy has a lint for this: `clippy::large_enum_variant`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Envelope {
    Ping,
    Text(String),
    Blob([u8; 256]),
}

impl Envelope {
    /// Builds the `Blob` variant. Keep this signature after you change the variant.
    pub fn blob(bytes: [u8; 256]) -> Envelope {
        todo!("L4")
    }

    pub fn payload_len(&self) -> usize {
        todo!("L4")
    }
}

/// One logged set, stored row by row ("array of structs", AoS).
/// Like Liftlog's events, the load is an integer number of grams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoggedSet {
    pub exercise: u32,
    pub reps: u16,
    pub load_grams: u32,
    pub is_warmup: bool,
}

/// Exercise L5 — working volume over rows (AoS).
///
/// Difficulty: ★☆☆
///
/// Working volume is the sum of `reps * load_grams` over sets that are not
/// warm-ups, in grams. Accumulate in `u64`: a `u32` overflows after a few
/// thousand heavy sets.
///
/// ```text
/// [ {reps 5, 100_000 g, warmup false}, {reps 10, 20_000 g, warmup true} ] -> 500_000
/// ```
///
/// Target: O(n), zero allocations.
pub fn working_volume_rows(sets: &[LoggedSet]) -> u64 {
    todo!("L5")
}

/// The same data stored column by column ("struct of arrays", SoA).
/// Invariant: all four vectors have the same length.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetColumns {
    pub exercise: Vec<u32>,
    pub reps: Vec<u16>,
    pub load_grams: Vec<u32>,
    pub is_warmup: Vec<bool>,
}

impl SetColumns {
    /// Exercise L6a — build columns from rows.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Allocate each column once with the right capacity.
    pub fn from_rows(rows: &[LoggedSet]) -> SetColumns {
        todo!("L6a")
    }

    /// Exercise L6b — working volume over columns (SoA).
    ///
    /// Difficulty: ★★☆
    ///
    /// Same result as [`working_volume_rows`]. Only touch the three columns you
    /// need. Use iterators (`zip`) rather than indexing, so the compiler can
    /// drop bounds checks. Compare both versions with `cargo bench -p week06 volume`.
    pub fn working_volume(&self) -> u64 {
        todo!("L6b")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, size_of};
    use std::num::NonZeroU32;

    #[test]
    fn l1_predictions_match() {
        let actual = [
            size_of::<u8>(),
            size_of::<(u8, u32)>(),
            size_of::<Option<u32>>(),
            size_of::<Option<Box<u64>>>(),
            size_of::<&str>(),
            size_of::<&[u64]>(),
            size_of::<Box<dyn Fn()>>(),
            size_of::<String>(),
            size_of::<Option<String>>(),
            size_of::<[u16; 3]>(),
            size_of::<()>(),
            size_of::<Option<NonZeroU32>>(),
        ];
        let predicted = predicted_sizes();
        for (i, (p, a)) in predicted.iter().zip(actual.iter()).enumerate() {
            assert_eq!(p, a, "row {i}: predicted {p}, actual {a}");
        }
    }

    #[test]
    fn l2_rust_layout_already_reorders() {
        // This passes before you change anything: today's compiler reorders
        // fields for you. `repr(Rust)` does not promise this layout.
        assert_eq!(size_of::<RustSet>(), 16);
    }

    #[test]
    fn l2_packed_set_is_16_bytes() {
        assert_eq!(size_of::<PackedSet>(), 16);
        assert_eq!(align_of::<PackedSet>(), 8);
    }

    #[test]
    fn l3_set_id_round_trip() {
        assert_eq!(SetId::new(0), None);
        assert_eq!(SetId::new(7).map(SetId::get), Some(7));
        assert_eq!(SetId::new(u32::MAX).map(SetId::get), Some(u32::MAX));
    }

    #[test]
    fn l3_option_set_id_uses_niche() {
        assert_eq!(size_of::<Option<SetId>>(), 4);
    }

    #[test]
    fn l4_envelope_is_small() {
        assert!(size_of::<Envelope>() <= 24, "got {}", size_of::<Envelope>());
    }

    #[test]
    fn l4_payload_len() {
        assert_eq!(Envelope::blob([1; 256]).payload_len(), 256);
        assert_eq!(Envelope::Text("hi".into()).payload_len(), 2);
        assert_eq!(Envelope::Ping.payload_len(), 0);
    }

    fn sample() -> Vec<LoggedSet> {
        vec![
            LoggedSet {
                exercise: 1,
                reps: 5,
                load_grams: 100_000,
                is_warmup: false,
            },
            LoggedSet {
                exercise: 1,
                reps: 10,
                load_grams: 20_000,
                is_warmup: true,
            },
            LoggedSet {
                exercise: 2,
                reps: 8,
                load_grams: 62_500,
                is_warmup: false,
            },
        ]
    }

    #[test]
    fn l5_volume_rows() {
        assert_eq!(working_volume_rows(&sample()), 1_000_000);
        assert_eq!(working_volume_rows(&[]), 0);
    }

    #[test]
    fn l5_volume_does_not_overflow_u32() {
        let heavy = LoggedSet {
            exercise: 1,
            reps: 100,
            load_grams: 1_000_000,
            is_warmup: false,
        };
        // 100 sets × 100 reps × 1,000 kg = 10^10 g, far above u32::MAX.
        assert_eq!(working_volume_rows(&[heavy; 100]), 10_000_000_000);
    }

    #[test]
    fn l6_columns_match_rows() {
        let rows = sample();
        let cols = SetColumns::from_rows(&rows);
        assert_eq!(cols.exercise, vec![1, 1, 2]);
        assert_eq!(cols.reps, vec![5, 10, 8]);
        assert_eq!(cols.load_grams, vec![100_000, 20_000, 62_500]);
        assert_eq!(cols.is_warmup, vec![false, true, false]);
        assert_eq!(cols.working_volume(), working_volume_rows(&rows));
    }

    #[test]
    fn l6_columns_presized() {
        let rows = sample();
        let (cols, allocations) =
            crate::alloc_count::count_allocations(|| SetColumns::from_rows(&rows));
        assert_eq!(cols.exercise.len(), 3);
        assert_eq!(allocations, 4, "one allocation per column");
    }

    #[test]
    fn l6_empty_columns() {
        assert_eq!(SetColumns::from_rows(&[]).working_volume(), 0);
    }
}
