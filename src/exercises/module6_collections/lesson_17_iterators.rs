// src/exercises/module6_collections/lesson_17_iterators.rs
//
// LESSON 17: Iterators
// ======================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function returns an empty Vec instead of the squares of even numbers.
//
// Rust iterators are LAZY — they produce values on demand (like C# LINQ or Python generators).
// Chain adapters and consume with .collect():
//
//   C#:    list.Where(x => x % 2 == 0).Select(x => x * x).ToList()
//   Python: [x*x for x in lst if x % 2 == 0]
//   Rust:   lst.iter()
//               .filter(|&&x| x % 2 == 0)
//               .map(|&x| x * x)
//               .collect::<Vec<_>>()
//
// Note: `.iter()` produces `&i32` references, hence the `&&x` and `&x` patterns.
// Use `.copied()` or deref in the closure to work with values directly.
//
// Fix: replace `vec![]` with an iterator chain on `numbers`

pub fn even_squares(numbers: &[i32]) -> Vec<i32> {
    numbers.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).collect()
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_even_squares() {
        let nums = vec![1, 2, 3, 4, 5, 6];
        assert_eq!(even_squares(&nums), vec![4, 16, 36]);
    }

    #[test]
    fn test_all_odd() {
        let nums = vec![1, 3, 5];
        assert_eq!(even_squares(&nums), Vec::<i32>::new());
    }

    #[test]
    fn test_empty() {
        assert_eq!(even_squares(&[]), Vec::<i32>::new());
    }
}
