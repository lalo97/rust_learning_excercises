// src/exercises/module5_traits_generics/lesson_13_traits.rs
//
// LESSON 13: Traits
// ==================
// YOUR TASK: Fix the code below so the tests pass.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: Cat's greet() returns "..." instead of "Meow!"
//
// Traits define shared behavior — like C# interfaces.
//   C#:   interface IGreet { string Greet(); }
//         class Cat : IGreet { public string Greet() => "Meow!"; }
//   Rust: trait Greet { fn greet(&self) -> String; }
//         impl Greet for Cat { fn greet(&self) -> String { String::from("Meow!") } }
//
// Key Rust advantages over C# interfaces:
//   • You can impl a trait for ANY type, even ones you didn't define
//   • Traits can have default implementations
//   • Multiple traits can be implemented for the same type
//
// Fix: change `String::from("...")` to `String::from("Meow!")`

pub trait Greet {
    fn greet(&self) -> String;
}

pub struct Dog;
pub struct Cat;

impl Greet for Dog {
    fn greet(&self) -> String {
        String::from("Woof!")
    }
}

impl Greet for Cat {
    fn greet(&self) -> String {
        String::from("...") // BUG: change "..." to "Meow!"
    }
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dog_greet() {
        let dog = Dog;
        assert_eq!(dog.greet(), "Woof!");
    }

    #[test]
    fn test_cat_greet() {
        let cat = Cat;
        assert_eq!(cat.greet(), "Meow!");
    }
}
