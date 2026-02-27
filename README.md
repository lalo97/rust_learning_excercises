# Rust Tour: An Interactive Rust Tutorial

A self-contained, interactive CLI learning platform for Rust. Work through 19 hands-on lessons organized into 7 modules — edit code, run tests, and advance at your own pace entirely from the terminal.

## Prerequisites

- [Rust and Cargo](https://rustup.rs) (install via `rustup`)

## Getting Started

```bash
git clone <repo>
cd rust_api_example
cargo run
```

The app picks up where you left off between sessions automatically.

## How It Works

1. The app displays a lesson with a description, objectives, and the file to edit
2. Open the exercise file shown in the prompt in your editor and fill in the `todo!()` placeholder
3. Press **ENTER** in the terminal to run the tests
4. Fix any errors and press **ENTER** again to retry
5. Once all tests pass, the app advances to the next lesson automatically

## Controls

| Key | Action |
|-----|--------|
| ENTER | Run tests for the current lesson |
| H | Show the next hint |
| Q | Save progress and quit |

## Curriculum

| Module | Lessons |
|--------|---------|
| **Module 1: Foundations** | Hello, Rust! · Variables & Mutability · Data Types & Shadowing |
| **Module 2: Control Flow** | If/Else as Expressions · Loops · Match Expressions |
| **Module 3: Ownership** | Ownership & Move · Borrowing & References · Lifetimes |
| **Module 4: Structs & Enums** | Structs & impl · Enums with Data · Option & Result |
| **Module 5: Traits & Generics** | Traits · Generics · Trait Objects (dyn) |
| **Module 6: Collections** | Vec, HashMap, HashSet · Iterators |
| **Module 7: Advanced** | Error Handling · Closures |

Exercise files are located at `src/exercises/moduleN_name/lesson_NN_name.rs`.

## Hints

- Press **H** at any time to reveal the next hint for the current lesson
- After every 3 failed attempts, a hint is shown automatically
- Each lesson has up to 3 hints; once exhausted, you're pointed to the Rust Book

## Progress

Progress is saved to `.tutorial_progress.json` in the project root. To resume, just run `cargo run` — the app starts at your first incomplete lesson.

To reset all progress and start over:

```bash
cargo run -- --reset
```

## Tips for Success

- Keep the exercise file open in your editor alongside the terminal
- Read the lesson description carefully — it explains the concept and shows C# and Python equivalents
- Use hints freely; they give progressively more specific guidance
- If you're stuck, check [The Rust Book](https://doc.rust-lang.org/book/) for deeper explanations
