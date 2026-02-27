// src/exercises/module4_structs_enums/lesson_12_option_result.rs
//
// LESSON 12: Option & Result
// ============================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function always returns Ok(0) and ignores the input.
// It should parse s, double it, and propagate any parse errors.
//
// Rust has no null and no exceptions. Instead:
//   Option<T>   = Some(value) | None        (replaces nullable references)
//   Result<T,E> = Ok(value)   | Err(error)  (replaces exceptions)
//
// The `?` OPERATOR:
//   In a function returning Result<T,E>, using `?` after a Result will:
//     • Unwrap the Ok(value) if successful
//     • Return Err(e) early if not
//
//   let n: i32 = s.parse()?;   // parses or early-returns the error
//   Ok(n * 2)                  // wrap the success value in Ok()
//
// C# equivalent (verbose):
//   if (!int.TryParse(s, out int n)) return Result.Fail(error);
//   return Result.Ok(n * 2);
//
// Fix: replace the body with:
//   let n: i32 = s.parse()?;
//   Ok(n * 2)

pub fn parse_and_double(s: &str) -> Result<i32, std::num::ParseIntError> {
    // TODO: parse s with ?, double the result, return Ok(n * 2)
    Ok(0) // BUG: always returns 0 — implement with parse() and ?
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_input() {
        assert_eq!(parse_and_double("21"), Ok(42));
    }

    #[test]
    fn test_invalid_input_returns_err() {
        // Should return Err, not panic and not Ok
        assert!(parse_and_double("abc").is_err());
    }

    #[test]
    fn test_negative() {
        assert_eq!(parse_and_double("-5"), Ok(-10));
    }
}
