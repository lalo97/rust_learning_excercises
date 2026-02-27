// src/exercises/module4_structs_enums/lesson_10_structs.rs
//
// LESSON 10: Structs & impl
// ===========================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The `area` method is not implemented — it always returns 0.
//
// C#:  class Rectangle {
//          public int Width; public int Height;
//          public int Area() => Width * Height;
//      }
//
// Rust: struct Rectangle { width: u32, height: u32 }
//       impl Rectangle {
//           fn area(&self) -> u32 { self.width * self.height }
//       }
//
// `&self` borrows the struct immutably (like `this` in C# instance methods).
// Access fields with `self.field_name`.
//
// Fix: replace the `todo!()` with `self.width * self.height`

pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    pub fn area(&self) -> u32 {
        todo!() // BUG: implement this — return self.width * self.height
    }

    pub fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_area() {
        let rect = Rectangle { width: 4, height: 6 };
        assert_eq!(rect.area(), 24);
    }

    #[test]
    fn test_square_area() {
        let rect = Rectangle { width: 5, height: 5 };
        assert_eq!(rect.area(), 25);
    }

    #[test]
    fn test_perimeter() {
        let rect = Rectangle { width: 3, height: 4 };
        assert_eq!(rect.perimeter(), 14);
    }
}
