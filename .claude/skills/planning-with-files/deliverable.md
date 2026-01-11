# Deliverable: YAML Rules Management Feature

## Database Schema

### Migration: `xxx_create_project_rules_table.sql`

```sql
CREATE TABLE IF NOT EXISTS project_rules (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,

    -- Rule identification
    rule_name VARCHAR(100) NOT NULL,
    rule_id VARCHAR(100) NOT NULL,        -- Must match YAML id field
    description VARCHAR(500),

    -- Language and type
    language VARCHAR(30) NOT NULL,        -- python, javascript, java, etc.
    rule_type VARCHAR(50) NOT NULL,       -- definitions, calls, imports, custom_*

    -- Rule content
    yaml_content TEXT NOT NULL,

    -- Status
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    priority INT NOT NULL DEFAULT 0,
    overrides_builtin BOOLEAN NOT NULL DEFAULT FALSE,

    -- Metadata
    created_by CHAR(36),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    UNIQUE KEY uk_project_rule (project_id, language, rule_id),
    INDEX idx_project_rules_project (project_id),
    INDEX idx_project_rules_language (project_id, language)
);
```

---

## Backend Models: `project_rule.rs`

```rust
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;

// ============================================================================
// DATABASE ROW MODEL
// ============================================================================

#[derive(Debug, Clone, FromRow)]
pub struct ProjectRuleRow {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub rule_id: String,
    pub description: Option<String>,
    pub language: String,
    pub rule_type: String,
    pub yaml_content: String,
    pub is_enabled: bool,
    pub priority: i32,
    pub overrides_builtin: bool,
    pub created_by: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

// ============================================================================
// API RESPONSE MODELS
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRuleResponse {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub rule_id: String,
    pub description: Option<String>,
    pub language: String,
    pub rule_type: String,
    pub yaml_content: String,
    pub is_enabled: bool,
    pub priority: i32,
    pub overrides_builtin: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GroupedRulesResponse {
    pub languages: HashMap<String, LanguageRules>,
    pub total_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct LanguageRules {
    pub definitions: Vec<ProjectRuleResponse>,
    pub calls: Vec<ProjectRuleResponse>,
    pub imports: Vec<ProjectRuleResponse>,
    pub custom: Vec<ProjectRuleResponse>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuiltinRuleInfo {
    pub id: String,
    pub language: String,
    pub rule_type: String,
    pub yaml_content: String,
    pub capture_variables: Vec<String>,
}

// ============================================================================
// REQUEST MODELS
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CreateProjectRuleRequest {
    pub rule_name: String,
    pub language: String,
    pub rule_type: String,
    pub yaml_content: String,
    pub description: Option<String>,
    pub is_enabled: Option<bool>,
    pub priority: Option<i32>,
    pub overrides_builtin: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectRuleRequest {
    pub rule_name: Option<String>,
    pub yaml_content: Option<String>,
    pub description: Option<String>,
    pub is_enabled: Option<bool>,
    pub priority: Option<i32>,
    pub overrides_builtin: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct TestRuleRequest {
    pub yaml_content: String,
    pub language: String,
    pub sample_code: String,
}

#[derive(Debug, Serialize)]
pub struct TestRuleResponse {
    pub success: bool,
    pub matches: Vec<RuleTestMatch>,
    pub match_count: usize,
    pub parse_time_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RuleTestMatch {
    pub line: usize,
    pub column: usize,
    pub matched_text: String,
    pub captures: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct ListRulesQuery {
    pub language: Option<String>,
    pub rule_type: Option<String>,
    pub is_enabled: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ImportResult {
    pub imported: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}
```

---

## Backend Service: `project_rule_service.rs`

```rust
use sqlx::MySqlPool;
use uuid::Uuid;
use crate::error::AppError;
use crate::models::project_rule::*;
use crate::parsers::rules::{RuleManager, RuleLoader};

#[derive(Clone)]
pub struct ProjectRuleService {
    db_pool: MySqlPool,
}

impl ProjectRuleService {
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    // ========================================================================
    // CRUD OPERATIONS
    // ========================================================================

    pub async fn list_rules(
        &self,
        project_id: &str,
        query: ListRulesQuery,
    ) -> Result<Vec<ProjectRuleResponse>, AppError> {
        // Build dynamic query based on filters
        // SELECT * FROM project_rules WHERE project_id = ? ...
    }

    pub async fn list_grouped_rules(
        &self,
        project_id: &str,
    ) -> Result<GroupedRulesResponse, AppError> {
        // Group by language and rule_type
    }

    pub async fn get_rule(
        &self,
        project_id: &str,
        rule_id: &str,
    ) -> Result<ProjectRuleResponse, AppError> {
        // SELECT * FROM project_rules WHERE project_id = ? AND id = ?
    }

    pub async fn create_rule(
        &self,
        project_id: &str,
        user_id: &str,
        request: CreateProjectRuleRequest,
    ) -> Result<ProjectRuleResponse, AppError> {
        // 1. Validate YAML structure
        // 2. Extract rule_id from YAML
        // 3. INSERT INTO project_rules
    }

    pub async fn update_rule(
        &self,
        project_id: &str,
        rule_id: &str,
        request: UpdateProjectRuleRequest,
    ) -> Result<ProjectRuleResponse, AppError> {
        // 1. Validate if yaml_content changed
        // 2. UPDATE project_rules SET ... WHERE id = ?
    }

    pub async fn delete_rule(
        &self,
        project_id: &str,
        rule_id: &str,
    ) -> Result<(), AppError> {
        // DELETE FROM project_rules WHERE project_id = ? AND id = ?
    }

    pub async fn toggle_rule(
        &self,
        project_id: &str,
        rule_id: &str,
        enabled: bool,
    ) -> Result<ProjectRuleResponse, AppError> {
        // UPDATE project_rules SET is_enabled = ? WHERE id = ?
    }

    // ========================================================================
    // TESTING & VALIDATION
    // ========================================================================

    pub async fn test_rule(
        &self,
        request: TestRuleRequest,
    ) -> Result<TestRuleResponse, AppError> {
        let start = std::time::Instant::now();

        // 1. Parse YAML to validate structure
        // 2. Use RuleManager to scan sample_code
        // 3. Convert matches to RuleTestMatch

        let elapsed = start.elapsed().as_millis() as u64;
        // Return TestRuleResponse
    }

    pub async fn validate_yaml(
        &self,
        yaml_content: &str,
        language: &str,
    ) -> Result<ValidationResult, AppError> {
        // 1. Parse YAML syntax
        // 2. Validate required fields (id, language, rule)
        // 3. Validate language matches
        // 4. Check rule structure
    }

    // ========================================================================
    // IMPORT/EXPORT
    // ========================================================================

    pub async fn import_rules(
        &self,
        project_id: &str,
        user_id: &str,
        yaml_content: &str,
    ) -> Result<ImportResult, AppError> {
        // 1. Split by --- document separator
        // 2. Parse each document
        // 3. Create rules, track imported/skipped/errors
    }

    pub async fn export_rules(
        &self,
        project_id: &str,
        language: Option<&str>,
    ) -> Result<String, AppError> {
        // 1. Query rules
        // 2. Join with --- separator
        // 3. Return YAML string
    }

    // ========================================================================
    // BUILTIN RULES
    // ========================================================================

    pub async fn list_builtin_rules(
        &self,
        language: Option<&str>,
    ) -> Result<Vec<BuiltinRuleInfo>, AppError> {
        // Use RuleLoader to load builtin rules
        // Extract capture variables from patterns
    }

    // ========================================================================
    // HELPERS
    // ========================================================================

    fn extract_rule_id_from_yaml(&self, yaml_content: &str) -> Result<String, AppError> {
        // Parse YAML and extract id field
    }

    fn validate_yaml_structure(&self, yaml_content: &str, language: &str) -> Result<(), AppError> {
        // Validate required fields and structure
    }
}
```

---

## Backend API: `project_rules.rs`

```rust
use actix_web::{web, HttpResponse, Result};
use crate::error::AppError;
use crate::models::project_rule::*;
use crate::services::{ProjectRuleService, ProjectService};

// ============================================================================
// HANDLERS
// ============================================================================

pub async fn list_rules(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<ListRulesQuery>,
) -> Result<HttpResponse, AppError> {
    let project_id = path.into_inner();
    let _ = project_service.get_project(&user_id, &project_id).await?;

    let rules = rule_service.list_rules(&project_id, query.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rules": rules,
        "total": rules.len()
    })))
}

pub async fn create_rule(...) -> Result<HttpResponse, AppError> { ... }
pub async fn get_rule(...) -> Result<HttpResponse, AppError> { ... }
pub async fn update_rule(...) -> Result<HttpResponse, AppError> { ... }
pub async fn delete_rule(...) -> Result<HttpResponse, AppError> { ... }
pub async fn toggle_rule(...) -> Result<HttpResponse, AppError> { ... }
pub async fn test_rule(...) -> Result<HttpResponse, AppError> { ... }
pub async fn validate_yaml(...) -> Result<HttpResponse, AppError> { ... }
pub async fn import_rules(...) -> Result<HttpResponse, AppError> { ... }
pub async fn export_rules(...) -> Result<HttpResponse, AppError> { ... }
pub async fn list_builtin_rules(...) -> Result<HttpResponse, AppError> { ... }
pub async fn get_builtin_rule(...) -> Result<HttpResponse, AppError> { ... }

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{project_id}/rules")
            .route("", web::get().to(list_rules))
            .route("", web::post().to(create_rule))
            .route("/test", web::post().to(test_rule))
            .route("/validate", web::post().to(validate_yaml))
            .route("/import", web::post().to(import_rules))
            .route("/export", web::get().to(export_rules))
            .route("/{rule_id}", web::get().to(get_rule))
            .route("/{rule_id}", web::put().to(update_rule))
            .route("/{rule_id}", web::delete().to(delete_rule))
            .route("/{rule_id}/toggle", web::patch().to(toggle_rule))
    );

    cfg.service(
        web::scope("/rules/builtin")
            .route("", web::get().to(list_builtin_rules))
            .route("/{language}/{rule_type}", web::get().to(get_builtin_rule))
    );
}
```

---

## RuleLoader Integration

### Additions to `loader.rs`

```rust
impl RuleLoader {
    /// Load project rules from database records
    pub fn load_project_rules(
        &self,
        project_id: &str,
        rules: Vec<ProjectRuleRow>,
        language: Language,
    ) -> RuleResult<Vec<LoadedRule>> {
        let lang_name = language_to_string(language);
        let mut loaded_rules = Vec::new();

        for rule in rules {
            if rule.language.eq_ignore_ascii_case(&lang_name) && rule.is_enabled {
                loaded_rules.push(LoadedRule::new(
                    rule.rule_id,
                    rule.language,
                    rule.yaml_content,
                    RuleSource::Project(project_id.to_string()),
                ));
            }
        }

        if self.config.validate_on_load && !loaded_rules.is_empty() {
            self.validate_rules(&loaded_rules)?;
        }

        Ok(loaded_rules)
    }

    /// Merge rules with priority: Project > User > Builtin
    pub fn merge_with_project_rules(
        &self,
        builtin: Vec<LoadedRule>,
        user: Vec<LoadedRule>,
        project: Vec<LoadedRule>,
    ) -> Vec<LoadedRule> {
        use std::collections::HashMap;

        let mut result: HashMap<String, LoadedRule> = HashMap::new();

        // Builtin first (lowest priority)
        for rule in builtin {
            result.insert(rule.id.clone(), rule);
        }

        // User overrides builtin
        for rule in user {
            result.insert(rule.id.clone(), rule);
        }

        // Project overrides all
        for rule in project {
            result.insert(rule.id.clone(), rule);
        }

        result.into_values().collect()
    }

    /// Clear cache for project
    pub fn clear_project_cache(&mut self, project_id: &str) {
        self.cache.clear();
    }
}
```

---

## API Examples

### Create Rule
```http
POST /api/projects/{id}/rules
Content-Type: application/json

{
  "rule_name": "Custom Decorator Matcher",
  "language": "python",
  "rule_type": "definitions",
  "yaml_content": "id: python-custom-decorators\nlanguage: python\n\nrule:\n  kind: decorated_definition\n  has:\n    kind: decorator\n    pattern: $DECORATOR_NAME",
  "description": "Match all decorated functions",
  "is_enabled": true,
  "priority": 100
}
```

### Test Rule
```http
POST /api/projects/{id}/rules/test
Content-Type: application/json

{
  "yaml_content": "id: test-rule\nlanguage: python\n\nrule:\n  kind: class_definition\n  has:\n    field: name\n    pattern: $CLASS_NAME",
  "language": "python",
  "sample_code": "class MyClass:\n    pass\n\nclass AnotherClass:\n    pass"
}

Response:
{
  "success": true,
  "matches": [
    {
      "line": 1,
      "column": 0,
      "matched_text": "class MyClass:\n    pass",
      "captures": { "CLASS_NAME": "MyClass" }
    },
    {
      "line": 4,
      "column": 0,
      "matched_text": "class AnotherClass:\n    pass",
      "captures": { "CLASS_NAME": "AnotherClass" }
    }
  ],
  "match_count": 2,
  "parse_time_ms": 12
}
```

### List Builtin Rules
```http
GET /api/rules/builtin?language=python

Response:
{
  "rules": [
    {
      "id": "python-definitions",
      "language": "python",
      "rule_type": "definitions",
      "yaml_content": "...",
      "capture_variables": ["CLASS_NAME", "FUNCTION_NAME", "METHOD_NAME"]
    }
  ]
}
```
