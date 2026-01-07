//! Type definitions for the YAML Rules system.
//!
//! This module contains the core data structures used throughout the rules system,
//! including capture types, metavariable nodes, and match information.

use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

/// Type alias for the metavariable map using FxHashMap for performance.
pub type MetaVarMap = FxHashMap<String, MetaVarNode>;

/// Type of metavariable capture used in ast-grep patterns.
///
/// Metavariables allow patterns to capture and reuse parts of the matched code:
/// - `$A` captures a single AST node (like a variable name or expression)
/// - `$$$A` captures multiple consecutive nodes (like function parameters)
/// - Transformed variables result from applying transformations to captured content
///
/// See: https://ast-grep.github.io/guide/pattern-syntax.html#meta-variable-capturing
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptureType {
    /// Single capture like `$A` - captures one AST node.
    ///
    /// Example: In pattern `function $NAME() {}`, $NAME captures the function name.
    Single,

    /// Multi capture like `$$$A` - captures sequences of nodes.
    ///
    /// Example: In pattern `foo($$$ARGS)`, $ARGS captures all function arguments.
    Multi,

    /// Transformed variable - result of applying transformations to other captures.
    ///
    /// Example: Converting captured text to uppercase or applying other modifications.
    Transformed,
}

impl Default for CaptureType {
    fn default() -> Self {
        Self::Single
    }
}

/// Information about a single AST node captured during pattern matching.
///
/// This provides both the textual content and precise location information
/// for each captured variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetaVarNode {
    /// The actual text content of the captured node.
    ///
    /// Example: For `$A` matching `userName`, text would be "userName".
    pub text: String,

    /// Position range (start_line, start_col, end_line, end_col) - 0-indexed.
    ///
    /// Useful for generating precise error messages or IDE integrations.
    pub range: (usize, usize, usize, usize),

    /// Byte offset range (start, end) within the source file.
    ///
    /// More efficient for programmatic text manipulation than line/column.
    pub byte_offset: (usize, usize),

    /// How this variable was captured (single node, multiple nodes, or transformed).
    pub capture_type: CaptureType,
}

impl MetaVarNode {
    /// Create a new MetaVarNode with the specified parameters.
    pub fn new(
        text: String,
        range: (usize, usize, usize, usize),
        byte_offset: (usize, usize),
        capture_type: CaptureType,
    ) -> Self {
        Self {
            text,
            range,
            byte_offset,
            capture_type,
        }
    }

    /// Create a single-capture MetaVarNode.
    pub fn single(text: String, range: (usize, usize, usize, usize), byte_offset: (usize, usize)) -> Self {
        Self::new(text, range, byte_offset, CaptureType::Single)
    }

    /// Create a multi-capture MetaVarNode.
    pub fn multi(text: String, range: (usize, usize, usize, usize), byte_offset: (usize, usize)) -> Self {
        Self::new(text, range, byte_offset, CaptureType::Multi)
    }

    /// Create a transformed MetaVarNode.
    ///
    /// Note: Transformed nodes don't have valid position information.
    pub fn transformed(text: String) -> Self {
        Self::new(text, (0, 0, 0, 0), (0, 0), CaptureType::Transformed)
    }

    /// Get the start line (0-indexed).
    pub fn start_line(&self) -> usize {
        self.range.0
    }

    /// Get the start column (0-indexed).
    pub fn start_column(&self) -> usize {
        self.range.1
    }

    /// Get the end line (0-indexed).
    pub fn end_line(&self) -> usize {
        self.range.2
    }

    /// Get the end column (0-indexed).
    pub fn end_column(&self) -> usize {
        self.range.3
    }

    /// Get the byte length of the captured text.
    pub fn byte_length(&self) -> usize {
        self.byte_offset.1.saturating_sub(self.byte_offset.0)
    }

    /// Calculate how many lines this capture spans.
    pub fn line_span(&self) -> usize {
        self.range.2.saturating_sub(self.range.0) + 1
    }

    /// Check if this is a single capture.
    pub fn is_single(&self) -> bool {
        matches!(self.capture_type, CaptureType::Single)
    }

    /// Check if this is a multi capture.
    pub fn is_multi(&self) -> bool {
        matches!(self.capture_type, CaptureType::Multi)
    }

    /// Check if this is a transformed capture.
    pub fn is_transformed(&self) -> bool {
        matches!(self.capture_type, CaptureType::Transformed)
    }
}

/// Complete information about a pattern match found by a rule.
///
/// This is the data structure returned when rules successfully match code.
/// It contains everything needed to understand what was found and where, plus
/// all the captured variables that can be used for analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchInfo {
    /// ID of the rule that produced this match (for filtering/grouping results).
    pub rule_id: Box<str>,

    /// Location of the entire match as (start_line, start_col, end_line, end_col, start_byte, end_byte).
    pub range: MatchRange,

    /// The complete text that was matched by the pattern.
    ///
    /// Example: For pattern `class $NAME {}`, might be "class MyClass {}".
    pub matched: String,

    /// Source file path where this match was found (if available).
    pub file: Option<Box<str>>,

    /// Programming language that was parsed to find this match.
    pub language: Option<Box<str>>,

    /// Dictionary of all variables captured by the pattern.
    ///
    /// Key: variable name (e.g., "NAME"), Value: details about what was captured.
    pub meta_var_map: MetaVarMap,
}

/// Range information for a match, including both line/column and byte offsets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchRange {
    /// Start line (0-indexed).
    pub start_line: usize,
    /// Start column (0-indexed).
    pub start_column: usize,
    /// End line (0-indexed).
    pub end_line: usize,
    /// End column (0-indexed).
    pub end_column: usize,
    /// Start byte offset.
    pub start_byte: usize,
    /// End byte offset.
    pub end_byte: usize,
}

impl MatchRange {
    /// Create a new MatchRange.
    pub fn new(
        start_line: usize,
        start_column: usize,
        end_line: usize,
        end_column: usize,
        start_byte: usize,
        end_byte: usize,
    ) -> Self {
        Self {
            start_line,
            start_column,
            end_line,
            end_column,
            start_byte,
            end_byte,
        }
    }

    /// Create a MatchRange from position tuples.
    pub fn from_positions(
        start: (usize, usize),
        end: (usize, usize),
        byte_range: (usize, usize),
    ) -> Self {
        Self {
            start_line: start.0,
            start_column: start.1,
            end_line: end.0,
            end_column: end.1,
            start_byte: byte_range.0,
            end_byte: byte_range.1,
        }
    }

    /// Calculate how many lines this range spans.
    pub fn line_span(&self) -> usize {
        self.end_line.saturating_sub(self.start_line) + 1
    }

    /// Calculate the byte length of the range.
    pub fn byte_length(&self) -> usize {
        self.end_byte.saturating_sub(self.start_byte)
    }

    /// Convert to a tuple (start_line, start_col, end_line, end_col).
    pub fn to_position_tuple(&self) -> (usize, usize, usize, usize) {
        (self.start_line, self.start_column, self.end_line, self.end_column)
    }

    /// Convert to a byte range tuple (start, end).
    pub fn to_byte_tuple(&self) -> (usize, usize) {
        (self.start_byte, self.end_byte)
    }
}

impl Default for MatchRange {
    fn default() -> Self {
        Self {
            start_line: 0,
            start_column: 0,
            end_line: 0,
            end_column: 0,
            start_byte: 0,
            end_byte: 0,
        }
    }
}

impl MatchInfo {
    /// Create a new MatchInfo.
    pub fn new(
        rule_id: impl Into<Box<str>>,
        range: MatchRange,
        matched: String,
        file: Option<impl Into<Box<str>>>,
        language: Option<impl Into<Box<str>>>,
    ) -> Self {
        Self {
            rule_id: rule_id.into(),
            range,
            matched,
            file: file.map(Into::into),
            language: language.map(Into::into),
            meta_var_map: FxHashMap::default(),
        }
    }

    /// Create a MatchInfo with captured variables.
    pub fn with_captures(
        rule_id: impl Into<Box<str>>,
        range: MatchRange,
        matched: String,
        file: Option<impl Into<Box<str>>>,
        language: Option<impl Into<Box<str>>>,
        meta_var_map: MetaVarMap,
    ) -> Self {
        Self {
            rule_id: rule_id.into(),
            range,
            matched,
            file: file.map(Into::into),
            language: language.map(Into::into),
            meta_var_map,
        }
    }

    /// Get details about a specific captured variable.
    ///
    /// Returns None if the variable wasn't captured in this match.
    pub fn get_env(&self, name: &str) -> Option<&MetaVarNode> {
        self.meta_var_map.get(name)
    }

    /// Check if a specific variable was captured in this match.
    ///
    /// Useful for conditional logic based on what the pattern captured.
    pub fn has_env(&self, name: &str) -> bool {
        self.meta_var_map.contains_key(name)
    }

    /// Get names of all variables captured in this match.
    ///
    /// Useful for debugging or dynamic processing of captured variables.
    pub fn env_names(&self) -> Vec<String> {
        self.meta_var_map.keys().cloned().collect()
    }

    /// Get the number of captured variables.
    pub fn env_count(&self) -> usize {
        self.meta_var_map.len()
    }

    /// Calculate how many lines this match spans.
    ///
    /// Useful for metrics or filtering matches by size.
    pub fn line_span(&self) -> usize {
        self.range.line_span()
    }

    /// Calculate the byte length of the matched text.
    ///
    /// Useful for performance analysis or memory allocation.
    pub fn byte_length(&self) -> usize {
        self.range.byte_length()
    }

    /// Get the text of a captured variable by name.
    ///
    /// Returns None if the variable wasn't captured.
    pub fn get_capture_text(&self, name: &str) -> Option<&str> {
        self.meta_var_map.get(name).map(|n| n.text.as_str())
    }

    /// Add a captured variable to this match.
    pub fn add_capture(&mut self, name: String, node: MetaVarNode) {
        self.meta_var_map.insert(name, node);
    }

    /// Remove a captured variable from this match.
    pub fn remove_capture(&mut self, name: &str) -> Option<MetaVarNode> {
        self.meta_var_map.remove(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capture_type_variants() {
        let single = CaptureType::Single;
        let multi = CaptureType::Multi;
        let transformed = CaptureType::Transformed;

        assert_eq!(format!("{:?}", single), "Single");
        assert_eq!(format!("{:?}", multi), "Multi");
        assert_eq!(format!("{:?}", transformed), "Transformed");

        // Test clone and equality
        let single_clone = single.clone();
        assert_eq!(single, single_clone);

        // Test default
        assert_eq!(CaptureType::default(), CaptureType::Single);
    }

    #[test]
    fn test_meta_var_node_creation() {
        let node = MetaVarNode::new(
            "test".to_string(),
            (1, 0, 1, 4),
            (10, 14),
            CaptureType::Single,
        );

        assert_eq!(node.text, "test");
        assert_eq!(node.range, (1, 0, 1, 4));
        assert_eq!(node.byte_offset, (10, 14));
        assert_eq!(node.capture_type, CaptureType::Single);
    }

    #[test]
    fn test_meta_var_node_helpers() {
        let node = MetaVarNode::single("hello".to_string(), (5, 10, 7, 15), (100, 200));

        assert_eq!(node.start_line(), 5);
        assert_eq!(node.start_column(), 10);
        assert_eq!(node.end_line(), 7);
        assert_eq!(node.end_column(), 15);
        assert_eq!(node.byte_length(), 100);
        assert_eq!(node.line_span(), 3);
        assert!(node.is_single());
        assert!(!node.is_multi());
        assert!(!node.is_transformed());
    }

    #[test]
    fn test_meta_var_node_multi() {
        let node = MetaVarNode::multi("a, b, c".to_string(), (0, 0, 0, 7), (0, 7));
        assert!(node.is_multi());
    }

    #[test]
    fn test_meta_var_node_transformed() {
        let node = MetaVarNode::transformed("TRANSFORMED".to_string());
        assert!(node.is_transformed());
        assert_eq!(node.range, (0, 0, 0, 0));
        assert_eq!(node.byte_offset, (0, 0));
    }

    #[test]
    fn test_match_range_creation() {
        let range = MatchRange::new(1, 5, 3, 10, 15, 45);

        assert_eq!(range.start_line, 1);
        assert_eq!(range.start_column, 5);
        assert_eq!(range.end_line, 3);
        assert_eq!(range.end_column, 10);
        assert_eq!(range.start_byte, 15);
        assert_eq!(range.end_byte, 45);
        assert_eq!(range.line_span(), 3);
        assert_eq!(range.byte_length(), 30);
    }

    #[test]
    fn test_match_range_from_positions() {
        let range = MatchRange::from_positions((0, 0), (5, 10), (0, 100));
        assert_eq!(range.to_position_tuple(), (0, 0, 5, 10));
        assert_eq!(range.to_byte_tuple(), (0, 100));
    }

    #[test]
    fn test_match_range_default() {
        let range = MatchRange::default();
        assert_eq!(range.line_span(), 1);
        assert_eq!(range.byte_length(), 0);
    }

    #[test]
    fn test_match_info_creation() {
        let range = MatchRange::new(0, 0, 1, 3, 0, 20);
        let match_info = MatchInfo::new(
            "test-rule",
            range,
            "class Test {}".to_string(),
            Some("test.rs"),
            Some("Rust"),
        );

        assert_eq!(match_info.rule_id.as_ref(), "test-rule");
        assert_eq!(match_info.matched, "class Test {}");
        assert_eq!(match_info.file.as_deref(), Some("test.rs"));
        assert_eq!(match_info.language.as_deref(), Some("Rust"));
        assert_eq!(match_info.line_span(), 2);
        assert_eq!(match_info.byte_length(), 20);
    }

    #[test]
    fn test_match_info_with_captures() {
        let mut env = FxHashMap::default();
        env.insert(
            "NAME".to_string(),
            MetaVarNode::single("TestClass".to_string(), (0, 6, 0, 15), (6, 15)),
        );
        env.insert(
            "BODY".to_string(),
            MetaVarNode::multi("method body".to_string(), (1, 2, 3, 5), (20, 31)),
        );

        let range = MatchRange::new(0, 0, 4, 3, 0, 50);
        let match_info = MatchInfo::with_captures(
            "test-rule",
            range,
            "class TestClass { method body }".to_string(),
            Some("test.rb"),
            Some("Ruby"),
            env,
        );

        assert!(match_info.has_env("NAME"));
        assert!(match_info.has_env("BODY"));
        assert!(!match_info.has_env("NONEXISTENT"));

        assert_eq!(match_info.get_capture_text("NAME"), Some("TestClass"));
        assert_eq!(match_info.get_capture_text("BODY"), Some("method body"));
        assert_eq!(match_info.get_capture_text("NONEXISTENT"), None);

        let name = match_info.get_env("NAME").unwrap();
        assert_eq!(name.text, "TestClass");
        assert!(name.is_single());

        let body = match_info.get_env("BODY").unwrap();
        assert!(body.is_multi());

        let env_names = match_info.env_names();
        assert_eq!(env_names.len(), 2);
        assert!(env_names.contains(&"NAME".to_string()));
        assert!(env_names.contains(&"BODY".to_string()));

        assert_eq!(match_info.env_count(), 2);
    }

    #[test]
    fn test_match_info_mutations() {
        let range = MatchRange::default();
        let mut match_info = MatchInfo::new(
            "test",
            range,
            "test".to_string(),
            None::<&str>,
            None::<&str>,
        );

        assert_eq!(match_info.env_count(), 0);

        // Add capture
        match_info.add_capture(
            "VAR".to_string(),
            MetaVarNode::single("value".to_string(), (0, 0, 0, 5), (0, 5)),
        );
        assert_eq!(match_info.env_count(), 1);
        assert!(match_info.has_env("VAR"));

        // Remove capture
        let removed = match_info.remove_capture("VAR");
        assert!(removed.is_some());
        assert_eq!(removed.unwrap().text, "value");
        assert_eq!(match_info.env_count(), 0);
    }

    #[test]
    fn test_serialization() {
        let node = MetaVarNode::single("test".to_string(), (0, 0, 0, 4), (0, 4));
        let json = serde_json::to_string(&node).unwrap();
        let deserialized: MetaVarNode = serde_json::from_str(&json).unwrap();
        assert_eq!(node.text, deserialized.text);
        assert_eq!(node.range, deserialized.range);
        assert_eq!(node.capture_type, deserialized.capture_type);
    }
}
