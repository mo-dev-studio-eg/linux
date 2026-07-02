//! File Model
//! 
//! File system model for file manager.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use chrono::{DateTime, Utc};

/// File type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileType {
    File,
    Directory,
    Symlink,
    BlockDevice,
    CharDevice,
    Fifo,
    Socket,
    Unknown,
}

impl Default for FileType {
    fn default() -> Self {
        Self::Unknown
    }
}

/// File permissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePermissions {
    pub owner_read: bool,
    pub owner_write: bool,
    pub owner_execute: bool,
    pub group_read: bool,
    pub group_write: bool,
    pub group_execute: bool,
    pub other_read: bool,
    pub other_write: bool,
    pub other_execute: bool,
}

impl Default for FilePermissions {
    fn default() -> Self {
        Self {
            owner_read: true,
            owner_write: true,
            owner_execute: false,
            group_read: true,
            group_write: false,
            group_execute: false,
            other_read: true,
            other_write: false,
            other_execute: false,
        }
    }
}

impl FilePermissions {
    /// Get octal representation
    pub fn octal(&self) -> String {
        let owner = (self.owner_read as u8) * 4
            + (self.owner_write as u8) * 2
            + (self.owner_execute as u8);
        let group = (self.group_read as u8) * 4
            + (self.group_write as u8) * 2
            + (self.group_execute as u8);
        let other = (self.other_read as u8) * 4
            + (self.other_write as u8) * 2
            + (self.other_execute as u8);
        format!("{}{}{}", owner, group, other)
    }
}

/// File item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
    pub name: String,
    pub path: PathBuf,
    pub file_type: FileType,
    pub size: u64,
    pub permissions: FilePermissions,
    pub modified: Option<DateTime<Utc>>,
    pub created: Option<DateTime<Utc>>,
    pub accessed: Option<DateTime<Utc>>,
    pub hidden: bool,
    pub symlink_target: Option<PathBuf>,
}

impl FileItem {
    /// Create from path
    pub fn from_path(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        let name = path.file_name()?.to_string_lossy().to_string();
        
        let file_type = match metadata.file_type() {
            ft if ft.is_file() => FileType::File,
            ft if ft.is_dir() => FileType::Directory,
            ft if ft.is_symlink() => FileType::Symlink,
            ft if ft.is_block_device() => FileType::BlockDevice,
            ft if ft.is_char_device() => FileType::CharDevice,
            ft if ft.is_fifo() => FileType::Fifo,
            ft if ft.is_socket() => FileType::Socket,
            _ => FileType::Unknown,
        };

        let symlink_target = if file_type == FileType::Symlink {
            fs::read_link(path).ok()
        } else {
            None
        };

        let modified = metadata.modified().ok().map(DateTime::from);
        let created = metadata.created().ok().map(DateTime::from);
        let accessed = metadata.accessed().ok().map(DateTime::from);

        let permissions = FilePermissions::default();

        let hidden = name.starts_with('.');

        Some(Self {
            name,
            path: path.to_path_buf(),
            file_type,
            size: metadata.len(),
            permissions,
            modified,
            created,
            accessed,
            hidden,
            symlink_target,
        })
    }

    /// Get extension
    pub fn extension(&self) -> Option<String> {
        self.path.extension().map(|e| e.to_string_lossy().to_string())
    }

    /// Check if is directory
    pub fn is_dir(&self) -> bool {
        self.file_type == FileType::Directory
    }

    /// Check if is file
    pub fn is_file(&self) -> bool {
        self.file_type == FileType::File
    }

    /// Get formatted size
    pub fn formatted_size(&self) -> String {
        format_size(self.size)
    }

    /// Get icon name
    pub fn icon_name(&self) -> &'static str {
        match self.file_type {
            FileType::Directory => "folder",
            FileType::Symlink => "emblem-symbolic-link",
            FileType::BlockDevice | FileType::CharDevice => "drive-harddisk",
            FileType::Fifo | FileType::Socket => "socket",
            _ => {
                match self.extension().as_deref() {
                    Some("pdf") => "x-office-document",
                    Some("doc") | Some("docx") => "x-office-document",
                    Some("xls") | Some("xlsx") => "x-office-spreadsheet",
                    Some("ppt") | Some("pptx") => "x-office-presentation",
                    Some("txt") | Some("md") => "text-x-generic",
                    Some("rs") | Some("py") | Some("js") | Some("ts") => "text-x-script",
                    Some("c") | Some("cpp") | Some("h") => "text-x-csrc",
                    Some("jpg") | Some("jpeg") | Some("png") | Some("gif") | Some("svg") => "image-x-generic",
                    Some("mp3") | Some("wav") | Some("ogg") => "audio-x-generic",
                    Some("mp4") | Some("avi") | Some("mkv") => "video-x-generic",
                    Some("zip") | Some("tar") | Some("gz") | Some("rar") => "package-x-generic",
                    Some("html") | Some("css") | Some("xml") => "text-html",
                    Some("json") | Some("toml") | Some("yaml") => "text-x-generic",
                    _ => "text-x-generic",
                }
            }
        }
    }
}

/// Format file size
pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.1} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// Sort mode for file list
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Name,
    Size,
    Modified,
    Type,
    Ascending,
    Descending,
}

impl Default for SortMode {
    fn default() -> Self {
        Self::Name
    }
}
