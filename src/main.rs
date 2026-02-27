mod curriculum;
mod hints;
mod progress;
mod runner;
mod ui;

// Exercise modules — only included for their test functions
#[path = "exercises/mod.rs"]
mod exercises;

use colored::Colorize;
use curriculum::build_curriculum;
use progress::ProgressState;
use runner::{run_check, CheckResult};
use std::io::{self, BufRead};

fn main() {
    // Handle --reset flag
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "--reset" {
        ProgressState::reset();
        println!("Progress reset. Run `cargo run` to start from the beginning.");
        return;
    }

    let curriculum = build_curriculum();
    let total = curriculum.len();
    let mut progress = ProgressState::load();

    // Find the first incomplete lesson
    let mut lesson_idx = curriculum
        .iter()
        .position(|l| !progress.is_complete(l.id))
        .unwrap_or(total); // all done

    if lesson_idx == total {
        ui::clear_screen();
        ui::render_completion();
        return;
    }

    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    loop {
        if lesson_idx >= total {
            ui::clear_screen();
            ui::render_completion();
            break;
        }

        let lesson = &curriculum[lesson_idx];

        // Render the current lesson
        ui::clear_screen();
        ui::render_header(lesson, &progress, total);
        ui::render_lesson(lesson);
        ui::render_prompt(lesson.hints.len(), progress.hint_index(lesson.id));

        // Read user input
        let input = match lines.next() {
            Some(Ok(line)) => line.trim().to_lowercase(),
            _ => break,
        };

        match input.as_str() {
            "q" | "quit" => {
                progress.save();
                println!("\n  Progress saved. See you next time!");
                break;
            }
            "h" | "hint" => {
                hints::show_next_hint(lesson, &mut progress);
                progress.save();
                // Re-render after hint — just wait for next ENTER
                print!("  Press ENTER to continue... ");
                let _ = lines.next();
            }
            "" => {
                // Run the check
                println!();
                println!("  {}", "Running tests...".bright_black().to_string());

                match run_check(lesson.test_module_path) {
                    CheckResult::Passed => {
                        progress.mark_complete(lesson.id);
                        progress.save();
                        ui::clear_screen();
                        ui::render_header(lesson, &progress, total);
                        ui::render_success(lesson);
                        // Wait for ENTER before advancing
                        let _ = lines.next();
                        lesson_idx += 1;
                    }
                    CheckResult::CompileError(output) => {
                        let attempts = progress.increment_attempts(lesson.id);
                        ui::render_failure("✗ COMPILE ERROR", &output);
                        hints::maybe_auto_hint(lesson, &mut progress, attempts);
                        progress.save();
                        print!("  Press ENTER to try again... ");
                        let _ = lines.next();
                    }
                    CheckResult::TestFailed(output) => {
                        let attempts = progress.increment_attempts(lesson.id);
                        ui::render_failure("✗ TEST FAILED", &output);
                        hints::maybe_auto_hint(lesson, &mut progress, attempts);
                        progress.save();
                        print!("  Press ENTER to try again... ");
                        let _ = lines.next();
                    }
                }
            }
            _ => {
                // Unknown input — just re-render
            }
        }
    }
}
