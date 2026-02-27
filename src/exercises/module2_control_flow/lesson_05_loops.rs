// src/exercises/module2_control_flow/lesson_05_loops.rs
//
// LESSON 5: Loops
// =================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The function should sum all numbers from 1 to n (inclusive),
// but the range `1..n` is EXCLUSIVE — it goes from 1 to n-1.
//
// Range syntax:
//   1..n    → 1, 2, ..., n-1   (exclusive end — like Python range(1, n))
//   1..=n   → 1, 2, ..., n     (inclusive end — like C# Enumerable.Range(1, n))
//
// Fix: change `1..n` to `1..=n`

pub fn sum_to(n: u32) -> u32 {
    let mut sum: u32 = 0;
    for i in 1..n {
        sum += i;
    }
    sum
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_to_5() {
        // 1 + 2 + 3 + 4 + 5 = 15
        assert_eq!(sum_to(5), 15);
    }

    #[test]
    fn test_sum_to_1() {
        assert_eq!(sum_to(1), 1);
    }

    #[test]
    fn test_sum_to_10() {
        // 1+2+...+10 = 55
        assert_eq!(sum_to(10), 55);
    }
}
