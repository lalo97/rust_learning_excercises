// src/exercises/module5_traits_generics/lesson_14_generics.rs
//
// LESSON 14: Generics
// =====================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function always returns the first element instead of the largest.
// It's missing the `PartialOrd` trait bound that enables `>` comparisons.
//
// Without bounds, a generic type T supports NO operations at all.
// You must declare what T can do via trait bounds:
//
//   C#:   T Largest<T>(T[] arr) where T : IComparable<T>
//   Rust: fn largest<T: PartialOrd>(list: &[T]) -> &T
//
// `PartialOrd` provides: >, <, >=, <= comparisons.
// `Ord` provides total ordering (works with .sort()), requires PartialOrd.
//
// Fix: add `PartialOrd` bound and implement the comparison loop:
//   fn largest<T: PartialOrd>(list: &[T]) -> &T {
//       let mut largest = &list[0];
//       for item in list { if item > largest { largest = item; } }
//       largest
//   }

pub fn largest<T>(list: &[T]) -> &T {
    // BUG: always returns first element — add PartialOrd bound and implement comparison
    &list[0]
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_largest_numbers() {
        let numbers = vec![34, 50, 25, 100, 65];
        assert_eq!(*largest(&numbers), 100);
    }

    #[test]
    fn test_largest_chars() {
        let chars = vec!['y', 'm', 'a', 'q'];
        assert_eq!(*largest(&chars), 'y');
    }

    #[test]
    fn test_largest_single() {
        let single = vec![42];
        assert_eq!(*largest(&single), 42);
    }
}
