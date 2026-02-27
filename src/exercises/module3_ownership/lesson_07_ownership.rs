// src/exercises/module3_ownership/lesson_07_ownership.rs
//
// LESSON 7: Ownership & Move
// ============================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: s2 is an empty string instead of a clone of s1.
//
// In Rust, assigning a String MOVES it — the original becomes invalid:
//   let s1 = String::from("Hello");
//   let s2 = s1;              // s1 is MOVED into s2
//   println!("{}", s1);       // ERROR: use of moved value: `s1`
//
// C# / Python: both variables would reference the same object — no problem.
// Rust:        move semantics prevent double-free and data races.
//
// To keep both variables valid, use .clone() for an explicit deep copy:
//   let s2 = s1.clone();      // s1 stays valid, s2 is an independent copy
//
// Fix: change `String::from("")` to `s1.clone()`
// (Copy types like i32 clone automatically — only heap types like String need .clone())

pub fn combine() -> String {
    let s1 = String::from("Hello");
    let s2 = String::from(""); // BUG: should be s1.clone()
    format!("{} {}", s1, s2)
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combine() {
        assert_eq!(combine(), "Hello Hello");
    }
}
