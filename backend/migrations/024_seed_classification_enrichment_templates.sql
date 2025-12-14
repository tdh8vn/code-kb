-- Migration: Seed 13 Default Enrichment Templates for Classification-Based Selection
-- Task: P9-040 - Two-Step Enrichment System
-- Description: Insert default enrichment templates that apply to specific node_classifications
-- Date: 2025-12-12
-- Reference: ipa/09-enrichment-mapping.md

-- ============================================================================
-- TEMPLATE 1: TMPL_BASE (Base Template for Low Priority Nodes)
-- Applies to: All nodes with Low priority (Utility, Unknown, etc.)
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-base-v1',
    'Class',
    'Base Enrichment Template',
    '1.0',
    'Minimal enrichment for utility classes, helpers, and unclassified nodes. Extracts basic purpose, layer, and responsibilities.',
    '# Task: Extract basic information for documentation

## Source Code
```{{language}}
{{source_code}}
```

## Context
- Name: {{name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Classification: {{node_classification}}

## Instructions
Extract minimal documentation information:
1. **purpose**: What is the main purpose? (1-2 sentences)
2. **layer**: Which architectural layer? (Presentation, Application, Domain, Infrastructure, Shared)
3. **responsibilities**: List 1-5 main responsibilities

Return ONLY valid JSON.',
    '[
        {"field_name": "purpose", "field_type": "String", "description": "Main purpose (1-2 sentences)", "is_required": true},
        {"field_name": "layer", "field_type": {"Enum": ["Presentation", "Application", "Domain", "Infrastructure", "Shared"]}, "description": "Architectural layer", "is_required": true},
        {"field_name": "responsibilities", "field_type": {"Array": "String"}, "description": "Main responsibilities (1-5 items)", "is_required": false}
    ]',
    '["Utility", "Factory", "Mapper", "Unknown"]',
    100
);

-- ============================================================================
-- TEMPLATE 2: TMPL_ENTITY (Entity Classes)
-- Applies to: ClassType.Entity, StructType.Entity
-- Target Documents: 04-Database Design, 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-entity-v1',
    'Class',
    'Entity Enrichment Template',
    '1.0',
    'Comprehensive enrichment for Entity/ORM classes. Extracts database schema, columns, relationships, indexes, and audit fields for database design documentation.',
    '# Task: Analyze Entity for Database Design Documentation

## Project Context
{{system_prompt}}

## Entity Source Code
```{{language}}
{{source_code}}
```

## Context
- Entity Name: {{name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Parent Class: {{extends_class}}
- Interfaces: {{implements_interfaces}}
- Annotations: {{annotations}}

## Instructions
Extract database schema information:

1. **table_name**: Database table name (from annotation or convention)
2. **table_type**: Master, Transaction, Log, Archive, Mapping, or System
3. **table_description**: Purpose of this table
4. **columns**: Array of column definitions with:
   - field_name (Java/code name)
   - column_name (DB column name)
   - data_type (code type)
   - sql_type (database type)
   - nullable, default_value
   - is_primary_key, is_foreign_key
   - references (if FK)
   - description
5. **primary_key**: Columns and type (Single, Composite, UUID, Sequence)
6. **foreign_keys**: FK definitions with relationships (OneToOne, OneToMany, ManyToOne, ManyToMany)
7. **indexes**: Suggested indexes with columns, type (BTREE, HASH), uniqueness
8. **constraints**: UNIQUE, CHECK constraints
9. **audit_fields**: has_created_at, has_updated_at, has_soft_delete

Return ONLY valid JSON matching the schema.',
    '[
        {"field_name": "table_name", "field_type": "String", "description": "Database table name", "is_required": true},
        {"field_name": "table_type", "field_type": {"Enum": ["Master", "Transaction", "Log", "Archive", "Mapping", "System"]}, "description": "Table type", "is_required": true},
        {"field_name": "table_description", "field_type": "String", "description": "Table description", "is_required": true},
        {"field_name": "columns", "field_type": {"Array": {"Object": {"field_name": "String", "column_name": "String", "data_type": "String", "sql_type": "String", "nullable": "Boolean", "is_primary_key": "Boolean", "description": "String"}}}, "description": "Column definitions", "is_required": true},
        {"field_name": "primary_key", "field_type": {"Object": {"columns": {"Array": "String"}, "type": "String"}}, "description": "Primary key info", "is_required": true},
        {"field_name": "foreign_keys", "field_type": {"Array": {"Object": {"column": "String", "references_table": "String", "relationship": "String"}}}, "description": "Foreign key definitions", "is_required": false},
        {"field_name": "indexes", "field_type": {"Array": {"Object": {"name": "String", "columns": {"Array": "String"}, "is_unique": "Boolean"}}}, "description": "Index suggestions", "is_required": false},
        {"field_name": "audit_fields", "field_type": {"Object": {"has_created_at": "Boolean", "has_updated_at": "Boolean", "has_soft_delete": "Boolean"}}, "description": "Audit field presence", "is_required": false}
    ]',
    '["Entity"]',
    10
);

-- ============================================================================
-- TEMPLATE 3: TMPL_DTO (DTO Classes)
-- Applies to: ClassType.DTO, StructType.DTO
-- Target Documents: 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-dto-v1',
    'Class',
    'DTO Enrichment Template',
    '1.0',
    'Enrichment for Data Transfer Objects. Extracts field definitions, validation rules, and API usage for interface documentation.',
    '# Task: Analyze DTO for Interface Design Documentation

## DTO Source Code
```{{language}}
{{source_code}}
```

## Context
- DTO Name: {{name}}
- File: {{file_path}}
- Annotations: {{annotations}}

## Instructions
Extract DTO schema information:

1. **dto_type**: Request, Response, Both, or Internal
2. **used_by_apis**: List of API endpoints that use this DTO (if detectable)
3. **fields**: Array of field definitions with:
   - field_name (code name)
   - json_name (serialized name)
   - data_type
   - required, nullable
   - description
   - example value
   - validation rules (min_length, max_length, pattern, format)
4. **nested_types**: Referenced DTOs
5. **maps_to_entity**: Entity class this DTO maps to (if applicable)

Return ONLY valid JSON.',
    '[
        {"field_name": "dto_type", "field_type": {"Enum": ["Request", "Response", "Both", "Internal"]}, "description": "DTO usage type", "is_required": true},
        {"field_name": "used_by_apis", "field_type": {"Array": "String"}, "description": "APIs using this DTO", "is_required": false},
        {"field_name": "fields", "field_type": {"Array": {"Object": {"field_name": "String", "json_name": "String", "data_type": "String", "required": "Boolean", "description": "String", "example": "String"}}}, "description": "Field definitions", "is_required": true},
        {"field_name": "nested_types", "field_type": {"Array": "String"}, "description": "Referenced DTOs", "is_required": false},
        {"field_name": "maps_to_entity", "field_type": "String", "description": "Mapped entity class", "is_required": false}
    ]',
    '["DTO"]',
    20
);

-- ============================================================================
-- TEMPLATE 4: TMPL_SERVICE (Service Classes)
-- Applies to: ClassType.Service
-- Target Documents: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-service-v1',
    'Class',
    'Service Enrichment Template',
    '1.0',
    'Enrichment for Service classes. Extracts business responsibilities, dependencies, transaction handling, and design patterns.',
    '# Task: Analyze Service for Module Design Documentation

## Project Context
{{system_prompt}}

## Service Source Code
```{{language}}
{{source_code}}
```

## Context
- Service Name: {{name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Annotations: {{annotations}}

## Instructions
Extract service information:

1. **service_type**: DomainService, ApplicationService, or InfrastructureService
2. **business_purpose**: What business problem does this solve?
3. **responsibilities**: List of main responsibilities
4. **dependencies**: Injected dependencies with their purpose
5. **transaction_handling**: Is it transactional? Propagation? Isolation?
6. **is_stateless**: Is the service stateless?
7. **design_patterns**: Design patterns used
8. **business_rules**: Business rules implemented
9. **feature_code**: Which feature does this belong to?

Return ONLY valid JSON.',
    '[
        {"field_name": "service_type", "field_type": {"Enum": ["DomainService", "ApplicationService", "InfrastructureService"]}, "description": "Service type", "is_required": true},
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose", "is_required": true},
        {"field_name": "responsibilities", "field_type": {"Array": "String"}, "description": "Main responsibilities", "is_required": true},
        {"field_name": "dependencies", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "purpose": "String"}}}, "description": "Injected dependencies", "is_required": false},
        {"field_name": "transaction_handling", "field_type": {"Object": {"is_transactional": "Boolean", "propagation": "String", "isolation": "String"}}, "description": "Transaction config", "is_required": false},
        {"field_name": "is_stateless", "field_type": "Boolean", "description": "Is stateless", "is_required": true},
        {"field_name": "design_patterns", "field_type": {"Array": "String"}, "description": "Design patterns", "is_required": false},
        {"field_name": "business_rules", "field_type": {"Array": "String"}, "description": "Business rules", "is_required": false},
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": false}
    ]',
    '["Service"]',
    15
);

-- ============================================================================
-- TEMPLATE 5: TMPL_API_CONTROLLER (Controller Classes)
-- Applies to: ClassType.Controller
-- Target Documents: 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-api-controller-v1',
    'Class',
    'API Controller Enrichment Template',
    '1.0',
    'Enrichment for REST/GraphQL Controllers. Extracts API overview, base path, authentication, rate limiting, and endpoint summary.',
    '# Task: Analyze API Controller for Interface Design Documentation

## Controller Source Code
```{{language}}
{{source_code}}
```

## Context
- Controller Name: {{name}}
- File: {{file_path}}
- Annotations: {{annotations}}

## Instructions
Extract API controller information:

1. **api_type**: REST, GraphQL, gRPC, or WebSocket
2. **base_path**: Base URL path for this controller
3. **api_version**: API version if specified
4. **authentication**: Required auth type (None, JWT, APIKey, OAuth2, Basic)
5. **rate_limiting**: Rate limit config if any
6. **endpoints_summary**: Count of endpoints by HTTP method
7. **description**: Brief description of this API resource
8. **feature_code**: Which feature does this controller serve?

Return ONLY valid JSON.',
    '[
        {"field_name": "api_type", "field_type": {"Enum": ["REST", "GraphQL", "gRPC", "WebSocket"]}, "description": "API type", "is_required": true},
        {"field_name": "base_path", "field_type": "String", "description": "Base URL path", "is_required": true},
        {"field_name": "api_version", "field_type": "String", "description": "API version", "is_required": false},
        {"field_name": "authentication", "field_type": {"Object": {"type": {"Enum": ["None", "JWT", "APIKey", "OAuth2", "Basic"]}, "required": "Boolean"}}, "description": "Auth requirements", "is_required": false},
        {"field_name": "rate_limiting", "field_type": {"Object": {"enabled": "Boolean", "limit": "String"}}, "description": "Rate limiting", "is_required": false},
        {"field_name": "endpoints_summary", "field_type": {"Object": {"total": "Integer", "get": "Integer", "post": "Integer", "put": "Integer", "delete": "Integer"}}, "description": "Endpoint counts", "is_required": false},
        {"field_name": "description", "field_type": "String", "description": "API resource description", "is_required": true},
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": false}
    ]',
    '["Controller"]',
    11
);

-- ============================================================================
-- TEMPLATE 6: TMPL_API_ENDPOINT (API Handler Methods)
-- Applies to: Method.APIHandler
-- Target Documents: 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-api-endpoint-v1',
    'Method',
    'API Endpoint Enrichment Template',
    '1.0',
    'Detailed enrichment for API endpoints. Extracts HTTP method, path, parameters, request/response schemas, error codes.',
    '# Task: Analyze API Endpoint for Interface Design Documentation

## Endpoint Source Code
```{{language}}
{{source_code}}
```

## Context
- Method Name: {{name}}
- Controller: {{class_name}}
- File: {{file_path}}
- Annotations: {{annotations}}

## Instructions
Extract API endpoint details:

1. **http_method**: GET, POST, PUT, PATCH, DELETE
2. **path**: Full endpoint path
3. **summary**: Brief summary (for OpenAPI)
4. **description**: Detailed description
5. **path_parameters**: Path params with name, type, description
6. **query_parameters**: Query params with name, type, required, default
7. **request_body**: Required?, content_type, schema_ref
8. **responses**: Success responses with status_code, description, schema
9. **error_responses**: Error codes with status, error_code, description
10. **authentication**: Required roles/permissions

Return ONLY valid JSON.',
    '[
        {"field_name": "http_method", "field_type": {"Enum": ["GET", "POST", "PUT", "PATCH", "DELETE"]}, "description": "HTTP method", "is_required": true},
        {"field_name": "path", "field_type": "String", "description": "Endpoint path", "is_required": true},
        {"field_name": "summary", "field_type": "String", "description": "Brief summary", "is_required": true},
        {"field_name": "description", "field_type": "String", "description": "Detailed description", "is_required": false},
        {"field_name": "path_parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Path parameters", "is_required": false},
        {"field_name": "query_parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "required": "Boolean", "default": "String"}}}, "description": "Query parameters", "is_required": false},
        {"field_name": "request_body", "field_type": {"Object": {"required": "Boolean", "content_type": "String", "schema_ref": "String"}}, "description": "Request body", "is_required": false},
        {"field_name": "responses", "field_type": {"Array": {"Object": {"status_code": "Integer", "description": "String", "schema_ref": "String"}}}, "description": "Success responses", "is_required": true},
        {"field_name": "error_responses", "field_type": {"Array": {"Object": {"status_code": "Integer", "error_code": "String", "description": "String"}}}, "description": "Error responses", "is_required": false},
        {"field_name": "authentication", "field_type": {"Object": {"required": "Boolean", "roles": {"Array": "String"}}}, "description": "Auth requirements", "is_required": false}
    ]',
    '["APIHandler"]',
    12
);

-- ============================================================================
-- TEMPLATE 7: TMPL_SCREEN (View/UI Classes)
-- Applies to: ClassType.View
-- Target Documents: 03-Screen Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-screen-v1',
    'Class',
    'Screen/View Enrichment Template',
    '1.0',
    'Enrichment for UI screens/views. Extracts screen ID, type, route, components, form fields, actions, and data sources.',
    '# Task: Analyze Screen/View for Screen Design Documentation

## View Source Code
```{{language}}
{{source_code}}
```

## Context
- View Name: {{name}}
- File: {{file_path}}

## Instructions
Extract screen design information:

1. **screen_id**: Unique screen identifier
2. **screen_name**: Display name (en, jp)
3. **screen_type**: List, Detail, Form, Dashboard, Dialog, Wizard, Report
4. **url_route**: URL route path
5. **parent_screen**: Parent screen if hierarchical
6. **access_level**: Public, Authenticated, RoleRequired
7. **required_roles**: Required roles if access_level is RoleRequired
8. **components**: UI components with id, type, label
9. **form_fields**: Form fields with id, type, label, required, validation
10. **actions**: User actions with id, type, label, navigation_target
11. **data_source**: API endpoint or service used

Return ONLY valid JSON.',
    '[
        {"field_name": "screen_id", "field_type": "String", "description": "Screen identifier", "is_required": true},
        {"field_name": "screen_name", "field_type": {"Object": {"en": "String", "jp": "String"}}, "description": "Display name", "is_required": true},
        {"field_name": "screen_type", "field_type": {"Enum": ["List", "Detail", "Form", "Dashboard", "Dialog", "Wizard", "Report"]}, "description": "Screen type", "is_required": true},
        {"field_name": "url_route", "field_type": "String", "description": "URL route", "is_required": false},
        {"field_name": "access_level", "field_type": {"Enum": ["Public", "Authenticated", "RoleRequired"]}, "description": "Access level", "is_required": true},
        {"field_name": "required_roles", "field_type": {"Array": "String"}, "description": "Required roles", "is_required": false},
        {"field_name": "components", "field_type": {"Array": {"Object": {"component_id": "String", "component_type": "String", "label": "String"}}}, "description": "UI components", "is_required": false},
        {"field_name": "form_fields", "field_type": {"Array": {"Object": {"field_id": "String", "input_type": "String", "label": "String", "required": "Boolean"}}}, "description": "Form fields", "is_required": false},
        {"field_name": "actions", "field_type": {"Array": {"Object": {"action_id": "String", "action_type": "String", "label": "String"}}}, "description": "User actions", "is_required": false},
        {"field_name": "data_source", "field_type": "String", "description": "Data source API", "is_required": false}
    ]',
    '["View"]',
    30
);

-- ============================================================================
-- TEMPLATE 8: TMPL_BATCH (Batch Job Classes)
-- Applies to: ClassType.BatchJob
-- Target Documents: 06-Batch Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-batch-v1',
    'Class',
    'Batch Job Enrichment Template',
    '1.0',
    'Enrichment for batch jobs. Extracts job type, schedule, input/output, processing config, steps, error handling, recovery.',
    '# Task: Analyze Batch Job for Batch Design Documentation

## Batch Job Source Code
```{{language}}
{{source_code}}
```

## Context
- Job Name: {{name}}
- File: {{file_path}}
- Annotations: {{annotations}}

## Instructions
Extract batch job information:

1. **job_id**: Unique job identifier
2. **job_name**: Human-readable name
3. **job_type**: Extract, Transform, Load, Report, Cleanup, Sync, Notification
4. **schedule**: Cron expression, interval, or triggered
5. **priority**: Critical, High, Normal, Low
6. **dependencies**: Other jobs that must run first
7. **input**: Input sources (type, source, description)
8. **output**: Output targets (type, target, description)
9. **processing**: batch_size, parallel_threads, estimated_duration
10. **steps**: Processing steps with step_number, name, type, description
11. **error_handling**: on_error (Stop, Skip, Retry), max_retries, alert_on_failure
12. **recovery**: checkpoint_enabled, restart_strategy

Return ONLY valid JSON.',
    '[
        {"field_name": "job_id", "field_type": "String", "description": "Job identifier", "is_required": true},
        {"field_name": "job_name", "field_type": "String", "description": "Job name", "is_required": true},
        {"field_name": "job_type", "field_type": {"Enum": ["Extract", "Transform", "Load", "Report", "Cleanup", "Sync", "Notification"]}, "description": "Job type", "is_required": true},
        {"field_name": "schedule", "field_type": {"Object": {"type": {"Enum": ["Cron", "Interval", "Triggered", "Manual"]}, "expression": "String", "timezone": "String"}}, "description": "Schedule config", "is_required": false},
        {"field_name": "priority", "field_type": {"Enum": ["Critical", "High", "Normal", "Low"]}, "description": "Job priority", "is_required": true},
        {"field_name": "input", "field_type": {"Array": {"Object": {"type": "String", "source": "String", "description": "String"}}}, "description": "Input sources", "is_required": false},
        {"field_name": "output", "field_type": {"Array": {"Object": {"type": "String", "target": "String", "description": "String"}}}, "description": "Output targets", "is_required": false},
        {"field_name": "steps", "field_type": {"Array": {"Object": {"step_number": "Integer", "step_name": "String", "description": "String"}}}, "description": "Processing steps", "is_required": true},
        {"field_name": "error_handling", "field_type": {"Object": {"on_error": {"Enum": ["Stop", "Skip", "Retry"]}, "max_retries": "Integer", "alert_on_failure": "Boolean"}}, "description": "Error handling", "is_required": false}
    ]',
    '["BatchJob"]',
    40
);

-- ============================================================================
-- TEMPLATE 9: TMPL_ERROR (Exception Classes)
-- Applies to: ClassType.Exception
-- Target Documents: 08-Error Handling
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-error-v1',
    'Class',
    'Exception Enrichment Template',
    '1.0',
    'Enrichment for exception classes. Extracts error code, category, HTTP status, messages, handling, and logging config.',
    '# Task: Analyze Exception for Error Handling Documentation

## Exception Source Code
```{{language}}
{{source_code}}
```

## Context
- Exception Name: {{name}}
- File: {{file_path}}
- Parent Class: {{extends_class}}

## Instructions
Extract error information:

1. **error_code**: Unique error code (if defined)
2. **error_category**: Validation, Authentication, Authorization, Business, NotFound, Conflict, System, External
3. **http_status**: Corresponding HTTP status code
4. **severity**: Critical, High, Medium, Low
5. **messages**: User message (en, jp) and technical message
6. **handling**: should_retry, recovery_action, requires_alert
7. **logging**: log_level (ERROR, WARN, INFO), include_stack_trace
8. **parent_exception**: Parent exception class

Return ONLY valid JSON.',
    '[
        {"field_name": "error_code", "field_type": "String", "description": "Error code", "is_required": false},
        {"field_name": "error_category", "field_type": {"Enum": ["Validation", "Authentication", "Authorization", "Business", "NotFound", "Conflict", "System", "External"]}, "description": "Error category", "is_required": true},
        {"field_name": "http_status", "field_type": "Integer", "description": "HTTP status code", "is_required": false},
        {"field_name": "severity", "field_type": {"Enum": ["Critical", "High", "Medium", "Low"]}, "description": "Error severity", "is_required": true},
        {"field_name": "messages", "field_type": {"Object": {"user_message": {"Object": {"en": "String", "jp": "String"}}, "technical_message": "String"}}, "description": "Error messages", "is_required": false},
        {"field_name": "handling", "field_type": {"Object": {"should_retry": "Boolean", "recovery_action": "String", "requires_alert": "Boolean"}}, "description": "Handling config", "is_required": false},
        {"field_name": "logging", "field_type": {"Object": {"log_level": {"Enum": ["ERROR", "WARN", "INFO"]}, "include_stack_trace": "Boolean"}}, "description": "Logging config", "is_required": false},
        {"field_name": "parent_exception", "field_type": "String", "description": "Parent exception", "is_required": false}
    ]',
    '["Exception"]',
    50
);

-- ============================================================================
-- TEMPLATE 10: TMPL_ERROR_ENUM (Error Code Enums)
-- Applies to: EnumType.ErrorCodeEnum
-- Target Documents: 08-Error Handling, 04-Database
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-error-enum-v1',
    'Class',
    'Error Code Enum Enrichment Template',
    '1.0',
    'Enrichment for error code enumerations. Extracts error codes with categories, HTTP status, and messages.',
    '# Task: Analyze Error Code Enum for Error Documentation

## Enum Source Code
```{{language}}
{{source_code}}
```

## Context
- Enum Name: {{name}}
- File: {{file_path}}

## Instructions
Extract error code enum information:

1. **prefix**: Common prefix for error codes (e.g., "ERR_", "E_")
2. **values**: Array of error code definitions:
   - code: Enum constant name
   - value: String/numeric value
   - category: Error category
   - http_status: HTTP status code
   - message_en: English message
   - message_jp: Japanese message
   - description: Technical description

Return ONLY valid JSON.',
    '[
        {"field_name": "prefix", "field_type": "String", "description": "Error code prefix", "is_required": false},
        {"field_name": "values", "field_type": {"Array": {"Object": {"code": "String", "value": "String", "category": "String", "http_status": "Integer", "message_en": "String", "message_jp": "String", "description": "String"}}}, "description": "Error code values", "is_required": true}
    ]',
    '["ErrorCodeEnum"]',
    51
);

-- ============================================================================
-- TEMPLATE 11: TMPL_STATUS_ENUM (Status/Type Enums)
-- Applies to: EnumType.StatusEnum, EnumType.TypeEnum
-- Target Documents: 04-Database
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-status-enum-v1',
    'Class',
    'Status/Type Enum Enrichment Template',
    '1.0',
    'Enrichment for status and type enumerations. Extracts enum values with display names and database mapping.',
    '# Task: Analyze Status/Type Enum for Database Documentation

## Enum Source Code
```{{language}}
{{source_code}}
```

## Context
- Enum Name: {{name}}
- File: {{file_path}}

## Instructions
Extract enum information:

1. **enum_type**: Status, Type, Category, or Flag
2. **persisted_as**: String, Integer, or None
3. **code_table_name**: Database code table name (if applicable)
4. **values**: Array of enum values:
   - code: Enum constant
   - value: Persisted value (string or int)
   - display_name_en: English display name
   - display_name_jp: Japanese display name
   - description: Value description
   - sort_order: Display order
   - is_default: Is this the default value?

Return ONLY valid JSON.',
    '[
        {"field_name": "enum_type", "field_type": {"Enum": ["Status", "Type", "Category", "Flag"]}, "description": "Enum type", "is_required": true},
        {"field_name": "persisted_as", "field_type": {"Enum": ["String", "Integer", "None"]}, "description": "Persistence type", "is_required": true},
        {"field_name": "code_table_name", "field_type": "String", "description": "Database code table", "is_required": false},
        {"field_name": "values", "field_type": {"Array": {"Object": {"code": "String", "value": "String", "display_name_en": "String", "display_name_jp": "String", "sort_order": "Integer", "is_default": "Boolean"}}}, "description": "Enum values", "is_required": true}
    ]',
    '["StatusEnum", "TypeEnum"]',
    60
);

-- ============================================================================
-- TEMPLATE 12: TMPL_BUSINESS_METHOD (Business Logic Methods)
-- Applies to: Method.BusinessLogic
-- Target Documents: 02-Module Design, 07-Process Flow
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-business-method-v1',
    'Method',
    'Business Method Enrichment Template',
    '1.0',
    'Enrichment for business logic methods. Extracts parameters, logic steps, business rules, side effects, and error scenarios.',
    '# Task: Analyze Business Method for Module/Process Documentation

## Project Context
{{system_prompt}}

## Method Source Code
```{{language}}
{{source_code}}
```

## Context
- Method Name: {{name}}
- Class: {{class_name}}
- File: {{file_path}}
- Signature: {{signature}}

## Instructions
Extract business method details:

1. **business_purpose**: What business operation does this perform?
2. **parameters**: Input parameters with name, type, description
3. **return_type**: Return type and description
4. **throws**: Exceptions that can be thrown
5. **logic_steps**: Step-by-step description of the logic
6. **business_rules**: Business rules implemented
7. **side_effects**: Database writes, API calls, events emitted
8. **error_scenarios**: Possible error conditions and handling
9. **feature_code**: Which feature does this belong to?

Return ONLY valid JSON.',
    '[
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose", "is_required": true},
        {"field_name": "parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Input parameters", "is_required": false},
        {"field_name": "return_type", "field_type": "String", "description": "Return type", "is_required": false},
        {"field_name": "throws", "field_type": {"Array": "String"}, "description": "Thrown exceptions", "is_required": false},
        {"field_name": "logic_steps", "field_type": {"Array": {"Object": {"step_number": "Integer", "description": "String", "pseudo_code": "String"}}}, "description": "Logic steps", "is_required": true},
        {"field_name": "business_rules", "field_type": {"Array": "String"}, "description": "Business rules", "is_required": false},
        {"field_name": "side_effects", "field_type": {"Array": {"Object": {"type": "String", "description": "String"}}}, "description": "Side effects", "is_required": false},
        {"field_name": "error_scenarios", "field_type": {"Array": {"Object": {"scenario": "String", "exception": "String", "handling": "String"}}}, "description": "Error scenarios", "is_required": false},
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": false}
    ]',
    '["BusinessLogic"]',
    25
);

-- ============================================================================
-- TEMPLATE 13: TMPL_MODULE (Module/Package)
-- Applies to: All Module classifications
-- Target Documents: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-module-v1',
    'Module',
    'Module Enrichment Template',
    '1.0',
    'Enrichment for modules/packages. Extracts business capability, responsibilities, public API, dependencies, and cohesion.',
    '# Task: Analyze Module for Module Design Documentation

## Module Context
- Module Name: {{name}}
- Full Path: {{file_path}}
- Exports: {{exports}}

## Instructions
Extract module information:

1. **business_capability**: What business capability does this module provide?
2. **responsibilities**: List of module responsibilities
3. **public_api**: Public exports with name, type, description
4. **dependencies**: Module dependencies with purpose
5. **cohesion**: High, Medium, or Low cohesion level
6. **feature_codes**: Features this module supports

Return ONLY valid JSON.',
    '[
        {"field_name": "business_capability", "field_type": "String", "description": "Business capability", "is_required": true},
        {"field_name": "responsibilities", "field_type": {"Array": "String"}, "description": "Module responsibilities", "is_required": true},
        {"field_name": "public_api", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Public API exports", "is_required": false},
        {"field_name": "dependencies", "field_type": {"Array": {"Object": {"module": "String", "purpose": "String"}}}, "description": "Module dependencies", "is_required": false},
        {"field_name": "cohesion", "field_type": {"Enum": ["High", "Medium", "Low"]}, "description": "Cohesion level", "is_required": true},
        {"field_name": "feature_codes", "field_type": {"Array": "String"}, "description": "Supported features", "is_required": false}
    ]',
    '["DomainModule", "InfraModule", "APIModule", "UIModule", "DataModule", "UtilModule", "ConfigModule", "Unknown"]',
    70
);

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Count default enrichment templates
SELECT COUNT(*) as total_default_templates FROM default_enrichment_templates;

-- List all templates with their classifications
SELECT id, entity_type, template_name, node_classifications, display_order
FROM default_enrichment_templates
ORDER BY display_order;

-- Verify classification templates exist
SELECT id, node_type, template_name, is_system
FROM classification_templates
WHERE is_system = TRUE;
