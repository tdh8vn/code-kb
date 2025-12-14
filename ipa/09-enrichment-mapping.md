# IPA Enrichment Template System

## Overview

Hệ thống Enrichment Templates cho việc reverse engineering source code thành tài liệu Detail Design theo chuẩn IPA Japan.

### Two-Step Enrichment Process

```
┌─────────────────────────────────────────────────────────────────────────┐
│                        ENRICHMENT STEP 1                                │
│                   Classification (Small Model)                          │
├─────────────────────────────────────────────────────────────────────────┤
│ Input:  Node metadata + Source code                                     │
│ Output: node_classification (string)                                    │
│ Model:  Small/Fast model (cost-effective)                               │
└─────────────────────────────┬───────────────────────────────────────────┘
                              │
                              ↓
┌─────────────────────────────────────────────────────────────────────────┐
│                     ENRICHMENT RULES ENGINE                             │
├─────────────────────────────────────────────────────────────────────────┤
│ Mapping: {Node Label, node_classification} → Enrichment Template        │
└─────────────────────────────┬───────────────────────────────────────────┘
                              │
                              ↓
┌─────────────────────────────────────────────────────────────────────────┐
│                        ENRICHMENT STEP 2                                │
│                   Deep Enrichment (Large Model)                         │
├─────────────────────────────────────────────────────────────────────────┤
│ Input:  Node + node_classification + Selected Template                  │
│ Output: Full enrichment data (Nested JSON)                              │
│ Model:  Large context model                                             │
└─────────────────────────────────────────────────────────────────────────┘
```

---

# PART 1: Node Labels & Classifications

## 1.1 Node Labels (từ AST)

| Node Label | Mô Tả | Languages |
|------------|-------|-----------|
| `ClassType` | Class definition | Java, Python, C++, C#, TypeScript |
| `StructType` | Struct definition | C, Go, Rust, C++ |
| `InterfaceType` | Interface/Trait/Protocol | Java, Go, Rust, TypeScript |
| `EnumType` | Enumeration | All |
| `Method` | Method bound to class/struct | All OOP |
| `Function` | Standalone function | Python, C, Go, Rust, JS |
| `Constructor` | Constructor/Initializer | All OOP |
| `Module` | Package/Namespace/Module | All |

## 1.2 Classifications by Node Label

### ClassType Classifications

| Classification | Mô Tả | Detection Hints |
|----------------|-------|-----------------|
| `Entity` | Persistent domain model | @Entity, @Table, extends BaseEntity |
| `DTO` | Data Transfer Object | *DTO, *Request, *Response, *Payload |
| `Service` | Business logic service | @Service, *Service, *ServiceImpl |
| `Controller` | API endpoint controller | @Controller, @RestController, *Controller |
| `Repository` | Data access layer | @Repository, *Repository, *DAO |
| `View` | UI component/screen | *View, *Screen, *Component, *Page |
| `BatchJob` | Background job/task | @Scheduled, *Job, *Task, *Worker |
| `Exception` | Custom exception | extends Exception, *Exception, *Error |
| `Config` | Configuration class | @Configuration, *Config, *Settings |
| `Utility` | Helper/utility class | *Utils, *Helper, *Util |
| `Factory` | Object factory | *Factory, @Bean |
| `Mapper` | Object mapper | *Mapper, *Converter |
| `Validator` | Validation logic | *Validator, @Valid |
| `Client` | External service client | *Client, *Api |
| `Other` | Unclassified | Default |

### StructType Classifications

| Classification | Mô Tả | Detection Hints |
|----------------|-------|-----------------|
| `Entity` | Database entity | gorm:, db:, sqlx |
| `DTO` | Data transfer | json:, Serialize |
| `Config` | Configuration | config, settings |
| `ErrorStruct` | Error type | Error trait, error field |
| `Model` | Domain model | model, domain |
| `Other` | Unclassified | Default |

### Method Classifications

| Classification | Mô Tả | Detection Hints |
|----------------|-------|-----------------|
| `APIHandler` | REST/GraphQL handler | @GetMapping, @PostMapping, @RequestMapping |
| `EventHandler` | Event handler | on*, handle*, @EventListener |
| `CRUD` | CRUD operation | create*, get*, find*, update*, delete*, save* |
| `Validator` | Validation method | validate*, check*, verify* |
| `BusinessLogic` | Core business logic | process*, execute*, calculate* |
| `Getter` | Property getter | get*, is* (simple) |
| `Setter` | Property setter | set* (simple) |
| `Constructor` | Constructor | __init__, constructor |
| `Factory` | Factory method | create*, build*, of*, from* |
| `Callback` | Callback/Hook | on*, after*, before* |
| `Lifecycle` | Lifecycle method | init*, destroy*, cleanup* |
| `Other` | Unclassified | Default |

### Function Classifications

| Classification | Mô Tả | Detection Hints |
|----------------|-------|-----------------|
| `Handler` | Request/Event handler | handle*, process* |
| `Processor` | Data processor | process*, transform* |
| `Validator` | Validation function | validate*, check* |
| `Transformer` | Data transformation | map*, convert*, transform* |
| `BatchStep` | Batch processing step | step*, task* |
| `Utility` | Helper function | util*, helper* |
| `Factory` | Factory function | create*, build*, make* |
| `Other` | Unclassified | Default |

### EnumType Classifications

| Classification | Mô Tả | Detection Hints |
|----------------|-------|-----------------|
| `StatusEnum` | Status/State values | *Status, *State |
| `TypeEnum` | Type/Category values | *Type, *Category, *Kind |
| `ErrorCodeEnum` | Error codes | *Error, *Code, ErrorCode |
| `ConfigEnum` | Configuration options | *Config, *Option, *Mode |
| `FlagEnum` | Boolean flags | *Flag, Is* |
| `Other` | Unclassified | Default |

### Module Classifications

| Classification | Mô Tả | Detection Hints |
|----------------|-------|-----------------|
| `DomainModule` | Business domain | domain/, core/, business/ |
| `InfraModule` | Infrastructure | infra/, infrastructure/ |
| `APIModule` | API layer | api/, controllers/, handlers/ |
| `UIModule` | User interface | ui/, views/, pages/, components/ |
| `DataModule` | Data access | data/, repositories/, dao/ |
| `UtilModule` | Utilities | util/, utils/, common/, shared/ |
| `ConfigModule` | Configuration | config/, settings/ |
| `Other` | Unclassified | Default |

---

# PART 2: Enrichment Rules

## 2.1 Rules Table

| Node Label | Classification | Template ID | Target Documents | Priority |
|------------|----------------|-------------|------------------|----------|
| ClassType | Entity | TMPL_ENTITY | 04-Database, 02-Module | Critical |
| ClassType | DTO | TMPL_DTO | 05-Interface | High |
| ClassType | Service | TMPL_SERVICE | 02-Module | High |
| ClassType | Controller | TMPL_API_CONTROLLER | 05-Interface | Critical |
| ClassType | Repository | TMPL_REPOSITORY | 02-Module, 04-Database | High |
| ClassType | View | TMPL_SCREEN | 03-Screen | Critical |
| ClassType | BatchJob | TMPL_BATCH | 06-Batch | Critical |
| ClassType | Exception | TMPL_ERROR | 08-Error | High |
| ClassType | Config | TMPL_CONFIG | 01-System | Medium |
| ClassType | Utility | TMPL_BASE | 02-Module | Low |
| ClassType | Factory | TMPL_BASE | 02-Module | Low |
| ClassType | Mapper | TMPL_BASE | 02-Module | Low |
| ClassType | Validator | TMPL_VALIDATOR | 02-Module | Medium |
| ClassType | Client | TMPL_CLIENT | 05-Interface | Medium |
| ClassType | Other | TMPL_BASE | 02-Module | Low |
| StructType | Entity | TMPL_ENTITY | 04-Database | Critical |
| StructType | DTO | TMPL_DTO | 05-Interface | High |
| StructType | Config | TMPL_CONFIG | 01-System | Medium |
| StructType | ErrorStruct | TMPL_ERROR | 08-Error | High |
| StructType | Model | TMPL_BASE | 02-Module | Medium |
| StructType | Other | TMPL_BASE | 02-Module | Low |
| Method | APIHandler | TMPL_API_ENDPOINT | 05-Interface | Critical |
| Method | EventHandler | TMPL_EVENT_HANDLER | 03-Screen, 07-Process | High |
| Method | CRUD | TMPL_CRUD_METHOD | 02-Module | Medium |
| Method | Validator | TMPL_VALIDATOR_METHOD | 02-Module | Medium |
| Method | BusinessLogic | TMPL_BUSINESS_METHOD | 02-Module, 07-Process | High |
| Method | Getter | SKIP | - | Skip |
| Method | Setter | SKIP | - | Skip |
| Method | Constructor | TMPL_BASE | 02-Module | Low |
| Method | Factory | TMPL_BASE | 02-Module | Low |
| Method | Callback | TMPL_EVENT_HANDLER | 07-Process | Medium |
| Method | Lifecycle | TMPL_BASE | 02-Module | Low |
| Method | Other | TMPL_BASE | 02-Module | Low |
| Function | Handler | TMPL_FUNCTION_HANDLER | 05-Interface, 07-Process | High |
| Function | Processor | TMPL_PROCESSOR | 07-Process | Medium |
| Function | Validator | TMPL_VALIDATOR_METHOD | 02-Module | Medium |
| Function | Transformer | TMPL_BASE | 02-Module | Low |
| Function | BatchStep | TMPL_BATCH_STEP | 06-Batch | High |
| Function | Utility | TMPL_BASE | 02-Module | Low |
| Function | Factory | TMPL_BASE | 02-Module | Low |
| Function | Other | TMPL_BASE | 02-Module | Low |
| EnumType | StatusEnum | TMPL_STATUS_ENUM | 04-Database | Medium |
| EnumType | TypeEnum | TMPL_TYPE_ENUM | 04-Database | Medium |
| EnumType | ErrorCodeEnum | TMPL_ERROR_ENUM | 08-Error, 04-Database | High |
| EnumType | ConfigEnum | TMPL_CONFIG_ENUM | 01-System | Medium |
| EnumType | FlagEnum | TMPL_BASE | 02-Module | Low |
| EnumType | Other | TMPL_BASE | 02-Module | Low |
| Module | DomainModule | TMPL_MODULE | 02-Module | Medium |
| Module | InfraModule | TMPL_MODULE | 02-Module | Medium |
| Module | APIModule | TMPL_MODULE | 05-Interface | Medium |
| Module | UIModule | TMPL_MODULE | 03-Screen | Medium |
| Module | DataModule | TMPL_MODULE | 04-Database | Medium |
| Module | UtilModule | TMPL_MODULE | 02-Module | Low |
| Module | ConfigModule | TMPL_MODULE | 01-System | Medium |
| Module | Other | TMPL_MODULE | 02-Module | Low |

## 2.2 Priority Levels

| Priority | Mô Tả | Action |
|----------|-------|--------|
| Critical | Quan trọng nhất cho IPA documents | Always enrich fully |
| High | Quan trọng | Enrich fully |
| Medium | Trung bình | Enrich with focused fields |
| Low | Thấp | Base enrichment only |
| Skip | Bỏ qua | No enrichment |

---

# PART 3: Classification Templates (Step 1)

## 3.1 Classification Prompt Template

```
You are a code classifier. Classify the following {node_label} into one of these categories:

Valid classifications for {node_label}:
{valid_classifications}

Source code:
```{language}
{source_code}
```

Context:
- File path: {file_path}
- Name: {name}
- Language: {language}

Instructions:
1. Analyze the code structure, naming, annotations/decorators, and purpose
2. Select the MOST appropriate classification
3. If uncertain, choose "Other"

Return ONLY valid JSON:
```json
{
  "node_classification": "<classification>",
  "confidence": <0.0-1.0>,
  "reason": "<brief explanation in 1 sentence>"
}
```
```

## 3.2 Classification Output Schema

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "classification_output",
  "type": "object",
  "properties": {
    "node_classification": {
      "type": "string",
      "description": "The classification value"
    },
    "confidence": {
      "type": "number",
      "minimum": 0,
      "maximum": 1,
      "description": "Confidence score 0.0-1.0"
    },
    "reason": {
      "type": "string",
      "description": "Brief explanation"
    }
  },
  "required": ["node_classification", "confidence"]
}
```

## 3.3 Detection Rules (Pre-LLM Heuristics)

Trước khi gọi LLM, áp dụng rules để giảm cost:

```yaml
ClassType:
  Entity:
    - has_annotation: ["@Entity", "@Table", "@Document", "@Model"]
    - extends: ["BaseEntity", "AbstractEntity"]
    confidence: 0.95

  Controller:
    - has_annotation: ["@Controller", "@RestController", "@RequestMapping"]
    confidence: 0.95

  Service:
    - has_annotation: ["@Service", "@Component"]
    - name_pattern: "*Service"
    confidence: 0.90

  Repository:
    - has_annotation: ["@Repository"]
    - implements: ["JpaRepository", "CrudRepository"]
    confidence: 0.95

  Exception:
    - extends: ["Exception", "RuntimeException", "Error"]
    confidence: 0.95

Method:
  APIHandler:
    - has_annotation: ["@GetMapping", "@PostMapping", "@PutMapping", "@DeleteMapping", "@RequestMapping"]
    confidence: 0.95

  Getter:
    - name_pattern: "get*"
    - parameter_count: 0
    - line_count: <= 3
    confidence: 0.90

  Setter:
    - name_pattern: "set*"
    - parameter_count: 1
    - line_count: <= 3
    confidence: 0.90
```

---

# PART 4: Enrichment Templates (Step 2)

## 4.1 TMPL_BASE (Base Template)

**Applies to**: All nodes with Low priority

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_BASE",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": {
          "type": "string",
          "description": "1-2 sentences describing the purpose"
        },
        "layer": {
          "type": "string",
          "enum": ["Presentation", "Application", "Domain", "Infrastructure", "Shared"]
        },
        "responsibilities": {
          "type": "array",
          "items": { "type": "string" },
          "maxItems": 5,
          "description": "List of main responsibilities"
        }
      },
      "required": ["purpose", "layer"]
    }
  },
  "required": ["base"]
}
```

**Prompt Template**:
```
Analyze this {node_label} and extract basic information for documentation.

Source code:
```{language}
{source_code}
```

Context:
- Qualified name: {qualified_name}
- File: {file_path}
- Classification: {node_classification}

Extract:
1. purpose: What is the main purpose? (1-2 sentences)
2. layer: Which architectural layer? (Presentation/Application/Domain/Infrastructure/Shared)
3. responsibilities: List 1-5 main responsibilities

Return JSON matching the schema.
```

---

## 4.2 TMPL_ENTITY (Entity Template)

**Applies to**: ClassType.Entity, StructType.Entity

**Target Documents**: 04-Database Design, 02-Module Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_ENTITY",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string", "enum": ["Domain"] }
      },
      "required": ["purpose"]
    },
    "database": {
      "type": "object",
      "properties": {
        "table_name": { "type": "string" },
        "table_type": {
          "type": "string",
          "enum": ["Master", "Transaction", "Log", "Archive", "Mapping", "System"]
        },
        "description": { "type": "string" },
        "estimated_rows": { "type": "string" },
        "columns": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "field_name": { "type": "string" },
              "column_name": { "type": "string" },
              "data_type": { "type": "string" },
              "sql_type": { "type": "string" },
              "nullable": { "type": "boolean" },
              "default_value": { "type": "string" },
              "is_primary_key": { "type": "boolean" },
              "is_foreign_key": { "type": "boolean" },
              "references": { "type": "string" },
              "description": { "type": "string" }
            },
            "required": ["field_name", "column_name", "data_type"]
          }
        },
        "primary_key": {
          "type": "object",
          "properties": {
            "columns": { "type": "array", "items": { "type": "string" } },
            "type": { "type": "string", "enum": ["Single", "Composite", "UUID", "Sequence"] }
          }
        },
        "foreign_keys": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "column": { "type": "string" },
              "references_table": { "type": "string" },
              "references_column": { "type": "string" },
              "relationship": { "type": "string", "enum": ["OneToOne", "OneToMany", "ManyToOne", "ManyToMany"] },
              "on_delete": { "type": "string" },
              "on_update": { "type": "string" }
            }
          }
        },
        "indexes": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "name": { "type": "string" },
              "columns": { "type": "array", "items": { "type": "string" } },
              "type": { "type": "string", "enum": ["BTREE", "HASH", "FULLTEXT", "GIN"] },
              "is_unique": { "type": "boolean" },
              "purpose": { "type": "string" }
            }
          }
        },
        "constraints": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "name": { "type": "string" },
              "type": { "type": "string", "enum": ["UNIQUE", "CHECK", "NOT_NULL"] },
              "columns": { "type": "array", "items": { "type": "string" } },
              "condition": { "type": "string" }
            }
          }
        }
      },
      "required": ["table_name", "columns"]
    },
    "audit": {
      "type": "object",
      "properties": {
        "has_created_at": { "type": "boolean" },
        "has_updated_at": { "type": "boolean" },
        "has_created_by": { "type": "boolean" },
        "has_updated_by": { "type": "boolean" },
        "has_soft_delete": { "type": "boolean" },
        "soft_delete_column": { "type": "string" }
      }
    }
  },
  "required": ["base", "database"]
}
```

**Prompt Template**:
```
Analyze this Entity class for database design documentation.

Source code:
```{language}
{source_code}
```

Context:
- Class name: {name}
- File: {file_path}

Extract:
1. Table information (name, type, description)
2. All columns with:
   - Field name in code
   - Column name in DB (from annotation or convention)
   - Data type (Java/Python type → SQL type)
   - Nullable, default value
   - PK/FK information
3. Primary key details
4. Foreign keys and relationships
5. Suggested indexes based on usage patterns
6. Audit fields (created_at, updated_at, etc.)

Return JSON matching TMPL_ENTITY schema.
```

**Example Output**:
```json
{
  "base": {
    "purpose": "Represents a customer order in the e-commerce system",
    "layer": "Domain"
  },
  "database": {
    "table_name": "orders",
    "table_type": "Transaction",
    "description": "Stores customer orders with status tracking",
    "estimated_rows": "1M+",
    "columns": [
      {
        "field_name": "id",
        "column_name": "id",
        "data_type": "Long",
        "sql_type": "BIGINT",
        "nullable": false,
        "is_primary_key": true,
        "description": "Primary key"
      },
      {
        "field_name": "customerId",
        "column_name": "customer_id",
        "data_type": "Long",
        "sql_type": "BIGINT",
        "nullable": false,
        "is_foreign_key": true,
        "references": "customers.id",
        "description": "Reference to customer"
      },
      {
        "field_name": "status",
        "column_name": "status",
        "data_type": "OrderStatus",
        "sql_type": "VARCHAR(20)",
        "nullable": false,
        "default_value": "PENDING",
        "description": "Order status"
      }
    ],
    "primary_key": {
      "columns": ["id"],
      "type": "Sequence"
    },
    "foreign_keys": [
      {
        "column": "customer_id",
        "references_table": "customers",
        "references_column": "id",
        "relationship": "ManyToOne",
        "on_delete": "RESTRICT"
      }
    ],
    "indexes": [
      {
        "name": "idx_orders_customer",
        "columns": ["customer_id"],
        "type": "BTREE",
        "is_unique": false,
        "purpose": "Customer order lookup"
      },
      {
        "name": "idx_orders_status",
        "columns": ["status"],
        "type": "BTREE",
        "is_unique": false,
        "purpose": "Status filtering"
      }
    ]
  },
  "audit": {
    "has_created_at": true,
    "has_updated_at": true,
    "has_soft_delete": false
  }
}
```

---

## 4.3 TMPL_DTO (DTO Template)

**Applies to**: ClassType.DTO, StructType.DTO

**Target Documents**: 05-Interface Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_DTO",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "schema": {
      "type": "object",
      "properties": {
        "dto_type": {
          "type": "string",
          "enum": ["Request", "Response", "Both", "Internal"]
        },
        "used_by_apis": {
          "type": "array",
          "items": { "type": "string" }
        },
        "fields": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "field_name": { "type": "string" },
              "json_name": { "type": "string" },
              "data_type": { "type": "string" },
              "required": { "type": "boolean" },
              "nullable": { "type": "boolean" },
              "description": { "type": "string" },
              "example": { "type": "string" },
              "validation": {
                "type": "object",
                "properties": {
                  "min_length": { "type": "integer" },
                  "max_length": { "type": "integer" },
                  "min_value": { "type": "number" },
                  "max_value": { "type": "number" },
                  "pattern": { "type": "string" },
                  "format": { "type": "string" }
                }
              }
            },
            "required": ["field_name", "data_type"]
          }
        },
        "nested_types": {
          "type": "array",
          "items": { "type": "string" }
        }
      },
      "required": ["dto_type", "fields"]
    },
    "mapping": {
      "type": "object",
      "properties": {
        "maps_to_entity": { "type": "string" },
        "mapping_notes": { "type": "string" }
      }
    }
  },
  "required": ["base", "schema"]
}
```

---

## 4.4 TMPL_SERVICE (Service Template)

**Applies to**: ClassType.Service

**Target Documents**: 02-Module Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_SERVICE",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string" },
        "responsibilities": {
          "type": "array",
          "items": { "type": "string" }
        }
      },
      "required": ["purpose", "layer", "responsibilities"]
    },
    "service": {
      "type": "object",
      "properties": {
        "service_type": {
          "type": "string",
          "enum": ["DomainService", "ApplicationService", "InfrastructureService"]
        },
        "dependencies": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "name": { "type": "string" },
              "type": { "type": "string" },
              "purpose": { "type": "string" }
            }
          }
        },
        "transaction": {
          "type": "object",
          "properties": {
            "is_transactional": { "type": "boolean" },
            "propagation": { "type": "string" },
            "isolation": { "type": "string" }
          }
        },
        "is_stateless": { "type": "boolean" },
        "design_patterns": {
          "type": "array",
          "items": { "type": "string" }
        },
        "business_rules": {
          "type": "array",
          "items": { "type": "string" }
        }
      },
      "required": ["service_type", "is_stateless"]
    }
  },
  "required": ["base", "service"]
}
```

---

## 4.5 TMPL_API_CONTROLLER (API Controller Template)

**Applies to**: ClassType.Controller

**Target Documents**: 05-Interface Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_API_CONTROLLER",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "api": {
      "type": "object",
      "properties": {
        "api_type": {
          "type": "string",
          "enum": ["REST", "GraphQL", "gRPC", "WebSocket"]
        },
        "base_path": { "type": "string" },
        "api_version": { "type": "string" },
        "authentication": {
          "type": "object",
          "properties": {
            "type": { "type": "string", "enum": ["None", "JWT", "APIKey", "OAuth2", "Basic"] },
            "required": { "type": "boolean" }
          }
        },
        "rate_limiting": {
          "type": "object",
          "properties": {
            "enabled": { "type": "boolean" },
            "limit": { "type": "string" }
          }
        },
        "endpoints_summary": {
          "type": "object",
          "properties": {
            "total": { "type": "integer" },
            "by_method": {
              "type": "object",
              "additionalProperties": { "type": "integer" }
            }
          }
        }
      },
      "required": ["api_type", "base_path"]
    }
  },
  "required": ["base", "api"]
}
```

---

## 4.6 TMPL_API_ENDPOINT (API Endpoint Template)

**Applies to**: Method.APIHandler

**Target Documents**: 05-Interface Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_API_ENDPOINT",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "endpoint": {
      "type": "object",
      "properties": {
        "http_method": {
          "type": "string",
          "enum": ["GET", "POST", "PUT", "PATCH", "DELETE"]
        },
        "path": { "type": "string" },
        "summary": { "type": "string" },
        "description": { "type": "string" },
        "path_parameters": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "name": { "type": "string" },
              "type": { "type": "string" },
              "required": { "type": "boolean" },
              "description": { "type": "string" },
              "example": { "type": "string" }
            }
          }
        },
        "query_parameters": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "name": { "type": "string" },
              "type": { "type": "string" },
              "required": { "type": "boolean" },
              "default": { "type": "string" },
              "description": { "type": "string" }
            }
          }
        },
        "request_body": {
          "type": "object",
          "properties": {
            "required": { "type": "boolean" },
            "content_type": { "type": "string" },
            "schema_ref": { "type": "string" }
          }
        },
        "responses": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "status_code": { "type": "integer" },
              "description": { "type": "string" },
              "schema_ref": { "type": "string" }
            }
          }
        },
        "error_responses": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "status_code": { "type": "integer" },
              "error_code": { "type": "string" },
              "description": { "type": "string" }
            }
          }
        },
        "authentication": {
          "type": "object",
          "properties": {
            "required": { "type": "boolean" },
            "roles": { "type": "array", "items": { "type": "string" } }
          }
        }
      },
      "required": ["http_method", "path"]
    }
  },
  "required": ["base", "endpoint"]
}
```

---

## 4.7 TMPL_SCREEN (Screen/View Template)

**Applies to**: ClassType.View

**Target Documents**: 03-Screen Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_SCREEN",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "screen": {
      "type": "object",
      "properties": {
        "screen_id": { "type": "string" },
        "screen_name": {
          "type": "object",
          "properties": {
            "en": { "type": "string" },
            "jp": { "type": "string" }
          }
        },
        "screen_type": {
          "type": "string",
          "enum": ["List", "Detail", "Form", "Dashboard", "Dialog", "Wizard", "Report"]
        },
        "url_route": { "type": "string" },
        "parent_screen": { "type": "string" },
        "access_level": {
          "type": "string",
          "enum": ["Public", "Authenticated", "RoleRequired"]
        },
        "required_roles": {
          "type": "array",
          "items": { "type": "string" }
        },
        "components": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "component_id": { "type": "string" },
              "component_type": { "type": "string" },
              "label": {
                "type": "object",
                "properties": {
                  "en": { "type": "string" },
                  "jp": { "type": "string" }
                }
              },
              "position": { "type": "string" }
            }
          }
        },
        "form_fields": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "field_id": { "type": "string" },
              "field_name": { "type": "string" },
              "input_type": { "type": "string" },
              "label": {
                "type": "object",
                "properties": {
                  "en": { "type": "string" },
                  "jp": { "type": "string" }
                }
              },
              "required": { "type": "boolean" },
              "validation_rules": {
                "type": "array",
                "items": {
                  "type": "object",
                  "properties": {
                    "rule": { "type": "string" },
                    "message": { "type": "string" }
                  }
                }
              }
            }
          }
        },
        "actions": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "action_id": { "type": "string" },
              "action_type": { "type": "string" },
              "label": {
                "type": "object",
                "properties": {
                  "en": { "type": "string" },
                  "jp": { "type": "string" }
                }
              },
              "navigation_target": { "type": "string" }
            }
          }
        },
        "data_source": { "type": "string" }
      },
      "required": ["screen_type"]
    }
  },
  "required": ["base", "screen"]
}
```

---

## 4.8 TMPL_BATCH (Batch Job Template)

**Applies to**: ClassType.BatchJob

**Target Documents**: 06-Batch Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_BATCH",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "batch": {
      "type": "object",
      "properties": {
        "job_id": { "type": "string" },
        "job_name": { "type": "string" },
        "job_type": {
          "type": "string",
          "enum": ["Extract", "Transform", "Load", "Report", "Cleanup", "Sync", "Notification"]
        },
        "schedule": {
          "type": "object",
          "properties": {
            "type": { "type": "string", "enum": ["Cron", "Interval", "Triggered", "Manual"] },
            "expression": { "type": "string" },
            "timezone": { "type": "string" }
          }
        },
        "priority": {
          "type": "string",
          "enum": ["Critical", "High", "Normal", "Low"]
        },
        "dependencies": {
          "type": "array",
          "items": { "type": "string" }
        },
        "input": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "type": { "type": "string" },
              "source": { "type": "string" },
              "description": { "type": "string" }
            }
          }
        },
        "output": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "type": { "type": "string" },
              "target": { "type": "string" },
              "description": { "type": "string" }
            }
          }
        },
        "processing": {
          "type": "object",
          "properties": {
            "batch_size": { "type": "integer" },
            "parallel_threads": { "type": "integer" },
            "estimated_duration": { "type": "string" },
            "estimated_records": { "type": "string" }
          }
        },
        "steps": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "step_number": { "type": "integer" },
              "step_name": { "type": "string" },
              "step_type": { "type": "string" },
              "description": { "type": "string" }
            }
          }
        },
        "error_handling": {
          "type": "object",
          "properties": {
            "on_error": { "type": "string", "enum": ["Stop", "Skip", "Retry"] },
            "max_retries": { "type": "integer" },
            "retry_delay": { "type": "string" },
            "alert_on_failure": { "type": "boolean" }
          }
        },
        "recovery": {
          "type": "object",
          "properties": {
            "checkpoint_enabled": { "type": "boolean" },
            "restart_strategy": { "type": "string" }
          }
        }
      },
      "required": ["job_type"]
    }
  },
  "required": ["base", "batch"]
}
```

---

## 4.9 TMPL_ERROR (Error/Exception Template)

**Applies to**: ClassType.Exception, StructType.ErrorStruct

**Target Documents**: 08-Error Handling

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_ERROR",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "error": {
      "type": "object",
      "properties": {
        "error_code": { "type": "string" },
        "error_category": {
          "type": "string",
          "enum": ["Validation", "Authentication", "Authorization", "Business", "NotFound", "Conflict", "System", "External"]
        },
        "http_status": { "type": "integer" },
        "severity": {
          "type": "string",
          "enum": ["Critical", "High", "Medium", "Low"]
        },
        "messages": {
          "type": "object",
          "properties": {
            "user_message": {
              "type": "object",
              "properties": {
                "en": { "type": "string" },
                "jp": { "type": "string" }
              }
            },
            "technical_message": { "type": "string" }
          }
        },
        "handling": {
          "type": "object",
          "properties": {
            "should_retry": { "type": "boolean" },
            "recovery_action": { "type": "string" },
            "requires_alert": { "type": "boolean" }
          }
        },
        "logging": {
          "type": "object",
          "properties": {
            "log_level": { "type": "string", "enum": ["ERROR", "WARN", "INFO"] },
            "include_stack_trace": { "type": "boolean" }
          }
        },
        "parent_exception": { "type": "string" }
      },
      "required": ["error_category"]
    }
  },
  "required": ["base", "error"]
}
```

---

## 4.10 TMPL_ERROR_ENUM (Error Code Enum Template)

**Applies to**: EnumType.ErrorCodeEnum

**Target Documents**: 08-Error Handling, 04-Database

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_ERROR_ENUM",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "error_codes": {
      "type": "object",
      "properties": {
        "prefix": { "type": "string" },
        "values": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "code": { "type": "string" },
              "value": { "type": "string" },
              "category": { "type": "string" },
              "http_status": { "type": "integer" },
              "message_en": { "type": "string" },
              "message_jp": { "type": "string" },
              "description": { "type": "string" }
            },
            "required": ["code", "category"]
          }
        }
      },
      "required": ["values"]
    }
  },
  "required": ["base", "error_codes"]
}
```

---

## 4.11 TMPL_STATUS_ENUM (Status Enum Template)

**Applies to**: EnumType.StatusEnum, EnumType.TypeEnum

**Target Documents**: 04-Database

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_STATUS_ENUM",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "enum_info": {
      "type": "object",
      "properties": {
        "enum_type": {
          "type": "string",
          "enum": ["Status", "Type", "Category", "Flag"]
        },
        "persisted_as": {
          "type": "string",
          "enum": ["String", "Integer", "None"]
        },
        "code_table_name": { "type": "string" },
        "values": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "code": { "type": "string" },
              "value": {},
              "display_name_en": { "type": "string" },
              "display_name_jp": { "type": "string" },
              "description": { "type": "string" },
              "sort_order": { "type": "integer" },
              "is_default": { "type": "boolean" }
            },
            "required": ["code"]
          }
        }
      },
      "required": ["enum_type", "values"]
    }
  },
  "required": ["base", "enum_info"]
}
```

---

## 4.12 TMPL_BUSINESS_METHOD (Business Logic Method Template)

**Applies to**: Method.BusinessLogic

**Target Documents**: 02-Module Design, 07-Process Flow

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_BUSINESS_METHOD",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "method": {
      "type": "object",
      "properties": {
        "signature": {
          "type": "object",
          "properties": {
            "parameters": {
              "type": "array",
              "items": {
                "type": "object",
                "properties": {
                  "name": { "type": "string" },
                  "type": { "type": "string" },
                  "description": { "type": "string" }
                }
              }
            },
            "return_type": { "type": "string" },
            "return_description": { "type": "string" },
            "throws": { "type": "array", "items": { "type": "string" } }
          }
        },
        "logic_steps": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "step_number": { "type": "integer" },
              "description": { "type": "string" },
              "pseudo_code": { "type": "string" }
            }
          }
        },
        "business_rules": {
          "type": "array",
          "items": { "type": "string" }
        },
        "side_effects": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "type": { "type": "string" },
              "description": { "type": "string" }
            }
          }
        },
        "error_scenarios": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "scenario": { "type": "string" },
              "exception": { "type": "string" },
              "handling": { "type": "string" }
            }
          }
        }
      }
    }
  },
  "required": ["base", "method"]
}
```

---

## 4.13 TMPL_MODULE (Module Template)

**Applies to**: All Module classifications

**Target Documents**: 02-Module Design

**JSON Schema**:
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "TMPL_MODULE",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string" }
      },
      "required": ["purpose", "layer"]
    },
    "module": {
      "type": "object",
      "properties": {
        "business_capability": { "type": "string" },
        "responsibilities": {
          "type": "array",
          "items": { "type": "string" }
        },
        "public_api": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "name": { "type": "string" },
              "type": { "type": "string" },
              "description": { "type": "string" }
            }
          }
        },
        "dependencies": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "module": { "type": "string" },
              "purpose": { "type": "string" }
            }
          }
        },
        "cohesion": {
          "type": "string",
          "enum": ["High", "Medium", "Low"]
        }
      }
    }
  },
  "required": ["base", "module"]
}
```

---

# PART 5: Customization Guide

## 5.1 Adding New node_classification

1. Identify the Node Label (ClassType, Method, Function, etc.)
2. Add to the Classifications list in PART 1
3. Add detection hints
4. Create Enrichment Rule in PART 2
5. Create or reuse Enrichment Template

**Example**: Adding `Middleware` classification for ClassType

```yaml
# Step 1: Add to ClassType classifications
ClassType:
  classifications:
    ...
    - Middleware: "Request processing middleware"

# Step 2: Add detection hints
Middleware:
  - name_pattern: "*Middleware", "*Filter", "*Interceptor"
  - has_annotation: ["@Component", "@Filter"]
  - implements: ["Filter", "HandlerInterceptor"]

# Step 3: Add Enrichment Rule
- node_label: ClassType
  node_classification: Middleware
  template_id: TMPL_MIDDLEWARE  # or TMPL_BASE
  target_documents: [05-Interface]
  priority: Medium
```

## 5.2 Creating New Enrichment Template

1. Define Template ID (TMPL_XXX format)
2. Define applicable `{Node Label, node_classification}` pairs
3. Specify target IPA documents
4. Create JSON Schema with nested structure
5. Create Prompt Template
6. Add example output

**Template Structure**:
```json
{
  "$id": "TMPL_NEW_TEMPLATE",
  "type": "object",
  "properties": {
    "base": {
      "type": "object",
      "properties": {
        "purpose": { "type": "string" },
        "layer": { "type": "string" }
      },
      "required": ["purpose"]
    },
    "specific": {
      "type": "object",
      "description": "Template-specific fields",
      "properties": {
        // Add your fields here
      }
    }
  },
  "required": ["base", "specific"]
}
```

## 5.3 Best Practices

1. **Naming Conventions**
   - Template ID: `TMPL_<PURPOSE>` (e.g., TMPL_ENTITY, TMPL_API_ENDPOINT)
   - Field names: snake_case
   - Classification names: PascalCase

2. **JSON Schema Design**
   - Always include `base` object with `purpose`
   - Use `specific` for template-specific fields
   - Define enums for fixed values
   - Mark required fields

3. **Prompt Design**
   - Be specific about expected output format
   - Include context (file path, language, classification)
   - Request JSON output matching schema

4. **Priority Assignment**
   - Critical: Directly maps to IPA document sections
   - High: Important supporting information
   - Medium: Nice-to-have details
   - Low: Basic info only
   - Skip: No enrichment needed (getters/setters)

---

*Document Version: 4.0*
*Purpose: IPA Enrichment Template System for Reverse Engineering*
