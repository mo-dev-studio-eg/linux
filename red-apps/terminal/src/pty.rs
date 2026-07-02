//! PTY (Pseudo Terminal)
//! 
//! PTY management for terminal emulator.

use flume::{Receiver, Sender};
use std::collections::HashMap;

/// PTY master handle
pub struct PtyMaster {
    fd: Option<i32>,
    pid: Option<u32>,
}

impl PtyMaster {
    /// Create a new PTY master
    pub fn new() -> Self {
        Self {
            fd: None,
            pid: None,
        }
    }

    /// Get file descriptor
    pub fn fd(&self) -> Option<i32> {
        self.fd
    }

    /// Get child PID
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// Write to PTY
    pub fn write(&self, data: &[u8]) -> std::io::Result<usize> {
        if let Some(fd) = self.fd {
            Ok(unsafe { libc::write(fd, data.as_ptr() as *const _, data.len()) } as usize)
        } else {
            Ok(0)
        }
    }

    /// Read from PTY
    pub fn read(&self, buf: &mut [u8]) -> std::io::Result<usize> {
        if let Some(fd) = self.fd {
            Ok(unsafe { libc::read(fd, buf.as_mut_ptr() as *mut _, buf.len()) } as usize)
        } else {
            Ok(0)
        }
    }
}

impl Default for PtyMaster {
    fn default() -> Self {
        Self::new()
    }
}

/// PTY configuration
#[derive(Debug, Clone)]
pub struct PtyConfig {
    pub rows: u16,
    pub cols: u16,
    pub shell: String,
    pub cwd: Option<String>,
    pub env: HashMap<String, String>,
}

impl Default for PtyConfig {
    fn default() -> Self {
        Self {
            rows: 24,
            cols: 80,
            shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string()),
            cwd: None,
            env: HashMap::new(),
        }
    }
}

/// PTY session
pub struct PtySession {
    master: PtyMaster,
    config: PtyConfig,
    running: bool,
}

impl PtySession {
    /// Create a new PTY session
    pub fn new(config: PtyConfig) -> Self {
        Self {
            master: PtyMaster::new(),
            config,
            running: false,
        }
    }

    /// Get master
    pub fn master(&self) -> &PtyMaster {
        &self.master
    }

    /// Get config
    pub fn config(&self) -> &PtyConfig {
        &self.config
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Resize terminal
    pub fn resize(&mut self, rows: u16, cols: u16) -> std::io::Result<()> {
        self.config.rows = rows;
        self.config.cols = cols;
        tracing::info!("PTY resize: {}x{}", cols, rows);
        Ok(())
    }

    /// Send signal to child
    pub fn signal(&self, sig: libc::c_int) -> std::io::Result<()> {
        if let Some(pid) = self.master.pid() {
            unsafe {
                libc::kill(pid as libc::pid_t, sig);
            }
        }
        Ok(())
    }

    /// Hup (hang up) the session
    pub fn hup(&self) -> std::io::Result<()> {
        self.signal(libc::SIGHUP)
    }

    /// Interrupt the session
    pub fn interrupt(&self) -> std::io::Result<()> {
        self.signal(libc::SIGINT)
    }
}

impl Default for PtySession {
    fn default() -> Self {
        Self::new(PtyConfig::default())
    }
}
