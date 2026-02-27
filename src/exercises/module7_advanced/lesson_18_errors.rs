// src/exercises/module7_advanced/lesson_18_errors.rs
//
// LESSON 18: Error Handling
// ===========================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function always returns Ok(0) and ignores both inputs.
// It should parse both strings, add them, propagate errors with `?`.
//
// Rust error handling philosophy:
//   Errors are VALUES in the type system — visible in the function signature.
//   No hidden exceptions like C# can throw anywhere.
//
//   C#:     int ParseAndAdd(string s1, string s2)  // might throw, you can't tell!
//   Rust:   fn add_strings(s1: &str, s2: &str) -> Result<i32, Box<dyn Error>>  // explicit!
//
// `Box<dyn std::error::Error>` is a "any error" type — accepts any error via `?`.
//
// The `?` operator propagates ANY error type that implements std::error::Error:
//   let a: i32 = s1.parse()?;   // ParseIntError → converted and returned as Err
//   let b: i32 = s2.parse()?;   // same
//   Ok(a + b)
//
// Fix: replace the body with:
//   let a: i32 = s1.parse()?;
//   let b: i32 = s2.parse()?;
//   Ok(a + b)

pub fn add_strings(s1: &str, s2: &str) -> Result<i32, Box<dyn std::error::Error>> {
    // TODO: parse both strings with ?, add them, return Ok(a + b)
    let _ = (s1, s2);
    Ok(0) // BUG: always returns 0 — implement with parse() and ?
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_valid() {
        assert_eq!(add_strings("10", "32").unwrap(), 42);
    }

    #[test]
    fn test_add_invalid_first() {
        assert!(add_strings("abc", "1").is_err());
    }

    #[test]
    fn test_add_invalid_second() {
        assert!(add_strings("5", "xyz").is_err());
    }

    #[test]
    fn test_add_negative() {
        assert_eq!(add_strings("-3", "7").unwrap(), 4);
    }
}
