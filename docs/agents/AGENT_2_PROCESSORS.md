# 🤖 AGENT 2: Processor System

## 📋 Overview

**Agent Name**: AST Processor Agent  
**Tasks**: P2-008 → P2-013 (6 tasks)  
**Priority**: 🔴 CRITICAL  
**Estimated Time**: 3-4 days  
**Depends On**: Agent 1 (Tree-sitter Integration)

---

## 🎯 Mission

Implement the AST processor system that extracts definitions, calls, imports, and structural information from parsed ASTs. This is the 3-pass processing pipeline that transforms raw ASTs into analyzable data.

---

## 📁 Files to Create/Modify

### New Files
```
backend/src/parsers/processors/
├── mod.rs                        # Module exports
├── factory.rs                    # ProcessorFactory
├── definition_processor.rs       # Pass 1: Extract definitions
├── call_processor.rs             # Pass 2: Resolve calls
├── import_processor.rs           # Import/dependency extraction
├── structure_processor.rs        # Class hierarchy/inheritance
├── type_inference.rs             # Type inference engine
├── scope_tracker.rs              # Scope management
└── traits.rs                     # Common processor traits
```

### Modify Files
```
backend/src/parsers/mod.rs        # Export processors
backend/src/error.rs              # Add ParserError variants
```

---

## 📚 Reference Documents

### Primary Specifications
1. **[STATIC_ANALYSIS_SPECIFICATION.md](../specifications/STATIC_ANALYSIS_SPECIFICATION.md)**
   - Section: "3-PASS PROCESSING PIPELINE" - Architecture overview
   - Section: "Pass 1: Definition Collection" - DefinitionProcessor
   - Section: "Pass 2: Call Resolution" - CallProcessor
   - Section: "Target Metrics" - 95% accuracy requirements

2. **[AST_PARSING_AND_EMBEDDING_SPEC.md](../specifications/AST_PARSING_AND_EMBEDDING_SPEC.md)**
   - Section: "Step 2: Data Enrichment" - ProcessorFactory pattern
   - Section: "AI Enrichment" - Metadata generation

3. **[ERROR_HANDLING_SPEC.md](../specifications/ERROR_HANDLING_SPEC.md)**
   - Section: "ParserError Types" - Error variants
   - Section: "Graceful Degradation" - Error recovery

4. **[SPECIAL_METHOD_CALLS_ANALYSIS.md](../specifications/SPECIAL_METHOD_CALLS_ANALYSIS.md)**
   - Chained method calls analysis
   - Constructor patterns
   - Static method detection

### Python Reference Implementation
```
refer_python_source/codebase_rag/parsers/
├── factory.py                    # ProcessorFactory (CRITICAL)
├── definition_processor.py       # ExtractDefinitions (CRITICAL)
├── call_processor.py             # ResolveMethodCalls (CRITICAL)
├── import_processor.py           # ProcessImports
├── structure_processor.py        # StructureAnalyzer
├── type_inference.py             # TypeInferenceEngine
├── scope_tracker.py              # ScopeStack
└── utils.py                      # AST utilities
```

---

## 📝 Task Details

### P2-008: ProcessorFactory Pattern

**Description**: Create factory pattern for processor instantiation

**Reference**: `refer_python_source/codebase_rag/parsers/factory.py`

**Design**:
```rust
use crate::parsers::{LanguageConfig, LanguageRegistry};

pub struct ProcessorFactory {
    language_registry: Arc<LanguageRegistry>,
}

impl ProcessorFactory {
    pub fn new(registry: Arc<LanguageRegistry>) -> Self {
        Self { language_registry: registry }
    }
    
    /// Create all processors for a file
    pub fn create_processors(&self, file_path: &Path) -> Result<ProcessorSet, ParserError> {
        let lang = self.language_registry.detect_language(file_path)?;
        
        Ok(ProcessorSet {
            definition: DefinitionProcessor::new(lang.clone()),
            call: CallProcessor::new(lang.clone()),
            import: ImportProcessor::new(lang.clone()),
            structure: StructureProcessor::new(lang.clone()),
        })
    }
    
    /// Run 3-pass processing pipeline
    pub fn process_file(&self, file_path: &Path, tree: &Tree, source: &[u8]) 
        -> Result<ProcessingResult, ParserError> 
    {
        let processors = self.create_processors(file_path)?;
        
        // Pass 1: Collect definitions
        let definitions = processors.definition.process(tree, source)?;
        
        // Pass 2: Resolve calls with definition context
        let calls = processors.call.process(tree, source, &definitions)?;
        
        // Import processing
        let imports = processors.import.process(tree, source)?;
        
        // Structure analysis
        let structure = processors.structure.process(tree, source)?;
        
        Ok(ProcessingResult {
            definitions,
            calls,
            imports,
            structure,
        })
    }
}
```

**Acceptance Criteria**:
- [ ] Factory creates correct processors per language
- [ ] 3-pass pipeline executes in order
- [ ] Error propagation with context
- [ ] Thread-safe (Arc/Send/Sync)

---

### P2-009: DefinitionProcessor (Pass 1)

**Description**: Extract all definitions (functions, classes, methods) from AST

**Reference**: `refer_python_source/codebase_rag/parsers/definition_processor.py`

**Data Structures**:
```rust
#[derive(Debug, Clone)]
pub struct Definition {
    pub name: String,
    pub qualified_name: String,  // Fully qualified name
    pub kind: DefinitionKind,
    pub location: SourceLocation,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<String>,
    pub visibility: Visibility,
    pub decorators: Vec<String>,
    pub docstring: Option<String>,
    pub parent: Option<String>,  // Containing class/module
}

#[derive(Debug, Clone)]
pub enum DefinitionKind {
    Function,
    AsyncFunction,
    Method,
    ClassMethod,
    StaticMethod,
    Constructor,
    Class,
    Interface,
    Enum,
    Struct,
    Module,
}

#[derive(Debug, Clone)]
pub struct Parameter {
    pub name: String,
    pub type_annotation: Option<String>,
    pub default_value: Option<String>,
    pub is_variadic: bool,  // *args
    pub is_keyword: bool,   // **kwargs
}
```

**Processing Logic**:
1. Traverse AST for definition nodes
2. Extract name from identifier child
3. Build qualified name using scope stack
4. Extract parameters from parameter_list
5. Extract return type annotation
6. Collect decorators
7. Extract docstring if present

**Acceptance Criteria**:
- [ ] Extract all definition types per language
- [ ] Build correct qualified names
- [ ] Handle nested definitions (class > method)
- [ ] Parse parameter types correctly
- [ ] 95% accuracy on test fixtures

---

### P2-010: CallProcessor (Pass 2)

**Description**: Resolve method/function calls to their definitions

**Reference**: `refer_python_source/codebase_rag/parsers/call_processor.py`

**Data Structures**:
```rust
#[derive(Debug, Clone)]
pub struct CallSite {
    pub caller: String,           // Qualified name of caller
    pub callee: String,           // Qualified name of callee
    pub call_type: CallType,
    pub location: SourceLocation,
    pub arguments: Vec<Argument>,
    pub is_resolved: bool,        // Could we resolve the target?
    pub confidence: f32,          // Resolution confidence 0-1
}

#[derive(Debug, Clone)]
pub enum CallType {
    Function,      // direct function call
    Method,        // obj.method()
    Constructor,   // new Class() or Class()
    Static,        // Class.static_method()
    Super,         // super().method()
    ChainedMethod, // obj.a().b().c()
}
```

**Resolution Strategy** (from STATIC_ANALYSIS_SPEC):
1. **Direct calls**: Look up in definitions map
2. **Method calls**: Check receiver type, find in class hierarchy
3. **Chained calls**: Resolve step-by-step, infer intermediate types
4. **Static calls**: Resolve class, find static method
5. **Constructor calls**: Map to `__init__` / constructor

**Acceptance Criteria**:
- [ ] Resolve 90%+ of direct function calls
- [ ] Handle method calls with type inference
- [ ] Support chained method calls
- [ ] Track unresolved calls for reporting

---

### P2-011: ImportProcessor

**Description**: Extract import statements and build dependency graph

**Reference**: `refer_python_source/codebase_rag/parsers/import_processor.py`

**Data Structures**:
```rust
#[derive(Debug, Clone)]
pub struct Import {
    pub module_path: String,      // Full module path
    pub imported_names: Vec<ImportedName>,
    pub is_relative: bool,
    pub alias: Option<String>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone)]
pub struct ImportedName {
    pub name: String,
    pub alias: Option<String>,
    pub is_star: bool,  // from x import *
}

pub struct ImportContext {
    /// Map from local name to fully qualified name
    pub name_map: HashMap<String, String>,
    
    /// Current module path
    pub current_module: String,
}
```

**Language-Specific Handling**:
- **Python**: `import x`, `from x import y`, relative imports
- **JavaScript**: `import x from 'y'`, `require('y')`
- **Java**: `import com.example.Class`, static imports
- **C++**: `#include`, `using namespace`

**Acceptance Criteria**:
- [ ] Parse all import styles per language
- [ ] Resolve relative imports
- [ ] Build name→qualified_name map
- [ ] Handle star imports

---

### P2-012: StructureProcessor

**Description**: Analyze class hierarchy, inheritance, and structural relationships

**Reference**: `refer_python_source/codebase_rag/parsers/structure_processor.py`

**Data Structures**:
```rust
#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub name: String,
    pub qualified_name: String,
    pub bases: Vec<String>,       // Parent classes
    pub interfaces: Vec<String>,  // Implemented interfaces
    pub methods: Vec<String>,     // Method qualified names
    pub fields: Vec<Field>,       // Instance variables
    pub is_abstract: bool,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub type_annotation: Option<String>,
    pub visibility: Visibility,
    pub is_static: bool,
}

pub struct ClassHierarchy {
    /// Map from class FQN to ClassInfo
    classes: HashMap<String, ClassInfo>,
    
    /// Parent → Children relationship
    children: HashMap<String, Vec<String>>,
}
```

**Analysis Tasks**:
1. Extract base classes from class definition
2. Build parent→child relationship map
3. Detect interface implementations
4. Collect class fields and methods
5. Calculate inheritance depth

**Acceptance Criteria**:
- [ ] Extract inheritance relationships
- [ ] Handle multiple inheritance
- [ ] Detect abstract classes/interfaces
- [ ] Build traversable hierarchy

---

### P2-013: TypeInferenceEngine

**Description**: Infer types for variables and expressions

**Reference**: `refer_python_source/codebase_rag/parsers/type_inference.py`

**Design**:
```rust
pub struct TypeInferenceEngine {
    /// Known types from annotations and definitions
    type_env: HashMap<String, TypeInfo>,
    
    /// Class hierarchy for method resolution
    class_hierarchy: Arc<ClassHierarchy>,
}

impl TypeInferenceEngine {
    /// Infer type from assignment
    pub fn infer_assignment(&self, node: Node, source: &[u8]) 
        -> Option<TypeInfo>;
    
    /// Infer return type of method call
    pub fn infer_call_return(&self, callee: &str, args: &[Argument]) 
        -> Option<TypeInfo>;
    
    /// Infer type from expression
    pub fn infer_expression(&self, node: Node, source: &[u8]) 
        -> Option<TypeInfo>;
    
    /// Get type of method receiver (for obj.method())
    pub fn get_receiver_type(&self, node: Node, source: &[u8]) 
        -> Option<TypeInfo>;
}
```

**Inference Rules**:
1. **Literal values**: Infer from literal type
2. **Annotations**: Use explicit type hints
3. **Constructor calls**: Type is the class
4. **Method returns**: Look up return type in definitions
5. **Chained calls**: Infer step-by-step

**Acceptance Criteria**:
- [ ] Infer types from literals
- [ ] Use type annotations when available
- [ ] Handle constructor type inference
- [ ] Support method return type lookup

---

## ✅ Definition of Done

1. **All 6 tasks completed** with passing tests
2. **Unit tests** for each processor (≥85% coverage)
3. **Integration test**: Full 3-pass pipeline on real files
4. **Benchmark**: Process 1000-line file in <100ms
5. **Error handling**: Graceful degradation on parse errors
6. **Documentation**: Public API docs

---

## 🧪 Test Files Location

```
backend/tests/
├── unit/
│   └── processors/
│       ├── factory_test.rs
│       ├── definition_processor_test.rs
│       ├── call_processor_test.rs
│       ├── import_processor_test.rs
│       ├── structure_processor_test.rs
│       └── type_inference_test.rs
└── integration/
    └── pipeline_test.rs
```

---

## 🚀 Getting Started

```bash
# 1. Read the Python reference implementations
cat refer_python_source/codebase_rag/parsers/factory.py
cat refer_python_source/codebase_rag/parsers/definition_processor.py
cat refer_python_source/codebase_rag/parsers/call_processor.py

# 2. Review the specifications
cat docs/specifications/STATIC_ANALYSIS_SPECIFICATION.md
cat docs/specifications/SPECIAL_METHOD_CALLS_ANALYSIS.md

# 3. Create processor module
mkdir -p backend/src/parsers/processors

# 4. Start with P2-008 (Factory), then P2-009 (Definitions)
# Then P2-010 (Calls) which depends on definitions
```

---

## 📞 Dependencies & Handoffs

### From Agent 1
Required inputs:
- `LanguageRegistry` - for language detection
- `LanguageConfig` trait - for node type queries
- Parser instances from `ParserPool`

### To Agent 3
Outputs for Graph Indexing:
- `Definition` structs → Create definition nodes
- `CallSite` structs → Create CALLS edges
- `Import` structs → Create IMPORTS edges
- `ClassInfo` structs → Create INHERITS edges

---

## ⚠️ Special Considerations

### Error Recovery
From `ERROR_HANDLING_SPEC.md`:
```rust
#[derive(Debug, thiserror::Error)]
pub enum ParserError {
    #[error("Parse error in {file}: {message}")]
    ParseError { file: PathBuf, message: String },
    
    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),
    
    #[error("Node extraction failed: {0}")]
    ExtractionError(String),
}
```

When parsing fails:
1. Log the error with context
2. Return partial results if possible
3. Mark affected definitions as "incomplete"

### Performance
From `ASYNC_SYNC_INTEGRATION.md`:
- Use `spawn_blocking` for CPU-intensive AST traversal
- Process files in parallel with Rayon
- Cache parsed ASTs (Agent 3 handles caching)
