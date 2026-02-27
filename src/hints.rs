use crate::curriculum::LessonMeta;
use crate::progress::ProgressState;
use colored::Colorize;

pub fn show_next_hint(lesson: &LessonMeta, progress: &mut ProgressState) {
    let current_idx = progress.hint_index(lesson.id);

    if current_idx >= lesson.hints.len() {
        println!(
            "{}",
            "  No more hints. Try the Rust Book: https://doc.rust-lang.org/book/".yellow()
        );
        return;
    }

    let hint = lesson.hints[current_idx];
    println!(
        "\n  {} {}",
        format!("Hint {}:", current_idx + 1).yellow().bold(),
        hint.yellow()
    );

    progress.advance_hint(lesson.id, lesson.hints.len());
}

pub fn maybe_auto_hint(lesson: &LessonMeta, progress: &mut ProgressState, attempts: u32) {
    if attempts > 0 && attempts % 3 == 0 {
        println!(
            "\n  {}",
            "After 3 attempts, here's a hint:".cyan().italic()
        );
        show_next_hint(lesson, progress);
    }
}
