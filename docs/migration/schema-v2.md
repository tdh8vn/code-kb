# Schema V2 Migration Guide

## Overview

Schema V2 introduces a semantic naming change from `node_type` to `definition_type` for code definition nodes. This provides clearer semantics distinguishing between graph node labels and semantic code types.

**Sunset Date**: July 1, 2025

After this date, the deprecated `node_type` field will be removed from API responses.

---

## What's Changing

### Field Renames

| Old Field (Deprecated) | New Field (V2) | Description |
|------------------------|----------------|-------------|
| `node_type` | `definition_type` | Semantic type of code definition (Class, Method, Function, etc.) |

### Affected Endpoints

| Endpoint | Impact |
|----------|--------|
| `GET /api/projects/{id}/graph/nodes` | Response includes both fields |
| `GET /api/projects/{id}/graph/node/{qname}` | Response includes both fields |
| `GET /api/projects/{id}/graph/full` | Response includes both fields |
| `GET /api/projects/{id}/graph/stats` | Response includes both fields |
| `POST /api/projects/{id}/enrichment-rules/match` | Accepts both, prefers `definition_type` |
| `POST /api/projects/{id}/enrichment-rules/preview` | Accepts both, prefers `definition_type` |

---

## Deprecation Headers

When using deprecated fields, API responses include RFC 8594 compliant headers:

```http
HTTP/1.1 200 OK
Deprecation: true
Sunset: Sat, 01 Jul 2025 00:00:00 GMT
Link: </docs/migration/schema-v2>; rel="deprecation"; type="text/html"
X-Deprecated-Field: node_type
X-Preferred-Field: definition_type
```

---

## Migration Steps

### Step 1: Update Response Handling

API responses now include both `node_type` (deprecated) and `definition_type` (new):

```json
{
  "qualified_name": "src/auth/user_service.rs::UserService",
  "name": "UserService",
  "node_type": "Class",
  "definition_type": "Class",
  "file_path": "src/auth/user_service.rs"
}
```

**JavaScript/TypeScript:**

```typescript
// Before (deprecated)
const type = node.node_type;

// After (V2 with fallback for compatibility)
const type = node.definition_type ?? node.node_type;

// Or use helper function
function getDisplayType(node: GraphNode): string {
  return node.definition_type ?? node.node_type;
}
```

### Step 2: Update Query Parameters

Query parameters accept both old and new names:

```
# Deprecated
GET /api/projects/{id}/graph/nodes?node_type=Class

# V2 (Preferred)
GET /api/projects/{id}/graph/nodes?definition_type=Class
```

**JavaScript/TypeScript:**

```typescript
// Before (deprecated)
const params = new URLSearchParams();
params.append('node_type', 'Class');

// After (V2)
const params = new URLSearchParams();
params.append('definition_type', 'Class');
```

### Step 3: Update TypeScript Interfaces

```typescript
// Before
interface GraphNode {
  node_type: string;
  // ...
}

// After (transition period - supports both)
interface GraphNode {
  node_type: string;         // @deprecated Use definition_type
  definition_type?: string;  // V2: semantic type
  // ...
}

// After sunset (V3 - only new field)
interface GraphNode {
  definition_type: string;
  // ...
}
```

### Step 4: Update Request Bodies

For POST/PUT requests that include node type:

```typescript
// Before (deprecated)
const request = {
  node_type: 'Class',
  path_pattern: 'src/**/*.rs'
};

// After (V2)
const request = {
  definition_type: 'Class',
  path_pattern: 'src/**/*.rs'
};
```

---

## Rust Backend Updates

If you're extending the backend, use the new schema helpers:

```rust
use crate::graph_schema_v2::{NodeLabels, NodeProperties};

// V2 queries use DefinitionNode label with definition_type property
let query = format!(
    "MATCH (n:{} {{definition_type: $type}}) RETURN n",
    NodeLabels::DEFINITION_NODE
);

// Fallback for V1 compatibility
let query_v1 = format!(
    "MATCH (n:{}) RETURN n",
    definition_type  // Use type as label (e.g., "Class")
);
```

---

## Helper Functions

### Frontend Helpers

```typescript
// types/graph.ts
export function getDisplayType(node: GraphNode): string {
  return node.definition_type ?? node.node_type;
}

export function getStatsDisplayType(stats: NodeStats): string {
  return stats.definition_type ?? stats.node_type;
}

// types/enrichment-rule.ts
export function getRuleDefinitionType(rule: EnrichmentRule): string | null {
  return rule.definition_type ?? rule.node_type;
}
```

### Backend Helpers

```rust
// db/query_helpers.rs
pub fn parse_node_from_result_v2(row: &FalkorValue) -> Option<GraphNode> {
    // Try V2 schema first (DefinitionNode with definition_type property)
    // Fall back to V1 schema (node label as type)
}
```

---

## Timeline

| Date | Milestone |
|------|-----------|
| Now | Both fields returned in responses |
| Now | Both query parameters accepted |
| Now | Deprecation headers on affected endpoints |
| July 1, 2025 | `node_type` removed from responses |
| July 1, 2025 | `node_type` query parameter no longer accepted |

---

## FAQ

### Q: Do I need to update immediately?

No. Both fields are supported during the transition period. However, we recommend updating to `definition_type` before the sunset date.

### Q: What about `entity_type` and `target_node_type`?

These fields are NOT part of this migration:
- `entity_type` - Used in enrichment templates (Class, Method, Module, File)
- `target_node_type` - Used in dynamic node type creation

These refer to different concepts and will remain unchanged.

### Q: How do I know if I'm using deprecated fields?

Check for the `Deprecation: true` response header. If present, your request used deprecated parameters or the response contains deprecated fields.

### Q: What's the difference between `node_type` and `definition_type`?

Semantically, they're the same - both represent the type of code definition (Class, Method, Function, etc.). The rename provides clearer distinction from graph node labels used internally.

---

## Support

If you have questions about this migration, please open an issue on GitHub.
