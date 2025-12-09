//! Feature parser utility (P9-007)
//!
//! Parses indented text format into hierarchical features.
//!
//! # Format
//!
//! ```text
//! AUTH - Authentication
//!   LOGIN - User Login
//!   REGISTER - User Registration
//! PAYMENT - Payment Processing
//!   CHECKOUT - Checkout Flow
//! ```
//!
//! Each line has:
//! - Leading spaces (2 spaces = 1 indent level = 1 depth)
//! - Feature code (uppercase, underscores)
//! - Separator (" - ")
//! - Feature name
//!
//! Optional extended format with description and criticality:
//! ```text
//! AUTH - Authentication | All auth features | critical
//!   LOGIN - User Login | User login functionality | high
//! ```

use crate::models::CreateFeatureRequest;
use crate::db::graph_schema::FeatureCriticality;

/// Parsed feature from text
#[derive(Debug, Clone)]
pub struct ParsedFeature {
    /// Feature code (e.g., "AUTH")
    pub code: String,
    /// Feature name (e.g., "Authentication")
    pub name: String,
    /// Feature description
    pub description: String,
    /// Feature criticality
    pub criticality: FeatureCriticality,
    /// Depth in hierarchy (0 for root)
    pub depth: usize,
    /// Parent feature code (None for root features)
    pub parent_code: Option<String>,
}

/// Parse result
#[derive(Debug, Clone)]
pub struct FeatureParseResult {
    /// Successfully parsed features
    pub features: Vec<ParsedFeature>,
    /// Parse errors with line numbers
    pub errors: Vec<FeatureParseError>,
    /// Statistics
    pub stats: FeatureParseStats,
}

/// Parse error
#[derive(Debug, Clone)]
pub struct FeatureParseError {
    /// Line number (1-indexed)
    pub line: usize,
    /// Error message
    pub message: String,
    /// Original line content
    pub content: String,
}

/// Parse statistics
#[derive(Debug, Clone, Default)]
pub struct FeatureParseStats {
    /// Total lines processed
    pub total_lines: usize,
    /// Empty lines skipped
    pub empty_lines: usize,
    /// Comment lines skipped
    pub comment_lines: usize,
    /// Successfully parsed features
    pub parsed_features: usize,
    /// Parse errors
    pub error_count: usize,
    /// Maximum depth found
    pub max_depth: usize,
}

/// Feature text parser
pub struct FeatureParser {
    /// Number of spaces per indent level (default: 2)
    indent_size: usize,
}

impl Default for FeatureParser {
    fn default() -> Self {
        Self::new()
    }
}

impl FeatureParser {
    /// Create a new feature parser with default settings
    pub fn new() -> Self {
        Self { indent_size: 2 }
    }

    /// Create a parser with custom indent size
    pub fn with_indent_size(indent_size: usize) -> Self {
        Self { indent_size }
    }

    /// Parse feature text into hierarchical features
    pub fn parse(&self, text: &str) -> FeatureParseResult {
        let mut features: Vec<ParsedFeature> = Vec::new();
        let mut errors: Vec<FeatureParseError> = Vec::new();
        let mut stats = FeatureParseStats::default();

        // Stack to track parent at each depth level
        // parent_stack[depth] = Some(code) means there's a parent at that depth
        let mut parent_stack: Vec<Option<String>> = Vec::new();

        for (line_idx, line) in text.lines().enumerate() {
            stats.total_lines += 1;
            let line_num = line_idx + 1;

            // Skip empty lines
            if line.trim().is_empty() {
                stats.empty_lines += 1;
                continue;
            }

            // Skip comment lines (starting with # or //)
            let trimmed = line.trim();
            if trimmed.starts_with('#') || trimmed.starts_with("//") {
                stats.comment_lines += 1;
                continue;
            }

            // Calculate indent level
            let leading_spaces = line.len() - line.trim_start().len();
            let depth = leading_spaces / self.indent_size;

            // Validate indent (should be multiple of indent_size)
            if leading_spaces % self.indent_size != 0 {
                errors.push(FeatureParseError {
                    line: line_num,
                    message: format!(
                        "Invalid indentation: {} spaces (should be multiple of {})",
                        leading_spaces, self.indent_size
                    ),
                    content: line.to_string(),
                });
                stats.error_count += 1;
                continue;
            }

            // Parse the line content
            match self.parse_line(trimmed) {
                Ok((code, name, description, criticality)) => {
                    // Update parent stack
                    // Truncate stack to current depth
                    while parent_stack.len() > depth {
                        parent_stack.pop();
                    }

                    // Get parent code (from previous depth level)
                    let parent_code = if depth > 0 && depth <= parent_stack.len() {
                        parent_stack.get(depth - 1).and_then(|p| p.clone())
                    } else {
                        None
                    };

                    // Add current feature to stack
                    if parent_stack.len() <= depth {
                        parent_stack.resize(depth + 1, None);
                    }
                    parent_stack[depth] = Some(code.clone());

                    // Track max depth
                    if depth > stats.max_depth {
                        stats.max_depth = depth;
                    }

                    features.push(ParsedFeature {
                        code,
                        name,
                        description,
                        criticality,
                        depth,
                        parent_code,
                    });
                    stats.parsed_features += 1;
                }
                Err(msg) => {
                    errors.push(FeatureParseError {
                        line: line_num,
                        message: msg,
                        content: line.to_string(),
                    });
                    stats.error_count += 1;
                }
            }
        }

        FeatureParseResult { features, errors, stats }
    }

    /// Parse a single line (without leading spaces)
    /// Returns (code, name, description, criticality)
    fn parse_line(&self, line: &str) -> Result<(String, String, String, FeatureCriticality), String> {
        // Check for extended format: CODE - Name | Description | criticality
        if line.contains('|') {
            let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();

            // Parse CODE - Name part
            let first_part = parts[0];
            let (code, name) = self.parse_code_name(first_part)?;

            // Get description (optional)
            let description = parts.get(1).map(|s| s.to_string()).unwrap_or_else(|| name.clone());

            // Get criticality (optional)
            let criticality = if let Some(crit_str) = parts.get(2) {
                parse_criticality(crit_str).unwrap_or(FeatureCriticality::Medium)
            } else {
                FeatureCriticality::Medium
            };

            Ok((code, name, description, criticality))
        } else {
            // Simple format: CODE - Name
            let (code, name) = self.parse_code_name(line)?;
            Ok((code, name.clone(), name, FeatureCriticality::Medium))
        }
    }

    /// Parse "CODE - Name" format
    fn parse_code_name(&self, text: &str) -> Result<(String, String), String> {
        // Find separator (either " - " or just "-")
        let separator_idx = if let Some(idx) = text.find(" - ") {
            Some((idx, 3)) // " - " has length 3
        } else if let Some(idx) = text.find('-') {
            Some((idx, 1)) // "-" has length 1
        } else {
            None
        };

        match separator_idx {
            Some((idx, sep_len)) => {
                let code = text[..idx].trim().to_uppercase();
                let name = text[idx + sep_len..].trim().to_string();

                // Validate code format
                if code.is_empty() {
                    return Err("Feature code cannot be empty".to_string());
                }
                if !is_valid_feature_code(&code) {
                    return Err(format!(
                        "Invalid feature code '{}': must be uppercase alphanumeric with underscores",
                        code
                    ));
                }

                // Validate name
                if name.is_empty() {
                    return Err("Feature name cannot be empty".to_string());
                }

                Ok((code, name))
            }
            None => {
                // Try to parse as just a code (auto-generate name)
                let code = text.trim().to_uppercase();
                if code.is_empty() {
                    return Err("Feature code cannot be empty".to_string());
                }
                if !is_valid_feature_code(&code) {
                    return Err(format!(
                        "Invalid feature code '{}': must be uppercase alphanumeric with underscores",
                        code
                    ));
                }

                // Auto-generate name from code
                let name = code_to_name(&code);
                Ok((code, name))
            }
        }
    }

    /// Convert parsed features to CreateFeatureRequest list
    pub fn to_create_requests(&self, features: &[ParsedFeature]) -> Vec<CreateFeatureRequest> {
        features.iter().map(|f| CreateFeatureRequest {
            code: f.code.clone(),
            name: f.name.clone(),
            description: f.description.clone(),
            criticality: f.criticality.clone(),
            owner_team: None,
            package_patterns: Vec::new(),
            keywords: Vec::new(),
            parent_code: f.parent_code.clone(),
        }).collect()
    }
}

/// Validate feature code format
fn is_valid_feature_code(code: &str) -> bool {
    if code.is_empty() {
        return false;
    }
    code.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Parse criticality string
fn parse_criticality(s: &str) -> Option<FeatureCriticality> {
    match s.trim().to_lowercase().as_str() {
        "critical" => Some(FeatureCriticality::Critical),
        "high" => Some(FeatureCriticality::High),
        "medium" => Some(FeatureCriticality::Medium),
        "low" => Some(FeatureCriticality::Low),
        _ => None,
    }
}

/// Convert feature code to display name
/// e.g., "USER_AUTH" -> "User Auth"
fn code_to_name(code: &str) -> String {
    code.split('_')
        .map(|word| {
            let mut chars: Vec<char> = word.chars().collect();
            if !chars.is_empty() {
                chars[0] = chars[0].to_ascii_uppercase();
                for c in chars.iter_mut().skip(1) {
                    *c = c.to_ascii_lowercase();
                }
            }
            chars.into_iter().collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_format() {
        let text = r#"
AUTH - Authentication
PAYMENT - Payment Processing
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 2);
        assert_eq!(result.errors.len(), 0);

        assert_eq!(result.features[0].code, "AUTH");
        assert_eq!(result.features[0].name, "Authentication");
        assert_eq!(result.features[0].depth, 0);
        assert!(result.features[0].parent_code.is_none());

        assert_eq!(result.features[1].code, "PAYMENT");
        assert_eq!(result.features[1].name, "Payment Processing");
    }

    #[test]
    fn test_parse_hierarchical() {
        let text = r#"
AUTH - Authentication
  LOGIN - User Login
  REGISTER - User Registration
    EMAIL_VERIFY - Email Verification
PAYMENT - Payment Processing
  CHECKOUT - Checkout Flow
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 6);
        assert_eq!(result.errors.len(), 0);
        assert_eq!(result.stats.max_depth, 2);

        // Check AUTH (root)
        let auth = &result.features[0];
        assert_eq!(auth.code, "AUTH");
        assert_eq!(auth.depth, 0);
        assert!(auth.parent_code.is_none());

        // Check LOGIN (child of AUTH)
        let login = &result.features[1];
        assert_eq!(login.code, "LOGIN");
        assert_eq!(login.depth, 1);
        assert_eq!(login.parent_code, Some("AUTH".to_string()));

        // Check REGISTER (child of AUTH)
        let register = &result.features[2];
        assert_eq!(register.code, "REGISTER");
        assert_eq!(register.depth, 1);
        assert_eq!(register.parent_code, Some("AUTH".to_string()));

        // Check EMAIL_VERIFY (child of REGISTER)
        let email_verify = &result.features[3];
        assert_eq!(email_verify.code, "EMAIL_VERIFY");
        assert_eq!(email_verify.depth, 2);
        assert_eq!(email_verify.parent_code, Some("REGISTER".to_string()));

        // Check PAYMENT (root)
        let payment = &result.features[4];
        assert_eq!(payment.code, "PAYMENT");
        assert_eq!(payment.depth, 0);
        assert!(payment.parent_code.is_none());

        // Check CHECKOUT (child of PAYMENT)
        let checkout = &result.features[5];
        assert_eq!(checkout.code, "CHECKOUT");
        assert_eq!(checkout.depth, 1);
        assert_eq!(checkout.parent_code, Some("PAYMENT".to_string()));
    }

    #[test]
    fn test_parse_extended_format() {
        let text = r#"
AUTH - Authentication | All authentication features | critical
  LOGIN - User Login | User login functionality | high
  REGISTER - Registration | User registration | medium
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 3);
        assert_eq!(result.errors.len(), 0);

        let auth = &result.features[0];
        assert_eq!(auth.code, "AUTH");
        assert_eq!(auth.name, "Authentication");
        assert_eq!(auth.description, "All authentication features");
        assert_eq!(auth.criticality, FeatureCriticality::Critical);

        let login = &result.features[1];
        assert_eq!(login.description, "User login functionality");
        assert_eq!(login.criticality, FeatureCriticality::High);
    }

    #[test]
    fn test_parse_with_comments() {
        let text = r#"
# This is a comment
AUTH - Authentication
// Another comment
PAYMENT - Payment
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 2);
        assert_eq!(result.stats.comment_lines, 2);
    }

    #[test]
    fn test_parse_code_only() {
        let text = "USER_AUTH";

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 1);
        assert_eq!(result.features[0].code, "USER_AUTH");
        assert_eq!(result.features[0].name, "User Auth");
    }

    #[test]
    fn test_invalid_indent() {
        let text = r#"
AUTH - Authentication
   LOGIN - Invalid indent (3 spaces)
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 1);
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("Invalid indentation"));
    }

    #[test]
    fn test_invalid_feature_code() {
        let text = "auth-feature - Invalid Code";

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 0);
        assert_eq!(result.errors.len(), 1);
        assert!(result.errors[0].message.contains("Invalid feature code"));
    }

    #[test]
    fn test_to_create_requests() {
        let text = r#"
AUTH - Authentication | Auth features | critical
  LOGIN - Login
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);
        let requests = parser.to_create_requests(&result.features);

        assert_eq!(requests.len(), 2);

        assert_eq!(requests[0].code, "AUTH");
        assert_eq!(requests[0].name, "Authentication");
        assert_eq!(requests[0].criticality, FeatureCriticality::Critical);
        assert!(requests[0].parent_code.is_none());

        assert_eq!(requests[1].code, "LOGIN");
        assert_eq!(requests[1].parent_code, Some("AUTH".to_string()));
    }

    #[test]
    fn test_code_to_name() {
        assert_eq!(code_to_name("USER_AUTH"), "User Auth");
        assert_eq!(code_to_name("PAYMENT"), "Payment");
        assert_eq!(code_to_name("EMAIL_VERIFY_2FA"), "Email Verify 2fa");
    }

    #[test]
    fn test_custom_indent_size() {
        let text = r#"
AUTH - Authentication
    LOGIN - Login (4 space indent)
"#;

        // With default 2-space indent, 4 spaces = depth 2
        // This is valid but LOGIN won't have AUTH as parent (no depth=1 feature)
        let parser2 = FeatureParser::new();
        let result2 = parser2.parse(text);
        assert!(result2.errors.is_empty()); // 4 spaces is valid multiple of 2
        assert_eq!(result2.features[1].depth, 2);
        assert!(result2.features[1].parent_code.is_none()); // No parent at depth 1

        // With 4-space indent, 4 spaces = depth 1, AUTH is parent
        let parser4 = FeatureParser::with_indent_size(4);
        let result4 = parser4.parse(text);
        assert!(result4.errors.is_empty());
        assert_eq!(result4.features[1].depth, 1);
        assert_eq!(result4.features[1].parent_code, Some("AUTH".to_string()));
    }

    #[test]
    fn test_invalid_indent_size() {
        // 3 spaces is not a valid multiple of 2 (default indent size)
        let text = r#"
AUTH - Authentication
   LOGIN - Invalid 3-space indent
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);
        assert!(!result.errors.is_empty());
        assert!(result.errors[0].message.contains("Invalid indentation"));
    }

    #[test]
    fn test_depth_jump_back() {
        // Test jumping from depth 2 back to depth 0
        let text = r#"
AUTH - Authentication
  LOGIN - Login
    OAUTH - OAuth Login
PAYMENT - Payment
"#;

        let parser = FeatureParser::new();
        let result = parser.parse(text);

        assert_eq!(result.features.len(), 4);
        assert_eq!(result.errors.len(), 0);

        // PAYMENT should be root (depth 0), not child of OAUTH
        let payment = &result.features[3];
        assert_eq!(payment.code, "PAYMENT");
        assert_eq!(payment.depth, 0);
        assert!(payment.parent_code.is_none());
    }
}
