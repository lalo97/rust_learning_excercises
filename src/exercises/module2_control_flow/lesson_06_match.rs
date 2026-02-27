// src/exercises/module2_control_flow/lesson_06_match.rs
//
// LESSON 6: Match Expressions
// =============================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The match is not exhaustive — it doesn't handle the value 0.
// Rust's match MUST cover every possible value (unlike C# switch which
// has an implicit fallthrough to default).
//
// Current arms:
//   1..=9 => "small"    ← 0 is NOT in this range
//   _ => "large"        ← this catches everything EXCEPT when 0 falls through before it
//
// Wait — actually `_` does catch 0. The real bug is: there's no arm for 0
// to return "zero". The `_` arm returns "large" for 0, which is wrong.
//
// Fix: add `0 => "zero",` as the first arm

pub fn classify_number(n: u32) -> &'static str {
    match n {
        1..=9 => "small",   // BUG: 0 falls to `_` and gets "large" — wrong!
        _ => "large",
    }
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        assert_eq!(classify_number(0), "zero");
    }

    #[test]
    fn test_small() {
        assert_eq!(classify_number(5), "small");
    }

    #[test]
    fn test_large() {
        assert_eq!(classify_number(100), "large");
    }
}
