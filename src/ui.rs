use crate::curriculum::LessonMeta;
use crate::progress::ProgressState;
use colored::Colorize;
use crossterm::{execute, terminal};
use std::io::{stdout, Write};

const WIDTH: usize = 68;

pub fn clear_screen() {
    let _ = execute!(stdout(), terminal::Clear(terminal::ClearType::All));
    let _ = execute!(stdout(), crossterm::cursor::MoveTo(0, 0));
}

pub fn render_header(lesson: &LessonMeta, progress: &ProgressState, total: usize) {
    let completed = progress.completed.len();
    let bar = progress_bar(completed, total);
    let pct = if total > 0 { completed * 100 / total } else { 0 };

    println!("{}", divider());
    println!(
        "  {}  {}  {}",
        "RUST TOUR".cyan().bold(),
        "▶".bright_black(),
        lesson.module.white().bold()
    );
    println!(
        "  Progress: {} {}/{} ({}%)",
        bar,
        completed.to_string().green(),
        total.to_string().white(),
        pct.to_string().yellow()
    );
    println!("{}", divider());
}

pub fn render_lesson(lesson: &LessonMeta) {
    println!();
    println!(
        "  {} {}",
        format!("LESSON {}:", lesson.id).green().bold(),
        lesson.title.white().bold()
    );
    println!("  {}", thin_divider());
    println!();

    // Wrap and indent description
    for line in lesson.description.lines() {
        println!("  {}", line);
    }
    println!();

    println!("  {}", "OBJECTIVES:".yellow().bold());
    for obj in lesson.objectives {
        println!("    {} {}", "•".cyan(), obj);
    }
    println!();

    println!("  {}", "EDIT THIS FILE:".yellow().bold());
    println!("    {}", lesson.file_path.bright_cyan());
    println!();
    println!("  {}", thin_divider());
}

pub fn render_prompt(hint_count: usize, hints_shown: usize) {
    let hint_label = if hints_shown >= hint_count {
        "[H] No more hints".bright_black().to_string()
    } else {
        format!("[H] Show hint {}/{}", hints_shown + 1, hint_count)
            .yellow()
            .to_string()
    };

    println!(
        "  {}    {}    {}",
        "[ENTER] Check my fix".green().bold(),
        hint_label,
        "[Q] Quit".red()
    );
    print!("  > ");
    let _ = stdout().flush();
}

pub fn render_success(lesson: &LessonMeta) {
    println!();
    println!("  {}", "✓ ALL TESTS PASSED!".green().bold());
    println!();
    println!("  {}", "What you learned:".cyan().bold());
    for obj in lesson.objectives {
        println!("    {} {}", "★".yellow(), obj);
    }
    println!();
    if lesson.id < 19 {
        println!("  {}", "Press ENTER to continue to the next lesson...".bright_black());
    } else {
        println!("  {}", "🦀 You've completed the Rust Tour! Congratulations!".green().bold());
    }
    let _ = stdout().flush();
}

pub fn render_failure(kind: &str, output: &str) {
    println!();
    println!("  {}", kind.red().bold());
    println!("  {}", thin_divider());
    for line in output.lines().take(30) {
        println!("  {}", line.bright_black());
    }
    println!();
}

pub fn render_completion() {
    println!("{}", divider());
    println!();
    println!("  {}", "🦀  RUST TOUR COMPLETE!  🦀".green().bold());
    println!();
    println!("  You've worked through all 19 lessons covering:");
    println!("    • Foundations: variables, types, shadowing");
    println!("    • Control flow: if expressions, loops, match");
    println!("    • Ownership: moves, borrowing, lifetimes");
    println!("    • Structs & Enums: ADTs, Option, Result");
    println!("    • Traits & Generics: polymorphism, trait objects");
    println!("    • Collections: Vec, HashMap, iterators");
    println!("    • Advanced: error handling, closures");
    println!();
    println!("  Next steps:");
    println!("    {} {}", "•".cyan(), "The Rust Book:   https://doc.rust-lang.org/book/");
    println!("    {} {}", "•".cyan(), "Rustlings:       https://github.com/rust-lang/rustlings");
    println!("    {} {}", "•".cyan(), "Rust by Example: https://doc.rust-lang.org/rust-by-example/");
    println!();
    println!("{}", divider());
}

// ── helpers ─────────────────────────────────────────────────────────────────

fn progress_bar(done: usize, total: usize) -> String {
    let bar_width = 20usize;
    let filled = if total > 0 { done * bar_width / total } else { 0 };
    let empty = bar_width - filled;
    let bar: String = "█".repeat(filled) + &"░".repeat(empty);
    format!("[{}]", bar)
}

fn divider() -> String {
    "─".repeat(WIDTH).bright_black().to_string()
}

fn thin_divider() -> String {
    "─".repeat(WIDTH - 4).bright_black().to_string()
}
