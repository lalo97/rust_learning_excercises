// src/exercises/module3_ownership/lesson_08_borrowing.rs
//
// LESSON 8: Borrowing & References
// ===================================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function returns "Hello" without appending ", World!" because
// the push_str_to call is commented out — and it would be a compile error
// anyway because `s` is not declared `mut`.
//
// Rule: to create a mutable reference `&mut T`, the original variable
// must be declared with `mut`:
//   let s = String::from("Hello");     // immutable — can't take &mut s
//   let mut s = String::from("Hello"); // mutable   — can take &mut s
//
// C# analogy: `ref` parameters require the argument variable to be declared
// (though C# doesn't enforce const-by-default like Rust does).
//
// Two fixes needed:
//   1. Change `let s = String::from(...)` to `let mut s = String::from(...)`
//   2. Uncomment the `push_str_to(&mut s, ", World!");` line

pub fn append_world() -> String {
    let s = String::from("Hello"); // BUG: change to `let mut s`

    // push_str_to(&mut s, ", World!"); // BUG: uncomment this line too
    s
}

fn push_str_to(s: &mut String, suffix: &str) {
    s.push_str(suffix);
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_world() {
        assert_eq!(append_world(), "Hello, World!");
    }
}
