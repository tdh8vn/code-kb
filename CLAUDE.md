# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

---

## 🎯 QUICK START FOR AI AGENT

### Before Starting Any Task

1. **Check BACKLOG.md** - Find current task status and pick next available task
2. **Check Dependencies** - Ensure all dependent tasks are completed (✅)
3. **Read Related Spec** - Each task maps to a spec in `docs/specifications/`
4. **Reference Python Code** - Logic patterns are in `refer_python_source/`

### Task Workflow

```
1. Pick task from BACKLOG.md (Priority: 🔴 > 🟡 > 🟢)
2. Update task status to 🔄 In Progress
3. Read related specification document
4. Check refer_python_source/ for reference implementation
5. Implement with tests
6. Run tests to verify
7. Git: Commit & Push (see Git Flow below)
8. Update task status to ✅ Completed in BACKLOG.md
```

### Git Flow (Per Task)

```bash
# 1. Before starting a new task - ensure you're on main and up-to-date
git checkout main
git pull origin main

# 2. Create feature branch for the task
git checkout -b feature/<task-id>-<short-description>
# Example: git checkout -b feature/P1-001-setup-rust-backend

# 3. Work on the task, commit frequently
git add .
git commit -m "<task-id>: <descriptive message>"
# Example: git commit -m "P1-001: Setup Actix-web project structure"

# 4. When task is complete, push branch
git push origin feature/<task-id>-<short-description>

# 5. Merge to main (solo dev - direct merge, no PR needed)
git checkout main
git merge feature/<task-id>-<short-description>
git push origin main

# 6. Clean up feature branch (optional)
git branch -d feature/<task-id>-<short-description>
git push origin --delete feature/<task-id>-<short-description>
```

### Commit Message Convention

```
<task-id>: <type>: <short description>

Types:
- feat: New feature
- fix: Bug fix
- refactor: Code refactoring
- test: Adding tests
- docs: Documentation
- chore: Maintenance tasks

Examples:
- P1-001: feat: Setup Actix-web project with basic structure
- P2-009: feat: Implement DefinitionProcessor for functions and classes
- P8-001: test: Add unit tests for parser module
- P1-006: fix: Correct MySQL schema foreign key constraint
```

### Current Project Status

📋 **See [BACKLOG.md](BACKLOG.md) for full task list and progress tracking**

| Phase | Status |
|-------|--------|
| Phase 1: Foundation & Infrastructure | 🔴 Not Started |
| Phase 2: Parser & Indexing Engine | 🔴 Not Started |
| Phase 3: Project Management & Upload | 🔴 Not Started |
| Phase 4: Embedding & Vector Search | 🔴 Not Started |
| Phase 5: LLM Integration & Enrichment | 🔴 Not Started |
| Phase 6: Query & Search APIs | 🔴 Not Started |
| Phase 7: Frontend Development | 🔴 Not Started |
| Phase 8: Testing & Optimization | 🔴 Not Started |

### Critical Requirements (from REQ docs)

| REQ | Target | Related Tasks |
|-----|--------|---------------|
| REQ-1: Parallel AST Parsing | <60s for 10K files | P2-015, P2-016 |
| REQ-4: Smart Real-Time Updates | <500ms updates | P2-020, P2-021 |
| REQ-5: Batched Embedding | <2s for 1K funcs | P4-003 |
| REQ-12: FalkorDB Vector Integration | Single DB | P4-006, P4-007 |

---

## Project Overview

Graph-Code is a multi-language code analysis system that builds knowledge graphs from codebases using Tree-sitter parsers. It provides natural language querying, code editing, and semantic search capabilities through a web application with user management, project management, and source code indexing features.

**Current Architecture**:
- **Backend**: Rust (high-performance parsing, graph operations, API)
- **Frontend**: React (web UI for user interaction)
- **Graph & Vector Database**: FalkorDB (unified graph + vector storage)
- **Relational Database**: MySQL (user management, projects, metadata)
- **Reference Implementation**: Python code in `refer_python_source/` (legacy reference for logic)

## Development Commands

### Setup and Installation

```bash
# Backend (Rust)
cd backend
cargo build --release

# Frontend (React)
cd frontend
npm install
npm run build

# Start databases with Docker
docker-compose up -d

# Run migrations
cd backend
diesel migration run
```

### Testing

```bash
# Rust backend tests
cd backend
cargo test
cargo test --release  # optimized tests

# Frontend tests
cd frontend
npm test
npm run test:coverage

# Integration tests
cargo test --test integration_tests
```

### Running the Application

```bash
# Start all services (development)
docker-compose up -d  # databases
cd backend && cargo run --release  # API server
cd frontend && npm start  # dev server

# Production build
docker-compose -f docker-compose.prod.yml up -d
```

### Database Management

```bash
# Start FalkorDB (graph + vector) and MySQL
docker-compose up -d falkordb mysql

# Access FalkorDB CLI
docker exec -it falkordb redis-cli

# Access MySQL
docker exec -it graphcode_mysql mysql -u graphcode_user -p'graphcode_pass' graphcode

# Alternative MySQL access commands
docker exec -it graphcode_mysql mysql -u root -p'graphcode_pass' graphcode
docker exec -it graphcode_mysql mysql -u graphcode_user -p'graphcode_pass' -e "SHOW TABLES;" graphcode

# Database migrations
cd backend
diesel migration run
diesel migration revert
```

### Reference Python Implementation

```bash
# The Python reference implementation is in refer_python_source/
# Use it to understand logic, algorithms, and patterns
cd refer_python_source
uv run pytest  # run reference tests
```

## Architecture

### System Overview

```
┌─────────────────────────────────────────────────────────────┐
│                      React Frontend                          │
│  (User Registration, Login, Project Management, Queries)    │
└────────────────────┬────────────────────────────────────────┘
                     │ REST API / WebSocket
┌────────────────────┴────────────────────────────────────────┐
│                    Rust Backend (Actix-web)                  │
├─────────────────────────────────────────────────────────────┤
│  • Authentication & Authorization (JWT)                      │
│  • User Management API                                       │
│  • Project Management API                                    │
│  • Source Upload & Indexing API                              │
│  • Code Analysis Engine (Tree-sitter)                        │
│  • Query Processing & RAG Orchestration                      │
└───────┬─────────────────────────────┬───────────────────────┘
        │                             │
        ▼                             ▼
┌───────────────┐          ┌──────────────────────┐
│     MySQL     │          │      FalkorDB        │
│               │          │                      │
│ • Users       │          │ • Code Graph         │
│ • Projects    │          │ • Embeddings         │
│ • Settings    │          │ • Relationships      │
│ • Metadata    │          │ • Vector Search      │
└───────────────┘          └──────────────────────┘
```

### Core Components

**1. Backend (Rust) - `backend/src/`**

**Authentication & User Management** (`backend/src/auth/`, `backend/src/models/user.rs`)
- User registration with email/password
- JWT-based authentication
- Session management
- Role-based access control (RBAC)
- Password hashing (bcrypt/argon2)

**Project Management** (`backend/src/api/projects.rs`, `backend/src/services/project_service.rs`)
- Create/update/delete projects
- Project settings and configuration
- System overview configuration per project
- Multi-tenant project isolation

**Source Upload & Storage** (`backend/src/api/upload.rs`, `backend/src/services/storage_service.rs`)
- File upload handling (multipart/form-data)
- ZIP/tar.gz extraction
- Git repository cloning
- Storage management (local/S3)
- File validation and sanitization

**Parser System** (`backend/src/parsers/`)
- **ProcessorFactory**: Dependency injection for processor instances
- **DefinitionProcessor**: Extracts functions, classes, methods from AST
- **CallProcessor**: Resolves function call relationships
- **ImportProcessor**: Handles imports and module resolution
- **StructureProcessor**: Manages project structure
- **TypeInferenceEngine**: Cross-language type inference
- Tree-sitter integration with multi-language support
- Reference: `refer_python_source/codebase_rag/parsers/`

**Graph Indexing Engine** (`backend/src/indexing/`)
- **GraphUpdater**: Orchestrates parsing and ingestion
  - Maintains `FunctionRegistryTrie` for O(k) lookups
  - Caches AST nodes
  - Coordinates processors
- **FalkorDBIngestor**: Batched write operations to FalkorDB
  - Buffers nodes and relationships
  - Configurable batch sizes
  - Transaction management
- **RealtimeUpdater**: File system monitoring for live updates
- Reference: `refer_python_source/codebase_rag/graph_updater.py`

**AI/RAG Layer** (`backend/src/ai/`)
- **CypherGenerator**: Natural language → Cypher queries
- **RAGOrchestrator**: Main agent with tool access
- **EmbeddingService**: Vector generation (ONNX-based)
- **LLMProvider**: Abstraction for Google/OpenAI/Ollama
- Reference: `refer_python_source/codebase_rag/services/llm.py`

**Query & Search APIs** (`backend/src/api/query.rs`)
- Natural language code queries
- Semantic search
- Graph traversal queries
- Code retrieval by qualified name
- Hybrid search (graph + vector)

**2. Frontend (React) - `frontend/src/`**

**Pages & Routes**
- `/register` - User registration
- `/login` - Authentication
- `/dashboard` - Project overview
- `/projects/:id` - Project details
- `/projects/:id/upload` - Source upload
- `/projects/:id/config` - System overview configuration
- `/projects/:id/query` - Code query interface
- `/projects/:id/search` - Semantic search

**Components**
- `AuthForm` - Login/registration forms
- `ProjectList` - Project management
- `FileUploader` - Drag-and-drop source upload
- `SystemOverviewConfig` - Project configuration
- `QueryInterface` - Natural language query UI
- `CodeViewer` - Syntax-highlighted code display
- `GraphVisualizer` - Interactive graph visualization

**State Management**
- React Context/Redux for global state
- React Query for API data fetching
- WebSocket for real-time indexing progress

**3. Database Layer**

**MySQL Schema** (`backend/migrations/`)
```sql
users (id, email, password_hash, created_at, updated_at)
projects (id, user_id, name, description, repo_path, status, created_at)
project_configs (project_id, system_overview, tech_stack, domains)
indexing_jobs (id, project_id, status, progress, started_at, completed_at)
api_keys (id, user_id, key_hash, name, last_used_at)
```

**FalkorDB Graph Schema** (per-project graphs)
- **Nodes**: Project, Package, Module, Class, Function, Method, Folder, File, ExternalPackage
- **Relationships**: CONTAINS_PACKAGE, CONTAINS_FOLDER, CONTAINS_FILE, CONTAINS_MODULE, DEFINES, DEFINES_METHOD, DEPENDS_ON_EXTERNAL, CALLS
- **Vector Indexes**: Function embeddings, Class embeddings, Module embeddings
- See: [DATABASE_SCHEMA_SPEC.md](docs/specifications/DATABASE_SCHEMA_SPEC.md)

**4. Reference Python Implementation** (`refer_python_source/`)

The Python codebase serves as a reference for implementing core logic:
- Parser patterns and algorithms
- Graph construction strategies
- Type inference techniques
- Call resolution logic
- Embedding generation
- Query processing patterns

Key reference files:
- `refer_python_source/codebase_rag/parsers/*` - Parser implementations
- `refer_python_source/codebase_rag/graph_updater.py` - Graph construction
- `refer_python_source/codebase_rag/services/llm.py` - AI integration
- `refer_python_source/codebase_rag/tools/*` - Tool implementations

### Data Flow

**1. User Registration & Authentication**
```
User → Frontend → POST /api/auth/register → Backend
  → Validate input → Hash password → Insert to MySQL
  → Return JWT token → Frontend stores token
```

**2. Project Creation & Source Upload**
```
User → Frontend → POST /api/projects → Backend
  → Create project in MySQL → Return project_id
  → Upload source (ZIP/Git URL) → POST /api/projects/{id}/upload
  → Extract/clone to storage → Trigger indexing job
```

**3. Code Indexing Pipeline**
```
IndexingJob → GraphUpdater → ProcessorFactory → Processors
  → Parse with Tree-sitter → Extract entities
  → FalkorDBIngestor → Batch write to FalkorDB
  → Update job status in MySQL → Notify frontend via WebSocket
```

**4. System Overview Configuration**
```
User → Frontend → PUT /api/projects/{id}/config → Backend
  → Update project_configs in MySQL
  → Re-enrich graph with system context (LLM-based)
  → Update FalkorDB node properties
```

**5. Natural Language Query**
```
User query → Frontend → POST /api/query → Backend
  → CypherGenerator (LLM) → Generate Cypher
  → Execute on FalkorDB → Retrieve graph results
  → RAGOrchestrator → Format response → Return to Frontend
```

**6. Semantic Search**
```
Search intent → Frontend → POST /api/search → Backend
  → Generate query embedding (ONNX)
  → Vector search in FalkorDB
  → Hybrid ranking (graph + vector scores)
  → Return ranked results → Frontend displays
```

**7. Real-time Updates**
```
File change → RealtimeUpdater → remove_file_from_state()
  → Re-parse file → Update FalkorDB
  → Recalculate CALLS relationships
  → Emit WebSocket event → Frontend updates UI
```

### Language Configuration

Language support is defined in Rust configuration (`backend/src/language_config.rs`):
- Language definitions with file extensions and AST node types
- FQN (Fully Qualified Name) resolution strategies per language
- Tree-sitter grammar bindings
- Reference: `refer_python_source/codebase_rag/language_config.py`

Supported languages:
- Python, JavaScript, TypeScript, Java, C++, C, Go, Rust, PHP, Ruby, Swift, Kotlin, C#

To add a language:
```bash
cd backend
cargo run -- add-language --name <language> --grammar <tree-sitter-grammar-path>
```

### API Endpoints

**Authentication**
- `POST /api/auth/register` - User registration
- `POST /api/auth/login` - User login
- `POST /api/auth/refresh` - Refresh JWT token
- `POST /api/auth/logout` - User logout

**Projects**
- `GET /api/projects` - List user's projects
- `POST /api/projects` - Create new project
- `GET /api/projects/{id}` - Get project details
- `PUT /api/projects/{id}` - Update project
- `DELETE /api/projects/{id}` - Delete project
- `GET /api/projects/{id}/status` - Get indexing status

**Source Upload**
- `POST /api/projects/{id}/upload` - Upload source code (ZIP/tar.gz)
- `POST /api/projects/{id}/upload/git` - Clone from Git repository
- `GET /api/projects/{id}/files` - List project files

**Configuration**
- `GET /api/projects/{id}/config` - Get project configuration
- `PUT /api/projects/{id}/config` - Update system overview configuration
- `POST /api/projects/{id}/reindex` - Trigger re-indexing

**Query & Search**
- `POST /api/projects/{id}/query` - Natural language query
- `POST /api/projects/{id}/search` - Semantic search
- `GET /api/projects/{id}/code/{qualified_name}` - Get code by FQN
- `POST /api/projects/{id}/graph/traverse` - Graph traversal query

**WebSocket**
- `WS /ws/projects/{id}/indexing` - Real-time indexing progress

### Graph Schema

**Node Types**: Project, Package, Module, Class, Function, Method, Folder, File, ExternalPackage

**Relationships**: CONTAINS_PACKAGE, CONTAINS_FOLDER, CONTAINS_FILE, CONTAINS_MODULE, DEFINES, DEFINES_METHOD, DEPENDS_ON_EXTERNAL, CALLS

**Node Properties** (enriched via LLM):
- **Function**: description, parameters, return_type, complexity, error_scenarios, test_cases
- **Class**: feature, layer, role, patterns, code_smells, cohesion_score
- **Module**: business_capability, module_role, dependencies

**Vector Properties**:
- `embedding` - 768-dimensional vector (UniXcoder/CodeBERT)
- Indexed in FalkorDB for similarity search

Critical invariant: `CALLS` relationships must be recalculated across entire codebase when any file changes.

## Configuration

Environment variables in `.env` (see `.env.example`):

**Backend Configuration**
```env
# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=8080
RUST_LOG=info

# MySQL Database
MYSQL_HOST=localhost
MYSQL_PORT=3306
MYSQL_DATABASE=graphcode
MYSQL_USER=graphcode_user
MYSQL_PASSWORD=graphcode_pass

# FalkorDB (Graph + Vector)
FALKORDB_HOST=localhost
FALKORDB_PORT=6379
FALKORDB_BATCH_SIZE=1000

# JWT Authentication
JWT_SECRET=your_jwt_secret_key
JWT_EXPIRATION=86400  # 24 hours

# Storage
STORAGE_PATH=/var/graphcode/storage
MAX_UPLOAD_SIZE=1073741824  # 1GB

# LLM Providers
ORCHESTRATOR_PROVIDER=google
ORCHESTRATOR_MODEL=gemini-2.0-flash
ORCHESTRATOR_API_KEY=your_key

CYPHER_PROVIDER=google
CYPHER_MODEL=gemini-2.0-flash
CYPHER_API_KEY=your_key

# Embedding Model (ONNX)
EMBEDDING_MODEL_PATH=./models/unixcoder-base.onnx
EMBEDDING_DIMENSION=768

# Redis Cache (optional, for enrichment caching)
REDIS_HOST=localhost
REDIS_PORT=6379
```

**Frontend Configuration** (`frontend/.env`)
```env
REACT_APP_API_URL=http://localhost:8080/api
REACT_APP_WS_URL=ws://localhost:8080/ws
```

## Key Design Patterns

1. **Multi-Tenant Architecture**: Each user has isolated projects with separate FalkorDB graphs. User/project metadata in MySQL, code graphs in FalkorDB.

2. **Processor Factory Pattern**: All processors receive dependencies via constructor injection, enabling clean testing and flexibility. (Reference: `refer_python_source/codebase_rag/parsers/factory.py`)

3. **Trie-based Function Registry**: O(k) lookup for qualified names (k = name parts), critical for cross-file call resolution performance.

4. **Batched Graph Writes**: Nodes and relationships buffer in memory, flush in configurable batches to minimize database round trips.

5. **Language-Agnostic Parsing**: Unified graph schema across all languages; language-specific logic isolated in separate modules.

6. **AST Caching**: Parsed ASTs cached to avoid redundant parsing during call resolution phase.

7. **JWT-based Authentication**: Stateless authentication with token refresh mechanism for scalable user sessions.

8. **Event-Driven Indexing**: WebSocket-based real-time progress updates for long-running indexing jobs.

9. **Hybrid Search**: Combines graph traversal (structural) with vector similarity (semantic) for comprehensive code search.

10. **LLM-based Enrichment**: Batch LLM requests to enrich code entities with semantic metadata (see [DATA_ENRICHMENT_SPEC.md](docs/specifications/DATA_ENRICHMENT_SPEC.md)).

## Implementation Workflow

### Phase 1: Core Infrastructure (Weeks 1-2)
1. Setup Rust backend project structure with Actix-web
2. Setup React frontend with TypeScript
3. Docker compose for FalkorDB + MySQL
4. Database schemas and migrations
5. Authentication system (JWT)
6. Basic API endpoints (auth, projects, upload)

### Phase 2: Parser & Indexing (Weeks 3-5)
1. Port Tree-sitter integration from Python reference
2. Implement ProcessorFactory and processors
3. Port FunctionRegistryTrie
4. Implement FalkorDBIngestor with batch writes
5. File upload handling and storage
6. Indexing job queue and progress tracking

### Phase 3: Query & Search (Weeks 6-7)
1. LLM integration (Cypher generation)
2. Natural language query API
3. Embedding generation with ONNX
4. Vector search implementation
5. Hybrid search ranking

### Phase 4: Frontend & Features (Weeks 8-10)
1. React components (auth, projects, upload)
2. Query interface and code viewer
3. Graph visualization
4. System overview configuration UI
5. Real-time progress updates via WebSocket

### Phase 5: Enrichment & Optimization (Weeks 11-12)
1. LLM-based data enrichment pipeline
2. Redis caching for enrichment results
3. Performance optimization
4. Testing and bug fixes

## Testing Guidelines

**Backend (Rust)**
- Unit tests: `cargo test`
- Integration tests: `cargo test --test integration_tests`
- Test fixtures in `backend/tests/fixtures/`
- Use `cargo-tarpaulin` for coverage: `cargo tarpaulin --out Html`

**Frontend (React)**
- Unit tests: `npm test`
- Component tests: React Testing Library
- E2E tests: Cypress (`npm run cypress:open`)
- Coverage: `npm run test:coverage`

**Reference Python Tests**
- Tests in `refer_python_source/codebase_rag/tests/`
- Use as reference for porting test logic to Rust
- Language-specific tests follow pattern `test_{language}_*.py`

## Common Pitfalls & Best Practices

1. **Function Registry Staleness**: When updating parsing logic, ensure `FunctionRegistryTrie` is updated via `remove_file_from_state()` before re-parsing.

2. **Island Problem**: Function call relationships can become orphaned if only the changed file is re-processed. Always recalculate all `CALLS` relationships on file changes.

3. **Batch Size Tuning**: Large codebases may hit memory limits. Configure `FALKORDB_BATCH_SIZE` in `.env`.

4. **JWT Token Expiration**: Frontend must handle token refresh before expiration to avoid disrupting user sessions.

5. **WebSocket Reconnection**: Implement exponential backoff for WebSocket reconnection on network failures.

6. **File Upload Security**: Validate file types, scan for malicious content, enforce size limits, sanitize filenames.

7. **Graph Isolation**: Ensure project graphs are properly isolated using FalkorDB graph namespacing (graph name: `project_{project_id}`).

8. **LLM Rate Limiting**: Implement request throttling and retry logic for LLM API calls to avoid rate limit errors.

9. **Tree-sitter Grammar Compatibility**: Ensure Tree-sitter grammar versions match the library version.

10. **Database Migrations**: Always test migrations on a backup before running in production. Use transactions for rollback safety.

---

## Architecture Specifications

Detailed technical specifications for system architecture and implementation:

### 📋 Implementation Guides (START HERE)

**⭐ User Journey & API:**
- **[USER_WORKFLOW_AND_API_SPEC.md](docs/specifications/USER_WORKFLOW_AND_API_SPEC.md)** - **COMPLETE USER FLOW**
  - Full user journey: Registration → Login → Project Creation → Configuration → Upload → Indexing → Query
  - All API endpoints with complete request/response schemas (50+ endpoints)
  - WebSocket protocol with 10+ event types for real-time updates
  - State machines: Project status (7 states), Indexing job status (8 stages)
  - UI mockups for all pages (Dashboard, Config Wizard, Upload, Indexing Progress, Query)
  - Error handling with 30+ error codes and recovery strategies
  - Security considerations (JWT, validation, rate limiting)
  - Performance targets for all operations

**⭐ Frontend Architecture:**
- **[FRONTEND_ARCHITECTURE_SPEC.md](docs/specifications/FRONTEND_ARCHITECTURE_SPEC.md)** - **REACT IMPLEMENTATION**
  - Complete React 18 + TypeScript architecture
  - Project structure with 100+ components
  - State management: Zustand (global state) + TanStack Query (server state)
  - Routing with React Router 6 (10+ routes)
  - API client with Axios (authentication interceptors, error handling)
  - WebSocket manager with auto-reconnection
  - Styling with Tailwind CSS + Radix UI
  - Performance optimization (code splitting, memoization, virtual scrolling)
  - Testing strategy: Unit tests (Vitest), Integration tests, E2E tests (Cypress)

**⭐ Backend Architecture:**
- **[BACKEND_ARCHITECTURE_SPEC.md](docs/specifications/BACKEND_ARCHITECTURE_SPEC.md)** - **RUST IMPLEMENTATION**
  - Complete Rust + Actix-web architecture
  - Layer architecture: API → Service → Data Access
  - Authentication middleware (JWT with token refresh)
  - Service layer patterns with dependency injection
  - Repository pattern for database access
  - Background job processing with Redis queue
  - Caching strategy: L1 (in-memory) → L2 (Redis) → L3 (Database)
  - Security: Argon2 password hashing, input validation, rate limiting
  - FalkorDB client with batched writes

### 🎯 Core System Specifications

**Requirements & Roadmap:**
- **[REFACTOR_REQUIREMENTS_SUMMARY.md](docs/specifications/REFACTOR_REQUIREMENTS_SUMMARY.md)** - **PRIMARY REFERENCE**
  - 13 critical/high/medium priority requirements (REQ-1 to REQ-13)
  - Performance targets: 5-10x parsing, 30-60x embedding, <500ms updates
  - Architecture decisions: FalkorDB, Rust, ONNX, React
  - Complete implementation roadmap and acceptance criteria
  - All dependencies and risk mitigation strategies

**Database & Schema:**
- **[DATABASE_SCHEMA_SPEC.md](docs/specifications/DATABASE_SCHEMA_SPEC.md)**
  - MySQL schema: users, projects, project_configs, indexing_jobs, api_keys
  - FalkorDB graph schema: 15 node types, 10+ relationship types
  - Node properties (enriched): 30+ fields per Class, 35+ fields per Method
  - Vector indexing strategy (HNSW, 768-dim embeddings)
  - Multi-tenant isolation: graph-per-tenant pattern
  - Query optimization patterns and common queries

**Parsing & Analysis:**
- **[STATIC_ANALYSIS_SPECIFICATION.md](docs/specifications/STATIC_ANALYSIS_SPECIFICATION.md)**
  - AST processing pipeline implementation
  - Multi-phase call resolution algorithm
  - Type inference engine design
  - Language-specific handling patterns
  - Caching strategies

- **[AST_PARSING_AND_EMBEDDING_SPEC.md](docs/specifications/AST_PARSING_AND_EMBEDDING_SPEC.md)** - **3-step pipeline**
  - Step 1: AST Parsing - Tree-sitter parallel processing (5-10x faster)
  - Step 2: Data Enrichment - LLM-based metadata extraction (30+ fields)
  - Step 3: Semantic Embedding - Vector generation with ONNX (30-60x faster)
  - Rust implementation patterns with Rayon parallelism
  - FalkorDB native vector integration (replaces Qdrant)
  - Real-time update strategies (<500ms updates)

- **[SPECIAL_METHOD_CALLS_ANALYSIS.md](docs/specifications/SPECIAL_METHOD_CALLS_ANALYSIS.md)**
  - Constructor chaining (`new Class().method()`)
  - Method references (Java 8+)
  - Lambda expressions and callbacks
  - Generic types and templates
  - Language coverage matrix

**Data Enrichment:**
- **[DATA_ENRICHMENT_SPEC.md](docs/specifications/DATA_ENRICHMENT_SPEC.md)** - **LLM enrichment pipeline**
  - System overview extraction (architecture, tech stack, domains, critical components)
  - Class enrichment (30+ fields): feature_code, business_purpose, layer, architectural_role, design_patterns, code_smells, complexity_level, security_concerns
  - Method enrichment (35+ fields): business_purpose, logic_steps (step-by-step), error_scenarios, time_complexity, space_complexity, test_scenarios, input_validation
  - Module enrichment: business_capabilities, module_role, cohesion_level
  - Redis caching for cost optimization (<$100 per 100K LOC, 90% cache hit rate)
  - Batched LLM requests (5 entities per call) for efficiency
  - 3-5x semantic search quality improvement

**Multi-Tenancy:**
- **[MULTI_TENANT_ARCHITECTURE_SPEC.md](docs/specifications/MULTI_TENANT_ARCHITECTURE_SPEC.md)**
  - User authentication and authorization (JWT with 24h expiration)
  - Project isolation with FalkorDB graph-per-tenant (graph_{project_id})
  - Resource quotas and rate limiting (100 requests/min per user)
  - Monitoring and observability

### 📚 Analysis Documents (Reference)

- **[AST_ISSUES_ANALYSIS.md](docs/specifications/AST_ISSUES_ANALYSIS.md)** - Known AST processing issues and solutions
- **[EDGE_PROCESSING_ANALYSIS.md](docs/specifications/EDGE_PROCESSING_ANALYSIS.md)** - Edge case handling strategies

---

## 📋 Task Management (BACKLOG)

**📄 Full Backlog: [BACKLOG.md](BACKLOG.md)**

### How to Use BACKLOG.md

1. **Find Next Task**: Look for ⬜ (Not Started) tasks with highest priority (🔴 > 🟡 > 🟢)
2. **Check Dependencies**: Ensure all tasks in "Dependencies" column are ✅
3. **Update Status**: Change ⬜ → 🔄 when starting, 🔄 → ✅ when done
4. **Log Issues**: Add discovered bugs to "ISSUES & BUGS" section
5. **Add Enhancements**: Future ideas go to "ENHANCEMENTS" section

### Status Legend

| Symbol | Meaning |
|--------|---------|
| ⬜ | Not Started |
| 🔄 | In Progress |
| ✅ | Completed |
| ⏸️ | Blocked |
| ❌ | Cancelled |

### Priority Legend

| Symbol | Meaning |
|--------|---------|
| 🔴 CRITICAL | Must have for MVP |
| 🟡 HIGH | Important for complete experience |
| 🟢 MEDIUM | Nice to have |

### Recommended Task Order

```
Phase 1 (Foundation) → Must complete first
  ↓
Phase 2 (Parser) → Core engine, reference Python code
  ↓
Phase 3 (Project Management) → User-facing features
  ↓
Phase 4-5 (AI/ML) → Embedding & LLM integration
  ↓
Phase 6-7 (API & Frontend) → Complete user experience
  ↓
Phase 8 (Testing) → Polish and optimize
```

---

## Complete User Journey

For detailed understanding of how users interact with the system, see [USER_WORKFLOW_AND_API_SPEC.md](docs/specifications/USER_WORKFLOW_AND_API_SPEC.md):

**Timeline: Registration to Query (5-15 minutes)**

```
00:00  User Registration & Login
00:35  → Dashboard with "New Project" button
00:45  → Create Project (name, description)
00:50  → Configuration Wizard (optional)
       ├─ System Overview (architecture, tech stack, business domains)
       ├─ Feature Mapping (map packages to business features)
       └─ Upload Source (ZIP/Git/Local path)
10:00  → Upload Source Code (ZIP extraction or Git clone)
11:00  → Trigger Indexing (with enrichment & embedding options)
11:15  → Real-time Progress Tracking via WebSocket
       ├─ Stage 1: AST Parsing (1-2 min for 10K files)
       ├─ Stage 2: LLM Enrichment (2-5 min for 5K entities, ~$12)
       └─ Stage 3: Embedding Generation (5-30 sec on GPU)
15:00  → Indexing Complete (1,234 files, 6,257 enriched entities)
16:00  → Query Interface Ready
       ├─ Natural language: "Find payment processing functions"
       ├─ Semantic search: "stripe integration"
       └─ Results in <50ms with enriched metadata
```

**Key Features**:
- ✅ Multi-tenant with complete data isolation (graph-per-tenant)
- ✅ Real-time progress updates via WebSocket (10+ event types)
- ✅ LLM-based enrichment (30+ fields per entity, <$100 per 100K LOC)
- ✅ Semantic search with vector embeddings (768-dim, ONNX inference)
- ✅ Hybrid search (70% semantic + 30% keyword matching)
- ✅ Background job processing (parsing, enrichment, embedding)
- ✅ Configurable system overview & feature mapping

---

## Project Structure (To Be Created)

```
code-graph-rag/
├── backend/                    # Rust backend
│   ├── src/
│   │   ├── main.rs            # Entry point
│   │   ├── api/               # REST API endpoints
│   │   │   ├── auth.rs        # Authentication endpoints
│   │   │   ├── projects.rs    # Project management
│   │   │   ├── upload.rs      # File upload
│   │   │   ├── query.rs       # Query & search
│   │   │   └── mod.rs
│   │   ├── models/            # Database models
│   │   │   ├── user.rs
│   │   │   ├── project.rs
│   │   │   └── mod.rs
│   │   ├── services/          # Business logic
│   │   │   ├── auth_service.rs
│   │   │   ├── project_service.rs
│   │   │   ├── storage_service.rs
│   │   │   └── mod.rs
│   │   ├── parsers/           # Code parsing
│   │   │   ├── factory.rs
│   │   │   ├── definition_processor.rs
│   │   │   ├── call_processor.rs
│   │   │   ├── import_processor.rs
│   │   │   └── mod.rs
│   │   ├── indexing/          # Graph indexing
│   │   │   ├── graph_updater.rs
│   │   │   ├── falkordb_ingestor.rs
│   │   │   ├── function_registry.rs
│   │   │   └── mod.rs
│   │   ├── ai/                # AI/LLM integration
│   │   │   ├── cypher_generator.rs
│   │   │   ├── rag_orchestrator.rs
│   │   │   ├── embedding_service.rs
│   │   │   └── mod.rs
│   │   ├── db/                # Database connections
│   │   │   ├── mysql.rs
│   │   │   ├── falkordb.rs
│   │   │   ├── redis.rs
│   │   │   └── mod.rs
│   │   └── utils/             # Utilities
│   ├── tests/
│   ├── migrations/            # Diesel migrations
│   └── Cargo.toml
├── frontend/                   # React frontend
│   ├── src/
│   │   ├── components/        # React components
│   │   ├── pages/             # Page components
│   │   ├── services/          # API clients
│   │   ├── hooks/             # Custom hooks
│   │   ├── utils/             # Utilities
│   │   └── App.tsx
│   ├── public/
│   └── package.json
├── refer_python_source/        # Python reference (READ ONLY)
│   └── codebase_rag/          # Reference implementation
├── docs/
│   └── specifications/        # Architecture specs
├── docker-compose.yml         # Local development
├── docker-compose.prod.yml    # Production
└── README.md
```

---
