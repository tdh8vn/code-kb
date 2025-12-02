use actix_web::{error::ResponseError, http::StatusCode, HttpResponse};
use std::fmt;

#[derive(Debug)]
pub enum AppError {
    // Database errors
    DatabaseError(String),
    Database(String), // Alias for DatabaseError
    ConnectionError(String),

    // Authentication errors
    Unauthorized(String),
    InvalidToken(String),
    InvalidCredentials,

    // Validation errors
    ValidationError(String),
    InvalidInput(String),
    BadRequest(String), // Alias for InvalidInput

    // Not found errors
    NotFound(String),

    // Business logic errors
    AlreadyExists(String),
    Conflict(String), // Alias for AlreadyExists
    Forbidden(String),

    // Server errors
    InternalError(String),
    Internal(String), // Alias for InternalError
    ServiceUnavailable(String),

    // File/Upload errors
    FileError(String),
    UploadError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::DatabaseError(msg) | AppError::Database(msg) => write!(f, "Database error: {}", msg),
            AppError::ConnectionError(msg) => write!(f, "Connection error: {}", msg),
            AppError::Unauthorized(msg) => write!(f, "Unauthorized: {}", msg),
            AppError::InvalidToken(msg) => write!(f, "Invalid token: {}", msg),
            AppError::InvalidCredentials => write!(f, "Invalid credentials"),
            AppError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            AppError::InvalidInput(msg) | AppError::BadRequest(msg) => write!(f, "Invalid input: {}", msg),
            AppError::NotFound(msg) => write!(f, "Not found: {}", msg),
            AppError::AlreadyExists(msg) | AppError::Conflict(msg) => write!(f, "Already exists: {}", msg),
            AppError::Forbidden(msg) => write!(f, "Forbidden: {}", msg),
            AppError::InternalError(msg) | AppError::Internal(msg) => write!(f, "Internal error: {}", msg),
            AppError::ServiceUnavailable(msg) => write!(f, "Service unavailable: {}", msg),
            AppError::FileError(msg) => write!(f, "File error: {}", msg),
            AppError::UploadError(msg) => write!(f, "Upload error: {}", msg),
        }
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        let status_code = self.status_code();
        HttpResponse::build(status_code).json(serde_json::json!({
            "error": self.to_string(),
            "status": status_code.as_u16(),
        }))
    }

    fn status_code(&self) -> StatusCode {
        match self {
            AppError::DatabaseError(_) | AppError::Database(_) | AppError::InternalError(_) | AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::ConnectionError(_) | AppError::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::Unauthorized(_) | AppError::InvalidToken(_) | AppError::InvalidCredentials => StatusCode::UNAUTHORIZED,
            AppError::ValidationError(_) | AppError::InvalidInput(_) | AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::AlreadyExists(_) | AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::FileError(_) | AppError::UploadError(_) => StatusCode::BAD_REQUEST,
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;
