//! API Types
//! 
//! Common API types.

use serde::{Deserialize, Serialize};

/// API result
pub type ApiResult<T> = Result<T, ApiError>;

/// API error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApiError {
    NotFound,
    PermissionDenied,
    InvalidArgument,
    InternalError,
    NotImplemented,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "Not found"),
            Self::PermissionDenied => write!(f, "Permission denied"),
            Self::InvalidArgument => write!(f, "Invalid argument"),
            Self::InternalError => write!(f, "Internal error"),
            Self::NotImplemented => write!(f, "Not implemented"),
        }
    }
}

impl std::error::Error for ApiError {}
