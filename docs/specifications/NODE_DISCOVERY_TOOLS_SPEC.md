# Node Discovery Tools Specification

## Overview

This specification defines tools that allow LLM to discover and query existing parsed nodes during the enrichment phase. These tools are essential for:

1. **Cross-file relationship discovery** - JSP → Java, HTML → TypeScript, etc.
2. **AI-based file processing** - Extract entities from non-parseable files
3. **Context-aware enrichment** - Enrich based on related nodes

## Use Cases

### Use Case 1: JSP File Processing (Java Web)

```
JSP File: /webapp/WEB-INF/views/user/list.jsp
Contains:
- <%@ page import="com.example.model.User" %>
- <c:forEach items="${users}" var="user">
- ${user.name}, ${user.email}
- <a href="/user/edit/${user.id}">Edit</a>

LLM needs to:
1. Find User class → search_nodes("User", type="class")
2. Find UserController → get_node_by_fqn("com.example.controller.UserController")
3. Find edit endpoint → search_methods("edit", class="UserController")
4. Create relationships: JSPPage → USES → User, JSPPage → RENDERS_FROM → UserController.listUsers()
```

### Use Case 2: HTML Template Processing (Angular/React)

```
HTML File: /src/app/user/user-list.component.html
Contains:
- *ngFor="let user of users"
- (click)="editUser(user)"
- [routerLink]="['/user', user.id]"

LLM needs to:
1. Find UserListComponent → get_node_by_path("src/app/user/user-list.component.ts")
2. Find editUser method → list_methods(file="user-list.component.ts")
3. Find User interface → search_nodes("User", type="interface")
```

### Use Case 3: Configuration File Processing

```
File: /src/main/resources/application.yml
Contains:
- spring.datasource references
- @ConfigurationProperties references
- Bean names

LLM needs to:
1. Find @ConfigurationProperties classes
2. Find @Bean methods
3. Create CONFIG_FOR relationships
```

---

## Tool Definitions

### 1. SearchNodesTool

**Purpose**: Semantic/keyword search across all parsed nodes

```typescript
interface SearchNodesInput {
  query: string;              // Search query (name, description, code snippet)
  node_types?: string[];      // Filter: ["class", "method", "function", "interface"]
  languages?: string[];       // Filter: ["java", "typescript", "python"]
  packages?: string[];        // Filter by package/module prefix
  limit?: number;             // Max results (default: 10, max: 50)
  include_code?: boolean;     // Include source code in results (default: false)
}

interface SearchNodesOutput {
  nodes: NodeSummary[];
  total_count: number;
}

interface NodeSummary {
  qualified_name: string;     // e.g., "com.example.UserController.listUsers"
  node_type: string;          // "class", "method", etc.
  name: string;               // Short name
  file_path: string;
  language: string;
  description?: string;       // AI-enriched description if available
  signature?: string;         // Method signature or class declaration
}
```

**Example Usage:**
```json
{
  "tool": "search_nodes",
  "input": {
    "query": "UserController",
    "node_types": ["class", "method"],
    "languages": ["java"],
    "limit": 10
  }
}
```

### 2. GetNodeByFQNTool

**Purpose**: Get detailed node information by fully qualified name

```typescript
interface GetNodeByFQNInput {
  qualified_name: string;     // e.g., "com.example.controller.UserController"
  include_code?: boolean;     // Include source code (default: true)
  include_relationships?: boolean; // Include CALLS, DEFINES, etc. (default: true)
}

interface GetNodeByFQNOutput {
  node: NodeDetails | null;
}

interface NodeDetails {
  qualified_name: string;
  node_type: string;
  name: string;
  file_path: string;
  line_start: number;
  line_end: number;
  language: string;

  // Type-specific fields
  signature?: string;         // For methods/functions
  return_type?: string;
  parameters?: Parameter[];
  modifiers?: string[];       // public, static, async, etc.
  extends?: string;           // For classes
  implements?: string[];

  // Enriched fields (if available)
  description?: string;
  business_purpose?: string;
  feature?: string;

  // Relationships
  relationships?: {
    calls: string[];          // Methods this node calls
    called_by: string[];      // Methods that call this node
    uses: string[];           // Classes/types used
    used_by: string[];        // Nodes that use this
    defines: string[];        // Nested definitions
    defined_in: string;       // Parent definition
  };

  // Source code
  source_code?: string;
}
```

### 3. ListMethodsTool

**Purpose**: List all methods in a class/file

```typescript
interface ListMethodsInput {
  class_name?: string;        // Filter by class qualified name
  file_path?: string;         // Filter by file path
  visibility?: string[];      // Filter: ["public", "private", "protected"]
  include_inherited?: boolean; // Include inherited methods (default: false)
  limit?: number;             // Max results (default: 50)
}

interface ListMethodsOutput {
  methods: MethodSummary[];
  total_count: number;
}

interface MethodSummary {
  qualified_name: string;
  name: string;
  signature: string;
  return_type: string;
  visibility: string;
  is_static: boolean;
  parameters: Parameter[];
  annotations?: string[];     // @GetMapping, @Override, etc.
}
```

### 4. GetNodeByPathTool

**Purpose**: Get all nodes defined in a specific file

```typescript
interface GetNodeByPathInput {
  file_path: string;          // Relative or absolute path
  node_types?: string[];      // Filter by type
}

interface GetNodeByPathOutput {
  file_path: string;
  language: string;
  nodes: NodeSummary[];
}
```

### 5. FindByImportTool

**Purpose**: Find nodes that match an import pattern

```typescript
interface FindByImportInput {
  import_pattern: string;     // e.g., "com.example.model.*" or "com.example.model.User"
  exact_match?: boolean;      // Default: false (supports wildcards)
}

interface FindByImportOutput {
  nodes: NodeSummary[];
}
```

### 6. GetRelatedNodesTool

**Purpose**: Find nodes related to a given node

```typescript
interface GetRelatedNodesInput {
  qualified_name: string;
  relationship_types?: string[]; // ["CALLS", "USES", "EXTENDS", "IMPLEMENTS"]
  direction?: "outgoing" | "incoming" | "both";
  depth?: number;             // Traversal depth (default: 1, max: 3)
  limit?: number;
}

interface GetRelatedNodesOutput {
  source_node: string;
  relationships: {
    type: string;
    direction: "outgoing" | "incoming";
    target: NodeSummary;
  }[];
}
```

### 7. SearchByAnnotationTool (Java-specific)

**Purpose**: Find nodes by annotation

```typescript
interface SearchByAnnotationInput {
  annotation: string;         // e.g., "@Controller", "@GetMapping", "@Entity"
  node_types?: string[];
}

interface SearchByAnnotationOutput {
  nodes: NodeSummary[];
}
```

---

## AI File Processing Flow

### Phase 1: File Analysis

```mermaid
graph TD
    A[Non-parseable file<br/>e.g., JSP] --> B[LLM Analysis]
    B --> C{Extract References}
    C --> D[Java imports]
    C --> E[EL expressions]
    C --> F[Tag attributes]
    C --> G[URL patterns]
```

### Phase 2: Node Discovery

```mermaid
graph TD
    A[References from Phase 1] --> B[Tool Calls]
    B --> C[search_nodes]
    B --> D[get_node_by_fqn]
    B --> E[find_by_import]
    B --> F[search_by_annotation]
    C & D & E & F --> G[Matched Nodes]
```

### Phase 3: Entity Extraction & Relationship Creation

```mermaid
graph TD
    A[LLM with discovered nodes] --> B[Extract JSP Entities]
    B --> C[JSPPage node]
    B --> D[JSPFragment nodes]
    B --> E[FormBean references]

    C --> F[Create Relationships]
    F --> G[RENDERS_FROM → Controller.method]
    F --> H[USES → Model class]
    F --> I[INCLUDES → Other JSP]
    F --> J[SUBMITS_TO → Controller.method]
```

---

## Example: Complete JSP Processing

### Input JSP File

```jsp
<%@ page import="com.example.model.User" %>
<%@ page import="java.util.List" %>
<%@ taglib prefix="c" uri="http://java.sun.com/jsp/jstl/core" %>

<html>
<head><title>User List</title></head>
<body>
    <h1>Users</h1>
    <table>
        <c:forEach items="${users}" var="user">
            <tr>
                <td>${user.id}</td>
                <td>${user.name}</td>
                <td>${user.email}</td>
                <td>
                    <a href="${pageContext.request.contextPath}/user/edit/${user.id}">Edit</a>
                    <a href="${pageContext.request.contextPath}/user/delete/${user.id}">Delete</a>
                </td>
            </tr>
        </c:forEach>
    </table>
    <a href="${pageContext.request.contextPath}/user/create">Create New User</a>
</body>
</html>
```

### LLM Tool Calls

```json
// Step 1: Find User model
{
  "tool": "find_by_import",
  "input": { "import_pattern": "com.example.model.User" }
}
// Result: User class with fields: id, name, email

// Step 2: Find controller handling /user/* URLs
{
  "tool": "search_by_annotation",
  "input": {
    "annotation": "@RequestMapping",
    "node_types": ["class"]
  }
}
// Result: UserController with @RequestMapping("/user")

// Step 3: Find methods in UserController
{
  "tool": "list_methods",
  "input": { "class_name": "com.example.controller.UserController" }
}
// Result: list(), edit(Long), delete(Long), create(), save(User)

// Step 4: Match URL patterns to methods
{
  "tool": "search_by_annotation",
  "input": { "annotation": "@GetMapping" }
}
// Result: Mapping /user/edit/{id} → edit(), /user/delete/{id} → delete()
```

### LLM Output

```json
{
  "extracted_entity": {
    "type": "JSPPage",
    "name": "UserListPage",
    "file_path": "webapp/WEB-INF/views/user/list.jsp",
    "properties": {
      "title": "User List",
      "view_type": "list_view",
      "model_attributes": ["users"],
      "uses_jstl": true
    }
  },
  "relationships": [
    {
      "type": "RENDERS_FROM",
      "target": "com.example.controller.UserController.list",
      "confidence": 0.95,
      "evidence": "This JSP displays 'users' which is likely returned by list() method"
    },
    {
      "type": "USES",
      "target": "com.example.model.User",
      "confidence": 1.0,
      "evidence": "Explicit import and EL expressions ${user.id}, ${user.name}, ${user.email}"
    },
    {
      "type": "LINKS_TO",
      "target": "com.example.controller.UserController.edit",
      "confidence": 0.9,
      "evidence": "URL pattern /user/edit/${user.id} matches @GetMapping"
    },
    {
      "type": "LINKS_TO",
      "target": "com.example.controller.UserController.delete",
      "confidence": 0.9,
      "evidence": "URL pattern /user/delete/${user.id}"
    },
    {
      "type": "LINKS_TO",
      "target": "com.example.controller.UserController.create",
      "confidence": 0.85,
      "evidence": "URL pattern /user/create"
    }
  ]
}
```

---

## New Relationship Types for Views

| Relationship | From | To | Description |
|--------------|------|-----|-------------|
| RENDERS_FROM | JSPPage | Controller.method | View renders data from controller |
| LINKS_TO | JSPPage | Controller.method | View has link/form to endpoint |
| SUBMITS_TO | JSPPage | Controller.method | Form submits to endpoint |
| INCLUDES | JSPPage | JSPFragment | JSP includes another JSP |
| USES | JSPPage | Model/Entity | View uses model class |
| BINDS_TO | JSPPage | FormBean | View binds to form backing object |

---

## Implementation Tasks

### Backend Tasks

| ID | Task | Priority | Dependencies |
|----|------|----------|--------------|
| P5-061 | Node Discovery Tools Specification | CRITICAL | P5-054 |
| P5-062 | SearchNodesTool implementation | CRITICAL | P5-061, P2-018 |
| P5-063 | GetNodeByFQNTool implementation | CRITICAL | P5-061 |
| P5-064 | ListMethodsTool implementation | HIGH | P5-061 |
| P5-065 | GetNodeByPathTool implementation | HIGH | P5-061 |
| P5-066 | FindByImportTool implementation | CRITICAL | P5-061 |
| P5-067 | GetRelatedNodesTool implementation | HIGH | P5-061 |
| P5-068 | SearchByAnnotationTool (Java) | MEDIUM | P5-061 |
| P5-069 | AI File Processor service | CRITICAL | P5-062-068 |
| P5-070 | Non-parseable file enrichment flow | CRITICAL | P5-069, P5-060 |
| P5-071 | Cross-language relationship creation | CRITICAL | P5-070 |

### File Types to Support

| File Type | Language Context | Entities to Extract |
|-----------|------------------|---------------------|
| .jsp | Java | JSPPage, JSPFragment, FormBean refs |
| .html (Angular) | TypeScript | Template, Component binding |
| .vue | TypeScript/JS | VueComponent, Template, Script |
| .xml (Spring) | Java | BeanDefinition, Config |
| .yaml (Spring) | Java | ConfigProperties |
| .graphql | Any | Query, Mutation, Type |
| .sql | Any | Table, View, StoredProc |
| .proto | Any | Message, Service, RPC |

---

## Configuration

### Project-level Settings

```yaml
# In project config or agent.md
ai_file_processing:
  enabled: true
  file_patterns:
    - pattern: "*.jsp"
      entity_type: "JSPPage"
      context_language: "java"
      extract_imports: true
      match_url_patterns: true

    - pattern: "*.component.html"
      entity_type: "AngularTemplate"
      context_language: "typescript"
      companion_file: "{basename}.component.ts"

    - pattern: "*.vue"
      entity_type: "VueComponent"
      context_language: "typescript"
      extract_script: true
      extract_template: true

  relationship_inference:
    enabled: true
    confidence_threshold: 0.7
    require_evidence: true
```

---

## API Endpoints

### Tool Execution Endpoint

```
POST /api/projects/{id}/tools/execute
```

```json
{
  "tool": "search_nodes",
  "input": {
    "query": "UserController",
    "node_types": ["class"],
    "limit": 10
  }
}
```

### Batch Tool Execution (for enrichment)

```
POST /api/projects/{id}/tools/batch
```

```json
{
  "calls": [
    { "tool": "find_by_import", "input": { "import_pattern": "com.example.model.User" } },
    { "tool": "list_methods", "input": { "class_name": "com.example.controller.UserController" } }
  ]
}
```

---

## Performance Considerations

1. **Caching**: Cache tool results during enrichment batch
2. **Indexing**: Create FTS index on node names, FQNs
3. **Batching**: Allow batch tool calls to reduce round trips
4. **Timeout**: 5s timeout per tool call, 30s for batch
5. **Rate limiting**: Max 100 tool calls per enrichment session

---

## Security Considerations

1. **Scope limitation**: Tools only access nodes within the same project
2. **No code execution**: Tools are read-only
3. **Sanitization**: Validate all input patterns
4. **Audit logging**: Log all tool calls for debugging
