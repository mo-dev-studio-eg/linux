//! API Core
//! 
//! Core API functionality.

use serde::{Deserialize, Serialize};

/// API version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Default for ApiVersion {
    fn default() -> Self {
        Self { major: 1, minor: 0, patch: 0 }
    }
}

/// API core
pub struct ApiCore {
    version: ApiVersion,
}

impl ApiCore {
    /// Create a new API core
    pub fn new() -> Self {
        Self { version: ApiVersion::default() }
    }

    /// Get API version
    pub fn version(&self) -> &ApiVersion {
        &self.version
    }
}

impl Default for ApiCore {
    fn default() -> Self {
        Self::new()
    }
}
