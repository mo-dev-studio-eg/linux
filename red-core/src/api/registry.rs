//! API Registry
//! 
//! API service registration.

use std::collections::HashMap;

/// API registry
pub struct ApiRegistry {
    services: HashMap<String, String>,
}

impl ApiRegistry {
    /// Create a new registry
    pub fn new() -> Self {
        Self { services: HashMap::new() }
    }

    /// Register a service
    pub fn register(&mut self, name: String, version: String) {
        self.services.insert(name, version);
    }

    /// List services
    pub fn list_services(&self) -> Vec<&String> {
        self.services.keys().collect()
    }
}

impl Default for ApiRegistry {
    fn default() -> Self {
        Self::new()
    }
}
