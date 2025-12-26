# User Workflow and API Specification

**Version**: 2.0 (P9 Enhanced Workflow)
**Date**: 2025-12-09
**Status**: Complete
**Authors**: System Architecture Team

---

## TABLE OF CONTENTS

1. [Executive Summary](#1-executive-summary)
2. [Authentication & Authorization](#2-authentication--authorization)
3. [Project Management](#3-project-management)
4. [Source Code Upload](#4-source-code-upload)
5. [Indexing Pipeline](#5-indexing-pipeline)
6. [WebSocket Protocol](#6-websocket-protocol)
7. [Query & Search](#7-query--search)
8. [State Machines](#8-state-machines)
9. [Error Handling](#9-error-handling)
10. [UI Components Specification](#10-ui-components-specification)

---

## 1. EXECUTIVE SUMMARY

### 1.1 Overview

This specification defines the complete user workflow from registration to querying indexed code, including:
- All API endpoints with request/response schemas
- WebSocket real-time communication protocol
- UI component specifications and mockups
- State machine definitions
- Error handling strategies

### 1.2 User Journey Overview

```
Registration → Login → Create Project → Upload Source
  → Index Plan Preview → Start Indexing (AST Parse)
  → Post-Index Config (Features, Agent.md, Rules, Dynamic Nodes)
  → Enrichment (Leaf-first LLM enrichment + Embedding)
  → Explore (Query & Graph Visualization)
```

**5-Step Workflow (P9 Enhanced)**:
1. **Setup**: Create project & upload source
2. **Index Plan & Parsing**: Review file tree, start AST indexing
3. **Post-Index Config**: Configure Features, Agent.md, Enrichment Rules, Dynamic Nodes
4. **Enrichment**: LLM enrichment (leaf-first: Methods → Classes → Modules) + Embedding
5. **Explore**: Query and visualize the knowledge graph

**Estimated Time**: 5-15 minutes (depending on project size and configuration)

---

## 2. AUTHENTICATION & AUTHORIZATION

### 2.1 User Registration

#### 2.1.1 API Endpoint

**Endpoint**: `POST /api/auth/register`

**Request**:
```json
{
  "email": "user@example.com",
  "password": "SecurePassword123!",
  "name": "John Doe",
  "organization": "Acme Corp"  // Optional
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "name": "John Doe",
    "organization": "Acme Corp",
    "created_at": "2024-12-02T10:00:00Z"
  },
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expires_at": "2024-12-03T10:00:00Z"
}
```

**Error Responses**:

```json
// 400 Bad Request - Validation Error
{
  "success": false,
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Invalid email format",
    "fields": {
      "email": ["Must be a valid email address"]
    }
  }
}

// 409 Conflict - Email Already Exists
{
  "success": false,
  "error": {
    "code": "EMAIL_EXISTS",
    "message": "An account with this email already exists"
  }
}
```

#### 2.1.2 Validation Rules

| Field | Rules |
|-------|-------|
| `email` | Required, valid email format, max 255 chars, unique |
| `password` | Required, min 8 chars, must contain: uppercase, lowercase, number, special char |
| `name` | Required, min 2 chars, max 100 chars |
| `organization` | Optional, max 100 chars |

#### 2.1.3 Password Hashing

- **Algorithm**: Argon2id
- **Parameters**:
  - Memory: 64MB
  - Iterations: 3
  - Parallelism: 4
  - Salt: 16 bytes (random)

#### 2.1.4 UI Mockup

```
┌────────────────────────────────────────────┐
│          Create Your Account               │
├────────────────────────────────────────────┤
│                                            │
│  Email Address                             │
│  [user@example.com                      ]  │
│                                            │
│  Password                                  │
│  [••••••••••                            ]  │
│  ├─ At least 8 characters                 │
│  ├─ Contains uppercase letter             │
│  ├─ Contains lowercase letter             │
│  ├─ Contains number                       │
│  └─ Contains special character            │
│                                            │
│  Full Name                                 │
│  [John Doe                              ]  │
│                                            │
│  Organization (Optional)                   │
│  [Acme Corp                             ]  │
│                                            │
│  [ ] I agree to Terms of Service          │
│                                            │
│  [         Create Account          ]       │
│                                            │
│  Already have an account? [Sign In]        │
└────────────────────────────────────────────┘
```

---

### 2.2 User Login

#### 2.2.1 API Endpoint

**Endpoint**: `POST /api/auth/login`

**Request**:
```json
{
  "email": "user@example.com",
  "password": "SecurePassword123!"
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "name": "John Doe",
    "organization": "Acme Corp"
  },
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expires_at": "2024-12-03T10:00:00Z",
  "refresh_token": "rt_a1b2c3d4e5f6..."
}
```

**Error Responses**:

```json
// 401 Unauthorized - Invalid Credentials
{
  "success": false,
  "error": {
    "code": "INVALID_CREDENTIALS",
    "message": "Invalid email or password"
  }
}

// 403 Forbidden - Account Locked
{
  "success": false,
  "error": {
    "code": "ACCOUNT_LOCKED",
    "message": "Account locked due to multiple failed login attempts. Try again in 30 minutes.",
    "locked_until": "2024-12-02T10:30:00Z"
  }
}
```

#### 2.2.2 JWT Token Format

**Header**:
```json
{
  "alg": "HS256",
  "typ": "JWT"
}
```

**Payload**:
```json
{
  "sub": "550e8400-e29b-41d4-a716-446655440000",  // user_id
  "email": "user@example.com",
  "name": "John Doe",
  "role": "user",
  "iat": 1701432000,  // Issued at
  "exp": 1701518400   // Expires (24 hours)
}
```

#### 2.2.3 Token Usage

All authenticated requests must include:

```http
Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...
```

#### 2.2.4 Token Refresh

**Endpoint**: `POST /api/auth/refresh`

**Request**:
```json
{
  "refresh_token": "rt_a1b2c3d4e5f6..."
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expires_at": "2024-12-03T10:00:00Z"
}
```

#### 2.2.5 Logout

**Endpoint**: `POST /api/auth/logout`

**Request**:
```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "message": "Successfully logged out"
}
```

**Backend Action**: Add token to blacklist (Redis) with TTL = remaining token lifetime

---

## 3. PROJECT MANAGEMENT

### 3.1 Create Project

#### 3.1.1 API Endpoint

**Endpoint**: `POST /api/projects`

**Headers**:
```http
Authorization: Bearer {jwt_token}
Content-Type: application/json
```

**Request**:
```json
{
  "name": "My E-commerce App",
  "description": "E-commerce platform with payment integration",
  "system_overview": null,  // Optional, can be configured later
  "feature_mapping": null   // Optional, can be configured later
}
```

**Response** (201 Created):
```json
{
  "success": true,
  "project": {
    "id": "proj-550e8400-e29b-41d4-a716-446655440000",
    "user_id": "550e8400-e29b-41d4-a716-446655440000",
    "name": "My E-commerce App",
    "description": "E-commerce platform with payment integration",
    "status": "created",
    "repo_path": null,
    "created_at": "2024-12-02T10:00:00Z",
    "modified_at": "2024-12-02T10:00:00Z"
  },
  "next_steps": [
    "configure_system_overview",
    "upload_source"
  ]
}
```

**Error Responses**:

```json
// 400 Bad Request
{
  "success": false,
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Project name is required",
    "fields": {
      "name": ["Project name must be between 3 and 100 characters"]
    }
  }
}

// 409 Conflict - Duplicate Name
{
  "success": false,
  "error": {
    "code": "PROJECT_EXISTS",
    "message": "A project with this name already exists"
  }
}

// 429 Too Many Requests - Quota Exceeded
{
  "success": false,
  "error": {
    "code": "QUOTA_EXCEEDED",
    "message": "You have reached the maximum number of projects (10). Please delete unused projects or upgrade your plan.",
    "current_count": 10,
    "max_allowed": 10
  }
}
```

#### 3.1.2 Validation Rules

| Field | Rules |
|-------|-------|
| `name` | Required, 3-100 chars, unique per user |
| `description` | Optional, max 500 chars |
| `system_overview` | Optional, JSON object |
| `feature_mapping` | Optional, JSON object |

#### 3.1.3 Backend Operations

```rust
async fn create_project(
    user_id: &UserId,
    request: CreateProjectRequest
) -> Result<Project> {
    // 1. Validate input
    validate_project_request(&request)?;

    // 2. Check quota
    let current_count = db.count_user_projects(user_id).await?;
    if current_count >= get_user_quota(user_id) {
        return Err(Error::QuotaExceeded);
    }

    // 3. Generate project_id
    let project_id = Uuid::new_v4();

    // 4. Insert into MySQL
    db.execute(
        "INSERT INTO projects (id, user_id, name, description, status, created_at)
         VALUES (?, ?, ?, ?, 'created', NOW())",
        (project_id, user_id, request.name, request.description)
    ).await?;

    // 5. Create Redis tenant metadata
    let tenant_meta = TenantMetadata {
        id: project_id,
        user_id: user_id.clone(),
        name: request.name.clone(),
        graph_name: format!("graph_{}", project_id.simple()),
        status: "created",
        created_at: Utc::now().timestamp(),
        settings: TenantSettings::default(),
    };
    redis.set(
        format!("tenant:{}", project_id),
        serde_json::to_string(&tenant_meta)?,
        Some(Duration::days(365))
    ).await?;

    // 6. Create empty FalkorDB graph
    falkordb.create_graph(&format!("graph_{}", project_id.simple())).await?;

    Ok(project)
}
```

#### 3.1.4 UI Mockup

```
┌────────────────────────────────────────────────────────┐
│  Dashboard > Create New Project                        │
├────────────────────────────────────────────────────────┤
│                                                        │
│  Project Name *                                        │
│  [My E-commerce App                                 ]  │
│                                                        │
│  Description                                           │
│  ┌────────────────────────────────────────────────┐   │
│  │ E-commerce platform with payment integration   │   │
│  │                                                 │   │
│  └────────────────────────────────────────────────┘   │
│  0 / 500 characters                                    │
│                                                        │
│  [ ] Configure advanced settings now                   │
│      (System Overview, Feature Mapping)                │
│                                                        │
│  [Cancel]                      [Create Project]        │
│                                                        │
└────────────────────────────────────────────────────────┘
```

---

### 3.2 List Projects

#### 3.2.1 API Endpoint

**Endpoint**: `GET /api/projects`

**Query Parameters**:
- `page` (default: 1)
- `per_page` (default: 20, max: 100)
- `status` (optional: created, configuring, uploaded, indexing, ready, failed)
- `sort_by` (optional: name, created_at, modified_at)
- `order` (optional: asc, desc)

**Request**:
```http
GET /api/projects?page=1&per_page=20&status=ready&sort_by=modified_at&order=desc
Authorization: Bearer {jwt_token}
```

**Response** (200 OK):
```json
{
  "success": true,
  "projects": [
    {
      "id": "proj-uuid-1",
      "name": "My E-commerce App",
      "description": "E-commerce platform...",
      "status": "ready",
      "created_at": "2024-12-02T10:00:00Z",
      "modified_at": "2024-12-02T10:15:00Z",
      "stats": {
        "total_files": 1234,
        "total_classes": 456,
        "total_functions": 2345,
        "languages": ["java", "python", "javascript"]
      }
    },
    {
      "id": "proj-uuid-2",
      "name": "Mobile App Backend",
      "description": "REST API for mobile app",
      "status": "indexing",
      "created_at": "2024-12-01T15:00:00Z",
      "modified_at": "2024-12-01T15:05:00Z",
      "stats": null
    }
  ],
  "pagination": {
    "current_page": 1,
    "per_page": 20,
    "total_pages": 3,
    "total_items": 52
  }
}
```

---

### 3.3 Get Project Details

#### 3.3.1 API Endpoint

**Endpoint**: `GET /api/projects/{project_id}`

**Response** (200 OK):
```json
{
  "success": true,
  "project": {
    "id": "proj-uuid-1",
    "user_id": "user-uuid-123",
    "name": "My E-commerce App",
    "description": "E-commerce platform with payment integration",
    "status": "ready",
    "repo_path": "/var/graphcode/storage/proj-uuid-1",
    "created_at": "2024-12-02T10:00:00Z",
    "modified_at": "2024-12-02T10:15:00Z",
    "system_overview": {
      "description": "Microservices architecture...",
      "architecture": {
        "style": "Microservices",
        "layers": [...],
        "patterns": ["Repository", "Factory"]
      },
      "tech_stack": {
        "languages": ["Java", "Python"],
        "frameworks": [...],
        "databases": ["PostgreSQL", "Redis"]
      },
      "business_domains": ["E-commerce", "Payment"]
    },
    "feature_mapping": {
      "features": [...],
      "package_mappings": {...}
    },
    "stats": {
      "total_files": 1234,
      "total_classes": 456,
      "total_functions": 2345,
      "total_methods": 3456,
      "total_relationships": 15678,
      "enriched_entities": 6257,
      "embedded_entities": 6257,
      "languages": ["java", "python", "javascript"],
      "last_indexed_at": "2024-12-02T10:15:00Z",
      "indexing_duration_seconds": 180,
      "enrichment_cost_usd": 12.45
    }
  }
}
```

**Error Responses**:

```json
// 404 Not Found
{
  "success": false,
  "error": {
    "code": "PROJECT_NOT_FOUND",
    "message": "Project not found"
  }
}

// 403 Forbidden - Not Owner
{
  "success": false,
  "error": {
    "code": "ACCESS_DENIED",
    "message": "You do not have permission to access this project"
  }
}
```

---

### 3.4 Update Project Configuration

#### 3.4.1 System Overview Configuration

**Endpoint**: `PUT /api/projects/{project_id}/config`

**Request**:
```json
{
  "system_overview": {
    "description": "E-commerce platform with microservices architecture",
    "architecture": {
      "style": "Microservices",
      "layers": [
        {
          "name": "API Gateway",
          "description": "Routes requests to services",
          "typical_patterns": ["Gateway", "Rate Limiting"]
        },
        {
          "name": "Business Logic",
          "description": "Core business services",
          "typical_patterns": ["Service", "Repository"]
        },
        {
          "name": "Data Access",
          "description": "Database and cache layer",
          "typical_patterns": ["Repository", "Unit of Work"]
        }
      ],
      "patterns": ["Repository", "Factory", "Observer", "Singleton"]
    },
    "tech_stack": {
      "languages": ["Java", "Python", "JavaScript"],
      "frameworks": [
        {
          "name": "Spring Boot",
          "version": "3.1",
          "purpose": "Backend framework for microservices"
        },
        {
          "name": "React",
          "version": "18",
          "purpose": "Frontend UI library"
        },
        {
          "name": "Flask",
          "version": "2.3",
          "purpose": "Python microservices"
        }
      ],
      "databases": ["PostgreSQL", "Redis", "MongoDB"],
      "external_services": ["Stripe API", "SendGrid", "AWS S3"]
    },
    "business_domains": [
      "E-commerce",
      "Payment Processing",
      "User Management",
      "Inventory Management",
      "Order Fulfillment"
    ],
    "critical_components": {
      "PaymentService": "Handles all payment transactions via Stripe",
      "InventoryManager": "Manages product stock and availability",
      "OrderProcessor": "Processes customer orders end-to-end",
      "UserAuthService": "Authentication and authorization"
    },
    "conventions": [
      "Use RESTful API design for all services",
      "Follow Google Java Style Guide",
      "All services must have health check endpoints",
      "Use semantic versioning for APIs",
      "Implement circuit breakers for external calls"
    ],
    "known_issues": [
      "Legacy code in user module needs refactoring",
      "Performance bottleneck in search service under high load",
      "Technical debt: Inconsistent error handling across services"
    ]
  }
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "message": "System overview updated successfully",
  "project_id": "proj-uuid-1"
}
```

**Validation Schema**:

```typescript
interface SystemOverview {
  description: string;                    // Required, 10-1000 chars
  architecture: Architecture;              // Required
  tech_stack: TechStack;                  // Required
  business_domains: string[];             // Required, 1-20 items
  critical_components: Record<string, string>; // Optional
  conventions: string[];                  // Optional, max 50 items
  known_issues: string[];                 // Optional, max 50 items
}

interface Architecture {
  style: ArchitectureStyle;               // Required
  layers: Layer[];                        // Required, 1-10 layers
  patterns: string[];                     // Required, 1-20 patterns
}

enum ArchitectureStyle {
  MVC = "MVC",
  MVVM = "MVVM",
  Microservices = "Microservices",
  Layered = "Layered",
  Hexagonal = "Hexagonal",
  EventDriven = "EventDriven",
  CQRS = "CQRS",
  Clean = "Clean",
  Custom = "Custom"
}

interface Layer {
  name: string;                           // Required, max 50 chars
  description: string;                    // Required, max 200 chars
  typical_patterns: string[];             // Optional
}

interface TechStack {
  languages: string[];                    // Required, 1-10 items
  frameworks: Framework[];                // Required, 1-50 items
  databases: string[];                    // Required, 1-10 items
  external_services: string[];            // Optional, max 50 items
}

interface Framework {
  name: string;                           // Required
  version?: string;                       // Optional
  purpose: string;                        // Required
}
```

#### 3.4.2 Feature Mapping Configuration

**Endpoint**: `PUT /api/projects/{project_id}/config`

**Request**:
```json
{
  "feature_mapping": {
    "features": [
      {
        "code": "USER_AUTH",
        "name": "User Authentication",
        "description": "Handles user login, registration, password reset, and session management",
        "business_criticality": "Critical",
        "owner_team": "Security Team"
      },
      {
        "code": "PAYMENT",
        "name": "Payment Processing",
        "description": "Stripe integration for credit card payments and refunds",
        "business_criticality": "Critical",
        "owner_team": "Commerce Team"
      },
      {
        "code": "INVENTORY",
        "name": "Inventory Management",
        "description": "Product stock tracking and availability",
        "business_criticality": "High",
        "owner_team": "Operations Team"
      },
      {
        "code": "ORDER",
        "name": "Order Management",
        "description": "Order processing, tracking, and fulfillment",
        "business_criticality": "Critical",
        "owner_team": "Commerce Team"
      },
      {
        "code": "ANALYTICS",
        "name": "Analytics & Reporting",
        "description": "Business metrics and dashboards",
        "business_criticality": "Medium",
        "owner_team": "Data Team"
      }
    ],
    "package_mappings": {
      "com.example.auth": "USER_AUTH",
      "com.example.payment": "PAYMENT",
      "com.example.inventory": "INVENTORY",
      "com.example.order": "ORDER",
      "com.example.analytics": "ANALYTICS",
      "services.auth": "USER_AUTH",
      "services.payment": "PAYMENT"
    }
  }
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "message": "Feature mapping updated successfully",
  "project_id": "proj-uuid-1",
  "stats": {
    "total_features": 5,
    "total_mappings": 7
  }
}
```

**Validation Schema**:

```typescript
interface FeatureMapping {
  features: Feature[];                    // Required, 1-100 features
  package_mappings: Record<string, string>; // Optional, package_path -> feature_code
}

interface Feature {
  code: string;                           // Required, uppercase alphanumeric + underscore, max 50 chars
  name: string;                           // Required, 3-100 chars
  description: string;                    // Required, 10-500 chars
  business_criticality: Criticality;      // Required
  owner_team?: string;                    // Optional, max 100 chars
}

enum Criticality {
  Critical = "Critical",
  High = "High",
  Medium = "Medium",
  Low = "Low"
}
```

#### 3.4.3 UI Mockup - Configuration Wizard

```
┌──────────────────────────────────────────────────────────────┐
│  Configure Project: My E-commerce App                        │
├──────────────────────────────────────────────────────────────┤
│  [1. System Overview] [2. Feature Mapping] [3. Upload]       │
└──────────────────────────────────────────────────────────────┘

┌──────────────────────────────────────────────────────────────┐
│  Tab 1: System Overview                                      │
├──────────────────────────────────────────────────────────────┤
│                                                              │
│  How would you like to configure your project?              │
│                                                              │
│  ○ Auto-detect (Let AI analyze your codebase)               │
│     AI will analyze your code structure, dependencies,      │
│     and documentation to extract system information.        │
│                                                              │
│  ● Manual configuration                                      │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ Architecture Style *                                   │ │
│  │ ▼ [Microservices                                     ] │ │
│  │   Options: MVC, MVVM, Microservices, Layered,        │ │
│  │            Hexagonal, EventDriven, CQRS, Clean        │ │
│  └────────────────────────────────────────────────────────┘ │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ System Description *                                   │ │
│  │ ┌────────────────────────────────────────────────────┐ │ │
│  │ │E-commerce platform with microservices              │ │ │
│  │ │architecture...                                     │ │ │
│  │ └────────────────────────────────────────────────────┘ │ │
│  │ 45 / 1000 characters                                   │ │
│  └────────────────────────────────────────────────────────┘ │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ Architectural Layers                                   │ │
│  │                                                        │ │
│  │ Layer 1: API Gateway                                   │ │
│  │   Description: [Routes requests to services        ]  │ │
│  │   Patterns: [Gateway] [Rate Limiting]                 │ │
│  │   [Remove Layer]                                       │ │
│  │                                                        │ │
│  │ Layer 2: Business Logic                                │ │
│  │   Description: [Core business services             ]  │ │
│  │   Patterns: [Service] [Repository]                    │ │
│  │   [Remove Layer]                                       │ │
│  │                                                        │ │
│  │ [+ Add Layer]                                          │ │
│  └────────────────────────────────────────────────────────┘ │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ Tech Stack                                             │ │
│  │                                                        │ │
│  │ Languages: [Java] [Python] [JavaScript] [+ Add]       │ │
│  │                                                        │ │
│  │ Frameworks:                                            │ │
│  │   • Spring Boot 3.1 - Backend framework               │ │
│  │     [Edit] [Remove]                                    │ │
│  │   • React 18 - Frontend UI                            │ │
│  │     [Edit] [Remove]                                    │ │
│  │   [+ Add Framework]                                    │ │
│  │                                                        │ │
│  │ Databases: [PostgreSQL] [Redis] [MongoDB] [+ Add]     │ │
│  │                                                        │ │
│  │ External Services: [Stripe API] [SendGrid] [+ Add]    │ │
│  └────────────────────────────────────────────────────────┘ │
│                                                              │
│  ┌────────────────────────────────────────────────────────┐ │
│  │ Business Domains                                       │ │
│  │ [E-commerce] [Payment Processing] [User Management]   │ │
│  │ [Inventory] [Order Fulfillment] [+ Add Domain]        │ │
│  └────────────────────────────────────────────────────────┘ │
│                                                              │
│  [Skip for now]           [Save & Next]                     │
│                                                              │
└──────────────────────────────────────────────────────────────┘
```

---

### 3.5 Delete Project

#### 3.5.1 API Endpoint

**Endpoint**: `DELETE /api/projects/{project_id}`

**Response** (200 OK):
```json
{
  "success": true,
  "message": "Project deleted successfully",
  "project_id": "proj-uuid-1"
}
```

**Backend Operations**:
1. Delete FalkorDB graph: `DROP GRAPH graph_projuuid1`
2. Delete from MySQL: `projects`, `project_configs`, `indexing_jobs`
3. Delete Redis metadata: `DEL tenant:proj-uuid-1`
4. Delete storage files: `rm -rf /var/graphcode/storage/proj-uuid-1`

**Error Responses**:

```json
// 409 Conflict - Project in use
{
  "success": false,
  "error": {
    "code": "PROJECT_IN_USE",
    "message": "Cannot delete project while indexing is in progress"
  }
}
```

---

## 4. SOURCE CODE UPLOAD

### 4.1 Upload ZIP/TAR.GZ File

#### 4.1.1 API Endpoint

**Endpoint**: `POST /api/projects/{project_id}/upload`

**Headers**:
```http
Authorization: Bearer {jwt_token}
Content-Type: multipart/form-data
```

**Request** (multipart/form-data):
```
--boundary
Content-Disposition: form-data; name="file"; filename="source.zip"
Content-Type: application/zip

[Binary data]
--boundary
Content-Disposition: form-data; name="upload_type"

zip
--boundary--
```

**Response** (200 OK):
```json
{
  "success": true,
  "project_id": "proj-uuid-1",
  "upload_id": "upload-uuid-789",
  "files_count": 1234,
  "total_size_bytes": 47841280,
  "total_size_mb": 45.6,
  "languages_detected": ["java", "python", "javascript"],
  "file_types": {
    "java": 456,
    "py": 234,
    "js": 345,
    "jsx": 123,
    "json": 56,
    "md": 20
  },
  "storage_path": "/var/graphcode/storage/proj-uuid-1",
  "uploaded_at": "2024-12-02T10:05:00Z"
}
```

**Error Responses**:

```json
// 400 Bad Request - Invalid file type
{
  "success": false,
  "error": {
    "code": "INVALID_FILE_TYPE",
    "message": "Only .zip and .tar.gz files are supported"
  }
}

// 413 Payload Too Large
{
  "success": false,
  "error": {
    "code": "FILE_TOO_LARGE",
    "message": "File size exceeds maximum allowed (1GB)",
    "max_size_bytes": 1073741824,
    "uploaded_size_bytes": 1500000000
  }
}

// 422 Unprocessable Entity - Malicious content detected
{
  "success": false,
  "error": {
    "code": "MALICIOUS_CONTENT",
    "message": "Uploaded file contains potentially malicious content",
    "details": "Detected: executable files in archive"
  }
}
```

#### 4.1.2 File Validation Rules

| Check | Rule |
|-------|------|
| **File Type** | .zip, .tar.gz, .tgz only |
| **Max Size** | 1GB (configurable) |
| **Max Files** | 100,000 files (configurable) |
| **Forbidden Extensions** | .exe, .dll, .so, .dylib, .bin |
| **Max Path Length** | 4096 characters |
| **Malware Scan** | ClamAV scan (optional) |

#### 4.1.3 Backend Flow

```rust
async fn handle_zip_upload(
    project_id: &ProjectId,
    file: MultipartFile
) -> Result<UploadResponse> {
    // 1. Validate file
    validate_upload_file(&file)?;

    // 2. Save to temp location
    let temp_path = format!("/tmp/uploads/{}/source.zip", project_id);
    file.save(&temp_path).await?;

    // 3. Scan for malware (optional)
    if config.enable_malware_scan {
        scan_for_malware(&temp_path)?;
    }

    // 4. Extract archive
    let extract_path = format!("/var/graphcode/storage/{}", project_id);
    extract_archive(&temp_path, &extract_path)?;

    // 5. Detect languages
    let languages = detect_languages(&extract_path).await?;

    // 6. Count files and calculate size
    let stats = calculate_stats(&extract_path).await?;

    // 7. Update MySQL
    db.execute(
        "UPDATE projects
         SET repo_path = ?, status = 'uploaded', modified_at = NOW()
         WHERE id = ?",
        (extract_path, project_id)
    ).await?;

    // 8. Update Redis tenant metadata
    update_tenant_metadata(project_id, &languages, &stats).await?;

    // 9. Clean up temp files
    fs::remove_file(&temp_path)?;

    Ok(UploadResponse {
        files_count: stats.files_count,
        total_size_bytes: stats.total_size,
        languages_detected: languages,
        ...
    })
}
```

#### 4.1.4 UI Mockup - Upload

```
┌──────────────────────────────────────────────────────────────┐
│  Configure Project: My E-commerce App                        │
├──────────────────────────────────────────────────────────────┤
│  [1. System Overview] [2. Feature Mapping] [3. Upload]       │
└──────────────────────────────────────────────────────────────┘

┌──────────────────────────────────────────────────────────────┐
│  Tab 3: Upload Source Code                                   │
├──────────────────────────────────────────────────────────────┤
│                                                              │
│  Choose upload method:                                       │
│                                                              │
│  ● Upload ZIP/TAR.GZ file                                    │
│    ┌────────────────────────────────────────────────────┐   │
│    │            📁 Drag & drop files here                │   │
│    │                 or click to browse                  │   │
│    │                                                     │   │
│    │          Supported: .zip, .tar.gz, .tgz            │   │
│    │              Max size: 1GB                          │   │
│    └────────────────────────────────────────────────────┘   │
│                                                              │
│  ○ Clone from Git repository                                 │
│    Git URL:  [https://github.com/user/repo.git          ]   │
│    Branch:   [main                                       ]   │
│    Auth:     ○ Public  ● Private                            │
│              SSH Key: [Browse...]                           │
│              or Token: [••••••••••••••••••••]               │
│                                                              │
│  ○ Local folder path (Server-side)                          │
│    Path:     [/path/to/project                           ]   │
│    [Browse Server...]                                        │
│                                                              │
│  [Back]                       [Upload & Index]               │
│                                                              │
└──────────────────────────────────────────────────────────────┘

// After file selected:
┌──────────────────────────────────────────────────────────────┐
│  Selected File: my-ecommerce-app.zip                         │
│  Size: 45.6 MB                                               │
│  ✓ File validated                                            │
│                                                              │
│  [Remove]                     [Upload & Index]               │
└──────────────────────────────────────────────────────────────┘
```

---

### 4.2 Clone from Git Repository

#### 4.2.1 API Endpoint

**Endpoint**: `POST /api/projects/{project_id}/upload/git`

**Request**:
```json
{
  "git_url": "https://github.com/user/my-ecommerce-app.git",
  "branch": "main",
  "auth_type": "ssh",
  "credentials": {
    "ssh_key": "-----BEGIN RSA PRIVATE KEY-----\nMIIE...\n-----END RSA PRIVATE KEY-----"
  }
}
```

**Alternative Auth Types**:

```json
// HTTPS with username/password
{
  "auth_type": "https",
  "credentials": {
    "username": "user@example.com",
    "password": "ghp_xxxxxxxxxxxx"  // GitHub Personal Access Token
  }
}

// Public repository (no auth)
{
  "auth_type": "public",
  "credentials": null
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "project_id": "proj-uuid-1",
  "git_url": "https://github.com/user/my-ecommerce-app.git",
  "branch": "main",
  "commit_hash": "a1b2c3d4e5f6789...",
  "commit_message": "Add payment integration",
  "files_count": 1234,
  "total_size_mb": 45.6,
  "languages_detected": ["java", "python", "javascript"],
  "cloned_at": "2024-12-02T10:05:00Z"
}
```

**Error Responses**:

```json
// 401 Unauthorized - Invalid credentials
{
  "success": false,
  "error": {
    "code": "GIT_AUTH_FAILED",
    "message": "Failed to authenticate with Git repository",
    "details": "Invalid SSH key or access token"
  }
}

// 404 Not Found - Repository not found
{
  "success": false,
  "error": {
    "code": "GIT_REPO_NOT_FOUND",
    "message": "Git repository not found or access denied",
    "git_url": "https://github.com/user/my-ecommerce-app.git"
  }
}

// 400 Bad Request - Invalid branch
{
  "success": false,
  "error": {
    "code": "GIT_BRANCH_NOT_FOUND",
    "message": "Branch 'main' not found in repository",
    "available_branches": ["master", "develop", "feature/payment"]
  }
}
```

#### 4.2.2 Backend Flow

```rust
async fn clone_git_repository(
    project_id: &ProjectId,
    request: GitCloneRequest
) -> Result<GitCloneResponse> {
    // 1. Validate Git URL
    validate_git_url(&request.git_url)?;

    // 2. Prepare clone directory
    let clone_path = format!("/var/graphcode/storage/{}", project_id);
    fs::create_dir_all(&clone_path)?;

    // 3. Setup authentication
    let auth_config = match request.auth_type {
        AuthType::SSH => setup_ssh_auth(&request.credentials)?,
        AuthType::HTTPS => setup_https_auth(&request.credentials)?,
        AuthType::Public => None,
    };

    // 4. Execute git clone
    let output = Command::new("git")
        .args(&[
            "clone",
            "--depth", "1",
            "--branch", &request.branch,
            &request.git_url,
            &clone_path
        ])
        .env("GIT_SSH_COMMAND", auth_config.ssh_command)
        .output()
        .await?;

    if !output.status.success() {
        return Err(Error::GitCloneFailed(
            String::from_utf8_lossy(&output.stderr).to_string()
        ));
    }

    // 5. Get commit info
    let commit_hash = get_latest_commit_hash(&clone_path).await?;
    let commit_message = get_commit_message(&clone_path).await?;

    // 6. Detect languages
    let languages = detect_languages(&clone_path).await?;

    // 7. Calculate stats
    let stats = calculate_stats(&clone_path).await?;

    // 8. Update MySQL
    db.execute(
        "UPDATE projects
         SET repo_path = ?, status = 'uploaded',
             git_url = ?, git_branch = ?, git_commit = ?,
             modified_at = NOW()
         WHERE id = ?",
        (clone_path, request.git_url, request.branch, commit_hash, project_id)
    ).await?;

    Ok(GitCloneResponse { ... })
}
```

---

### 4.3 Local Folder Path (Server-side)

#### 4.3.1 API Endpoint

**Endpoint**: `POST /api/projects/{project_id}/upload/local`

**Request**:
```json
{
  "local_path": "/home/user/projects/my-ecommerce-app",
  "use_symlink": true  // or false to copy
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "project_id": "proj-uuid-1",
  "local_path": "/home/user/projects/my-ecommerce-app",
  "storage_path": "/var/graphcode/storage/proj-uuid-1",
  "method": "symlink",
  "files_count": 1234,
  "total_size_mb": 45.6,
  "languages_detected": ["java", "python", "javascript"]
}
```

**Error Responses**:

```json
// 400 Bad Request - Path not found
{
  "success": false,
  "error": {
    "code": "PATH_NOT_FOUND",
    "message": "Local path does not exist",
    "local_path": "/home/user/projects/my-ecommerce-app"
  }
}

// 403 Forbidden - Permission denied
{
  "success": false,
  "error": {
    "code": "PERMISSION_DENIED",
    "message": "No read permission for local path",
    "local_path": "/home/user/projects/my-ecommerce-app"
  }
}
```

---

## 5. INDEXING PIPELINE

### 5.1 Trigger Indexing

#### 5.1.1 API Endpoint

**Endpoint**: `POST /api/projects/{project_id}/index`

**Request**:
```json
{
  "enable_enrichment": true,
  "enable_embedding": true,
  "enrichment_config": {
    "llm_provider": "openai",
    "llm_model": "gpt-4o",
    "llm_temperature": 0.1,
    "batch_size": 5,
    "concurrency": 4,
    "max_cost_usd": 100.0,
    "enrich_classes": true,
    "enrich_methods": true,
    "enrich_modules": true,
    "min_loc": 10,
    "max_loc": 1000
  },
  "embedding_config": {
    "model_type": "onnx",
    "device": "gpu",
    "batch_size": 32,
    "embed_functions": true,
    "embed_methods": true,
    "embed_classes": true
  }
}
```

**Response** (202 Accepted):
```json
{
  "success": true,
  "job_id": "job-uuid-789",
  "project_id": "proj-uuid-1",
  "status": "queued",
  "estimated_duration_minutes": 5,
  "cost_estimate": {
    "enrichment_cost_usd": 12.50,
    "entities_to_enrich": 5000,
    "cached_entities": 1000
  },
  "queued_at": "2024-12-02T10:10:00Z"
}
```

**Error Responses**:

```json
// 400 Bad Request - Project not uploaded
{
  "success": false,
  "error": {
    "code": "PROJECT_NOT_UPLOADED",
    "message": "Cannot start indexing before uploading source code",
    "project_status": "created"
  }
}

// 409 Conflict - Indexing already in progress
{
  "success": false,
  "error": {
    "code": "INDEXING_IN_PROGRESS",
    "message": "Indexing is already in progress for this project",
    "current_job_id": "job-uuid-456",
    "current_status": "running",
    "progress": 45
  }
}

// 402 Payment Required - Cost estimate exceeds limit
{
  "success": false,
  "error": {
    "code": "COST_LIMIT_EXCEEDED",
    "message": "Estimated enrichment cost exceeds configured limit",
    "estimated_cost_usd": 150.00,
    "max_allowed_usd": 100.00,
    "entities_to_process": 12000
  }
}
```

#### 5.1.2 Backend Job Creation

```rust
async fn start_indexing(
    project_id: &ProjectId,
    config: IndexingConfig
) -> Result<IndexingJob> {
    // 1. Validate project status
    let project = db.get_project(project_id).await?;
    if project.status != "uploaded" {
        return Err(Error::ProjectNotUploaded);
    }

    // 2. Check for existing jobs
    let existing = db.get_active_indexing_job(project_id).await?;
    if existing.is_some() {
        return Err(Error::IndexingInProgress);
    }

    // 3. Estimate cost
    let cost_estimate = estimate_enrichment_cost(project_id, &config).await?;
    if cost_estimate.total_cost_usd > config.max_cost_usd {
        return Err(Error::CostLimitExceeded(cost_estimate));
    }

    // 4. Create job in MySQL
    let job_id = Uuid::new_v4();
    db.execute(
        "INSERT INTO indexing_jobs
         (id, project_id, status, progress, config, cost_estimate, started_at)
         VALUES (?, ?, 'queued', 0, ?, ?, NOW())",
        (job_id, project_id, serde_json::to_string(&config)?,
         cost_estimate.total_cost_usd)
    ).await?;

    // 5. Update project status
    db.execute(
        "UPDATE projects SET status = 'indexing' WHERE id = ?",
        (project_id,)
    ).await?;

    // 6. Enqueue background job
    job_queue.enqueue(IndexingTask {
        job_id,
        project_id: project_id.clone(),
        config,
    }).await?;

    Ok(IndexingJob {
        id: job_id,
        project_id: project_id.clone(),
        status: "queued",
        progress: 0,
        ...
    })
}
```

---

### 5.2 Get Indexing Status

#### 5.2.1 API Endpoint

**Endpoint**: `GET /api/projects/{project_id}/indexing/status`

**Response** (200 OK):
```json
{
  "success": true,
  "job_id": "job-uuid-789",
  "project_id": "proj-uuid-1",
  "status": "running",
  "progress": 45,
  "current_stage": "enriching",
  "stages": {
    "parsing": {
      "status": "completed",
      "progress": 100,
      "started_at": "2024-12-02T10:10:05Z",
      "completed_at": "2024-12-02T10:11:30Z",
      "duration_seconds": 85
    },
    "enriching": {
      "status": "running",
      "progress": 60,
      "started_at": "2024-12-02T10:11:30Z",
      "completed_at": null,
      "duration_seconds": null,
      "entities_processed": 3000,
      "entities_total": 5000,
      "cost_spent_usd": 7.50
    },
    "embedding": {
      "status": "pending",
      "progress": 0,
      "started_at": null,
      "completed_at": null,
      "duration_seconds": null
    }
  },
  "stats": {
    "files_scanned": 1234,
    "files_total": 1234,
    "classes_found": 456,
    "functions_found": 2345,
    "methods_found": 3456,
    "relationships_created": 15678,
    "enriched_entities": 3000,
    "embedded_entities": 0
  },
  "estimated_completion": "2024-12-02T10:15:00Z",
  "started_at": "2024-12-02T10:10:05Z"
}
```

---

### 5.3 Cancel Indexing

#### 5.3.1 API Endpoint

**Endpoint**: `POST /api/projects/{project_id}/indexing/cancel`

**Response** (200 OK):
```json
{
  "success": true,
  "job_id": "job-uuid-789",
  "status": "cancelled",
  "message": "Indexing job cancelled successfully"
}
```

---

### 5.4 Summary Embedding

Summary embedding uses the voyage-3.5 model to generate 1024-dimensional vector embeddings for enriched summaries and SummaryChunk nodes. This enables semantic search over code documentation.

#### 5.4.1 Get Embedding Statistics

**Endpoint**: `GET /api/projects/{project_id}/embedding/summary/stats`

**Response** (200 OK):
```json
{
  "total_chunks": 1500,
  "embedded_chunks": 1200,
  "pending_chunks": 300,
  "total_parents": 450,
  "embedded_parents": 400,
  "pending_parents": 50
}
```

**Description**:
- `total_chunks`: Total SummaryChunk nodes in the project
- `embedded_chunks`: Number of chunks with embeddings generated
- `pending_chunks`: Number of chunks waiting for embedding
- `total_parents`: Total enriched parent nodes (Function, Class, Module, DynamicNode)
- `embedded_parents`: Number of parents with summary embeddings
- `pending_parents`: Number of parents waiting for embedding

---

#### 5.4.2 Start Full Embedding Process

**Endpoint**: `POST /api/projects/{project_id}/embedding/summary/start`

Starts the full embedding process for both SummaryChunks and parent nodes.

**Response** (200 OK):
```json
{
  "chunks_embedded": 1500,
  "parents_embedded": 450,
  "failures": 0,
  "tokens_used": 0
}
```

**Error Response** (400 Bad Request):
```json
{
  "error": {
    "code": "SERVICE_NOT_CONFIGURED",
    "message": "Summary embedding service not configured. Check VOYAGE_API_KEY environment variable."
  }
}
```

**Notes**:
- Requires `VOYAGE_API_KEY` environment variable to be set
- Uses voyage-3.5 model with 1024-dimensional embeddings
- Processes in batches of 50 texts per API call
- Automatically handles rate limiting with exponential backoff

---

#### 5.4.3 Embed Summary Chunks Only

**Endpoint**: `POST /api/projects/{project_id}/embedding/summary/chunks`

Generates embeddings only for SummaryChunk nodes without existing embeddings.

**Response** (200 OK):
```json
{
  "chunks_embedded": 300,
  "message": "Successfully embedded 300 chunks"
}
```

**Embedding Text Format for Chunks**:
```
[SECTION_TYPE]

{content}

Keywords: keyword1, keyword2, keyword3
```

Example:
```
[OVERVIEW]

This function handles user authentication by validating
credentials against the database and generating a JWT token.

Keywords: authentication, login, JWT, security
```

---

#### 5.4.4 Embed Parent Nodes Only

**Endpoint**: `POST /api/projects/{project_id}/embedding/summary/parents`

Generates embeddings only for parent nodes (Function, Class, Module, DynamicNode) without existing summary embeddings.

**Response** (200 OK):
```json
{
  "parents_embedded": 50,
  "message": "Successfully embedded 50 parents"
}
```

**Embedding Text Format for Parents**:
```
[Domain: {business_domain}]

{full_summary}

Keywords: keyword1, keyword2, keyword3
```

Example:
```
[Domain: authentication]

## Overview
This service handles all authentication-related operations.

## Logic Steps
1. Validate user credentials
2. Generate JWT token
3. Set session cookies

Keywords: auth, login, JWT, session, security
```

---

#### 5.4.5 Summary Embedding Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                     SUMMARY EMBEDDING ARCHITECTURE                       │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│  PARENT NODE (Function/Class/Module)                                    │
│  ┌────────────────────────────────────────────────────────────────┐    │
│  │ qualified_name: "com.example.PaymentService.processPayment"    │    │
│  │ summary: "## Overview\n...full text..."                        │    │
│  │ summary_embedding: [1024 floats] ← voyage-3.5                  │    │
│  │ keywords: ["payment", "stripe", "transaction"]                 │    │
│  │ business_domain: "payment"                                     │    │
│  │ embedded_at: 1703500000                                        │    │
│  └────────────────────────────────────────────────────────────────┘    │
│                    │                                                     │
│                    │ HAS_SUMMARY_CHUNK                                   │
│                    ▼                                                     │
│  ┌────────────────────────────────────────────────────────────────┐    │
│  │ SUMMARY CHUNKS (with recursive chunking)                       │    │
│  │                                                                 │    │
│  │  ┌─────────────────┐  ┌─────────────────┐  ┌────────────────┐ │    │
│  │  │ overview        │  │ logic_steps_0   │  │ logic_steps_1  │ │    │
│  │  │ sub_index: 0    │  │ sub_index: 0    │  │ sub_index: 1   │ │    │
│  │  │ is_sub_chunk: F │  │ is_sub_chunk: T │  │ is_sub_chunk: T│ │    │
│  │  │ has_overlap: F  │  │ has_overlap: T  │  │ has_overlap: T │ │    │
│  │  │ embedding: [...]│  │ embedding: [...] │  │ embedding: [..]│ │    │
│  │  └─────────────────┘  └─────────────────┘  └────────────────┘ │    │
│  └────────────────────────────────────────────────────────────────┘    │
│                                                                          │
│  Recursive Chunking (for sections > 512 tokens):                        │
│  ├── MAX_CHUNK_TOKENS: 512                                              │
│  ├── OVERLAP_TOKENS: 64 (context continuity)                            │
│  └── Semantic boundaries: paragraph → sentence → word                   │
│                                                                          │
└─────────────────────────────────────────────────────────────────────────┘
```

---

#### 5.4.6 Environment Configuration

```env
# Required for summary embedding
VOYAGE_API_KEY=your_voyage_api_key_here

# Optional settings (defaults shown)
VOYAGE_MODEL=voyage-3.5
VOYAGE_DIMENSION=1024
EMBEDDING_BATCH_SIZE=50
```

**Voyage AI Pricing** (as of 2025):
- Model: voyage-3.5 (multilingual)
- Price: $0.06 per 1M tokens
- Free tier: 200M tokens
- Context length: 32K tokens

---

## 6. WEBSOCKET PROTOCOL

### 6.1 Connection

#### 6.1.1 WebSocket URL

```
ws://backend:8080/ws/projects/{project_id}/indexing
```

**Query Parameters**:
- `token`: JWT authentication token

**Example**:
```
ws://localhost:8080/ws/projects/proj-uuid-1/indexing?token=eyJhbGciOiJIUzI1NiIs...
```

#### 6.1.2 Connection Flow

```javascript
// Frontend JavaScript
const ws = new WebSocket(
  `ws://localhost:8080/ws/projects/${projectId}/indexing?token=${jwtToken}`
);

ws.onopen = () => {
  console.log('WebSocket connected');
};

ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  handleWebSocketMessage(message);
};

ws.onerror = (error) => {
  console.error('WebSocket error:', error);
};

ws.onclose = (event) => {
  console.log('WebSocket closed:', event.code, event.reason);
  // Implement reconnection with exponential backoff
  setTimeout(() => reconnect(), backoffDelay);
};
```

---

### 6.2 Message Types

#### 6.2.1 Indexing Started

```json
{
  "event": "indexing.started",
  "timestamp": "2024-12-02T10:10:05Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "config": {
      "enable_enrichment": true,
      "enable_embedding": true
    }
  }
}
```

#### 6.2.2 Progress Update

```json
{
  "event": "indexing.progress",
  "timestamp": "2024-12-02T10:11:00Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "status": "running",
    "progress": 35,
    "current_stage": "parsing",
    "message": "Parsed 432/1234 files",
    "stats": {
      "files_processed": 432,
      "files_total": 1234,
      "classes_found": 156,
      "functions_found": 489,
      "methods_found": 723
    }
  }
}
```

#### 6.2.3 Stage Changed

```json
{
  "event": "indexing.stage_changed",
  "timestamp": "2024-12-02T10:11:30Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "previous_stage": "parsing",
    "current_stage": "enriching",
    "progress": 40
  }
}
```

#### 6.2.4 Enrichment Cost Estimate

```json
{
  "event": "enrichment.cost_estimate",
  "timestamp": "2024-12-02T10:11:35Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "estimated_cost_usd": 12.50,
    "entities_to_process": 5000,
    "cached_entities": 1000,
    "requires_approval": false
  }
}
```

#### 6.2.5 Enrichment Progress

```json
{
  "event": "enrichment.progress",
  "timestamp": "2024-12-02T10:12:30Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "progress": 60,
    "message": "Enriched 3000/5000 entities",
    "entities_enriched": 3000,
    "entities_total": 5000,
    "cost_spent_usd": 7.50,
    "cache_hit_rate": 0.85
  }
}
```

#### 6.2.6 Embedding Progress

```json
{
  "event": "embedding.progress",
  "timestamp": "2024-12-02T10:14:00Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "progress": 85,
    "message": "Generated 4500/5000 embeddings",
    "embeddings_generated": 4500,
    "embeddings_total": 5000,
    "processing_rate": 250.5  // embeddings per second
  }
}
```

#### 6.2.7 Indexing Completed

```json
{
  "event": "indexing.completed",
  "timestamp": "2024-12-02T10:15:00Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "status": "completed",
    "progress": 100,
    "duration_seconds": 295,
    "stats": {
      "total_files": 1234,
      "total_classes": 456,
      "total_functions": 2345,
      "total_methods": 3456,
      "total_relationships": 15678,
      "enriched_entities": 5000,
      "embedded_entities": 5000,
      "enrichment_cost_usd": 12.45,
      "cache_hit_rate": 0.85
    }
  }
}
```

#### 6.2.8 Indexing Failed

```json
{
  "event": "indexing.failed",
  "timestamp": "2024-12-02T10:12:30Z",
  "data": {
    "job_id": "job-uuid-789",
    "project_id": "proj-uuid-1",
    "status": "failed",
    "progress": 45,
    "error": {
      "code": "ENRICHMENT_FAILED",
      "message": "LLM API rate limit exceeded",
      "stage": "enriching",
      "recoverable": true,
      "retry_after_seconds": 60
    }
  }
}
```

#### 6.2.9 Heartbeat

```json
{
  "event": "heartbeat",
  "timestamp": "2024-12-02T10:11:00Z",
  "data": {
    "status": "connected"
  }
}
```

---

### 6.3 Client-to-Server Messages

#### 6.3.1 Subscribe to Job

```json
{
  "action": "subscribe",
  "job_id": "job-uuid-789"
}
```

#### 6.3.2 Unsubscribe from Job

```json
{
  "action": "unsubscribe",
  "job_id": "job-uuid-789"
}
```

#### 6.3.3 Ping

```json
{
  "action": "ping"
}
```

**Response**:
```json
{
  "event": "pong",
  "timestamp": "2024-12-02T10:11:00Z"
}
```

---

### 6.4 Reconnection Strategy

```javascript
class WebSocketManager {
  constructor(projectId, token) {
    this.projectId = projectId;
    this.token = token;
    this.ws = null;
    this.reconnectDelay = 1000; // Start with 1 second
    this.maxReconnectDelay = 30000; // Max 30 seconds
    this.reconnectAttempts = 0;
  }

  connect() {
    const url = `ws://localhost:8080/ws/projects/${this.projectId}/indexing?token=${this.token}`;
    this.ws = new WebSocket(url);

    this.ws.onopen = () => {
      console.log('WebSocket connected');
      this.reconnectDelay = 1000; // Reset delay on successful connection
      this.reconnectAttempts = 0;
    };

    this.ws.onmessage = (event) => {
      const message = JSON.parse(event.data);
      this.handleMessage(message);
    };

    this.ws.onerror = (error) => {
      console.error('WebSocket error:', error);
    };

    this.ws.onclose = (event) => {
      console.log('WebSocket closed:', event.code, event.reason);

      // Don't reconnect if closed normally or unauthorized
      if (event.code === 1000 || event.code === 1008) {
        return;
      }

      // Implement exponential backoff
      this.reconnectAttempts++;
      const delay = Math.min(
        this.reconnectDelay * Math.pow(2, this.reconnectAttempts),
        this.maxReconnectDelay
      );

      console.log(`Reconnecting in ${delay}ms (attempt ${this.reconnectAttempts})`);
      setTimeout(() => this.connect(), delay);
    };
  }

  handleMessage(message) {
    switch (message.event) {
      case 'indexing.progress':
        this.onProgress(message.data);
        break;
      case 'indexing.completed':
        this.onCompleted(message.data);
        break;
      case 'indexing.failed':
        this.onFailed(message.data);
        break;
      // ... other events
    }
  }

  disconnect() {
    if (this.ws) {
      this.ws.close(1000, 'Client disconnecting');
    }
  }
}
```

---

## 7. QUERY & SEARCH

### 7.1 Natural Language Query

#### 7.1.1 API Endpoint

**Endpoint**: `POST /api/projects/{project_id}/query`

**Request**:
```json
{
  "query": "Find all functions that process payment transactions",
  "filters": {
    "languages": ["java", "python"],
    "file_path": null,
    "feature_codes": ["PAYMENT"]
  },
  "options": {
    "use_hybrid_search": true,
    "include_callers": true,
    "include_callees": true,
    "max_results": 10
  }
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "query": "Find all functions that process payment transactions",
  "results": [
    {
      "node_id": 12345,
      "type": "Method",
      "qualified_name": "com.example.PaymentService.processPayment",
      "name": "processPayment",
      "file_path": "src/main/java/com/example/PaymentService.java",
      "start_line": 45,
      "end_line": 78,
      "language": "java",
      "signature": "public PaymentResult processPayment(PaymentRequest request)",
      "feature_code": "PAYMENT",
      "feature_name": "Payment Processing",
      "business_purpose": "Processes credit card payment via Stripe API",
      "layer": "Application",
      "score": 0.95,
      "match_reason": "Semantic similarity + Feature match",
      "source_preview": "public PaymentResult processPayment(PaymentRequest request) {\n    // Validate request\n    validatePaymentRequest(request);\n    ...",
      "enrichment": {
        "method_type": "CRUD(Create)",
        "time_complexity": "O(1)",
        "error_scenarios": ["Network timeout", "Invalid card"]
      },
      "relationships": {
        "callers": [
          {
            "qualified_name": "com.example.OrderService.completeOrder",
            "count": 5
          }
        ],
        "callees": [
          {
            "qualified_name": "com.example.StripeClient.charge",
            "count": 1
          }
        ]
      }
    },
    // ... more results
  ],
  "total_results": 15,
  "execution_time_ms": 45,
  "search_strategy": "hybrid",
  "cypher_query": "MATCH (n:Method) WHERE ...",
  "pagination": {
    "page": 1,
    "per_page": 10,
    "total_pages": 2
  }
}
```

---

### 7.2 Semantic Search

#### 7.2.1 API Endpoint

**Endpoint**: `POST /api/projects/{project_id}/search`

**Request**:
```json
{
  "query": "payment processing stripe",
  "search_type": "semantic",
  "filters": {
    "entity_types": ["Function", "Method", "Class"],
    "languages": ["java"],
    "feature_codes": ["PAYMENT"],
    "min_score": 0.7
  },
  "top_k": 20
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "query": "payment processing stripe",
  "results": [
    {
      "node_id": 12345,
      "type": "Class",
      "qualified_name": "com.example.PaymentService",
      "name": "PaymentService",
      "score": 0.92,
      "file_path": "src/main/java/com/example/PaymentService.java",
      "summary": "Handles payment processing via Stripe API"
    },
    // ... more results
  ],
  "total_results": 18,
  "execution_time_ms": 23
}
```

---

### 7.3 Get Code by Qualified Name

#### 7.3.1 API Endpoint

**Endpoint**: `GET /api/projects/{project_id}/code/{qualified_name}`

**Example**:
```
GET /api/projects/proj-uuid-1/code/com.example.PaymentService.processPayment
```

**Response** (200 OK):
```json
{
  "success": true,
  "entity": {
    "node_id": 12345,
    "type": "Method",
    "qualified_name": "com.example.PaymentService.processPayment",
    "name": "processPayment",
    "file_path": "src/main/java/com/example/PaymentService.java",
    "start_line": 45,
    "end_line": 78,
    "start_byte": 1250,
    "end_byte": 2100,
    "language": "java",
    "source_code": "public PaymentResult processPayment(PaymentRequest request) {\n    // Validate request\n    validatePaymentRequest(request);\n    \n    // Process payment via Stripe\n    StripeResponse response = stripeClient.charge(\n        request.getAmount(),\n        request.getCurrency(),\n        request.getCardToken()\n    );\n    \n    // Create result\n    return new PaymentResult(\n        response.getTransactionId(),\n        response.getStatus()\n    );\n}",
    "enrichment": {
      "business_purpose": "Processes credit card payment via Stripe API",
      "feature_code": "PAYMENT",
      "layer": "Application",
      "method_type": "CRUD(Create)",
      "logic_steps": [
        {"step_number": 1, "description": "Validate payment request"},
        {"step_number": 2, "description": "Call Stripe API to charge card"},
        {"step_number": 3, "description": "Return payment result"}
      ],
      "error_scenarios": [
        {"scenario": "Network timeout", "handling_strategy": "Retry with backoff"},
        {"scenario": "Invalid card", "handling_strategy": "Return error to user"}
      ],
      "time_complexity": "O(1)",
      "space_complexity": "O(1)"
    },
    "relationships": {
      "defined_by": {
        "qualified_name": "com.example.PaymentService",
        "type": "Class"
      },
      "callers": [...],
      "callees": [...]
    }
  }
}
```

---

## 8. STATE MACHINES

### 8.1 Project Status State Machine

```
┌─────────────────────────────────────────────────────────────┐
│                  Project Status States                      │
│                   (Enhanced Workflow P9)                    │
└─────────────────────────────────────────────────────────────┘

  [created]
      │
      │ User uploads source
      ▼
  [uploading]
      │
      │ Upload complete
      ▼
  [uploaded]
      │
      │ User reviews Index Plan & starts indexing
      ▼
  [indexing]
      │
      ├──► [error] ──────┐
      │                  │ Retry
      │                  └──────┐
      │ AST Parsing done        │
      ▼                         │
  [indexed] ◄───────────────────┘
      │
      │ User configures (Features, Agent.md, Rules, Dynamic Nodes)
      ▼
  [configured]
      │
      │ User starts enrichment
      ▼
  [enriching]
      │
      ├──► [error] ──────► retry enrichment
      │
      │ Enrichment + Embedding complete
      ▼
  [enriched]
      │
      │ User deletes or re-indexes
      ▼
  [deleted]
```

**State Definitions**:

| State | Description | Valid Transitions |
|-------|-------------|-------------------|
| `created` | Project created, no source uploaded | → uploading |
| `uploading` | Source upload in progress | → uploaded, error |
| `uploaded` | Source code uploaded, Index Plan available | → indexing |
| `indexing` | AST parsing in progress | → indexed, error |
| `indexed` | AST parsed, ready for post-index config | → configured, enriching, deleted |
| `configured` | Post-index config complete (features, agent.md, rules) | → enriching, deleted |
| `enriching` | LLM enrichment + embedding in progress | → enriched, error |
| `enriched` | All processing complete, ready for queries | → indexing (re-index), enriching (re-enrich), deleted |
| `error` | Processing failed | → indexing (retry), enriching (retry), deleted |
| `deleted` | Project deleted | (terminal state) |

**5-Step Workflow (P9 Enhanced)**:
1. **Setup**: Create project & upload source
2. **Index Plan & Parsing**: Review file tree, start AST indexing
3. **Post-Index Config**: Configure Features, Agent.md, Enrichment Rules, Dynamic Nodes
4. **Enrichment**: LLM enrichment (leaf-first: Methods → Classes → Modules) + Embedding
5. **Explore**: Query and visualize the knowledge graph

---

### 8.2 Indexing Job Status State Machine

```
┌─────────────────────────────────────────────────────────────┐
│               Indexing Job Status States                    │
└���────────────────────────────────────────────────────────────┘

  [queued]
      │
      │ Worker picks up job
      ▼
  [running] ──────────────┐
      │                   │
      │ Stage: parsing    │
      ▼                   │
  [parsing] ──────┐       │
      │           │       │
      │ Complete  │ Error │
      ▼           │       │
  [enriching] ◄───┤       │
      │           │       │
      │ Complete  │       │
      ▼           │       │
  [embedding] ◄───┤       │
      │           │       │
      │ Complete  │       │
      ▼           │       │
  [finalizing]◄───┘       │
      │                   │
      │ All stages done   │
      ▼                   ▼
  [completed]         [failed]
                         │
                         │ Retry
                         └──────► [queued]
```

**Stage Definitions**:

| Stage | Description | Estimated Duration |
|-------|-------------|-------------------|
| `queued` | Job queued, waiting for worker | 0-30 seconds |
| `running` | Job started, no specific stage | 1-2 seconds |
| `parsing` | AST parsing + call resolution | 30-120 seconds (10K files) |
| `dynamic_nodes` | Process non-indexed files (HTML, JSP, config) using LLM | 30-60 seconds |
| `enriching` | LLM-based enrichment (leaf-first order) | 60-300 seconds (5K entities) |
| `embedding` | Vector generation | 5-30 seconds (5K entities, GPU) |
| `finalizing` | Creating indexes, cleanup | 5-10 seconds |
| `completed` | Job finished successfully | (terminal) |
| `failed` | Job failed with error | (terminal, retriable) |

**Enrichment Order (Leaf-First)**:
1. **Methods/Functions** (depth 0) - No dependencies
2. **Classes** (depth 1) - Can include method context
3. **Modules** (depth 2) - Can include class context
4. **DynamicNodes** (depth 3) - Processed after all indexed entities

---

### 8.3 Upload Status State Machine

```
┌─────────────────────────────────────────────────────────────┐
│                Upload Status States                         │
└─────────────────────────────────────────────────────────────┘

  [initiated]
      │
      │ Upload starts
      ▼
  [uploading]
      │
      ├──► [upload_failed] ──► [retry]
      │                           │
      │                           └──────┐
      │ Upload complete                  │
      ▼                                  │
  [validating] ◄─────────────────────────┘
      │
      ├──► [validation_failed]
      │
      │ Validation passes
      ▼
  [extracting]
      │
      ├──► [extraction_failed]
      │
      │ Extraction complete
      ▼
  [completed]
```

---

## 9. ERROR HANDLING

### 9.1 Error Response Format

**Standard Error Response**:
```json
{
  "success": false,
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable error message",
    "details": "Additional details (optional)",
    "fields": {
      "field_name": ["Error message for this field"]
    },
    "request_id": "req-uuid-123",
    "timestamp": "2024-12-02T10:15:00Z",
    "documentation_url": "https://docs.graphcode.com/errors/ERROR_CODE"
  }
}
```

---

### 9.2 HTTP Status Codes

| Status Code | Meaning | Usage |
|-------------|---------|-------|
| `200 OK` | Success | Successful GET/PUT/DELETE |
| `201 Created` | Resource created | Successful POST |
| `202 Accepted` | Request accepted | Async operations (indexing) |
| `204 No Content` | Success, no body | Successful DELETE |
| `400 Bad Request` | Invalid input | Validation errors |
| `401 Unauthorized` | Not authenticated | Missing/invalid token |
| `403 Forbidden` | Not authorized | Insufficient permissions |
| `404 Not Found` | Resource not found | Project/job not found |
| `409 Conflict` | Resource conflict | Duplicate name, ongoing operation |
| `413 Payload Too Large` | File too large | Upload exceeds limit |
| `422 Unprocessable Entity` | Invalid data | Malicious content |
| `429 Too Many Requests` | Rate limited | Quota exceeded |
| `500 Internal Server Error` | Server error | Unexpected errors |
| `503 Service Unavailable` | Service down | Database/LLM unavailable |

---

### 9.3 Error Codes

#### Authentication & Authorization Errors

| Error Code | HTTP Status | Description |
|------------|-------------|-------------|
| `INVALID_CREDENTIALS` | 401 | Invalid email or password |
| `TOKEN_EXPIRED` | 401 | JWT token expired |
| `TOKEN_INVALID` | 401 | JWT token invalid or malformed |
| `ACCOUNT_LOCKED` | 403 | Account locked due to failed attempts |
| `ACCESS_DENIED` | 403 | Insufficient permissions |
| `INVALID_REFRESH_TOKEN` | 401 | Refresh token invalid |

#### Validation Errors

| Error Code | HTTP Status | Description |
|------------|-------------|-------------|
| `VALIDATION_ERROR` | 400 | Input validation failed |
| `MISSING_REQUIRED_FIELD` | 400 | Required field missing |
| `INVALID_EMAIL_FORMAT` | 400 | Email format invalid |
| `PASSWORD_TOO_WEAK` | 400 | Password doesn't meet requirements |
| `INVALID_PROJECT_NAME` | 400 | Project name invalid |

#### Resource Errors

| Error Code | HTTP Status | Description |
|------------|-------------|-------------|
| `PROJECT_NOT_FOUND` | 404 | Project doesn't exist |
| `JOB_NOT_FOUND` | 404 | Indexing job doesn't exist |
| `PROJECT_EXISTS` | 409 | Project name already exists |
| `EMAIL_EXISTS` | 409 | Email already registered |

#### Upload Errors

| Error Code | HTTP Status | Description |
|------------|-------------|-------------|
| `INVALID_FILE_TYPE` | 400 | File type not supported |
| `FILE_TOO_LARGE` | 413 | File exceeds size limit |
| `MALICIOUS_CONTENT` | 422 | File contains malicious content |
| `GIT_CLONE_FAILED` | 400 | Git clone failed |
| `GIT_AUTH_FAILED` | 401 | Git authentication failed |
| `GIT_REPO_NOT_FOUND` | 404 | Git repository not found |
| `PATH_NOT_FOUND` | 400 | Local path doesn't exist |
| `PERMISSION_DENIED` | 403 | No permission to access path |

#### Indexing Errors

| Error Code | HTTP Status | Description |
|------------|-------------|-------------|
| `PROJECT_NOT_UPLOADED` | 400 | Source not uploaded yet |
| `INDEXING_IN_PROGRESS` | 409 | Indexing already running |
| `INDEXING_FAILED` | 500 | Indexing job failed |
| `PARSING_FAILED` | 500 | AST parsing failed |
| `ENRICHMENT_FAILED` | 500 | LLM enrichment failed |
| `EMBEDDING_FAILED` | 500 | Embedding generation failed |
| `COST_LIMIT_EXCEEDED` | 402 | Enrichment cost exceeds limit |

#### Quota & Rate Limit Errors

| Error Code | HTTP Status | Description |
|------------|-------------|-------------|
| `QUOTA_EXCEEDED` | 429 | Resource quota exceeded |
| `RATE_LIMIT_EXCEEDED` | 429 | Too many requests |
| `PROJECT_LIMIT_REACHED` | 429 | Max projects reached |

#### Service Errors

| Error Code | HTTP Status | Description |
|------------|-------------|-------------|
| `DATABASE_ERROR` | 500 | Database operation failed |
| `LLM_API_ERROR` | 503 | LLM API unavailable |
| `LLM_RATE_LIMIT` | 429 | LLM API rate limit hit |
| `STORAGE_ERROR` | 500 | File storage error |

---

### 9.4 Error Recovery Strategies

#### Client-Side Retries

```typescript
async function retryableRequest<T>(
  fn: () => Promise<T>,
  maxRetries: number = 3,
  backoffMs: number = 1000
): Promise<T> {
  let lastError: Error;

  for (let attempt = 0; attempt < maxRetries; attempt++) {
    try {
      return await fn();
    } catch (error) {
      lastError = error;

      // Don't retry on client errors (4xx)
      if (error.status >= 400 && error.status < 500) {
        throw error;
      }

      // Wait before retry (exponential backoff)
      if (attempt < maxRetries - 1) {
        await sleep(backoffMs * Math.pow(2, attempt));
      }
    }
  }

  throw lastError;
}
```

#### Indexing Job Retries

```rust
async fn retry_indexing_job(
    job_id: &JobId,
    max_retries: u32
) -> Result<()> {
    let job = db.get_indexing_job(job_id).await?;

    if job.retry_count >= max_retries {
        return Err(Error::MaxRetriesExceeded);
    }

    // Update retry count
    db.execute(
        "UPDATE indexing_jobs
         SET status = 'queued',
             retry_count = retry_count + 1,
             error = NULL
         WHERE id = ?",
        (job_id,)
    ).await?;

    // Re-enqueue
    job_queue.enqueue(IndexingTask {
        job_id: job_id.clone(),
        project_id: job.project_id,
        config: job.config,
    }).await?;

    Ok(())
}
```

---

## 10. LLM MODEL CONFIGURATION API

This section covers the API endpoints for configuring LLM providers and models for different tasks.

### 10.1 Overview

Users can select different **LLM providers** and **models** for each task type. This allows optimization for cost, speed, quality, or privacy (using local models like Ollama).

**Supported Providers:**
| Provider | ID | Description | Use Case |
|----------|-----|-------------|----------|
| OpenRouter | `openrouter` | Unified gateway to 100+ models | Recommended default, easy setup |
| Google | `google` | Gemini models | Fast, large context |
| OpenAI | `openai` | GPT-4o, o1 models | Best for code tasks |
| Anthropic | `anthropic` | Claude models | Best for analysis |
| Ollama | `ollama` | Local models | Privacy, no cost |
| Azure OpenAI | `azure_openai` | Enterprise Azure | Compliance requirements |

**Task Types:**
| Task Type | Description | Recommended Provider + Model |
|-----------|-------------|------------------------------|
| `enrichment_class` | Class enrichment analysis | `anthropic` / `claude-3-5-sonnet-20241022` |
| `enrichment_method` | Method enrichment analysis | `openai` / `gpt-4o-mini` |
| `enrichment_module` | Module enrichment analysis | `anthropic` / `claude-3-5-sonnet-20241022` |
| `cypher_generation` | NL to Cypher query | `openai` / `gpt-4o` |
| `system_prompt_generation` | Auto-generate system prompt | `anthropic` / `claude-3-5-sonnet-20241022` |
| `feature_suggestion` | AI feature suggestion | `openai` / `gpt-4o-mini` |
| `rule_suggestion` | AI enrichment rule suggestion | `openai` / `gpt-4o-mini` |

---

### 10.2 List Task Model Configurations

**Endpoint**: `GET /api/projects/{project_id}/task-models`

**Response** (200 OK):
```json
{
  "success": true,
  "configs": [
    {
      "task_type": "enrichment_class",
      "provider": "anthropic",
      "model_id": "claude-3-5-sonnet-20241022",
      "fallback_provider": "openai",
      "fallback_model_id": "gpt-4o-mini",
      "temperature": 0.1,
      "max_tokens": 4096,
      "is_active": true,
      "is_custom": true,
      "created_at": "2024-12-02T10:00:00Z"
    },
    {
      "task_type": "enrichment_method",
      "provider": "ollama",
      "model_id": "llama3.1:70b",
      "fallback_provider": "openai",
      "fallback_model_id": "gpt-4o-mini",
      "temperature": 0.1,
      "max_tokens": 2048,
      "is_active": true,
      "is_custom": true,
      "created_at": "2024-12-02T10:00:00Z"
    }
  ],
  "defaults": {
    "enrichment_class": {
      "provider": "openrouter",
      "model_id": "anthropic/claude-3.5-sonnet",
      "fallback_provider": "openrouter",
      "fallback_model_id": "openai/gpt-4o-mini"
    },
    "enrichment_method": {
      "provider": "openrouter",
      "model_id": "openai/gpt-4o-mini",
      "fallback_provider": "openrouter",
      "fallback_model_id": "google/gemini-2.0-flash"
    },
    "cypher_generation": {
      "provider": "openrouter",
      "model_id": "openai/gpt-4o",
      "fallback_provider": "openrouter",
      "fallback_model_id": "anthropic/claude-3.5-sonnet"
    }
  }
}
```

---

### 10.3 Get Task Model Configuration

**Endpoint**: `GET /api/projects/{project_id}/task-models/{task_type}`

**Response** (200 OK):
```json
{
  "success": true,
  "config": {
    "task_type": "enrichment_class",
    "provider": "anthropic",
    "model_id": "claude-3-5-sonnet-20241022",
    "fallback_provider": "openai",
    "fallback_model_id": "gpt-4o-mini",
    "temperature": 0.1,
    "max_tokens": 4096,
    "top_p": 0.95,
    "frequency_penalty": null,
    "presence_penalty": null,
    "max_cost_per_request": null,
    "is_active": true,
    "is_custom": true,
    "created_at": "2024-12-02T10:00:00Z",
    "updated_at": "2024-12-02T10:15:00Z"
  },
  "effective_config": {
    "provider": "anthropic",
    "model_id": "claude-3-5-sonnet-20241022",
    "fallback_provider": "openai",
    "fallback_model_id": "gpt-4o-mini",
    "temperature": 0.1,
    "max_tokens": 4096,
    "source": "project"
  }
}
```

---

### 10.4 Create/Update Task Model Configuration

**Endpoint**: `PUT /api/projects/{project_id}/task-models/{task_type}`

**Request**:
```json
{
  "provider": "anthropic",
  "model_id": "claude-3-5-sonnet-20241022",
  "fallback_provider": "openai",
  "fallback_model_id": "gpt-4o-mini",
  "temperature": 0.1,
  "max_tokens": 4096,
  "top_p": 0.95,
  "max_cost_per_request": 0.50
}
```

**Alternative - Using Ollama (local)**:
```json
{
  "provider": "ollama",
  "model_id": "llama3.1:70b",
  "fallback_provider": "openrouter",
  "fallback_model_id": "openai/gpt-4o-mini",
  "temperature": 0.1,
  "max_tokens": 4096
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "config": {
    "task_type": "enrichment_class",
    "provider": "anthropic",
    "model_id": "claude-3-5-sonnet-20241022",
    "fallback_provider": "openai",
    "fallback_model_id": "gpt-4o-mini",
    "temperature": 0.1,
    "max_tokens": 4096,
    "top_p": 0.95,
    "max_cost_per_request": 0.50,
    "is_active": true,
    "created_at": "2024-12-02T10:00:00Z",
    "updated_at": "2024-12-02T10:20:00Z"
  },
  "message": "Task model configuration updated successfully"
}
```

---

### 10.5 Delete Task Model Configuration (Reset to Default)

**Endpoint**: `DELETE /api/projects/{project_id}/task-models/{task_type}`

**Response** (200 OK):
```json
{
  "success": true,
  "message": "Task model configuration deleted. Using system default.",
  "default_config": {
    "provider": "openrouter",
    "model_id": "anthropic/claude-3.5-sonnet",
    "fallback_provider": "openrouter",
    "fallback_model_id": "openai/gpt-4o-mini",
    "temperature": 0.1,
    "max_tokens": 4096
  }
}
```

---

### 10.6 List Available Models

**Endpoint**: `GET /api/llm/models`

**Query Parameters**:
- `search` (optional): Filter by model name
- `provider` (optional): Filter by provider (`openrouter`, `google`, `openai`, `anthropic`, `ollama`, `azure_openai`)
- `capability` (optional): Filter by capability (chat, code, analysis)
- `grouped` (optional): If `true`, return models grouped by provider
- `recommended_for` (optional): Filter by recommended task type

**Response (Default - Flat Model List)** (200 OK):
```json
{
  "success": true,
  "models": [
    {
      "id": "model-uuid-1",
      "provider": "openrouter",
      "model_id": "anthropic/claude-3.5-sonnet",
      "display_name": "Claude 3.5 Sonnet (via OpenRouter)",
      "context_length": 200000,
      "supports_json_mode": true,
      "supports_function_calling": true,
      "supports_vision": true,
      "input_price_per_1m": 3.00,
      "output_price_per_1m": 15.00,
      "recommended_for": ["enrichment_class", "enrichment_module"]
    },
    {
      "id": "model-uuid-2",
      "provider": "openrouter",
      "model_id": "openai/gpt-4o",
      "display_name": "GPT-4o (via OpenRouter)",
      "context_length": 128000,
      "supports_json_mode": true,
      "supports_function_calling": true,
      "supports_vision": true,
      "input_price_per_1m": 2.50,
      "output_price_per_1m": 10.00,
      "recommended_for": ["cypher_generation"]
    }
  ]
}
```

**Response (With `grouped=true`)** (200 OK):
```json
{
  "success": true,
  "providers": [
    {
      "id": "openrouter",
      "name": "OpenRouter",
      "description": "Unified gateway to 100+ models",
      "requires_api_key": true,
      "models": [
        {
          "model_id": "anthropic/claude-3.5-sonnet",
          "display_name": "Claude 3.5 Sonnet (via OpenRouter)",
          "context_length": 200000,
          "pricing": { "input_per_1m": 3.00, "output_per_1m": 15.00 },
          "recommended_for": ["enrichment_class", "enrichment_module"]
        },
        {
          "model_id": "openai/gpt-4o",
          "display_name": "GPT-4o (via OpenRouter)",
          "context_length": 128000,
          "pricing": { "input_per_1m": 2.50, "output_per_1m": 10.00 },
          "recommended_for": ["cypher_generation"]
        }
      ]
    },
    {
      "id": "google",
      "name": "Google AI",
      "description": "Gemini models direct access",
      "requires_api_key": true,
      "models": [
        {
          "model_id": "gemini-2.0-flash",
          "display_name": "Gemini 2.0 Flash",
          "context_length": 1000000,
          "pricing": { "input_per_1m": 0.075, "output_per_1m": 0.30 },
          "recommended_for": ["enrichment_method"]
        },
        {
          "model_id": "gemini-1.5-pro",
          "display_name": "Gemini 1.5 Pro",
          "context_length": 2000000,
          "pricing": { "input_per_1m": 1.25, "output_per_1m": 5.00 },
          "recommended_for": ["enrichment_class"]
        }
      ]
    },
    {
      "id": "openai",
      "name": "OpenAI",
      "description": "GPT models direct access",
      "requires_api_key": true,
      "models": [
        {
          "model_id": "gpt-4o",
          "display_name": "GPT-4o",
          "context_length": 128000,
          "pricing": { "input_per_1m": 2.50, "output_per_1m": 10.00 },
          "recommended_for": ["cypher_generation"]
        },
        {
          "model_id": "gpt-4o-mini",
          "display_name": "GPT-4o Mini",
          "context_length": 128000,
          "pricing": { "input_per_1m": 0.15, "output_per_1m": 0.60 },
          "recommended_for": ["enrichment_method", "feature_suggestion"]
        }
      ]
    },
    {
      "id": "anthropic",
      "name": "Anthropic",
      "description": "Claude models direct access",
      "requires_api_key": true,
      "models": [
        {
          "model_id": "claude-3-5-sonnet-20241022",
          "display_name": "Claude 3.5 Sonnet",
          "context_length": 200000,
          "pricing": { "input_per_1m": 3.00, "output_per_1m": 15.00 },
          "recommended_for": ["enrichment_class", "enrichment_module"]
        }
      ]
    },
    {
      "id": "ollama",
      "name": "Ollama",
      "description": "Local models (self-hosted)",
      "requires_api_key": false,
      "models": [
        {
          "model_id": "llama3.1:70b",
          "display_name": "Llama 3.1 70B",
          "context_length": 128000,
          "pricing": null,
          "recommended_for": ["enrichment_method"]
        },
        {
          "model_id": "codellama:34b",
          "display_name": "Code Llama 34B",
          "context_length": 16000,
          "pricing": null,
          "recommended_for": ["cypher_generation"]
        }
      ]
    }
  ]
}
```

---

### 10.7 LLM Provider API Key Management

Manage API keys for different LLM providers.

#### 10.7.1 Save Provider API Key

**Endpoint**: `POST /api/user/llm-providers`

**Request**:
```json
{
  "provider": "anthropic",
  "api_key": "sk-ant-xxxxxxxxxxxx",
  "key_name": "Default",
  "base_url": null,
  "organization_id": null
}
```

**For Ollama (local)**:
```json
{
  "provider": "ollama",
  "api_key": null,
  "key_name": "Local Server",
  "base_url": "http://localhost:11434"
}
```

**Response** (201 Created):
```json
{
  "success": true,
  "provider": {
    "id": "config-uuid-1",
    "provider": "anthropic",
    "key_name": "Default",
    "key_preview": "sk-ant-...xxxx",
    "is_active": true,
    "is_default": false,
    "last_used_at": null,
    "total_requests": 0,
    "total_cost_usd": 0.0,
    "created_at": "2024-12-02T10:00:00Z"
  },
  "message": "Provider API key saved successfully"
}
```

#### 10.7.2 List User's Provider Configurations

**Endpoint**: `GET /api/user/llm-providers`

**Response** (200 OK):
```json
{
  "success": true,
  "providers": [
    {
      "id": "config-uuid-1",
      "provider": "openrouter",
      "key_name": "Default",
      "key_preview": "sk-or-v1-...xxxx",
      "is_active": true,
      "is_default": true,
      "last_used_at": "2024-12-02T15:30:00Z",
      "total_requests": 1234,
      "total_cost_usd": 45.67,
      "created_at": "2024-12-02T10:00:00Z"
    },
    {
      "id": "config-uuid-2",
      "provider": "anthropic",
      "key_name": "Direct Claude",
      "key_preview": "sk-ant-...xxxx",
      "is_active": true,
      "is_default": false,
      "last_used_at": "2024-12-02T14:00:00Z",
      "total_requests": 567,
      "total_cost_usd": 23.45,
      "created_at": "2024-12-02T09:00:00Z"
    },
    {
      "id": "config-uuid-3",
      "provider": "ollama",
      "key_name": "Local Server",
      "key_preview": null,
      "base_url": "http://localhost:11434",
      "is_active": true,
      "is_default": false,
      "last_used_at": "2024-12-02T12:00:00Z",
      "total_requests": 890,
      "total_cost_usd": 0.00,
      "created_at": "2024-12-01T10:00:00Z"
    }
  ]
}
```

#### 10.7.3 Update Provider Configuration

**Endpoint**: `PUT /api/user/llm-providers/{config_id}`

**Request**:
```json
{
  "is_default": true,
  "is_active": true
}
```

**Response** (200 OK):
```json
{
  "success": true,
  "provider": {
    "id": "config-uuid-1",
    "provider": "openrouter",
    "key_name": "Default",
    "key_preview": "sk-or-v1-...xxxx",
    "is_active": true,
    "is_default": true,
    "last_used_at": "2024-12-02T15:30:00Z",
    "total_requests": 1234,
    "total_cost_usd": 45.67,
    "created_at": "2024-12-02T10:00:00Z"
  },
  "message": "Provider configuration updated successfully"
}
```

#### 10.7.4 Delete Provider Configuration

**Endpoint**: `DELETE /api/user/llm-providers/{config_id}`

**Response** (200 OK):
```json
{
  "success": true,
  "message": "Provider configuration deleted successfully"
}
```

#### 10.7.5 Validate API Key (Without Saving)

**Endpoint**: `POST /api/user/llm-providers/validate`

**Description**: Validates an API key against the provider's API without saving it. Useful for testing keys before adding them.

**Request**:
```json
{
  "provider": "anthropic",
  "api_key": "sk-ant-api03-xxxxx"
}
```

**Response** (200 OK - Valid Key):
```json
{
  "success": true,
  "valid": true,
  "provider": "anthropic",
  "message": "API key is valid",
  "account_info": {
    "name": "User Account",
    "credits_remaining": 50.00,
    "rate_limit": "1000 requests/min"
  }
}
```

**Response** (200 OK - Invalid Key):
```json
{
  "success": true,
  "valid": false,
  "provider": "anthropic",
  "error": "Invalid API key: authentication failed"
}
```

**Response** (400 Bad Request):
```json
{
  "success": false,
  "error": {
    "code": "INVALID_PROVIDER",
    "message": "Unknown provider: invalid_provider"
  }
}
```

---

### 10.8 LLM Usage & Cost Tracking

#### 10.8.1 Get Project LLM Usage

**Endpoint**: `GET /api/projects/{project_id}/llm-usage`

**Query Parameters**:
- `start_date` (optional): Start of date range (ISO 8601)
- `end_date` (optional): End of date range (ISO 8601)
- `group_by` (optional): day, week, month, task_type, model

**Response** (200 OK):
```json
{
  "success": true,
  "usage": {
    "total_requests": 5678,
    "total_tokens": 12345678,
    "total_cost_usd": 45.67,
    "breakdown_by_task": [
      {
        "task_type": "enrichment_class",
        "requests": 1234,
        "tokens": 4567890,
        "cost_usd": 25.50
      },
      {
        "task_type": "enrichment_method",
        "requests": 3456,
        "tokens": 5678901,
        "cost_usd": 12.30
      },
      {
        "task_type": "cypher_generation",
        "requests": 988,
        "tokens": 1098887,
        "cost_usd": 7.87
      }
    ],
    "breakdown_by_model": [
      {
        "model_id": "anthropic/claude-3.5-sonnet",
        "requests": 1234,
        "tokens": 4567890,
        "cost_usd": 25.50,
        "avg_latency_ms": 1234
      },
      {
        "model_id": "openai/gpt-4o-mini",
        "requests": 4444,
        "tokens": 7777788,
        "cost_usd": 20.17,
        "avg_latency_ms": 456
      }
    ]
  },
  "period": {
    "start_date": "2024-12-01T00:00:00Z",
    "end_date": "2024-12-02T23:59:59Z"
  }
}
```

#### 10.8.2 Get User LLM Usage Summary

**Endpoint**: `GET /api/user/llm-usage`

**Response** (200 OK):
```json
{
  "success": true,
  "usage": {
    "current_month": {
      "total_requests": 12345,
      "total_cost_usd": 123.45
    },
    "all_time": {
      "total_requests": 56789,
      "total_cost_usd": 567.89
    },
    "by_project": [
      {
        "project_id": "proj-uuid-1",
        "project_name": "My E-commerce App",
        "requests": 5678,
        "cost_usd": 45.67
      }
    ]
  }
}
```

---

### 10.9 UI Mockup - Task Model Configuration

```
┌────────────────────────────────────────────────────────────────────┐
│  Project Settings > LLM Model Configuration                         │
├────────────────────────────────────────────────────────────────────┤
│                                                                    │
│  OpenRouter API Key                                                │
│  [sk-or-v1-•••••••••••••••xxxx        ]  [✓ Valid]  [Change]      │
│                                                                    │
│  ─────────────────────────────────────────────────────────────     │
│                                                                    │
│  Task-Specific Model Configuration                                 │
│                                                                    │
│  ┌──────────────────────────────────────────────────────────────┐ │
│  │  Class Enrichment                                            │ │
│  │  Model: [anthropic/claude-3.5-sonnet ▼]                      │ │
│  │  Fallback: [openai/gpt-4o-mini ▼]                            │ │
│  │  Temperature: [0.1    ] Max Tokens: [4096  ]                 │ │
│  │  Estimated cost: ~$0.02/class                                │ │
│  │  [Use Default] [Save]                                        │ │
│  └──────────────────────────────────────────────────────────────┘ │
│                                                                    │
│  ┌──────────────────────────────────────────────────────────────┐ │
│  │  Method Enrichment                                           │ │
│  │  Model: [openai/gpt-4o-mini ▼]                               │ │
│  │  Fallback: [google/gemini-2.0-flash ▼]                       │ │
│  │  Temperature: [0.1    ] Max Tokens: [2048  ]                 │ │
│  │  Estimated cost: ~$0.001/method                              │ │
│  │  [Use Default] [Save]                                        │ │
│  └──────────────────────────────────────────────────────────────┘ │
│                                                                    │
│  ┌──────────────────────────────────────────────────────────────┐ │
│  │  Cypher Query Generation                                     │ │
│  │  Model: [openai/gpt-4o ▼]                                    │ │
│  │  Fallback: [anthropic/claude-3.5-sonnet ▼]                   │ │
│  │  Temperature: [0.05   ] Max Tokens: [1024  ]                 │ │
│  │  [Use Default] [Save]                                        │ │
│  └──────────────────────────────────────────────────────────────┘ │
│                                                                    │
│  ─────────────────────────────────────────────────────────────     │
│                                                                    │
│  Cost Summary (This Month)                                         │
│  Total: $45.67 | Requests: 5,678 | Tokens: 12.3M                  │
│                                                                    │
│  [View Detailed Usage]                                             │
│                                                                    │
└────────────────────────────────────────────────────────────────────┘
```

---

## 11. UI COMPONENTS SPECIFICATION

### 11.1 Dashboard

```
┌──────────────────────────────────────────────────────────────────┐
│  Graph-Code                          [user@example.com ▼]        │
├──────────────────────────────────────────────────────────────────┤
│  [Dashboard] [Projects] [Documentation] [Settings]               │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  My Projects                               [+ New Project]       │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │ My E-commerce App                             [Ready] ●    │ │
│  │ E-commerce platform with payment integration               │ │
│  │                                                            │ │
│  │ 📊 1,234 files • 456 classes • 2,345 functions            │ │
│  │ 💰 $12.45 enrichment cost                                  │ │
│  │ 🕒 Indexed 2 hours ago                                     │ │
│  │                                                            │ │
│  │ [Query] [View Details] [Re-index] [⚙ Settings]           │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │ Mobile App Backend                      [Indexing...] ●    │ │
│  │ REST API for mobile app                                    │ │
│  │                                                            │ │
│  │ ⏳ Indexing in progress: 65% complete                     │ │
│  │ [████████████████░░░░░░░░]                                 │ │
│  │ Current stage: Enriching entities (3250/5000)             │ │
│  │                                                            │ │
│  │ [View Progress] [Cancel]                                   │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │ Legacy System                                 [Failed] ●   │ │
│  │ Old monolithic application                                 │ │
│  │                                                            │ │
│  │ ❌ Indexing failed: LLM API rate limit exceeded           │ │
│  │ Last attempt: 1 hour ago                                   │ │
│  │                                                            │ │
│  │ [Retry] [View Logs] [Delete]                              │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

### 10.2 Indexing Progress Page

```
┌──────────────────────────────────────────────────────────────────┐
│  ← Back to Dashboard                                             │
├──────────────────────────────────────────────────────────────────┤
│  Indexing: My E-commerce App                                     │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │             Indexing in Progress...                        │ │
│  │                                                            │ │
│  │  Current Stage: Enriching entities                         │ │
│  │  [████████████████████░░░░░░░░] 65%                       │ │
│  │                                                            │ │
│  │  Estimated time remaining: 2 minutes                       │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │ Progress Details                                           │ │
│  ├────────────────────────────────────────────────────────────┤ │
│  │                                                            │ │
│  │ ✓ Stage 1: Parsing                          [Completed]   │ │
│  │   Duration: 1 minute 25 seconds                           │ │
│  │   • Files scanned: 1,234 / 1,234                          │ │
│  │   • Classes found: 456                                     │ │
│  │   • Functions found: 2,345                                 │ │
│  │   • Methods found: 3,456                                   │ │
│  │   • Relationships created: 15,678                          │ │
│  │                                                            │ │
│  │ ⏳ Stage 2: Enriching                       [In Progress]  │ │
│  │   Duration: 3 minutes 10 seconds (so far)                 │ │
│  │   • Entities enriched: 3,250 / 5,000                      │ │
│  │   • Cost spent: $8.12 / ~$12.50                           │ │
│  │   • Cache hit rate: 85%                                    │ │
│  │   • Processing rate: 16.7 entities/sec                    │ │
│  │                                                            │ │
│  │ ⏱ Stage 3: Embedding                          [Pending]    │ │
│  │   Estimated duration: 30 seconds                          │ │
│  │                                                            │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │ Live Activity Log                                          │ │
│  ├────────────────────────────────────────────────────────────┤ │
│  │ 10:14:35 - Enriching class: PaymentService               │ │
│  │ 10:14:34 - Enriching class: UserService                   │ │
│  │ 10:14:33 - Enriching class: OrderService                  │ │
│  │ 10:14:32 - Batch enrichment complete (5 classes)          │ │
│  │ 10:14:28 - Calling LLM API (batch 650/1000)...           │ │
│  │ 10:14:25 - Cache hit for: InventoryManager                │ │
│  │                                                            │ │
│  │ [View Full Logs] [Download Logs]                          │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
│  [Cancel Indexing]                                               │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

### 10.3 Query Interface

```
┌──────────────────────────────────────────────────────────────────┐
│  My E-commerce App > Query                                       │
├──────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │ Find functions that process payment transactions...       │ │
│  │                                                       [🔍] │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
│  Filters: [All Languages ▼] [All Features ▼] [☑ Hybrid Search]  │
│                                                                  │
│  ┌────────────────────────────────────────────────────────────┐ │
│  │ Results (15 found in 45ms)                                 │ │
│  ├────────────────────────────────────────────────────────────┤ │
│  │                                                            │ │
│  │ 1. PaymentService.processPayment()            Score: 0.95  │ │
│  │    📁 src/main/java/.../PaymentService.java:45-78         │ │
│  │    🏷️ Feature: PAYMENT | Layer: Application               │ │
│  │    💼 Processes credit card payment via Stripe API         │ │
│  │                                                            │ │
│  │    public PaymentResult processPayment(PaymentRequest...) │ │
│  │                                                            │ │
│  │    [View Code] [Find Callers] [Find Callees]              │ │
│  │                                                            │ │
│  ├────────────────────────────────────────────────────────────┤ │
│  │                                                            │ │
│  │ 2. StripeAdapter.charge()                     Score: 0.89  │ │
│  │    📁 src/main/java/.../StripeAdapter.java:120-145        │ │
│  │    🏷️ Feature: PAYMENT | Layer: Infrastructure            │ │
│  │    💼 Calls Stripe API to charge credit card              │ │
│  │                                                            │ │
│  │    public StripeResponse charge(BigDecimal amount...)     │ │
│  │                                                            │ │
│  │    [View Code] [Find Callers] [Find Callees]              │ │
│  │                                                            │ │
│  └────────────────────────────────────────────────────────────┘ │
│                                                                  │
│  [1] 2 3 ... 8 [Next]                                           │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

## 11. SECURITY CONSIDERATIONS

### 11.1 Authentication Security

- **Password Requirements**: Min 8 chars, uppercase, lowercase, number, special char
- **Password Hashing**: Argon2id with 64MB memory, 3 iterations
- **JWT Secret**: 256-bit random key, rotated every 90 days
- **Token Expiration**: 24 hours (access token), 7 days (refresh token)
- **Account Lockout**: 5 failed attempts → 30 minute lockout

### 11.2 Upload Security

- **File Type Validation**: Whitelist only (.zip, .tar.gz)
- **Malware Scanning**: ClamAV integration (optional)
- **Path Traversal Prevention**: Validate all file paths
- **Size Limits**: 1GB max per upload
- **Executable Detection**: Block .exe, .dll, .so files

### 11.3 API Security

- **Rate Limiting**: 100 requests/minute per user
- **CORS**: Configured allowed origins
- **SQL Injection**: Parameterized queries only
- **XSS Prevention**: Input sanitization, CSP headers
- **CSRF Protection**: CSRF tokens for state-changing operations

---

## 12. PERFORMANCE TARGETS

| Operation | Target | Current (Python) |
|-----------|--------|------------------|
| **User Registration** | <500ms | N/A |
| **Login** | <200ms | N/A |
| **Project Creation** | <300ms | N/A |
| **ZIP Upload (100MB)** | <30s | N/A |
| **Git Clone (1000 files)** | <60s | N/A |
| **AST Parsing (10K files)** | <60s | 5-10 min |
| **Enrichment (5K entities)** | <300s | N/A |
| **Embedding (5K entities, GPU)** | <10s | 30-60s |
| **Hybrid Search** | <50ms | 40-150ms |
| **WebSocket Latency** | <100ms | N/A |

---

## APPENDIX A: Sample User Journey

```
Time    User Action                          System Response
-----   ----------------------------------   ------------------------------------
00:00   Opens app, clicks "Sign Up"          → Registration form displayed
00:30   Fills form, submits                  → Account created, JWT token issued
00:35   Redirected to dashboard              → Dashboard with "New Project" button
00:40   Clicks "New Project"                 → Creation wizard displayed
00:45   Enters project name                  → Project created in MySQL
00:50   Clicks "Configure" (optional)        → Configuration wizard displayed
05:00   Fills System Overview                → Config saved
08:00   Fills Feature Mapping                → Mapping saved
10:00   Clicks "Upload Source"               → Upload interface displayed
10:30   Drags ZIP file                       → File validated
10:35   Clicks "Upload & Index"              → Upload starts
11:05   Upload complete                      → Confirmation modal shown
11:10   Clicks "Start Indexing"              → Indexing job created & queued
11:15   Redirected to progress page          → WebSocket connected, progress UI
11:20   Stage 1: Parsing starts              → Progress updates every 5s
12:40   Stage 1: Parsing complete            → 1,234 files parsed
12:45   Stage 2: Enrichment starts           → LLM API calls begin
15:30   Stage 2: Enrichment complete         → 5,000 entities enriched ($12.45)
15:35   Stage 3: Embedding starts            → ONNX model generates vectors
15:45   Stage 3: Embedding complete          → 5,000 embeddings created
15:50   Indexing complete                    → Success modal shown
16:00   Clicks "Start Querying"              → Query interface displayed
16:10   Types query, clicks Search           → Results returned in 45ms
16:15   Views code, explores relationships   → User satisfied 😊
```

---

**END OF SPECIFICATION**
