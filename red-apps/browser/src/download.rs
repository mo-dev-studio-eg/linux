//! Download Manager
//! 
//! Download management for browser.

use chrono::{DateTime, Duration, Utc};

/// Download state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadState {
    Pending,
    Downloading,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl Default for DownloadState {
    fn default() -> Self {
        Self::Pending
    }
}

/// Download
#[derive(Debug, Clone)]
pub struct Download {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub destination: String,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
    pub state: DownloadState,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub content_type: Option<String>,
}

impl Download {
    /// Create a new download
    pub fn new(url: String, destination: String) -> Self {
        let filename = url.split('/')
            .last()
            .unwrap_or("download")
            .split('?')
            .next()
            .unwrap_or("download")
            .to_string();

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            url,
            filename,
            destination,
            total_bytes: 0,
            downloaded_bytes: 0,
            state: DownloadState::Pending,
            started_at: Utc::now(),
            completed_at: None,
            error_message: None,
            content_type: None,
        }
    }

    /// Get progress (0.0 - 1.0)
    pub fn progress(&self) -> f64 {
        if self.total_bytes == 0 {
            0.0
        } else {
            self.downloaded_bytes as f64 / self.total_bytes as f64
        }
    }

    /// Get progress percentage
    pub fn progress_percent(&self) -> f64 {
        self.progress() * 100.0
    }

    /// Get speed (bytes per second)
    pub fn speed(&self) -> u64 {
        let elapsed = Utc::now() - self.started_at;
        let seconds = elapsed.num_seconds().max(1) as u64;
        self.downloaded_bytes / seconds
    }

    /// Get remaining time estimate (seconds)
    pub fn remaining_time(&self) -> Option<i64> {
        if self.speed() == 0 {
            return None;
        }
        let remaining = self.total_bytes.saturating_sub(self.downloaded_bytes);
        Some((remaining / self.speed()) as i64)
    }

    /// Pause download
    pub fn pause(&mut self) {
        if self.state == DownloadState::Downloading {
            self.state = DownloadState::Paused;
        }
    }

    /// Resume download
    pub fn resume(&mut self) {
        if self.state == DownloadState::Paused {
            self.state = DownloadState::Downloading;
        }
    }

    /// Cancel download
    pub fn cancel(&mut self) {
        self.state = DownloadState::Cancelled;
    }

    /// Mark as completed
    pub fn complete(&mut self) {
        self.state = DownloadState::Completed;
        self.completed_at = Some(Utc::now());
    }

    /// Mark as failed
    pub fn fail(&mut self, error: String) {
        self.state = DownloadState::Failed;
        self.error_message = Some(error);
    }

    /// Update progress
    pub fn update(&mut self, downloaded: u64, total: u64) {
        self.downloaded_bytes = downloaded;
        self.total_bytes = total;
        self.state = DownloadState::Downloading;
    }
}

/// Download manager
pub struct DownloadManager {
    downloads: Vec<Download>,
    default_destination: String,
    max_concurrent: usize,
}

impl DownloadManager {
    /// Create a new manager
    pub fn new() -> Self {
        let default_destination = dirs::download_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .to_string_lossy()
            .to_string();

        Self {
            downloads: Vec::new(),
            default_destination,
            max_concurrent: 3,
        }
    }

    /// Create download
    pub fn create_download(&mut self, url: String) -> &Download {
        let download = Download::new(url, self.default_destination.clone());
        self.downloads.push(download);
        self.downloads.last().unwrap()
    }

    /// Get download by ID
    pub fn get(&self, id: &str) -> Option<&Download> {
        self.downloads.iter().find(|d| d.id == id)
    }

    /// Get download by ID mut
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Download> {
        self.downloads.iter_mut().find(|d| d.id == id)
    }

    /// Cancel download
    pub fn cancel(&mut self, id: &str) {
        if let Some(download) = self.get_mut(id) {
            download.cancel();
        }
    }

    /// Remove completed/cancelled downloads
    pub fn cleanup(&mut self) {
        self.downloads.retain(|d| {
            d.state != DownloadState::Completed &&
            d.state != DownloadState::Cancelled
        });
    }

    /// Get all downloads
    pub fn downloads(&self) -> &[Download] {
        &self.downloads
    }

    /// Get active downloads
    pub fn active_downloads(&self) -> Vec<&Download> {
        self.downloads.iter()
            .filter(|d| d.state == DownloadState::Downloading)
            .collect()
    }

    /// Get completed downloads
    pub fn completed_downloads(&self) -> Vec<&Download> {
        self.downloads.iter()
            .filter(|d| d.state == DownloadState::Completed)
            .collect()
    }

    /// Set default destination
    pub fn set_default_destination(&mut self, path: String) {
        self.default_destination = path;
    }

    /// Get default destination
    pub fn default_destination(&self) -> &str {
        &self.default_destination
    }

    /// Open downloaded file
    pub fn open_file(&self, id: &str) -> anyhow::Result<()> {
        if let Some(download) = self.get(id) {
            if download.state == DownloadState::Completed {
                let path = std::path::Path::new(&download.destination);
                tracing::info!("Opening file: {:?}", path);
                // Would open with system default application
            }
        }
        Ok(())
    }

    /// Show in folder
    pub fn show_in_folder(&self, id: &str) -> anyhow::Result<()> {
        if let Some(download) = self.get(id) {
            let path = std::path::Path::new(&download.destination);
            tracing::info!("Showing in folder: {:?}", path);
            // Would open file manager
        }
        Ok(())
    }
}

impl Default for DownloadManager {
    fn default() -> Self {
        Self::new()
    }
}
