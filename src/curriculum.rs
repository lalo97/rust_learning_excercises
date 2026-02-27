pub struct LessonMeta {
    pub id: u8,
    pub title: &'static str,
    pub module: &'static str,
    pub description: &'static str,
    pub test_module_path: &'static str,
    pub file_path: &'static str,
    pub hints: &'static [&'static str],
    pub objectives: &'static [&'static str],
}

pub fn build_curriculum() -> Vec<LessonMeta> {
    vec![
        // ── Module 1: Foundations ────────────────────────────────────────────────
        LessonMeta {
            id: 1,
            title: "Hello, Rust!",
            module: "Module 1: Foundations",
            description: "\
Rust programs start in `main()`, just like C. Output uses the `println!` macro — \
note the `!` which marks it as a macro, not a regular function call.\n\
\n\
C#:     Console.WriteLine(\"Hello, World!\");\n\
Python: print(\"Hello, World!\")\n\
Rust:   println!(\"Hello, World!\");",
            test_module_path: "exercises::module1_foundations::lesson_01_hello",
            file_path: "src/exercises/module1_foundations/lesson_01_hello.rs",
            hints: &[
                "Macros in Rust are called with `!`. Check the spelling: `println!`",
                "The argument to println! is a format string: println!(\"Hello, World!\");",
                "The function signature should stay `pub fn hello() -> String`. Return a String with `String::from(\"Hello, World!\")`",
            ],
            objectives: &[
                "Fix the function so it returns the string \"Hello, World!\"",
                "Understand that println! is a macro (note the !)",
            ],
        },
        LessonMeta {
            id: 2,
            title: "Variables & Mutability",
            module: "Module 1: Foundations",
            description: "\
In Rust, ALL variables are immutable by default — the opposite of C# and Python.\n\
\n\
C#:     var x = 5; x = 6;  // works — C# vars are mutable by default\n\
Python: x = 5; x = 6       # works — Python vars are always mutable\n\
Rust:   let x = 5; x = 6;  // ERROR: cannot assign twice to immutable variable\n\
        let mut x = 5; x = 6;  // OK — `mut` opts into mutability",
            test_module_path: "exercises::module1_foundations::lesson_02_variables",
            file_path: "src/exercises/module1_foundations/lesson_02_variables.rs",
            hints: &[
                "Add `mut` after `let` to allow reassignment: `let mut x = 5;`",
                "The full fix: change `let x = 5;` to `let mut x = 5;`",
            ],
            objectives: &[
                "Fix the function by making the variable mutable with `let mut`",
                "Understand that Rust variables are immutable by default",
            ],
        },
        LessonMeta {
            id: 3,
            title: "Data Types & Shadowing",
            module: "Module 1: Foundations",
            description: "\
Rust has a strict static type system similar to C#. Common scalar types:\n\
  i32, i64, u32, u64 — signed/unsigned integers\n\
  f32, f64           — floating point\n\
  bool               — true/false\n\
  char               — Unicode scalar ('a', '🦀')\n\
  &str, String       — string slice / owned string\n\
\n\
SHADOWING lets you re-declare a variable with the same name (even with a\n\
different type), unlike C# where this is a compile error:\n\
  let x = 5;       // x is i32\n\
  let x = x + 1;   // shadow: new x = 6",
            test_module_path: "exercises::module1_foundations::lesson_03_types",
            file_path: "src/exercises/module1_foundations/lesson_03_types.rs",
            hints: &[
                "Use shadowing: `let spaces = spaces.len();` — this redeclares spaces as usize",
                "Don't use `mut` here; use a new `let` binding with the same name",
                "The full fix: add `let spaces = spaces.len();` after the first `let spaces = ...;`",
            ],
            objectives: &[
                "Use shadowing to convert a &str variable to its byte length (usize)",
                "Understand that shadowing creates a new binding — even with a different type",
            ],
        },
        // ── Module 2: Control Flow ───────────────────────────────────────────────
        LessonMeta {
            id: 4,
            title: "If/Else as Expressions",
            module: "Module 2: Control Flow",
            description: "\
In Rust, `if` is an EXPRESSION — it produces a value. This is like C#'s\n\
ternary `condition ? a : b`, but more powerful because it's a full if/else.\n\
\n\
C#:     string result = x > 0 ? \"positive\" : \"non-positive\";\n\
Python: result = \"positive\" if x > 0 else \"non-positive\"\n\
Rust:   let result = if x > 0 { \"positive\" } else { \"non-positive\" };\n\
\n\
IMPORTANT: Both branches must return the same type, and there's no semicolon\n\
on the last expression in each branch (that would make it a statement → ()).",
            test_module_path: "exercises::module2_control_flow::lesson_04_if_else",
            file_path: "src/exercises/module2_control_flow/lesson_04_if_else.rs",
            hints: &[
                "Remove the semicolons after `\"positive\"` and `\"non-positive\"` inside the branches",
                "An expression without `;` is the return value of the block",
                "The if expression: `if n > 0 { \"positive\" } else { \"non-positive\" }` — no semicolons inside",
            ],
            objectives: &[
                "Fix the if/else expression so it returns a &str value",
                "Understand that removing ; from the last line of a block makes it an expression",
            ],
        },
        LessonMeta {
            id: 5,
            title: "Loops",
            module: "Module 2: Control Flow",
            description: "\
Rust has three loop constructs:\n\
  loop { }          — loops forever (use `break value` to exit with a value)\n\
  while condition { }  — like C#/Python while\n\
  for item in iter { } — like Python's for-in, or C# foreach\n\
\n\
Ranges:\n\
  0..5    → 0,1,2,3,4    (exclusive end, like Python range(5))\n\
  0..=5   → 0,1,2,3,4,5  (inclusive end, like C# Enumerable.Range(0,6))\n\
\n\
`loop` can return a value:\n\
  let result = loop { counter += 1; if counter == 10 { break counter * 2; } };",
            test_module_path: "exercises::module2_control_flow::lesson_05_loops",
            file_path: "src/exercises/module2_control_flow/lesson_05_loops.rs",
            hints: &[
                "Use `for i in 1..=n` to iterate from 1 through n inclusive",
                "Accumulate with `sum += i;` inside the loop body",
                "The full fix: `for i in 1..=n { sum += i; }`",
            ],
            objectives: &[
                "Use a for loop with an inclusive range `1..=n`",
                "Understand Rust range syntax: `..` exclusive, `..=` inclusive",
            ],
        },
        LessonMeta {
            id: 6,
            title: "Match Expressions",
            module: "Module 2: Control Flow",
            description: "\
`match` is Rust's exhaustive pattern matching — like a supercharged `switch`.\n\
\n\
C#:     switch (x) { case 1: ...; break; default: ...; break; }\n\
Rust:   match x { 1 => ..., _ => ... }\n\
\n\
Key differences from C# switch:\n\
  • No fallthrough — each arm is independent\n\
  • MUST be exhaustive — every possible value must be handled\n\
  • Can match ranges: `1..=5 => \"low\"`\n\
  • Can bind values, destructure, and use guards: `x if x > 10 => ...`\n\
  • Is an expression — produces a value",
            test_module_path: "exercises::module2_control_flow::lesson_06_match",
            file_path: "src/exercises/module2_control_flow/lesson_06_match.rs",
            hints: &[
                "The match is missing an arm for 0. Add `0 => \"zero\"` before the other arms",
                "Match arms use `=>` not `:`. Arms are separated by commas",
                "Full match: `match n { 0 => \"zero\", 1..=9 => \"small\", _ => \"large\" }`",
            ],
            objectives: &[
                "Fix the match expression to handle all cases including 0",
                "Understand match is exhaustive — every value must be handled",
            ],
        },
        // ── Module 3: Ownership ──────────────────────────────────────────────────
        LessonMeta {
            id: 7,
            title: "Ownership & Move",
            module: "Module 3: Ownership",
            description: "\
Rust's ownership system is its most unique feature. Every value has exactly\n\
ONE owner. When the owner goes out of scope, the value is dropped (freed).\n\
\n\
MOVE SEMANTICS: Assigning or passing a heap value (like String) MOVES it —\n\
the original variable becomes invalid!\n\
\n\
C#:     string a = \"hello\"; string b = a; Console.WriteLine(a); // OK — reference copy\n\
Python: a = \"hello\"; b = a; print(a)  # OK — both reference same object\n\
Rust:   let a = String::from(\"hello\"); let b = a; println!(\"{}\", a); // ERROR: moved!\n\
\n\
Copy types (i32, bool, f64, etc.) are copied instead of moved.",
            test_module_path: "exercises::module3_ownership::lesson_07_ownership",
            file_path: "src/exercises/module3_ownership/lesson_07_ownership.rs",
            hints: &[
                "After `let b = a;`, the variable `a` is moved — you can't use it again",
                "Solution 1: Use `a.clone()` to make an explicit copy: `let b = a.clone();`",
                "Solution 2: Use `b` instead of `a` after the move. Or clone before moving.",
            ],
            objectives: &[
                "Fix the code by cloning the String before it's moved",
                "Understand that assigning a String moves ownership",
            ],
        },
        LessonMeta {
            id: 8,
            title: "Borrowing & References",
            module: "Module 3: Ownership",
            description: "\
Instead of moving, you can BORROW a value with a reference:\n\
  &T      — shared (immutable) reference; many can exist simultaneously\n\
  &mut T  — exclusive (mutable) reference; only ONE at a time\n\
\n\
C# analogy: `in` parameter ≈ &T, `ref` parameter ≈ &mut T\n\
\n\
The borrow checker enforces:\n\
  • You can have EITHER multiple &T OR one &mut T — never both\n\
  • References must not outlive the value they point to\n\
\n\
This prevents data races at compile time — no locks needed!",
            test_module_path: "exercises::module3_ownership::lesson_08_borrowing",
            file_path: "src/exercises/module3_ownership/lesson_08_borrowing.rs",
            hints: &[
                "The function signature takes `&mut String` but the variable isn't declared `mut`",
                "Change `let s = String::from(...)` to `let mut s = String::from(...)`",
                "You need `let mut s` so that you can create a `&mut s` reference to pass in",
            ],
            objectives: &[
                "Fix the code so a mutable reference can be taken from the string",
                "Understand &mut requires the original variable to be declared `mut`",
            ],
        },
        LessonMeta {
            id: 9,
            title: "Lifetimes",
            module: "Module 3: Ownership",
            description: "\
Lifetimes are compile-time annotations that tell the borrow checker how long\n\
references are valid. Most of the time they're inferred, but sometimes you\n\
must annotate explicitly.\n\
\n\
C# analogy: `Span<T>` and `ref struct` have similar constraints\n\
\n\
Lifetime syntax: `'a` is a lifetime parameter\n\
  fn longest<'a>(x: &'a str, y: &'a str) -> &'a str\n\
This says: \"the returned reference lives at least as long as both inputs\"\n\
\n\
Rule: a function returning a reference must connect it to an input reference.",
            test_module_path: "exercises::module3_ownership::lesson_09_lifetimes",
            file_path: "src/exercises/module3_ownership/lesson_09_lifetimes.rs",
            hints: &[
                "The function needs a lifetime parameter to connect the output to the inputs",
                "Add `<'a>` after the function name and annotate both params and return: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`",
                "Full fix: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { if x.len() >= y.len() { x } else { y } }`",
            ],
            objectives: &[
                "Add lifetime annotations to a function that returns a reference",
                "Understand that lifetime annotations describe relationships between references",
            ],
        },
        // ── Module 4: Structs & Enums ────────────────────────────────────────────
        LessonMeta {
            id: 10,
            title: "Structs & impl",
            module: "Module 4: Structs & Enums",
            description: "\
Structs are Rust's primary way to bundle data — like C# classes without\n\
inheritance. Methods are defined in `impl` blocks.\n\
\n\
C#:     class Point { public int X; public int Y;\n\
                      public double Length() => Math.Sqrt(X*X + Y*Y); }\n\
Rust:   struct Point { x: i32, y: i32 }\n\
        impl Point { fn length(&self) -> f64 { ... } }\n\
\n\
`&self`  — borrows self immutably (like C# instance method)\n\
`&mut self` — borrows self mutably (can modify fields)\n\
`self`  — takes ownership (rare)",
            test_module_path: "exercises::module4_structs_enums::lesson_10_structs",
            file_path: "src/exercises/module4_structs_enums/lesson_10_structs.rs",
            hints: &[
                "The `area` method uses `&self` to access the struct's fields",
                "Access fields with `self.width` and `self.height`",
                "Fix: `fn area(&self) -> u32 { self.width * self.height }`",
            ],
            objectives: &[
                "Implement the `area` method on the Rectangle struct",
                "Understand how `impl` blocks add methods to structs",
            ],
        },
        LessonMeta {
            id: 11,
            title: "Enums with Data",
            module: "Module 4: Structs & Enums",
            description: "\
Rust enums are algebraic data types — each variant can carry different data.\n\
This is far more powerful than C# integer enums.\n\
\n\
C#:     enum Shape { Circle, Rectangle }  // just labels, no data\n\
Rust:   enum Shape {\n\
            Circle(f64),          // carries a radius\n\
            Rectangle(f64, f64),  // carries width and height\n\
        }\n\
\n\
You extract the data with pattern matching in `match`:\n\
  match shape {\n\
      Shape::Circle(r) => std::f64::consts::PI * r * r,\n\
      Shape::Rectangle(w, h) => w * h,\n\
  }",
            test_module_path: "exercises::module4_structs_enums::lesson_11_enums",
            file_path: "src/exercises/module4_structs_enums/lesson_11_enums.rs",
            hints: &[
                "Use match to destructure each variant and extract its data",
                "Circle(r) binds the radius to `r`; Rectangle(w, h) binds width and height",
                "Full fix: `match self { Shape::Circle(r) => PI * r * r, Shape::Rectangle(w, h) => w * h }`",
            ],
            objectives: &[
                "Implement `area()` using match to destructure enum variants",
                "Understand that enum variants can carry typed data",
            ],
        },
        LessonMeta {
            id: 12,
            title: "Option & Result",
            module: "Module 4: Structs & Enums",
            description: "\
Rust has no null. Instead it uses two enums:\n\
  Option<T>  — either `Some(value)` or `None`   (replaces nullable types)\n\
  Result<T,E> — either `Ok(value)` or `Err(error)` (replaces exceptions)\n\
\n\
C#:     int? x = null;         → Option<i32> = None\n\
        string.Parse(\"abc\")   → Result<i32, ParseIntError>\n\
\n\
The `?` OPERATOR: in a function returning Result, `?` unwraps Ok or\n\
early-returns the Err automatically:\n\
  fn parse_and_double(s: &str) -> Result<i32, _> {\n\
      let n = s.parse::<i32>()?;  // ? propagates error if parse fails\n\
      Ok(n * 2)\n\
  }",
            test_module_path: "exercises::module4_structs_enums::lesson_12_option_result",
            file_path: "src/exercises/module4_structs_enums/lesson_12_option_result.rs",
            hints: &[
                "Use the `?` operator after `.parse::<i32>()` to propagate errors",
                "The function returns `Result<i32, _>` so `?` will return early on Err",
                "Fix: `let n: i32 = s.parse()?;` then `Ok(n * 2)`",
            ],
            objectives: &[
                "Use the `?` operator to propagate errors without explicit match",
                "Understand Option<T> and Result<T,E> replace null and exceptions",
            ],
        },
        // ── Module 5: Traits & Generics ──────────────────────────────────────────
        LessonMeta {
            id: 13,
            title: "Traits",
            module: "Module 5: Traits & Generics",
            description: "\
Traits define shared behavior — like C# interfaces, but more powerful.\n\
You can implement a trait for any type, even types you didn't define\n\
(similar to C# extension methods + interfaces combined).\n\
\n\
C#:     interface IGreet { string Greet(); }\n\
        class Dog : IGreet { public string Greet() => \"Woof!\"; }\n\
\n\
Rust:   trait Greet { fn greet(&self) -> String; }\n\
        struct Dog;\n\
        impl Greet for Dog { fn greet(&self) -> String { String::from(\"Woof!\") } }",
            test_module_path: "exercises::module5_traits_generics::lesson_13_traits",
            file_path: "src/exercises/module5_traits_generics/lesson_13_traits.rs",
            hints: &[
                "Implement the `Greet` trait for the `Cat` struct",
                "Add: `impl Greet for Cat { fn greet(&self) -> String { String::from(\"Meow!\") } }`",
                "The return type is String (owned), so use String::from(\"...\") or \"...\".to_string()",
            ],
            objectives: &[
                "Implement the Greet trait for the Cat struct",
                "Understand trait implementation syntax: `impl Trait for Type`",
            ],
        },
        LessonMeta {
            id: 14,
            title: "Generics",
            module: "Module 5: Traits & Generics",
            description: "\
Generics let you write code that works with multiple types.\n\
Trait bounds constrain what the generic type can do.\n\
\n\
C#:     T Max<T>(T a, T b) where T : IComparable<T>\n\
Rust:   fn largest<T: PartialOrd>(a: T, b: T) -> T\n\
\n\
Multiple bounds use `+`:\n\
  fn print_largest<T: PartialOrd + Display>(a: T, b: T)\n\
\n\
Rust monomorphizes generics at compile time (like C++ templates),\n\
producing specialized code for each type — zero runtime overhead.",
            test_module_path: "exercises::module5_traits_generics::lesson_14_generics",
            file_path: "src/exercises/module5_traits_generics/lesson_14_generics.rs",
            hints: &[
                "Add a trait bound `PartialOrd` to allow comparison with `>`",
                "Change `fn largest<T>(` to `fn largest<T: PartialOrd>(`",
                "Full signature: `fn largest<T: PartialOrd>(list: &[T]) -> &T`",
            ],
            objectives: &[
                "Add the correct trait bound so the generic function can compare values",
                "Understand that trait bounds specify what operations a generic type supports",
            ],
        },
        LessonMeta {
            id: 15,
            title: "Trait Objects (dyn)",
            module: "Module 5: Traits & Generics",
            description: "\
Sometimes you don't know the concrete type at compile time and need\n\
RUNTIME dispatch — like C# interface variables.\n\
\n\
C#:     IGreet animal = new Dog();   // runtime dispatch\n\
Rust:   let animal: Box<dyn Greet> = Box::new(Dog {});\n\
\n\
`dyn Trait` is a fat pointer (pointer + vtable), similar to C# interface references.\n\
Use it when:\n\
  • You have a heterogeneous collection: `Vec<Box<dyn Trait>>`\n\
  • You need to return different types from a function\n\
\n\
vs generics: generics = compile-time (faster), dyn = runtime (flexible)",
            test_module_path: "exercises::module5_traits_generics::lesson_15_trait_objects",
            file_path: "src/exercises/module5_traits_generics/lesson_15_trait_objects.rs",
            hints: &[
                "The Vec needs type annotation `Vec<Box<dyn Animal>>`",
                "Use `Box::new(Dog {})` and `Box::new(Cat {})` to create boxed trait objects",
                "Full fix: `let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog {}), Box::new(Cat {})]`",
            ],
            objectives: &[
                "Store different types in a Vec using Box<dyn Trait>",
                "Understand the difference between static (generic) and dynamic dispatch",
            ],
        },
        // ── Module 6: Collections ────────────────────────────────────────────────
        LessonMeta {
            id: 16,
            title: "Vec, HashMap, HashSet",
            module: "Module 6: Collections",
            description: "\
Rust's standard collections:\n\
  Vec<T>           — growable array  (C# List<T>, Python list)\n\
  HashMap<K,V>     — hash map        (C# Dictionary<K,V>, Python dict)\n\
  HashSet<T>       — hash set        (C# HashSet<T>, Python set)\n\
\n\
The `.entry()` API is Rust's elegant way to insert-or-update:\n\
  map.entry(key).or_insert(0);         // insert 0 if missing\n\
  *map.entry(key).or_insert(0) += 1;   // increment count\n\
\n\
This replaces the C# pattern:\n\
  if (!dict.ContainsKey(k)) dict[k] = 0;\n\
  dict[k]++;",
            test_module_path: "exercises::module6_collections::lesson_16_collections",
            file_path: "src/exercises/module6_collections/lesson_16_collections.rs",
            hints: &[
                "Use the entry API: `*counts.entry(word).or_insert(0) += 1;`",
                "Iterate words with `for word in words { ... }`",
                "Full fix: replace the TODO comment with the entry API call",
            ],
            objectives: &[
                "Use HashMap's entry() API to count word frequencies",
                "Understand Vec, HashMap, and HashSet as Rust's core collections",
            ],
        },
        LessonMeta {
            id: 17,
            title: "Iterators",
            module: "Module 6: Collections",
            description: "\
Rust iterators are LAZY — they don't compute until you consume them.\n\
This is like C# LINQ (deferred execution) or Python generators.\n\
\n\
C#:     list.Where(x => x % 2 == 0).Select(x => x * x).ToList()\n\
Python: [x*x for x in lst if x % 2 == 0]\n\
Rust:   lst.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).collect::<Vec<_>>()\n\
\n\
Common iterator adapters:\n\
  .map(|x| ...)       — transform each element\n\
  .filter(|x| ...)    — keep elements matching predicate\n\
  .fold(init, |acc, x| ...) — reduce (like LINQ Aggregate)\n\
  .collect::<Vec<_>>() — consume into a collection",
            test_module_path: "exercises::module6_collections::lesson_17_iterators",
            file_path: "src/exercises/module6_collections/lesson_17_iterators.rs",
            hints: &[
                "Chain .filter() then .map() on the iterator",
                "filter keeps elements where the closure returns true",
                "Full fix: `numbers.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).collect()`",
            ],
            objectives: &[
                "Use filter() and map() iterator adapters chained together",
                "Understand that iterators are lazy and need collect() to produce a Vec",
            ],
        },
        // ── Module 7: Advanced ───────────────────────────────────────────────────
        LessonMeta {
            id: 18,
            title: "Error Handling",
            module: "Module 7: Advanced",
            description: "\
Rust doesn't have exceptions. Errors are values in the type system.\n\
This makes error handling explicit and forces you to handle failures.\n\
\n\
C#:     try { ... } catch (Exception e) { ... }  // invisible in type signature\n\
Rust:   fn do_thing() -> Result<T, E>            // error visible in signature\n\
\n\
Custom error types implement std::error::Error.\n\
The `From` trait enables automatic conversion with `?`:\n\
  impl From<ParseIntError> for MyError { ... }\n\
  // now `?` on a ParseIntError auto-converts to MyError\n\
\n\
`Box<dyn Error>` is a quick way to return any error type.",
            test_module_path: "exercises::module7_advanced::lesson_18_errors",
            file_path: "src/exercises/module7_advanced/lesson_18_errors.rs",
            hints: &[
                "The function should return `Result<i32, Box<dyn std::error::Error>>`",
                "Use `?` after `.parse::<i32>()` — it converts the error automatically with Box<dyn Error>",
                "Full fix: change return type and add `?` to both parse calls",
            ],
            objectives: &[
                "Return Result<T, Box<dyn Error>> and use ? for error propagation",
                "Understand how ? operator propagates errors up the call stack",
            ],
        },
        LessonMeta {
            id: 19,
            title: "Closures",
            module: "Module 7: Advanced",
            description: "\
Closures are anonymous functions that CAPTURE their environment.\n\
Rust has three closure traits that describe how they capture:\n\
  Fn     — borrows immutably (can be called multiple times)\n\
  FnMut  — borrows mutably (can modify captured variables)\n\
  FnOnce — takes ownership (can only be called once)\n\
\n\
C#:     Func<int,int> double = x => x * 2;   // captures by reference\n\
Rust:   let double = |x| x * 2;              // Fn: borrows, inferred\n\
        let mut count = 0;\n\
        let mut inc = || { count += 1; };    // FnMut: mutably borrows count\n\
        let s = String::from(\"hi\");\n\
        let consume = move || println!(\"{}\", s); // FnOnce: moves s in",
            test_module_path: "exercises::module7_advanced::lesson_19_closures",
            file_path: "src/exercises/module7_advanced/lesson_19_closures.rs",
            hints: &[
                "The apply_twice function needs an `Fn(i32) -> i32` bound on F",
                "Change `fn apply_twice<F>(f: F, x: i32)` to `fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32`",
                "Full fix: add `-> i32` return type and `Fn(i32) -> i32` bound, then return `f(f(x))`",
            ],
            objectives: &[
                "Fix a generic function that accepts a closure with the Fn trait bound",
                "Understand Fn/FnMut/FnOnce and when each is appropriate",
            ],
        },
    ]
}
