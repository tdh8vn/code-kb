# Data Enrichment Specification

## Overview

**Data Enrichment** là bước xử lý trung gian giữa AST Parsing (Step 1) và Semantic Embedding (Step 3), sử dụng LLM APIs để trích xuất metadata ngữ nghĩa cấp cao cho classes, methods, và modules.

**Position in Pipeline**:
```
Step 1: AST Parsing → Step 2: Data Enrichment → Step 3: Semantic Embedding
```

**Purpose**:
- Làm giàu dữ liệu code với business context và architectural information
- Cải thiện semantic search quality bằng cách thêm domain knowledge
- Tạo documentation tự động với LLM-generated descriptions

---

## System Overview Management

### Project Creation Flow

```rust
pub struct ProjectCreation {
    pub tenant_id: TenantId,
    pub name: String,
    pub repo_path: PathBuf,

    // User-provided context
    pub system_overview: Option<SystemOverview>,
    pub feature_mapping: Option<FeatureMapping>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOverview {
    /// High-level system description
    pub description: String,

    /// Architecture patterns (MVC, microservices, etc.)
    pub architecture: Architecture,

    /// Technology stack
    pub tech_stack: TechStack,

    /// Key business domains
    pub business_domains: Vec<String>,

    /// Critical components and their purposes
    pub critical_components: HashMap<String, String>,

    /// Important constraints and conventions
    pub conventions: Vec<String>,

    /// Known issues or technical debt
    pub known_issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Architecture {
    pub style: ArchitectureStyle,  // MVC, Microservices, Layered, Hexagonal, etc.
    pub layers: Vec<Layer>,
    pub patterns: Vec<String>,     // Repository, Factory, Singleton, etc.
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArchitectureStyle {
    MVC,
    MVVM,
    Microservices,
    Layered,
    Hexagonal,
    EventDriven,
    CQRS,
    Clean,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,              // "Presentation", "Business Logic", "Data Access", etc.
    pub description: String,
    pub typical_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechStack {
    pub languages: Vec<String>,
    pub frameworks: Vec<Framework>,
    pub databases: Vec<String>,
    pub external_services: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Framework {
    pub name: String,
    pub version: Option<String>,
    pub purpose: String,           // "Web framework", "ORM", "Testing", etc.
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureMapping {
    /// List of business features/modules
    pub features: Vec<Feature>,

    /// Feature-to-package mappings (can be auto-detected)
    pub package_mappings: HashMap<String, String>,  // package_path -> feature_code
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub code: String,              // "USER_AUTH", "PAYMENT", "INVENTORY", etc.
    pub name: String,              // "User Authentication", "Payment Processing", etc.
    pub description: String,
    pub business_criticality: Criticality,
    pub owner_team: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Criticality {
    Critical,      // Core business functionality
    High,          // Important but not critical
    Medium,        // Standard features
    Low,           // Nice-to-have
}
```

### LLM-Assisted System Overview Extraction

**Optional step when user doesn't provide system overview:**

```rust
pub struct SystemOverviewExtractor {
    llm_client: Arc<dyn LLMProvider>,
    config: ExtractionConfig,
}

impl SystemOverviewExtractor {
    /// Extract system overview from codebase structure
    pub async fn extract_from_codebase(
        &self,
        tenant_id: &TenantId,
        repo_path: &Path,
    ) -> Result<SystemOverview> {
        // 1. Analyze project structure
        let structure = self.analyze_structure(repo_path).await?;

        // 2. Read key files (README, package.json, pom.xml, etc.)
        let key_docs = self.read_key_documents(repo_path).await?;

        // 3. Sample representative code files
        let code_samples = self.sample_code_files(repo_path, 10).await?;

        // 4. Build LLM prompt
        let prompt = self.build_extraction_prompt(&structure, &key_docs, &code_samples);

        // 5. Call LLM API
        let response = self.llm_client
            .generate(&prompt, GenerationConfig {
                model: "gpt-4o",  // or Claude Sonnet
                temperature: 0.1,  // Low temp for factual extraction
                max_tokens: 4000,
                response_format: ResponseFormat::Json,
            })
            .await?;

        // 6. Parse structured response
        let overview: SystemOverview = serde_json::from_str(&response.content)?;

        Ok(overview)
    }

    fn build_extraction_prompt(
        &self,
        structure: &ProjectStructure,
        docs: &KeyDocuments,
        samples: &[CodeSample],
    ) -> String {
        format!(
            r#"You are a senior software architect analyzing a codebase.

# Project Structure
{}

# Documentation
{}

# Code Samples
{}

# Task
Extract the following information in JSON format:

1. **description**: High-level system description (2-3 sentences)
2. **architecture**:
   - style: Detected architecture style (MVC, Microservices, etc.)
   - layers: List of architectural layers with descriptions
   - patterns: Design patterns used
3. **tech_stack**:
   - languages: Programming languages
   - frameworks: Frameworks with versions and purposes
   - databases: Database systems
   - external_services: Third-party services/APIs
4. **business_domains**: Key business domains (e.g., "E-commerce", "User Management")
5. **critical_components**: Map of critical components and their purposes
6. **conventions**: Code conventions and standards
7. **known_issues**: Observable technical debt or issues

Return ONLY valid JSON matching the SystemOverview schema."#,
            structure.summary(),
            docs.summary(),
            samples.iter().map(|s| s.summary()).collect::<Vec<_>>().join("\n")
        )
    }
}

#[derive(Debug, Clone)]
pub struct ExtractionConfig {
    pub llm_provider: String,      // "openai", "anthropic", "google"
    pub model: String,              // "gpt-4o", "claude-sonnet-4", etc.
    pub max_code_samples: usize,
    pub timeout_seconds: u64,
}
```

---

## Project System Prompt (Claude.MD-style)

### Overview

Mỗi project có thể định nghĩa một **Project System Prompt** - một hướng dẫn dạng Claude.MD để cung cấp context cho LLM khi phân tích code. System Prompt này được sử dụng trong tất cả các enrichment prompts.

### Hybrid Approach

System Prompt có thể được tạo theo 3 cách:

| Method | Description | Cost | Quality |
|--------|-------------|------|---------|
| **Template** | User chọn template phù hợp và điền thông tin | Free | Medium |
| **LLM-Assisted** | LLM scan codebase và generate initial prompt | ~$0.05-0.10 | High |
| **Manual** | User tự viết hoàn toàn | Free | Depends on user |

**Recommended Flow**: Template → (Optional) LLM Enhancement → Manual Edit

### Data Structure

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSystemPrompt {
    /// Project identification
    pub project_id: Uuid,

    /// Current active version
    pub version: String,

    /// The actual system prompt content (Markdown format)
    pub content: String,

    /// Metadata about prompt generation
    pub metadata: PromptMetadata,

    /// Whether this is the active prompt for enrichment
    pub is_active: bool,

    /// Timestamps
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptMetadata {
    /// How was this prompt created
    pub creation_method: PromptCreationMethod,

    /// Template used (if any)
    pub template_id: Option<String>,

    /// LLM model used for generation (if any)
    pub generated_by_model: Option<String>,

    /// User who last edited
    pub last_edited_by: Option<String>,

    /// Hash of codebase when prompt was generated (for staleness detection)
    pub codebase_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PromptCreationMethod {
    Template,       // Created from template
    LLMGenerated,   // Generated by LLM
    Manual,         // Manually written
    Hybrid,         // Template + LLM + Manual edits
}
```

### System Prompt Template

Default template structure (Markdown format):

```markdown
# Project: {{project_name}}

## System Description
{{description}}

## Architecture
- **Style**: {{architecture_style}}
- **Layers**: {{layers_description}}
- **Key Patterns**: {{design_patterns}}

## Technology Stack
- **Languages**: {{languages}}
- **Frameworks**: {{frameworks_with_purposes}}
- **Databases**: {{databases}}
- **External Services**: {{external_services}}

## Business Features
{{#each features}}
### {{this.code}}: {{this.name}}
{{this.description}}
- **Criticality**: {{this.criticality}}
- **Package Patterns**: {{this.package_patterns}}
{{/each}}

## Code Conventions
{{#each conventions}}
- {{this}}
{{/each}}

## Special Instructions for Code Analysis
{{custom_instructions}}

## Known Issues / Technical Debt
{{#each known_issues}}
- {{this}}
{{/each}}
```

### LLM-Assisted Generation

```rust
pub struct SystemPromptGenerator {
    llm_client: Arc<dyn LLMProvider>,
}

impl SystemPromptGenerator {
    /// Generate system prompt from codebase analysis
    pub async fn generate(
        &self,
        project_id: &Uuid,
        repo_path: &Path,
        base_template: Option<&str>,
    ) -> Result<ProjectSystemPrompt> {
        // 1. Read key files
        let readme = self.read_file_if_exists(repo_path.join("README.md")).await;
        let package_json = self.read_file_if_exists(repo_path.join("package.json")).await;
        let cargo_toml = self.read_file_if_exists(repo_path.join("Cargo.toml")).await;
        let pom_xml = self.read_file_if_exists(repo_path.join("pom.xml")).await;
        let requirements = self.read_file_if_exists(repo_path.join("requirements.txt")).await;

        // 2. Analyze directory structure
        let structure = self.analyze_directory_structure(repo_path).await?;

        // 3. Sample code files (max 5)
        let code_samples = self.sample_code_files(repo_path, 5).await?;

        // 4. Build generation prompt
        let prompt = format!(
            r#"You are creating a Claude.MD-style project system prompt for code analysis.

# Project Files
README:
{}

Package Config:
{}

Directory Structure:
{}

Code Samples:
{}

# Task
Generate a comprehensive project system prompt in Markdown format. Include:
1. Project description (2-3 sentences)
2. Architecture style and layers
3. Technology stack with versions
4. Business features/modules (if identifiable)
5. Code conventions (from observed patterns)
6. Special instructions for analyzing this codebase

Output the prompt content directly (no JSON wrapper).
"#,
            readme.unwrap_or_default(),
            package_json.or(cargo_toml).or(pom_xml).or(requirements).unwrap_or_default(),
            structure,
            code_samples.join("\n---\n")
        );

        // 5. Call LLM
        let response = self.llm_client
            .generate(&prompt, GenerationConfig {
                model: "gemini-2.0-flash",
                temperature: 0.3,
                max_tokens: 4000,
            })
            .await?;

        // 6. Create ProjectSystemPrompt
        Ok(ProjectSystemPrompt {
            project_id: *project_id,
            version: "1.0".to_string(),
            content: response.content,
            metadata: PromptMetadata {
                creation_method: PromptCreationMethod::LLMGenerated,
                template_id: None,
                generated_by_model: Some("gemini-2.0-flash".to_string()),
                last_edited_by: None,
                codebase_hash: Some(self.compute_codebase_hash(repo_path)?),
            },
            is_active: true,
            created_at: chrono::Utc::now().timestamp(),
            updated_at: chrono::Utc::now().timestamp(),
        })
    }
}
```

### MySQL Schema

```sql
CREATE TABLE project_system_prompts (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    version VARCHAR(20) NOT NULL DEFAULT '1.0',
    content TEXT NOT NULL,
    creation_method ENUM('Template', 'LLMGenerated', 'Manual', 'Hybrid') NOT NULL,
    template_id VARCHAR(100),
    generated_by_model VARCHAR(100),
    last_edited_by CHAR(36),
    codebase_hash VARCHAR(64),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    FOREIGN KEY (last_edited_by) REFERENCES users(id) ON DELETE SET NULL,
    INDEX idx_project_active (project_id, is_active)
);
```

### API Endpoints

```
GET    /api/projects/{id}/system-prompt           # Get active system prompt
PUT    /api/projects/{id}/system-prompt           # Update system prompt
POST   /api/projects/{id}/system-prompt/generate  # Generate with LLM
GET    /api/projects/{id}/system-prompt/templates # List available templates
POST   /api/projects/{id}/system-prompt/from-template  # Create from template
GET    /api/projects/{id}/system-prompt/history   # Get version history
```

### Using System Prompt in Enrichment

System Prompt được inject vào đầu mỗi enrichment prompt:

```rust
impl EnrichmentPipeline {
    fn build_enrichment_prompt(
        &self,
        entity: &CodeEntity,
        system_prompt: &ProjectSystemPrompt,
        features: &[Feature],
    ) -> String {
        format!(
            r#"# Project Context
{}

# Available Features (MUST assign from this list)
{}

# Entity to Analyze
Type: {}
Name: {}
File: {}

```{}
{}
```

# Task
Analyze this {} and extract the following..."#,
            system_prompt.content,
            features.iter()
                .map(|f| format!("- **{}**: {} ({})", f.code, f.name, f.criticality))
                .collect::<Vec<_>>()
                .join("\n"),
            entity.entity_type(),
            entity.qualified_name(),
            entity.file_path(),
            entity.language(),
            entity.source_code(),
            entity.entity_type()
        )
    }
}
```

### Staleness Detection

Khi codebase thay đổi đáng kể, system prompt có thể cần update:

```rust
impl ProjectSystemPrompt {
    /// Check if prompt might be stale
    pub fn is_potentially_stale(&self, current_codebase_hash: &str) -> bool {
        match &self.metadata.codebase_hash {
            Some(hash) => hash != current_codebase_hash,
            None => false, // Manual prompts don't have hash
        }
    }

    /// Suggest refresh if:
    /// - Codebase changed significantly (>20% files)
    /// - New features/packages detected
    /// - Tech stack changed
    pub async fn suggest_refresh_reason(
        &self,
        repo_path: &Path,
    ) -> Option<String> {
        // Implementation checks for major changes
        None
    }
}
```

---

## Data Enrichment Process (Step 2)

### Enrichment Pipeline

```rust
pub struct EnrichmentPipeline {
    llm_client: Arc<dyn LLMProvider>,
    system_overview: Arc<SystemOverview>,
    feature_mapping: Arc<FeatureMapping>,
    config: EnrichmentConfig,
}

#[derive(Debug, Clone)]
pub struct EnrichmentConfig {
    /// Batch size for LLM requests
    pub batch_size: usize,

    /// Concurrent LLM requests
    pub concurrency: usize,

    /// LLM provider settings
    pub llm_provider: String,
    pub llm_model: String,
    pub temperature: f32,
    pub max_tokens: usize,

    /// Entity types to enrich
    pub enrich_classes: bool,
    pub enrich_methods: bool,
    pub enrich_modules: bool,

    /// Cache settings
    pub cache_enabled: bool,
    pub cache_ttl_hours: u64,
}

impl EnrichmentPipeline {
    /// Main enrichment entry point
    pub async fn enrich_codebase(
        &self,
        tenant_id: &TenantId,
        entities: Vec<CodeEntity>,
    ) -> Result<Vec<EnrichedEntity>> {
        let mut enriched = Vec::new();

        // Group entities by type for batch processing
        let classes: Vec<_> = entities.iter()
            .filter(|e| matches!(e, CodeEntity::Class(_)))
            .collect();

        let methods: Vec<_> = entities.iter()
            .filter(|e| matches!(e, CodeEntity::Method(_) | CodeEntity::Function(_)))
            .collect();

        let modules: Vec<_> = entities.iter()
            .filter(|e| matches!(e, CodeEntity::Module(_)))
            .collect();

        // Process in parallel batches
        if self.config.enrich_classes {
            let class_enrichments = self.enrich_classes_batch(&classes).await?;
            enriched.extend(class_enrichments);
        }

        if self.config.enrich_methods {
            let method_enrichments = self.enrich_methods_batch(&methods).await?;
            enriched.extend(method_enrichments);
        }

        if self.config.enrich_modules {
            let module_enrichments = self.enrich_modules_batch(&modules).await?;
            enriched.extend(module_enrichments);
        }

        Ok(enriched)
    }
}
```

---

## Class Enrichment

### Extraction Viewpoints for Classes

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassEnrichment {
    pub node_id: NodeId,
    pub qualified_name: String,

    // === Business Context ===
    /// Which feature this class belongs to
    pub feature_code: Option<String>,           // "USER_AUTH", "PAYMENT", etc.
    pub feature_name: Option<String>,           // "User Authentication"

    /// Business purpose
    pub business_purpose: String,               // "Manages user authentication and session"
    pub business_responsibilities: Vec<String>, // ["Validate credentials", "Generate tokens"]

    // === Architecture Context ===
    /// Which layer in the architecture
    pub layer: ArchitectureLayer,               // Presentation, Business, Data, etc.
    pub layer_responsibility: String,           // "Handles HTTP requests for user endpoints"

    /// Design patterns used
    pub design_patterns: Vec<DesignPattern>,    // [Singleton, Factory, Repository]

    /// Architectural role
    pub architectural_role: ArchitecturalRole,  // Controller, Service, Repository, etc.

    // === Technical Context ===
    /// Main responsibilities
    pub technical_purpose: String,              // "REST controller for user management"
    pub responsibilities: Vec<String>,          // ["Handle user CRUD", "Validate requests"]

    /// Class category
    pub category: ClassCategory,                // Entity, Service, Controller, etc.

    /// Dependencies and collaborations
    pub key_dependencies: Vec<String>,          // ["UserRepository", "AuthService"]
    pub collaborators: Vec<String>,             // ["EmailService", "AuditLogger"]

    /// State management
    pub is_stateful: bool,
    pub state_description: Option<String>,      // "Maintains user session state"

    // === Complexity & Quality ===
    /// Complexity indicators
    pub complexity_level: ComplexityLevel,      // Low, Medium, High, VeryHigh
    pub complexity_reasons: Vec<String>,        // ["Complex state machine", "Many dependencies"]

    /// Code smells detected by LLM
    pub code_smells: Vec<CodeSmell>,

    /// Suggested improvements
    pub improvement_suggestions: Vec<String>,

    // === Domain Context ===
    /// Domain concepts this class represents
    pub domain_concepts: Vec<String>,           // ["User", "Authentication", "Session"]
    pub domain_events: Vec<String>,             // ["UserLoggedIn", "TokenExpired"]

    /// Business rules enforced
    pub business_rules: Vec<String>,            // ["Password must be >= 8 chars"]

    // === Testing & Documentation ===
    /// Test coverage status (from LLM analysis)
    pub test_coverage_status: TestCoverageStatus,
    pub missing_test_scenarios: Vec<String>,

    /// Generated documentation
    pub summary: String,                        // 1-2 sentence summary
    pub detailed_description: String,           // Comprehensive description
    pub usage_examples: Vec<String>,            // How to use this class

    /// Related documentation
    pub related_docs: Vec<String>,              // Links to wiki, ADRs, etc.

    // === Security & Performance ===
    /// Security considerations
    pub security_concerns: Vec<String>,         // ["Handles sensitive credentials"]
    pub security_best_practices: Vec<String>,   // ["Use password hashing"]

    /// Performance considerations
    pub performance_notes: Vec<String>,         // ["Database-heavy operations"]
    pub scalability_concerns: Vec<String>,

    // === Metadata ===
    pub confidence_score: f32,                  // 0.0-1.0 LLM confidence
    pub enriched_at: i64,                       // Unix timestamp
    pub llm_model_used: String,                 // "gpt-4o", "claude-sonnet-4"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArchitectureLayer {
    Presentation,      // UI, Controllers, Views
    Application,       // Application services, Use cases
    Business,          // Domain logic, Business rules
    DataAccess,        // Repositories, DAOs
    Infrastructure,    // External integrations, utilities
    CrossCutting,      // Logging, security, caching
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArchitecturalRole {
    Controller,        // HTTP/API controllers
    Service,           // Business services
    Repository,        // Data access
    Entity,            // Domain entities
    ValueObject,       // Immutable value objects
    Factory,           // Object creation
    Strategy,          // Strategy pattern
    Adapter,           // Adapter pattern
    Facade,            // Facade pattern
    Proxy,             // Proxy pattern
    Decorator,         // Decorator pattern
    Observer,          // Observer pattern
    Command,           // Command pattern
    Utility,           // Utility/Helper classes
    Configuration,     // Config classes
    Middleware,        // Request/response middleware
    EventHandler,      // Event handlers
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClassCategory {
    Entity,            // JPA Entity, Data model
    Service,           // Business service
    Controller,        // Web controller
    Repository,        // Data repository
    DTO,               // Data Transfer Object
    ViewModel,         // View model
    Mapper,            // Object mapper
    Validator,         // Validation logic
    Factory,           // Factory class
    Builder,           // Builder pattern
    Configuration,     // Spring Config, etc.
    Utility,           // Helper/Util class
    Exception,         // Custom exception
    Test,              // Test class
    Interface,         // Pure interface
    Abstract,          // Abstract base class
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComplexityLevel {
    Low,               // < 10 methods, simple logic
    Medium,            // 10-30 methods, moderate complexity
    High,              // 30-50 methods, complex logic
    VeryHigh,          // > 50 methods or very complex logic
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSmell {
    pub smell_type: CodeSmellType,
    pub description: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CodeSmellType {
    GodClass,          // Too many responsibilities
    DataClass,         // Only getters/setters
    FeatureEnvy,       // Uses another class's data too much
    LongMethod,        // Method too long
    LongParameterList, // Too many parameters
    DuplicateCode,     // Code duplication
    DeadCode,          // Unused code
    SpeculativeGenerality, // Over-engineering
    PrimitiveObsession,    // Should use objects instead of primitives
    SwitchStatements,      // Should use polymorphism
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TestCoverageStatus {
    WellTested,        // Good test coverage
    PartiallyTested,   // Some tests exist
    Untested,          // No tests found
    Unknown,           // Cannot determine
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignPattern {
    pub pattern_name: String,      // "Singleton", "Factory", etc.
    pub confidence: f32,           // 0.0-1.0
    pub evidence: Vec<String>,     // ["Private constructor", "getInstance() method"]
}
```

### Class Enrichment Prompt Template

```rust
impl EnrichmentPipeline {
    fn build_class_enrichment_prompt(
        &self,
        class: &ClassEntity,
        context: &EnrichmentContext,
    ) -> String {
        format!(
            r#"You are a senior software architect analyzing code for documentation and search optimization.

# System Context
Architecture: {:?}
Tech Stack: {:?}
Business Domains: {:?}

# Class Information
Name: {}
Package: {}
File: {}
Extends: {:?}
Implements: {:?}

# Source Code
```{}
{}
```

# Methods Summary
{}

# Related Classes
{}

# Task
Analyze this class and extract the following information in JSON format:

## Business Context
1. **feature_code**: Which feature module does this belong to? Choose from: {}
2. **business_purpose**: What business problem does this solve? (1 sentence)
3. **business_responsibilities**: List 3-5 key business responsibilities

## Architecture Context
4. **layer**: Which architectural layer? (Presentation/Application/Business/DataAccess/Infrastructure/CrossCutting)
5. **layer_responsibility**: What is its responsibility in this layer?
6. **design_patterns**: Which design patterns are used? List with confidence scores
7. **architectural_role**: Primary role (Controller/Service/Repository/Entity/etc.)

## Technical Context
8. **technical_purpose**: Technical purpose (1 sentence)
9. **responsibilities**: List 3-5 technical responsibilities
10. **category**: Class category (Entity/Service/Controller/Repository/DTO/etc.)
11. **key_dependencies**: Top 3-5 critical dependencies
12. **collaborators**: Classes this frequently works with
13. **is_stateful**: Does it maintain state?
14. **state_description**: If stateful, describe the state

## Complexity & Quality
15. **complexity_level**: Overall complexity (Low/Medium/High/VeryHigh)
16. **complexity_reasons**: Why this complexity level?
17. **code_smells**: Any code smells detected? (GodClass, FeatureEnvy, etc.)
18. **improvement_suggestions**: 2-3 concrete improvement suggestions

## Domain Context
19. **domain_concepts**: Key domain concepts represented (e.g., "User", "Order")
20. **domain_events**: Domain events this class publishes/handles
21. **business_rules**: Business rules enforced by this class

## Testing & Documentation
22. **test_coverage_status**: WellTested/PartiallyTested/Untested/Unknown
23. **missing_test_scenarios**: What test scenarios are missing?
24. **summary**: 1-2 sentence summary for search
25. **detailed_description**: Comprehensive description (3-5 sentences)
26. **usage_examples**: How would you use this class? (code snippet or description)

## Security & Performance
27. **security_concerns**: Any security considerations?
28. **security_best_practices**: Recommended security practices
29. **performance_notes**: Performance characteristics
30. **scalability_concerns**: Scalability considerations

## Metadata
31. **confidence_score**: Your confidence in this analysis (0.0-1.0)

Return ONLY valid JSON matching the ClassEnrichment schema. Be specific and actionable."#,
            context.system_overview.architecture.style,
            context.system_overview.tech_stack,
            context.system_overview.business_domains,
            class.qualified_name,
            class.package_name,
            class.file_path,
            class.extends,
            class.implements,
            class.language,
            class.source_code,
            class.methods_summary(),
            class.related_classes_summary(),
            context.feature_mapping.features
                .iter()
                .map(|f| format!("{} ({})", f.code, f.name))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}
```

---

## Method/Function Enrichment

### Extraction Viewpoints for Methods

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodEnrichment {
    pub node_id: NodeId,
    pub qualified_name: String,

    // === Business Context ===
    pub business_purpose: String,               // "Validates user credentials"
    pub business_value: String,                 // "Ensures only authorized users access system"
    pub business_rules: Vec<String>,            // ["Password must match hash"]

    // === Functional Context ===
    pub functional_purpose: String,             // "Authenticates user login attempt"
    pub input_purpose: String,                  // "username and password from login form"
    pub output_purpose: String,                 // "Authentication token on success"
    pub side_effects: Vec<String>,              // ["Updates last_login timestamp", "Logs audit event"]

    // === Logic Steps ===
    pub logic_steps: Vec<LogicStep>,            // Step-by-step breakdown
    pub control_flow: ControlFlowSummary,       // Branches, loops, etc.

    // === Technical Context ===
    pub method_type: MethodType,                // CRUD, Validation, Transformation, etc.
    pub dependencies: Vec<String>,              // Methods/services called
    pub database_operations: Vec<DBOperation>,  // DB queries performed
    pub external_calls: Vec<ExternalCall>,      // API calls, file I/O, etc.

    // === Complexity & Quality ===
    pub complexity_level: ComplexityLevel,
    pub complexity_factors: Vec<String>,        // ["Nested loops", "Complex conditionals"]
    pub cognitive_complexity: Option<i32>,      // Estimated cognitive complexity

    pub code_smells: Vec<CodeSmell>,
    pub refactoring_suggestions: Vec<String>,

    // === Error Handling ===
    pub error_scenarios: Vec<ErrorScenario>,
    pub exceptions_thrown: Vec<String>,
    pub error_handling_quality: ErrorHandlingQuality,

    // === Performance ===
    pub performance_characteristics: PerformanceProfile,
    pub optimization_opportunities: Vec<String>,

    // === Testing ===
    pub test_scenarios: Vec<String>,            // Required test cases
    pub edge_cases: Vec<String>,                // Edge cases to test
    pub test_coverage_status: TestCoverageStatus,

    // === Documentation ===
    pub summary: String,                        // 1 sentence summary
    pub detailed_description: String,           // Full description
    pub parameter_descriptions: HashMap<String, String>,
    pub return_description: String,
    pub usage_example: Option<String>,

    // === Security ===
    pub security_considerations: Vec<String>,
    pub input_validation: Vec<String>,
    pub sanitization_needed: Vec<String>,

    // === Metadata ===
    pub confidence_score: f32,
    pub enriched_at: i64,
    pub llm_model_used: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogicStep {
    pub step_number: usize,
    pub description: String,
    pub purpose: String,                        // Why this step exists
    pub complexity: String,                     // "Simple", "Moderate", "Complex"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlFlowSummary {
    pub has_loops: bool,
    pub has_recursion: bool,
    pub branch_count: usize,                    // Number of if/else branches
    pub max_nesting_depth: usize,
    pub flow_description: String,               // "Linear", "Branching", "Complex"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MethodType {
    CRUD(CRUDOperation),                        // Create/Read/Update/Delete
    Validation,                                 // Input validation
    Transformation,                             // Data transformation
    Computation,                                // Business calculation
    Orchestration,                              // Coordinates multiple operations
    Query,                                      // Database query
    Command,                                    // Command pattern
    EventHandler,                               // Event handling
    Factory,                                    // Object creation
    Getter,                                     // Simple getter
    Setter,                                     // Simple setter
    Utility,                                    // Helper function
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CRUDOperation {
    Create,
    Read,
    Update,
    Delete,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DBOperation {
    pub operation_type: String,                 // "SELECT", "INSERT", "UPDATE", "DELETE"
    pub table: Option<String>,
    pub description: String,
    pub performance_concern: Option<String>,    // "N+1 query", "Missing index"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalCall {
    pub call_type: ExternalCallType,
    pub target: String,
    pub purpose: String,
    pub failure_handling: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExternalCallType {
    RestAPI,
    SOAP,
    GraphQL,
    MessageQueue,
    FileSystem,
    Cache,
    ThirdPartyService,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorScenario {
    pub scenario: String,
    pub error_type: Option<String>,
    pub handling_strategy: String,
    pub severity: Severity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ErrorHandlingQuality {
    Excellent,     // Comprehensive error handling
    Good,          // Most cases covered
    Adequate,      // Basic error handling
    Poor,          // Minimal error handling
    Missing,       // No error handling
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceProfile {
    pub time_complexity: String,                // "O(n)", "O(log n)", etc.
    pub space_complexity: String,
    pub performance_characteristics: Vec<String>, // ["CPU-intensive", "I/O-bound"]
    pub bottlenecks: Vec<String>,
}
```

### Method Enrichment Prompt Template

```rust
impl EnrichmentPipeline {
    fn build_method_enrichment_prompt(
        &self,
        method: &MethodEntity,
        class_context: &ClassEnrichment,
        context: &EnrichmentContext,
    ) -> String {
        format!(
            r#"You are a senior software engineer analyzing code for comprehensive documentation.

# System Context
Architecture: {:?}
Feature: {} ({})

# Class Context
Class: {}
Layer: {:?}
Role: {:?}
Business Purpose: {}

# Method Information
Name: {}
Signature: {}
Parameters: {:?}
Return Type: {:?}
Lines of Code: {}

# Source Code
```{}
{}
```

# Calls Made By This Method
{}

# Callers (Who calls this method)
{}

# Task
Analyze this method and extract the following in JSON format:

## Business Context
1. **business_purpose**: What business problem does this solve? (1 sentence)
2. **business_value**: Why is this important for the business?
3. **business_rules**: What business rules are enforced?

## Functional Context
4. **functional_purpose**: What does this method do? (1 sentence)
5. **input_purpose**: What are the inputs used for?
6. **output_purpose**: What does the output represent?
7. **side_effects**: Any side effects? (DB updates, logging, etc.)

## Logic Steps
8. **logic_steps**: Break down the logic into 5-10 numbered steps. For each:
   - description: What happens in this step
   - purpose: Why this step is needed
   - complexity: Simple/Moderate/Complex

9. **control_flow**: Summarize control flow:
   - has_loops, has_recursion, branch_count, max_nesting_depth
   - flow_description: Linear/Branching/Complex

## Technical Context
10. **method_type**: Primary type (CRUD/Validation/Transformation/etc.)
11. **dependencies**: What methods/services are called?
12. **database_operations**: Any DB operations? List with:
    - operation_type, table, description, performance_concern
13. **external_calls**: Any external API/file/cache calls?

## Complexity & Quality
14. **complexity_level**: Low/Medium/High/VeryHigh
15. **complexity_factors**: What makes it complex?
16. **cognitive_complexity**: Estimated score (0-100)
17. **code_smells**: Any smells? (LongMethod, ComplexConditionals, etc.)
18. **refactoring_suggestions**: How to improve?

## Error Handling
19. **error_scenarios**: What can go wrong?
20. **exceptions_thrown**: What exceptions are thrown?
21. **error_handling_quality**: Excellent/Good/Adequate/Poor/Missing

## Performance
22. **performance_characteristics**:
    - time_complexity: Big-O notation
    - space_complexity: Big-O notation
    - performance_characteristics: CPU-intensive/I/O-bound/etc.
    - bottlenecks: Performance bottlenecks
23. **optimization_opportunities**: How to optimize?

## Testing
24. **test_scenarios**: List 5-10 test scenarios
25. **edge_cases**: List edge cases to test
26. **test_coverage_status**: WellTested/PartiallyTested/Untested

## Documentation
27. **summary**: 1 sentence for search
28. **detailed_description**: Full description (3-5 sentences)
29. **parameter_descriptions**: Purpose of each parameter
30. **return_description**: What the return value represents
31. **usage_example**: How to call this method

## Security
32. **security_considerations**: Security concerns?
33. **input_validation**: What validation is needed?
34. **sanitization_needed**: What needs sanitization?

## Metadata
35. **confidence_score**: 0.0-1.0

Return ONLY valid JSON. Be specific and actionable."#,
            context.system_overview.architecture.style,
            class_context.feature_code.as_deref().unwrap_or("N/A"),
            class_context.feature_name.as_deref().unwrap_or("N/A"),
            class_context.qualified_name,
            class_context.layer,
            class_context.architectural_role,
            class_context.business_purpose,
            method.qualified_name,
            method.signature,
            method.parameters,
            method.return_type,
            method.loc,
            method.language,
            method.source_code,
            method.calls_summary(),
            method.callers_summary()
        )
    }
}
```

---

## Module Enrichment

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleEnrichment {
    pub node_id: NodeId,
    pub qualified_name: String,

    // === Business Context ===
    pub feature_code: Option<String>,
    pub business_purpose: String,
    pub business_capabilities: Vec<String>,

    // === Architecture Context ===
    pub layer: ArchitectureLayer,
    pub module_role: ModuleRole,
    pub cohesion_level: CohesionLevel,

    // === Technical Context ===
    pub technical_purpose: String,
    pub exported_interfaces: Vec<String>,
    pub key_classes: Vec<String>,
    pub module_dependencies: Vec<String>,

    // === Documentation ===
    pub summary: String,
    pub detailed_description: String,
    pub usage_guidelines: Vec<String>,

    // === Quality ===
    pub complexity_level: ComplexityLevel,
    pub architectural_violations: Vec<String>,
    pub improvement_suggestions: Vec<String>,

    // === Metadata ===
    pub confidence_score: f32,
    pub enriched_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ModuleRole {
    CoreDomain,        // Core business logic
    SupportingDomain,  // Supporting functionality
    GenericSubdomain,  // Generic utilities
    Infrastructure,    // Technical infrastructure
    API,               // Public API
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CohesionLevel {
    High,              // Single, well-defined responsibility
    Medium,            // Related responsibilities
    Low,               // Unrelated responsibilities
}
```

---

## Integration with Embedding Pipeline

### Updated Embedding Input

```rust
#[derive(Debug, Clone)]
pub struct EmbeddingInput {
    pub node_id: NodeId,
    pub entity_type: String,
    pub qualified_name: String,

    // Original source code
    pub source_code: String,

    // Enrichment data (NEW)
    pub enrichment: Option<EnrichmentData>,
}

#[derive(Debug, Clone)]
pub enum EnrichmentData {
    Class(ClassEnrichment),
    Method(MethodEnrichment),
    Module(ModuleEnrichment),
}

impl BatchedEmbedder {
    /// Prepare enriched embedding input
    pub fn prepare_enriched_input(&self, input: &EmbeddingInput) -> String {
        match &input.enrichment {
            Some(EnrichmentData::Class(enrich)) => {
                format!(
                    r#"// Class: {}
// Feature: {} ({})
// Layer: {:?}
// Role: {:?}
// Business Purpose: {}
// Technical Purpose: {}
// Key Responsibilities: {}
// Design Patterns: {}
// Domain Concepts: {}
// Security Concerns: {}
// Summary: {}

{}

// Detailed Description:
{}

// Usage Examples:
{}"#,
                    input.qualified_name,
                    enrich.feature_code.as_deref().unwrap_or("N/A"),
                    enrich.feature_name.as_deref().unwrap_or("N/A"),
                    enrich.layer,
                    enrich.architectural_role,
                    enrich.business_purpose,
                    enrich.technical_purpose,
                    enrich.responsibilities.join(", "),
                    enrich.design_patterns.iter().map(|p| &p.pattern_name).collect::<Vec<_>>().join(", "),
                    enrich.domain_concepts.join(", "),
                    enrich.security_concerns.join("; "),
                    enrich.summary,
                    input.source_code,
                    enrich.detailed_description,
                    enrich.usage_examples.join("\n\n")
                )
            }
            Some(EnrichmentData::Method(enrich)) => {
                format!(
                    r#"// Method: {}
// Business Purpose: {}
// Functional Purpose: {}
// Type: {:?}
// Logic Steps: {}
// Complexity: {:?}
// Performance: {} time, {} space
// Security: {}
// Error Handling: {:?}
// Summary: {}

{}

// Detailed Description:
{}

// Logic Breakdown:
{}

// Test Scenarios:
{}"#,
                    input.qualified_name,
                    enrich.business_purpose,
                    enrich.functional_purpose,
                    enrich.method_type,
                    enrich.logic_steps.len(),
                    enrich.complexity_level,
                    enrich.performance_characteristics.time_complexity,
                    enrich.performance_characteristics.space_complexity,
                    enrich.security_considerations.join("; "),
                    enrich.error_handling_quality,
                    enrich.summary,
                    input.source_code,
                    enrich.detailed_description,
                    enrich.logic_steps.iter()
                        .map(|s| format!("{}. {} ({})", s.step_number, s.description, s.purpose))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    enrich.test_scenarios.join("\n")
                )
            }
            Some(EnrichmentData::Module(enrich)) => {
                format!(
                    r#"// Module: {}
// Feature: {}
// Layer: {:?}
// Role: {:?}
// Business Purpose: {}
// Capabilities: {}
// Cohesion: {:?}
// Summary: {}

// Detailed Description:
{}

// Exported Interfaces:
{}

// Usage Guidelines:
{}"#,
                    input.qualified_name,
                    enrich.feature_code.as_deref().unwrap_or("N/A"),
                    enrich.layer,
                    enrich.module_role,
                    enrich.business_purpose,
                    enrich.business_capabilities.join(", "),
                    enrich.cohesion_level,
                    enrich.summary,
                    enrich.detailed_description,
                    enrich.exported_interfaces.join("\n"),
                    enrich.usage_guidelines.join("\n")
                )
            }
            None => {
                // Fallback to code-only embedding
                format!("// {}\n{}", input.qualified_name, input.source_code)
            }
        }
    }
}
```

---

## Storage in FalkorDB

### Schema Extension

```cypher
// Add enrichment properties to nodes
MATCH (n)
WHERE n:Class OR n:Method OR n:Function OR n:Module

// Business Context
SET n.feature_code = $feature_code
SET n.business_purpose = $business_purpose
SET n.layer = $layer

// For Classes
SET n.architectural_role = $architectural_role
SET n.design_patterns = $design_patterns  // JSON array
SET n.complexity_level = $complexity_level
SET n.code_smells = $code_smells  // JSON array
SET n.domain_concepts = $domain_concepts  // JSON array

// For Methods
SET n.method_type = $method_type
SET n.logic_steps = $logic_steps  // JSON array
SET n.error_handling_quality = $error_handling_quality
SET n.time_complexity = $time_complexity
SET n.security_considerations = $security_considerations  // JSON array

// Enriched documentation
SET n.enriched_summary = $summary
SET n.enriched_description = $detailed_description
SET n.usage_examples = $usage_examples  // JSON array

// Metadata
SET n.enrichment_confidence = $confidence_score
SET n.enriched_at = $enriched_at
SET n.enriched_by_llm = $llm_model
```

---

## Updated Pipeline Flow

```
┌─────────────────────┐
│  1. AST Parsing     │  Parse code, build graph
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  2a. Feature        │  Map packages to features
│      Detection      │  (if not user-provided)
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  2b. LLM Enrichment │  Call LLM APIs to extract
│                     │  business/architectural context
│  - Class Analysis   │
│  - Method Analysis  │
│  - Module Analysis  │
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  2c. Store          │  Save enrichment to FalkorDB
│      Enrichment     │  as node properties
└──────────┬──────────┘
           │
           ▼
┌─────────────────────┐
│  3. Embedding       │  Generate embeddings using
│                     │  source code + enrichment
│  - Prepare input    │
│  - Batch embed      │
│  - Store vectors    │
└─────────────────────┘
```

---

## Performance & Cost Optimization

### Caching Strategy

```rust
pub struct EnrichmentCache {
    redis_client: Arc<RedisClient>,
}

impl EnrichmentCache {
    /// Cache key format: enrichment:{tenant_id}:{entity_type}:{content_hash}
    pub async fn get_cached_enrichment(
        &self,
        tenant_id: &TenantId,
        entity: &CodeEntity,
    ) -> Option<EnrichmentData> {
        let content_hash = Self::compute_hash(&entity.source_code);
        let cache_key = format!(
            "enrichment:{}:{}:{}",
            tenant_id.simple(),
            entity.entity_type(),
            content_hash
        );

        if let Ok(Some(cached)) = self.redis_client.get::<String>(&cache_key).await {
            return serde_json::from_str(&cached).ok();
        }

        None
    }

    pub async fn cache_enrichment(
        &self,
        tenant_id: &TenantId,
        entity: &CodeEntity,
        enrichment: &EnrichmentData,
        ttl_hours: u64,
    ) -> Result<()> {
        let content_hash = Self::compute_hash(&entity.source_code);
        let cache_key = format!(
            "enrichment:{}:{}:{}",
            tenant_id.simple(),
            entity.entity_type(),
            content_hash
        );

        let serialized = serde_json::to_string(enrichment)?;
        self.redis_client
            .set_ex(&cache_key, serialized, ttl_hours * 3600)
            .await?;

        Ok(())
    }
}
```

### Batching for Cost Reduction

```rust
impl EnrichmentPipeline {
    /// Batch multiple entities into single LLM call
    async fn enrich_classes_batch(
        &self,
        classes: &[&CodeEntity],
    ) -> Result<Vec<EnrichedEntity>> {
        let mut results = Vec::new();

        // Process in batches of 5 to reduce API calls
        for chunk in classes.chunks(5) {
            let prompt = self.build_batch_class_prompt(chunk);

            let response = self.llm_client
                .generate(&prompt, GenerationConfig {
                    model: &self.config.llm_model,
                    temperature: self.config.temperature,
                    max_tokens: self.config.max_tokens * chunk.len(),
                    response_format: ResponseFormat::Json,
                })
                .await?;

            // Parse batch response
            let batch_enrichments: Vec<ClassEnrichment> =
                serde_json::from_str(&response.content)?;

            results.extend(batch_enrichments);
        }

        Ok(results)
    }
}
```

### Cost Estimation

```rust
#[derive(Debug, Clone)]
pub struct EnrichmentCostEstimate {
    pub total_entities: usize,
    pub cached_entities: usize,
    pub entities_to_process: usize,

    pub estimated_tokens: usize,
    pub estimated_cost_usd: f32,
    pub estimated_duration_seconds: u64,
}

impl EnrichmentPipeline {
    pub async fn estimate_cost(
        &self,
        tenant_id: &TenantId,
        entities: &[CodeEntity],
    ) -> Result<EnrichmentCostEstimate> {
        // Check cache
        let mut cached_count = 0;
        for entity in entities {
            if self.cache.get_cached_enrichment(tenant_id, entity).await.is_some() {
                cached_count += 1;
            }
        }

        let to_process = entities.len() - cached_count;

        // Estimate tokens (avg 1000 tokens per entity)
        let estimated_tokens = to_process * 1000;

        // Cost per 1M tokens (GPT-4o: $2.50 input, $10 output)
        let cost_per_1m = 12.50; // Combined
        let estimated_cost = (estimated_tokens as f32 / 1_000_000.0) * cost_per_1m;

        // Duration (assume 2 entities/sec with batching)
        let estimated_duration = (to_process as u64 + 1) / 2;

        Ok(EnrichmentCostEstimate {
            total_entities: entities.len(),
            cached_entities: cached_count,
            entities_to_process: to_process,
            estimated_tokens,
            estimated_cost_usd: estimated_cost,
            estimated_duration_seconds: estimated_duration,
        })
    }
}
```

---

## Custom Prompt System

### Prompt Template Structure

Người dùng có thể customize enrichment prompts, nhưng phải tuân theo cấu trúc để đảm bảo output JSON hợp lệ.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentPromptTemplate {
    pub template_id: String,
    pub entity_type: EntityType,         // Class, Method, Module
    pub template_version: String,        // "1.0"

    /// System prompt (optional override)
    pub system_prompt: Option<String>,

    /// Main prompt template with placeholders
    pub prompt_template: String,

    /// Required output fields (must be in JSON response)
    pub required_fields: Vec<FieldDefinition>,

    /// Optional custom fields (user-defined)
    pub custom_fields: Vec<FieldDefinition>,

    /// Validation rules
    pub validation_rules: Vec<ValidationRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDefinition {
    pub field_name: String,
    pub field_type: FieldType,
    pub description: String,
    pub is_required: bool,
    pub default_value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FieldType {
    String,
    Number,
    Boolean,
    Array(Box<FieldType>),     // Array of type
    Object(Vec<FieldDefinition>), // Nested object
    Enum(Vec<String>),          // Limited set of values
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EntityType {
    Class,
    Method,
    Module,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRule {
    pub rule_type: ValidationType,
    pub field: String,
    pub constraint: serde_json::Value,
    pub error_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationType {
    MinLength,
    MaxLength,
    Pattern,          // Regex pattern
    Range,            // Min/max for numbers
    OneOf,            // Must be one of values
    Custom(String),   // Custom validation function
}
```

### Example: Default Class Template

```json
{
  "template_id": "class_enrichment_v1",
  "entity_type": "Class",
  "template_version": "1.0",
  "prompt_template": "You are a senior software architect analyzing code.\n\n# System Context\nArchitecture: {{system.architecture}}\nTech Stack: {{system.tech_stack}}\nDomains: {{system.domains}}\n\n# Class Information\nName: {{class.qualified_name}}\nPackage: {{class.package}}\nSource:\n```{{class.language}}\n{{class.source}}\n```\n\n# Task\nExtract the following in JSON format:\n{{#each required_fields}}\n{{@index}}. {{this.description}}\n{{/each}}\n\n{{#if custom_fields}}\n# Custom Fields\n{{#each custom_fields}}\n- {{this.field_name}}: {{this.description}}\n{{/each}}\n{{/if}}\n\nReturn ONLY valid JSON.",

  "required_fields": [
    {
      "field_name": "feature_code",
      "field_type": "String",
      "description": "Which feature module does this belong to?",
      "is_required": true
    },
    {
      "field_name": "business_purpose",
      "field_type": "String",
      "description": "What business problem does this solve? (1 sentence)",
      "is_required": true
    },
    {
      "field_name": "layer",
      "field_type": {
        "Enum": ["Presentation", "Application", "Business", "DataAccess", "Infrastructure"]
      },
      "description": "Which architectural layer?",
      "is_required": true
    },
    {
      "field_name": "complexity_level",
      "field_type": {
        "Enum": ["Low", "Medium", "High", "VeryHigh"]
      },
      "description": "Overall complexity level",
      "is_required": true
    }
  ],

  "custom_fields": [],

  "validation_rules": [
    {
      "rule_type": "MinLength",
      "field": "business_purpose",
      "constraint": 10,
      "error_message": "Business purpose must be at least 10 characters"
    },
    {
      "rule_type": "OneOf",
      "field": "layer",
      "constraint": ["Presentation", "Application", "Business", "DataAccess", "Infrastructure"],
      "error_message": "Layer must be one of the allowed values"
    }
  ]
}
```

### Example: User Custom Template

```json
{
  "template_id": "custom_class_banking_domain",
  "entity_type": "Class",
  "template_version": "1.0",
  "system_prompt": "You are an expert in banking domain modeling and financial systems.",

  "prompt_template": "Analyze this banking system class:\n\n{{class.source}}\n\nExtract:\n1. regulatory_compliance: Which regulations does this class help comply with? (e.g., PSD2, GDPR, Basel III)\n2. risk_level: Financial risk level (Low/Medium/High/Critical)\n3. audit_requirements: What audit trails are needed?\n4. data_sensitivity: What types of sensitive data are handled?\n5. transaction_types: What transaction types are processed?\n\n# Custom Analysis\n6. {{custom.field1}}\n7. {{custom.field2}}\n\nReturn JSON with these fields.",

  "required_fields": [
    {
      "field_name": "regulatory_compliance",
      "field_type": {"Array": "String"},
      "description": "List of regulations this class helps comply with",
      "is_required": true
    },
    {
      "field_name": "risk_level",
      "field_type": {"Enum": ["Low", "Medium", "High", "Critical"]},
      "description": "Financial risk classification",
      "is_required": true
    },
    {
      "field_name": "audit_requirements",
      "field_type": {"Array": "String"},
      "description": "Required audit trails",
      "is_required": true
    }
  ],

  "custom_fields": [
    {
      "field_name": "data_sensitivity",
      "field_type": {"Enum": ["Public", "Internal", "Confidential", "Restricted"]},
      "description": "Data sensitivity classification",
      "is_required": false,
      "default_value": "Internal"
    },
    {
      "field_name": "transaction_types",
      "field_type": {"Array": "String"},
      "description": "Types of financial transactions processed",
      "is_required": false
    }
  ],

  "validation_rules": [
    {
      "rule_type": "Custom",
      "field": "regulatory_compliance",
      "constraint": "validate_regulations",
      "error_message": "Invalid regulation code"
    }
  ]
}
```

### Prompt Template Management

```rust
pub struct PromptTemplateManager {
    redis_client: Arc<RedisClient>,
    validator: Arc<TemplateValidator>,
}

impl PromptTemplateManager {
    /// Load template for tenant and entity type
    pub async fn get_template(
        &self,
        tenant_id: &TenantId,
        entity_type: EntityType,
    ) -> Result<EnrichmentPromptTemplate> {
        // Check tenant custom template first
        let custom_key = format!("template:{}:{:?}", tenant_id.simple(), entity_type);
        if let Ok(Some(template_json)) = self.redis_client.get::<String>(&custom_key).await {
            let template: EnrichmentPromptTemplate = serde_json::from_str(&template_json)?;
            return Ok(template);
        }

        // Fall back to default template
        self.get_default_template(entity_type)
    }

    /// Save custom template
    pub async fn save_custom_template(
        &self,
        tenant_id: &TenantId,
        template: EnrichmentPromptTemplate,
    ) -> Result<()> {
        // Validate template
        self.validator.validate(&template)?;

        // Save to Redis
        let key = format!("template:{}:{:?}", tenant_id.simple(), template.entity_type);
        let template_json = serde_json::to_string(&template)?;
        self.redis_client.set(&key, template_json).await?;

        Ok(())
    }

    /// Render template with context
    pub fn render_prompt(
        &self,
        template: &EnrichmentPromptTemplate,
        context: &PromptContext,
    ) -> Result<String> {
        let handlebars = Handlebars::new();
        let rendered = handlebars.render_template(&template.prompt_template, &context)?;
        Ok(rendered)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PromptContext {
    pub system: SystemContext,
    pub class: Option<ClassContext>,
    pub method: Option<MethodContext>,
    pub module: Option<ModuleContext>,
    pub custom: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemContext {
    pub architecture: String,
    pub tech_stack: Vec<String>,
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassContext {
    pub qualified_name: String,
    pub package: String,
    pub language: String,
    pub source: String,
}
```

### Template Validation

```rust
pub struct TemplateValidator;

impl TemplateValidator {
    /// Validate template structure
    pub fn validate(&self, template: &EnrichmentPromptTemplate) -> Result<()> {
        // 1. Check required fields are defined
        if template.required_fields.is_empty() {
            return Err(anyhow!("Template must have at least one required field"));
        }

        // 2. Check field names are unique
        let mut field_names = HashSet::new();
        for field in &template.required_fields {
            if !field_names.insert(&field.field_name) {
                return Err(anyhow!("Duplicate field name: {}", field.field_name));
            }
        }
        for field in &template.custom_fields {
            if !field_names.insert(&field.field_name) {
                return Err(anyhow!("Duplicate field name: {}", field.field_name));
            }
        }

        // 3. Check prompt template has valid placeholders
        self.validate_placeholders(&template.prompt_template, template.entity_type)?;

        // 4. Validate field types
        for field in template.required_fields.iter().chain(&template.custom_fields) {
            self.validate_field_type(&field.field_type)?;
        }

        // 5. Validate rules reference existing fields
        for rule in &template.validation_rules {
            if !field_names.contains(&rule.field) {
                return Err(anyhow!("Validation rule references non-existent field: {}", rule.field));
            }
        }

        Ok(())
    }

    fn validate_placeholders(&self, template: &str, entity_type: EntityType) -> Result<()> {
        // Check required placeholders exist
        let required_placeholders = match entity_type {
            EntityType::Class => vec!["{{class.source}}", "{{class.qualified_name}}"],
            EntityType::Method => vec!["{{method.source}}", "{{method.signature}}"],
            EntityType::Module => vec!["{{module.source}}", "{{module.qualified_name}}"],
        };

        for placeholder in required_placeholders {
            if !template.contains(placeholder) {
                return Err(anyhow!("Template missing required placeholder: {}", placeholder));
            }
        }

        Ok(())
    }

    fn validate_field_type(&self, field_type: &FieldType) -> Result<()> {
        match field_type {
            FieldType::Array(inner) => self.validate_field_type(inner),
            FieldType::Object(fields) => {
                for field in fields {
                    self.validate_field_type(&field.field_type)?;
                }
                Ok(())
            }
            FieldType::Enum(values) => {
                if values.is_empty() {
                    Err(anyhow!("Enum type must have at least one value"))
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
}
```

### Storing Custom Fields

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentResult {
    pub node_id: NodeId,

    // Standard fields (from required_fields)
    pub standard_data: serde_json::Value,  // Structured JSON

    // Custom fields (from custom_fields)
    pub custom_data: serde_json::Value,    // Structured JSON

    // Raw custom text (for embedding)
    pub custom_text: String,               // Concatenated custom field values

    // Metadata
    pub template_id: String,
    pub enriched_at: i64,
    pub llm_model: String,
}

impl EnrichmentResult {
    /// Prepare for storage in FalkorDB
    pub fn to_cypher_properties(&self) -> HashMap<String, serde_json::Value> {
        let mut props = HashMap::new();

        // Store standard fields as individual properties
        if let serde_json::Value::Object(map) = &self.standard_data {
            for (key, value) in map {
                props.insert(key.clone(), value.clone());
            }
        }

        // Store custom data as JSON string
        props.insert("custom_enrichment_data".to_string(),
                     serde_json::to_value(&self.custom_data).unwrap());

        // Store custom text for embedding
        props.insert("custom_enrichment_text".to_string(),
                     serde_json::Value::String(self.custom_text.clone()));

        // Metadata
        props.insert("enrichment_template_id".to_string(),
                     serde_json::Value::String(self.template_id.clone()));
        props.insert("enriched_at".to_string(),
                     serde_json::Value::Number(self.enriched_at.into()));

        props
    }
}
```

### Storage in FalkorDB

```cypher
-- Standard fields stored as typed properties
MATCH (c:Class {qualified_name: 'UserService'})

-- Required fields (individually queryable)
SET c.feature_code = 'USER_AUTH'
SET c.business_purpose = 'Manages user authentication'
SET c.layer = 'Application'
SET c.complexity_level = 'Medium'

-- Custom fields (stored as JSON for flexibility)
SET c.custom_enrichment_data = '{
  "regulatory_compliance": ["GDPR", "PSD2"],
  "risk_level": "High",
  "audit_requirements": ["Login tracking", "Data access logs"],
  "data_sensitivity": "Confidential"
}'

-- Custom text (for embedding)
SET c.custom_enrichment_text = 'Regulatory compliance: GDPR, PSD2. Risk level: High. Audit requirements: Login tracking, Data access logs. Data sensitivity: Confidential.'

-- Template metadata
SET c.enrichment_template_id = 'custom_class_banking_domain'
SET c.enriched_at = 1704067200
```

### Using Custom Fields in Embedding

```rust
impl BatchedEmbedder {
    pub fn prepare_enriched_input_with_custom(
        &self,
        input: &EmbeddingInput,
        enrichment: &EnrichmentResult,
    ) -> String {
        let mut embedding_text = String::new();

        // Add standard enrichment
        if let EnrichmentData::Class(class_enrich) = &input.enrichment {
            embedding_text.push_str(&format!(
                "// Class: {}\n// Feature: {}\n// Business: {}\n// Layer: {}\n",
                input.qualified_name,
                class_enrich.feature_code.as_deref().unwrap_or("N/A"),
                class_enrich.business_purpose,
                class_enrich.layer
            ));
        }

        // Add custom enrichment text
        if !enrichment.custom_text.is_empty() {
            embedding_text.push_str(&format!("// Custom Context:\n// {}\n\n",
                                            enrichment.custom_text));
        }

        // Add source code
        embedding_text.push_str(&input.source_code);

        embedding_text
    }
}
```

## Configuration

### Configuration Structure

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentConfig {
    /// OpenRouter Configuration (primary LLM gateway)
    pub openrouter: OpenRouterConfig,

    /// Per-Task Model Configuration (optional overrides)
    pub task_models: Option<TaskModelConfigs>,

    /// Processing Configuration
    pub processing: ProcessingConfig,

    /// Entity Selection
    pub entities: EntityConfig,

    /// Caching Configuration
    pub cache: CacheConfig,

    /// Cost Controls
    pub cost: CostConfig,

    /// Custom Templates (optional)
    pub custom_templates: Option<HashMap<EntityType, String>>, // Path to template JSON
}

/// OpenRouter.ai Configuration
/// OpenRouter provides unified access to 100+ models from OpenAI, Anthropic, Google, Meta, etc.
/// See: https://openrouter.ai/docs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenRouterConfig {
    /// OpenRouter API Key (from https://openrouter.ai/keys)
    pub api_key: String,

    /// OpenRouter API base URL
    pub base_url: String,  // Default: "https://openrouter.ai/api/v1"

    /// Default model ID (OpenRouter format: "provider/model-name")
    /// Examples:
    ///   - "openai/gpt-4o"
    ///   - "anthropic/claude-3.5-sonnet"
    ///   - "google/gemini-2.0-flash"
    ///   - "meta-llama/llama-3.1-70b-instruct"
    pub default_model: String,

    /// Optional: Your site URL (for OpenRouter rankings)
    pub site_url: Option<String>,

    /// Optional: Your app name (shown in OpenRouter dashboard)
    pub app_name: Option<String>,

    /// Retry configuration
    pub max_retries: u32,
    pub retry_delay_ms: u64,

    /// Rate limiting (requests per minute)
    pub requests_per_minute: Option<u32>,

    /// Timeout in seconds
    pub timeout_seconds: u64,
}

/// Per-Task Model Configuration
/// Allows selecting different models for different tasks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskModelConfigs {
    /// Model for class enrichment
    pub enrichment_class: Option<TaskModelConfig>,

    /// Model for method enrichment
    pub enrichment_method: Option<TaskModelConfig>,

    /// Model for module enrichment
    pub enrichment_module: Option<TaskModelConfig>,

    /// Model for NL to Cypher query generation
    pub cypher_generation: Option<TaskModelConfig>,

    /// Model for system prompt generation
    pub system_prompt_generation: Option<TaskModelConfig>,

    /// Model for feature suggestion
    pub feature_suggestion: Option<TaskModelConfig>,

    /// Model for enrichment rule suggestion
    pub rule_suggestion: Option<TaskModelConfig>,
}

/// Configuration for a specific task's model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskModelConfig {
    /// OpenRouter model ID (e.g., "anthropic/claude-3.5-sonnet")
    pub model_id: String,

    /// Fallback model if primary fails
    pub fallback_model_id: Option<String>,

    /// Generation parameters (override defaults)
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub top_p: Option<f32>,
    pub frequency_penalty: Option<f32>,
    pub presence_penalty: Option<f32>,

    /// Max cost per request (USD) - fail if estimated cost exceeds
    pub max_cost_per_request: Option<f32>,
}

/// Legacy LLMConfig (for backward compatibility)
/// Deprecated: Use OpenRouterConfig instead
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    /// Provider: "openrouter" (recommended), "openai", "anthropic", "google"
    pub provider: String,

    /// Model name (for non-OpenRouter providers)
    pub model: String,

    /// API Key (can use env var: ${OPENAI_API_KEY})
    pub api_key: String,

    /// API Endpoint (optional, for custom endpoints)
    pub endpoint: Option<String>,

    /// Generation parameters
    pub temperature: f32,
    pub max_tokens: usize,
    pub top_p: Option<f32>,
    pub frequency_penalty: Option<f32>,
    pub presence_penalty: Option<f32>,

    /// Retry configuration
    pub max_retries: u32,
    pub retry_delay_ms: u64,

    /// Rate limiting
    pub requests_per_minute: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingConfig {
    pub batch_size: usize,          // Entities per LLM call
    pub concurrency: usize,          // Concurrent LLM requests
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityConfig {
    pub enrich_classes: bool,
    pub enrich_methods: bool,
    pub enrich_modules: bool,

    /// Filtering
    pub min_loc: usize,              // Skip tiny entities
    pub max_loc: usize,              // Skip huge entities
    pub skip_test_files: bool,
    pub skip_generated_files: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub enabled: bool,
    pub ttl_hours: u64,
    pub redis_url: String,
    pub key_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostConfig {
    pub max_cost_per_project_usd: f32,
    pub cost_alert_threshold_usd: f32,
    pub enable_cost_estimation: bool,
    pub require_approval_above_usd: Option<f32>,
}
```

### Configuration File Example (OpenRouter)

```toml
# enrichment.toml - Using OpenRouter for unified model access

[openrouter]
api_key = "${OPENROUTER_API_KEY}"  # Environment variable
base_url = "https://openrouter.ai/api/v1"
default_model = "anthropic/claude-3.5-sonnet"  # Default for all tasks

# Optional: For OpenRouter rankings and dashboard
site_url = "https://your-app.com"
app_name = "Code Knowledge Base"

max_retries = 3
retry_delay_ms = 1000
requests_per_minute = 60
timeout_seconds = 120

# Per-task model configuration (optional overrides)
[task_models.enrichment_class]
model_id = "anthropic/claude-3.5-sonnet"  # Best for complex analysis
fallback_model_id = "openai/gpt-4o-mini"
temperature = 0.1
max_tokens = 4096

[task_models.enrichment_method]
model_id = "openai/gpt-4o-mini"  # Faster, good for method analysis
fallback_model_id = "google/gemini-2.0-flash"
temperature = 0.1
max_tokens = 2048

[task_models.enrichment_module]
model_id = "anthropic/claude-3.5-sonnet"
temperature = 0.1

[task_models.cypher_generation]
model_id = "openai/gpt-4o"  # Best for code/query generation
fallback_model_id = "anthropic/claude-3.5-sonnet"
temperature = 0.05  # Very low for deterministic queries
max_tokens = 1024

[task_models.system_prompt_generation]
model_id = "anthropic/claude-3.5-sonnet"
temperature = 0.3  # Slightly creative

[task_models.feature_suggestion]
model_id = "openai/gpt-4o-mini"  # Cost-effective
temperature = 0.2

[task_models.rule_suggestion]
model_id = "openai/gpt-4o-mini"
temperature = 0.2

[processing]
batch_size = 5
concurrency = 4
timeout_seconds = 300

[entities]
enrich_classes = true
enrich_methods = true
enrich_modules = true

min_loc = 10
max_loc = 1000
skip_test_files = false
skip_generated_files = true

[cache]
enabled = true
ttl_hours = 168  # 1 week
redis_url = "redis://localhost:6379"
key_prefix = "enrichment"

[cost]
max_cost_per_project_usd = 100.0
cost_alert_threshold_usd = 50.0
enable_cost_estimation = true
require_approval_above_usd = 75.0

# Custom templates (optional)
[custom_templates]
Class = "./templates/class_banking.json"
Method = "./templates/method_banking.json"
```

### Alternative: YAML Configuration

```yaml
# enrichment.yaml - Using OpenRouter

openrouter:
  api_key: ${OPENROUTER_API_KEY}
  base_url: https://openrouter.ai/api/v1
  default_model: anthropic/claude-3.5-sonnet
  site_url: https://your-app.com
  app_name: Code Knowledge Base
  max_retries: 3
  retry_delay_ms: 2000
  requests_per_minute: 50
  timeout_seconds: 180

# Per-task model configuration
task_models:
  enrichment_class:
    model_id: anthropic/claude-3.5-sonnet
    fallback_model_id: openai/gpt-4o-mini
    temperature: 0.1
    max_tokens: 4096

  enrichment_method:
    model_id: openai/gpt-4o-mini
    fallback_model_id: google/gemini-2.0-flash
    temperature: 0.1
    max_tokens: 2048

  enrichment_module:
    model_id: anthropic/claude-3.5-sonnet
    temperature: 0.1

  cypher_generation:
    model_id: openai/gpt-4o
    fallback_model_id: anthropic/claude-3.5-sonnet
    temperature: 0.05

  system_prompt_generation:
    model_id: anthropic/claude-3.5-sonnet
    temperature: 0.3

  feature_suggestion:
    model_id: openai/gpt-4o-mini
    temperature: 0.2

  rule_suggestion:
    model_id: openai/gpt-4o-mini
    temperature: 0.2

processing:
  batch_size: 3
  concurrency: 2
  timeout_seconds: 600

entities:
  enrich_classes: true
  enrich_methods: true
  enrich_modules: true
  min_loc: 20
  max_loc: 500
  skip_test_files: true
  skip_generated_files: true

cache:
  enabled: true
  ttl_hours: 336  # 2 weeks
  redis_url: redis://localhost:6379
  key_prefix: enrichment:v2

cost:
  max_cost_per_project_usd: 200.0
  cost_alert_threshold_usd: 100.0
  enable_cost_estimation: true
  require_approval_above_usd: 150.0

custom_templates:
  Class: ./templates/custom_class.json
  Method: ./templates/custom_method.json
```

### Popular OpenRouter Models

| Model ID | Best For | Cost (per 1M tokens) | Speed |
|----------|----------|---------------------|-------|
| `anthropic/claude-3.5-sonnet` | Complex analysis, reasoning | $3 / $15 | Fast |
| `openai/gpt-4o` | Code generation, Cypher queries | $2.50 / $10 | Fast |
| `openai/gpt-4o-mini` | Cost-effective enrichment | $0.15 / $0.60 | Very Fast |
| `google/gemini-2.0-flash` | Fast bulk processing | $0.075 / $0.30 | Very Fast |
| `meta-llama/llama-3.1-70b-instruct` | Open-source alternative | ~$0.50 | Medium |
| `deepseek/deepseek-coder` | Code-specific tasks | ~$0.14 / $0.28 | Fast |

**Recommendation**: Use `claude-3.5-sonnet` for class/module enrichment (complex), `gpt-4o-mini` for method enrichment (volume), and `gpt-4o` for Cypher generation (accuracy).

### Multi-Provider Support via OpenRouter

```rust
/// OpenRouter Client - Unified access to 100+ LLM models
/// See: https://openrouter.ai/docs
pub struct OpenRouterClient {
    http_client: reqwest::Client,
    config: OpenRouterConfig,
}

impl OpenRouterClient {
    pub fn new(config: OpenRouterConfig) -> Result<Self> {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .build()?;

        Ok(Self { http_client, config })
    }

    /// Generate completion using OpenRouter API
    pub async fn generate(
        &self,
        model_id: &str,
        messages: Vec<ChatMessage>,
        generation_config: Option<GenerationConfig>,
    ) -> Result<GenerationResponse> {
        let config = generation_config.unwrap_or_default();

        let request = OpenRouterRequest {
            model: model_id.to_string(),
            messages,
            temperature: config.temperature,
            max_tokens: config.max_tokens,
            top_p: config.top_p,
            frequency_penalty: config.frequency_penalty,
            presence_penalty: config.presence_penalty,
        };

        let response = self.http_client
            .post(&format!("{}/chat/completions", self.config.base_url))
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("HTTP-Referer", self.config.site_url.as_deref().unwrap_or(""))
            .header("X-Title", self.config.app_name.as_deref().unwrap_or("Code-KB"))
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error: OpenRouterError = response.json().await?;
            return Err(anyhow!("OpenRouter API error: {}", error.message));
        }

        let result: OpenRouterResponse = response.json().await?;

        Ok(GenerationResponse {
            content: result.choices[0].message.content.clone(),
            model: result.model,
            usage: TokenUsage {
                input_tokens: result.usage.prompt_tokens,
                output_tokens: result.usage.completion_tokens,
                total_tokens: result.usage.total_tokens,
            },
            cost_usd: self.calculate_cost(&result.model, &result.usage),
        })
    }

    /// Get effective model config for a task type
    pub fn get_task_model(
        &self,
        task_type: TaskType,
        task_models: &Option<TaskModelConfigs>,
    ) -> TaskModelConfig {
        let default_config = TaskModelConfig {
            model_id: self.config.default_model.clone(),
            fallback_model_id: None,
            temperature: Some(0.1),
            max_tokens: Some(4096),
            top_p: Some(0.95),
            frequency_penalty: None,
            presence_penalty: None,
            max_cost_per_request: None,
        };

        match task_models {
            Some(configs) => match task_type {
                TaskType::EnrichmentClass => configs.enrichment_class.clone().unwrap_or(default_config),
                TaskType::EnrichmentMethod => configs.enrichment_method.clone().unwrap_or(default_config),
                TaskType::EnrichmentModule => configs.enrichment_module.clone().unwrap_or(default_config),
                TaskType::CypherGeneration => configs.cypher_generation.clone().unwrap_or(default_config),
                TaskType::SystemPromptGeneration => configs.system_prompt_generation.clone().unwrap_or(default_config),
                TaskType::FeatureSuggestion => configs.feature_suggestion.clone().unwrap_or(default_config),
                TaskType::RuleSuggestion => configs.rule_suggestion.clone().unwrap_or(default_config),
            },
            None => default_config,
        }
    }

    /// Calculate cost based on model and usage
    fn calculate_cost(&self, model_id: &str, usage: &OpenRouterUsage) -> f64 {
        // Cost per 1M tokens (approximate, actual costs from OpenRouter API)
        let (input_cost, output_cost) = match model_id {
            m if m.contains("claude-3.5-sonnet") => (3.0, 15.0),
            m if m.contains("gpt-4o-mini") => (0.15, 0.60),
            m if m.contains("gpt-4o") => (2.50, 10.0),
            m if m.contains("gemini-2.0-flash") => (0.075, 0.30),
            m if m.contains("llama-3.1-70b") => (0.50, 0.50),
            m if m.contains("deepseek-coder") => (0.14, 0.28),
            _ => (1.0, 2.0), // Default estimate
        };

        let input_cost_usd = (usage.prompt_tokens as f64 / 1_000_000.0) * input_cost;
        let output_cost_usd = (usage.completion_tokens as f64 / 1_000_000.0) * output_cost;

        input_cost_usd + output_cost_usd
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TaskType {
    EnrichmentClass,
    EnrichmentMethod,
    EnrichmentModule,
    CypherGeneration,
    SystemPromptGeneration,
    FeatureSuggestion,
    RuleSuggestion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenRouterRequest {
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    presence_penalty: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenRouterResponse {
    model: String,
    choices: Vec<OpenRouterChoice>,
    usage: OpenRouterUsage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenRouterChoice {
    message: ChatMessage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenRouterUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenRouterError {
    error: OpenRouterErrorDetail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenRouterErrorDetail {
    message: String,
    #[serde(rename = "type")]
    error_type: String,
}

/// Legacy provider trait (for backward compatibility)
pub trait LLMProvider: Send + Sync {
    async fn generate(
        &self,
        prompt: &str,
        config: GenerationConfig,
    ) -> Result<GenerationResponse>;
}

/// Factory to create LLM provider
/// Preferred: Use OpenRouterClient directly for unified access
pub fn create_llm_provider(config: &EnrichmentConfig) -> Result<Arc<OpenRouterClient>> {
    Ok(Arc::new(OpenRouterClient::new(config.openrouter.clone())?))
}
```

### Environment Variable Substitution

```rust
pub fn load_config(path: &Path) -> Result<EnrichmentConfig> {
    let content = std::fs::read_to_string(path)?;

    // Substitute environment variables
    let substituted = substitute_env_vars(&content)?;

    // Parse based on extension
    let config: EnrichmentConfig = if path.extension() == Some(OsStr::new("toml")) {
        toml::from_str(&substituted)?
    } else if path.extension() == Some(OsStr::new("yaml")) ||
              path.extension() == Some(OsStr::new("yml")) {
        serde_yaml::from_str(&substituted)?
    } else {
        return Err(anyhow!("Unsupported config format. Use .toml or .yaml"));
    };

    Ok(config)
}

fn substitute_env_vars(content: &str) -> Result<String> {
    let re = Regex::new(r"\$\{([A-Z_][A-Z0-9_]*)\}").unwrap();

    let result = re.replace_all(content, |caps: &regex::Captures| {
        let var_name = &caps[1];
        std::env::var(var_name)
            .unwrap_or_else(|_| panic!("Environment variable {} not set", var_name))
    });

    Ok(result.to_string())
}
```

---

## Next Steps

1. ✅ **Review enrichment viewpoints** - Are all important aspects covered?
2. ✅ **Update AST_PARSING_AND_EMBEDDING_SPEC.md** - Integrate enrichment step
3. ✅ **Implement enrichment pipeline** in Rust
4. ✅ **Design LLM prompt templates** for each entity type
5. ✅ **Build caching layer** to reduce costs
6. ✅ **Create cost estimation tool** for user transparency
7. ✅ **Update embedding pipeline** to use enriched data
