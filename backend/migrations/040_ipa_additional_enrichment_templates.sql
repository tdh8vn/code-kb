-- Migration: Additional IPA Enrichment Templates for Non-Class Languages and Architectural Patterns
-- Description: Insert IPA-specific enrichment templates for:
--              1. Module/File level entities (Python, JS/TS, C, Go) - display_order 210-213
--              2. Standalone Functions - display_order 220-222
--              3. Architectural Patterns (Config, Middleware, Factory, etc.) - display_order 230-237
-- Date: 2025-12-24
-- Reference: Extends 039_ipa_enrichment_templates.sql
--
-- IMPORTANT: These templates use 'ipa_' prefix for all IPA-specific fields
-- IMPORTANT: All templates include STRICT RULE to prevent AI fabrication

-- ============================================================================
-- PART 1: MODULE/FILE-LEVEL TEMPLATES (210-213)
-- For languages without classes or for file/module level code
-- ============================================================================

-- ============================================================================
-- TEMPLATE: TMPL_IPA_PYTHON_MODULE (display_order: 210)
-- Target: Python modules with standalone functions
-- IPA Document: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-python-module-v1',
    'Module',
    'IPA Python Module Template',
    '1.0',
    'Extract comprehensive Python module information for IPA 02-Module Design documentation. Includes module docstring, __all__ exports, module-level variables/constants, standalone functions, and import dependencies.',
    '# Task: Extract Python Module Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Module Source Code
```{{language}}
{{source_code}}
```

## Context
- Module Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract Python module information with IPA prefix.

1. **ipa_module_docstring**: Module-level docstring (first string literal at module level)
2. **ipa_module_purpose**: Business purpose (infer from docstring/content)
3. **ipa_all_exports**: Array of names in __all__ list
4. **ipa_public_functions**: Array of public standalone functions:
   - name, signature, docstring, is_async, decorators, return_type
5. **ipa_private_functions**: Array of private functions (starting with _)
6. **ipa_module_constants**: Array of module-level UPPER_CASE constants
7. **ipa_module_variables**: Array of module-level mutable variables
8. **ipa_class_definitions**: Array of classes defined (name, description, is_dataclass)
9. **ipa_imports**: Array of import statements with module, names, alias, import_type
10. **ipa_type_aliases**: Array of type alias definitions
11. **ipa_module_type**: Utility, Domain, API, Config, Test, or Init
12. **ipa_init_code**: Description of module-level initialization code

## Example Output
```json
{
  "ipa_module_docstring": "User authentication utilities.",
  "ipa_module_purpose": "Provides authentication helpers",
  "ipa_all_exports": ["authenticate", "authorize"],
  "ipa_public_functions": [{"name": "authenticate", "signature": "authenticate(username: str, password: str) -> User", "is_async": false}],
  "ipa_private_functions": [],
  "ipa_module_constants": [{"name": "TOKEN_EXPIRY", "value": "3600", "type": "int"}],
  "ipa_module_variables": [],
  "ipa_class_definitions": [],
  "ipa_imports": [{"module": "hashlib", "names": null, "alias": null, "import_type": "standard"}],
  "ipa_type_aliases": null,
  "ipa_module_type": "Utility",
  "ipa_init_code": null
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_module_docstring", "field_type": "String", "description": "Module-level docstring", "is_required": false},
        {"field_name": "ipa_module_purpose", "field_type": "String", "description": "Business purpose", "is_required": true},
        {"field_name": "ipa_all_exports", "field_type": {"Array": "String"}, "description": "__all__ export list", "is_required": false},
        {"field_name": "ipa_public_functions", "field_type": {"Array": {"Object": {"name": "String", "signature": "String", "docstring": "String", "is_async": "Boolean", "decorators": {"Array": "String"}, "return_type": "String"}}}, "description": "Public functions", "is_required": true},
        {"field_name": "ipa_private_functions", "field_type": {"Array": {"Object": {"name": "String", "signature": "String", "docstring": "String"}}}, "description": "Private functions", "is_required": false},
        {"field_name": "ipa_module_constants", "field_type": {"Array": {"Object": {"name": "String", "value": "String", "type": "String"}}}, "description": "Module constants", "is_required": false},
        {"field_name": "ipa_module_variables", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "initial_value": "String"}}}, "description": "Module variables", "is_required": false},
        {"field_name": "ipa_class_definitions", "field_type": {"Array": {"Object": {"name": "String", "description": "String", "is_dataclass": "Boolean"}}}, "description": "Classes in module", "is_required": false},
        {"field_name": "ipa_imports", "field_type": {"Array": {"Object": {"module": "String", "names": {"Array": "String"}, "alias": "String", "import_type": {"Enum": ["standard", "third_party", "local"]}}}}, "description": "Import statements", "is_required": true},
        {"field_name": "ipa_type_aliases", "field_type": {"Array": {"Object": {"name": "String", "definition": "String"}}}, "description": "Type aliases", "is_required": false},
        {"field_name": "ipa_module_type", "field_type": {"Enum": ["Utility", "Domain", "API", "Config", "Test", "Init"]}, "description": "Module type", "is_required": false},
        {"field_name": "ipa_init_code", "field_type": "String", "description": "Init code description", "is_required": false}
    ]',
    '["DomainModule", "InfraModule", "APIModule", "DataModule", "UtilModule", "ConfigModule", "Unknown"]',
    210,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_JS_MODULE (display_order: 211)
-- Target: JavaScript/TypeScript ES6 modules
-- IPA Document: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-js-module-v1',
    'Module',
    'IPA JavaScript/TypeScript Module Template',
    '1.0',
    'Extract comprehensive JavaScript/TypeScript module information for IPA 02-Module Design documentation. Includes named exports, default export, module-level functions, constants, and ES6 imports.',
    '# Task: Extract JavaScript/TypeScript Module Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Module Source Code
```{{language}}
{{source_code}}
```

## Context
- Module Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract JavaScript/TypeScript module information with IPA prefix.

1. **ipa_module_purpose**: Business purpose of this module
2. **ipa_default_export**: Default export info (name, type, description)
3. **ipa_named_exports**: Array of named exports (name, type, is_reexport, original_module)
4. **ipa_exported_functions**: Array of exported functions with signature, is_async, jsdoc, return_type
5. **ipa_exported_constants**: Array of exported constants with type, value, is_frozen
6. **ipa_type_exports**: Array of TypeScript type/interface exports (name, kind, extends, members_count)
7. **ipa_imports**: Array of ES6 imports with source, default_import, named_imports, namespace_import
8. **ipa_module_type**: React component, API client, Utility, Hook, Context, Store, Config, Test
9. **ipa_react_hooks**: Array of React hooks used (if React module)
10. **ipa_has_side_effects**: Boolean indicating side effects on import
11. **ipa_barrel_exports**: Boolean indicating if this is a barrel/index file

## Example Output
```json
{
  "ipa_module_purpose": "API client for user management",
  "ipa_default_export": null,
  "ipa_named_exports": [{"name": "fetchUser", "type": "function", "is_reexport": false}],
  "ipa_exported_functions": [{"name": "fetchUser", "signature": "(id: string): Promise<UserDTO>", "is_async": true, "return_type": "Promise<UserDTO>"}],
  "ipa_exported_constants": [{"name": "API_BASE_URL", "type": "string", "value": "\"/api/v1/users\""}],
  "ipa_type_exports": [{"name": "UserDTO", "kind": "interface", "members_count": 5}],
  "ipa_imports": [{"source": "axios", "default_import": "axios", "named_imports": []}],
  "ipa_module_type": "API client",
  "ipa_react_hooks": null,
  "ipa_has_side_effects": false,
  "ipa_barrel_exports": false
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_module_purpose", "field_type": "String", "description": "Module purpose", "is_required": true},
        {"field_name": "ipa_default_export", "field_type": {"Object": {"name": "String", "type": {"Enum": ["function", "class", "object", "value"]}, "description": "String"}}, "description": "Default export", "is_required": false},
        {"field_name": "ipa_named_exports", "field_type": {"Array": {"Object": {"name": "String", "type": {"Enum": ["function", "class", "const", "let", "type", "interface", "enum"]}, "is_reexport": "Boolean", "original_module": "String"}}}, "description": "Named exports", "is_required": true},
        {"field_name": "ipa_exported_functions", "field_type": {"Array": {"Object": {"name": "String", "signature": "String", "is_async": "Boolean", "jsdoc": "String", "return_type": "String"}}}, "description": "Exported functions", "is_required": false},
        {"field_name": "ipa_exported_constants", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "value": "String", "is_frozen": "Boolean"}}}, "description": "Exported constants", "is_required": false},
        {"field_name": "ipa_type_exports", "field_type": {"Array": {"Object": {"name": "String", "kind": {"Enum": ["type", "interface", "enum"]}, "extends": {"Array": "String"}, "members_count": "Integer"}}}, "description": "TypeScript exports", "is_required": false},
        {"field_name": "ipa_imports", "field_type": {"Array": {"Object": {"source": "String", "default_import": "String", "named_imports": {"Array": {"Object": {"name": "String", "alias": "String"}}}, "namespace_import": "String", "is_type_only": "Boolean"}}}, "description": "Import statements", "is_required": true},
        {"field_name": "ipa_module_type", "field_type": {"Enum": ["React component", "API client", "Utility", "Hook", "Context", "Store", "Config", "Test"]}, "description": "Module type", "is_required": false},
        {"field_name": "ipa_react_hooks", "field_type": {"Array": {"Object": {"hook_name": "String", "usage_count": "Integer"}}}, "description": "React hooks used", "is_required": false},
        {"field_name": "ipa_has_side_effects", "field_type": "Boolean", "description": "Has side effects", "is_required": false},
        {"field_name": "ipa_barrel_exports", "field_type": "Boolean", "description": "Is barrel file", "is_required": false}
    ]',
    '["DomainModule", "InfraModule", "APIModule", "UIModule", "DataModule", "UtilModule", "ConfigModule", "Unknown"]',
    211,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_C_SOURCE (display_order: 212)
-- Target: C source files with functions, structs, macros
-- IPA Document: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-c-source-v1',
    'File',
    'IPA C Source File Template',
    '1.0',
    'Extract comprehensive C source file information for IPA 02-Module Design documentation. Includes function prototypes, struct/typedef definitions, global variables, macros/defines, and include headers.',
    '# Task: Extract C Source File Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## C Source File
```{{language}}
{{source_code}}
```

## Context
- File Name: {{entity_name}}
- File Path: {{file_path}}
- Language: {{language}}

## Instructions
Extract C source file information with IPA prefix.

1. **ipa_file_purpose**: Purpose of this file
2. **ipa_file_header**: File header comment (copyright, author)
3. **ipa_include_headers**: Array of #include directives (header, is_system, purpose)
4. **ipa_macros**: Array of #define macros (name, value, parameters, description)
5. **ipa_typedefs**: Array of typedef definitions (name, original_type, description)
6. **ipa_structs**: Array of struct definitions (name, typedef_name, members, is_packed)
7. **ipa_unions**: Array of union definitions
8. **ipa_enums**: Array of enum definitions
9. **ipa_global_variables**: Array of global variables (name, type, storage_class, is_const)
10. **ipa_function_prototypes**: Array of function declarations
11. **ipa_function_definitions**: Array of function definitions with brief_description, line_count
12. **ipa_static_functions**: Array of static function names
13. **ipa_conditional_compilation**: Array of #ifdef/#ifndef blocks

## Example Output
```json
{
  "ipa_file_purpose": "Memory allocation utilities",
  "ipa_file_header": "Copyright 2024 Example Inc.",
  "ipa_include_headers": [{"header": "stdlib.h", "is_system": true, "purpose": "Standard library"}],
  "ipa_macros": [{"name": "MAX_SIZE", "value": "1024", "parameters": null, "description": "Max buffer size"}],
  "ipa_typedefs": [{"name": "mem_block_t", "original_type": "struct mem_block", "description": "Memory block"}],
  "ipa_structs": [{"name": "mem_block", "typedef_name": "mem_block_t", "members": [], "is_packed": false}],
  "ipa_unions": null,
  "ipa_enums": null,
  "ipa_global_variables": [],
  "ipa_function_prototypes": [],
  "ipa_function_definitions": [{"name": "mem_alloc", "return_type": "void*", "parameters": [], "brief_description": "Allocate memory", "line_count": 25}],
  "ipa_static_functions": ["init_pool"],
  "ipa_conditional_compilation": [{"condition": "DEBUG", "purpose": "Debug logging"}]
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_file_purpose", "field_type": "String", "description": "File purpose", "is_required": true},
        {"field_name": "ipa_file_header", "field_type": "String", "description": "Header comment", "is_required": false},
        {"field_name": "ipa_include_headers", "field_type": {"Array": {"Object": {"header": "String", "is_system": "Boolean", "purpose": "String"}}}, "description": "Include directives", "is_required": true},
        {"field_name": "ipa_macros", "field_type": {"Array": {"Object": {"name": "String", "value": "String", "parameters": {"Array": "String"}, "description": "String"}}}, "description": "Macro definitions", "is_required": false},
        {"field_name": "ipa_typedefs", "field_type": {"Array": {"Object": {"name": "String", "original_type": "String", "description": "String"}}}, "description": "Typedef definitions", "is_required": false},
        {"field_name": "ipa_structs", "field_type": {"Array": {"Object": {"name": "String", "typedef_name": "String", "members": {"Array": {"Object": {"name": "String", "type": "String"}}}, "is_packed": "Boolean"}}}, "description": "Struct definitions", "is_required": false},
        {"field_name": "ipa_unions", "field_type": {"Array": {"Object": {"name": "String", "members": {"Array": {"Object": {"name": "String", "type": "String"}}}}}}, "description": "Union definitions", "is_required": false},
        {"field_name": "ipa_enums", "field_type": {"Array": {"Object": {"name": "String", "values": {"Array": {"Object": {"name": "String", "value": "Integer"}}}}}}, "description": "Enum definitions", "is_required": false},
        {"field_name": "ipa_global_variables", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "storage_class": {"Enum": ["static", "extern", "none"]}, "is_const": "Boolean"}}}, "description": "Global variables", "is_required": false},
        {"field_name": "ipa_function_definitions", "field_type": {"Array": {"Object": {"name": "String", "return_type": "String", "parameters": {"Array": {"Object": {"name": "String", "type": "String"}}}, "brief_description": "String", "line_count": "Integer"}}}, "description": "Function definitions", "is_required": true},
        {"field_name": "ipa_static_functions", "field_type": {"Array": "String"}, "description": "Static functions", "is_required": false},
        {"field_name": "ipa_conditional_compilation", "field_type": {"Array": {"Object": {"condition": "String", "purpose": "String"}}}, "description": "Conditional compilation", "is_required": false}
    ]',
    '[]',
    212,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_GO_PACKAGE (display_order: 213)
-- Target: Go packages with package-level functions and types
-- IPA Document: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-go-package-v1',
    'Module',
    'IPA Go Package Template',
    '1.0',
    'Extract comprehensive Go package information for IPA 02-Module Design documentation. Includes package documentation, package-level functions, variables/constants, init functions, and type definitions.',
    '# Task: Extract Go Package Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Go Package Source Code
```{{language}}
{{source_code}}
```

## Context
- Package Name: {{entity_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract Go package information with IPA prefix.

1. **ipa_package_name**: Package name from package declaration
2. **ipa_package_doc**: Package documentation comment (godoc)
3. **ipa_package_purpose**: Business purpose of this package
4. **ipa_imports**: Array of imports (path, alias, is_standard)
5. **ipa_exported_functions**: Array of exported (capitalized) functions
6. **ipa_unexported_functions**: Array of unexported (lowercase) functions
7. **ipa_constants**: Array of const declarations
8. **ipa_variables**: Array of var declarations
9. **ipa_type_definitions**: Array of type definitions (struct, interface, alias, named)
10. **ipa_structs**: Array of struct type definitions with fields and embeds
11. **ipa_interfaces**: Array of interface definitions
12. **ipa_init_functions**: Array of init() function descriptions
13. **ipa_error_types**: Array of custom error types
14. **ipa_concurrency**: Concurrency patterns (uses_goroutines, uses_channels, uses_sync)

## Example Output
```json
{
  "ipa_package_name": "auth",
  "ipa_package_doc": "Package auth provides authentication utilities.",
  "ipa_package_purpose": "Handle user authentication and JWT management",
  "ipa_imports": [{"path": "context", "alias": null, "is_standard": true}],
  "ipa_exported_functions": [{"name": "Authenticate", "signature": "(ctx context.Context, username, password string) (*User, error)", "returns_error": true}],
  "ipa_unexported_functions": [{"name": "hashPassword", "signature": "(password string) string"}],
  "ipa_constants": [{"name": "TokenExpiry", "type": "time.Duration", "value": "24 * time.Hour", "is_exported": true}],
  "ipa_variables": [],
  "ipa_type_definitions": [],
  "ipa_structs": [{"name": "User", "fields": [{"name": "ID", "type": "int64", "tag": "json:\"id\"", "is_exported": true}], "is_exported": true}],
  "ipa_interfaces": [],
  "ipa_init_functions": [{"order": 1, "description": "Initialize default config", "side_effects": ["Sets global config"]}],
  "ipa_error_types": ["AuthError"],
  "ipa_concurrency": {"uses_goroutines": false, "uses_channels": false, "uses_sync": true}
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_package_name", "field_type": "String", "description": "Package name", "is_required": true},
        {"field_name": "ipa_package_doc", "field_type": "String", "description": "Package documentation", "is_required": false},
        {"field_name": "ipa_package_purpose", "field_type": "String", "description": "Package purpose", "is_required": true},
        {"field_name": "ipa_imports", "field_type": {"Array": {"Object": {"path": "String", "alias": "String", "is_standard": "Boolean"}}}, "description": "Import statements", "is_required": true},
        {"field_name": "ipa_exported_functions", "field_type": {"Array": {"Object": {"name": "String", "signature": "String", "receiver": "String", "doc_comment": "String", "returns_error": "Boolean"}}}, "description": "Exported functions", "is_required": true},
        {"field_name": "ipa_unexported_functions", "field_type": {"Array": {"Object": {"name": "String", "signature": "String", "doc_comment": "String"}}}, "description": "Unexported functions", "is_required": false},
        {"field_name": "ipa_constants", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "value": "String", "is_exported": "Boolean", "is_iota": "Boolean"}}}, "description": "Constants", "is_required": false},
        {"field_name": "ipa_variables", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "is_exported": "Boolean"}}}, "description": "Variables", "is_required": false},
        {"field_name": "ipa_structs", "field_type": {"Array": {"Object": {"name": "String", "fields": {"Array": {"Object": {"name": "String", "type": "String", "tag": "String", "is_exported": "Boolean"}}}, "embeds": {"Array": "String"}, "is_exported": "Boolean"}}}, "description": "Struct definitions", "is_required": false},
        {"field_name": "ipa_interfaces", "field_type": {"Array": {"Object": {"name": "String", "methods": {"Array": {"Object": {"name": "String", "signature": "String"}}}, "is_exported": "Boolean"}}}, "description": "Interfaces", "is_required": false},
        {"field_name": "ipa_init_functions", "field_type": {"Array": {"Object": {"order": "Integer", "description": "String", "side_effects": {"Array": "String"}}}}, "description": "Init functions", "is_required": false},
        {"field_name": "ipa_error_types", "field_type": {"Array": "String"}, "description": "Custom error types", "is_required": false},
        {"field_name": "ipa_concurrency", "field_type": {"Object": {"uses_goroutines": "Boolean", "uses_channels": "Boolean", "uses_sync": "Boolean"}}, "description": "Concurrency patterns", "is_required": false}
    ]',
    '["DomainModule", "InfraModule", "APIModule", "DataModule", "UtilModule", "ConfigModule", "Unknown"]',
    213,
    FALSE
);

-- ============================================================================
-- PART 2: STANDALONE FUNCTION TEMPLATES (220-222)
-- For functions not inside classes
-- ============================================================================

-- ============================================================================
-- TEMPLATE: TMPL_IPA_STANDALONE_FUNCTION (display_order: 220)
-- Target: General standalone functions
-- IPA Document: 02-Module Design, 07-Process Flow
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-standalone-function-v1',
    'Function',
    'IPA Standalone Function Template',
    '1.0',
    'Extract comprehensive standalone function information for IPA 02-Module Design and 07-Process Flow documentation. Includes algorithm steps, parameters, side effects, error handling, and dependencies.',
    '# Task: Extract Standalone Function Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Function Source Code
```{{language}}
{{source_code}}
```

## Context
- Function Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Signature: {{signature}}

## Instructions
Extract standalone function details with IPA prefix.

1. **ipa_function_purpose**: What this function does (1-2 sentences)
2. **ipa_function_type**: Handler, Processor, Validator, Transformer, Factory, or General
3. **ipa_parameters**: Array of input parameters with name, type, description, default_value, validation
4. **ipa_return_type**: Return value details (type, description, possible_values, can_be_null)
5. **ipa_algorithm_steps**: Array of processing steps (step, action, detail, is_decision, condition, true_branch, false_branch)
6. **ipa_side_effects**: Array of side effects (type, description)
7. **ipa_error_handling**: Array of errors/exceptions (type, condition, handling)
8. **ipa_dependencies**: Array of dependencies (name, type, purpose)
9. **ipa_complexity**: Complexity metrics (cyclomatic, loc, cognitive)
10. **ipa_async_info**: Async information (is_async, awaits, returns_promise)

## Example Output
```json
{
  "ipa_function_purpose": "Validates user input and returns sanitized data",
  "ipa_function_type": "Validator",
  "ipa_parameters": [{"name": "data", "type": "dict", "description": "Raw input", "default_value": null, "validation": ["NotNull"]}],
  "ipa_return_type": {"type": "dict", "description": "Sanitized data", "can_be_null": false},
  "ipa_algorithm_steps": [{"step": 1, "action": "Validate input", "is_decision": true, "condition": "data is None", "true_branch": "raise ValueError"}],
  "ipa_side_effects": [],
  "ipa_error_handling": [{"type": "ValueError", "condition": "Input is None", "handling": "throw"}],
  "ipa_dependencies": [{"name": "sanitize_string", "type": "Function", "purpose": "Sanitize strings"}],
  "ipa_complexity": {"cyclomatic": 3, "loc": 15, "cognitive": 4},
  "ipa_async_info": null
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_function_purpose", "field_type": "String", "description": "Function purpose", "is_required": true},
        {"field_name": "ipa_function_type", "field_type": {"Enum": ["Handler", "Processor", "Validator", "Transformer", "Factory", "General"]}, "description": "Function type", "is_required": false},
        {"field_name": "ipa_parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String", "default_value": "String", "validation": {"Array": "String"}}}}, "description": "Parameters", "is_required": false},
        {"field_name": "ipa_return_type", "field_type": {"Object": {"type": "String", "description": "String", "possible_values": {"Array": "String"}, "can_be_null": "Boolean"}}, "description": "Return type", "is_required": false},
        {"field_name": "ipa_algorithm_steps", "field_type": {"Array": {"Object": {"step": "Integer", "action": "String", "detail": "String", "is_decision": "Boolean", "condition": "String", "true_branch": "String", "false_branch": "String"}}}, "description": "Algorithm steps", "is_required": true},
        {"field_name": "ipa_side_effects", "field_type": {"Array": {"Object": {"type": {"Enum": ["DatabaseWrite", "FileWrite", "NetworkCall", "GlobalMutation", "Log", "Print"]}, "description": "String"}}}, "description": "Side effects", "is_required": false},
        {"field_name": "ipa_error_handling", "field_type": {"Array": {"Object": {"type": "String", "condition": "String", "handling": {"Enum": ["throw", "catch", "return_error"]}}}}, "description": "Error handling", "is_required": false},
        {"field_name": "ipa_dependencies", "field_type": {"Array": {"Object": {"name": "String", "type": {"Enum": ["Function", "Module", "ExternalLibrary"]}, "purpose": "String"}}}, "description": "Dependencies", "is_required": false},
        {"field_name": "ipa_complexity", "field_type": {"Object": {"cyclomatic": "Integer", "loc": "Integer", "cognitive": "Integer"}}, "description": "Complexity", "is_required": false},
        {"field_name": "ipa_async_info", "field_type": {"Object": {"is_async": "Boolean", "awaits": {"Array": "String"}, "returns_promise": "Boolean"}}, "description": "Async info", "is_required": false}
    ]',
    '["Handler", "Processor", "Validator", "Transformer", "BatchStep", "Factory", "Unknown"]',
    220,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_UTILITY_FUNCTION (display_order: 221)
-- Target: Utility/helper functions
-- IPA Document: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-utility-function-v1',
    'Function',
    'IPA Utility Function Template',
    '1.0',
    'Extract utility/helper function information for IPA 02-Module Design documentation. Includes pure function indicator, input/output transformation, edge cases, performance characteristics.',
    '# Task: Extract Utility Function Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Function Source Code
```{{language}}
{{source_code}}
```

## Context
- Function Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract utility function details with IPA prefix.

1. **ipa_is_pure_function**: Boolean - true if no side effects
2. **ipa_function_purpose**: Brief description
3. **ipa_utility_category**: String, Format, Parse, Convert, Calculate, Validate, Generate, Sort, Filter, Other
4. **ipa_input_output**: Input to output transformation (input_description, output_description, transformation)
5. **ipa_parameters**: Array of parameters with name, type, description
6. **ipa_return_type**: Return type with description
7. **ipa_edge_cases**: Array of edge cases handled (case, handling, returns)
8. **ipa_performance**: Performance (time_complexity, space_complexity, notes)
9. **ipa_reusability**: Reusability scope (scope, stateless, external_dependencies)

## Example Output
```json
{
  "ipa_is_pure_function": true,
  "ipa_function_purpose": "Formats date to ISO 8601 string",
  "ipa_utility_category": "Format",
  "ipa_input_output": {"input_description": "Date object", "output_description": "ISO string", "transformation": "Convert to YYYY-MM-DD format"},
  "ipa_parameters": [{"name": "date", "type": "Date", "description": "Date to format"}],
  "ipa_return_type": {"type": "string", "description": "Formatted date"},
  "ipa_edge_cases": [{"case": "null input", "handling": "Returns empty string", "returns": "\"\""}],
  "ipa_performance": {"time_complexity": "O(1)", "space_complexity": "O(1)", "notes": null},
  "ipa_reusability": {"scope": "SystemWide", "stateless": true, "external_dependencies": []}
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_is_pure_function", "field_type": "Boolean", "description": "Is pure function", "is_required": true},
        {"field_name": "ipa_function_purpose", "field_type": "String", "description": "Function purpose", "is_required": true},
        {"field_name": "ipa_utility_category", "field_type": {"Enum": ["String", "Format", "Parse", "Convert", "Calculate", "Validate", "Generate", "Sort", "Filter", "Other"]}, "description": "Category", "is_required": false},
        {"field_name": "ipa_input_output", "field_type": {"Object": {"input_description": "String", "output_description": "String", "transformation": "String"}}, "description": "Input/output", "is_required": true},
        {"field_name": "ipa_parameters", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String"}}}, "description": "Parameters", "is_required": false},
        {"field_name": "ipa_return_type", "field_type": {"Object": {"type": "String", "description": "String"}}, "description": "Return type", "is_required": false},
        {"field_name": "ipa_edge_cases", "field_type": {"Array": {"Object": {"case": "String", "handling": "String", "returns": "String"}}}, "description": "Edge cases", "is_required": false},
        {"field_name": "ipa_performance", "field_type": {"Object": {"time_complexity": "String", "space_complexity": "String", "notes": "String"}}, "description": "Performance", "is_required": false},
        {"field_name": "ipa_reusability", "field_type": {"Object": {"scope": {"Enum": ["Module", "Package", "Application", "SystemWide"]}, "stateless": "Boolean", "external_dependencies": {"Array": "String"}}}, "description": "Reusability", "is_required": false}
    ]',
    '["Utility"]',
    221,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_HANDLER_FUNCTION (display_order: 222)
-- Target: HTTP handler functions (Express, Flask, FastAPI, etc.)
-- IPA Document: 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-handler-function-v1',
    'Function',
    'IPA Handler Function Template',
    '1.0',
    'Extract HTTP handler function information for IPA 05-Interface Design documentation. For standalone route handlers in Express, Flask, FastAPI, Actix, etc.',
    '# Task: Extract HTTP Handler Function Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Handler Source Code
```{{language}}
{{source_code}}
```

## Context
- Function Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract HTTP handler function details with IPA prefix.

1. **ipa_http_method**: GET, POST, PUT, PATCH, DELETE
2. **ipa_route_path**: URL route path
3. **ipa_operation_id**: Unique operation ID (use function name)
4. **ipa_handler_description**: What this handler does
5. **ipa_path_params**: Array of path parameters (name, type, description, validation)
6. **ipa_query_params**: Array of query parameters (name, type, required, default_value, description)
7. **ipa_request_body**: Request body schema (required, content_type, schema_class, fields)
8. **ipa_response_format**: Response info (success_status, content_type, schema_class, description)
9. **ipa_middleware**: Array of middleware/decorators (name, purpose)
10. **ipa_authentication**: Auth requirements (required, type, roles, permissions)
11. **ipa_error_responses**: Array of error responses (status_code, error_code, condition, description)
12. **ipa_rate_limiting**: Rate limiting config (enabled, limit, window)

## Example Output
```json
{
  "ipa_http_method": "POST",
  "ipa_route_path": "/api/users",
  "ipa_operation_id": "create_user",
  "ipa_handler_description": "Creates a new user account",
  "ipa_path_params": [],
  "ipa_query_params": [],
  "ipa_request_body": {"required": true, "content_type": "application/json", "schema_class": "CreateUserRequest"},
  "ipa_response_format": {"success_status": 201, "content_type": "application/json", "schema_class": "UserResponse"},
  "ipa_middleware": [{"name": "validate_json", "purpose": "Validates JSON body"}],
  "ipa_authentication": {"required": false, "type": null, "roles": []},
  "ipa_error_responses": [{"status_code": 400, "error_code": "VALIDATION_ERROR", "condition": "Invalid input"}],
  "ipa_rate_limiting": null
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_http_method", "field_type": {"Enum": ["GET", "POST", "PUT", "PATCH", "DELETE"]}, "description": "HTTP method", "is_required": true},
        {"field_name": "ipa_route_path", "field_type": "String", "description": "Route path", "is_required": true},
        {"field_name": "ipa_operation_id", "field_type": "String", "description": "Operation ID", "is_required": false},
        {"field_name": "ipa_handler_description", "field_type": "String", "description": "Handler description", "is_required": false},
        {"field_name": "ipa_path_params", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "description": "String", "validation": {"Array": "String"}}}}, "description": "Path parameters", "is_required": false},
        {"field_name": "ipa_query_params", "field_type": {"Array": {"Object": {"name": "String", "type": "String", "required": "Boolean", "default_value": "String", "description": "String"}}}, "description": "Query parameters", "is_required": false},
        {"field_name": "ipa_request_body", "field_type": {"Object": {"required": "Boolean", "content_type": "String", "schema_class": "String", "fields": {"Array": {"Object": {"name": "String", "type": "String", "required": "Boolean"}}}}}, "description": "Request body", "is_required": false},
        {"field_name": "ipa_response_format", "field_type": {"Object": {"success_status": "Integer", "content_type": "String", "schema_class": "String", "description": "String"}}, "description": "Response format", "is_required": false},
        {"field_name": "ipa_middleware", "field_type": {"Array": {"Object": {"name": "String", "purpose": "String"}}}, "description": "Middleware", "is_required": false},
        {"field_name": "ipa_authentication", "field_type": {"Object": {"required": "Boolean", "type": {"Enum": ["JWT", "APIKey", "OAuth2", "Session", "Basic"]}, "roles": {"Array": "String"}, "permissions": {"Array": "String"}}}, "description": "Auth requirements", "is_required": false},
        {"field_name": "ipa_error_responses", "field_type": {"Array": {"Object": {"status_code": "Integer", "error_code": "String", "condition": "String", "description": "String"}}}, "description": "Error responses", "is_required": false},
        {"field_name": "ipa_rate_limiting", "field_type": {"Object": {"enabled": "Boolean", "limit": "Integer", "window": "String"}}, "description": "Rate limiting", "is_required": false}
    ]',
    '["APIHandler", "Handler"]',
    222,
    FALSE
);

-- ============================================================================
-- PART 3: ARCHITECTURAL PATTERN TEMPLATES (230-237)
-- For Config, Middleware, Factory, Mapper, Validator, Client, BatchJob, EventHandler
-- ============================================================================

-- ============================================================================
-- TEMPLATE: TMPL_IPA_CONFIG (display_order: 230)
-- Target: ClassType.Config
-- IPA Document: 01-System Overview, 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-config-v1',
    'Class',
    'IPA Configuration Template',
    '1.0',
    'Extract comprehensive configuration information for IPA documentation. Includes config type, properties, default values, environment overrides, validation rules, and profiles.',
    '# Task: Extract Configuration Class Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Configuration Source Code
```{{language}}
{{source_code}}
```

## Context
- Config Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Annotations: {{annotations}}

## Instructions
Extract configuration information with IPA prefix.

1. **ipa_config_type**: Application, Database, Security, Feature, Integration, Cache, Messaging, Logging
2. **ipa_config_source**: Properties, YAML, Environment, Database, Vault
3. **ipa_properties**: Array of properties (property_name, config_key, data_type, default_value, required, sensitive, validation)
4. **ipa_environment_overrides**: Environment-specific overrides
5. **ipa_profiles**: Supported profiles (dev, test, staging, prod)
6. **ipa_prefix**: Common property prefix (e.g., spring.datasource)
7. **ipa_validation_rules**: Class-level validation
8. **ipa_dependencies**: Other config dependencies
9. **ipa_refresh_scope**: Can be refreshed at runtime
10. **ipa_conditional**: Conditional loading annotations

## Example Output
```json
{
  "ipa_config_type": "Database",
  "ipa_config_source": "Properties",
  "ipa_properties": [
    {"property_name": "url", "config_key": "spring.datasource.url", "data_type": "String", "required": true, "sensitive": false}
  ],
  "ipa_environment_overrides": [{"environment": "prod", "property_name": "url", "override_source": "Environment variable"}],
  "ipa_profiles": ["default", "dev", "prod"],
  "ipa_prefix": "spring.datasource",
  "ipa_validation_rules": [],
  "ipa_dependencies": null,
  "ipa_refresh_scope": false,
  "ipa_conditional": null
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_config_type", "field_type": {"Enum": ["Application", "Database", "Security", "Feature", "Integration", "Cache", "Messaging", "Logging"]}, "description": "Config type", "is_required": true},
        {"field_name": "ipa_config_source", "field_type": {"Enum": ["Properties", "YAML", "Environment", "Database", "Vault"]}, "description": "Config source", "is_required": false},
        {"field_name": "ipa_properties", "field_type": {"Array": {"Object": {"property_name": "String", "config_key": "String", "data_type": "String", "default_value": "String", "required": "Boolean", "sensitive": "Boolean", "validation": {"Array": "String"}}}}, "description": "Properties", "is_required": true},
        {"field_name": "ipa_environment_overrides", "field_type": {"Array": {"Object": {"environment": "String", "property_name": "String", "override_source": "String"}}}, "description": "Env overrides", "is_required": false},
        {"field_name": "ipa_profiles", "field_type": {"Array": "String"}, "description": "Profiles", "is_required": false},
        {"field_name": "ipa_prefix", "field_type": "String", "description": "Config prefix", "is_required": false},
        {"field_name": "ipa_validation_rules", "field_type": {"Array": "String"}, "description": "Validation", "is_required": false},
        {"field_name": "ipa_dependencies", "field_type": {"Array": "String"}, "description": "Dependencies", "is_required": false},
        {"field_name": "ipa_refresh_scope", "field_type": "Boolean", "description": "Refreshable", "is_required": false},
        {"field_name": "ipa_conditional", "field_type": {"Array": {"Object": {"condition": "String", "property": "String", "value": "String"}}}, "description": "Conditional", "is_required": false}
    ]',
    '["Config"]',
    230,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_FACTORY (display_order: 231)
-- Target: ClassType.Factory
-- IPA Document: 02-Module Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-factory-v1',
    'Class',
    'IPA Factory Template',
    '1.0',
    'Extract comprehensive factory pattern information for IPA documentation. Includes products created, creation strategies, factory methods, scope, and registration.',
    '# Task: Extract Factory Pattern Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Factory Source Code
```{{language}}
{{source_code}}
```

## Context
- Factory Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract factory pattern information with IPA prefix.

1. **ipa_factory_type**: SimpleFactory, FactoryMethod, AbstractFactory, Builder, StaticFactory, ServiceLocator
2. **ipa_products**: Array of products created (product_type, is_interface, implementations, creation_method)
3. **ipa_creation_strategies**: Array of creation strategies (strategy_name, selector_type, selector_value, result_type)
4. **ipa_factory_methods**: Array of factory methods (method_name, return_type, parameters, is_static, description)
5. **ipa_scope**: Singleton, Prototype, PerRequest, PerSession
6. **ipa_caching**: Whether instances are cached
7. **ipa_registration**: Registration mechanism (registration_type, registration_mechanism)
8. **ipa_dependencies**: Dependencies injected into products

## Example Output
```json
{
  "ipa_factory_type": "AbstractFactory",
  "ipa_products": [{"product_type": "PaymentProcessor", "is_interface": true, "implementations": ["CreditCardProcessor", "PayPalProcessor"]}],
  "ipa_creation_strategies": [{"strategy_name": "CREDIT_CARD", "selector_type": "parameter value", "result_type": "CreditCardProcessor"}],
  "ipa_factory_methods": [{"method_name": "createProcessor", "return_type": "PaymentProcessor", "parameters": [{"name": "type", "type": "PaymentType"}], "is_static": false}],
  "ipa_scope": "Prototype",
  "ipa_caching": false,
  "ipa_registration": {"registration_type": "Compile-time", "registration_mechanism": "switch statement"},
  "ipa_dependencies": ["PaymentGatewayClient"]
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_factory_type", "field_type": {"Enum": ["SimpleFactory", "FactoryMethod", "AbstractFactory", "Builder", "StaticFactory", "ServiceLocator"]}, "description": "Factory type", "is_required": true},
        {"field_name": "ipa_products", "field_type": {"Array": {"Object": {"product_type": "String", "is_interface": "Boolean", "implementations": {"Array": "String"}, "creation_method": "String"}}}, "description": "Products", "is_required": true},
        {"field_name": "ipa_creation_strategies", "field_type": {"Array": {"Object": {"strategy_name": "String", "selector_type": "String", "selector_value": "String", "result_type": "String"}}}, "description": "Strategies", "is_required": false},
        {"field_name": "ipa_factory_methods", "field_type": {"Array": {"Object": {"method_name": "String", "return_type": "String", "parameters": {"Array": {"Object": {"name": "String", "type": "String"}}}, "is_static": "Boolean", "description": "String"}}}, "description": "Factory methods", "is_required": true},
        {"field_name": "ipa_scope", "field_type": {"Enum": ["Singleton", "Prototype", "PerRequest", "PerSession"]}, "description": "Scope", "is_required": false},
        {"field_name": "ipa_caching", "field_type": "Boolean", "description": "Caching", "is_required": false},
        {"field_name": "ipa_registration", "field_type": {"Object": {"registration_type": {"Enum": ["Compile-time", "Runtime", "Configuration"]}, "registration_mechanism": "String"}}, "description": "Registration", "is_required": false},
        {"field_name": "ipa_dependencies", "field_type": {"Array": "String"}, "description": "Dependencies", "is_required": false}
    ]',
    '["Factory"]',
    231,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_MAPPER (display_order: 232)
-- Target: ClassType.Mapper
-- IPA Document: 02-Module Design, 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-mapper-v1',
    'Class',
    'IPA Mapper Template',
    '1.0',
    'Extract comprehensive DTO-Entity mapper information for IPA documentation. Includes source/target types, field mappings, custom conversions, and null handling.',
    '# Task: Extract Mapper Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Mapper Source Code
```{{language}}
{{source_code}}
```

## Context
- Mapper Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Annotations: {{annotations}}

## Instructions
Extract mapper information with IPA prefix.

1. **ipa_mapper_type**: MapStruct, ModelMapper, Manual, Orika, Dozer, Custom
2. **ipa_mappings**: Array of mappings (source_type, target_type, method_name, is_bidirectional)
3. **ipa_field_mappings**: Array of explicit field mappings (mapping_id, source_field, target_field, conversion, ignore)
4. **ipa_custom_conversions**: Array of custom conversions (source_type, target_type, converter_method, description)
5. **ipa_null_handling**: Null handling (null_value_strategy, null_property_strategy)
6. **ipa_collection_handling**: Collection handling (strategy, element_mapping)
7. **ipa_inheritance_strategy**: Inheritance handling
8. **ipa_unmapped_policy**: ERROR, IGNORE, WARN
9. **ipa_uses_mappers**: Other mappers used

## Example Output
```json
{
  "ipa_mapper_type": "MapStruct",
  "ipa_mappings": [{"source_type": "User", "target_type": "UserDTO", "method_name": "toDto", "is_bidirectional": true}],
  "ipa_field_mappings": [{"mapping_id": "toDto", "source_field": "createdAt", "target_field": "createdDate", "conversion": "dateToString"}],
  "ipa_custom_conversions": [{"source_type": "LocalDateTime", "target_type": "String", "converter_method": "dateToString"}],
  "ipa_null_handling": {"null_value_strategy": "RETURN_NULL"},
  "ipa_collection_handling": {"strategy": "NEW_COLLECTION", "element_mapping": "toDto"},
  "ipa_inheritance_strategy": null,
  "ipa_unmapped_policy": "ERROR",
  "ipa_uses_mappers": ["AddressMapper"]
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_mapper_type", "field_type": {"Enum": ["MapStruct", "ModelMapper", "Manual", "Orika", "Dozer", "Custom"]}, "description": "Mapper type", "is_required": true},
        {"field_name": "ipa_mappings", "field_type": {"Array": {"Object": {"source_type": "String", "target_type": "String", "method_name": "String", "is_bidirectional": "Boolean"}}}, "description": "Mappings", "is_required": true},
        {"field_name": "ipa_field_mappings", "field_type": {"Array": {"Object": {"mapping_id": "String", "source_field": "String", "target_field": "String", "conversion": "String", "ignore": "Boolean"}}}, "description": "Field mappings", "is_required": false},
        {"field_name": "ipa_custom_conversions", "field_type": {"Array": {"Object": {"source_type": "String", "target_type": "String", "converter_method": "String", "description": "String"}}}, "description": "Custom conversions", "is_required": false},
        {"field_name": "ipa_null_handling", "field_type": {"Object": {"null_value_strategy": {"Enum": ["RETURN_NULL", "RETURN_DEFAULT", "SET_TO_DEFAULT", "SKIP"]}, "null_property_strategy": "String"}}, "description": "Null handling", "is_required": false},
        {"field_name": "ipa_collection_handling", "field_type": {"Object": {"strategy": {"Enum": ["NEW_COLLECTION", "UPDATE_EXISTING"]}, "element_mapping": "String"}}, "description": "Collection handling", "is_required": false},
        {"field_name": "ipa_inheritance_strategy", "field_type": "String", "description": "Inheritance", "is_required": false},
        {"field_name": "ipa_unmapped_policy", "field_type": {"Enum": ["ERROR", "IGNORE", "WARN"]}, "description": "Unmapped policy", "is_required": false},
        {"field_name": "ipa_uses_mappers", "field_type": {"Array": "String"}, "description": "Used mappers", "is_required": false}
    ]',
    '["Mapper"]',
    232,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_VALIDATOR (display_order: 233)
-- Target: ClassType.Validator
-- IPA Document: 02-Module Design, 05-Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-validator-v1',
    'Class',
    'IPA Validator Template',
    '1.0',
    'Extract comprehensive validation class information for IPA documentation. Includes validation target, rules, error messages, groups, and cross-field validations.',
    '# Task: Extract Validator Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Validator Source Code
```{{language}}
{{source_code}}
```

## Context
- Validator Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract validator information with IPA prefix.

1. **ipa_validator_type**: BeanValidation, CustomConstraint, ServiceValidator, FormValidator, APIValidator
2. **ipa_validates_type**: Type/class being validated
3. **ipa_validation_rules**: Array of validation rules (field_name, rule_type, parameters, error_code, error_message, severity)
4. **ipa_cross_field_validations**: Array of cross-field validations (rule_name, fields_involved, condition, error_code, error_message)
5. **ipa_validation_groups**: Array of validation groups (group_name, description, rules_in_group)
6. **ipa_custom_validators**: Array of custom validator implementations
7. **ipa_fail_fast**: Whether validation stops on first error
8. **ipa_error_formatting**: How errors are formatted/returned
9. **ipa_i18n_support**: Whether messages support i18n

## Example Output
```json
{
  "ipa_validator_type": "ServiceValidator",
  "ipa_validates_type": "CreateOrderRequest",
  "ipa_validation_rules": [{"field_name": "customerId", "rule_type": "NotNull", "error_code": "ORD001", "error_message": "Customer required", "severity": "ERROR"}],
  "ipa_cross_field_validations": [{"rule_name": "ShippingDateAfterOrder", "fields_involved": ["orderDate", "shippingDate"], "condition": "shippingDate > orderDate"}],
  "ipa_validation_groups": [{"group_name": "CreateGroup", "description": "Create validations"}],
  "ipa_custom_validators": [],
  "ipa_fail_fast": false,
  "ipa_error_formatting": "List of FieldError",
  "ipa_i18n_support": true
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_validator_type", "field_type": {"Enum": ["BeanValidation", "CustomConstraint", "ServiceValidator", "FormValidator", "APIValidator"]}, "description": "Validator type", "is_required": true},
        {"field_name": "ipa_validates_type", "field_type": "String", "description": "Validated type", "is_required": true},
        {"field_name": "ipa_validation_rules", "field_type": {"Array": {"Object": {"field_name": "String", "rule_type": "String", "parameters": {"Object": {}}, "error_code": "String", "error_message": "String", "severity": {"Enum": ["ERROR", "WARNING"]}}}}, "description": "Validation rules", "is_required": true},
        {"field_name": "ipa_cross_field_validations", "field_type": {"Array": {"Object": {"rule_name": "String", "fields_involved": {"Array": "String"}, "condition": "String", "error_code": "String", "error_message": "String"}}}, "description": "Cross-field validations", "is_required": false},
        {"field_name": "ipa_validation_groups", "field_type": {"Array": {"Object": {"group_name": "String", "description": "String", "rules_in_group": {"Array": "String"}}}}, "description": "Validation groups", "is_required": false},
        {"field_name": "ipa_custom_validators", "field_type": {"Array": {"Object": {"annotation_name": "String", "validator_class": "String", "validated_type": "String"}}}, "description": "Custom validators", "is_required": false},
        {"field_name": "ipa_fail_fast", "field_type": "Boolean", "description": "Stop on first error", "is_required": false},
        {"field_name": "ipa_error_formatting", "field_type": "String", "description": "Error format", "is_required": false},
        {"field_name": "ipa_i18n_support", "field_type": "Boolean", "description": "I18n support", "is_required": false}
    ]',
    '["Validator"]',
    233,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_CLIENT (display_order: 234)
-- Target: ClassType.Client
-- IPA Document: 02-Module Design, 06-External Interface Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-client-v1',
    'Class',
    'IPA External Client Template',
    '1.0',
    'Extract comprehensive external API client information for IPA documentation. Includes base URL, authentication, operations, retry policy, timeout, and circuit breaker.',
    '# Task: Extract External API Client Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Client Source Code
```{{language}}
{{source_code}}
```

## Context
- Client Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}

## Instructions
Extract client information with IPA prefix.

1. **ipa_client_type**: REST, GraphQL, gRPC, SOAP, WebSocket, MessageQueue, Database, FileSystem
2. **ipa_target_service**: Name of external service
3. **ipa_base_url**: Base URL or endpoint
4. **ipa_authentication**: Auth config (auth_type, auth_location, config_source)
5. **ipa_operations**: Array of operations (method_name, http_method, endpoint_path, request_type, response_type)
6. **ipa_retry_policy**: Retry config (max_retries, retry_on, backoff_strategy, initial_delay_ms)
7. **ipa_timeout_config**: Timeout config (connect_timeout_ms, read_timeout_ms, write_timeout_ms)
8. **ipa_circuit_breaker**: Circuit breaker config (enabled, failure_threshold, success_threshold, timeout_duration_ms)
9. **ipa_headers**: Common headers
10. **ipa_interceptors**: Request/response interceptors
11. **ipa_logging**: Logging config
12. **ipa_metrics**: Metrics collected

## Example Output
```json
{
  "ipa_client_type": "REST",
  "ipa_target_service": "Payment Gateway",
  "ipa_base_url": "${payment.gateway.url}",
  "ipa_authentication": {"auth_type": "Bearer", "auth_location": "Header", "config_source": "Vault"},
  "ipa_operations": [{"method_name": "processPayment", "http_method": "POST", "endpoint_path": "/payments", "request_type": "PaymentRequest", "response_type": "PaymentResponse"}],
  "ipa_retry_policy": {"max_retries": 3, "retry_on": ["5xx"], "backoff_strategy": "Exponential", "initial_delay_ms": 100},
  "ipa_timeout_config": {"connect_timeout_ms": 5000, "read_timeout_ms": 30000},
  "ipa_circuit_breaker": {"enabled": true, "failure_threshold": 5, "timeout_duration_ms": 60000},
  "ipa_headers": [{"name": "X-Request-ID", "source": "MDC.requestId"}],
  "ipa_interceptors": ["LoggingInterceptor"],
  "ipa_logging": {"log_request": true, "log_response": true},
  "ipa_metrics": ["request_count", "response_time"]
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_client_type", "field_type": {"Enum": ["REST", "GraphQL", "gRPC", "SOAP", "WebSocket", "MessageQueue", "Database", "FileSystem"]}, "description": "Client type", "is_required": true},
        {"field_name": "ipa_target_service", "field_type": "String", "description": "Target service", "is_required": true},
        {"field_name": "ipa_base_url", "field_type": "String", "description": "Base URL", "is_required": false},
        {"field_name": "ipa_authentication", "field_type": {"Object": {"auth_type": {"Enum": ["None", "APIKey", "Bearer", "OAuth2", "Basic", "Certificate"]}, "auth_location": {"Enum": ["Header", "Query", "Body"]}, "config_source": "String"}}, "description": "Auth config", "is_required": false},
        {"field_name": "ipa_operations", "field_type": {"Array": {"Object": {"method_name": "String", "http_method": "String", "endpoint_path": "String", "request_type": "String", "response_type": "String"}}}, "description": "Operations", "is_required": true},
        {"field_name": "ipa_retry_policy", "field_type": {"Object": {"max_retries": "Integer", "retry_on": {"Array": "String"}, "backoff_strategy": {"Enum": ["Fixed", "Exponential", "Linear"]}, "initial_delay_ms": "Integer"}}, "description": "Retry policy", "is_required": false},
        {"field_name": "ipa_timeout_config", "field_type": {"Object": {"connect_timeout_ms": "Integer", "read_timeout_ms": "Integer", "write_timeout_ms": "Integer"}}, "description": "Timeout config", "is_required": false},
        {"field_name": "ipa_circuit_breaker", "field_type": {"Object": {"enabled": "Boolean", "failure_threshold": "Integer", "success_threshold": "Integer", "timeout_duration_ms": "Integer"}}, "description": "Circuit breaker", "is_required": false},
        {"field_name": "ipa_headers", "field_type": {"Array": {"Object": {"name": "String", "source": "String"}}}, "description": "Headers", "is_required": false},
        {"field_name": "ipa_interceptors", "field_type": {"Array": "String"}, "description": "Interceptors", "is_required": false},
        {"field_name": "ipa_logging", "field_type": {"Object": {"log_request": "Boolean", "log_response": "Boolean", "mask_fields": {"Array": "String"}}}, "description": "Logging", "is_required": false},
        {"field_name": "ipa_metrics", "field_type": {"Array": "String"}, "description": "Metrics", "is_required": false}
    ]',
    '["Client"]',
    234,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_SCHEDULED_JOB (display_order: 235)
-- Target: ClassType.BatchJob, ClassType.Scheduler
-- IPA Document: 06-Batch Design
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-scheduled-job-v1',
    'Class',
    'IPA Scheduled Job Template',
    '1.0',
    'Extract comprehensive scheduled/batch job information for IPA documentation. Includes schedule, job type, input/output, error handling, and monitoring.',
    '# Task: Extract Scheduled/Batch Job Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Job Source Code
```{{language}}
{{source_code}}
```

## Context
- Job Name: {{entity_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Annotations: {{annotations}}

## Instructions
Extract scheduled job information with IPA prefix.

1. **ipa_job_type**: Scheduled, Triggered, Recurring, OneTime, EventDriven
2. **ipa_schedule**: Schedule config (cron_expression, fixed_rate_ms, fixed_delay_ms, timezone)
3. **ipa_trigger_type**: Cron, FixedRate, FixedDelay, Manual, Event, API
4. **ipa_input_source**: Input config (source_type, source_details, query_or_filter)
5. **ipa_output_destination**: Output config (destination_type, destination_details, output_format)
6. **ipa_processing**: Processing config (batch_size, parallel_threads, chunk_size, skip_limit)
7. **ipa_error_handling**: Error handling (on_error, max_retries, retry_delay_ms, dead_letter_destination)
8. **ipa_monitoring**: Monitoring config (metrics_enabled, alert_on_failure, alert_channels)
9. **ipa_execution_context**: Execution context (exclusive, timeout_minutes, recoverable)
10. **ipa_dependencies**: Other job dependencies
11. **ipa_affected_entities**: Entities affected by this job

## Example Output
```json
{
  "ipa_job_type": "Recurring",
  "ipa_schedule": {"cron_expression": "0 0 2 * * ?", "timezone": "Asia/Tokyo"},
  "ipa_trigger_type": "Cron",
  "ipa_input_source": {"source_type": "Database", "source_details": "orders table"},
  "ipa_output_destination": {"destination_type": "Database", "destination_details": "order_archive table"},
  "ipa_processing": {"batch_size": 1000, "parallel_threads": 4, "chunk_size": 100},
  "ipa_error_handling": {"on_error": "Skip", "max_retries": 3, "dead_letter_destination": "failed_orders table"},
  "ipa_monitoring": {"metrics_enabled": true, "alert_on_failure": true, "alert_channels": ["email", "slack"]},
  "ipa_execution_context": {"exclusive": true, "timeout_minutes": 60, "recoverable": true},
  "ipa_dependencies": null,
  "ipa_affected_entities": ["Order", "OrderArchive"]
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_job_type", "field_type": {"Enum": ["Scheduled", "Triggered", "Recurring", "OneTime", "EventDriven"]}, "description": "Job type", "is_required": true},
        {"field_name": "ipa_schedule", "field_type": {"Object": {"cron_expression": "String", "fixed_rate_ms": "Integer", "fixed_delay_ms": "Integer", "initial_delay_ms": "Integer", "timezone": "String"}}, "description": "Schedule config", "is_required": false},
        {"field_name": "ipa_trigger_type", "field_type": {"Enum": ["Cron", "FixedRate", "FixedDelay", "Manual", "Event", "API"]}, "description": "Trigger type", "is_required": true},
        {"field_name": "ipa_input_source", "field_type": {"Object": {"source_type": {"Enum": ["Database", "File", "Queue", "API", "None"]}, "source_details": "String", "query_or_filter": "String"}}, "description": "Input source", "is_required": false},
        {"field_name": "ipa_output_destination", "field_type": {"Object": {"destination_type": {"Enum": ["Database", "File", "Queue", "API", "Email"]}, "destination_details": "String", "output_format": "String"}}, "description": "Output destination", "is_required": false},
        {"field_name": "ipa_processing", "field_type": {"Object": {"batch_size": "Integer", "parallel_threads": "Integer", "chunk_size": "Integer", "skip_limit": "Integer"}}, "description": "Processing config", "is_required": false},
        {"field_name": "ipa_error_handling", "field_type": {"Object": {"on_error": {"Enum": ["Stop", "Skip", "Retry", "Continue"]}, "max_retries": "Integer", "retry_delay_ms": "Integer", "dead_letter_destination": "String"}}, "description": "Error handling", "is_required": false},
        {"field_name": "ipa_monitoring", "field_type": {"Object": {"metrics_enabled": "Boolean", "alert_on_failure": "Boolean", "alert_on_completion": "Boolean", "alert_channels": {"Array": "String"}}}, "description": "Monitoring config", "is_required": false},
        {"field_name": "ipa_execution_context", "field_type": {"Object": {"exclusive": "Boolean", "timeout_minutes": "Integer", "recoverable": "Boolean"}}, "description": "Execution context", "is_required": false},
        {"field_name": "ipa_dependencies", "field_type": {"Array": "String"}, "description": "Job dependencies", "is_required": false},
        {"field_name": "ipa_affected_entities", "field_type": {"Array": "String"}, "description": "Affected entities", "is_required": false}
    ]',
    '["BatchJob", "Scheduler"]',
    235,
    FALSE
);

-- ============================================================================
-- TEMPLATE: TMPL_IPA_EVENT_HANDLER (display_order: 236)
-- Target: Method.EventHandler, Method.Callback
-- IPA Document: 02-Module Design, 07-Process Flow
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order, override_existing
) VALUES (
    'tmpl-ipa-event-handler-v1',
    'Method',
    'IPA Event Handler Template',
    '1.0',
    'Extract comprehensive event handler/listener information for IPA documentation. Includes event types, source, priority, processing mode, error handling, and retry behavior.',
    '# Task: Extract Event Handler Information for IPA Documentation

## STRICT RULE (CRITICAL)
Only extract information that is EXPLICITLY present or can be DIRECTLY INFERRED from the source code.
If information cannot be determined from the code, set the field to null.
DO NOT fabricate, assume, or guess any information that is not evident in the code.

## Event Handler Source Code
```{{language}}
{{source_code}}
```

## Context
- Method Name: {{entity_name}}
- Class: {{class_name}}
- Qualified Name: {{qualified_name}}
- File: {{file_path}}
- Language: {{language}}
- Annotations: {{annotations}}

## Instructions
Extract event handler information with IPA prefix.

1. **ipa_handler_type**: DomainEvent, ApplicationEvent, IntegrationEvent, SystemEvent, UIEvent
2. **ipa_event_types**: Array of event types handled (event_class, event_topic, filter_condition)
3. **ipa_event_source**: Event source (source_type, source_details)
4. **ipa_handler_priority**: Execution priority (priority_value, execution_phase)
5. **ipa_processing_mode**: Processing mode (mode, executor, transaction_phase)
6. **ipa_handler_logic**: Array of processing steps (step, action, detail)
7. **ipa_error_handling**: Error handling (strategy, exception_types, fallback_action)
8. **ipa_retry_behavior**: Retry config (max_attempts, backoff_ms, retry_exceptions)
9. **ipa_idempotency**: Idempotency config (is_idempotent, idempotency_key, deduplication_window_ms)
10. **ipa_published_events**: Events published by this handler
11. **ipa_affected_entities**: Entities modified by this handler
12. **ipa_transaction_boundary**: Transaction boundary (inherits, new, none)

## Example Output
```json
{
  "ipa_handler_type": "DomainEvent",
  "ipa_event_types": [{"event_class": "OrderCreatedEvent", "event_topic": null, "filter_condition": null}],
  "ipa_event_source": {"source_type": "InProcess", "source_details": "ApplicationEventPublisher"},
  "ipa_handler_priority": {"priority_value": 10, "execution_phase": "DEFAULT"},
  "ipa_processing_mode": {"mode": "Transactional", "executor": null, "transaction_phase": "AFTER_COMMIT"},
  "ipa_handler_logic": [{"step": 1, "action": "Validate event", "detail": "Check required fields"}],
  "ipa_error_handling": {"strategy": "DeadLetter", "exception_types": ["MessagingException"], "fallback_action": "Log and alert"},
  "ipa_retry_behavior": {"max_attempts": 3, "backoff_ms": 1000, "retry_exceptions": ["TransientException"]},
  "ipa_idempotency": {"is_idempotent": true, "idempotency_key": "event.orderId"},
  "ipa_published_events": ["InventoryUpdatedEvent"],
  "ipa_affected_entities": ["Inventory"],
  "ipa_transaction_boundary": "inherits"
}
```

Return ONLY valid JSON.',
    '[
        {"field_name": "ipa_handler_type", "field_type": {"Enum": ["DomainEvent", "ApplicationEvent", "IntegrationEvent", "SystemEvent", "UIEvent"]}, "description": "Handler type", "is_required": true},
        {"field_name": "ipa_event_types", "field_type": {"Array": {"Object": {"event_class": "String", "event_topic": "String", "filter_condition": "String"}}}, "description": "Event types", "is_required": true},
        {"field_name": "ipa_event_source", "field_type": {"Object": {"source_type": {"Enum": ["InProcess", "Kafka", "RabbitMQ", "SQS", "EventBus", "Webhook"]}, "source_details": "String"}}, "description": "Event source", "is_required": false},
        {"field_name": "ipa_handler_priority", "field_type": {"Object": {"priority_value": "Integer", "execution_phase": {"Enum": ["BEFORE", "DEFAULT", "AFTER"]}}}, "description": "Priority", "is_required": false},
        {"field_name": "ipa_processing_mode", "field_type": {"Object": {"mode": {"Enum": ["Sync", "Async", "Transactional"]}, "executor": "String", "transaction_phase": {"Enum": ["BEFORE_COMMIT", "AFTER_COMMIT", "AFTER_ROLLBACK"]}}}, "description": "Processing mode", "is_required": false},
        {"field_name": "ipa_handler_logic", "field_type": {"Array": {"Object": {"step": "Integer", "action": "String", "detail": "String"}}}, "description": "Handler logic", "is_required": false},
        {"field_name": "ipa_error_handling", "field_type": {"Object": {"strategy": {"Enum": ["Rethrow", "Log", "DeadLetter", "Ignore"]}, "exception_types": {"Array": "String"}, "fallback_action": "String"}}, "description": "Error handling", "is_required": false},
        {"field_name": "ipa_retry_behavior", "field_type": {"Object": {"max_attempts": "Integer", "backoff_ms": "Integer", "retry_exceptions": {"Array": "String"}}}, "description": "Retry behavior", "is_required": false},
        {"field_name": "ipa_idempotency", "field_type": {"Object": {"is_idempotent": "Boolean", "idempotency_key": "String", "deduplication_window_ms": "Integer"}}, "description": "Idempotency", "is_required": false},
        {"field_name": "ipa_published_events", "field_type": {"Array": "String"}, "description": "Published events", "is_required": false},
        {"field_name": "ipa_affected_entities", "field_type": {"Array": "String"}, "description": "Affected entities", "is_required": false},
        {"field_name": "ipa_transaction_boundary", "field_type": {"Enum": ["inherits", "new", "none"]}, "description": "Transaction boundary", "is_required": false}
    ]',
    '["EventHandler", "Callback"]',
    236,
    FALSE
);

-- ============================================================================
-- ADD NEW CLASSIFICATIONS: Scheduler (Middleware already exists in some form)
-- ============================================================================

-- Add Scheduler classification if not exists
-- Note: This classification is used for scheduled job classes

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Count all templates in migration 040
SELECT COUNT(*) as migration_040_template_count
FROM default_enrichment_templates
WHERE display_order >= 210 AND display_order <= 240;

-- List all new IPA templates
SELECT id, entity_type, template_name, node_classifications, display_order
FROM default_enrichment_templates
WHERE id LIKE 'tmpl-ipa-%' AND display_order >= 210
ORDER BY display_order;

-- Show all IPA templates summary
SELECT id, entity_type, template_name, display_order
FROM default_enrichment_templates
WHERE id LIKE 'tmpl-ipa-%'
ORDER BY display_order;
