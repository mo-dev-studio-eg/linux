//! API Service
//! 
//! API service implementation.

/// API service
pub struct ApiService;

impl ApiService {
    /// Create a new service
    pub fn new() -> Self {
        Self
    }
}

impl Default for ApiService {
    fn default() -> Self {
        Self::new()
    }
}
