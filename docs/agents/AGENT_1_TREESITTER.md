# 🤖 AGENT 1: Tree-sitter Integration

## 📋 Overview

**Agent Name**: Tree-sitter Parser Agent  
**Tasks**: P2-001 → P2-007 (7 tasks)  
**Priority**: 🔴 CRITICAL  
**Estimated Time**: 2-3 days  

---

## 🎯 Mission

Implement Tree-sitter integration for multi-language code parsing in the Rust backend. This is the foundation for all code analysis features.

---

## 📁 Files to Create/Modify

### New Files
```
backend/src/parsers/
├── mod.rs                    # Module exports
├── parser_pool.rs            # Parser pool management
├── language_config.rs        # Language definitions
├── languages/
│   ├── mod.rs
│   ├── python.rs             # Python grammar config
│   ├── javascript.rs         # JavaScript grammar config
│   ├── typescript.rs         # TypeScript grammar config
│   ├── java.rs               # Java grammar config
│   ├── cpp.rs                # C++ grammar config
│   ├── go.rs                 # Go grammar config
│   ├── rust.rs               # Rust grammar config
│   └── c.rs                  # C grammar config
└── utils.rs                  # Parser utilities
```

### Modify Files
```
backend/Cargo.toml            # Add tree-sitter dependencies
backend/src/main.rs           # Register parser module
backend/src/lib.rs            # Export parser module (if exists)
```

---

## 📚 Reference Documents

### Primary Specifications
1. **[STATIC_ANALYSIS_SPECIFICATION.md](../specifications/STATIC_ANALYSIS_SPECIFICATION.md)**
   - Section: "PARSING LAYER" - Parser pool architecture
   - Section: "Multi-Language Support" - Language configurations

2. **[AST_PARSING_AND_EMBEDDING_SPEC.md](../specifications/AST_PARSING_AND_EMBEDDING_SPEC.md)**
   - Section: "Step 1: AST Parsing Architecture"
   - Section: "Current Design" - Core components

3. **[ASYNC_SYNC_INTEGRATION.md](../specifications/ASYNC_SYNC_INTEGRATION.md)**
   - Pattern 1: Single File Parsing with `spawn_blocking`
   - Pattern 2: Batch File Parsing with Rayon

### Python Reference Implementation
```
refer_python_source/codebase_rag/
├── parser_loader.py          # Parser pool management
├── language_config.py        # Language definitions (CRITICAL)
└── parsers/
    ├── factory.py            # ProcessorFactory pattern
    └── utils.py              # AST utilities
```

---

## 📝 Task Details

### P2-001: Tree-sitter Rust Bindings Setup

**Description**: Setup Tree-sitter core library and configure Cargo.toml

**Cargo.toml additions**:
```toml
[dependencies]
# Tree-sitter core
tree-sitter = "0.24"

# Language grammars
tree-sitter-python = "0.23"
tree-sitter-javascript = "0.23"
tree-sitter-typescript = "0.23"
tree-sitter-java = "0.23"
tree-sitter-cpp = "0.23"
tree-sitter-c = "0.23"
tree-sitter-go = "0.23"
tree-sitter-rust = "0.23"

# For parser pool
parking_lot = "0.12"
dashmap = "6.0"
```

**Acceptance Criteria**:
- [ ] All dependencies compile successfully
- [ ] Basic parser instantiation works
- [ ] Unit test: create parser and parse simple code

---

### P2-002: Language Grammar - Python

**Description**: Configure Python grammar with AST node type mappings

**Reference**: `refer_python_source/codebase_rag/language_config.py` - Python section

**Key Node Types**:
```rust
pub struct PythonConfig {
    // Definitions
    pub function_def: &'static str = "function_definition",
    pub class_def: &'static str = "class_definition",
    pub method_def: &'static str = "function_definition", // inside class
    
    // Calls
    pub call: &'static str = "call",
    pub attribute: &'static str = "attribute",
    
    // Imports
    pub import_statement: &'static str = "import_statement",
    pub import_from: &'static str = "import_from_statement",
    
    // Identifiers
    pub identifier: &'static str = "identifier",
    pub dotted_name: &'static str = "dotted_name",
}
```

**Acceptance Criteria**:
- [ ] Parse Python functions, classes, methods
- [ ] Extract function names and parameters
- [ ] Handle decorators (@staticmethod, @classmethod)
- [ ] Unit tests for each node type

---

### P2-003: Language Grammar - JavaScript/TypeScript

**Description**: Configure JS/TS grammars with unified handling

**Key Differences from Python**:
- Arrow functions: `arrow_function`
- Class methods: `method_definition`
- Exports: `export_statement`, `export_default_declaration`
- TypeScript types: `type_annotation`, `interface_declaration`

**Reference**: `refer_python_source/codebase_rag/parsers/js_utils.py`

**Acceptance Criteria**:
- [ ] Parse both .js and .ts files
- [ ] Handle arrow functions and regular functions
- [ ] Extract TypeScript type annotations
- [ ] Handle ES6 modules (import/export)

---

### P2-004: Language Grammar - Java

**Description**: Configure Java grammar with full OOP support

**Key Node Types**:
- `class_declaration`, `interface_declaration`, `enum_declaration`
- `method_declaration`, `constructor_declaration`
- `method_invocation`, `object_creation_expression` (new)
- `import_declaration`, `package_declaration`

**Reference**: `refer_python_source/codebase_rag/parsers/java_utils.py`

**Special Handling**:
- Generics: `type_arguments` (List<User>)
- Method references: `method_reference` (User::getName)
- Lambdas: `lambda_expression`

**Acceptance Criteria**:
- [ ] Parse classes with inheritance
- [ ] Handle generics correctly
- [ ] Extract method signatures with types
- [ ] Handle static imports

---

### P2-005: Language Grammar - C++

**Description**: Configure C++ grammar with template support

**Reference**: `refer_python_source/codebase_rag/parsers/cpp_utils.py`

**Key Challenges**:
- Templates: `template_declaration`
- Namespaces: `namespace_definition`
- Operator overloading: `operator_cast`
- Multiple inheritance

**Acceptance Criteria**:
- [ ] Parse classes with templates
- [ ] Handle namespaces correctly
- [ ] Extract function declarations and definitions
- [ ] Handle header files (.h, .hpp)

---

### P2-006: Language Grammar - Go, Rust, C

**Description**: Add support for additional languages

**Go Node Types**:
- `function_declaration`, `method_declaration`
- `type_declaration` (struct, interface)
- `import_declaration`

**Rust Node Types**:
- `function_item`, `impl_item`
- `struct_item`, `trait_item`
- `use_declaration`

**C Node Types**:
- `function_definition`, `declaration`
- `struct_specifier`
- `preproc_include`

**Acceptance Criteria**:
- [ ] Parse basic constructs in each language
- [ ] Handle language-specific patterns
- [ ] Unit tests for each language

---

### P2-007: Language Configuration System

**Description**: Create unified language configuration system

**Reference**: `refer_python_source/codebase_rag/language_config.py` - ENTIRE FILE

**Design**:
```rust
pub trait LanguageConfig {
    fn name(&self) -> &str;
    fn extensions(&self) -> &[&str];
    fn tree_sitter_language(&self) -> tree_sitter::Language;
    
    // Node type mappings
    fn function_node_types(&self) -> &[&str];
    fn class_node_types(&self) -> &[&str];
    fn call_node_types(&self) -> &[&str];
    fn import_node_types(&self) -> &[&str];
    
    // FQN resolution
    fn build_qualified_name(&self, components: &[String]) -> String;
    fn parse_qualified_name(&self, fqn: &str) -> Vec<String>;
}

pub struct LanguageRegistry {
    languages: HashMap<String, Box<dyn LanguageConfig>>,
    extension_map: HashMap<String, String>,
}
```

**Acceptance Criteria**:
- [ ] All languages implement `LanguageConfig` trait
- [ ] Language detection from file extension
- [ ] Unified API for node type queries
- [ ] Integration tests with real source files

---

## ✅ Definition of Done

1. **All 7 tasks completed** with passing tests
2. **Unit tests** for each language (≥80% coverage)
3. **Integration test**: Parse sample project with multiple languages
4. **Documentation**: Inline docs for public APIs
5. **No compiler warnings** (clean `cargo clippy`)

---

## 🧪 Test Files Location

```
backend/tests/
├── unit/
│   └── parsers/
│       ├── parser_pool_test.rs
│       └── language_config_test.rs
├── fixtures/
│   ├── python/
│   │   ├── simple_function.py
│   │   └── class_with_methods.py
│   ├── javascript/
│   │   ├── arrow_functions.js
│   │   └── es6_module.js
│   ├── java/
│   │   ├── SimpleClass.java
│   │   └── GenericService.java
│   └── ... (other languages)
└── integration/
    └── multi_language_parsing_test.rs
```

---

## 🚀 Getting Started

```bash
# 1. Read the reference Python implementation
cat refer_python_source/codebase_rag/language_config.py

# 2. Check existing Cargo.toml
cat backend/Cargo.toml

# 3. Create the parsers module
mkdir -p backend/src/parsers/languages

# 4. Start with P2-001 (dependencies)
# Then P2-007 (config system)
# Then P2-002 to P2-006 (individual languages)
```

---

## 📞 Handoff to Agent 2

When complete, Agent 2 (Processor System) will use:
- `LanguageRegistry` to get language configs
- `ParserPool` to obtain parser instances
- `LanguageConfig` trait for node type queries
