//! Node Discovery Tools for LLM (P5-064)
//!
//! Tool definitions for LLM-assisted node discovery during enrichment.
//! These tools allow the LLM to search and explore parsed code nodes
//! for cross-file relationship discovery and context-aware enrichment.
//!
//! Available tools:
//! - search_nodes: Keyword/semantic search across all nodes
//! - get_node_by_fqn: Get node details by fully qualified name
//! - list_methods: List methods in a class or file
//! - get_node_by_path: Get all nodes defined in a file
//! - find_by_import: Find nodes matching import patterns
//! - get_related_nodes: Graph traversal for related nodes
//! - search_by_annotation: Find Java classes/methods by annotation

use serde_json::json;

use super::ToolDefinition;

/// Get all node discovery tool definitions for LLM
///
/// Returns 7 tools for discovering and querying parsed code nodes:
/// 1. search_nodes - Keyword/semantic search
/// 2. get_node_by_fqn - Get by fully qualified name
/// 3. list_methods - List methods in class/file
/// 4. get_node_by_path - Get nodes by file path
/// 5. find_by_import - Match import patterns
/// 6. get_related_nodes - Graph relationship traversal
/// 7. search_by_annotation - Java annotation search
pub fn get_node_discovery_tool_definitions() -> Vec<ToolDefinition> {
    vec![
        // 1. search_nodes - Keyword/semantic search
        ToolDefinition {
            name: "search_nodes".to_string(),
            description: "Search for code nodes by name, description, or code content. \
                Returns classes, methods, functions, and interfaces matching the query. \
                Use this to find related code entities when processing non-indexed files \
                (JSP, HTML templates, config files) that reference Java/TypeScript code."
                .to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query - can be class name (e.g., 'UserController'), \
                            method name (e.g., 'listUsers'), or description keywords"
                    },
                    "node_types": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "Filter by node type: 'class', 'method', 'function', 'interface', 'module'"
                    },
                    "languages": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "Filter by programming language: 'java', 'typescript', 'python', etc."
                    },
                    "limit": {
                        "type": "integer",
                        "default": 10,
                        "minimum": 1,
                        "maximum": 50,
                        "description": "Maximum number of results (default: 10, max: 50)"
                    }
                },
                "required": ["query"]
            }),
        },
        // 2. get_node_by_fqn - Get by fully qualified name
        ToolDefinition {
            name: "get_node_by_fqn".to_string(),
            description: "Get detailed information about a node by its fully qualified name. \
                Use this after search_nodes to get full details including source code, \
                parameters, return types, and relationships to other nodes. \
                Example FQNs: 'com.example.UserController.listUsers', 'UserService.getById'."
                .to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "qualified_name": {
                        "type": "string",
                        "description": "Fully qualified name of the node (e.g., 'com.example.controller.UserController')"
                    },
                    "include_code": {
                        "type": "boolean",
                        "default": true,
                        "description": "Include source code in response (default: true)"
                    },
                    "include_relationships": {
                        "type": "boolean",
                        "default": true,
                        "description": "Include CALLS, USES, EXTENDS relationships (default: true)"
                    }
                },
                "required": ["qualified_name"]
            }),
        },
        // 3. list_methods - List methods in class/file
        ToolDefinition {
            name: "list_methods".to_string(),
            description: "List all methods defined in a class or file. \
                Use this to discover available endpoints, handlers, or functions. \
                Helpful when a JSP/HTML references a URL pattern and you need to find \
                which controller method handles it."
                .to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "class_name": {
                        "type": "string",
                        "description": "Fully qualified class name (e.g., 'com.example.UserController')"
                    },
                    "file_path": {
                        "type": "string",
                        "description": "File path relative to project root (alternative to class_name)"
                    },
                    "visibility": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "Filter by visibility: 'public', 'private', 'protected'"
                    },
                    "limit": {
                        "type": "integer",
                        "default": 50,
                        "minimum": 1,
                        "maximum": 100,
                        "description": "Maximum number of results (default: 50)"
                    }
                }
            }),
        },
        // 4. get_node_by_path - Get nodes by file path
        ToolDefinition {
            name: "get_node_by_path".to_string(),
            description: "Get all code entities defined in a specific file. \
                Use this when you know the file path but need to discover what \
                classes, methods, or functions are defined in it. \
                Useful for finding the companion TypeScript file for an Angular HTML template."
                .to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "file_path": {
                        "type": "string",
                        "description": "File path relative to project root (e.g., 'src/app/user/user.component.ts')"
                    },
                    "node_types": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "Filter by node type: 'class', 'method', 'function'"
                    }
                },
                "required": ["file_path"]
            }),
        },
        // 5. find_by_import - Match import patterns
        ToolDefinition {
            name: "find_by_import".to_string(),
            description: "Find nodes matching an import pattern. Supports wildcards. \
                Use this when a JSP file has '<%@ page import=\"com.example.model.User\" %>' \
                to find the actual User class and its fields. \
                Pattern 'com.example.model.*' matches all classes in that package."
                .to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "import_pattern": {
                        "type": "string",
                        "description": "Import pattern - exact (e.g., 'com.example.model.User') \
                            or wildcard (e.g., 'com.example.model.*')"
                    },
                    "exact_match": {
                        "type": "boolean",
                        "default": false,
                        "description": "Exact match only, no wildcard support (default: false)"
                    }
                },
                "required": ["import_pattern"]
            }),
        },
        // 6. get_related_nodes - Graph traversal
        ToolDefinition {
            name: "get_related_nodes".to_string(),
            description: "Find nodes related to a given node via graph relationships. \
                Use this to discover call chains, dependencies, and inheritance hierarchies. \
                Relationship types: CALLS, USES, EXTENDS, IMPLEMENTS, BELONGS_TO_FEATURE. \
                Direction can be 'outgoing' (what this node calls/uses), \
                'incoming' (what calls/uses this node), or 'both'."
                .to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "qualified_name": {
                        "type": "string",
                        "description": "Starting node's fully qualified name"
                    },
                    "relationship_types": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "Filter by relationship type: 'CALLS', 'USES', 'EXTENDS', 'IMPLEMENTS', 'BELONGS_TO_FEATURE'"
                    },
                    "direction": {
                        "type": "string",
                        "enum": ["outgoing", "incoming", "both"],
                        "default": "both",
                        "description": "Relationship direction (default: 'both')"
                    },
                    "depth": {
                        "type": "integer",
                        "default": 1,
                        "minimum": 1,
                        "maximum": 3,
                        "description": "Traversal depth (default: 1, max: 3)"
                    },
                    "limit": {
                        "type": "integer",
                        "default": 10,
                        "description": "Maximum results (default: 10)"
                    }
                },
                "required": ["qualified_name"]
            }),
        },
        // 7. search_by_annotation - Java annotation search
        ToolDefinition {
            name: "search_by_annotation".to_string(),
            description: "Find Java classes or methods by annotation. \
                Use this to find all controllers (@Controller, @RestController), \
                all endpoints (@GetMapping, @PostMapping), or entities (@Entity). \
                The annotation name can be with or without the @ prefix."
                .to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "annotation": {
                        "type": "string",
                        "description": "Annotation name (e.g., '@Controller', 'GetMapping', '@Entity')"
                    },
                    "node_types": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "Filter by node type: 'class', 'method'"
                    }
                },
                "required": ["annotation"]
            }),
        },
    ]
}

/// Get names of all node discovery tools
pub fn get_node_discovery_tool_names() -> Vec<&'static str> {
    vec![
        "search_nodes",
        "get_node_by_fqn",
        "list_methods",
        "get_node_by_path",
        "find_by_import",
        "get_related_nodes",
        "search_by_annotation",
    ]
}

/// Check if a tool name is a node discovery tool
pub fn is_node_discovery_tool(name: &str) -> bool {
    get_node_discovery_tool_names().contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_node_discovery_tool_definitions() {
        let tools = get_node_discovery_tool_definitions();
        assert_eq!(tools.len(), 7);

        let names: Vec<_> = tools.iter().map(|t| t.name.as_str()).collect();
        assert!(names.contains(&"search_nodes"));
        assert!(names.contains(&"get_node_by_fqn"));
        assert!(names.contains(&"list_methods"));
        assert!(names.contains(&"get_node_by_path"));
        assert!(names.contains(&"find_by_import"));
        assert!(names.contains(&"get_related_nodes"));
        assert!(names.contains(&"search_by_annotation"));
    }

    #[test]
    fn test_search_nodes_tool_has_required_query() {
        let tools = get_node_discovery_tool_definitions();
        let search_tool = tools.iter().find(|t| t.name == "search_nodes").unwrap();

        let required = search_tool.parameters["required"].as_array().unwrap();
        assert!(required.iter().any(|v| v.as_str() == Some("query")));
    }

    #[test]
    fn test_get_node_by_fqn_has_required_qualified_name() {
        let tools = get_node_discovery_tool_definitions();
        let tool = tools.iter().find(|t| t.name == "get_node_by_fqn").unwrap();

        let required = tool.parameters["required"].as_array().unwrap();
        assert!(required.iter().any(|v| v.as_str() == Some("qualified_name")));
    }

    #[test]
    fn test_list_methods_has_no_required_params() {
        let tools = get_node_discovery_tool_definitions();
        let tool = tools.iter().find(|t| t.name == "list_methods").unwrap();

        // list_methods has no required params (can use class_name OR file_path)
        assert!(tool.parameters.get("required").is_none()
            || tool.parameters["required"].as_array().map_or(true, |a| a.is_empty()));
    }

    #[test]
    fn test_get_related_nodes_has_direction_enum() {
        let tools = get_node_discovery_tool_definitions();
        let tool = tools.iter().find(|t| t.name == "get_related_nodes").unwrap();

        let direction_prop = &tool.parameters["properties"]["direction"];
        let enum_values = direction_prop["enum"].as_array().unwrap();
        assert_eq!(enum_values.len(), 3);
        assert!(enum_values.iter().any(|v| v.as_str() == Some("outgoing")));
        assert!(enum_values.iter().any(|v| v.as_str() == Some("incoming")));
        assert!(enum_values.iter().any(|v| v.as_str() == Some("both")));
    }

    #[test]
    fn test_get_node_discovery_tool_names() {
        let names = get_node_discovery_tool_names();
        assert_eq!(names.len(), 7);
    }

    #[test]
    fn test_is_node_discovery_tool() {
        assert!(is_node_discovery_tool("search_nodes"));
        assert!(is_node_discovery_tool("get_node_by_fqn"));
        assert!(!is_node_discovery_tool("search_features")); // feature tool
        assert!(!is_node_discovery_tool("unknown_tool"));
    }
}
