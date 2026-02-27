// src/exercises/module1_foundations/lesson_02_variables.rs
//
// LESSON 2: Variables & Mutability
// ==================================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function returns 5 instead of 6 because x is immutable.
//
// In Rust, variables are IMMUTABLE by default — unlike C# and Python:
//   C#:     var x = 5; x = 6;   // OK — C# vars are mutable by default
//   Python: x = 5; x = 6        // OK — Python vars are always mutable
//   Rust:   let x = 5; x = 6;   // ERROR: cannot assign twice to immutable variable
//
// To make a variable mutable in Rust, add `mut` after `let`:
//   let mut x = 5;  // now x is mutable
//   x = 6;          // OK
//
// Fix: change `let x = 5;` to `let mut x = 5;` and add `x = 6;` after it.

pub fn increment() -> i32 {
    let x = 5;
    // TODO: make x mutable with `let mut x = 5;` then add `x = 6;`
    i32::from(x)
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_increment() {
        assert_eq!(increment(), 6);
    }
}
