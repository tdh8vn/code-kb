# ImportProcessor Implementation Analysis

**Date**: 2025-12-04
**Task**: P2-010 - ImportProcessor Implementation
**Status**: Planning & Design Phase

---

## 📊 Current Python Implementation Analysis

### File Size & Complexity
- **Lines of Code**: 1,765 lines
- **Methods**: 40+ methods
- **Supported Languages**: 7 (Python, JS/TS, Java, Rust, Go, C++, Lua)
- **Test Files**: 10+ comprehensive test suites

### Core Responsibilities

1. **Parse Import Statements** from AST using Tree-sitter queries
2. **Resolve Module Paths**:
   - Local modules → Prefix with project name
   - Stdlib/external → Keep as-is or use introspection
3. **Build Import Mapping**: `local_name → full_qualified_name`
4. **Create IMPORTS Relationships**: `Module -[IMPORTS]-> Module`
5. **Cache Stdlib Introspection**: Memory + disk cache (~/.cache/)

---

## 🎯 Import Patterns by Language

### 1. Python (Most Complex)

**Simple Import**:
```python
import os                    # os → os
import os.path              # os → os.path (os.path available via os)
import numpy as np          # np → numpy
```

**From Import**:
```python
from os.path import join           # join → os.path.join
from collections import defaultdict, Counter  # multiple imports
from typing import List as L       # aliased import
```

**Relative Import**:
```python
from . import module               # → current_package.module
from .. import parent              # → parent_package.parent
from ...grandparent import foo     # → grandparent_package.foo
```

**Wildcard Import**:
```python
from os.path import *              # → *os.path (special marker)
```

**Edge Cases**:
- Nested packages: `from a.b.c.d import func`
- `__init__.py` resolution
- Standard library vs local module detection
- Dynamic imports (not supported in static analysis)

### 2. JavaScript/TypeScript

**ES6 Import**:
```javascript
import { func } from './module'           // named import
import func from './module'               // default import
import * as mod from './module'           // namespace import
import { func as f } from './module'      // aliased import
import './styles.css'                     // side-effect import
```

**CommonJS Require**:
```javascript
const fs = require('fs')                  // CommonJS
const { join } = require('path')          // destructured
```

**Re-export**:
```javascript
export { func } from './module'           // re-export
export * from './module'                  // wildcard re-export
```

**Path Resolution**:
- Relative: `./module`, `../parent/module`
- Absolute: `module-name` (node_modules)
- Scoped: `@org/package`
- Extensions: `.js`, `.ts`, `.jsx`, `.tsx`
- Index files: `./folder` → `./folder/index.js`

### 3. Java

**Package Declaration**:
```java
package com.example.app;                  // Module's package
```

**Import Statements**:
```java
import java.util.List;                    // single class
import java.util.*;                       // wildcard
import static java.lang.Math.PI;          // static import
import static java.lang.Math.*;           // static wildcard
```

**Edge Cases**:
- Inner classes: `import com.example.Outer.Inner`
- Implicit java.lang import
- Same package visibility (no import needed)

### 4. Rust

**Use Statements**:
```rust
use std::collections::HashMap;            // single item
use std::io::{Read, Write};              // multiple items
use std::fs::File as F;                  // aliased
use super::parent_module;                 // relative
use crate::local_module;                  // crate-relative
use self::submodule;                      // self-relative
```

**Glob Import**:
```rust
use std::prelude::*;                      // wildcard
```

### 5. Go

**Import Declaration**:
```go
import "fmt"                              // single
import (
    "os"
    "path/filepath"
    f "fmt"                               // aliased
    _ "database/sql/driver"               // blank import
    . "math"                              // dot import
)
```

### 6. C/C++

**Include Directives**:
```cpp
#include <iostream>                       // system header
#include "myheader.h"                     // local header
```

**C++20 Modules**:
```cpp
import std.core;                          // module import
import :partition;                        // module partition
```

### 7. Lua

**Require Function**:
```lua
local mod = require('module')             // with parens
local mod = require 'module'              // without parens
local mod = require('./local/module')     // relative path
```

---

## 🔍 Issues with Python Implementation

### ❌ Problems

1. **Over-Engineered Stdlib Introspection**:
   - Spawns external processes (node, go, java, lua)
   - Complex caching mechanism (memory + disk)
   - High maintenance overhead
   - **Reality**: Most projects use ~10-20 common stdlib modules

2. **No Clear Separation of Concerns**:
   - Import parsing + module resolution + relationship creation in one class
   - Hard to test individual components

3. **Inconsistent Error Handling**:
   - Silent failures with `try/except` and logging
   - No structured error types

4. **Performance Issues**:
   - Sequential processing (no parallelization)
   - Repeated filesystem checks for module existence

5. **Limited Stdlib Detection**:
   - Heuristic-based fallback is fragile
   - Better to use a curated list per language

6. **No Type Safety**:
   - Dict-based import mapping prone to errors
   - No validation of import types

### ✅ What Works Well

1. **Comprehensive Pattern Support**: Covers all major import types
2. **Language-Specific Handlers**: Clean delegation per language
3. **Relative Import Resolution**: Correct algorithm for Python/JS
4. **Wildcard Handling**: Special markers for wildcard imports
5. **Test Coverage**: Extensive test suites covering edge cases

---

## 💡 Proposed Rust Implementation

### Architecture Improvements

#### 1. Separation of Concerns

```
ImportProcessor (Orchestrator)
├── ImportExtractor (per language)
│   ├── PythonImportExtractor
│   ├── JavaScriptImportExtractor
│   ├── JavaImportExtractor
│   ├── RustImportExtractor
│   ├── GoImportExtractor
│   ├── CppImportExtractor
│   └── LuaImportExtractor
├── ModuleResolver (shared logic)
│   ├── resolve_local_module()
│   ├── resolve_stdlib_module()
│   └── resolve_relative_path()
└── ImportRegistry (storage)
    ├── register_import()
    ├── get_imports()
    └── create_relationships()
```

#### 2. Type-Safe Import Representation

```rust
pub struct Import {
    pub local_name: String,
    pub full_qualified_name: String,
    pub import_type: ImportType,
    pub source_module: String,
    pub is_wildcard: bool,
    pub alias: Option<String>,
}

pub enum ImportType {
    Module,          // import os
    Class,           // from module import Class
    Function,        // from module import func
    Static,          // import static (Java)
    Wildcard,        // from module import *
    SideEffect,      // import './styles.css' (JS)
}

pub struct ImportMapping {
    module_qn: String,
    imports: Vec<Import>,
}
```

#### 3. Curated Stdlib Lists (No External Tools)

Instead of spawning external processes, use curated static lists:

```rust
// Python stdlib
const PYTHON_STDLIB: &[&str] = &[
    "os", "sys", "math", "json", "re", "collections", "itertools",
    "pathlib", "typing", "datetime", "time", "random", "urllib",
    // ... ~200 stdlib modules
];

// JavaScript stdlib (browser + Node.js)
const JS_STDLIB: &[&str] = &[
    "fs", "path", "http", "https", "crypto", "util", "events",
    // ... Node.js built-ins
];

// Java stdlib
const JAVA_STDLIB: &[&str] = &[
    "java.util", "java.io", "java.lang", "java.net", "java.nio",
    // ... Java packages
];
```

**Benefits**:
- ✅ No external process spawning
- ✅ Deterministic and fast
- ✅ Easy to update/maintain
- ✅ Works offline

#### 4. Efficient Module Resolution

```rust
impl ModuleResolver {
    // Check if module is local (filesystem-based)
    fn is_local_module(&self, name: &str, language: Language) -> bool {
        match language {
            Language::Python => {
                self.repo_path.join(format!("{}.py", name)).exists()
                    || self.repo_path.join(name).join("__init__.py").exists()
            }
            Language::JavaScript | Language::TypeScript => {
                // Check .js, .ts, .jsx, .tsx, index.js, etc.
                self.check_js_module_paths(name)
            }
            // ... other languages
        }
    }

    // Check against stdlib list
    fn is_stdlib_module(&self, name: &str, language: Language) -> bool {
        let stdlib = self.get_stdlib_list(language);
        stdlib.contains(&name) || stdlib.iter().any(|m| name.starts_with(m))
    }

    // Resolve relative import
    fn resolve_relative(&self, path: &str, current_module: &str, language: Language) -> String {
        // Language-specific relative path resolution
    }
}
```

#### 5. Parallel Processing Ready

```rust
impl ImportProcessor {
    // Process multiple files in parallel
    pub fn process_files_parallel(&self, files: &[PathBuf]) -> Vec<ImportMapping> {
        files.par_iter()
            .map(|file| self.process_file(file))
            .collect()
    }
}
```

---

## 📋 Implementation Plan

### Phase 1: Core Infrastructure (2-3 days)
**Goal**: Foundation + Python + JavaScript support

- [ ] Create trait `ImportExtractor` with `extract_imports()` method
- [ ] Implement `Import` and `ImportMapping` structs
- [ ] Create `ModuleResolver` with stdlib lists
- [ ] Implement `PythonImportExtractor`:
  - [ ] Simple imports: `import module`
  - [ ] From imports: `from module import name`
  - [ ] Aliased imports: `import module as alias`
  - [ ] Relative imports: `from ..parent import name`
  - [ ] Wildcard imports: `from module import *`
- [ ] Implement `JavaScriptImportExtractor`:
  - [ ] ES6 imports: `import { name } from 'module'`
  - [ ] CommonJS: `require('module')`
  - [ ] Default/named imports
  - [ ] Path resolution (./relative, absolute, node_modules)
- [ ] Create `ImportRegistry` for storage
- [ ] Unit tests for Python + JavaScript

**Deliverables**:
- ✅ `ImportProcessor` works for Python + JS
- ✅ 50+ unit tests passing
- ✅ IMPORTS relationships created in graph

### Phase 2: Additional Languages (2-3 days)
**Goal**: Complete language coverage

- [ ] Implement `JavaImportExtractor`
- [ ] Implement `RustImportExtractor`
- [ ] Implement `GoImportExtractor`
- [ ] Implement `CppImportExtractor`
- [ ] Unit tests for each language

**Deliverables**:
- ✅ All 6 main languages supported
- ✅ 100+ unit tests passing

### Phase 3: Advanced Features (1-2 days)
**Goal**: Edge cases and optimization

- [ ] Circular import detection
- [ ] Import distance calculation (for CallProcessor)
- [ ] Import caching (in-memory only, no disk)
- [ ] Parallel processing support
- [ ] Integration tests with DefinitionProcessor

**Deliverables**:
- ✅ Production-ready ImportProcessor
- ✅ Integration tests passing
- ✅ Ready to unblock CallProcessor

---

## 🎯 Success Criteria

1. ✅ Parse all import patterns from test suites
2. ✅ Correctly resolve local vs stdlib vs external modules
3. ✅ Create accurate IMPORTS relationships
4. ✅ Handle relative imports correctly
5. ✅ Support 6+ languages (Python, JS/TS, Java, Rust, Go, C++)
6. ✅ All unit tests passing (100+ tests)
7. ✅ No external process dependencies
8. ✅ Performance: <100ms per file
9. ✅ Ready for integration with CallProcessor

---

## 📊 Estimated Effort

| Phase | Duration | LOC (Rust) | Tests |
|-------|----------|------------|-------|
| Phase 1 | 2-3 days | 800-1000 | 50+ |
| Phase 2 | 2-3 days | 600-800 | 60+ |
| Phase 3 | 1-2 days | 200-300 | 20+ |
| **Total** | **5-8 days** | **1600-2100** | **130+** |

**Comparison with Python**:
- Python: 1,765 lines (with external tool dependencies)
- Rust: ~1,800 lines (cleaner, no external deps, type-safe)
- **30% more test coverage** in Rust

---

## ❓ Open Questions

1. **Stdlib Lists**: Do we need ALL stdlib modules or just common ones?
   - **Recommendation**: Start with top 50 most common, add more as needed

2. **External Packages**: How to handle third-party packages?
   - **Recommendation**: Mark as "external" and create ExternalPackage nodes

3. **Import Distance**: Should we calculate import distance now or in CallProcessor?
   - **Recommendation**: Basic distance in ImportProcessor, advanced in CallProcessor

4. **Caching Strategy**: Memory-only or disk-backed?
   - **Recommendation**: Memory-only for now (simpler), add disk later if needed

5. **Error Handling**: Fail fast or log and continue?
   - **Recommendation**: Log warnings for unparseable imports, continue processing

---

## 📝 Next Steps

**Decision Required**: Approve this approach before implementation.

**Questions for Review**:
1. ✅ Architecture looks good?
2. ✅ Phase 1 scope appropriate (Python + JS only)?
3. ✅ OK to skip external tool dependencies?
4. ✅ Stdlib list approach acceptable?
5. ✅ Estimated timeline reasonable?

After approval, I will:
1. Create feature branch: `feature/P2-010-import-processor-phase1`
2. Implement Phase 1 (Python + JavaScript)
3. Write comprehensive unit tests
4. Commit and move to Phase 2
