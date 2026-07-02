//! Security Manager
//! 
//! Central security management.

use super::{Capability, Permission};

/// Security manager
pub struct SecurityManager;

impl SecurityManager {
    /// Create a new manager
    pub fn new() -> Self {
        Self
    }

    /// Check capability
    pub fn check_capability(&self, _cap: &Capability) -> bool {
        true
    }

    /// Check permission
    pub fn check_permission(&self, _perm: &Permission) -> bool {
        true
    }
}

impl Default for SecurityManager {
    fn default() -> Self {
        Self::new()
    }
}
