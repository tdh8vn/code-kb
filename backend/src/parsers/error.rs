//! Parser error types and handling.

use thiserror::Error;

/// Result type for parser operations.
pub type ParserResult<T> = Result<T, ParserError>;

/// Errors that can occur during parsing operations.
#[derive(Error, Debug)]
pub enum ParserError {
    /// Failed to parse source code.
    #[error("Parse error in {language} file: {message}")]
    ParseFailed {
        language: String,
        message: String,
    },

    /// Unsupported language.
    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),

    /// File read error.
    #[error("Failed to read file: {0}")]
    FileReadError(#[from] std::io::Error),

    /// Invalid UTF-8 encoding.
    #[error("Invalid UTF-8 encoding: {0}")]
    InvalidEncoding(#[from] std::str::Utf8Error),

    /// AST node extraction failed.
    #[error("AST extraction error: {0}")]
    AstExtractionError(String),

    /// Query execution failed.
    #[error("Query error for {language}: {message}")]
    QueryError {
        language: String,
        message: String,
    },

    /// Parser pool exhausted.
    #[error("Parser pool exhausted for language: {0}")]
    PoolExhausted(String),

    /// Lock acquisition failed.
    #[error("Failed to acquire lock: {0}")]
    LockError(String),
}

impl ParserError {
    /// Create a parse failed error.
    pub fn parse_failed(language: impl Into<String>, message: impl Into<String>) -> Self {
        Self::ParseFailed {
            language: language.into(),
            message: message.into(),
        }
    }

    /// Create an AST extraction error.
    pub fn ast_extraction(message: impl Into<String>) -> Self {
        Self::AstExtractionError(message.into())
    }

    /// Create a query error.
    pub fn query_error(language: impl Into<String>, message: impl Into<String>) -> Self {
        Self::QueryError {
            language: language.into(),
            message: message.into(),
        }
    }

    /// Check if error is recoverable (can continue processing other files).
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            Self::ParseFailed { .. }
                | Self::InvalidEncoding(_)
                | Self::AstExtractionError(_)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_failed_error() {
        let err = ParserError::parse_failed("python", "unexpected token");
        assert!(matches!(err, ParserError::ParseFailed { .. }));
        assert!(err.is_recoverable());
    }

    #[test]
    fn test_unsupported_language_not_recoverable() {
        let err = ParserError::UnsupportedLanguage("cobol".to_string());
        assert!(!err.is_recoverable());
    }

    #[test]
    fn test_error_display() {
        let err = ParserError::parse_failed("java", "missing semicolon");
        let msg = format!("{}", err);
        assert!(msg.contains("java"));
        assert!(msg.contains("missing semicolon"));
    }
}
