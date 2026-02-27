// src/exercises/module1_foundations/lesson_03_types.rs
//
// LESSON 3: Data Types & Shadowing
// ==================================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function returns 0 instead of the byte length of the string.
//
// SHADOWING lets you reuse a variable name with a DIFFERENT TYPE:
//   let spaces = s;              // spaces is &str
//   let spaces = spaces.len();   // shadows: spaces is now usize
//   spaces                       // returns the usize
//
// This is different from `mut` — you're creating a NEW binding.
// Unlike C#, Rust allows re-declaring a name in the same scope with a different type.
//
// Fix: replace the `0` body with:
//   let spaces = s;
//   let spaces = spaces.len();
//   spaces

pub fn string_length(s: &str) -> usize {
    // TODO: use shadowing to compute the byte length of s
    0
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_length() {
        assert_eq!(string_length("hello"), 5);
    }

    #[test]
    fn test_string_length_empty() {
        assert_eq!(string_length(""), 0);
    }

    #[test]
    fn test_string_length_with_spaces() {
        assert_eq!(string_length("hello world"), 11);
    }
}
