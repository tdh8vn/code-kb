//! Property value types for graph nodes and relationships.
//!
//! This module provides the `PropertyValue` enum for representing
//! typed values in graph properties, with Cypher-safe serialization.

use serde::{Deserialize, Serialize};

/// Property value for graph nodes and relationships.
///
/// Supports the common types used in FalkorDB graph properties.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PropertyValue {
    /// String value
    String(String),
    /// 64-bit integer value
    Integer(i64),
    /// 64-bit floating point value
    Float(f64),
    /// Boolean value
    Boolean(bool),
    /// Array of strings
    StringArray(Vec<String>),
    /// Null/missing value
    Null,
}

impl PropertyValue {
    /// Convert to a Cypher-safe string representation.
    ///
    /// This handles proper escaping of strings and formatting of other types.
    pub fn to_cypher(&self) -> String {
        match self {
            PropertyValue::String(s) => format!("'{}'", escape_cypher_string(s)),
            PropertyValue::Integer(n) => n.to_string(),
            PropertyValue::Float(f) => {
                if f.is_nan() {
                    "null".to_string()
                } else if f.is_infinite() {
                    if *f > 0.0 {
                        "1.7976931348623157e308".to_string() // Max f64
                    } else {
                        "-1.7976931348623157e308".to_string()
                    }
                } else {
                    format!("{}", f)
                }
            }
            PropertyValue::Boolean(b) => b.to_string(),
            PropertyValue::StringArray(arr) => {
                let escaped: Vec<String> = arr
                    .iter()
                    .map(|s| format!("'{}'", escape_cypher_string(s)))
                    .collect();
                format!("[{}]", escaped.join(", "))
            }
            PropertyValue::Null => "null".to_string(),
        }
    }

    /// Convert to JSON-compatible value for parameterized queries.
    pub fn to_json_value(&self) -> serde_json::Value {
        match self {
            PropertyValue::String(s) => serde_json::Value::String(s.clone()),
            PropertyValue::Integer(n) => serde_json::Value::Number((*n).into()),
            PropertyValue::Float(f) => {
                serde_json::Number::from_f64(*f)
                    .map(serde_json::Value::Number)
                    .unwrap_or(serde_json::Value::Null)
            }
            PropertyValue::Boolean(b) => serde_json::Value::Bool(*b),
            PropertyValue::StringArray(arr) => {
                serde_json::Value::Array(arr.iter().map(|s| serde_json::Value::String(s.clone())).collect())
            }
            PropertyValue::Null => serde_json::Value::Null,
        }
    }

    /// Check if this value is null.
    pub fn is_null(&self) -> bool {
        matches!(self, PropertyValue::Null)
    }
}

impl From<String> for PropertyValue {
    fn from(s: String) -> Self {
        PropertyValue::String(s)
    }
}

impl From<&str> for PropertyValue {
    fn from(s: &str) -> Self {
        PropertyValue::String(s.to_string())
    }
}

impl From<i64> for PropertyValue {
    fn from(n: i64) -> Self {
        PropertyValue::Integer(n)
    }
}

impl From<i32> for PropertyValue {
    fn from(n: i32) -> Self {
        PropertyValue::Integer(n as i64)
    }
}

impl From<f64> for PropertyValue {
    fn from(f: f64) -> Self {
        PropertyValue::Float(f)
    }
}

impl From<f32> for PropertyValue {
    fn from(f: f32) -> Self {
        PropertyValue::Float(f as f64)
    }
}

impl From<bool> for PropertyValue {
    fn from(b: bool) -> Self {
        PropertyValue::Boolean(b)
    }
}

impl From<Vec<String>> for PropertyValue {
    fn from(arr: Vec<String>) -> Self {
        PropertyValue::StringArray(arr)
    }
}

impl<T> From<Option<T>> for PropertyValue
where
    T: Into<PropertyValue>,
{
    fn from(opt: Option<T>) -> Self {
        match opt {
            Some(v) => v.into(),
            None => PropertyValue::Null,
        }
    }
}

/// Escape a string for use in Cypher queries.
///
/// Handles single quotes, backslashes, and other special characters.
pub fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_to_cypher() {
        assert_eq!(
            PropertyValue::String("hello".to_string()).to_cypher(),
            "'hello'"
        );
    }

    #[test]
    fn test_string_escaping() {
        assert_eq!(
            PropertyValue::String("it's a test".to_string()).to_cypher(),
            "'it\\'s a test'"
        );
        assert_eq!(
            PropertyValue::String("line1\nline2".to_string()).to_cypher(),
            "'line1\\nline2'"
        );
        assert_eq!(
            PropertyValue::String("path\\to\\file".to_string()).to_cypher(),
            "'path\\\\to\\\\file'"
        );
    }

    #[test]
    fn test_integer_to_cypher() {
        assert_eq!(PropertyValue::Integer(42).to_cypher(), "42");
        assert_eq!(PropertyValue::Integer(-100).to_cypher(), "-100");
        assert_eq!(PropertyValue::Integer(0).to_cypher(), "0");
    }

    #[test]
    fn test_float_to_cypher() {
        assert_eq!(PropertyValue::Float(3.14).to_cypher(), "3.14");
        assert_eq!(PropertyValue::Float(-0.5).to_cypher(), "-0.5");
    }

    #[test]
    fn test_float_special_values() {
        assert_eq!(PropertyValue::Float(f64::NAN).to_cypher(), "null");
        assert!(PropertyValue::Float(f64::INFINITY)
            .to_cypher()
            .contains("1.797"));
    }

    #[test]
    fn test_boolean_to_cypher() {
        assert_eq!(PropertyValue::Boolean(true).to_cypher(), "true");
        assert_eq!(PropertyValue::Boolean(false).to_cypher(), "false");
    }

    #[test]
    fn test_null_to_cypher() {
        assert_eq!(PropertyValue::Null.to_cypher(), "null");
    }

    #[test]
    fn test_string_array_to_cypher() {
        let arr = PropertyValue::StringArray(vec![
            "one".to_string(),
            "two".to_string(),
            "three".to_string(),
        ]);
        assert_eq!(arr.to_cypher(), "['one', 'two', 'three']");
    }

    #[test]
    fn test_string_array_with_escaping() {
        let arr = PropertyValue::StringArray(vec!["it's".to_string(), "a\ntest".to_string()]);
        assert_eq!(arr.to_cypher(), "['it\\'s', 'a\\ntest']");
    }

    #[test]
    fn test_from_conversions() {
        let s: PropertyValue = "hello".into();
        assert_eq!(s, PropertyValue::String("hello".to_string()));

        let n: PropertyValue = 42i64.into();
        assert_eq!(n, PropertyValue::Integer(42));

        let f: PropertyValue = 3.14f64.into();
        assert_eq!(f, PropertyValue::Float(3.14));

        let b: PropertyValue = true.into();
        assert_eq!(b, PropertyValue::Boolean(true));

        let arr: PropertyValue = vec!["a".to_string(), "b".to_string()].into();
        assert_eq!(
            arr,
            PropertyValue::StringArray(vec!["a".to_string(), "b".to_string()])
        );
    }

    #[test]
    fn test_option_conversion() {
        let some_val: PropertyValue = Some(42i64).into();
        assert_eq!(some_val, PropertyValue::Integer(42));

        let none_val: PropertyValue = Option::<i64>::None.into();
        assert_eq!(none_val, PropertyValue::Null);
    }

    #[test]
    fn test_is_null() {
        assert!(PropertyValue::Null.is_null());
        assert!(!PropertyValue::Integer(0).is_null());
        assert!(!PropertyValue::String("".to_string()).is_null());
    }

    #[test]
    fn test_to_json_value() {
        assert_eq!(
            PropertyValue::String("hello".to_string()).to_json_value(),
            serde_json::json!("hello")
        );
        assert_eq!(
            PropertyValue::Integer(42).to_json_value(),
            serde_json::json!(42)
        );
        assert_eq!(
            PropertyValue::Boolean(true).to_json_value(),
            serde_json::json!(true)
        );
        assert_eq!(PropertyValue::Null.to_json_value(), serde_json::Value::Null);
    }
}
