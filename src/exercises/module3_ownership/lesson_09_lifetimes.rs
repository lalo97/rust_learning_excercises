// src/exercises/module3_ownership/lesson_09_lifetimes.rs
//
// LESSON 9: Lifetimes
// =====================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function always returns a placeholder instead of the longer string.
// You need to add lifetime annotations AND implement the logic correctly.
//
// When a function returns a reference that could come from multiple inputs,
// the compiler needs lifetime annotations to track validity:
//
//   fn longest(x: &str, y: &str) -> &str { ... }
//   ↑ ERROR: missing lifetime specifier — which input does the output borrow from?
//
//   fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { ... }
//   ↑ OK: output lives at least as long as the shorter of x and y
//
// C# analogy: Like `Span<T>` constraints — the compiler ensures you don't
// return a reference that outlives the data it points to.
//
// Fix the signature AND implement the body:
//   pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
//       if x.len() >= y.len() { x } else { y }
//   }

pub fn longest<'a>(_x: &'a str, _y: &'a str) -> &'a str {
    // BUG: returns a placeholder — change signature and implement correctly
    // Hint: fn longest<'a>(x: &'a str, y: &'a str) -> &'a str
    _x
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest_first() {
        let s1 = String::from("long string");
        let s2 = String::from("short");
        assert_eq!(longest(&s1, &s2), "long string");
    }

    #[test]
    fn test_longest_second() {
        assert_eq!(longest("hi", "hello world"), "hello world");
    }

    #[test]
    fn test_longest_equal() {
        assert_eq!(longest("abc", "xyz"), "abc");
    }
}
