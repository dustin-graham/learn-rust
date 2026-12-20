//! Module 5: enums with data, `match`, `if let`, `let else`.
//!
//! Lesson: `07-enums-and-pattern-matching.md`.
#![allow(unused_variables)]

/// Equipment a movement needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Equipment {
    Barbell,
    Dumbbell,
    Kettlebell,
    Machine,
    Cable,
    Bodyweight,
}

/// Exercise 5.1: is this a free weight?
///
/// Difficulty: ★☆☆
///
/// Barbells, dumbbells, and kettlebells are free weights. The rest are not.
///
/// Constraint: write an exhaustive `match` with no `_` arm. Then ask
/// yourself: what happens when someone adds `Equipment::Sandbag`?
/// (After that, try the `matches!` macro and compare.)
pub fn is_free_weight(equipment: Equipment) -> bool {
    todo!()
}

/// A load on the bar, in one of several forms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BarLoad {
    /// Only the athlete's body weight (push-up, pull-up).
    Bodyweight,
    /// Kilograms.
    Kg(f64),
    /// Pounds.
    Lb(f64),
    /// Body weight plus extra kilograms (weighted dip).
    BodyweightPlusKg(f64),
}

/// Pounds to kilograms, exact by definition.
pub const KG_PER_LB: f64 = 0.453_592_37;

impl BarLoad {
    /// Exercise 5.2: normalize a load to kilograms.
    ///
    /// Difficulty: ★☆☆
    ///
    /// ```text
    /// BarLoad::Kg(100.0).to_kg(80.0)              == 100.0
    /// BarLoad::Lb(225.0).to_kg(80.0)              ≈ 102.06
    /// BarLoad::Bodyweight.to_kg(80.0)             == 80.0
    /// BarLoad::BodyweightPlusKg(20.0).to_kg(80.0) == 100.0
    /// ```
    pub fn to_kg(&self, bodyweight_kg: f64) -> f64 {
        todo!()
    }
}

/// Where a workout session is in its lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    NotStarted,
    InProgress { sets_logged: u32 },
    Completed { sets_logged: u32 },
    Abandoned,
}

/// Something the athlete does to a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    Start,
    LogSet,
    Complete,
    Abandon,
}

/// Exercise 5.3: a small state machine.
///
/// Difficulty: ★★☆
///
/// Rules:
///
/// - `NotStarted` + `Start` → `InProgress { sets_logged: 0 }`
/// - `InProgress { n }` + `LogSet` → `InProgress { n + 1 }`
/// - `InProgress { n }` + `Complete` → `Completed { n }`, only if `n > 0`
/// - `InProgress { .. }` + `Abandon` → `Abandoned`
/// - anything else → `None` (the action is not allowed)
///
/// Use one `match` on the tuple `(status, action)`. Use a match guard
/// (`if n > 0`) for the `Complete` rule.
///
/// This is a preview of the capstone's `decide` and `evolve` functions.
/// The capstone is more forgiving: a repeated `Complete` on a completed
/// session is a no-op there, not an error. Here, keep the rules above.
pub fn transition(status: SessionStatus, action: SessionAction) -> Option<SessionStatus> {
    todo!()
}

/// A token of a Reverse Polish Notation expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Num(i64),
    Add,
    Sub,
    Mul,
}

/// Exercise 5.4: evaluate Reverse Polish Notation.
///
/// Difficulty: ★★★
///
/// Push numbers on a stack (`Vec<i64>`). An operator pops the right
/// operand, then the left operand, and pushes the result.
///
/// ```text
/// [Num(2), Num(3), Add, Num(4), Mul]  =>  Some(20)     // (2 + 3) * 4
/// [Num(5), Num(9), Sub]               =>  Some(-4)
/// ```
///
/// Return `None` when:
/// - an operator finds fewer than two values,
/// - the stack does not hold exactly one value at the end,
/// - arithmetic overflows (use `checked_add`, `checked_sub`, `checked_mul`).
///
/// Try `let Some(right) = stack.pop() else { return None; };`.
/// Target: O(n) time, O(n) space.
pub fn eval_rpn(tokens: &[Token]) -> Option<i64> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use SessionAction::*;
    use SessionStatus::*;
    use Token::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn free_weights() {
        assert!(is_free_weight(Equipment::Barbell));
        assert!(is_free_weight(Equipment::Dumbbell));
        assert!(is_free_weight(Equipment::Kettlebell));
    }

    #[test]
    fn not_free_weights() {
        assert!(!is_free_weight(Equipment::Machine));
        assert!(!is_free_weight(Equipment::Cable));
        assert!(!is_free_weight(Equipment::Bodyweight));
    }

    #[test]
    fn load_kg_and_lb() {
        assert!(close(BarLoad::Kg(100.0).to_kg(80.0), 100.0));
        assert!(close(BarLoad::Lb(225.0).to_kg(80.0), 102.058_283_25));
    }

    #[test]
    fn load_bodyweight_variants() {
        assert!(close(BarLoad::Bodyweight.to_kg(80.0), 80.0));
        assert!(close(BarLoad::BodyweightPlusKg(20.0).to_kg(80.0), 100.0));
    }

    #[test]
    fn session_happy_path() {
        let s = transition(NotStarted, Start).unwrap();
        assert_eq!(s, InProgress { sets_logged: 0 });
        let s = transition(s, LogSet).unwrap();
        let s = transition(s, LogSet).unwrap();
        assert_eq!(s, InProgress { sets_logged: 2 });
        assert_eq!(transition(s, Complete), Some(Completed { sets_logged: 2 }));
    }

    #[test]
    fn session_cannot_complete_without_sets() {
        assert_eq!(transition(InProgress { sets_logged: 0 }, Complete), None);
    }

    #[test]
    fn session_abandon() {
        assert_eq!(
            transition(InProgress { sets_logged: 0 }, Abandon),
            Some(Abandoned)
        );
        assert_eq!(transition(NotStarted, Abandon), None);
    }

    #[test]
    fn session_terminal_states_reject_everything() {
        for action in [Start, LogSet, Complete, Abandon] {
            assert_eq!(transition(Completed { sets_logged: 1 }, action), None);
            assert_eq!(transition(Abandoned, action), None);
        }
    }

    #[test]
    fn session_cannot_start_twice_or_log_before_start() {
        assert_eq!(transition(InProgress { sets_logged: 3 }, Start), None);
        assert_eq!(transition(NotStarted, LogSet), None);
    }

    #[test]
    fn rpn_basic() {
        assert_eq!(eval_rpn(&[Num(2), Num(3), Add, Num(4), Mul]), Some(20));
        assert_eq!(eval_rpn(&[Num(5), Num(9), Sub]), Some(-4));
        assert_eq!(eval_rpn(&[Num(7)]), Some(7));
    }

    #[test]
    fn rpn_underflow() {
        assert_eq!(eval_rpn(&[Num(1), Add]), None);
        assert_eq!(eval_rpn(&[Mul]), None);
    }

    #[test]
    fn rpn_leftover_or_empty() {
        assert_eq!(eval_rpn(&[Num(1), Num(2)]), None);
        assert_eq!(eval_rpn(&[]), None);
    }

    #[test]
    fn rpn_overflow() {
        assert_eq!(eval_rpn(&[Num(i64::MAX), Num(1), Add]), None);
        assert_eq!(eval_rpn(&[Num(i64::MIN), Num(1), Sub]), None);
        assert_eq!(eval_rpn(&[Num(i64::MAX), Num(2), Mul]), None);
    }
}
