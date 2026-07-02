//! Permission
//! 
//! Permission types.

use serde::{Deserialize, Serialize};

/// Permission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub name: String,
    pub scope: PermissionScope,
}

/// Permission scope
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PermissionScope {
    Read,
    Write,
    Execute,
    Admin,
}

impl Permission {
    /// Create a new permission
    pub fn new(name: impl Into<String>, scope: PermissionScope) -> Self {
        Self { name: name.into(), scope }
    }
}
