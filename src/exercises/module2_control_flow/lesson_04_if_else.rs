// src/exercises/module2_control_flow/lesson_04_if_else.rs
//
// LESSON 4: If/Else as Expressions
// ===================================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function always returns "non-positive" regardless of the input.
//
// In Rust, `if` is an EXPRESSION — it produces a value. This is like
// C#'s ternary `condition ? a : b`, but more powerful.
//
//   C#:     string result = n > 0 ? "positive" : "non-positive";
//   Python: result = "positive" if n > 0 else "non-positive"
//   Rust:   let result = if n > 0 { "positive" } else { "non-positive" };
//
// Key rule: the last expression in a block (without `;`) is its value.
// Adding `;` makes it a STATEMENT → the block produces `()` instead.
//
// Fix: replace the body with:
//   if n > 0 { "positive" } else { "non-positive" }
// (No semicolons on the string literals inside the branches!)

pub fn classify(n: i32) -> &'static str {
    // TODO: return "positive" if n > 0, else "non-positive"
    // Use: if n > 0 { "positive" } else { "non-positive" }

    "non-positive"
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_positive() {
        assert_eq!(classify(5), "positive");
    }

    #[test]
    fn test_non_positive() {
        assert_eq!(classify(-3), "non-positive");
    }

    #[test]
    fn test_zero() {
        assert_eq!(classify(0), "non-positive");
    }
}
