// src/exercises/module4_structs_enums/lesson_11_enums.rs
//
// LESSON 11: Enums with Data
// ============================
// YOUR TASK: Fix the function below so the test passes.
// Edit THIS file, then press ENTER in the tutorial.

// BUG: The `area` method always returns 0.0 — it needs to use `match`
// to destructure the enum variants and compute the correct area.
//
// C# enums are just integer labels — they can't carry data.
// Rust enums are ALGEBRAIC DATA TYPES — each variant carries typed data:
//
//   enum Shape {
//       Circle(f64),          // carries a radius
//       Rectangle(f64, f64),  // carries width and height
//   }
//
// Use match to extract the data:
//   match self {
//       Shape::Circle(r)       => std::f64::consts::PI * r * r,
//       Shape::Rectangle(w, h) => w * h,
//   }

pub enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64), // base, height
}

impl Shape {
    pub fn area(&self) -> f64 {
        todo!() // BUG: implement match over self to compute area
        // Circle:    PI * r^2
        // Rectangle: w * h
        // Triangle:  0.5 * base * height
    }
}

// ============================================================
//  TESTS — do NOT edit below this line
// ============================================================
#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_circle_area() {
        let c = Shape::Circle(3.0);
        let expected = PI * 9.0;
        assert!((c.area() - expected).abs() < 1e-10);
    }

    #[test]
    fn test_rectangle_area() {
        let r = Shape::Rectangle(4.0, 5.0);
        assert_eq!(r.area(), 20.0);
    }

    #[test]
    fn test_triangle_area() {
        let t = Shape::Triangle(6.0, 4.0);
        assert_eq!(t.area(), 12.0);
    }
}
