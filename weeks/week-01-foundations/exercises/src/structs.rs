//! Module 4: structs, `impl` blocks, methods, and `self`.
//!
//! Lesson: `06-structs-and-methods.md`.
#![allow(unused_variables, dead_code)]

/// One set of an exercise: a weight lifted for a number of reps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkingSet {
    pub weight_kg: f64,
    pub reps: u32,
}

impl WorkingSet {
    /// Exercise 4.1 (part 1): constructor.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Use field init shorthand: `Self { weight_kg, reps }`.
    pub fn new(weight_kg: f64, reps: u32) -> Self {
        todo!()
    }

    /// Exercise 4.1 (part 2): volume of this set, `weight_kg * reps`.
    ///
    /// ```text
    /// WorkingSet::new(100.0, 5).volume() == 500.0
    /// ```
    pub fn volume(&self) -> f64 {
        todo!()
    }

    /// Exercise 4.2: estimated one-rep max (Epley formula).
    ///
    /// Difficulty: ★☆☆
    ///
    /// - `reps == 0` gives `0.0` (no lift happened).
    /// - `reps == 1` gives `weight_kg` (you lifted it once; that is your max).
    /// - otherwise `weight_kg * (1.0 + reps / 30.0)`.
    ///
    /// ```text
    /// WorkingSet::new(100.0, 10).estimated_one_rep_max() ≈ 133.33
    /// ```
    ///
    /// Use `match` on `self.reps`. Convert with `f64::from(self.reps)`.
    pub fn estimated_one_rep_max(&self) -> f64 {
        todo!()
    }
}

/// Counts reps toward a goal. Fields are private: callers must use the
/// methods.
#[derive(Debug)]
pub struct RepCounter {
    count: u32,
    goal: u32,
}

impl RepCounter {
    /// Exercise 4.3: a counter with private state.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Implement `new`, `count`, `increment`, and `reset`.
    /// `increment` adds one and returns `true` when the count has
    /// reached the goal (`count >= goal`).
    ///
    /// ```text
    /// let mut c = RepCounter::new(2);
    /// c.increment() == false   // count 1
    /// c.increment() == true    // count 2
    /// c.increment() == true    // count 3, still at or past the goal
    /// ```
    pub fn new(goal: u32) -> Self {
        todo!()
    }

    /// The current count.
    pub fn count(&self) -> u32 {
        todo!()
    }

    /// Add one rep. Return whether the goal is reached.
    pub fn increment(&mut self) -> bool {
        todo!()
    }

    /// Set the count back to zero. Keep the goal.
    pub fn reset(&mut self) {
        todo!()
    }
}

/// A list of sets for one exercise.
#[derive(Debug, Default)]
pub struct Workout {
    sets: Vec<WorkingSet>,
}

impl Workout {
    /// Exercise 4.4: build up a workout.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Implement `new`, `add_set`, `set_count`, and `total_volume`.
    /// An empty workout has a total volume of `0.0`.
    pub fn new() -> Self {
        todo!()
    }

    /// Append a set.
    pub fn add_set(&mut self, set: WorkingSet) {
        todo!()
    }

    /// Number of sets.
    pub fn set_count(&self) -> usize {
        todo!()
    }

    /// Sum of the volume of every set.
    pub fn total_volume(&self) -> f64 {
        todo!()
    }

    /// Exercise 4.5 (part 1): the heaviest set.
    ///
    /// Difficulty: ★★☆
    ///
    /// Return a reference to the set with the highest `weight_kg`.
    /// On a tie, return the first one. Return `None` when empty.
    ///
    /// Why `Option<&WorkingSet>` and not `Option<WorkingSet>`? Explain it
    /// to yourself in terms of borrowing before you write the body.
    pub fn heaviest(&self) -> Option<&WorkingSet> {
        todo!()
    }

    /// Exercise 4.5 (part 2): consume the workout and return its sets.
    ///
    /// `self` is taken by value. After this call the `Workout` is gone.
    pub fn into_sets(self) -> Vec<WorkingSet> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn working_set_new_and_volume() {
        let s = WorkingSet::new(100.0, 5);
        assert_eq!(s.reps, 5);
        assert!(close(s.weight_kg, 100.0));
        assert!(close(s.volume(), 500.0));
    }

    #[test]
    fn working_set_zero_reps_volume() {
        assert!(close(WorkingSet::new(60.0, 0).volume(), 0.0));
    }

    #[test]
    fn e1rm_epley() {
        assert!(close(
            WorkingSet::new(100.0, 10).estimated_one_rep_max(),
            133.333_333
        ));
        assert!(close(
            WorkingSet::new(90.0, 3).estimated_one_rep_max(),
            99.0
        ));
    }

    #[test]
    fn e1rm_single_rep_is_the_weight() {
        assert!(close(
            WorkingSet::new(180.0, 1).estimated_one_rep_max(),
            180.0
        ));
    }

    #[test]
    fn e1rm_zero_reps() {
        assert!(close(
            WorkingSet::new(180.0, 0).estimated_one_rep_max(),
            0.0
        ));
    }

    #[test]
    fn counter_reaches_goal() {
        let mut c = RepCounter::new(2);
        assert_eq!(c.count(), 0);
        assert!(!c.increment());
        assert!(c.increment());
        assert!(c.increment());
        assert_eq!(c.count(), 3);
    }

    #[test]
    fn counter_reset_keeps_goal() {
        let mut c = RepCounter::new(1);
        c.increment();
        c.reset();
        assert_eq!(c.count(), 0);
        assert!(c.increment());
    }

    #[test]
    fn counter_zero_goal() {
        let mut c = RepCounter::new(0);
        assert!(c.increment());
    }

    #[test]
    fn workout_empty() {
        let w = Workout::new();
        assert_eq!(w.set_count(), 0);
        assert!(close(w.total_volume(), 0.0));
        assert!(w.heaviest().is_none());
    }

    #[test]
    fn workout_totals() {
        let mut w = Workout::new();
        w.add_set(WorkingSet::new(100.0, 5));
        w.add_set(WorkingSet::new(80.0, 10));
        assert_eq!(w.set_count(), 2);
        assert!(close(w.total_volume(), 1300.0));
    }

    #[test]
    fn workout_heaviest_first_on_tie() {
        let mut w = Workout::new();
        w.add_set(WorkingSet::new(60.0, 10));
        w.add_set(WorkingSet::new(100.0, 3));
        w.add_set(WorkingSet::new(100.0, 1));
        let h = w.heaviest().expect("non-empty");
        assert_eq!(*h, WorkingSet::new(100.0, 3));
    }

    #[test]
    fn workout_into_sets_keeps_order() {
        let mut w = Workout::new();
        w.add_set(WorkingSet::new(1.0, 1));
        w.add_set(WorkingSet::new(2.0, 2));
        let sets = w.into_sets();
        assert_eq!(sets, [WorkingSet::new(1.0, 1), WorkingSet::new(2.0, 2)]);
    }
}
