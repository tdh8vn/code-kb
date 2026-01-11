# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

## [Unreleased]

### Added

- **Schema V2 Migration (IMP-05, IMP-06, IMP-08)**
  - Added `definition_type` field alongside deprecated `node_type` for semantic clarity
  - Added deprecation headers middleware for RFC 8594 compliant deprecation notices
  - Created [Schema V2 Migration Guide](docs/migration/schema-v2.md)

### Changed

- **Backend API (IMP-05)**
  - Graph API endpoints now return both `node_type` and `definition_type` fields
  - Enrichment rules API accepts both `node_type` and `definition_type` parameters
  - Query endpoints prefer `definition_type` with fallback to `node_type`
  - Added V2 pattern with V1 fallback for graph queries

- **Frontend (IMP-06)**
  - Updated TypeScript interfaces with `definition_type` field
  - Added helper functions: `getDisplayType()`, `getStatsDisplayType()`, `getRuleDefinitionType()`
  - Updated API services to prefer `definition_type` in requests
  - Updated components to display `definition_type` with fallback

### Deprecated

- `node_type` field in API responses (use `definition_type`)
- `node_type` query parameter (use `definition_type`)
- Sunset date: July 1, 2025

### API Response Headers (when using deprecated fields)

```
Deprecation: true
Sunset: Sat, 01 Jul 2025 00:00:00 GMT
Link: </docs/migration/schema-v2>; rel="deprecation"; type="text/html"
X-Deprecated-Field: node_type
X-Preferred-Field: definition_type
```

---

## [0.1.0] - Initial Release

### Added

- Rust backend with Actix-web
- React frontend with TypeScript
- FalkorDB graph database integration
- MySQL for user/project metadata
- JWT authentication
- Multi-tenant project isolation
- Tree-sitter code parsing
- LLM-based code enrichment
- Graph visualization with react-force-graph
- Enrichment rules and templates
- Dynamic node type support
- Vector embeddings with Voyage AI
