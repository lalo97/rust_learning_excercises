// src/exercises/module7_advanced/lesson_19_closures.rs
//
// LESSON 19: Closures
// =====================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: apply_twice always returns 0 instead of applying f twice.
//
// Closures are anonymous functions that capture their environment.
// Rust has three closure traits:
//   Fn(T) -> R      — borrows immutably, can be called many times
//   FnMut(T) -> R   — borrows mutably, may modify captured state
//   FnOnce(T) -> R  — takes ownership, can only be called once
//
//   C#:   Func<int,int> double = x => x * 2;     // always Func, C# handles capture
//   Rust: let double = |x: i32| x * 2;           // Fn — inferred from usage
//
// A function that ACCEPTS a closure must declare a trait bound:
//   C#:   void ApplyTwice(Func<int,int> f, int x)
//   Rust: fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32
//
// `move` closures take ownership: `let consume = move || println!("{}", s);`
//
// Fix: replace `0` with `f(f(x))`

pub fn apply_twice<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    // TODO: apply f to x, then apply f to the result
    let _ = (f, x);
    0 // BUG: should be f(f(x))
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_double_twice() {
        let double = |x| x * 2;
        assert_eq!(apply_twice(double, 3), 12); // 3 → 6 → 12
    }

    #[test]
    fn test_add_three_twice() {
        assert_eq!(apply_twice(|x| x + 3, 10), 16); // 10 → 13 → 16
    }

    #[test]
    fn test_identity() {
        assert_eq!(apply_twice(|x| x, 42), 42);
    }
}
