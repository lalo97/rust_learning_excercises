use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

const PROGRESS_FILE: &str = ".tutorial_progress.json";

#[derive(Default, Serialize, Deserialize)]
pub struct ProgressState {
    pub completed: HashSet<u8>,
    pub attempt_counts: HashMap<u8, u32>,
    pub hint_index: HashMap<u8, usize>,
}

impl ProgressState {
    pub fn load() -> Self {
        if Path::new(PROGRESS_FILE).exists() {
            let content = std::fs::read_to_string(PROGRESS_FILE).unwrap_or_default();
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) {
        let content = serde_json::to_string_pretty(self).expect("failed to serialize progress");
        std::fs::write(PROGRESS_FILE, content).expect("failed to write progress file");
    }

    pub fn mark_complete(&mut self, id: u8) {
        self.completed.insert(id);
    }

    pub fn is_complete(&self, id: u8) -> bool {
        self.completed.contains(&id)
    }

    pub fn increment_attempts(&mut self, id: u8) -> u32 {
        let count = self.attempt_counts.entry(id).or_insert(0);
        *count += 1;
        *count
    }

    pub fn attempts(&self, id: u8) -> u32 {
        *self.attempt_counts.get(&id).unwrap_or(&0)
    }

    pub fn hint_index(&self, id: u8) -> usize {
        *self.hint_index.get(&id).unwrap_or(&0)
    }

    pub fn advance_hint(&mut self, id: u8, max: usize) -> usize {
        let idx = self.hint_index.entry(id).or_insert(0);
        if *idx < max {
            *idx += 1;
        }
        *idx
    }

    pub fn reset() {
        if Path::new(PROGRESS_FILE).exists() {
            std::fs::remove_file(PROGRESS_FILE).expect("failed to delete progress file");
        }
    }
}
