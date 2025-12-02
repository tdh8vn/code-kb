# Code Graph RAG

A multi-language code analysis system that builds knowledge graphs from codebases using Tree-sitter parsers. Provides natural language querying, code editing, and semantic search capabilities.

## 🚀 Features

- **Multi-Language Support**: Python, JavaScript, TypeScript, Java, C++, C, Go, Rust, and more
- **Knowledge Graph**: Build comprehensive code graphs with FalkorDB
- **Semantic Search**: Vector embeddings for intelligent code search
- **Natural Language Queries**: Ask questions about your codebase in plain English
- **LLM Integration**: Powered by Google Gemini and other LLM providers
- **Real-Time Updates**: Live indexing progress via WebSocket
- **Multi-Tenant**: Complete project isolation for multiple users

## 🏗️ Architecture

### Backend (Rust)
- **Framework**: Actix-web
- **Tree-sitter**: Multi-language AST parsing with parallel processing
- **Databases**: 
  - MySQL (user management, projects, metadata)
  - FalkorDB (graph + vector storage)
  - Redis (caching, job queue)

### Frontend (React)
- **Framework**: React 18 + TypeScript
- **Build Tool**: Vite
- **Styling**: Tailwind CSS
- **State Management**: Zustand + TanStack Query
- **UI Components**: Radix UI

## 📋 Prerequisites

- **Rust**: 1.70+ ([Install Rust](https://rustup.rs/))
- **Node.js**: 18+ ([Install Node.js](https://nodejs.org/))
- **Docker**: For running databases ([Install Docker](https://docs.docker.com/get-docker/))

## 🚀 Quick Start

### 1. Clone the Repository

```bash
git clone https://github.com/yourusername/code-graph-rag.git
cd code-graph-rag
```

### 2. Setup Environment Variables

```bash
# Backend
cp .env.example .env
# Edit .env with your configuration

# Frontend
cp frontend/.env.example frontend/.env
```

### 3. Start Databases

```bash
docker-compose up -d
```

This starts:
- MySQL on port 3306
- Redis on port 6379
- FalkorDB on port 6380

### 4. Setup Backend

```bash
cd backend

# Install dependencies (via Cargo.toml)
cargo build

# Run database migrations
diesel setup
diesel migration run

# Start the backend server
cargo run
```

The API will be available at `http://localhost:8080`

### 5. Setup Frontend

```bash
cd frontend

# Install dependencies
npm install

# Start development server
npm run dev
```

The frontend will be available at `http://localhost:3000`

## 🗄️ Database Setup

### MySQL Schema

The backend uses Diesel for database migrations. Run migrations with:

```bash
cd backend
diesel migration run
```

### FalkorDB

FalkorDB is used for both graph storage and vector search. No initial setup required - the backend creates graphs per project.

## 🧪 Testing

### Backend Tests

```bash
cd backend
cargo test                  # Run all tests
cargo test --release        # Run optimized tests
```

### Frontend Tests

```bash
cd frontend
npm test                    # Run unit tests
npm run test:coverage       # Run with coverage
```

## 📚 Documentation

- [CLAUDE.md](CLAUDE.md) - Complete project guide and architecture
- [BACKLOG.md](BACKLOG.md) - Task tracking and progress
- [docs/specifications/](docs/specifications/) - Detailed technical specifications

### Key Specifications

- [USER_WORKFLOW_AND_API_SPEC.md](docs/specifications/USER_WORKFLOW_AND_API_SPEC.md) - Complete user flow and API endpoints
- [BACKEND_ARCHITECTURE_SPEC.md](docs/specifications/BACKEND_ARCHITECTURE_SPEC.md) - Rust backend architecture
- [FRONTEND_ARCHITECTURE_SPEC.md](docs/specifications/FRONTEND_ARCHITECTURE_SPEC.md) - React frontend architecture
- [DATABASE_SCHEMA_SPEC.md](docs/specifications/DATABASE_SCHEMA_SPEC.md) - Database schemas
- [REFACTOR_REQUIREMENTS_SUMMARY.md](docs/specifications/REFACTOR_REQUIREMENTS_SUMMARY.md) - System requirements

## 🔧 Configuration

### Backend (.env)

```env
# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=8080

# MySQL
MYSQL_HOST=localhost
MYSQL_PORT=3306
MYSQL_DATABASE=graphcode
MYSQL_USER=graphcode_user
MYSQL_PASSWORD=your_password

# FalkorDB
FALKORDB_HOST=localhost
FALKORDB_PORT=6380

# JWT
JWT_SECRET=your_secret_key

# LLM
ORCHESTRATOR_PROVIDER=google
ORCHESTRATOR_MODEL=gemini-2.0-flash
ORCHESTRATOR_API_KEY=your_api_key
```

### Frontend (.env)

```env
VITE_API_URL=http://localhost:8080/api
VITE_WS_URL=ws://localhost:8080/ws
```

## 🛠️ Development

### Project Structure

```
code-graph-rag/
├── backend/                # Rust backend
│   ├── src/
│   │   ├── api/           # REST API endpoints
│   │   ├── models/        # Database models
│   │   ├── services/      # Business logic
│   │   ├── parsers/       # Tree-sitter parsers
│   │   ├── indexing/      # Graph indexing
│   │   ├── ai/            # LLM integration
│   │   └── db/            # Database connections
│   ├── migrations/        # Diesel migrations
│   └── Cargo.toml
├── frontend/              # React frontend
│   ├── src/
│   │   ├── components/    # React components
│   │   ├── pages/         # Page components
│   │   ├── services/      # API clients
│   │   └── store/         # State management
│   └── package.json
├── refer_python_source/   # Python reference (read-only)
├── docs/                  # Documentation
└── docker-compose.yml
```

### Development Workflow

1. Check [BACKLOG.md](BACKLOG.md) for current tasks
2. Pick a task (Priority: 🔴 CRITICAL > 🟡 HIGH > 🟢 MEDIUM)
3. Update task status to 🔄 In Progress
4. Implement with tests
5. Update status to ✅ Completed
6. Commit changes

## 📦 Building for Production

### Backend

```bash
cd backend
cargo build --release
```

Binary will be in `target/release/code_graph_rag`

### Frontend

```bash
cd frontend
npm run build
```

Static files will be in `frontend/dist/`

### Docker Production

```bash
docker-compose -f docker-compose.prod.yml up -d
```

## 🤝 Contributing

This is currently a solo development project with AI assistance. Contributions are welcome!

## 📄 License

[Add your license here]

## 🙏 Acknowledgments

- **Tree-sitter**: Multi-language parsing
- **FalkorDB**: Graph database with vector support
- **Reference Implementation**: Python codebase in `refer_python_source/`

## 📞 Support

For issues and questions, please check the [documentation](docs/) or create an issue.

---

**Status**: 🚧 Under Active Development

See [BACKLOG.md](BACKLOG.md) for current progress and upcoming features.
