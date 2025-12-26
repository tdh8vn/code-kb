-- Migration: Add Comprehensive Summary Field to All Classification-Based Templates
-- Task: Enhancement - Ensure all enrichment templates extract comprehensive summary
-- Description: Updates all default_enrichment_templates to include a detailed summary field
-- Date: 2025-12-19

-- ============================================================================
-- TEMPLATE 1: TMPL_BASE (Base Template for Utility Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Extract documentation for utility/helper class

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
Extract documentation information:

1. **purpose**: What is the main purpose? (1-2 sentences)
2. **layer**: Which architectural layer? (Presentation, Application, Domain, Infrastructure, Shared)
3. **responsibilities**: List 1-5 main responsibilities
4. **summary**: Comprehensive summary including:
   - Purpose and functionality of this utility class
   - Main methods/functions provided and their purposes
   - Usage patterns and examples
   - Thread safety considerations (if applicable)
   - Dependencies on other classes/modules
   - When and where this utility should be used

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "purpose", "field_type": "String", "description": "Main purpose (1-2 sentences)", "is_required": true},
        {"field_name": "layer", "field_type": {"Enum": ["Presentation", "Application", "Domain", "Infrastructure", "Shared"]}, "description": "Architectural layer", "is_required": true},
        {"field_name": "responsibilities", "field_type": {"Array": "String"}, "description": "Main responsibilities (1-5 items)", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: purpose, main methods, usage patterns, thread safety, dependencies, usage context (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-base-v1';

-- ============================================================================
-- TEMPLATE 2: TMPL_ENTITY (Entity Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Entity for Database Design Documentation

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
10. **summary**: Comprehensive summary including:
    - What data this entity represents in the business domain
    - Role in the domain model (master data, transaction data, mapping table, etc.)
    - Key relationships with other entities (1:N, N:M, etc.) and their business meaning
    - Business significance and when this data is created/updated
    - Important fields and their business meaning
    - Data lifecycle (how data flows in and out)

Return ONLY valid JSON matching the schema.',
    required_fields = '[
        {"field_name": "table_name", "field_type": "String", "description": "Database table name", "is_required": true},
        {"field_name": "table_type", "field_type": {"Enum": ["Master", "Transaction", "Log", "Archive", "Mapping", "System"]}, "description": "Table type", "is_required": true},
        {"field_name": "table_description", "field_type": "String", "description": "Table description", "is_required": true},
        {"field_name": "columns", "field_type": {"Array": {"Object": {"field_name": "String", "column_name": "String", "data_type": "String", "sql_type": "String", "nullable": "Boolean", "is_primary_key": "Boolean", "description": "String"}}}, "description": "Column definitions", "is_required": true},
        {"field_name": "primary_key", "field_type": {"Object": {"columns": {"Array": "String"}, "type": "String"}}, "description": "Primary key info", "is_required": true},
        {"field_name": "foreign_keys", "field_type": {"Array": {"Object": {"column": "String", "references_table": "String", "relationship": "String"}}}, "description": "Foreign key definitions", "is_required": false},
        {"field_name": "indexes", "field_type": {"Array": {"Object": {"name": "String", "columns": {"Array": "String"}, "is_unique": "Boolean"}}}, "description": "Index suggestions", "is_required": false},
        {"field_name": "audit_fields", "field_type": {"Object": {"has_created_at": "Boolean", "has_updated_at": "Boolean", "has_soft_delete": "Boolean"}}, "description": "Audit field presence", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business data represented, domain role, relationships with meaning, business significance, important fields, data lifecycle (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-entity-v1';

-- ============================================================================
-- TEMPLATE 3: TMPL_DTO (DTO Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze DTO for Interface Design Documentation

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
6. **summary**: Comprehensive summary including:
   - Purpose of this DTO (what data it transfers and why)
   - Whether it is Request DTO, Response DTO, or both
   - Which API endpoints use this DTO
   - Mapping relationship to Entity classes (if any)
   - Important validation rules and constraints
   - Field descriptions and their business meaning
   - Example use cases

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "dto_type", "field_type": {"Enum": ["Request", "Response", "Both", "Internal"]}, "description": "DTO usage type", "is_required": true},
        {"field_name": "used_by_apis", "field_type": {"Array": "String"}, "description": "APIs using this DTO", "is_required": false},
        {"field_name": "fields", "field_type": {"Array": {"Object": {"field_name": "String", "json_name": "String", "data_type": "String", "required": "Boolean", "description": "String", "example": "String"}}}, "description": "Field definitions", "is_required": true},
        {"field_name": "nested_types", "field_type": {"Array": "String"}, "description": "Referenced DTOs", "is_required": false},
        {"field_name": "maps_to_entity", "field_type": "String", "description": "Mapped entity class", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: purpose, request/response type, API endpoints, entity mapping, validation rules, field meanings, use cases (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-dto-v1';

-- ============================================================================
-- TEMPLATE 4: TMPL_SERVICE (Service Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Service for Module Design Documentation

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
10. **summary**: Comprehensive summary including:
    - Main business capability provided by this service
    - Key operations/methods and what they do
    - Dependencies (injected services, repositories) and their purposes
    - Transaction handling (transactional boundaries, propagation, isolation)
    - Business rules implemented within this service
    - Events or notifications published by this service
    - Error handling approach
    - Integration points with other services

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "service_type", "field_type": {"Enum": ["DomainService", "ApplicationService", "InfrastructureService"]}, "description": "Service type", "is_required": true},
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose", "is_required": true},
        {"field_name": "responsibilities", "field_type": {"Array": "String"}, "description": "Main responsibilities", "is_required": true},
        {"field_name": "dependencies", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "purpose": "String"}}}, "description": "Injected dependencies", "is_required": false},
        {"field_name": "transaction_handling", "field_type": {"Object": {"is_transactional": "Boolean", "propagation": "String", "isolation": "String"}}, "description": "Transaction config", "is_required": false},
        {"field_name": "is_stateless", "field_type": "Boolean", "description": "Is stateless", "is_required": true},
        {"field_name": "design_patterns", "field_type": {"Array": "String"}, "description": "Design patterns", "is_required": false},
        {"field_name": "business_rules", "field_type": {"Array": "String"}, "description": "Business rules", "is_required": false},
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business capability, key operations, dependencies, transactions, business rules, events, error handling, integrations (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-service-v1';

-- ============================================================================
-- TEMPLATE 5: TMPL_API_CONTROLLER (Controller Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze API Controller for Interface Design Documentation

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
9. **summary**: Comprehensive summary including:
    - Resource that this controller manages
    - Base path and API version
    - Authentication and authorization requirements
    - Overview of all endpoints (GET/POST/PUT/DELETE operations)
    - Rate limiting configuration if any
    - Error handling and response format
    - Related controllers or APIs
    - Common request/response patterns

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "api_type", "field_type": {"Enum": ["REST", "GraphQL", "gRPC", "WebSocket"]}, "description": "API type", "is_required": true},
        {"field_name": "base_path", "field_type": "String", "description": "Base URL path", "is_required": true},
        {"field_name": "api_version", "field_type": "String", "description": "API version", "is_required": false},
        {"field_name": "authentication", "field_type": {"Object": {"type": {"Enum": ["None", "JWT", "APIKey", "OAuth2", "Basic"]}, "required": "Boolean"}}, "description": "Auth requirements", "is_required": false},
        {"field_name": "rate_limiting", "field_type": {"Object": {"enabled": "Boolean", "limit": "String"}}, "description": "Rate limiting", "is_required": false},
        {"field_name": "endpoints_summary", "field_type": {"Object": {"total": "Integer", "get": "Integer", "post": "Integer", "put": "Integer", "delete": "Integer"}}, "description": "Endpoint counts", "is_required": false},
        {"field_name": "description", "field_type": "String", "description": "API resource description", "is_required": true},
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: managed resource, base path, auth requirements, endpoints overview, rate limiting, error handling, related APIs, request/response patterns (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-api-controller-v1';

-- ============================================================================
-- TEMPLATE 6: TMPL_API_ENDPOINT (API Handler Methods) - ENHANCE existing summary
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze API Endpoint for Interface Design Documentation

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
3. **summary**: Comprehensive summary including:
   - Business function of this endpoint (what it does from user perspective)
   - HTTP method and full URL path
   - Request parameters (path params, query params, request body)
   - Response format and all possible status codes (success and error)
   - Authentication and authorization requirements (roles, permissions)
   - Validation rules applied to input
   - Side effects (database changes, emails sent, events published)
   - Rate limiting if applicable
   - Example request/response
4. **description**: Detailed technical description
5. **path_parameters**: Path params with name, type, description
6. **query_parameters**: Query params with name, type, required, default
7. **request_body**: Required?, content_type, schema_ref
8. **responses**: Success responses with status_code, description, schema
9. **error_responses**: Error codes with status, error_code, description
10. **authentication**: Required roles/permissions

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "http_method", "field_type": {"Enum": ["GET", "POST", "PUT", "PATCH", "DELETE"]}, "description": "HTTP method", "is_required": true},
        {"field_name": "path", "field_type": "String", "description": "Endpoint path", "is_required": true},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business function, HTTP method and path, request params, response format and status codes, auth requirements, validation, side effects, rate limiting, example (5-10 sentences)", "is_required": true},
        {"field_name": "description", "field_type": "String", "description": "Detailed technical description", "is_required": false},
        {"field_name": "path_parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Path parameters", "is_required": false},
        {"field_name": "query_parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "required": "Boolean", "default": "String"}}}, "description": "Query parameters", "is_required": false},
        {"field_name": "request_body", "field_type": {"Object": {"required": "Boolean", "content_type": "String", "schema_ref": "String"}}, "description": "Request body", "is_required": false},
        {"field_name": "responses", "field_type": {"Array": {"Object": {"status_code": "Integer", "description": "String", "schema_ref": "String"}}}, "description": "Success responses", "is_required": true},
        {"field_name": "error_responses", "field_type": {"Array": {"Object": {"status_code": "Integer", "error_code": "String", "description": "String"}}}, "description": "Error responses", "is_required": false},
        {"field_name": "authentication", "field_type": {"Object": {"required": "Boolean", "roles": {"Array": "String"}}}, "description": "Auth requirements", "is_required": false}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-api-endpoint-v1';

-- ============================================================================
-- TEMPLATE 7: TMPL_SCREEN (View/UI Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Screen/View for Screen Design Documentation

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
12. **summary**: Comprehensive summary including:
    - Main function and purpose of this screen
    - User workflow (how users get here, what they do, where they go next)
    - Main UI components and layout
    - Data sources (API endpoints called)
    - User actions available and their effects
    - Form fields and validation rules (if applicable)
    - Navigation paths (entry points and exit points)
    - Access control and permissions
    - Error states and handling

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "screen_id", "field_type": "String", "description": "Screen identifier", "is_required": true},
        {"field_name": "screen_name", "field_type": {"Object": {"en": "String", "jp": "String"}}, "description": "Display name", "is_required": true},
        {"field_name": "screen_type", "field_type": {"Enum": ["List", "Detail", "Form", "Dashboard", "Dialog", "Wizard", "Report"]}, "description": "Screen type", "is_required": true},
        {"field_name": "url_route", "field_type": "String", "description": "URL route", "is_required": false},
        {"field_name": "access_level", "field_type": {"Enum": ["Public", "Authenticated", "RoleRequired"]}, "description": "Access level", "is_required": true},
        {"field_name": "required_roles", "field_type": {"Array": "String"}, "description": "Required roles", "is_required": false},
        {"field_name": "components", "field_type": {"Array": {"Object": {"component_id": "String", "component_type": "String", "label": "String"}}}, "description": "UI components", "is_required": false},
        {"field_name": "form_fields", "field_type": {"Array": {"Object": {"field_id": "String", "input_type": "String", "label": "String", "required": "Boolean"}}}, "description": "Form fields", "is_required": false},
        {"field_name": "actions", "field_type": {"Array": {"Object": {"action_id": "String", "action_type": "String", "label": "String"}}}, "description": "User actions", "is_required": false},
        {"field_name": "data_source", "field_type": "String", "description": "Data source API", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: screen purpose, user workflow, UI components, data sources, actions, form fields, navigation, access control, error handling (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-screen-v1';

-- ============================================================================
-- TEMPLATE 8: TMPL_BATCH (Batch Job Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Batch Job for Batch Design Documentation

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
13. **summary**: Comprehensive summary including:
    - Purpose and business function of this batch job
    - Schedule (when it runs: cron, interval, triggered)
    - Input sources and data volumes
    - Output targets and expected results
    - Processing steps and logic flow
    - Performance expectations (duration, volume)
    - Error handling and recovery strategy
    - Dependencies on other jobs or services
    - Monitoring and alerting configuration
    - Restart and checkpoint capabilities

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "job_id", "field_type": "String", "description": "Job identifier", "is_required": true},
        {"field_name": "job_name", "field_type": "String", "description": "Job name", "is_required": true},
        {"field_name": "job_type", "field_type": {"Enum": ["Extract", "Transform", "Load", "Report", "Cleanup", "Sync", "Notification"]}, "description": "Job type", "is_required": true},
        {"field_name": "schedule", "field_type": {"Object": {"type": {"Enum": ["Cron", "Interval", "Triggered", "Manual"]}, "expression": "String", "timezone": "String"}}, "description": "Schedule config", "is_required": false},
        {"field_name": "priority", "field_type": {"Enum": ["Critical", "High", "Normal", "Low"]}, "description": "Job priority", "is_required": true},
        {"field_name": "input", "field_type": {"Array": {"Object": {"type": "String", "source": "String", "description": "String"}}}, "description": "Input sources", "is_required": false},
        {"field_name": "output", "field_type": {"Array": {"Object": {"type": "String", "target": "String", "description": "String"}}}, "description": "Output targets", "is_required": false},
        {"field_name": "steps", "field_type": {"Array": {"Object": {"step_number": "Integer", "step_name": "String", "description": "String"}}}, "description": "Processing steps", "is_required": true},
        {"field_name": "error_handling", "field_type": {"Object": {"on_error": {"Enum": ["Stop", "Skip", "Retry"]}, "max_retries": "Integer", "alert_on_failure": "Boolean"}}, "description": "Error handling", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: purpose, schedule, inputs/outputs, steps, performance, error handling, dependencies, monitoring, recovery (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-batch-v1';

-- ============================================================================
-- TEMPLATE 9: TMPL_ERROR (Exception Classes)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Exception for Error Handling Documentation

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
9. **summary**: Comprehensive summary including:
    - When and why this exception is thrown
    - Error category and severity level
    - HTTP status code mapping
    - User-facing message vs technical/log message
    - Recovery actions and retry strategy
    - Parent exception and exception hierarchy
    - Logging configuration and what to log
    - Common scenarios that trigger this exception
    - How calling code should handle this exception

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "error_code", "field_type": "String", "description": "Error code", "is_required": false},
        {"field_name": "error_category", "field_type": {"Enum": ["Validation", "Authentication", "Authorization", "Business", "NotFound", "Conflict", "System", "External"]}, "description": "Error category", "is_required": true},
        {"field_name": "http_status", "field_type": "Integer", "description": "HTTP status code", "is_required": false},
        {"field_name": "severity", "field_type": {"Enum": ["Critical", "High", "Medium", "Low"]}, "description": "Error severity", "is_required": true},
        {"field_name": "messages", "field_type": {"Object": {"user_message": {"Object": {"en": "String", "jp": "String"}}, "technical_message": "String"}}, "description": "Error messages", "is_required": false},
        {"field_name": "handling", "field_type": {"Object": {"should_retry": "Boolean", "recovery_action": "String", "requires_alert": "Boolean"}}, "description": "Handling config", "is_required": false},
        {"field_name": "logging", "field_type": {"Object": {"log_level": {"Enum": ["ERROR", "WARN", "INFO"]}, "include_stack_trace": "Boolean"}}, "description": "Logging config", "is_required": false},
        {"field_name": "parent_exception", "field_type": "String", "description": "Parent exception", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: when thrown, category/severity, HTTP status, messages, recovery, exception hierarchy, logging, triggering scenarios, handling guidance (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-error-v1';

-- ============================================================================
-- TEMPLATE 10: TMPL_ERROR_ENUM (Error Code Enums)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Error Code Enum for Error Documentation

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
3. **summary**: Comprehensive summary including:
    - Purpose and scope of this error code enum
    - Prefix and format convention for error codes
    - Categories of errors covered
    - List of all error codes with brief descriptions
    - HTTP status code mappings
    - Where these error codes are used (which services/modules)
    - Guidelines for adding new error codes
    - Relationship to exception classes

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "prefix", "field_type": "String", "description": "Error code prefix", "is_required": false},
        {"field_name": "values", "field_type": {"Array": {"Object": {"code": "String", "value": "String", "category": "String", "http_status": "Integer", "message_en": "String", "message_jp": "String", "description": "String"}}}, "description": "Error code values", "is_required": true},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: purpose, prefix format, error categories, all codes with descriptions, HTTP mappings, usage context, adding guidelines, exception relationships (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-error-enum-v1';

-- ============================================================================
-- TEMPLATE 11: TMPL_STATUS_ENUM (Status/Type Enums)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Status/Type Enum for Database Documentation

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
5. **summary**: Comprehensive summary including:
    - What this enum represents in the business domain
    - All values and their business meanings
    - State transitions (if status enum) - which states can transition to which
    - Database persistence format (VARCHAR, INT, etc.)
    - UI display values (multi-language if applicable)
    - Default value and its significance
    - Usage context (which entities/tables use this enum)
    - Business rules related to enum values

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "enum_type", "field_type": {"Enum": ["Status", "Type", "Category", "Flag"]}, "description": "Enum type", "is_required": true},
        {"field_name": "persisted_as", "field_type": {"Enum": ["String", "Integer", "None"]}, "description": "Persistence type", "is_required": true},
        {"field_name": "code_table_name", "field_type": "String", "description": "Database code table", "is_required": false},
        {"field_name": "values", "field_type": {"Array": {"Object": {"code": "String", "value": "String", "display_name_en": "String", "display_name_jp": "String", "sort_order": "Integer", "is_default": "Boolean"}}}, "description": "Enum values", "is_required": true},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business meaning, all values explained, state transitions, persistence format, display values, default value, usage context, business rules (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-status-enum-v1';

-- ============================================================================
-- TEMPLATE 12: TMPL_BUSINESS_METHOD (Business Logic Methods)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Business Method for Module/Process Documentation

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
10. **summary**: Comprehensive summary including:
    - Business operation performed (what it does from business perspective)
    - Input parameters and their validation rules
    - Return value and its meaning
    - Business rules applied during execution
    - Side effects (database changes, events published, emails sent, external calls)
    - Error scenarios and how they are handled
    - Transaction behavior (transactional scope, rollback conditions)
    - Pre-conditions and post-conditions
    - Integration with other services/methods
    - Performance considerations

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose", "is_required": true},
        {"field_name": "parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Input parameters", "is_required": false},
        {"field_name": "return_type", "field_type": "String", "description": "Return type", "is_required": false},
        {"field_name": "throws", "field_type": {"Array": "String"}, "description": "Thrown exceptions", "is_required": false},
        {"field_name": "logic_steps", "field_type": {"Array": {"Object": {"step_number": "Integer", "description": "String", "pseudo_code": "String"}}}, "description": "Logic steps", "is_required": true},
        {"field_name": "business_rules", "field_type": {"Array": "String"}, "description": "Business rules", "is_required": false},
        {"field_name": "side_effects", "field_type": {"Array": {"Object": {"type": "String", "description": "String"}}}, "description": "Side effects", "is_required": false},
        {"field_name": "error_scenarios", "field_type": {"Array": {"Object": {"scenario": "String", "exception": "String", "handling": "String"}}}, "description": "Error scenarios", "is_required": false},
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business operation, parameters/validation, return value, business rules, side effects, error handling, transactions, pre/post conditions, integrations, performance (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-business-method-v1';

-- ============================================================================
-- TEMPLATE 13: TMPL_MODULE (Module/Package)
-- ============================================================================

UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze Module for Module Design Documentation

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
7. **summary**: Comprehensive summary including:
    - Business capability provided by this module
    - Public API exports (main classes, functions, interfaces)
    - Dependencies on other modules and their purposes
    - Cohesion assessment (how focused is this module)
    - Responsibilities and scope boundaries
    - Configuration required to use this module
    - Integration patterns (how to integrate with this module)
    - Key abstractions and design decisions
    - Testing considerations

Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "business_capability", "field_type": "String", "description": "Business capability", "is_required": true},
        {"field_name": "responsibilities", "field_type": {"Array": "String"}, "description": "Module responsibilities", "is_required": true},
        {"field_name": "public_api", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Public API exports", "is_required": false},
        {"field_name": "dependencies", "field_type": {"Array": {"Object": {"module": "String", "purpose": "String"}}}, "description": "Module dependencies", "is_required": false},
        {"field_name": "cohesion", "field_type": {"Enum": ["High", "Medium", "Low"]}, "description": "Cohesion level", "is_required": true},
        {"field_name": "feature_codes", "field_type": {"Array": "String"}, "description": "Supported features", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business capability, public API, dependencies, cohesion, responsibilities, configuration, integration patterns, design decisions, testing (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'tmpl-module-v1';

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify all templates have summary field
SELECT
    id,
    template_name,
    CASE
        WHEN required_fields LIKE '%"summary"%' THEN 'YES'
        ELSE 'NO'
    END as has_summary_field
FROM default_enrichment_templates
ORDER BY display_order;

-- Count templates with summary
SELECT
    COUNT(*) as total_templates,
    SUM(CASE WHEN required_fields LIKE '%"summary"%' THEN 1 ELSE 0 END) as with_summary
FROM default_enrichment_templates;

-- ============================================================================
-- UPDATE BASIC DEFAULT TEMPLATES (from migration 008)
-- Enhance summary field descriptions to be more comprehensive
-- ============================================================================

-- Default Class Template - Enhance summary
UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze the following class and extract metadata

## Project Context
{{system_prompt}}

## Available Features (MUST choose from this list)
{{#each features}}
- **{{this.code}}**: {{this.name}} - {{this.description}}
{{/each}}

## Class to Analyze
- **Name**: {{class_name}}
- **Qualified Name**: {{qualified_name}}
- **File**: {{file_path}}
- **Language**: {{language}}

```{{language}}
{{source_code}}
```

## Instructions
Analyze this class and provide the following information in JSON format:

1. **feature_code**: Which feature does this class belong to? (MUST be from the list above)
2. **business_purpose**: What business problem does this class solve? (1-2 sentences)
3. **layer**: Which architectural layer? (Presentation, Application, Business, DataAccess, Infrastructure, CrossCutting)
4. **architectural_role**: Primary role (Controller, Service, Repository, Entity, DTO, Utility, Factory, Other)
5. **complexity_level**: Overall complexity (Low, Medium, High, VeryHigh)
6. **design_patterns**: List of design patterns used
7. **code_smells**: Any code smells detected
8. **security_concerns**: Security-related issues
9. **summary**: Comprehensive summary including:
   - Main purpose and responsibility of this class
   - Key methods and their functions
   - Dependencies and collaborators (what other classes it works with)
   - Data it manages or processes
   - Business rules implemented
   - State management (stateful/stateless)
   - Error handling approach
   - Thread safety considerations
   - Usage context and examples

## Output Format
Return ONLY valid JSON matching the required fields.',
    required_fields = '[
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code from the defined list", "is_required": true},
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose (1-2 sentences)", "is_required": true},
        {"field_name": "layer", "field_type": {"Enum": ["Presentation", "Application", "Business", "DataAccess", "Infrastructure", "CrossCutting"]}, "description": "Architectural layer", "is_required": true},
        {"field_name": "architectural_role", "field_type": {"Enum": ["Controller", "Service", "Repository", "Entity", "DTO", "Utility", "Factory", "Other"]}, "description": "Primary architectural role", "is_required": true},
        {"field_name": "complexity_level", "field_type": {"Enum": ["Low", "Medium", "High", "VeryHigh"]}, "description": "Overall complexity", "is_required": true},
        {"field_name": "design_patterns", "field_type": {"Array": "String"}, "description": "Design patterns used", "is_required": false},
        {"field_name": "code_smells", "field_type": {"Array": "String"}, "description": "Code smells detected", "is_required": false},
        {"field_name": "security_concerns", "field_type": {"Array": "String"}, "description": "Security concerns", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: purpose, key methods, dependencies, data managed, business rules, state, error handling, thread safety, usage (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'default-class-v1';

-- Default Method Template - Enhance summary
UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze the following method and extract metadata

## Project Context
{{system_prompt}}

## Available Features
{{#each features}}
- **{{this.code}}**: {{this.name}}
{{/each}}

## Method to Analyze
- **Name**: {{method_name}}
- **Class**: {{class_name}}
- **Qualified Name**: {{qualified_name}}
- **File**: {{file_path}}
- **Language**: {{language}}

```{{language}}
{{source_code}}
```

## Instructions
Analyze this method and provide the following information in JSON format:

1. **feature_code**: Which feature does this method belong to?
2. **business_purpose**: What does this method do from a business perspective?
3. **logic_steps**: Step-by-step description of the logic (array of strings)
4. **input_validation**: How are inputs validated?
5. **error_scenarios**: Possible error conditions
6. **time_complexity**: Big O notation for time complexity
7. **space_complexity**: Big O notation for space complexity
8. **test_scenarios**: Suggested test cases
9. **summary**: Comprehensive summary including:
   - Business operation performed by this method
   - Input parameters and their validation
   - Return value and its meaning
   - Algorithm/logic flow description
   - Side effects (database changes, API calls, events, notifications)
   - Error scenarios and exception handling
   - Transaction behavior (if applicable)
   - Pre-conditions and post-conditions
   - Integration with other methods/services
   - Performance considerations and complexity

## Output Format
Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": true},
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose", "is_required": true},
        {"field_name": "logic_steps", "field_type": {"Array": "String"}, "description": "Step-by-step logic", "is_required": true},
        {"field_name": "input_validation", "field_type": "String", "description": "Input validation approach", "is_required": false},
        {"field_name": "error_scenarios", "field_type": {"Array": "String"}, "description": "Possible errors", "is_required": false},
        {"field_name": "time_complexity", "field_type": "String", "description": "Time complexity (Big O)", "is_required": false},
        {"field_name": "space_complexity", "field_type": "String", "description": "Space complexity (Big O)", "is_required": false},
        {"field_name": "test_scenarios", "field_type": {"Array": "String"}, "description": "Suggested tests", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business operation, parameters/validation, return value, algorithm, side effects, error handling, transactions, conditions, integrations, performance (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'default-method-v1';

-- Default Module Template - Enhance summary
UPDATE default_enrichment_templates
SET prompt_template = '# Task: Analyze the following module and extract metadata

## Project Context
{{system_prompt}}

## Available Features
{{#each features}}
- **{{this.code}}**: {{this.name}}
{{/each}}

## Module to Analyze
- **Name**: {{module_name}}
- **Qualified Name**: {{qualified_name}}
- **File**: {{file_path}}
- **Language**: {{language}}
- **Exports**: {{exports}}

## Instructions
Analyze this module and provide the following information in JSON format:

1. **feature_codes**: Which features does this module support? (array)
2. **business_capabilities**: What business capabilities does this module provide?
3. **module_role**: Role in the system (Core, Support, Integration, Utility)
4. **cohesion_level**: How cohesive is this module? (High, Medium, Low)
5. **coupling_level**: How coupled is this module? (Low, Medium, High)
6. **summary**: Comprehensive summary including:
   - Business capability provided by this module
   - Public API exports (main classes, functions, types)
   - Dependencies on other modules and their purposes
   - Cohesion assessment (single responsibility focus)
   - Coupling level (independence from other modules)
   - Configuration and initialization requirements
   - Integration patterns for consumers
   - Key abstractions and interfaces
   - Testing and mocking considerations
   - Common usage examples

## Output Format
Return ONLY valid JSON.',
    required_fields = '[
        {"field_name": "feature_codes", "field_type": {"Array": "String"}, "description": "Feature codes", "is_required": true},
        {"field_name": "business_capabilities", "field_type": {"Array": "String"}, "description": "Business capabilities", "is_required": true},
        {"field_name": "module_role", "field_type": {"Enum": ["Core", "Support", "Integration", "Utility"]}, "description": "Module role", "is_required": true},
        {"field_name": "cohesion_level", "field_type": {"Enum": ["High", "Medium", "Low"]}, "description": "Cohesion level", "is_required": true},
        {"field_name": "coupling_level", "field_type": {"Enum": ["Low", "Medium", "High"]}, "description": "Coupling level", "is_required": true},
        {"field_name": "summary", "field_type": "String", "description": "Comprehensive summary: business capability, public API, dependencies, cohesion, coupling, configuration, integration patterns, abstractions, testing, usage examples (5-10 sentences)", "is_required": true}
    ]',
    updated_at = NOW()
WHERE id = 'default-module-v1';

-- ============================================================================
-- FINAL VERIFICATION
-- ============================================================================

-- List all templates with summary field info
SELECT
    id,
    entity_type,
    template_name,
    CASE
        WHEN required_fields LIKE '%comprehensive summary%' THEN 'COMPREHENSIVE'
        WHEN required_fields LIKE '%"summary"%' THEN 'BASIC'
        ELSE 'NONE'
    END as summary_type
FROM default_enrichment_templates
ORDER BY display_order;
