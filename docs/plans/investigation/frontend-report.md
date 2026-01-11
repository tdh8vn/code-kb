# Frontend Investigation Report

## Summary
- **Frontend files analyzed**: 40+ TypeScript/TSX files
- **Hardcoded node type references**: 100+ instances
- **Risk Level**: MEDIUM
- **Estimated Effort**: 2-3 days

---

## Hardcoded Node Types Found

### 1. Type Definitions (`frontend/src/types/graph.ts`)

| Line | Reference | Type |
|------|-----------|------|
| 110-124 | NODE_TYPE_COLORS | Map of 13 system node types to colors |
| 127-148 | EDGE_TYPE_COLORS | Map of 17 edge types to colors |
| 215-242 | getNodeSize() | Hardcoded switch statement for sizes |

### 2. Graph Components

| File | Component | References |
|------|-----------|------------|
| `GraphPage.tsx` | SYSTEM_NODE_TYPES array | 10+ system types hardcoded (lines 20-30) |
| `GraphLegend.tsx` | DEFAULT_NODE_TYPES | 10+ types hardcoded (lines 10-20) |
| `GraphLegend.tsx` | DISPLAY_EDGE_TYPES | 17+ edge types hardcoded (lines 22-32) |
| `GraphControls.tsx` | Uses NODE_TYPE_COLORS | Direct import and usage |
| `GraphViewer.tsx` | getNodeSize() function | Duplicated logic (lines 18-47) |
| `NodePanel.tsx` | getNodeTypeColor() | Duplicated color mapping (lines 158-173) |

### 3. Enrichment Components

| File | Component | References |
|------|-----------|------------|
| `TemplateEditor.tsx` | Entity type dropdown | 4 system types: Class, Method, Module, File (lines 156-161) |
| `EnrichmentTemplatesPage.tsx` | TabType union | Hardcoded types (line 28) |
| `EnrichmentNodeTypeView.tsx` | Entity type iteration | Shows hardcoded types |

### 4. Type Definitions (`frontend/src/types/`)

| File | Type | Values |
|------|------|--------|
| `graph.ts` | NodeType | 13 hardcoded types |
| `enrichment-template.ts` | EnrichmentEntityType | Class, Method, Module, File |
| `node-classification.ts` | ClassificationNodeType | Multiple hardcoded types |

---

## Dynamic Node Type Integration Status

### Already Implemented
- GraphPage fetches dynamic node types via API (lines 45-49)
- Merges SYSTEM_NODE_TYPES with fetched dynamic types (lines 52-60)
- Passes allNodeTypes prop to GraphControls and GraphLegend
- TemplateEditor has dynamicNodeTypes prop support

### Missing/Incomplete
- NODE_TYPE_COLORS lacks fallback for unknown types (uses #64748b)
- getNodeSize() returns default 5 for unknown types
- No API endpoint to fetch available node types from backend
- Color/size configuration not stored in database

---

## Component Dependency Tree

```
GraphPage
├── GraphControls (receives allNodeTypes)
├── GraphViewer (uses NODE_TYPE_COLORS, getNodeSize)
├── GraphLegend (receives allNodeTypes)
└── NodePanel (uses getNodeTypeColor)

EnrichmentTemplatesPage
├── TemplateEditor (receives dynamicNodeTypes)
│   └── NodeClassificationsInput
├── TemplateFilterBar
└── DynamicNodeTypeEditor
    ├── OutputFieldsBuilder
    └── EdgeRuleBuilder

EnrichmentNodeTypeView
├── Iterates over plan.entity_types
└── Shows hardcoded 'Class', 'Method', 'Module'
```

---

## API Contract Changes Needed

### New Endpoints Required
1. `GET /projects/{id}/graph/node-types`
   - Returns: `{ system: string[], dynamic: string[] }`

2. `GET /projects/{id}/graph/node-type-config`
   - Returns: `{ colors: Record<string, string>, sizes: Record<string, number> }`

---

## Refactoring Plan

### Phase 1: Consolidate Duplication
- Move all node type colors to single location (already in graph.ts)
- Move node size calculation to shared utility
- Unify getNodeTypeColor() logic

### Phase 2: API Integration
- Implement backend endpoints for dynamic node type config
- Add REST endpoints to fetch current node types
- Store node type colors/sizes in database

### Phase 3: Component Updates
- Pass dynamic node types as props instead of fetching locally
- Update color/size lookups to use centralized mapping
- Add type name normalization utility

### Phase 4: UI Enhancements
- Add node type color editor in project settings
- Implement node type management interface
- Auto-sync dynamic types across components

---

## Files to Update (Priority Order)

| Priority | File | Changes |
|----------|------|---------|
| **Critical** | `types/graph.ts` | Add dynamic type support to NODE_TYPE_COLORS, getNodeSize() |
| **Critical** | `GraphPage.tsx` | Fetch node types from API instead of hardcoded |
| **High** | `GraphLegend.tsx` | Remove DEFAULT_NODE_TYPES, use props only |
| **High** | `NodePanel.tsx` | Use centralized color function |
| **High** | `GraphViewer.tsx` | Remove duplicated getNodeSize() |
| **Medium** | `TemplateEditor.tsx` | Fetch entity types from API |
| **Medium** | `EnrichmentTemplatesPage.tsx` | Dynamic TabType |
| **Low** | `enrichment-template.ts` | Change EnrichmentEntityType to string |

---

## UI/UX Considerations

1. **Dynamic Type Display**
   - New types auto-appear in filters without page reload
   - Legend expands/collapses to show all types
   - Color picker in dynamic node type editor

2. **Type Management**
   - Admin interface to manage colors/sizes per type
   - Import/export node type definitions
   - Validation to prevent duplicate names

3. **Backward Compatibility**
   - Hardcoded colors work as fallback
   - Gracefully handle unknown node types
   - Maintain existing data structure

---

## Migration Checklist

- [ ] Create centralized node type config service
- [ ] Update NODE_TYPE_COLORS to use dynamic lookup
- [ ] Update getNodeSize() to use dynamic lookup
- [ ] Remove duplicated color/size logic in components
- [ ] Add API endpoints for node type configuration
- [ ] Update frontend to fetch types from API
- [ ] Add fallback handling for unknown types
- [ ] Update tests for new behavior
