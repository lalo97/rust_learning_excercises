// src/exercises/module6_collections/lesson_16_collections.rs
//
// LESSON 16: Vec, HashMap, HashSet
// ===================================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The word_count function doesn't actually count words — it returns an empty map.
//
// HashMap's `.entry()` API elegantly handles insert-or-update:
//
//   *map.entry(key).or_insert(0) += 1;
//
//   • entry(key)     — get the entry for this key (present or vacant)
//   • .or_insert(0)  — insert 0 if key doesn't exist; return mutable ref to value
//   • *= ...         — modify the value in place
//
// C# equivalent (verbose):
//   if (!counts.ContainsKey(word)) counts[word] = 0;
//   counts[word]++;
//
// Fix: replace the `todo!()` with a for loop + entry API

use std::collections::HashMap;

pub fn word_count(text: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();

    for word in text.split_whitespace() {
        todo!() // BUG: use entry API: *counts.entry(word.to_string()).or_insert(0) += 1;
    }

    counts
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count_basic() {
        let counts = word_count("hello world hello");
        assert_eq!(counts["hello"], 2);
        assert_eq!(counts["world"], 1);
    }

    #[test]
    fn test_word_count_empty() {
        let counts = word_count("");
        assert!(counts.is_empty());
    }

    #[test]
    fn test_word_count_single() {
        let counts = word_count("rust");
        assert_eq!(counts["rust"], 1);
    }
}
