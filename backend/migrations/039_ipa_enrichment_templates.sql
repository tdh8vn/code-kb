-- Migration: IPA Enrichment Templates for Detail Design Documentation
-- Description: Insert IPA-specific enrichment templates for collecting comprehensive data
--              to support reverse-engineering IPA Detail Design documents
-- Date: 2025-12-23
-- Reference: Plan file - IPA Enrichment Templates Data Collection Phase
--
-- IMPORTANT: These templates use 'ipa_' prefix for all IPA-specific fields
-- IMPORTANT: All templates include STRICT RULE to prevent AI fabrication

-- ============================================================================
-- TEMPLATE 1: TMPL_IPA_ENTITY
-- Target: ClassType.Entity, StructType.Entity
-- IPA Document: 04-Database Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-entity-v1',
    'Class',
    'IPA Entity Template',
    '1.0',
    'Extract comprehensive database entity information for IPA 04-Database Design documentation. Includes table schema, columns, keys, indexes, constraints, and audit fields.',
    '# Task: Extract Database Entity Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Entity Source Code
```{{language}}
{{source_code}}
```

## Context
- Entity Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Parent Class: {{extends}}
- Interfaces: {{implements}}

## Instructions
Extract database entity information with IPA prefix.
Note: Annotations must be extracted from the source code above.

1. **ipa_table_name**: Database table name (from ORM annotation like @Table, @Entity, or naming convention)
2. **ipa_table_description**: Purpose of this table (infer from class/fields or null)
3. **ipa_table_type**: Master, Transaction, Log, Archive, Mapping, or System (infer or null)
4. **ipa_columns**: Array of column details:
   - field_name: Code field name
   - column_name: DB column name (from ORM annotation or snake_case conversion)
   - data_type: Code type
   - sql_type: Database type (null if cannot determine)
   - nullable: from ORM annotation or null
   - length: from annotation or null
   - default_value: if specified or null
   - is_pk: true if primary key annotation
   - is_fk: true if relationship annotation
   - fk_references: referenced table or null
   - description: from documentation comment or infer from name
   - validation_rules: from validation annotations
   - constraints: explicit constraints
5. **ipa_primary_key**: {columns: [], type: Single/Composite/UUID/Sequence}
6. **ipa_foreign_keys**: Array of FK with column, references_table, references_column, relationship_type
7. **ipa_indexes**: Array of {name, columns, is_unique, type} from @Index annotations
8. **ipa_constraints**: Array of UNIQUE, CHECK constraints from annotations
9. **ipa_audit_fields**: {has_created_at, has_updated_at, has_created_by, has_updated_by, has_soft_delete}
10. **ipa_data_lifecycle**: Description of data lifecycle (infer from soft delete, archive patterns)
11. **ipa_inheritance_strategy**: Inheritance mapping strategy (SINGLE_TABLE, JOINED, TABLE_PER_CLASS) from annotation
12. **ipa_fetch_config**: Default fetch types for relationships (LAZY/EAGER patterns)

## Example Output
```json
{
  "ipa_table_name": "users",
  "ipa_table_description": "Stores user account information",
  "ipa_table_type": "Master",
  "ipa_columns": [
    {"field_name": "id", "column_name": "id", "data_type": "Long", "sql_type": "BIGINT", "nullable": false, "is_pk": true, "is_fk": false, "description": "Primary key"}
  ],
  "ipa_primary_key": {"columns": ["id"], "type": "Single"},
  "ipa_foreign_keys": [],
  "ipa_indexes": [],
  "ipa_constraints": [],
  "ipa_audit_fields": {"has_created_at": true, "has_updated_at": true, "has_created_by": false, "has_updated_by": false, "has_soft_delete": false},
  "ipa_data_lifecycle": null,
  "ipa_inheritance_strategy": null,
  "ipa_fetch_config": null
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_table_name", "field_type": "String", "description": "Database table name from annotation", "is_required": false},
        {"field_name": "ipa_table_description", "field_type": "String", "description": "Purpose of the table", "is_required": false},
        {"field_name": "ipa_table_type", "field_type": {"Enum": ["Master", "Transaction", "Log", "Archive", "Mapping", "System"]}, "description": "Type of table", "is_required": false},
        {"field_name": "ipa_columns", "field_type": {"Array": {"Object": {"field_name": "String", "column_name": "String", "data_type": "String", "sql_type": "String", "nullable": "Boolean", "length": "Integer", "default_value": "String", "is_pk": "Boolean", "is_fk": "Boolean", "fk_references": "String", "description": "String", "validation_rules": {"Array": "String"}, "constraints": {"Array": "String"}}}}, "description": "Column definitions", "is_required": true},
        {"field_name": "ipa_primary_key", "field_type": {"Object": {"columns": {"Array": "String"}, "type": {"Enum": ["Single", "Composite", "UUID", "Sequence"]}}}, "description": "Primary key info", "is_required": false},
        {"field_name": "ipa_foreign_keys", "field_type": {"Array": {"Object": {"column": "String", "references_table": "String", "references_column": "String", "relationship_type": {"Enum": ["OneToOne", "OneToMany", "ManyToOne", "ManyToMany"]}}}}, "description": "Foreign key definitions", "is_required": false},
        {"field_name": "ipa_indexes", "field_type": {"Array": {"Object": {"name": "String", "columns": {"Array": "String"}, "is_unique": "Boolean", "type": "String"}}}, "description": "Index definitions", "is_required": false},
        {"field_name": "ipa_constraints", "field_type": {"Array": {"Object": {"type": "String", "name": "String", "definition": "String"}}}, "description": "DB constraints", "is_required": false},
        {"field_name": "ipa_audit_fields", "field_type": {"Object": {"has_created_at": "Boolean", "has_updated_at": "Boolean", "has_created_by": "Boolean", "has_updated_by": "Boolean", "has_soft_delete": "Boolean"}}, "description": "Audit field presence", "is_required": false},
        {"field_name": "ipa_data_lifecycle", "field_type": "String", "description": "Data lifecycle description", "is_required": false},
        {"field_name": "ipa_inheritance_strategy", "field_type": {"Enum": ["SINGLE_TABLE", "JOINED", "TABLE_PER_CLASS"]}, "description": "ORM inheritance strategy", "is_required": false},
        {"field_name": "ipa_fetch_config", "field_type": {"Object": {"default_fetch": {"Enum": ["LAZY", "EAGER"]}, "relationship_fetches": {"Array": {"Object": {"field": "String", "fetch_type": {"Enum": ["LAZY", "EAGER"]}}}}}}, "description": "Fetch configuration", "is_required": false}
    ]',
    '["Entity"]',
    200,
    FALSE
);

-- ============================================================================
-- TEMPLATE 2: TMPL_IPA_SERVICE
-- Target: ClassType.Service
-- IPA Document: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-service-v1',
    'Class',
    'IPA Service Template',
    '1.0',
    'Extract comprehensive service information for IPA 02-Module Design documentation. Includes responsibilities, dependencies, transactions, business rules, and error handling.',
    '# Task: Extract Service Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Service Source Code
```{{language}}
{{source_code}}
```

## Context
- Service Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Parent Class: {{extends}}
- Interfaces: {{implements}}

## Instructions
Extract service information with IPA prefix.
Note: Annotations must be extracted from the source code above.

1. **ipa_service_type**: Domain, Application, or Infrastructure (infer from package/usage)
2. **ipa_responsibilities**: Array of main responsibilities (infer from public methods)
3. **ipa_dependencies**: Array of injected dependencies:
   - name: field name
   - type: class type
   - injection_type: constructor, field, or setter
   - purpose: inferred purpose from name/usage
4. **ipa_transactions**: Transaction configuration:
   - is_transactional: has transaction annotation
   - propagation: propagation type (null if not specified)
   - isolation: isolation level (null if not specified)
   - read_only: boolean
   - timeout: seconds (null if not specified)
   - rollback_for: exception classes
5. **ipa_business_rules**: Array of business rules enforced (infer from validation/logic)
6. **ipa_pre_conditions**: Array of preconditions (infer from validation at start)
7. **ipa_post_conditions**: Array of postconditions (infer from return guarantees)
8. **ipa_integration_points**: Array of external system calls:
   - type: HTTP, MessageQueue, Database, FileSystem, etc.
   - target: target system/endpoint
   - purpose: why this integration
9. **ipa_error_handling**: Array of exception handling strategies
10. **ipa_async_patterns**: Async/reactive patterns used (CompletableFuture, Mono, Flux, async/await)
11. **ipa_caching**: Caching configuration from annotations
12. **ipa_events**: Events published/consumed by this service

## Example Output
```json
{
  "ipa_service_type": "Domain",
  "ipa_responsibilities": ["Manage user registration", "Handle user authentication"],
  "ipa_dependencies": [
    {"name": "userRepository", "type": "UserRepository", "injection_type": "constructor", "purpose": "Data access"}
  ],
  "ipa_transactions": {"is_transactional": true, "propagation": "REQUIRED", "read_only": false},
  "ipa_business_rules": ["Email must be unique", "Password must meet complexity requirements"],
  "ipa_pre_conditions": ["User email must not be null"],
  "ipa_post_conditions": ["Returns created user with generated ID"],
  "ipa_integration_points": [],
  "ipa_error_handling": [{"exception_type": "DuplicateEmailException", "handling_strategy": "Return 409 Conflict"}],
  "ipa_async_patterns": null,
  "ipa_caching": null,
  "ipa_events": null
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_service_type", "field_type": {"Enum": ["Domain", "Application", "Infrastructure"]}, "description": "Service type", "is_required": false},
        {"field_name": "ipa_responsibilities", "field_type": {"Array": "String"}, "description": "Main responsibilities", "is_required": true},
        {"field_name": "ipa_dependencies", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "injection_type": {"Enum": ["constructor", "field", "setter"]}, "purpose": "String"}}}, "description": "Injected dependencies", "is_required": false},
        {"field_name": "ipa_transactions", "field_type": {"Object": {"is_transactional": "Boolean", "propagation": "String", "isolation": "String", "read_only": "Boolean", "timeout": "Integer", "rollback_for": {"Array": "String"}}}, "description": "Transaction config", "is_required": false},
        {"field_name": "ipa_business_rules", "field_type": {"Array": "String"}, "description": "Business rules enforced", "is_required": false},
        {"field_name": "ipa_pre_conditions", "field_type": {"Array": "String"}, "description": "Preconditions", "is_required": false},
        {"field_name": "ipa_post_conditions", "field_type": {"Array": "String"}, "description": "Postconditions", "is_required": false},
        {"field_name": "ipa_integration_points", "field_type": {"Array": {"Object": {"type": "String", "target": "String", "purpose": "String"}}}, "description": "External integrations", "is_required": false},
        {"field_name": "ipa_error_handling", "field_type": {"Array": {"Object": {"exception_type": "String", "handling_strategy": "String"}}}, "description": "Error handling", "is_required": false},
        {"field_name": "ipa_async_patterns", "field_type": {"Array": {"Object": {"pattern": "String", "method": "String"}}}, "description": "Async patterns used", "is_required": false},
        {"field_name": "ipa_caching", "field_type": {"Object": {"enabled": "Boolean", "cache_names": {"Array": "String"}, "key_generator": "String"}}, "description": "Caching configuration", "is_required": false},
        {"field_name": "ipa_events", "field_type": {"Array": {"Object": {"event_type": "String", "direction": {"Enum": ["publish", "consume"]}, "topic": "String"}}}, "description": "Events published/consumed", "is_required": false}
    ]',
    '["Service"]',
    201,
    FALSE
);

-- ============================================================================
-- TEMPLATE 3: TMPL_IPA_CONTROLLER
-- Target: ClassType.Controller
-- IPA Document: 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-controller-v1',
    'Class',
    'IPA Controller Template',
    '1.0',
    'Extract comprehensive API controller information for IPA 05-Interface Design documentation. Includes API type, base path, authentication, rate limiting, and CORS configuration.',
    '# Task: Extract API Controller Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Controller Source Code
```{{language}}
{{source_code}}
```

## Context
- Controller Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Parent Class: {{extends}}
- Interfaces: {{implements}}

## Instructions
Extract controller information with IPA prefix.
Note: Annotations must be extracted from the source code above.

1. **ipa_api_type**: REST, GraphQL, gRPC, or WebSocket (infer from annotations/decorators)
2. **ipa_base_path**: Base URL path from routing annotation (null if not found)
3. **ipa_api_version**: API version from path or header (null if not found)
4. **ipa_authentication**: Authentication requirements:
   - required: boolean
   - type: JWT, OAuth2, APIKey, Basic, or null
   - roles: from security annotation/decorator
   - permissions: from security expressions
5. **ipa_rate_limiting**: Rate limit config (null if not configured):
   - enabled: boolean
   - limit: requests per period
   - period: time period
6. **ipa_endpoints_summary**: Count of endpoints by HTTP method:
   - total, get, post, put, patch, delete counts
7. **ipa_common_headers**: Array of common headers (from annotations)
8. **ipa_cors_config**: CORS configuration:
   - origins, methods, headers, credentials
9. **ipa_interceptors**: Array of request/response interceptors applied
10. **ipa_swagger_info**: OpenAPI/Swagger documentation annotations

## Example Output
```json
{
  "ipa_api_type": "REST",
  "ipa_base_path": "/api/v1/users",
  "ipa_api_version": "v1",
  "ipa_authentication": {"required": true, "type": "JWT", "roles": ["USER"], "permissions": []},
  "ipa_rate_limiting": null,
  "ipa_endpoints_summary": {"total": 5, "get": 2, "post": 1, "put": 1, "delete": 1},
  "ipa_common_headers": [],
  "ipa_cors_config": null,
  "ipa_interceptors": null,
  "ipa_swagger_info": null
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_api_type", "field_type": {"Enum": ["REST", "GraphQL", "gRPC", "WebSocket"]}, "description": "API type", "is_required": false},
        {"field_name": "ipa_base_path", "field_type": "String", "description": "Base URL path", "is_required": false},
        {"field_name": "ipa_api_version", "field_type": "String", "description": "API version", "is_required": false},
        {"field_name": "ipa_authentication", "field_type": {"Object": {"required": "Boolean", "type": {"Enum": ["JWT", "OAuth2", "APIKey", "Basic"]}, "roles": {"Array": "String"}, "permissions": {"Array": "String"}}}, "description": "Auth requirements", "is_required": false},
        {"field_name": "ipa_rate_limiting", "field_type": {"Object": {"enabled": "Boolean", "limit": "Integer", "period": "String"}}, "description": "Rate limiting", "is_required": false},
        {"field_name": "ipa_endpoints_summary", "field_type": {"Object": {"total": "Integer", "get": "Integer", "post": "Integer", "put": "Integer", "patch": "Integer", "delete": "Integer"}}, "description": "Endpoint counts", "is_required": false},
        {"field_name": "ipa_common_headers", "field_type": {"Array": {"Object": {"name": "String", "value": "String", "type": {"Enum": ["request", "response"]}}}}, "description": "Common headers", "is_required": false},
        {"field_name": "ipa_cors_config", "field_type": {"Object": {"origins": {"Array": "String"}, "methods": {"Array": "String"}, "headers": {"Array": "String"}, "credentials": "Boolean"}}, "description": "CORS config", "is_required": false},
        {"field_name": "ipa_interceptors", "field_type": {"Array": "String"}, "description": "Applied interceptors", "is_required": false},
        {"field_name": "ipa_swagger_info", "field_type": {"Object": {"tags": {"Array": "String"}, "description": "String", "produces": {"Array": "String"}, "consumes": {"Array": "String"}}}, "description": "OpenAPI info", "is_required": false}
    ]',
    '["Controller"]',
    202,
    FALSE
);

-- ============================================================================
-- TEMPLATE 4: TMPL_IPA_API_ENDPOINT
-- Target: Method.APIHandler
-- IPA Document: 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-api-endpoint-v1',
    'Method',
    'IPA API Endpoint Template',
    '1.0',
    'Extract comprehensive API endpoint information for IPA 05-Interface Design documentation. Includes HTTP method, path, parameters, request/response schemas, validation, and error responses.',
    '# Task: Extract API Endpoint Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Endpoint Source Code
```{{language}}
{{source_code}}
```

## Context
- Method Name: {{entity_name}}
- Class: {{class_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract API endpoint details with IPA prefix.
Note: Method signature and annotations must be extracted from the source code above.

1. **ipa_http_method**: GET, POST, PUT, PATCH, DELETE (from HTTP method annotation/decorator)
2. **ipa_path**: Endpoint path from annotation/decorator value
3. **ipa_operation_id**: Unique operation ID (use method name)
4. **ipa_description**: Endpoint description from documentation comment or infer
5. **ipa_path_params**: Array of path parameters:
   - name, type, required, description, validation, example
6. **ipa_query_params**: Array of query parameters:
   - name, type, required, default_value, description, validation
7. **ipa_request_body**: Request body schema:
   - required, content_type, schema_class
   - fields: nested field definitions with validation
8. **ipa_response**: Success response:
   - status_code, content_type, schema_class, description
9. **ipa_error_responses**: Array of error responses:
   - status_code, error_code, description, schema_class
10. **ipa_validation_rules**: Array of input validation rules
11. **ipa_consumes**: Array of accepted content types
12. **ipa_produces**: Array of produced content types
13. **ipa_header_params**: Array of header parameters
14. **ipa_pagination**: Pagination support (page/size params, return type)
15. **ipa_multipart**: Multipart file upload configuration

## Example Output
```json
{
  "ipa_http_method": "POST",
  "ipa_path": "/users",
  "ipa_operation_id": "createUser",
  "ipa_description": "Creates a new user account",
  "ipa_path_params": [],
  "ipa_query_params": [],
  "ipa_request_body": {"required": true, "content_type": "application/json", "schema_class": "CreateUserRequest"},
  "ipa_response": {"status_code": 201, "content_type": "application/json", "schema_class": "UserResponse"},
  "ipa_error_responses": [{"status_code": 400, "error_code": "VALIDATION_ERROR", "description": "Invalid input"}],
  "ipa_validation_rules": ["Email must be valid", "Password min 8 chars"],
  "ipa_consumes": ["application/json"],
  "ipa_produces": ["application/json"],
  "ipa_header_params": null,
  "ipa_pagination": null,
  "ipa_multipart": null
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_http_method", "field_type": {"Enum": ["GET", "POST", "PUT", "PATCH", "DELETE"]}, "description": "HTTP method", "is_required": true},
        {"field_name": "ipa_path", "field_type": "String", "description": "Endpoint path", "is_required": true},
        {"field_name": "ipa_operation_id", "field_type": "String", "description": "Operation ID", "is_required": false},
        {"field_name": "ipa_description", "field_type": "String", "description": "Endpoint description", "is_required": false},
        {"field_name": "ipa_path_params", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "required": "Boolean", "description": "String", "validation": {"Array": "String"}, "example": "String"}}}, "description": "Path parameters", "is_required": false},
        {"field_name": "ipa_query_params", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "required": "Boolean", "default_value": "String", "description": "String", "validation": {"Array": "String"}}}}, "description": "Query parameters", "is_required": false},
        {"field_name": "ipa_request_body", "field_type": {"Object": {"required": "Boolean", "content_type": "String", "schema_class": "String", "fields": {"Array": {"Object": {"name": "String", "type": "String", "required": "Boolean", "validation": {"Array": "String"}, "description": "String"}}}}}, "description": "Request body", "is_required": false},
        {"field_name": "ipa_response", "field_type": {"Object": {"status_code": "Integer", "content_type": "String", "schema_class": "String", "description": "String"}}, "description": "Success response", "is_required": false},
        {"field_name": "ipa_error_responses", "field_type": {"Array": {"Object": {"status_code": "Integer", "error_code": "String", "description": "String", "schema_class": "String"}}}, "description": "Error responses", "is_required": false},
        {"field_name": "ipa_validation_rules", "field_type": {"Array": "String"}, "description": "Validation rules", "is_required": false},
        {"field_name": "ipa_consumes", "field_type": {"Array": "String"}, "description": "Accepted content types", "is_required": false},
        {"field_name": "ipa_produces", "field_type": {"Array": "String"}, "description": "Produced content types", "is_required": false},
        {"field_name": "ipa_header_params", "field_type": {"Array": {"Object": {"name": "String", "required": "Boolean", "description": "String"}}}, "description": "Header parameters", "is_required": false},
        {"field_name": "ipa_pagination", "field_type": {"Object": {"enabled": "Boolean", "page_param": "String", "size_param": "String", "default_size": "Integer", "max_size": "Integer"}}, "description": "Pagination config", "is_required": false},
        {"field_name": "ipa_multipart", "field_type": {"Object": {"enabled": "Boolean", "max_file_size": "String", "allowed_types": {"Array": "String"}}}, "description": "File upload config", "is_required": false}
    ]',
    '["APIHandler"]',
    203,
    FALSE
);

-- ============================================================================
-- TEMPLATE 5: TMPL_IPA_DTO
-- Target: ClassType.DTO, StructType.DTO
-- IPA Document: 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-dto-v1',
    'Class',
    'IPA DTO Template',
    '1.0',
    'Extract comprehensive DTO information for IPA 05-Interface Design documentation. Includes field definitions, validation rules, JSON mapping, and entity mapping.',
    '# Task: Extract DTO Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## DTO Source Code
```{{language}}
{{source_code}}
```

## Context
- DTO Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Parent Class: {{extends}}
- Interfaces: {{implements}}

## Instructions
Extract DTO information with IPA prefix.
Note: Annotations must be extracted from the source code above.

1. **ipa_dto_type**: Request, Response, Both, or Internal (infer from name/usage)
2. **ipa_used_by_endpoints**: Array of endpoint paths that use this DTO (if detectable)
3. **ipa_fields**: Array of field definitions:
   - name: field name
   - json_name: from serialization annotation or same as name
   - type: field type
   - required: from validation annotation (not null, required, etc.)
   - nullable: can be null
   - default_value: if specified
   - validation: array of validation rules with type, message, params
   - description: from documentation comment or infer
   - example: from schema annotation or null
4. **ipa_validation_groups**: Validation groups if grouped validation is used
5. **ipa_maps_to_entity**: Entity class this DTO maps to (infer from field similarity)
6. **ipa_nested_types**: Array of nested DTO classes referenced
7. **ipa_builder_pattern**: Whether builder pattern is used (from @Builder, builder() method)
8. **ipa_immutable**: Whether class is immutable (final fields, no setters)
9. **ipa_json_config**: JSON serialization configuration (ignore fields, naming strategy)

## Example Output
```json
{
  "ipa_dto_type": "Request",
  "ipa_used_by_endpoints": ["/api/v1/users"],
  "ipa_fields": [
    {"name": "email", "json_name": "email", "type": "String", "required": true, "nullable": false, "validation": [{"type": "Email", "message": "Invalid email"}], "description": "User email address"}
  ],
  "ipa_validation_groups": null,
  "ipa_maps_to_entity": "User",
  "ipa_nested_types": [],
  "ipa_builder_pattern": true,
  "ipa_immutable": false,
  "ipa_json_config": null
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_dto_type", "field_type": {"Enum": ["Request", "Response", "Both", "Internal"]}, "description": "DTO type", "is_required": false},
        {"field_name": "ipa_used_by_endpoints", "field_type": {"Array": "String"}, "description": "Endpoints using this DTO", "is_required": false},
        {"field_name": "ipa_fields", "field_type": {"Array": {"Object": {"name": "String", "json_name": "String", "type": "String", "required": "Boolean", "nullable": "Boolean", "default_value": "String", "validation": {"Array": {"Object": {"type": "String", "message": "String", "params": {"Object": {}}}}}, "description": "String", "example": "String"}}}, "description": "Field definitions", "is_required": true},
        {"field_name": "ipa_validation_groups", "field_type": {"Array": "String"}, "description": "Validation groups", "is_required": false},
        {"field_name": "ipa_maps_to_entity", "field_type": "String", "description": "Mapped entity class", "is_required": false},
        {"field_name": "ipa_nested_types", "field_type": {"Array": "String"}, "description": "Nested DTO types", "is_required": false},
        {"field_name": "ipa_builder_pattern", "field_type": "Boolean", "description": "Uses builder pattern", "is_required": false},
        {"field_name": "ipa_immutable", "field_type": "Boolean", "description": "Is immutable class", "is_required": false},
        {"field_name": "ipa_json_config", "field_type": {"Object": {"ignored_fields": {"Array": "String"}, "naming_strategy": "String", "include_nulls": "Boolean"}}, "description": "JSON config", "is_required": false}
    ]',
    '["DTO"]',
    204,
    FALSE
);

-- ============================================================================
-- TEMPLATE 6: TMPL_IPA_BUSINESS_METHOD
-- Target: Method.BusinessLogic, Method.CRUD
-- IPA Document: 07-Process Flow, 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-business-method-v1',
    'Method',
    'IPA Business Method Template',
    '1.0',
    'Extract comprehensive business method information for IPA 07-Process Flow and 02-Module Design documentation. Includes algorithm steps, decision points, loops, conditions, and side effects.',
    '# Task: Extract Business Method Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Method Source Code
```{{language}}
{{source_code}}
```

## Context
- Method Name: {{entity_name}}
- Class: {{class_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract business method details with IPA prefix.
Note: Method signature must be extracted from the source code above.

1. **ipa_method_purpose**: What this method does (from documentation comment or infer)
2. **ipa_parameters**: Array of input parameters:
   - name, type, description, validation
3. **ipa_return_type**: Return value:
   - type, description, possible_values
4. **ipa_algorithm_steps**: Array of processing steps:
   - step: step number
   - action: what is done
   - detail: how it is done
   - code_lines: line numbers if identifiable
   - decision: true if this is a decision point
   - condition: condition expression (if decision)
   - true_branch: action when true
   - false_branch: action when false
5. **ipa_decision_points**: Array of if/switch decision points:
   - type: if, switch, ternary
   - condition: condition expression
   - true_action, false_action
   - code_lines
6. **ipa_loops**: Array of loops:
   - type: for, while, do-while, stream
   - condition: loop condition
   - body_description: what loop does
   - code_lines
7. **ipa_pre_conditions**: Array of preconditions (validation at start)
8. **ipa_post_conditions**: Array of postconditions (guarantees after)
9. **ipa_side_effects**: Array of side effects:
   - type: DatabaseWrite, EventEmit, ExternalCall, FileWrite, Log
   - description
10. **ipa_exceptions**: Array of exceptions that can be thrown
11. **ipa_called_methods**: Array of methods called with qualified name
12. **ipa_complexity**: Complexity metrics:
   - cyclomatic: estimated cyclomatic complexity
   - loc: lines of code
   - cognitive: estimated cognitive complexity
13. **ipa_concurrency**: Concurrency/threading patterns used (synchronized, locks, atomic)
14. **ipa_caching_usage**: Caching operations (cache get/put/evict)

## Example Output
```json
{
  "ipa_method_purpose": "Creates a new user account with validation",
  "ipa_parameters": [
    {"name": "request", "type": "CreateUserRequest", "description": "User registration data", "validation": ["NotNull"]}
  ],
  "ipa_return_type": {"type": "User", "description": "Created user entity", "possible_values": null},
  "ipa_algorithm_steps": [
    {"step": 1, "action": "Validate input", "detail": "Check email format and password strength", "decision": false},
    {"step": 2, "action": "Check uniqueness", "detail": "Verify email not already registered", "decision": true, "condition": "email exists", "true_branch": "throw exception", "false_branch": "continue"}
  ],
  "ipa_decision_points": [{"type": "if", "condition": "userRepository.existsByEmail(email)", "true_action": "throw DuplicateEmailException", "false_action": "continue"}],
  "ipa_loops": [],
  "ipa_pre_conditions": ["Request must not be null", "Email must be valid format"],
  "ipa_post_conditions": ["User is persisted", "ID is generated"],
  "ipa_side_effects": [{"type": "DatabaseWrite", "description": "Inserts user record"}],
  "ipa_exceptions": [{"type": "DuplicateEmailException", "condition": "Email already exists"}],
  "ipa_called_methods": ["userRepository.save", "passwordEncoder.encode"],
  "ipa_complexity": {"cyclomatic": 3, "loc": 25, "cognitive": 4},
  "ipa_concurrency": null,
  "ipa_caching_usage": null
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_method_purpose", "field_type": "String", "description": "Method purpose", "is_required": true},
        {"field_name": "ipa_parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String", "validation": {"Array": "String"}}}}, "description": "Input parameters", "is_required": false},
        {"field_name": "ipa_return_type", "field_type": {"Object": {"type": "String", "description": "String", "possible_values": {"Array": "String"}}}, "description": "Return type", "is_required": false},
        {"field_name": "ipa_algorithm_steps", "field_type": {"Array": {"Object": {"step": "Integer", "action": "String", "detail": "String", "code_lines": "String", "decision": "Boolean", "condition": "String", "true_branch": "String", "false_branch": "String"}}}, "description": "Algorithm steps", "is_required": true},
        {"field_name": "ipa_decision_points", "field_type": {"Array": {"Object": {"type": {"Enum": ["if", "switch", "ternary"]}, "condition": "String", "true_action": "String", "false_action": "String", "code_lines": "String"}}}, "description": "Decision points", "is_required": false},
        {"field_name": "ipa_loops", "field_type": {"Array": {"Object": {"type": {"Enum": ["for", "while", "do-while", "stream", "forEach"]}, "condition": "String", "body_description": "String", "code_lines": "String"}}}, "description": "Loop structures", "is_required": false},
        {"field_name": "ipa_pre_conditions", "field_type": {"Array": "String"}, "description": "Preconditions", "is_required": false},
        {"field_name": "ipa_post_conditions", "field_type": {"Array": "String"}, "description": "Postconditions", "is_required": false},
        {"field_name": "ipa_side_effects", "field_type": {"Array": {"Object": {"type": {"Enum": ["DatabaseWrite", "EventEmit", "ExternalCall", "FileWrite", "Log", "CacheUpdate"]}, "description": "String"}}}, "description": "Side effects", "is_required": false},
        {"field_name": "ipa_exceptions", "field_type": {"Array": {"Object": {"type": "String", "condition": "String"}}}, "description": "Thrown exceptions", "is_required": false},
        {"field_name": "ipa_called_methods", "field_type": {"Array": "String"}, "description": "Called methods", "is_required": false},
        {"field_name": "ipa_complexity", "field_type": {"Object": {"cyclomatic": "Integer", "loc": "Integer", "cognitive": "Integer"}}, "description": "Complexity metrics", "is_required": false},
        {"field_name": "ipa_concurrency", "field_type": {"Object": {"pattern": "String", "lock_type": "String", "thread_safe": "Boolean"}}, "description": "Concurrency patterns", "is_required": false},
        {"field_name": "ipa_caching_usage", "field_type": {"Array": {"Object": {"operation": {"Enum": ["get", "put", "evict"]}, "cache_name": "String", "key_expression": "String"}}}, "description": "Caching usage", "is_required": false}
    ]',
    '["BusinessLogic", "CRUD"]',
    205,
    FALSE
);

-- ============================================================================
-- TEMPLATE 7: TMPL_IPA_REPOSITORY
-- Target: ClassType.Repository
-- IPA Document: 02-Module Design, 04-Database Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-repository-v1',
    'Class',
    'IPA Repository Template',
    '1.0',
    'Extract comprehensive repository information for IPA 02-Module Design and 04-Database Design documentation. Includes entity class, query methods, custom queries, and modifying operations.',
    '# Task: Extract Repository Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Repository Source Code
```{{language}}
{{source_code}}
```

## Context
- Repository Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Parent Class: {{extends}}
- Interfaces: {{implements}}

## Instructions
Extract repository information with IPA prefix.
Note: Annotations must be extracted from the source code above.

1. **ipa_entity_class**: Entity class managed by this repository (from generic type)
2. **ipa_repository_type**: ORM-based, MyBatis, JDBC, or Custom (from interface/class hierarchy)
3. **ipa_custom_queries**: Array of query methods with custom query annotation:
   - method_name
   - query: query string (SQL, JPQL, HQL, etc.)
   - query_type: native SQL or ORM query language
   - parameters: query parameters
   - return_type
   - modifying: true if modifying annotation present
   - description: from documentation comment or null
4. **ipa_named_queries**: Array of named query references
5. **ipa_query_methods**: Array of derived query methods (findBy*, countBy*, etc.):
   - method_name
   - return_type
   - derived_from: what the method name implies
6. **ipa_modifying_methods**: Array of data-modifying methods:
   - method_name
   - operation: INSERT, UPDATE, DELETE
   - description
7. **ipa_locking**: Locking strategies used (optimistic, pessimistic)
8. **ipa_entity_graphs**: EntityGraph definitions for fetch optimization
9. **ipa_specification_usage**: Whether Specification API pattern is used

## Example Output
```json
{
  "ipa_entity_class": "User",
  "ipa_repository_type": "JPA",
  "ipa_custom_queries": [
    {"method_name": "findByEmailAndStatus", "query": "SELECT u FROM User u WHERE u.email = :email AND u.status = :status", "query_type": "JPQL", "parameters": ["email", "status"], "return_type": "Optional<User>", "modifying": false}
  ],
  "ipa_named_queries": [],
  "ipa_query_methods": [
    {"method_name": "findByEmail", "return_type": "Optional<User>", "derived_from": "email field lookup"}
  ],
  "ipa_modifying_methods": [
    {"method_name": "deleteByStatus", "operation": "DELETE", "description": "Deletes users by status"}
  ],
  "ipa_locking": null,
  "ipa_entity_graphs": null,
  "ipa_specification_usage": false
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_entity_class", "field_type": "String", "description": "Managed entity class", "is_required": true},
        {"field_name": "ipa_repository_type", "field_type": {"Enum": ["JPA", "MyBatis", "JDBC", "Custom"]}, "description": "Repository type", "is_required": false},
        {"field_name": "ipa_custom_queries", "field_type": {"Array": {"Object": {"method_name": "String", "query": "String", "query_type": {"Enum": ["JPQL", "Native"]}, "parameters": {"Array": "String"}, "return_type": "String", "modifying": "Boolean", "description": "String"}}}, "description": "Custom query methods", "is_required": false},
        {"field_name": "ipa_named_queries", "field_type": {"Array": "String"}, "description": "Named query references", "is_required": false},
        {"field_name": "ipa_query_methods", "field_type": {"Array": {"Object": {"method_name": "String", "return_type": "String", "derived_from": "String"}}}, "description": "Derived query methods", "is_required": false},
        {"field_name": "ipa_modifying_methods", "field_type": {"Array": {"Object": {"method_name": "String", "operation": {"Enum": ["INSERT", "UPDATE", "DELETE"]}, "description": "String"}}}, "description": "Modifying methods", "is_required": false},
        {"field_name": "ipa_locking", "field_type": {"Object": {"type": {"Enum": ["OPTIMISTIC", "PESSIMISTIC_READ", "PESSIMISTIC_WRITE"]}, "timeout": "Integer"}}, "description": "Locking strategy", "is_required": false},
        {"field_name": "ipa_entity_graphs", "field_type": {"Array": {"Object": {"name": "String", "attributes": {"Array": "String"}}}}, "description": "EntityGraph definitions", "is_required": false},
        {"field_name": "ipa_specification_usage", "field_type": "Boolean", "description": "Uses Specification API", "is_required": false}
    ]',
    '["Repository"]',
    206,
    FALSE
);

-- ============================================================================
-- TEMPLATE 8: TMPL_IPA_EXCEPTION
-- Target: ClassType.Exception, StructType.ErrorStruct
-- IPA Document: 08-Error Handling
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-exception-v1',
    'Class',
    'IPA Exception Template',
    '1.0',
    'Extract comprehensive exception information for IPA 08-Error Handling documentation. Includes error code, category, HTTP status, messages, causes, and recovery actions.',
    '# Task: Extract Exception Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Exception Source Code
```{{language}}
{{source_code}}
```

## Context
- Exception Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Parent Class: {{extends}}
- Interfaces: {{implements}}

## Instructions
Extract exception information with IPA prefix.
Note: Annotations must be extracted from the source code above.

1. **ipa_error_code**: Error code constant if defined
2. **ipa_http_status**: HTTP status code from response status annotation or null
3. **ipa_error_category**: Business, Validation, System, Security, NotFound, Conflict, or External (infer from name/usage)
4. **ipa_message_template**: Error message template from constructor/field
5. **ipa_causes**: Array of possible causes (infer from usage context)
6. **ipa_recovery_actions**: Array of suggested recovery actions (from documentation if available)
7. **ipa_thrown_by**: Array of methods that throw this exception (if detectable in file)
8. **ipa_exception_hierarchy**: Exception class hierarchy (parent exceptions)
9. **ipa_fields**: Custom fields/properties on the exception

## Example Output
```json
{
  "ipa_error_code": "USER_001",
  "ipa_http_status": 404,
  "ipa_error_category": "NotFound",
  "ipa_message_template": "User with id {0} not found",
  "ipa_causes": ["User ID does not exist in database", "User was deleted"],
  "ipa_recovery_actions": ["Verify user ID is correct", "Check if user exists before access"],
  "ipa_thrown_by": ["UserService.findById", "UserService.updateUser"],
  "ipa_exception_hierarchy": ["RuntimeException", "Exception"],
  "ipa_fields": [{"name": "userId", "type": "Long"}]
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_error_code", "field_type": "String", "description": "Error code", "is_required": false},
        {"field_name": "ipa_http_status", "field_type": "Integer", "description": "HTTP status code", "is_required": false},
        {"field_name": "ipa_error_category", "field_type": {"Enum": ["Business", "Validation", "System", "Security", "NotFound", "Conflict", "External"]}, "description": "Error category", "is_required": false},
        {"field_name": "ipa_message_template", "field_type": "String", "description": "Message template", "is_required": false},
        {"field_name": "ipa_causes", "field_type": {"Array": "String"}, "description": "Possible causes", "is_required": false},
        {"field_name": "ipa_recovery_actions", "field_type": {"Array": "String"}, "description": "Recovery actions", "is_required": false},
        {"field_name": "ipa_thrown_by", "field_type": {"Array": "String"}, "description": "Methods throwing this exception", "is_required": false},
        {"field_name": "ipa_exception_hierarchy", "field_type": {"Array": "String"}, "description": "Parent exception classes", "is_required": false},
        {"field_name": "ipa_fields", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Exception custom fields", "is_required": false}
    ]',
    '["Exception"]',
    207,
    FALSE
);

-- ============================================================================
-- TEMPLATE 9: TMPL_IPA_ENUM
-- Target: EnumType.StatusEnum, EnumType.TypeEnum, EnumType.ErrorCodeEnum
-- IPA Document: 04-Database Design, 08-Error Handling
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-enum-v1',
    'Class',
    'IPA Enum Template',
    '1.0',
    'Extract comprehensive enum information for IPA 04-Database Design and 08-Error Handling documentation. Includes enum values with codes, descriptions, and database storage type.',
    '# Task: Extract Enum Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Enum Source Code
```{{language}}
{{source_code}}
```

## Context
- Enum Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract enum information with IPA prefix.

1. **ipa_enum_type**: Status, Type, ErrorCode, Config, or Flag (infer from name/usage)
2. **ipa_values**: Array of enum value definitions:
   - name: enum constant name
   - code: code value if has code field (e.g., "A" for ACTIVE)
   - numeric_value: ordinal or numeric value if used
   - description: from documentation comment or null
   - display_name: from displayName field or null
3. **ipa_used_in_entities**: Array of entity classes that use this enum (if detectable)
4. **ipa_db_column_type**: How stored in DB: VARCHAR, INT, or null if unknown
5. **ipa_implements_interfaces**: Interfaces implemented by this enum
6. **ipa_custom_methods**: Custom methods defined in the enum

## Example Output
```json
{
  "ipa_enum_type": "Status",
  "ipa_values": [
    {"name": "ACTIVE", "code": "A", "numeric_value": 0, "description": "Active status", "display_name": "Active"},
    {"name": "INACTIVE", "code": "I", "numeric_value": 1, "description": "Inactive status", "display_name": "Inactive"}
  ],
  "ipa_used_in_entities": ["User", "Product"],
  "ipa_db_column_type": "VARCHAR",
  "ipa_implements_interfaces": [],
  "ipa_custom_methods": []
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_enum_type", "field_type": {"Enum": ["Status", "Type", "ErrorCode", "Config", "Flag"]}, "description": "Enum type", "is_required": false},
        {"field_name": "ipa_values", "field_type": {"Array": {"Object": {"name": "String", "code": "String", "numeric_value": "Integer", "description": "String", "display_name": "String"}}}, "description": "Enum values", "is_required": true},
        {"field_name": "ipa_used_in_entities", "field_type": {"Array": "String"}, "description": "Entities using this enum", "is_required": false},
        {"field_name": "ipa_db_column_type", "field_type": {"Enum": ["VARCHAR", "INT", "CHAR"]}, "description": "Database storage type", "is_required": false},
        {"field_name": "ipa_implements_interfaces", "field_type": {"Array": "String"}, "description": "Implemented interfaces", "is_required": false},
        {"field_name": "ipa_custom_methods", "field_type": {"Array": {"Object": {"name": "String", "return_type": "String", "description": "String"}}}, "description": "Custom enum methods", "is_required": false}
    ]',
    '["StatusEnum", "TypeEnum", "ErrorCodeEnum"]',
    208,
    FALSE
);

-- ============================================================================
-- TEMPLATE 10: TMPL_IPA_VIEW
-- Target: ClassType.View (DynamicNode)
-- IPA Document: 03-Screen Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-view-v1',
    'DynamicNode',
    'IPA View Template',
    '1.0',
    'Extract comprehensive view/screen information for IPA 03-Screen Design documentation. Includes view type, route, form fields, data bindings, actions, and API calls.',
    '# Task: Extract View/Screen Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## View Source Code
```{{language}}
{{source_code}}
```

## Context
- View Name: {{entity_name}}
- File: {{file_path}}
- Language: {{language}}
- Node Type: {{entity_type}}

## Instructions
Extract view information with IPA prefix.

1. **ipa_view_type**: Page, Component, Fragment, Layout, or Dialog (infer from structure)
2. **ipa_title**: Page/component title from <title> or heading element
3. **ipa_route_path**: URL route if found in router config or null
4. **ipa_parent_layout**: Parent layout template from extends/layout directive
5. **ipa_includes**: Array of included components/templates
6. **ipa_form_fields**: Array of form inputs:
   - id, name, type (text, number, select, checkbox, etc.)
   - label, required, validation_rules
7. **ipa_data_bindings**: Array of data binding expressions:
   - expression: the binding expression (${}, {{}}, v-model, etc.)
   - type: interpolation, two-way, event
   - target: what it binds to
8. **ipa_actions**: Array of user actions:
   - element: button, link, etc.
   - event: click, submit, etc.
   - handler: handler function or navigation target
   - label: button/link text
9. **ipa_api_calls**: Array of API endpoints called:
   - endpoint, method, purpose
10. **ipa_validations**: Array of client-side validation rules
11. **ipa_js_imports**: JavaScript/TypeScript imports used
12. **ipa_css_classes**: Main CSS classes used for styling
13. **ipa_accessibility**: Accessibility features (aria labels, roles)

## Example Output
```json
{
  "ipa_view_type": "Page",
  "ipa_title": "User Registration",
  "ipa_route_path": "/register",
  "ipa_parent_layout": "MainLayout",
  "ipa_includes": ["Header", "Footer", "FormInput"],
  "ipa_form_fields": [
    {"id": "email", "name": "email", "type": "email", "label": "Email Address", "required": true, "validation_rules": ["required", "email"]}
  ],
  "ipa_data_bindings": [
    {"expression": "user.email", "type": "two-way", "target": "email input"}
  ],
  "ipa_actions": [
    {"element": "button", "event": "click", "handler": "submitForm", "label": "Register"}
  ],
  "ipa_api_calls": [
    {"endpoint": "/api/users", "method": "POST", "purpose": "Create user account"}
  ],
  "ipa_validations": [{"field": "email", "rule": "email", "message": "Invalid email"}],
  "ipa_js_imports": null,
  "ipa_css_classes": null,
  "ipa_accessibility": null
}
```

Return ONLY valid JSON. Set null for any field that cannot be determined from code.',
    '[
        {"field_name": "ipa_view_type", "field_type": {"Enum": ["Page", "Component", "Fragment", "Layout", "Dialog"]}, "description": "View type", "is_required": false},
        {"field_name": "ipa_title", "field_type": "String", "description": "Page/component title", "is_required": false},
        {"field_name": "ipa_route_path", "field_type": "String", "description": "URL route", "is_required": false},
        {"field_name": "ipa_parent_layout", "field_type": "String", "description": "Parent layout", "is_required": false},
        {"field_name": "ipa_includes", "field_type": {"Array": "String"}, "description": "Included components", "is_required": false},
        {"field_name": "ipa_form_fields", "field_type": {"Array": {"Object": {"id": "String", "name": "String", "type": "String", "label": "String", "required": "Boolean", "validation_rules": {"Array": "String"}}}}, "description": "Form fields", "is_required": false},
        {"field_name": "ipa_data_bindings", "field_type": {"Array": {"Object": {"expression": "String", "type": {"Enum": ["interpolation", "two-way", "event", "attribute"]}, "target": "String"}}}, "description": "Data bindings", "is_required": false},
        {"field_name": "ipa_actions", "field_type": {"Array": {"Object": {"element": "String", "event": "String", "handler": "String", "label": "String"}}}, "description": "User actions", "is_required": false},
        {"field_name": "ipa_api_calls", "field_type": {"Array": {"Object": {"endpoint": "String", "method": "String", "purpose": "String"}}}, "description": "API calls", "is_required": false},
        {"field_name": "ipa_validations", "field_type": {"Array": {"Object": {"field": "String", "rule": "String", "message": "String"}}}, "description": "Client validations", "is_required": false},
        {"field_name": "ipa_js_imports", "field_type": {"Array": "String"}, "description": "JS/TS imports", "is_required": false},
        {"field_name": "ipa_css_classes", "field_type": {"Array": "String"}, "description": "Main CSS classes", "is_required": false},
        {"field_name": "ipa_accessibility", "field_type": {"Object": {"aria_labels": {"Array": "String"}, "roles": {"Array": "String"}, "keyboard_navigation": "Boolean"}}, "description": "Accessibility features", "is_required": false}
    ]',
    '["View"]',
    209,
    FALSE
);

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Count IPA templates
SELECT COUNT(*) as ipa_template_count
FROM default_enrichment_templates
WHERE id LIKE 'tmpl-ipa-%';

-- List all IPA templates
SELECT id, entity_type, template_name, node_classifications, display_order
FROM default_enrichment_templates
WHERE id LIKE 'tmpl-ipa-%'
ORDER BY display_order;
