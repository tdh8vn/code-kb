# Notes: YAML Rules Management

## Research Findings

### 1. Current YAML Rules System

**Location**: `backend/rules/{language}/*.yaml`

**Supported Languages (15)**:
Python, JavaScript, TypeScript, Java, Kotlin, Rust, Go, C++, C, C#, Ruby, PHP, Swift, Scala, Bash

**Rule File Types**:
- `definitions.yaml` - Function/class/method definitions
- `calls.yaml` - Function calls, method invocations
- `imports.yaml` - Import statements

### 2. YAML Rule Schema

```yaml
id: <string>           # Unique identifier (required)
language: <string>     # Target language (required)

rule:                  # Matching rule (required)
  # Combinators
  any: [...]           # OR - matches if ANY child matches
  all: [...]           # AND - matches if ALL children match
  not: {...}           # Negation

  # Basic Matchers
  kind: <string>       # AST node type (e.g., class_definition)
  pattern: <string>    # Code pattern with $VAR metavariables
  regex: <string>      # Regex pattern

  # Structural Matchers
  has:                 # Match if has child
    field: <string>    # AST field name
    kind: <string>
    pattern: <string>
  inside:              # Match if inside parent
    kind: <string>
    stopBy: {...}
```

### 3. Metavariable Syntax

| Syntax | Type | Example |
|--------|------|---------|
| `$NAME` | Single capture | `$CLASS_NAME`, `$FUNCTION_NAME` |
| `$$$NAME` | Multi capture | `$$$ARGS`, `$$$BODY` |

### 4. Key Rust Components

| Component | File | Purpose |
|-----------|------|---------|
| `RuleLoader` | `loader.rs` | Load YAML rules from files/strings |
| `LoadedRule` | `loader.rs` | Rule with metadata |
| `RuleSource` | `loader.rs` | Enum: Builtin, User, Project(String) |
| `RuleManager` | `manager.rs` | Compile and execute rules |
| `RuleBasedExtractor` | `extractor.rs` | High-level extraction |
| `MatchInfoConverter` | `converter.rs` | Convert matches to FunctionDef/ClassDef |

### 5. Existing API Patterns

**From `enrichment_rules.rs`**:
```rust
// Handler signature
pub async fn list_rules(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<ListRulesQuery>,
) -> Result<impl Responder, AppError>

// Route configuration
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{project_id}/enrichment-rules")
            .route("", web::get().to(list_rules))
            .route("", web::post().to(create_rule))
            // ...
    );
}
```

**Response Pattern**:
```rust
Ok(HttpResponse::Ok().json(serde_json::json!({
    "rules": rules,
    "total": rules.len()
})))
```

### 6. Model Pattern

```rust
// Database row
#[derive(Debug, Clone, FromRow)]
pub struct ProjectRuleRow { ... }

// API response
#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectRuleResponse { ... }

// Create request
#[derive(Debug, Deserialize)]
pub struct CreateProjectRuleRequest { ... }
```

## API Design

### Endpoints

| Method | Endpoint | Handler |
|--------|----------|---------|
| GET | `/api/projects/{id}/rules` | `list_rules` |
| GET | `/api/projects/{id}/rules/{rule_id}` | `get_rule` |
| POST | `/api/projects/{id}/rules` | `create_rule` |
| PUT | `/api/projects/{id}/rules/{rule_id}` | `update_rule` |
| DELETE | `/api/projects/{id}/rules/{rule_id}` | `delete_rule` |
| PATCH | `/api/projects/{id}/rules/{rule_id}/toggle` | `toggle_rule` |
| POST | `/api/projects/{id}/rules/test` | `test_rule` |
| POST | `/api/projects/{id}/rules/validate` | `validate_yaml` |
| POST | `/api/projects/{id}/rules/import` | `import_rules` |
| GET | `/api/projects/{id}/rules/export` | `export_rules` |
| GET | `/api/rules/builtin` | `list_builtin_rules` |

## Frontend Design

### Component Structure
```
frontend/src/components/rules/
├── RulesPage.tsx              # 3-panel layout
├── RulesList.tsx              # Left: rules grouped by language
├── RuleCard.tsx               # Rule item with toggle/delete
├── RuleEditor.tsx             # Center: Monaco YAML editor
├── RulePreview.tsx            # Bottom: test panel
├── RuleTestResults.tsx        # Match results display
├── BuiltinRulesBrowser.tsx    # Right: builtin reference
└── ImportExportDialog.tsx     # Import/export modal
```

### RulesPage Layout
```
┌──────────────┬─────────────────────────────┬──────────────┐
│              │                             │              │
│  RulesList   │      RuleEditor (Monaco)    │   Builtin    │
│  (w-80)      │                             │   Browser    │
│              │                             │   (w-80)     │
│              ├─────────────────────────────┤              │
│              │      RulePreview            │              │
│              │  (sample code + results)    │              │
└──────────────┴─────────────────────────────┴──────────────┘
```
