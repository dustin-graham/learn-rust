//! CQRS read models, checkpoints, and idempotent projections.
//!
//! Lessons: `lessons/07-read-models-and-checkpoints.md`,
//! `lessons/08-eventual-consistency-in-the-api.md` (exercise 6).
//!
//! A projection folds events into a read model. Delivery is at-least-once:
//! after a crash, the subscription restarts from the last checkpoint and
//! may deliver events you already applied. These exercises make that safe.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::watch;

/// Training events (a subset of the Liftlog catalog). Provided.
///
/// Field names follow `capstone/docs/event-catalog.md`: sets are identified
/// by `set_id`, load is an integer number of grams (`load_grams`), never a
/// float. `week` is an ISO week label such as `"2026-W14"`; the real capstone
/// derives it from `logged_at` with `chrono` (`iso_year`, `iso_week`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrainingEvent {
    SessionStarted {
        session_id: String,
        athlete_id: String,
        week: String,
    },
    SetLogged {
        session_id: String,
        set_id: String,
        exercise_id: String,
        reps: u16,
        load_grams: u32,
    },
    SetCorrected {
        session_id: String,
        set_id: String,
        exercise_id: String,
        reps: u16,
        load_grams: u32,
    },
    SessionCompleted {
        session_id: String,
    },
    SessionAbandoned {
        session_id: String,
    },
}

/// An event with its position in the `$all` stream (or a category
/// stream). Positions increase strictly. Provided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
    pub position: u64,
    pub event: TrainingEvent,
}

/// A read model that can apply one event. Provided.
pub trait Projection {
    fn apply(&mut self, event: &TrainingEvent);
}

/// Exercise 1 — estimated one-rep max (Epley), in kilograms.
///
/// Difficulty: ★☆☆
///
/// Let `w = load_grams / 1000` (kilograms, as `f64`).
/// - `reps == 0` or `load_grams == 0` → `None`. No estimate; such a set
///   never sets a record.
/// - `reps == 1` → `w` exactly. A true single *is* the one-rep max.
/// - `reps >= 2` → `w * (1 + reps / 30)`, with floating-point division.
///
/// ```text
/// epley_1rm_kg(100_000, 5)  ≈ Some(116.67)
/// epley_1rm_kg(100_000, 1)  = Some(100.0)
/// epley_1rm_kg(0, 10)       = None
/// ```
///
/// Events store grams; only this read-model value is a float, and you
/// round it only when you display or store it.
pub fn epley_1rm_kg(load_grams: u32, reps: u16) -> Option<f64> {
    todo!()
}

/// What we remember about one logged set. Provided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetFacts {
    pub session_id: String,
    pub athlete_id: String,
    pub exercise_id: String,
    pub week: String,
    pub reps: u16,
    pub load_grams: u32,
}

/// Exercise 2 — personal records per (athlete, exercise).
///
/// Difficulty: ★★☆
///
/// `best_kg(athlete, exercise)` returns the highest `epley_1rm_kg` across
/// all sets, or `None`.
///
/// - `SessionStarted`: remember the session's athlete and week.
/// - `SetLogged`: remember the set; update the best if it is higher.
/// - `SetCorrected`: replace the set's reps and load, then **recompute**
///   the best for that (athlete, exercise) from all its sets. A correction
///   can lower a record.
/// - `SessionCompleted`, `SessionAbandoned`: change nothing. Sets from an
///   abandoned session still count: the lift happened.
/// - A set for an unknown session: ignore it (log with `tracing::warn!`).
///
/// The fields below are a suggestion. You may change them.
#[derive(Debug, Default, Clone)]
pub struct PersonalRecords {
    sessions: HashMap<String, (String, String)>,
    sets: HashMap<String, SetFacts>,
    best: HashMap<(String, String), f64>,
}

impl PersonalRecords {
    pub fn best_kg(&self, athlete_id: &str, exercise_id: &str) -> Option<f64> {
        todo!()
    }
}

impl Projection for PersonalRecords {
    fn apply(&mut self, event: &TrainingEvent) {
        todo!()
    }
}

/// Exercise 3 — weekly training volume per (athlete, week), in grams.
///
/// Difficulty: ★★☆
///
/// Volume = Σ `reps × load_grams` over the athlete's sets that week.
/// Use integer arithmetic (`u64`): no floats, no rounding. Convert to kg
/// only for display.
///
/// - `SetLogged` adds the set's volume and counts one set.
/// - `SetCorrected` replaces the set's old contribution with the new one
///   (in the week the set was originally logged). The set count does not change.
/// - `SessionAbandoned` changes nothing: abandoned sessions still count.
/// - `volume_grams` and `set_count` return `0` for unknown keys.
///
/// The fields below are a suggestion. You may change them.
#[derive(Debug, Default, Clone)]
pub struct WeeklyVolume {
    sessions: HashMap<String, (String, String)>,
    sets: HashMap<String, SetFacts>,
    totals: HashMap<(String, String), (u64, u32)>,
}

impl WeeklyVolume {
    pub fn volume_grams(&self, athlete_id: &str, week: &str) -> u64 {
        todo!()
    }

    pub fn set_count(&self, athlete_id: &str, week: &str) -> u32 {
        todo!()
    }
}

impl Projection for WeeklyVolume {
    fn apply(&mut self, event: &TrainingEvent) {
        todo!()
    }
}

/// Did `handle` apply the event?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handled {
    Applied,
    /// Already applied earlier (position ≤ checkpoint). Ignored.
    Skipped,
}

/// A projection together with the position of the last event it applied.
#[derive(Debug, Default, Clone)]
pub struct Checkpointed<P> {
    pub projection: P,
    /// `None` means "nothing applied yet; start from the beginning".
    pub checkpoint: Option<u64>,
}

impl<P: Projection> Checkpointed<P> {
    /// Exercise 4 — apply an event at most once.
    ///
    /// Difficulty: ★☆☆
    ///
    /// If `recorded.position <= checkpoint`, return `Skipped`. Otherwise
    /// apply it, move the checkpoint to `recorded.position`, and return
    /// `Applied`.
    ///
    /// This is what makes an at-least-once subscription behave as
    /// effectively-once for the read model.
    pub fn handle(&mut self, recorded: &Recorded) -> Handled {
        todo!()
    }
}

/// A failure while writing the read model (think: a Postgres error).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("projection write failed at position {position}: {reason}")]
pub struct ProjectionError {
    pub position: u64,
    pub reason: String,
}

/// A simulated database that holds a read model and its checkpoint.
/// `committed` is what other readers see.
#[derive(Debug, Default)]
pub struct ProjectionDb<P> {
    committed: Checkpointed<P>,
}

impl<P: Projection + Clone> ProjectionDb<P> {
    pub fn committed(&self) -> &Checkpointed<P> {
        &self.committed
    }

    /// Exercise 5 — apply a batch in one transaction.
    ///
    /// Difficulty: ★★★
    ///
    /// Simulate `BEGIN; ...; COMMIT;`:
    /// 1. Clone `committed` into a working copy (the open transaction).
    /// 2. For each event in `batch`, in order: call `check(recorded)`. If it
    ///    returns `Err`, **roll back**: return the error and leave
    ///    `committed` untouched. Otherwise call `working.handle(recorded)`.
    /// 3. After the whole batch, replace `committed` with the working copy
    ///    (the commit). Return how many events were `Applied` (not skipped).
    ///
    /// The read model and its checkpoint change together or not at all.
    /// In Postgres you get this by updating the read-model rows and the
    /// `projection_checkpoints` row in the same `sqlx::Transaction`.
    pub fn apply_batch<F>(
        &mut self,
        batch: &[Recorded],
        mut check: F,
    ) -> Result<usize, ProjectionError>
    where
        F: FnMut(&Recorded) -> Result<(), ProjectionError>,
    {
        todo!()
    }
}

/// The projection is still behind the position the client asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("read model is at position {current}, behind the requested position")]
pub struct Lagging {
    pub current: u64,
}

/// Exercise 6 — wait until a read model has caught up ("read your writes").
///
/// Difficulty: ★★☆
///
/// The projection worker publishes its checkpoint on a `watch` channel.
/// A command response gives the client the position of its event. A query
/// can then say "only answer once you have reached position N".
///
/// - If the current value is already `>= target`, return it immediately.
/// - Otherwise wait for it, at most `deadline`.
/// - On timeout, return `Lagging { current }` with the latest value.
/// - If the sender is dropped while waiting, also return `Lagging`.
///
/// Hint: `tokio::time::timeout(deadline, rx.wait_for(|p| *p >= target))`.
pub async fn wait_for_position(
    rx: &mut watch::Receiver<u64>,
    target: u64,
    deadline: Duration,
) -> Result<u64, Lagging> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn started(session: &str, athlete: &str, week: &str) -> TrainingEvent {
        TrainingEvent::SessionStarted {
            session_id: session.into(),
            athlete_id: athlete.into(),
            week: week.into(),
        }
    }

    fn logged(session: &str, set_id: &str, exercise: &str, reps: u16, grams: u32) -> TrainingEvent {
        TrainingEvent::SetLogged {
            session_id: session.into(),
            set_id: set_id.into(),
            exercise_id: exercise.into(),
            reps,
            load_grams: grams,
        }
    }

    fn corrected(
        session: &str,
        set_id: &str,
        exercise: &str,
        reps: u16,
        grams: u32,
    ) -> TrainingEvent {
        TrainingEvent::SetCorrected {
            session_id: session.into(),
            set_id: set_id.into(),
            exercise_id: exercise.into(),
            reps,
            load_grams: grams,
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    fn recorded(events: Vec<TrainingEvent>) -> Vec<Recorded> {
        events
            .into_iter()
            .enumerate()
            .map(|(i, event)| Recorded {
                position: i as u64 * 10,
                event,
            })
            .collect()
    }

    // ---- Exercise 1 ----

    #[test]
    fn epley_uses_the_formula_for_several_reps() {
        assert!(close(
            epley_1rm_kg(100_000, 5).unwrap(),
            100.0 * (1.0 + 5.0 / 30.0)
        ));
        assert!(close(epley_1rm_kg(60_000, 30).unwrap(), 120.0));
        assert!(close(
            epley_1rm_kg(82_500, 2).unwrap(),
            82.5 * (1.0 + 2.0 / 30.0)
        ));
    }

    #[test]
    fn epley_single_is_the_load() {
        assert_eq!(epley_1rm_kg(100_000, 1), Some(100.0));
        assert_eq!(epley_1rm_kg(2_500, 1), Some(2.5));
    }

    #[test]
    fn epley_ignores_zero_reps_and_zero_load() {
        assert_eq!(epley_1rm_kg(100_000, 0), None);
        assert_eq!(epley_1rm_kg(0, 10), None);
    }

    // ---- Exercise 2 ----

    #[test]
    fn records_track_the_best_set() {
        let mut pr = PersonalRecords::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 5, 100_000),
            logged("s1", "b", "squat", 1, 110_000),
            logged("s1", "c", "bench", 5, 70_000),
        ] {
            pr.apply(&e);
        }
        let squat = pr.best_kg("ana", "squat").unwrap();
        assert!(close(squat, epley_1rm_kg(100_000, 5).unwrap()), "{squat}");
        let bench = pr.best_kg("ana", "bench").unwrap();
        assert!(close(bench, epley_1rm_kg(70_000, 5).unwrap()), "{bench}");
        assert_eq!(pr.best_kg("ana", "deadlift"), None);
        assert_eq!(pr.best_kg("bob", "squat"), None);
    }

    #[test]
    fn correction_can_lower_a_record() {
        let mut pr = PersonalRecords::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 5, 100_000),
            logged("s1", "b", "squat", 5, 180_000), // typo: meant 80 kg
            corrected("s1", "b", "squat", 5, 80_000),
        ] {
            pr.apply(&e);
        }
        let best = pr.best_kg("ana", "squat").unwrap();
        assert!(close(best, epley_1rm_kg(100_000, 5).unwrap()), "{best}");
    }

    #[test]
    fn bodyweight_sets_never_set_a_record() {
        let mut pr = PersonalRecords::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "pullup", 12, 0),
        ] {
            pr.apply(&e);
        }
        assert_eq!(pr.best_kg("ana", "pullup"), None);
    }

    #[test]
    fn records_are_per_athlete_and_ignore_unknown_sessions() {
        let mut pr = PersonalRecords::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            started("s2", "bob", "2026-W14"),
            logged("s1", "a", "squat", 3, 100_000),
            logged("s2", "b", "squat", 3, 140_000),
            logged("ghost", "c", "squat", 1, 500_000),
        ] {
            pr.apply(&e);
        }
        let ana = pr.best_kg("ana", "squat").unwrap();
        assert!(close(ana, epley_1rm_kg(100_000, 3).unwrap()), "{ana}");
        let bob = pr.best_kg("bob", "squat").unwrap();
        assert!(close(bob, epley_1rm_kg(140_000, 3).unwrap()), "{bob}");
    }

    #[test]
    fn abandoned_sessions_still_count_for_records() {
        let mut pr = PersonalRecords::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 1, 150_000),
            TrainingEvent::SessionAbandoned {
                session_id: "s1".into(),
            },
        ] {
            pr.apply(&e);
        }
        assert_eq!(pr.best_kg("ana", "squat"), Some(150.0));
    }

    // ---- Exercise 3 ----

    #[test]
    fn volume_sums_reps_times_grams_per_week() {
        let mut v = WeeklyVolume::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 5, 100_000),
            logged("s1", "b", "bench", 8, 52_500),
            started("s2", "ana", "2026-W15"),
            logged("s2", "c", "squat", 5, 105_000),
        ] {
            v.apply(&e);
        }
        assert_eq!(v.volume_grams("ana", "2026-W14"), 920_000);
        assert_eq!(v.set_count("ana", "2026-W14"), 2);
        assert_eq!(v.volume_grams("ana", "2026-W15"), 525_000);
        assert_eq!(v.volume_grams("ana", "2026-W16"), 0);
        assert_eq!(v.set_count("bob", "2026-W14"), 0);
    }

    #[test]
    fn volume_handles_corrections() {
        let mut v = WeeklyVolume::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 5, 100_000),
            corrected("s1", "a", "squat", 3, 100_000),
        ] {
            v.apply(&e);
        }
        assert_eq!(v.volume_grams("ana", "2026-W14"), 300_000);
        assert_eq!(v.set_count("ana", "2026-W14"), 1);
    }

    #[test]
    fn volume_does_not_overflow_u32() {
        // 100 reps × 1,000,000 g = 10^8 per set; 50 sets exceed u32::MAX.
        let mut v = WeeklyVolume::default();
        v.apply(&started("s1", "ana", "2026-W14"));
        for n in 0..50 {
            v.apply(&logged("s1", &format!("set-{n}"), "squat", 100, 1_000_000));
        }
        assert_eq!(v.volume_grams("ana", "2026-W14"), 5_000_000_000);
    }

    #[test]
    fn abandoned_sessions_still_count_for_volume() {
        let mut v = WeeklyVolume::default();
        for e in [
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 5, 100_000),
            started("s2", "ana", "2026-W14"),
            logged("s2", "b", "squat", 5, 60_000),
            TrainingEvent::SessionAbandoned {
                session_id: "s2".into(),
            },
        ] {
            v.apply(&e);
        }
        assert_eq!(v.volume_grams("ana", "2026-W14"), 800_000);
        assert_eq!(v.set_count("ana", "2026-W14"), 2);
    }

    // ---- Exercise 4 ----

    #[test]
    fn checkpointed_skips_redelivered_events() {
        let events = recorded(vec![
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 5, 100_000),
        ]);
        let mut cp = Checkpointed::<WeeklyVolume>::default();
        assert_eq!(cp.handle(&events[0]), Handled::Applied);
        assert_eq!(cp.handle(&events[1]), Handled::Applied);
        assert_eq!(cp.checkpoint, Some(10));
        // Redelivery after a reconnect:
        assert_eq!(cp.handle(&events[0]), Handled::Skipped);
        assert_eq!(cp.handle(&events[1]), Handled::Skipped);
        assert_eq!(cp.projection.volume_grams("ana", "2026-W14"), 500_000);
    }

    #[test]
    fn checkpointed_applies_position_zero_first_time() {
        let mut cp = Checkpointed::<WeeklyVolume>::default();
        let first = Recorded {
            position: 0,
            event: started("s1", "ana", "2026-W14"),
        };
        assert_eq!(cp.handle(&first), Handled::Applied);
        assert_eq!(cp.checkpoint, Some(0));
        assert_eq!(cp.handle(&first), Handled::Skipped);
    }

    // ---- Exercise 5 ----

    fn session_batch() -> Vec<Recorded> {
        recorded(vec![
            started("s1", "ana", "2026-W14"),
            logged("s1", "a", "squat", 5, 100_000),
            logged("s1", "b", "squat", 5, 100_000),
            logged("s1", "c", "squat", 5, 100_000),
        ])
    }

    #[test]
    fn batch_commits_model_and_checkpoint_together() {
        let mut db = ProjectionDb::<WeeklyVolume>::default();
        let applied = db.apply_batch(&session_batch(), |_| Ok(())).unwrap();
        assert_eq!(applied, 4);
        assert_eq!(db.committed().checkpoint, Some(30));
        assert_eq!(
            db.committed().projection.volume_grams("ana", "2026-W14"),
            1_500_000
        );
    }

    #[test]
    fn failure_mid_batch_rolls_back_everything() {
        let mut db = ProjectionDb::<WeeklyVolume>::default();
        let err = db
            .apply_batch(&session_batch(), |r| {
                if r.position == 20 {
                    Err(ProjectionError {
                        position: 20,
                        reason: "connection reset".into(),
                    })
                } else {
                    Ok(())
                }
            })
            .unwrap_err();
        assert_eq!(err.position, 20);
        assert_eq!(db.committed().checkpoint, None);
        assert_eq!(db.committed().projection.volume_grams("ana", "2026-W14"), 0);
    }

    #[test]
    fn redelivery_after_crash_gives_the_same_result() {
        let batch = session_batch();
        let mut db = ProjectionDb::<WeeklyVolume>::default();
        // First run commits only the first two events, then "crashes".
        db.apply_batch(&batch[..2], |_| Ok(())).unwrap();
        // The subscription restarts and redelivers from an older position.
        let applied = db.apply_batch(&batch, |_| Ok(())).unwrap();
        assert_eq!(applied, 2);
        assert_eq!(db.committed().checkpoint, Some(30));
        assert_eq!(
            db.committed().projection.volume_grams("ana", "2026-W14"),
            1_500_000
        );
    }

    // ---- Exercise 6 ----

    #[tokio::test(start_paused = true)]
    async fn wait_returns_immediately_when_caught_up() {
        let (_tx, mut rx) = watch::channel(50);
        assert_eq!(
            wait_for_position(&mut rx, 40, Duration::from_millis(10)).await,
            Ok(50)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn wait_sees_progress_before_deadline() {
        let (tx, mut rx) = watch::channel(10);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            tx.send(20).unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
            tx.send(30).unwrap();
            tokio::time::sleep(Duration::from_secs(60)).await;
        });
        assert_eq!(
            wait_for_position(&mut rx, 25, Duration::from_millis(500)).await,
            Ok(30)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn wait_times_out_with_current_position() {
        let (tx, mut rx) = watch::channel(10);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            tx.send(15).unwrap();
            tokio::time::sleep(Duration::from_secs(60)).await;
        });
        assert_eq!(
            wait_for_position(&mut rx, 100, Duration::from_millis(200)).await,
            Err(Lagging { current: 15 })
        );
    }

    #[tokio::test(start_paused = true)]
    async fn wait_reports_lagging_when_sender_dropped() {
        let (tx, mut rx) = watch::channel(10);
        drop(tx);
        assert_eq!(
            wait_for_position(&mut rx, 100, Duration::from_secs(5)).await,
            Err(Lagging { current: 10 })
        );
    }
}
