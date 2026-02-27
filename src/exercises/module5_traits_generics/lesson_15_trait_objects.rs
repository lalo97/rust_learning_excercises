// src/exercises/module5_traits_generics/lesson_15_trait_objects.rs
//
// LESSON 15: Trait Objects (dyn)
// ================================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: all_sounds() returns an empty Vec.
// You need to build a Vec of heterogeneous Animal implementors using Box<dyn Animal>.
//
// `dyn Animal` is a trait object — a "fat pointer" containing:
//   • A pointer to the data
//   • A pointer to the vtable (method dispatch table)
// This is exactly how C# interface references work at runtime.
//
//   C#:   IAnimal[] animals = { new Dog(), new Cat() };  // runtime dispatch
//   Rust: let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog {}), Box::new(Cat {})];
//
// NOTE: You CANNOT write `Vec<Animal>` because trait objects have unknown size.
//       `Box<dyn Animal>` wraps it in a heap allocation with known pointer size.
//
// Generics vs dyn:
//   Generics (<T: Animal>)  — compile-time, monomorphized, faster
//   dyn Animal              — runtime, flexible, slight overhead
//
// Fix: change `vec![]` to:
//   vec![Box::new(Dog {}) as Box<dyn Animal>, Box::new(Cat {})]

pub trait Animal {
    fn sound(&self) -> &str;
}

pub struct Dog;
pub struct Cat;

impl Animal for Dog {
    fn sound(&self) -> &str { "woof" }
}

impl Animal for Cat {
    fn sound(&self) -> &str { "meow" }
}

pub fn all_sounds() -> Vec<String> {
    // BUG: returns empty vec — build a Vec<Box<dyn Animal>> and collect sounds
    let animals: Vec<Box<dyn Animal>> = vec![]; // Fix: add Box::new(Dog {}) and Box::new(Cat {})
    animals.iter().map(|a| a.sound().to_string()).collect()
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_sounds() {
        let sounds = all_sounds();
        assert_eq!(sounds, vec!["woof", "meow"]);
    }

    #[test]
    fn test_sound_count() {
        assert_eq!(all_sounds().len(), 2);
    }
}
