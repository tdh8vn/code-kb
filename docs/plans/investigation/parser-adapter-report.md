# Parser Adapter Investigation Report

## Summary
- **Supported Languages**: 7 (Python, Java, Kotlin, TypeScript, Ruby, C#, Rust)
- **Definition Types**: 65+ types across languages
- **Files to Replace**: 23 parser files
- **Files Depending on Parsers**: 11 core files
- **Risk Level**: HIGH
- **Estimated Effort**: 5-7 days

---

## gitlab-code-parser APIs

### Core Modules
```
parser-core/
├── parser.rs       - GenericParser, LanguageParser trait
├── definitions.rs  - DefinitionInfo<DefinitionType, FqnType>
├── analyzer.rs     - AnalysisResult<FqnType, DefinitionType, ImportType, ReferenceType>
├── fqn.rs          - Fqn<T>, FQNPart<T, M>
├── imports.rs      - ImportedSymbolInfo
├── references.rs   - ReferenceInfo
└── [language]/     - Language-specific implementations
```

### Main API Pattern
```rust
let parser = GenericParser::default_for_language(SupportedLanguage::Python);
let parse_result = parser.parse(code, Some("path.py"))?;
```

---

## Language Definition Types

| Language | Definition Types | Count |
|----------|------------------|-------|
| **Python** | Class, DecoratedClass, Method, AsyncMethod, Function, AsyncFunction, Lambda | 11 |
| **Java** | Class, Interface, Enum, EnumConstant, Record, Annotation, Constructor, Method, Lambda | 14 |
| **Kotlin** | Class, Object, Function, Property, CompanionObject, EnumEntry, Constructor, Lambda | 15 |
| **TypeScript** | Class, Method, Function, Interface, Namespace, Type, Enum | 13 |
| **Ruby** | Class, Module, Method, SingletonMethod, Lambda, Proc, Block | 8 |
| **C#** | Class, Method, Property, Field, Constructor, Interface, Enum, Struct, Record, Lambda | 18 |
| **Rust** | Function, Struct, Enum, Trait, Impl, Macro, Module, Constant, Static, Method | 12 |

---

## Type Mapping: gitlab → DefinitionType

| gitlab Type | Indexable | DefinitionType | Strategy |
|-------------|-----------|----------------|----------|
| Class | ✓ | Class | 1:1 |
| DecoratedClass | ✓ | Class | Extract base |
| Method | ✓ | Method | 1:1 |
| AsyncMethod | ✓ | Method | Mark async |
| Function | ✓ | Function | 1:1 |
| AsyncFunction | ✓ | Function | Mark async |
| Lambda | ✗ | Lambda | Skip/optional |
| Interface | ✓ | Interface | 1:1 |
| Enum | ✓ | Enum | 1:1 |
| EnumConstant | ✓ | EnumConstant | 1:1 |
| Record | ✓ | Class | Map to class |
| Constructor | ✓ | Constructor | 1:1 |
| Property | ✓ | Property | 1:1 |
| Field | ✓ | Field | 1:1 |
| Module | ✓ | Module | 1:1 |
| Trait | ✓ | Trait | 1:1 |
| Struct | ✓ | Struct | 1:1 |
| Impl | ✓ | Impl | 1:1 |
| Macro | ✗ | - | Skip |
| LocalVariable | ✗ | - | Skip |
| AnonymousType | ✗ | - | Skip |

**Coverage**: 65-75% 1:1 mapping, 15-20% semantic mapping, 10-15% skip

---

## FQN Format Comparison

### gitlab-code-parser FQN
```rust
pub struct Fqn<T = String> {
    pub parts: Arc<Vec<T>>,
}
// Example: ["module_name", "ClassName", "method_name"]
```

### Current code-kb FQN
```
"module.ClassName.method_name" (dotted string)
```

### Conversion Strategy
```rust
fn convert_fqn(gitlab_fqn: Fqn<String>) -> String {
    gitlab_fqn.parts.join(".")
}
```

---

## Current Parsers to Replace (23 files)

```
backend/src/parsers/
├── definition_processor.rs           [CORE]
├── call_processor.rs                 [CORE]
├── import_processor.rs               [CORE]
├── definition_extractors/
│   ├── python.rs
│   ├── java.rs
│   ├── javascript.rs
│   ├── rust_lang.rs
│   └── common.rs
├── call_extractors/
│   ├── python.rs
│   ├── java.rs
│   ├── javascript.rs
│   ├── rust_lang.rs
│   └── common.rs
├── import_processor/
│   └── import_extractors/ [5 files]
├── factory.rs
├── parser_pool.rs
├── ast_cache.rs
└── language_config.rs (keep, adapt)
```

---

## Dependencies on Parsers (11 files)

| File | Usage | Impact |
|------|-------|--------|
| `indexing/graph_updater.rs` | Main orchestrator | CRITICAL |
| `indexing/ingestor.rs` | Graph writes | HIGH |
| `indexing/smart_calls_updater.rs` | Call relationships | HIGH |
| `indexing/affected_scope.rs` | Incremental updates | MEDIUM |
| `indexing/realtime_updater.rs` | File monitoring | MEDIUM |
| `ai/ast_code_chunker.rs` | Code chunking | MEDIUM |
| `services/indexing_worker.rs` | Job processing | HIGH |
| `services/node_discovery_service.rs` | Symbol discovery | MEDIUM |
| `services/staleness_service.rs` | Cache invalidation | LOW |
| `api/indexing.rs` | Progress reporting | LOW |
| `main.rs` | Entry point | LOW |

---

## Tree-sitter Compatibility

### Current code-kb
```toml
tree-sitter = "0.24"
tree-sitter-python = "0.23"
tree-sitter-javascript = "0.23"
tree-sitter-java = "0.23"
tree-sitter-rust = "0.23"
```

### gitlab-code-parser
```toml
ast-grep-core = { workspace = true }  # Bundles tree-sitter
ast-grep-language = { workspace = true }
ruby-prism = { workspace = true }      # Ruby
swc_ecma_parser = { workspace = true } # TypeScript/JS
```

### Compatibility
- ✓ tree-sitter versions compatible via ast-grep
- ⚠️ TypeScript: gitlab uses SWC, code-kb uses tree-sitter
- ⚠️ Ruby: gitlab uses ruby-prism

---

## Risk Assessment

| Risk | Severity | Mitigation |
|------|----------|------------|
| Definition type mismatch | HIGH | Comprehensive mapping table |
| FQN format incompatibility | HIGH | Adapter layer |
| Language coverage gaps | MEDIUM | Document unsupported languages |
| TypeScript parser difference | MEDIUM | Benchmark SWC vs tree-sitter |
| Import resolution differences | MEDIUM | Verify USES_EXTERNAL_PACKAGE |
| Performance regression | MEDIUM | Profile with 10K files |
| Call site extraction | MEDIUM | Unit test against gitlab output |

---

## Integration Phases

### Phase 1: Adapter Layer
1. Create `ParserAdapter` wrapping `GenericParser`
2. Implement `DefinitionProcessor` trait
3. Map `Fqn<String>` to dotted strings

### Phase 2: Call Extraction
1. Reimplement `CallProcessor`
2. Update `smart_calls_updater.rs`

### Phase 3: Import Processing
1. Migrate to gitlab-parser import data
2. Update `USES_EXTERNAL_PACKAGE` relationships

### Phase 4: Language Tuning
1. Add C, C++, Go, PHP support (not in gitlab-parser)
2. Benchmark and optimize

---

## Key Reference Files

### gitlab-code-parser
- `lib.rs` - Entry point
- `definitions.rs` - Definition trait
- `python/analyzer.rs` - Language pattern
- `java/types.rs` - Type mapping reference

### code-kb to adapt
- `factory.rs` - Factory pattern
- `graph_updater.rs` - Orchestrator
- `language_config.rs` - Language config
