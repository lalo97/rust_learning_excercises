use std::process::Command;

pub enum CheckResult {
    Passed,
    CompileError(String),
    TestFailed(String),
}

pub fn run_check(test_module_path: &str) -> CheckResult {
    let output = Command::new("cargo")
        .args(["test", test_module_path, "--", "--nocapture"])
        .current_dir(std::env::current_dir().unwrap())
        .output();

    match output {
        Err(e) => CheckResult::CompileError(format!("Failed to run cargo: {}", e)),
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();

            if out.status.success() {
                CheckResult::Passed
            } else if stderr.contains("error[") || stderr.contains("error: ") {
                // Compile error — show stderr (truncated)
                let combined = truncate(&stderr, 50);
                CheckResult::CompileError(combined)
            } else {
                // Test failure — show stdout + stderr
                let combined = format!("{}\n{}", stdout, stderr);
                CheckResult::TestFailed(truncate(&combined, 50))
            }
        }
    }
}

fn truncate(s: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = s.lines().collect();
    if lines.len() <= max_lines {
        s.to_string()
    } else {
        let shown: Vec<&str> = lines[..max_lines].to_vec();
        format!(
            "{}\n... ({} more lines)",
            shown.join("\n"),
            lines.len() - max_lines
        )
    }
}
