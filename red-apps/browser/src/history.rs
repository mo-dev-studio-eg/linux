//! Browser History
//! 
//! History management for browser.

use chrono::{DateTime, Utc};

/// History entry
#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub visited_at: DateTime<Utc>,
    pub visit_count: u32,
    pub typed: bool,
}

impl HistoryEntry {
    /// Create a new entry
    pub fn new(url: String, title: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            url,
            title,
            visited_at: Utc::now(),
            visit_count: 1,
            typed: false,
        }
    }

    /// Increment visit count
    pub fn increment_visit(&mut self) {
        self.visit_count += 1;
        self.visited_at = Utc::now();
    }
}

/// History
pub struct History {
    entries: Vec<HistoryEntry>,
    max_entries: usize,
}

impl History {
    /// Create a new history
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
        }
    }

    /// Add entry
    pub fn add(&mut self, url: String, title: String) {
        // Check if URL already exists
        if let Some(entry) = self.entries.iter_mut().find(|e| e.url == url) {
            entry.increment_visit();
            return;
        }

        let entry = HistoryEntry::new(url, title);
        self.entries.push(entry);

        // Trim if over limit
        while self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }
    }

    /// Search history
    pub fn search(&self, query: &str) -> Vec<&HistoryEntry> {
        let query_lower = query.to_lowercase();
        self.entries.iter()
            .filter(|e| {
                e.url.to_lowercase().contains(&query_lower) ||
                e.title.to_lowercase().contains(&query_lower)
            })
            .collect()
    }

    /// Get recent entries
    pub fn recent(&self, limit: usize) -> Vec<&HistoryEntry> {
        self.entries.iter()
            .rev()
            .take(limit)
            .collect()
    }

    /// Clear history
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Get entry count
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
