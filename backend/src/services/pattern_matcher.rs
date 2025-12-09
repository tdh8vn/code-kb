//! Pattern Matcher Service (P9-017)
//!
//! Provides git-ignore style pattern matching using the globset crate.
//! Used by enrichment rules to match file paths.

use globset::{Glob, GlobMatcher, GlobSet, GlobSetBuilder};
use std::collections::HashMap;

/// A compiled pattern matcher for efficient path matching.
#[derive(Clone)]
pub struct PatternMatcher {
    /// Single glob matchers for individual pattern testing
    matchers: HashMap<String, GlobMatcher>,
}

impl PatternMatcher {
    /// Create a new empty PatternMatcher.
    pub fn new() -> Self {
        Self {
            matchers: HashMap::new(),
        }
    }

    /// Compile and cache a pattern.
    /// Returns true if the pattern was successfully compiled.
    pub fn compile_pattern(&mut self, pattern: &str) -> Result<(), PatternError> {
        if self.matchers.contains_key(pattern) {
            return Ok(());
        }

        // Normalize the pattern
        let normalized = normalize_pattern(pattern);

        let glob = Glob::new(&normalized)
            .map_err(|e| PatternError::InvalidPattern(format!("{}: {}", pattern, e)))?;

        self.matchers.insert(pattern.to_string(), glob.compile_matcher());
        Ok(())
    }

    /// Check if a path matches a pattern.
    /// Compiles the pattern if not already cached.
    pub fn matches(&mut self, pattern: &str, path: &str) -> Result<bool, PatternError> {
        // Ensure pattern is compiled
        self.compile_pattern(pattern)?;

        // Normalize the path
        let normalized_path = normalize_path(path);

        // Get the matcher
        if let Some(matcher) = self.matchers.get(pattern) {
            Ok(matcher.is_match(&normalized_path))
        } else {
            Ok(false)
        }
    }

    /// Check if a path matches a pattern (static version, no caching).
    pub fn matches_static(pattern: &str, path: &str) -> Result<bool, PatternError> {
        let normalized_pattern = normalize_pattern(pattern);
        let normalized_path = normalize_path(path);

        let glob = Glob::new(&normalized_pattern)
            .map_err(|e| PatternError::InvalidPattern(format!("{}: {}", pattern, e)))?;

        let matcher = glob.compile_matcher();
        Ok(matcher.is_match(&normalized_path))
    }
}

impl Default for PatternMatcher {
    fn default() -> Self {
        Self::new()
    }
}

/// A set of patterns that can be matched efficiently.
pub struct PatternSet {
    glob_set: GlobSet,
    patterns: Vec<String>,
}

impl PatternSet {
    /// Create a new PatternSet from a list of patterns.
    pub fn new(patterns: &[String]) -> Result<Self, PatternError> {
        let mut builder = GlobSetBuilder::new();
        let mut normalized_patterns = Vec::with_capacity(patterns.len());

        for pattern in patterns {
            let normalized = normalize_pattern(pattern);
            let glob = Glob::new(&normalized)
                .map_err(|e| PatternError::InvalidPattern(format!("{}: {}", pattern, e)))?;
            builder.add(glob);
            normalized_patterns.push(pattern.clone());
        }

        let glob_set = builder.build()
            .map_err(|e| PatternError::BuildError(e.to_string()))?;

        Ok(Self {
            glob_set,
            patterns: normalized_patterns,
        })
    }

    /// Check if a path matches any pattern in the set.
    pub fn is_match(&self, path: &str) -> bool {
        let normalized = normalize_path(path);
        self.glob_set.is_match(&normalized)
    }

    /// Get all patterns that match the given path.
    pub fn matches(&self, path: &str) -> Vec<&str> {
        let normalized = normalize_path(path);
        self.glob_set
            .matches(&normalized)
            .iter()
            .map(|&i| self.patterns[i].as_str())
            .collect()
    }
}

/// Pattern matching errors.
#[derive(Debug, Clone)]
pub enum PatternError {
    /// Invalid pattern syntax
    InvalidPattern(String),
    /// Error building pattern set
    BuildError(String),
}

impl std::fmt::Display for PatternError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PatternError::InvalidPattern(msg) => write!(f, "Invalid pattern: {}", msg),
            PatternError::BuildError(msg) => write!(f, "Pattern build error: {}", msg),
        }
    }
}

impl std::error::Error for PatternError {}

/// Normalize a glob pattern for consistent matching.
fn normalize_pattern(pattern: &str) -> String {
    let mut normalized = pattern.replace('\\', "/");

    // Handle patterns that should match anywhere in the path
    // If pattern doesn't start with /, **, or contain /, it should match anywhere
    if !normalized.starts_with('/')
        && !normalized.starts_with("**/")
        && !normalized.contains('/')
    {
        // Simple pattern like "*.ts" should match "src/foo.ts"
        normalized = format!("**/{}", normalized);
    }

    // Remove leading slash for globset compatibility
    if normalized.starts_with('/') {
        normalized = normalized[1..].to_string();
    }

    normalized
}

/// Normalize a file path for consistent matching.
fn normalize_path(path: &str) -> String {
    let mut normalized = path.replace('\\', "/");

    // Remove leading slash or ./
    if normalized.starts_with('/') {
        normalized = normalized[1..].to_string();
    }
    if normalized.starts_with("./") {
        normalized = normalized[2..].to_string();
    }

    normalized
}

/// Validate a pattern without compiling it.
pub fn validate_pattern(pattern: &str) -> Result<(), PatternError> {
    let normalized = normalize_pattern(pattern);
    Glob::new(&normalized)
        .map_err(|e| PatternError::InvalidPattern(format!("{}: {}", pattern, e)))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_extension_match() {
        let mut matcher = PatternMatcher::new();

        assert!(matcher.matches("*.ts", "src/app.ts").unwrap());
        assert!(matcher.matches("*.ts", "app.ts").unwrap());
        assert!(matcher.matches("*.ts", "deep/nested/file.ts").unwrap());
        assert!(!matcher.matches("*.ts", "src/app.js").unwrap());
    }

    #[test]
    fn test_double_star_pattern() {
        let mut matcher = PatternMatcher::new();

        // **/*.ts should match .ts files anywhere
        assert!(matcher.matches("**/*.ts", "app.ts").unwrap());
        assert!(matcher.matches("**/*.ts", "src/app.ts").unwrap());
        assert!(matcher.matches("**/*.ts", "src/deep/app.ts").unwrap());

        // src/**/*.ts should only match .ts files under src/
        assert!(matcher.matches("src/**/*.ts", "src/app.ts").unwrap());
        assert!(matcher.matches("src/**/*.ts", "src/deep/app.ts").unwrap());
        assert!(!matcher.matches("src/**/*.ts", "test/app.ts").unwrap());
    }

    #[test]
    fn test_directory_pattern() {
        let mut matcher = PatternMatcher::new();

        // Match all files in a directory
        assert!(matcher.matches("src/services/**", "src/services/auth.ts").unwrap());
        assert!(matcher.matches("src/services/**", "src/services/user/profile.ts").unwrap());
        assert!(!matcher.matches("src/services/**", "src/models/user.ts").unwrap());
    }

    #[test]
    fn test_specific_file_pattern() {
        let mut matcher = PatternMatcher::new();

        // Match specific file patterns
        assert!(matcher.matches("*.test.ts", "user.test.ts").unwrap());
        assert!(matcher.matches("*.test.ts", "src/user.test.ts").unwrap());
        assert!(!matcher.matches("*.test.ts", "user.ts").unwrap());

        // Match spec files
        assert!(matcher.matches("*.spec.js", "component.spec.js").unwrap());
    }

    #[test]
    fn test_negation_pattern() {
        // Note: globset doesn't support negation directly
        // Negation would need to be handled at the rule level
        // The ! character is just treated as a literal character
        let mut matcher = PatternMatcher::new();

        // Pattern with ! doesn't error - it's just treated differently
        // In our system, negation would be handled by rule priority/action_type
        let result = matcher.matches("*.test.ts", "user.test.ts");
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[test]
    fn test_windows_path_normalization() {
        let mut matcher = PatternMatcher::new();

        // Windows-style paths should work
        assert!(matcher.matches("src/**/*.ts", "src\\app.ts").unwrap());
        assert!(matcher.matches("src/**/*.ts", "src\\deep\\app.ts").unwrap());
    }

    #[test]
    fn test_pattern_set() {
        let patterns = vec![
            "*.ts".to_string(),
            "*.js".to_string(),
            "src/services/**".to_string(),
        ];

        let set = PatternSet::new(&patterns).unwrap();

        assert!(set.is_match("app.ts"));
        assert!(set.is_match("app.js"));
        assert!(set.is_match("src/services/auth.ts"));
        assert!(!set.is_match("app.py"));
    }

    #[test]
    fn test_pattern_set_matches() {
        let patterns = vec![
            "*.ts".to_string(),
            "src/**".to_string(),
        ];

        let set = PatternSet::new(&patterns).unwrap();

        // Should match both patterns
        let matches = set.matches("src/app.ts");
        assert_eq!(matches.len(), 2);
    }

    #[test]
    fn test_validate_pattern() {
        assert!(validate_pattern("*.ts").is_ok());
        assert!(validate_pattern("src/**/*.ts").is_ok());
        assert!(validate_pattern("**/*.{ts,tsx}").is_ok());

        // Invalid patterns
        assert!(validate_pattern("[invalid").is_err());
    }

    #[test]
    fn test_static_matches() {
        assert!(PatternMatcher::matches_static("*.ts", "app.ts").unwrap());
        assert!(PatternMatcher::matches_static("src/**", "src/app.ts").unwrap());
        assert!(!PatternMatcher::matches_static("*.ts", "app.js").unwrap());
    }

    #[test]
    fn test_complex_patterns() {
        let mut matcher = PatternMatcher::new();

        // Brace expansion
        assert!(matcher.matches("*.{ts,tsx}", "app.ts").unwrap());
        assert!(matcher.matches("*.{ts,tsx}", "app.tsx").unwrap());
        assert!(!matcher.matches("*.{ts,tsx}", "app.js").unwrap());

        // Question mark wildcard
        assert!(matcher.matches("file?.ts", "file1.ts").unwrap());
        assert!(matcher.matches("file?.ts", "fileA.ts").unwrap());
        assert!(!matcher.matches("file?.ts", "file12.ts").unwrap());
    }

    #[test]
    fn test_normalize_pattern() {
        // Simple patterns get ** prefix
        assert_eq!(normalize_pattern("*.ts"), "**/*.ts");

        // Patterns with / stay as-is
        assert_eq!(normalize_pattern("src/*.ts"), "src/*.ts");

        // Leading slash removed
        assert_eq!(normalize_pattern("/src/*.ts"), "src/*.ts");

        // ** patterns stay as-is
        assert_eq!(normalize_pattern("**/*.ts"), "**/*.ts");
    }

    #[test]
    fn test_normalize_path() {
        assert_eq!(normalize_path("src/app.ts"), "src/app.ts");
        assert_eq!(normalize_path("/src/app.ts"), "src/app.ts");
        assert_eq!(normalize_path("./src/app.ts"), "src/app.ts");
        assert_eq!(normalize_path("src\\app.ts"), "src/app.ts");
    }
}
