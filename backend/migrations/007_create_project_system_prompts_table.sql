-- Migration: Create project_system_prompts table
-- Task: P5-021 - ProjectSystemPrompt schema (MySQL)
-- Description: Stores Claude.MD-style system prompts for each project
-- Date: 2025-12-08

-- ============================================================================
-- TABLE: project_system_prompts
-- Purpose: Store project-specific system prompts for LLM code analysis
-- ============================================================================

CREATE TABLE IF NOT EXISTS project_system_prompts (
    -- Primary key
    id CHAR(36) NOT NULL PRIMARY KEY,

    -- Foreign key to projects table
    project_id CHAR(36) NOT NULL,

    -- Versioning
    version VARCHAR(20) NOT NULL DEFAULT '1.0',

    -- Content (Markdown format)
    content LONGTEXT NOT NULL,

    -- Creation method
    creation_method ENUM('Template', 'LLMGenerated', 'Manual', 'Hybrid') NOT NULL DEFAULT 'Manual',

    -- Template reference (if created from template)
    template_id VARCHAR(100) DEFAULT NULL,

    -- LLM model used for generation (if any)
    generated_by_model VARCHAR(100) DEFAULT NULL,

    -- User who last edited (nullable for system-generated)
    last_edited_by CHAR(36) DEFAULT NULL,

    -- Hash of codebase when prompt was generated (for staleness detection)
    codebase_hash VARCHAR(64) DEFAULT NULL,

    -- Is this the active prompt for enrichment?
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Foreign key constraints
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    FOREIGN KEY (last_edited_by) REFERENCES users(id) ON DELETE SET NULL,

    -- Indexes
    INDEX idx_project_active (project_id, is_active),
    INDEX idx_project_version (project_id, version),
    INDEX idx_creation_method (creation_method)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================================================
-- TABLE: system_prompt_templates
-- Purpose: Store default system prompt templates (5 types)
-- ============================================================================

CREATE TABLE IF NOT EXISTS system_prompt_templates (
    -- Primary key
    id VARCHAR(50) NOT NULL PRIMARY KEY,

    -- Template metadata
    name VARCHAR(100) NOT NULL,
    description TEXT NOT NULL,

    -- Template content (Handlebars/Mustache format)
    template_content LONGTEXT NOT NULL,

    -- Template category
    category ENUM('web-app', 'backend-service', 'library', 'microservices', 'monolith', 'custom') NOT NULL,

    -- Template variables (JSON array of variable names)
    variables JSON NOT NULL DEFAULT '[]',

    -- Is this a system-provided template?
    is_system BOOLEAN NOT NULL DEFAULT FALSE,

    -- Display order
    display_order INT NOT NULL DEFAULT 0,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Indexes
    INDEX idx_category (category),
    INDEX idx_display_order (display_order)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================================================
-- INSERT: Default system prompt templates
-- ============================================================================

INSERT INTO system_prompt_templates (id, name, description, template_content, category, variables, is_system, display_order)
VALUES
-- Web Application Template
('tpl-web-app', 'Web Application', 'Template for React, Vue, Angular and similar web applications',
'# Project: {{project_name}}

## System Description
{{description}}

## Architecture
- **Style**: Single Page Application (SPA)
- **Layers**: UI Components → State Management → API Services → Backend Integration
- **Key Patterns**: {{design_patterns}}

## Technology Stack
- **Languages**: {{languages}}
- **Frontend Framework**: {{frontend_framework}}
- **State Management**: {{state_management}}
- **Build Tools**: {{build_tools}}

## Business Features
{{#each features}}
### {{this.code}}: {{this.name}}
{{this.description}}
- **Criticality**: {{this.criticality}}
{{/each}}

## Code Conventions
{{#each conventions}}
- {{this}}
{{/each}}

## Special Instructions for Code Analysis
- Focus on component composition and prop drilling patterns
- Identify state management patterns and potential performance issues
- Look for accessibility (a11y) considerations
- Note any SEO-related patterns for SSR/SSG components

## Known Issues / Technical Debt
{{#each known_issues}}
- {{this}}
{{/each}}',
'web-app',
'["project_name", "description", "design_patterns", "languages", "frontend_framework", "state_management", "build_tools", "features", "conventions", "known_issues"]',
TRUE, 1),

-- Backend Service Template
('tpl-backend-service', 'Backend Service', 'Template for REST APIs, microservices, and backend applications',
'# Project: {{project_name}}

## System Description
{{description}}

## Architecture
- **Style**: {{architecture_style}}
- **Layers**: API Controllers → Services → Repositories → Database
- **Key Patterns**: {{design_patterns}}

## Technology Stack
- **Languages**: {{languages}}
- **Framework**: {{framework}}
- **Databases**: {{databases}}
- **Message Queues**: {{message_queues}}
- **External Services**: {{external_services}}

## Business Features
{{#each features}}
### {{this.code}}: {{this.name}}
{{this.description}}
- **Criticality**: {{this.criticality}}
{{/each}}

## API Design
- **API Style**: {{api_style}}
- **Authentication**: {{authentication}}
- **Rate Limiting**: {{rate_limiting}}

## Code Conventions
{{#each conventions}}
- {{this}}
{{/each}}

## Special Instructions for Code Analysis
- Identify service boundaries and dependencies
- Look for proper error handling and validation
- Note transaction management patterns
- Check for security considerations (input validation, auth, etc.)

## Known Issues / Technical Debt
{{#each known_issues}}
- {{this}}
{{/each}}',
'backend-service',
'["project_name", "description", "architecture_style", "design_patterns", "languages", "framework", "databases", "message_queues", "external_services", "features", "api_style", "authentication", "rate_limiting", "conventions", "known_issues"]',
TRUE, 2),

-- Library Template
('tpl-library', 'Library / SDK', 'Template for reusable libraries and SDKs',
'# Project: {{project_name}}

## System Description
{{description}}

## Library Type
- **Purpose**: {{library_purpose}}
- **Target Audience**: {{target_audience}}
- **API Style**: {{api_style}}

## Technology Stack
- **Languages**: {{languages}}
- **Build System**: {{build_system}}
- **Testing Framework**: {{testing_framework}}

## Public API
{{#each public_api}}
### {{this.name}}
{{this.description}}
{{/each}}

## Code Conventions
{{#each conventions}}
- {{this}}
{{/each}}

## Special Instructions for Code Analysis
- Focus on public API surface and documentation
- Identify breaking change risks
- Look for proper error handling and edge cases
- Note performance-critical paths
- Check for backwards compatibility patterns

## Known Issues / Technical Debt
{{#each known_issues}}
- {{this}}
{{/each}}',
'library',
'["project_name", "description", "library_purpose", "target_audience", "api_style", "languages", "build_system", "testing_framework", "public_api", "conventions", "known_issues"]',
TRUE, 3),

-- Microservices Template
('tpl-microservices', 'Microservices', 'Template for distributed microservices architecture',
'# Project: {{project_name}}

## System Description
{{description}}

## Architecture
- **Style**: Microservices
- **Communication**: {{communication_patterns}}
- **Service Discovery**: {{service_discovery}}
- **Key Patterns**: {{design_patterns}}

## Technology Stack
- **Languages**: {{languages}}
- **Frameworks**: {{frameworks}}
- **Databases**: {{databases}}
- **Message Brokers**: {{message_brokers}}
- **Container Platform**: {{container_platform}}

## Services
{{#each services}}
### {{this.name}}
- **Domain**: {{this.domain}}
- **Dependencies**: {{this.dependencies}}
{{/each}}

## Business Features
{{#each features}}
### {{this.code}}: {{this.name}}
{{this.description}}
- **Criticality**: {{this.criticality}}
- **Services Involved**: {{this.services}}
{{/each}}

## Code Conventions
{{#each conventions}}
- {{this}}
{{/each}}

## Special Instructions for Code Analysis
- Identify service boundaries and coupling
- Look for distributed transaction patterns
- Note circuit breaker and retry patterns
- Check for proper event-driven communication
- Identify potential single points of failure

## Known Issues / Technical Debt
{{#each known_issues}}
- {{this}}
{{/each}}',
'microservices',
'["project_name", "description", "communication_patterns", "service_discovery", "design_patterns", "languages", "frameworks", "databases", "message_brokers", "container_platform", "services", "features", "conventions", "known_issues"]',
TRUE, 4),

-- Monolith Template
('tpl-monolith', 'Monolith Application', 'Template for traditional monolithic applications',
'# Project: {{project_name}}

## System Description
{{description}}

## Architecture
- **Style**: Monolith ({{monolith_type}})
- **Layers**: {{layers}}
- **Key Patterns**: {{design_patterns}}

## Technology Stack
- **Languages**: {{languages}}
- **Framework**: {{framework}}
- **Databases**: {{databases}}
- **External Services**: {{external_services}}

## Module Structure
{{#each modules}}
### {{this.name}}
- **Purpose**: {{this.purpose}}
- **Dependencies**: {{this.dependencies}}
{{/each}}

## Business Features
{{#each features}}
### {{this.code}}: {{this.name}}
{{this.description}}
- **Criticality**: {{this.criticality}}
- **Modules**: {{this.modules}}
{{/each}}

## Code Conventions
{{#each conventions}}
- {{this}}
{{/each}}

## Special Instructions for Code Analysis
- Identify module boundaries and coupling
- Look for proper layering and separation of concerns
- Note any modular monolith patterns
- Check for database transaction boundaries
- Identify potential extraction candidates for future microservices

## Known Issues / Technical Debt
{{#each known_issues}}
- {{this}}
{{/each}}',
'monolith',
'["project_name", "description", "monolith_type", "layers", "design_patterns", "languages", "framework", "databases", "external_services", "modules", "features", "conventions", "known_issues"]',
TRUE, 5);

-- ============================================================================
-- COMMENTS
-- ============================================================================

-- Add comments for documentation
ALTER TABLE project_system_prompts COMMENT = 'Stores Claude.MD-style system prompts for LLM code analysis per project';
ALTER TABLE system_prompt_templates COMMENT = 'Default system prompt templates (web-app, backend-service, library, microservices, monolith)';
