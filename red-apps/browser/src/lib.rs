//! Red Browser
//! 
//! Web browser application for Red OS.

mod browser;
mod history;
mod download;

pub use browser::{Browser, BrowserTab, TabState};
pub use history::{History, HistoryEntry};
pub use download::{DownloadManager, Download, DownloadState};
