// src/exercises/module1_foundations/lesson_01_hello.rs
//
// LESSON 1: Hello, Rust!
// =======================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function body is missing. It should return the string "Hello, World!".
//
// C#:     return "Hello, World!";
// Python: return "Hello, World!"
// Rust:   String::from("Hello, World!")   ← no semicolon = expression = return value
//
// In Rust, the last expression in a function (without `;`) is the return value.
// `String::from(...)` creates an owned String from a string literal.

pub fn hello() -> String {
    // TODO: return the string "Hello, World!"
    todo!()
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello_world() {
        assert_eq!(hello(), "Hello, World!");
    }
}
