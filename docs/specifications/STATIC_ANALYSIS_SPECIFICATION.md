# Static Analysis Solution - Technical Specification
## Comprehensive Source Code Analysis Architecture

**Version**: 1.0
**Date**: 2025-12-02
**Priority**: Correctness & Completeness > Performance

---

## 📋 TABLE OF CONTENTS

1. [Executive Summary](#executive-summary)
2. [System Architecture](#system-architecture)
3. [Core Components](#core-components)
4. [AST Processing Pipeline](#ast-processing-pipeline)
5. [Relationship Resolution System](#relationship-resolution-system)
6. [Type Inference Engine](#type-inference-engine)
7. [Special Pattern Support](#special-pattern-support)
8. [Multi-Language Support](#multi-language-support)
9. [Caching Architecture](#caching-architecture)
10. [Error Handling & Recovery](#error-handling--recovery)
11. [Data Structures](#data-structures)
12. [Configuration Schema](#configuration-schema)

---

## 🎯 EXECUTIVE SUMMARY

### System Objectives

Build a static analysis engine capable of:

1. **Accurate parsing** of source code across multiple languages (Java, JavaScript, Python, C++, Go, Rust, etc.)
2. **Complete knowledge graph** construction of code structure (classes, functions, methods, variables)
3. **Precise relationship resolution** (function calls, imports, inheritance, dependencies)
4. **Cross-file type inference** with confidence scoring
5. **Complex pattern handling** (generics, lambdas, async, reflection)
6. **Graceful error recovery** when encountering syntax errors or invalid code

### Design Principles

```
CORRECTNESS > COMPLETENESS > PERFORMANCE
```

- **Correctness**: Never generate false information (minimize false positives)
- **Completeness**: Detect and report when analysis is incomplete
- **Performance**: Optimize without sacrificing accuracy

### Target Metrics

- **Parsing accuracy**: ≥ 95% (successful file parsing)
- **Call resolution accuracy**: ≥ 90% (correct call targets)
- **Type inference accuracy**: ≥ 85% (correct type inference)
- **False positive rate**: ≤ 5%
- **Pattern coverage**: ≥ 90% (supported code patterns)

---

## 🏗️ SYSTEM ARCHITECTURE

### Layered Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        INPUT LAYER                              │
│  Source Files → Language Detection → Encoding Validation        │
└────────────────────────┬────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────────┐
│                      PARSING LAYER                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │ Tree-sitter  │  │ AST Cache    │  │ Error        │         │
│  │ Parser Pool  │→ │ Manager      │→ │ Detector     │         │
│  └──────────────┘  └──────────────┘  └──────────────┘         │
└────────────────────────┬────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────────┐
│                   PROCESSING LAYER (3 Passes)                   │
│                                                                 │
│  Pass 1: Structure Identification                              │
│  ├─ Project hierarchy (folders, packages, modules)             │
│  └─ External dependencies                                      │
│                                                                 │
│  Pass 2: Definition Collection                                 │
│  ├─ Functions, classes, methods, constructors                  │
│  ├─ Variables, fields, properties                              │
│  ├─ Type declarations and generic parameters                   │
│  ├─ Import statements and mappings                             │
│  └─ Build: Function Registry + Import Mapping                  │
│                                                                 │
│  Pass 3: Relationship Resolution                               │
│  ├─ Function calls (all patterns)                              │
│  ├─ Inheritance hierarchy                                      │
│  ├─ Type references                                            │
│  └─ Cross-file dependencies                                    │
└────────────────────────┬────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────────┐
│                    ANALYSIS LAYER                               │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │ Type         │  │ Call         │  │ Confidence   │         │
│  │ Inference    │→ │ Resolution   │→ │ Scoring      │         │
│  └──────────────┘  └──────────────┘  └──────────────┘         │
└────────────────────────┬────────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────────┐
│                     STORAGE LAYER                               │
│  Knowledge Graph (Memgraph) + Metadata Store + Cache           │
└─────────────────────────────────────────────────────────────────┘
```

### Three-Pass Processing Strategy

**Critical Design Decision**: Separate definition collection from relationship resolution to enable accurate cross-file analysis.

```
Pass 1: Structure Identification
├─ Scan all folders and files
├─ Identify packages, modules
├─ Build project hierarchy
└─ Output: Project structure graph

Pass 2: Definition Collection (CRITICAL)
├─ Parse ALL files (cache ASTs)
├─ Extract ALL functions, classes, methods
├─ Build Function Registry with qualified names
├─ Build Import Mapping for each module
├─ Track class inheritance relationships
├─ Extract field/property type declarations
└─ Output: Complete symbol table (Function Registry + Import Mapping)

Pass 3: Relationship Resolution
├─ Use cached ASTs (no re-parsing)
├─ Resolve ALL function calls using complete registry
│  ├─ Phase 1: Import-based resolution (95%+ accuracy)
│  ├─ Phase 2: Type inference resolution (85%+ accuracy)
│  └─ Phase 3: Heuristic fallback (70%+ accuracy)
├─ Create CALLS relationships with confidence scores
├─ Create inheritance relationships
└─ Output: Complete relationship graph
```

**Why Three Passes?**

- **Cross-file Resolution**: Function A in File A can call Function B in File B even if File A is processed first
- **Forward References**: Functions can be called before they are defined
- **Circular Dependencies**: Files can import each other
- **Complete Context**: All symbols must be known before resolving relationships

---

## 🔧 CORE COMPONENTS

### 1. Parser Management System

```python
class ParserManagementSystem:
    """
    Comprehensive parser management with:
    - Thread-safe parser pooling
    - AST caching with intelligent eviction
    - Parse error detection and recovery
    - Encoding error handling
    - File size validation
    """

    def __init__(self):
        self.parser_pool = ThreadSafeParserPool()
        self.ast_cache = IntelligentASTCache(max_memory_mb=500)
        self.error_detector = ParseErrorDetector()
        self.encoding_handler = SafeEncodingHandler()
        self.size_validator = FileSizeValidator()
```

#### Thread-Safe Parser Pool

**Problem**: Tree-sitter Parser is not thread-safe, can cause race conditions.

**Solution**: Thread-local parser instances.

```python
class ThreadSafeParserPool:
    """Thread-local parser instances to avoid race conditions"""

    def __init__(self):
        self._local = threading.local()
        self.language_libraries = LANGUAGE_LIBRARIES

    def get_parser(self, language: str) -> Parser:
        """Get thread-local parser instance"""

        if not hasattr(self._local, "parsers"):
            self._local.parsers = {}

        if language not in self._local.parsers:
            lang_lib = self.language_libraries[language]
            parser = Parser()
            parser.set_language(Language(lang_lib()))
            self._local.parsers[language] = parser

            logger.debug(
                f"Created parser for {language} "
                f"in thread {threading.get_ident()}"
            )

        return self._local.parsers[language]

    def parse_with_timeout(
        self,
        language: str,
        source_bytes: bytes,
        timeout_ms: int = 5000
    ) -> Tree | None:
        """Parse with timeout protection"""

        parser = self.get_parser(language)

        result = [None]
        exception = [None]

        def parse_thread():
            try:
                result[0] = parser.parse(source_bytes)
            except Exception as e:
                exception[0] = e

        thread = threading.Thread(target=parse_thread, daemon=True)
        thread.start()
        thread.join(timeout=timeout_ms / 1000)

        if thread.is_alive():
            logger.error(f"Parse timeout after {timeout_ms}ms")
            return None

        if exception[0]:
            raise exception[0]

        return result[0]
```

#### Safe Encoding Handler

**Problem**: Files with different encodings (UTF-8, Latin-1, Windows-1252) crash on decode.

**Solution**: Multi-strategy encoding detection and decoding.

```python
class SafeEncodingHandler:
    """Multi-strategy encoding detection and decoding"""

    ENCODINGS = ["utf-8", "utf-8-sig", "latin-1", "cp1252", "iso-8859-1"]

    def safe_decode(
        self,
        byte_content: bytes,
        hint_encoding: str | None = None
    ) -> tuple[str, str, float]:
        """
        Returns: (decoded_text, detected_encoding, confidence)

        Strategy:
        1. Try hint_encoding first (if provided)
        2. Use chardet for detection (if confidence > 0.8)
        3. Try common encodings in order
        4. Fallback to utf-8 with error replacement
        """

        # Strategy 1: Hint encoding
        if hint_encoding:
            try:
                text = byte_content.decode(hint_encoding)
                return (text, hint_encoding, 1.0)
            except UnicodeDecodeError:
                pass

        # Strategy 2: Chardet detection
        detected = chardet.detect(byte_content)
        if detected["confidence"] > 0.8:
            try:
                text = byte_content.decode(detected["encoding"])
                return (text, detected["encoding"], detected["confidence"])
            except (UnicodeDecodeError, LookupError):
                pass

        # Strategy 3: Common encodings
        for encoding in self.ENCODINGS:
            try:
                text = byte_content.decode(encoding)
                return (text, encoding, 0.7)
            except UnicodeDecodeError:
                continue

        # Strategy 4: Fallback with replacement
        text = byte_content.decode("utf-8", errors="replace")
        logger.warning("Fallback decoding with replacement characters")
        return (text, "utf-8", 0.3)

    def safe_decode_ast_node(self, node_text: bytes | None) -> str | None:
        """Safe decode for AST node text (small chunks)"""

        if not node_text:
            return None

        try:
            return node_text.decode("utf-8")
        except UnicodeDecodeError:
            try:
                return node_text.decode("utf-8", errors="replace")
            except Exception:
                logger.error("Failed to decode node text")
                return repr(node_text)
```

#### Parse Error Detection & Recovery

**Problem**: Tree-sitter can create ASTs with ERROR nodes, but doesn't validate.

**Solution**: Comprehensive error detection with recovery strategies.

```python
class ParseErrorDetector:
    """Comprehensive parse error detection with recovery"""

    def check_parse_errors(
        self,
        tree: Tree,
        file_path: Path
    ) -> ParseResult:
        """Returns: ParseResult with error analysis"""

        root_node = tree.root_node

        if not root_node.has_error:
            return ParseResult(success=True, errors=[], confidence=1.0)

        # Deep error analysis
        errors = self._find_all_error_nodes(root_node)
        error_ratio = len(errors) / self._count_nodes(root_node)

        # Classification
        if error_ratio < 0.05:  # < 5% errors
            severity = "minor"
            can_continue = True
        elif error_ratio < 0.20:  # 5-20% errors
            severity = "moderate"
            can_continue = True  # With warnings
        else:  # > 20% errors
            severity = "severe"
            can_continue = False

        logger.warning(
            f"Parse errors in {file_path}: "
            f"{len(errors)} errors ({error_ratio:.1%}), "
            f"severity: {severity}"
        )

        # Log error details
        for error_node in errors[:10]:  # First 10
            logger.debug(
                f"  Error at {error_node.start_point}: "
                f"{self._get_error_context(error_node)}"
            )

        return ParseResult(
            success=can_continue,
            errors=errors,
            severity=severity,
            confidence=1.0 - error_ratio,
            recoverable_nodes=self._extract_valid_subtrees(root_node, errors)
        )

    def _extract_valid_subtrees(
        self,
        root_node: Node,
        error_nodes: list[Node]
    ) -> list[Node]:
        """
        Extract valid AST subtrees that don't contain errors.
        Enables partial parsing of files with syntax errors.
        """

        error_ranges = {(e.start_byte, e.end_byte) for e in error_nodes}
        valid_subtrees = []

        def traverse(node: Node):
            node_range = (node.start_byte, node.end_byte)
            has_error = any(
                self._ranges_overlap(node_range, err_range)
                for err_range in error_ranges
            )

            if not has_error:
                valid_subtrees.append(node)
            else:
                # Check children
                for child in node.children:
                    traverse(child)

        traverse(root_node)
        return valid_subtrees

@dataclass
class ParseResult:
    success: bool
    errors: list[Node]
    severity: str = "none"  # "none", "minor", "moderate", "severe"
    confidence: float = 1.0
    recoverable_nodes: list[Node] = field(default_factory=list)
```

#### Intelligent AST Cache

**Problem**: `sys.getsizeof()` doesn't accurately measure Tree-sitter node size, causing memory leaks.

**Solution**: Accurate memory estimation and smart eviction.

```python
class IntelligentASTCache:
    """AST cache with accurate memory estimation and smart eviction"""

    def __init__(self, max_memory_mb: int = 500):
        self.cache: dict[Path, CacheEntry] = {}
        self.max_memory_bytes = max_memory_mb * 1024 * 1024
        self.current_memory = 0
        self.access_order: OrderedDict[Path, float] = OrderedDict()

        # Metrics
        self.hits = 0
        self.misses = 0
        self.evictions = 0

    @dataclass
    class CacheEntry:
        ast: tuple[Node, str]  # (root_node, language)
        file_path: Path
        file_mtime: float
        cache_time: float
        estimated_size: int
        node_count: int
        access_count: int = 0
        last_access: float = field(default_factory=time.time)

    def put(self, file_path: Path, ast: tuple[Node, str]):
        """Add to cache with accurate size estimation"""

        root_node, language = ast
        node_count = self._count_nodes(root_node)
        source_size = len(root_node.text) if root_node.text else 0

        # Estimation formula:
        # - Each node: ~200 bytes (object overhead + fields)
        # - Source text: stored once
        # - Tree structure: ~50 bytes per node
        estimated_size = (node_count * 250) + source_size

        entry = CacheEntry(
            ast=ast,
            file_path=file_path,
            file_mtime=file_path.stat().st_mtime,
            cache_time=time.time(),
            estimated_size=estimated_size,
            node_count=node_count,
        )

        # Evict if necessary
        while (self.current_memory + estimated_size > self.max_memory_bytes
               and len(self.cache) > 0):
            self._evict_lru()

        self.cache[file_path] = entry
        self.current_memory += estimated_size
        self.access_order[file_path] = time.time()

    def get(self, file_path: Path) -> tuple[Node, str] | None:
        """Get from cache with staleness check"""

        if file_path not in self.cache:
            self.misses += 1
            return None

        entry = self.cache[file_path]

        # Check staleness
        if self._is_stale(entry):
            self._invalidate(file_path)
            self.misses += 1
            return None

        # Update access tracking
        entry.access_count += 1
        entry.last_access = time.time()
        self.access_order.move_to_end(file_path)

        self.hits += 1
        return entry.ast

    def _is_stale(self, entry: CacheEntry) -> bool:
        """Check if cache entry is stale based on file modification time"""

        try:
            current_mtime = entry.file_path.stat().st_mtime
            return entry.file_mtime < current_mtime
        except OSError:
            return True  # File deleted

    def _evict_lru(self):
        """Evict least recently used entry"""

        if not self.access_order:
            return

        lru_path, _ = self.access_order.popitem(last=False)
        entry = self.cache.pop(lru_path)
        self.current_memory -= entry.estimated_size
        self.evictions += 1

        logger.debug(
            f"Evicted {lru_path} "
            f"(size: {entry.estimated_size / 1024:.1f}KB, "
            f"nodes: {entry.node_count}, "
            f"accesses: {entry.access_count})"
        )

    def _count_nodes(self, node: Node) -> int:
        """Recursively count all nodes in AST"""

        count = 1
        for child in node.children:
            count += self._count_nodes(child)
        return count

    def get_metrics(self) -> dict:
        """Cache performance metrics"""

        total_accesses = self.hits + self.misses
        hit_rate = self.hits / total_accesses if total_accesses > 0 else 0

        return {
            "hit_rate": hit_rate,
            "hits": self.hits,
            "misses": self.misses,
            "evictions": self.evictions,
            "current_entries": len(self.cache),
            "current_memory_mb": self.current_memory / (1024 * 1024),
            "max_memory_mb": self.max_memory_bytes / (1024 * 1024),
        }
```

#### File Size Validator

**Problem**: Very large files can cause memory issues.

**Solution**: Validate and handle large files appropriately.

```python
class FileSizeValidator:
    """Validate and handle large files"""

    MAX_FILE_SIZE_MB = 10
    WARN_FILE_SIZE_MB = 5

    def validate_file(self, file_path: Path) -> ValidationResult:
        """Validate file size and provide recommendations"""

        try:
            file_size = file_path.stat().st_size
            size_mb = file_size / (1024 * 1024)

            if size_mb > self.MAX_FILE_SIZE_MB:
                return ValidationResult(
                    valid=False,
                    reason=f"File too large: {size_mb:.1f}MB (max: {self.MAX_FILE_SIZE_MB}MB)",
                    recommendation="Skip or use streaming parser"
                )

            if size_mb > self.WARN_FILE_SIZE_MB:
                logger.warning(f"Large file: {file_path} ({size_mb:.1f}MB)")
                return ValidationResult(
                    valid=True,
                    warning=f"Large file may impact performance: {size_mb:.1f}MB"
                )

            return ValidationResult(valid=True)

        except OSError as e:
            return ValidationResult(
                valid=False,
                reason=f"Cannot access file: {e}"
            )

@dataclass
class ValidationResult:
    valid: bool
    reason: str = ""
    warning: str = ""
    recommendation: str = ""
```

### 2. Function Registry & Import Mapping

#### Enhanced Function Registry Trie

**Core Data Structure**: Central lookup table for all definitions in codebase.

```python
class EnhancedFunctionRegistryTrie:
    """
    Optimized trie with multiple index structures for fast lookups

    Complexity:
    - Insert: O(k) where k = parts in qualified name
    - Exact lookup: O(1) via dict
    - Suffix lookup: O(1) via suffix index
    - Prefix lookup: O(1) via prefix index
    """

    def __init__(self):
        # Primary storage
        self._entries: dict[str, FunctionInfo] = {}

        # Indexes for fast lookups
        self._suffix_index: dict[str, set[str]] = defaultdict(set)
        self._prefix_index: dict[str, set[str]] = defaultdict(set)
        self._simple_name_index: dict[str, set[str]] = defaultdict(set)

    def insert(self, qn: str, info: FunctionInfo):
        """Insert with multiple indexes"""

        # Primary storage
        self._entries[qn] = info

        # Build suffix index (all suffixes)
        parts = qn.split(".")
        for i in range(len(parts)):
            suffix = ".".join(parts[i:])
            self._suffix_index[suffix].add(qn)

        # Build prefix index (all prefixes)
        for i in range(1, len(parts) + 1):
            prefix = ".".join(parts[:i])
            self._prefix_index[prefix].add(qn)

        # Build simple name index (last part only)
        simple_name = parts[-1]
        self._simple_name_index[simple_name].add(qn)

    def find_by_qualified_name(self, qn: str) -> FunctionInfo | None:
        """O(1) exact lookup"""
        return self._entries.get(qn)

    def find_by_suffix(self, suffix: str) -> list[FunctionInfo]:
        """O(1) suffix lookup using index"""
        qns = self._suffix_index.get(suffix, set())
        return [self._entries[qn] for qn in qns]

    def find_by_prefix(self, prefix: str) -> list[FunctionInfo]:
        """O(1) prefix lookup using index"""
        qns = self._prefix_index.get(prefix, set())
        return [self._entries[qn] for qn in qns]

    def find_by_simple_name(self, name: str) -> list[FunctionInfo]:
        """O(1) simple name lookup"""
        qns = self._simple_name_index.get(name, set())
        return [self._entries[qn] for qn in qns]

    def find_in_package(self, package: str, name: str) -> list[FunctionInfo]:
        """Find functions by name within specific package"""

        possible_qn = f"{package}.{name}"

        # Exact match
        if possible_qn in self._entries:
            return [self._entries[possible_qn]]

        # Partial match (name in any subpackage)
        prefix_matches = self.find_by_prefix(package)
        return [
            info for info in prefix_matches
            if info.qualified_name.endswith(f".{name}")
        ]

@dataclass
class FunctionInfo:
    """Complete function/method metadata"""

    qualified_name: str
    entity_type: str  # "Function", "Method", "Constructor"
    file_path: Path
    start_line: int
    end_line: int

    # Signature
    parameters: list[Parameter]
    return_type: str | None
    generic_params: list[str]

    # Modifiers
    modifiers: set[str]  # static, async, private, abstract, etc.
    decorators: list[str]

    # Context
    parent_class: str | None
    module: str

    # Metadata
    docstring: str | None
    complexity: int
    lines_of_code: int

@dataclass
class Parameter:
    name: str
    type: str | None
    default_value: str | None
    is_varargs: bool
```

#### Import Mapping System

**Purpose**: Track all import relationships for accurate resolution.

```python
class ImportMapping:
    """
    Comprehensive import tracking system

    Tracks:
    - Direct imports (from X import Y)
    - Aliased imports (import X as Y)
    - Wildcard imports (from X import *)
    - Module imports (import X)
    """

    def __init__(self):
        # module_qn -> {local_name -> imported_qn}
        self.import_mapping: dict[str, dict[str, str]] = {}

        # module_qn -> [wildcard_package_qn]
        self.wildcard_imports: dict[str, list[str]] = {}

        # module_qn -> [external_package_qn]
        self.external_imports: dict[str, list[str]] = {}

    def add_import(
        self,
        module_qn: str,
        local_name: str,
        imported_qn: str,
        is_wildcard: bool = False
    ):
        """Add import mapping"""

        if module_qn not in self.import_mapping:
            self.import_mapping[module_qn] = {}

        if is_wildcard:
            if module_qn not in self.wildcard_imports:
                self.wildcard_imports[module_qn] = []
            self.wildcard_imports[module_qn].append(imported_qn)
        else:
            self.import_mapping[module_qn][local_name] = imported_qn

    def get_imports(self, module_qn: str) -> dict[str, str]:
        """Get all imports for a module"""
        return self.import_mapping.get(module_qn, {})

    def get_wildcard_imports(self, module_qn: str) -> list[str]:
        """Get wildcard imports for a module"""
        return self.wildcard_imports.get(module_qn, [])

    def resolve_import(
        self,
        module_qn: str,
        local_name: str
    ) -> str | None:
        """
        Resolve local name to qualified name via imports

        Returns:
        - Qualified name if found in imports
        - None if not found
        """

        import_map = self.get_imports(module_qn)

        # Direct import
        if local_name in import_map:
            return import_map[local_name]

        # Wildcard imports
        for wildcard_qn in self.get_wildcard_imports(module_qn):
            possible_qn = f"{wildcard_qn}.{local_name}"
            # Note: Need to verify in function registry
            return possible_qn

        return None
```

---

## 🔄 RELATIONSHIP RESOLUTION SYSTEM

### Multi-Phase Call Resolution

**Architecture**: Three-phase resolution strategy with confidence scoring.

```python
class MultiPhaseCallResolver:
    """
    Comprehensive call resolution with confidence scoring

    Phases:
    1. Import-based resolution (95%+ accuracy)
    2. Type inference resolution (85%+ accuracy)
    3. Heuristic fallback (70%+ accuracy)
    """

    def __init__(
        self,
        function_registry: EnhancedFunctionRegistryTrie,
        import_mapping: ImportMapping,
        type_inference: UnifiedTypeInferenceEngine,
        min_confidence: float = 0.5
    ):
        self.function_registry = function_registry
        self.import_mapping = import_mapping
        self.type_inference = type_inference
        self.min_confidence = min_confidence

    def resolve_call(
        self,
        call_node: Node,
        caller_context: CallerContext
    ) -> ResolutionResult | None:
        """
        Main resolution entry point

        Returns:
        - ResolutionResult with confidence score if resolved
        - None if resolution fails
        """

        # Extract call information from AST
        call_info = self._extract_call_info(call_node, caller_context.language)

        # Phase 1: Import-based resolution
        result = self._phase1_import_based(call_info, caller_context)
        if result and result.confidence >= self.min_confidence:
            return result

        # Phase 2: Type inference resolution
        result = self._phase2_type_inference(call_info, caller_context)
        if result and result.confidence >= self.min_confidence:
            return result

        # Phase 3: Heuristic fallback
        result = self._phase3_heuristic(call_info, caller_context)
        if result and result.confidence >= self.min_confidence:
            return result

        # Failed to resolve
        self._log_resolution_failure(call_info, caller_context)
        return None
```

#### Phase 1: Import-Based Resolution

**Strategy**: Use import statements for 100% accurate resolution.

```python
def _phase1_import_based(
    self,
    call_info: CallInfo,
    context: CallerContext
) -> ResolutionResult | None:
    """
    Phase 1: Import-based resolution (95%+ accuracy)

    Strategies:
    1a. Direct import resolution (import foo)
    1b. Qualified call resolution (Class.method, obj.method)
    1c. Wildcard import resolution (from package import *)
    """

    module_qn = context.module_qualified_name
    import_map = self.import_mapping.get_imports(module_qn)

    if not import_map:
        return None

    # Strategy 1a: Direct import
    if call_info.is_simple_call:
        if call_info.name in import_map:
            imported_qn = import_map[call_info.name]

            # Verify in registry
            func_info = self.function_registry.find_by_qualified_name(imported_qn)
            if func_info:
                return ResolutionResult(
                    callee_qn=imported_qn,
                    callee_type=func_info.entity_type,
                    confidence=0.98,
                    method="import_direct",
                    func_info=func_info
                )

    # Strategy 1b: Qualified calls (Class.method, module.function)
    if call_info.is_qualified_call:
        result = self._resolve_qualified_call(call_info, import_map, context)
        if result:
            result.method = "import_qualified"
            result.confidence = 0.95
            return result

    # Strategy 1c: Wildcard imports
    wildcard_qns = self.import_mapping.get_wildcard_imports(module_qn)
    for wildcard_qn in wildcard_qns:
        possible_qn = f"{wildcard_qn}.{call_info.name}"
        func_info = self.function_registry.find_by_qualified_name(possible_qn)
        if func_info:
            return ResolutionResult(
                callee_qn=possible_qn,
                callee_type=func_info.entity_type,
                confidence=0.90,
                method="import_wildcard",
                func_info=func_info
            )

    return None
```

#### Phase 2: Type Inference Resolution

**Strategy**: Infer object types and resolve methods.

```python
def _phase2_type_inference(
    self,
    call_info: CallInfo,
    context: CallerContext
) -> ResolutionResult | None:
    """
    Phase 2: Type inference-based resolution (85%+ accuracy)

    Strategies:
    2a. Instance method calls (obj.method)
    2b. Static method calls (Class.method)
    2c. Chained method calls (obj.method1().method2())
    """

    # Strategy 2a: Instance methods
    if call_info.object_name:
        # Infer object type
        type_info = self.type_inference.infer_type(
            call_info.object_name,
            context
        )

        if type_info:
            # Find method in class
            method_qn = f"{type_info.qualified_name}.{call_info.method_name}"
            func_info = self.function_registry.find_by_qualified_name(method_qn)

            if func_info:
                return ResolutionResult(
                    callee_qn=method_qn,
                    callee_type="Method",
                    confidence=type_info.confidence * 0.95,
                    method="type_inference_instance",
                    func_info=func_info,
                    type_info=type_info
                )

            # Try inherited methods
            inherited_result = self._resolve_inherited_method(
                type_info.qualified_name,
                call_info.method_name,
                context
            )
            if inherited_result:
                inherited_result.confidence *= type_info.confidence
                return inherited_result

    # Strategy 2b: Static methods
    if call_info.is_static_call:
        class_name = call_info.class_name
        import_map = self.import_mapping.get_imports(context.module_qualified_name)

        if class_name in import_map:
            class_qn = import_map[class_name]
            method_qn = f"{class_qn}.{call_info.method_name}"

            func_info = self.function_registry.find_by_qualified_name(method_qn)
            if func_info and "static" in func_info.modifiers:
                return ResolutionResult(
                    callee_qn=method_qn,
                    callee_type="Method",
                    confidence=0.92,
                    method="type_inference_static",
                    func_info=func_info
                )

    # Strategy 2c: Method chaining
    if call_info.is_chained_call:
        result = self._resolve_chained_call(call_info, context)
        if result:
            result.method = "type_inference_chained"
            return result

    return None
```

#### Phase 3: Heuristic Fallback

**Strategy**: Use proximity and naming heuristics when imports/types are unavailable.

```python
def _phase3_heuristic(
    self,
    call_info: CallInfo,
    context: CallerContext
) -> ResolutionResult | None:
    """
    Phase 3: Heuristic fallback (70%+ accuracy)

    Strategies:
    3a. Same-module resolution
    3b. Shortest qualified name match
    3c. Package proximity scoring
    """

    # Strategy 3a: Same module
    same_module_qn = f"{context.module_qualified_name}.{call_info.name}"
    func_info = self.function_registry.find_by_qualified_name(same_module_qn)
    if func_info:
        return ResolutionResult(
            callee_qn=same_module_qn,
            callee_type=func_info.entity_type,
            confidence=0.75,
            method="heuristic_same_module",
            func_info=func_info
        )

    # Strategy 3b: Find all matches by simple name
    candidates = self.function_registry.find_by_simple_name(call_info.name)

    if not candidates:
        return None

    # Strategy 3c: Score candidates by proximity
    scored_candidates = []
    for candidate in candidates:
        score = self._calculate_proximity_score(
            candidate.qualified_name,
            context.module_qualified_name
        )
        scored_candidates.append((score, candidate))

    # Sort by score (descending)
    scored_candidates.sort(key=lambda x: x[0], reverse=True)

    # Log ambiguous resolutions
    if len(scored_candidates) > 1:
        logger.warning(
            f"Ambiguous call resolution for '{call_info.name}': "
            f"found {len(scored_candidates)} candidates"
        )
        for score, candidate in scored_candidates[:5]:
            logger.debug(
                f"  Candidate: {candidate.qualified_name} (score: {score:.2f})"
            )

    best_score, best_candidate = scored_candidates[0]

    # Confidence based on score and uniqueness
    confidence = best_score * 0.7
    if len(scored_candidates) == 1:
        confidence = 0.80  # More confident if unique match

    return ResolutionResult(
        callee_qn=best_candidate.qualified_name,
        callee_type=best_candidate.entity_type,
        confidence=confidence,
        method="heuristic_proximity",
        func_info=best_candidate,
        alternatives=[c.qualified_name for _, c in scored_candidates[1:6]]
    )

def _calculate_proximity_score(
    self,
    candidate_qn: str,
    caller_module_qn: str
) -> float:
    """
    Calculate proximity score based on package structure

    Scoring factors:
    - Same package: +0.5
    - Common ancestor depth: +0.1 per level
    - Edit distance penalty: -0.05 per edit
    """

    caller_parts = caller_module_qn.split(".")
    candidate_parts = candidate_qn.split(".")

    score = 0.0

    # Same package
    if caller_parts[:-1] == candidate_parts[:-1]:
        score += 0.5

    # Common ancestor depth
    common_depth = 0
    for i in range(min(len(caller_parts), len(candidate_parts))):
        if caller_parts[i] == candidate_parts[i]:
            common_depth += 1
        else:
            break
    score += common_depth * 0.1

    # Edit distance penalty
    edit_distance = self._levenshtein_distance(
        caller_module_qn,
        ".".join(candidate_parts[:-1])
    )
    score -= edit_distance * 0.05

    # Normalize to [0, 1]
    return max(0.0, min(1.0, score))
```

### Resolution Result Structure

```python
@dataclass
class ResolutionResult:
    """Complete resolution result with metadata"""

    callee_qn: str
    callee_type: str
    confidence: float  # 0.0 to 1.0
    method: str  # Resolution method used

    # Additional info
    func_info: FunctionInfo
    type_info: TypeInfo | None = None

    # Alternatives (for ambiguous resolutions)
    alternatives: list[str] = field(default_factory=list)

    # Metadata
    resolution_time_ms: float = 0.0
    cache_hit: bool = False

@dataclass
class CallerContext:
    """Context information for call resolution"""

    module_qualified_name: str
    language: str
    file_path: Path
    local_var_types: dict[str, TypeInfo]
    class_context: str | None = None
    function_context: str | None = None
```

---

## 🧬 TYPE INFERENCE ENGINE

### Unified Type Inference

**Purpose**: Cross-language type inference for accurate method resolution.

```python
class UnifiedTypeInferenceEngine:
    """
    Multi-language type inference system

    Capabilities:
    - Variable type tracking
    - Expression type inference
    - Generic/template parameter substitution
    - Return type extraction from AST
    - Inheritance-aware type resolution
    """

    def __init__(
        self,
        function_registry: EnhancedFunctionRegistryTrie,
        import_mapping: ImportMapping
    ):
        self.function_registry = function_registry
        self.import_mapping = import_mapping

        # Language-specific engines
        self.language_engines = {
            "java": JavaTypeInferenceEngine(self),
            "javascript": JavaScriptTypeInferenceEngine(self),
            "python": PythonTypeInferenceEngine(self),
            "cpp": CppTypeInferenceEngine(self),
        }

    def infer_type(
        self,
        expr: str | Node,
        context: CallerContext
    ) -> TypeInfo | None:
        """
        Infer type of expression

        Returns:
        - TypeInfo with confidence score
        - None if type cannot be inferred
        """

        # Delegate to language-specific engine
        engine = self.language_engines.get(context.language)
        if not engine:
            logger.warning(f"No type inference engine for {context.language}")
            return None

        return engine.infer_type(expr, context)

    def build_variable_type_map(
        self,
        function_node: Node,
        context: CallerContext
    ) -> dict[str, TypeInfo]:
        """
        Build map of variable names to types within a function

        Analyzes:
        - Variable declarations with explicit types
        - Variable assignments with type inference
        - Function parameters
        - Field references
        """

        engine = self.language_engines.get(context.language)
        if not engine:
            return {}

        return engine.build_variable_type_map(function_node, context)

@dataclass
class TypeInfo:
    """Complete type information"""

    qualified_name: str
    simple_name: str
    confidence: float  # 0.0 to 1.0

    # Generic/template info
    generic_params: list[str] = field(default_factory=list)
    is_generic: bool = False

    # Context
    is_async: bool = False
    is_nullable: bool = False

    # Source
    inferred_from: str = "unknown"  # "declaration", "inference", "heuristic"
    source_location: tuple[int, int] | None = None
```

### Generic Type Tracking

**Problem**: Generic types (List&lt;User&gt;, Map&lt;String, Service&gt;) lose type information.

**Solution**: Track generic parameters through code flow.

```python
class GenericTypeTracker:
    """Track generic type parameters through code"""

    def __init__(self):
        # variable_name -> GenericType
        self.variable_types: dict[str, GenericType] = {}

    @dataclass
    class GenericType:
        base_type: str  # "List", "Map", etc.
        type_params: list[str]  # ["User"], ["String", "Service"]
        qualified_name: str  # "java.util.List"

    def track_variable_declaration(
        self,
        var_decl_node: Node,
        context: CallerContext
    ):
        """
        Extract generic type from variable declaration

        Example: List<User> users = new ArrayList<>();
        """

        type_node = var_decl_node.child_by_field_name("type")
        name_node = var_decl_node.child_by_field_name("name")

        if not (type_node and name_node):
            return

        var_name = safe_decode_text(name_node)
        generic_type = self._parse_generic_type(type_node, context)

        if generic_type:
            self.variable_types[var_name] = generic_type

    def _parse_generic_type(
        self,
        type_node: Node,
        context: CallerContext
    ) -> GenericType | None:
        """
        Parse: List<User> or Map<String, Service>

        Tree-sitter structure:
        generic_type
          type: type_identifier "List"
          type_arguments
            type_argument: type_identifier "User"
        """

        if type_node.type != "generic_type":
            return None

        # Extract base type
        base_type_node = type_node.child_by_field_name("type")
        base_type = safe_decode_text(base_type_node)

        # Extract type arguments
        type_args_node = type_node.child_by_field_name("type_arguments")
        type_params = []

        if type_args_node:
            for child in type_args_node.named_children:
                if child.type == "type_argument":
                    param_type = safe_decode_text(child)
                    type_params.append(param_type)

        # Resolve base type to qualified name
        base_qn = self._resolve_type_name(base_type, context)

        return GenericType(
            base_type=base_type,
            type_params=type_params,
            qualified_name=base_qn
        )

    def resolve_generic_method_call(
        self,
        object_name: str,
        method_name: str,
        context: CallerContext
    ) -> ResolutionResult | None:
        """
        Resolve method call on generic type with parameter substitution

        Example: users.get(0).getName()
        - users: List<User>
        - users.get(0) returns User (not T)
        - User.getName() can be resolved
        """

        if object_name not in self.variable_types:
            return None

        generic_type = self.variable_types[object_name]

        # Find method in base type
        method_qn = f"{generic_type.qualified_name}.{method_name}"
        func_info = self.function_registry.find_by_qualified_name(method_qn)

        if not func_info:
            return None

        # Check if method returns generic parameter (T, E, K, V)
        if func_info.return_type and func_info.return_type in func_info.generic_params:
            # Find which generic parameter
            param_index = func_info.generic_params.index(func_info.return_type)

            # Substitute with actual type
            if param_index < len(generic_type.type_params):
                actual_type = generic_type.type_params[param_index]

                return ResolutionResult(
                    callee_qn=method_qn,
                    return_type=actual_type,  # User, not T
                    confidence=0.90,
                    method="generic_substitution"
                )

        return ResolutionResult(
            callee_qn=method_qn,
            confidence=0.85,
            method="generic_base"
        )
```

---

## 🎭 SPECIAL PATTERN SUPPORT

### Pattern Coverage Matrix

| Pattern | Java | JS/TS | Python | C++ | Priority |
|---------|------|-------|--------|-----|----------|
| **Basic Patterns** |
| Static method calls | ✅ 95% | ✅ 95% | ✅ 95% | ✅ 90% | P0 |
| Instance method calls | ✅ 95% | ✅ 95% | ✅ 95% | ✅ 85% | P0 |
| Constructor calls | ✅ 90% | ✅ 90% | ✅ 90% | ⚠️ 70% | P0 |
| **Chaining & Composition** |
| `new Class().method()` | ⚠️ 70% | ⚠️ 70% | N/A | ⚠️ 60% | P1 |
| Method chaining | ⚠️ 70% | ⚠️ 70% | ⚠️ 70% | ⚠️ 60% | P1 |
| **Modern Features** |
| Method references (::) | ❌ 0% | N/A | N/A | N/A | P1 |
| Lambda/closures | ⚠️ 50% | ⚠️ 50% | ⚠️ 50% | ⚠️ 40% | P1 |
| Async/await | ⚠️ 40% | ⚠️ 40% | ⚠️ 40% | N/A | P2 |
| Callbacks | ⚠️ 30% | ⚠️ 30% | ⚠️ 30% | ⚠️ 25% | P1 |
| **Advanced** |
| Generics/Templates | ❌ 0% | ⚠️ 60% | N/A | ❌ 0% | P1 |
| Operator overloading | N/A | N/A | ❌ 0% | ✅ 80% | P2 |
| Magic methods | N/A | N/A | ⚠️ 40% | N/A | P2 |
| Reflection | ❌ 0% | ❌ 0% | ❌ 0% | ❌ 0% | P3 |

**Legend**: ✅ 80%+ | ⚠️ 30-79% | ❌ 0-29%

### Critical Pattern Implementations

#### 1. Constructor + Method Chaining

```python
class ConstructorChainingResolver:
    """Handle: new Class().method() patterns"""

    def resolve(self, call_node: Node, context: Context) -> Resolution | None:
        """
        Resolve constructor chaining pattern

        AST structure:
        method_invocation
          object: object_creation_expression
            type: type_identifier "ClassName"
          name: identifier "methodName"
        """

        object_node = call_node.child_by_field_name("object")

        if object_node and object_node.type == "object_creation_expression":
            # Extract class name
            type_node = object_node.child_by_field_name("type")
            if type_node:
                class_name = safe_decode_text(type_node)

                # Resolve class to qualified name
                class_qn = self._resolve_class_name(class_name, context)

                # Extract method name
                method_name = safe_decode_text(
                    call_node.child_by_field_name("name")
                )

                # Build method qualified name
                method_qn = f"{class_qn}.{method_name}"

                # Verify in registry
                func_info = self.function_registry.find_by_qualified_name(method_qn)

                if func_info:
                    return Resolution(
                        callee_qn=method_qn,
                        confidence=0.92,
                        method="constructor_chaining"
                    )

        return None
```

#### 2. Method References (Java 8+)

```python
class MethodReferenceResolver:
    """Handle Java method references: Class::method"""

    def process_method_reference(
        self,
        ref_node: Node,
        context: Context
    ) -> Resolution | None:
        """
        Handle:
        - Static: Class::staticMethod
        - Instance: instance::method
        - Constructor: Class::new
        """

        object_node = ref_node.child_by_field_name("object")
        method_node = ref_node.child_by_field_name("name")

        if not (object_node and method_node):
            return None

        object_name = safe_decode_text(object_node)
        method_name = safe_decode_text(method_node)

        # Constructor reference (Class::new)
        if method_name == "new":
            class_qn = self._resolve_class_name(object_name, context)
            constructor_qn = f"{class_qn}.<init>"

            func_info = self.function_registry.find_by_qualified_name(constructor_qn)
            if func_info:
                return Resolution(
                    callee_qn=constructor_qn,
                    confidence=0.95,
                    method="method_reference_constructor"
                )

        # Check if object is a class name (static reference)
        import_map = self.import_mapping.get_imports(context.module_qualified_name)

        if object_name in import_map:
            # Static method reference
            class_qn = import_map[object_name]
            method_qn = f"{class_qn}.{method_name}"

            func_info = self.function_registry.find_by_qualified_name(method_qn)
            if func_info and "static" in func_info.modifiers:
                return Resolution(
                    callee_qn=method_qn,
                    confidence=0.95,
                    method="method_reference_static"
                )

        # Instance method reference
        type_info = self.type_inference.infer_type(object_name, context)
        if type_info:
            method_qn = f"{type_info.qualified_name}.{method_name}"

            func_info = self.function_registry.find_by_qualified_name(method_qn)
            if func_info:
                return Resolution(
                    callee_qn=method_qn,
                    confidence=type_info.confidence * 0.92,
                    method="method_reference_instance"
                )

        return None
```

#### 3. Callback Method Tracking

```python
class CallbackMethodTracker:
    """Track method calls inside callback functions"""

    def process_callback_body(
        self,
        callback_node: Node,
        callback_qn: str,
        context: Context
    ):
        """
        Find all method calls inside callback and create CALLS relationships

        Example:
        button.addEventListener('click', function(event) {
            this.handleClick(event);  // ← Track this call
            service.logEvent(event);   // ← And this call
        });
        """

        # Find all call expressions in callback body
        call_nodes = self._find_all_calls_in_subtree(callback_node)

        for call_node in call_nodes:
            # Resolve each call
            resolution = self.call_resolver.resolve_call(call_node, context)

            if resolution:
                # Create CALLS relationship from callback to callee
                self.create_call_relationship(
                    caller_qn=callback_qn,
                    callee_qn=resolution.callee_qn,
                    confidence=resolution.confidence
                )
            else:
                logger.warning(
                    f"Unresolved call in callback {callback_qn}: "
                    f"{safe_decode_text(call_node)}"
                )

    def _find_all_calls_in_subtree(self, node: Node) -> list[Node]:
        """Recursively find all call expressions"""

        calls = []

        if node.type in ["call_expression", "method_invocation"]:
            calls.append(node)

        for child in node.named_children:
            calls.extend(self._find_all_calls_in_subtree(child))

        return calls
```

#### 4. Python Magic Methods

```python
class PythonMagicMethodResolver:
    """Resolve Python magic methods from operators"""

    BINARY_OPERATORS = {
        "+": "__add__",
        "-": "__sub__",
        "*": "__mul__",
        "/": "__truediv__",
        "==": "__eq__",
        "!=": "__ne__",
        "<": "__lt__",
        # ... etc
    }

    BUILTIN_FUNCTIONS = {
        "str": "__str__",
        "len": "__len__",
        "int": "__int__",
        "iter": "__iter__",
        # ... etc
    }

    def resolve_binary_operator(
        self,
        operator_node: Node,
        context: Context
    ) -> Resolution | None:
        """
        Resolve: a + b → a.__add__(b)
        """

        operator = safe_decode_text(
            operator_node.child_by_field_name("operator")
        )

        if operator not in self.BINARY_OPERATORS:
            return None

        magic_method = self.BINARY_OPERATORS[operator]

        # Get left operand
        left_node = operator_node.child_by_field_name("left")

        # Infer left type
        left_type = self.type_inference.infer_type(
            safe_decode_text(left_node),
            context
        )

        if left_type:
            method_qn = f"{left_type.qualified_name}.{magic_method}"

            func_info = self.function_registry.find_by_qualified_name(method_qn)
            if func_info:
                return Resolution(
                    callee_qn=method_qn,
                    confidence=left_type.confidence * 0.95,
                    method="magic_method_binary"
                )

        return None

    def resolve_builtin_call(
        self,
        call_node: Node,
        context: Context
    ) -> Resolution | None:
        """
        Resolve: str(obj) → obj.__str__()
        """

        func_name = safe_decode_text(
            call_node.child_by_field_name("function")
        )

        if func_name not in self.BUILTIN_FUNCTIONS:
            return None

        magic_method = self.BUILTIN_FUNCTIONS[func_name]

        # Get first argument
        args_node = call_node.child_by_field_name("arguments")
        if not args_node or len(args_node.named_children) == 0:
            return None

        first_arg = args_node.named_children[0]

        # Infer argument type
        arg_type = self.type_inference.infer_type(
            safe_decode_text(first_arg),
            context
        )

        if arg_type:
            method_qn = f"{arg_type.qualified_name}.{magic_method}"

            func_info = self.function_registry.find_by_qualified_name(method_qn)
            if func_info:
                return Resolution(
                    callee_qn=method_qn,
                    confidence=arg_type.confidence * 0.92,
                    method="magic_method_builtin"
                )

        return None
```

---

## 🗂️ MULTI-LANGUAGE SUPPORT

### Multi-Processor Architecture

**Design Philosophy**: Support custom processors per language with flexible routing based on file paths, patterns, and content.

```
┌─────────────────────────────────────────────────────────────────┐
│                   Processor Router                              │
│  File Path → Match Rules → Select Processor → Process           │
└────────────────────────┬────────────────────────────────────────┘
                         │
        ┌────────────────┴────────────────┐
        │                                 │
        ▼                                 ▼
┌──────────────────┐            ┌──────────────────┐
│ Default          │            │ Specialized      │
│ Processors       │            │ Processors       │
│                  │            │                  │
│ - JavaProcessor  │            │ - ConfigProc     │
│ - PythonProc     │            │ - SpringProc     │
│ - JSProcessor    │            │ - DjangoProc     │
└──────────────────┘            └──────────────────┘
```

### Processor Selection Strategy

```python
class ProcessorRouter:
    """
    Route files to appropriate processors based on:
    - File extension
    - File path patterns (glob)
    - File name patterns (regex)
    - Directory location
    - File content analysis (optional)
    """

    def __init__(self):
        self.processors: dict[str, BaseProcessor] = {}
        self.routing_rules: list[RoutingRule] = []
        self.default_processors: dict[str, BaseProcessor] = {}

    def register_processor(
        self,
        processor_id: str,
        processor: BaseProcessor,
        is_default: bool = False
    ):
        """Register a processor"""

        self.processors[processor_id] = processor

        if is_default:
            # Default processor for a language
            self.default_processors[processor.language] = processor

    def add_routing_rule(self, rule: RoutingRule):
        """
        Add routing rule with priority

        Rules are evaluated in priority order (higher number = higher priority)
        """

        self.routing_rules.append(rule)
        # Sort by priority (descending)
        self.routing_rules.sort(key=lambda r: r.priority, reverse=True)

    def select_processor(
        self,
        file_path: Path
    ) -> tuple[BaseProcessor | None, str]:
        """
        Select appropriate processor for file

        Returns:
        - (processor, reason) if match found
        - (None, "no match") if no processor found
        """

        # Evaluate routing rules in priority order
        for rule in self.routing_rules:
            if rule.matches(file_path):
                processor = self.processors.get(rule.processor_id)
                if processor:
                    return (processor, f"matched rule: {rule.description}")

        # Fallback to default processor based on extension
        language = self._detect_language(file_path)
        if language and language in self.default_processors:
            return (
                self.default_processors[language],
                f"default processor for {language}"
            )

        return (None, "no matching processor")

    def _detect_language(self, file_path: Path) -> str | None:
        """Detect language from file extension"""

        ext = file_path.suffix.lower()
        extension_map = {
            ".java": "java",
            ".py": "python",
            ".js": "javascript",
            ".ts": "typescript",
            ".cpp": "cpp",
            ".c": "c",
            ".go": "go",
            ".rs": "rust",
            # Config files
            ".yml": "yaml",
            ".yaml": "yaml",
            ".json": "json",
            ".xml": "xml",
            ".toml": "toml",
        }
        return extension_map.get(ext)

@dataclass
class RoutingRule:
    """
    Routing rule to select processor based on file characteristics

    Priority:
    - Higher number = higher priority
    - Rules with same priority evaluated in definition order
    """

    rule_id: str
    processor_id: str
    priority: int  # 0-100, default: 50
    description: str

    # Match conditions (ANY of these can trigger match)
    path_pattern: str | None = None  # Glob pattern
    name_pattern: str | None = None  # Regex pattern
    directory_contains: str | None = None  # Path contains this string
    content_pattern: str | None = None  # Regex to match file content
    custom_matcher: Callable[[Path], bool] | None = None

    def matches(self, file_path: Path) -> bool:
        """Check if file matches this rule"""

        # Path pattern (glob)
        if self.path_pattern:
            if file_path.match(self.path_pattern):
                return True

        # Name pattern (regex)
        if self.name_pattern:
            import re
            if re.search(self.name_pattern, file_path.name):
                return True

        # Directory contains
        if self.directory_contains:
            if self.directory_contains in str(file_path):
                return True

        # Content pattern (requires reading file)
        if self.content_pattern:
            if self._matches_content(file_path):
                return True

        # Custom matcher function
        if self.custom_matcher:
            try:
                return self.custom_matcher(file_path)
            except Exception as e:
                logger.error(f"Custom matcher failed for {file_path}: {e}")
                return False

        return False

    def _matches_content(self, file_path: Path) -> bool:
        """Check if file content matches pattern"""

        try:
            # Read first 1KB for performance
            content = file_path.read_text(encoding="utf-8")[:1024]
            import re
            return bool(re.search(self.content_pattern, content))
        except Exception:
            return False
```

### Specialized Processor Examples

#### 1. Spring Framework Configuration Processor

```python
class SpringConfigProcessor(BaseProcessor):
    """
    Specialized processor for Spring Framework configuration files

    Handles:
    - application.properties
    - application.yml
    - @Configuration classes
    - Bean definitions
    """

    language = "java"
    processor_type = "spring_config"

    def process_file(
        self,
        file_path: Path,
        ast: tuple[Node, str]
    ) -> ProcessingResult:
        """
        Extract Spring-specific metadata

        Creates special nodes:
        - SpringBean (with dependencies)
        - SpringProperty (configuration)
        - SpringComponent (auto-discovered beans)
        """

        root_node, language = ast

        # Extract @Configuration classes
        config_classes = self._extract_config_classes(root_node)

        # Extract @Bean methods
        bean_definitions = self._extract_bean_definitions(root_node)

        # Extract @Autowired dependencies
        dependencies = self._extract_autowired_dependencies(root_node)

        return ProcessingResult(
            nodes=[*config_classes, *bean_definitions],
            relationships=dependencies,
            metadata={
                "framework": "spring",
                "config_type": self._detect_config_type(file_path),
            }
        )

    def _detect_config_type(self, file_path: Path) -> str:
        """Detect type of Spring config file"""

        name = file_path.name
        if name.startswith("application"):
            return "application_config"
        elif "@Configuration" in file_path.read_text():
            return "java_config"
        else:
            return "component"
```

#### 2. Django Settings Processor

```python
class DjangoSettingsProcessor(BaseProcessor):
    """
    Specialized processor for Django settings files

    Handles:
    - settings.py
    - Django app configurations
    - Middleware definitions
    - Database configurations
    """

    language = "python"
    processor_type = "django_settings"

    def process_file(
        self,
        file_path: Path,
        ast: tuple[Node, str]
    ) -> ProcessingResult:
        """
        Extract Django-specific configuration

        Creates special nodes:
        - DjangoApp (installed apps)
        - DjangoMiddleware
        - DjangoDatabase
        - DjangoURL (url patterns)
        """

        root_node, language = ast

        # Extract INSTALLED_APPS
        installed_apps = self._extract_installed_apps(root_node)

        # Extract MIDDLEWARE
        middleware = self._extract_middleware(root_node)

        # Extract DATABASES
        databases = self._extract_databases(root_node)

        # Extract custom settings
        custom_settings = self._extract_custom_settings(root_node)

        return ProcessingResult(
            nodes=[
                *installed_apps,
                *middleware,
                *databases,
                *custom_settings,
            ],
            metadata={
                "framework": "django",
                "settings_module": self._get_module_name(file_path),
            }
        )
```

#### 3. Package.json Processor

```python
class PackageJsonProcessor(BaseProcessor):
    """
    Specialized processor for package.json files

    Extracts:
    - Dependencies (runtime, dev, peer)
    - Scripts
    - Entry points
    - Workspace configuration
    """

    language = "json"
    processor_type = "package_json"

    def process_file(
        self,
        file_path: Path,
        ast: tuple[Node, str] | None = None
    ) -> ProcessingResult:
        """
        Extract npm package metadata

        Creates special nodes:
        - NpmPackage
        - NpmDependency
        - NpmScript
        """

        # Parse JSON directly (no AST needed)
        import json
        content = json.loads(file_path.read_text())

        # Extract package info
        package_node = self._create_package_node(content, file_path)

        # Extract dependencies
        dependencies = self._extract_dependencies(content)

        # Extract scripts
        scripts = self._extract_scripts(content)

        return ProcessingResult(
            nodes=[package_node, *scripts],
            relationships=dependencies,
            metadata={
                "package_name": content.get("name"),
                "version": content.get("version"),
            }
        )
```

### Processor Configuration System

```python
class ProcessorRegistry:
    """
    Central registry for all processors with configuration

    Configuration file: processors.yaml
    """

    def __init__(self, config_path: Path | None = None):
        self.router = ProcessorRouter()
        self.config = self._load_config(config_path)
        self._register_all_processors()

    def _load_config(self, config_path: Path | None) -> dict:
        """Load processor configuration from YAML"""

        if not config_path:
            config_path = Path("processors.yaml")

        if not config_path.exists():
            return self._get_default_config()

        import yaml
        return yaml.safe_load(config_path.read_text())

    def _register_all_processors(self):
        """Register all processors based on configuration"""

        # Register default processors
        for lang_config in self.config.get("default_processors", []):
            processor = self._create_processor(lang_config)
            self.router.register_processor(
                processor_id=lang_config["id"],
                processor=processor,
                is_default=True
            )

        # Register specialized processors
        for spec_config in self.config.get("specialized_processors", []):
            processor = self._create_processor(spec_config)
            self.router.register_processor(
                processor_id=spec_config["id"],
                processor=processor,
                is_default=False
            )

        # Register routing rules
        for rule_config in self.config.get("routing_rules", []):
            rule = self._create_routing_rule(rule_config)
            self.router.add_routing_rule(rule)

    def _create_processor(self, config: dict) -> BaseProcessor:
        """Factory method to create processor from config"""

        processor_type = config["type"]
        processor_class = PROCESSOR_CLASSES.get(processor_type)

        if not processor_class:
            raise ValueError(f"Unknown processor type: {processor_type}")

        return processor_class(**config.get("options", {}))

    def _create_routing_rule(self, config: dict) -> RoutingRule:
        """Create routing rule from config"""

        return RoutingRule(
            rule_id=config["id"],
            processor_id=config["processor_id"],
            priority=config.get("priority", 50),
            description=config.get("description", ""),
            path_pattern=config.get("path_pattern"),
            name_pattern=config.get("name_pattern"),
            directory_contains=config.get("directory_contains"),
            content_pattern=config.get("content_pattern"),
        )

# Processor class registry
PROCESSOR_CLASSES = {
    "java": JavaProcessor,
    "python": PythonProcessor,
    "javascript": JavaScriptProcessor,
    "spring_config": SpringConfigProcessor,
    "django_settings": DjangoSettingsProcessor,
    "package_json": PackageJsonProcessor,
    # ... more processors
}
```

### Configuration File Format

```yaml
# processors.yaml

# Default processors (one per language)
default_processors:
  - id: java_default
    type: java
    options:
      track_generics: true
      track_annotations: true

  - id: python_default
    type: python
    options:
      track_magic_methods: true
      track_decorators: true

  - id: javascript_default
    type: javascript
    options:
      track_async: true
      track_jsx: true

# Specialized processors
specialized_processors:
  - id: spring_config
    type: spring_config
    options:
      extract_beans: true
      extract_properties: true
      extract_autowired: true

  - id: django_settings
    type: django_settings
    options:
      extract_apps: true
      extract_middleware: true
      extract_urls: true

  - id: package_json
    type: package_json
    options:
      extract_dependencies: true
      extract_scripts: true

  - id: maven_pom
    type: maven_pom
    options:
      extract_dependencies: true
      extract_plugins: true

# Routing rules (evaluated in priority order)
routing_rules:
  # Spring Framework files
  - id: spring_application_config
    processor_id: spring_config
    priority: 90
    description: "Spring application configuration files"
    path_pattern: "**/application*.{properties,yml,yaml}"

  - id: spring_config_classes
    processor_id: spring_config
    priority: 85
    description: "Spring @Configuration classes"
    content_pattern: "@Configuration"

  # Django files
  - id: django_settings
    processor_id: django_settings
    priority: 90
    description: "Django settings files"
    path_pattern: "**/settings*.py"

  - id: django_urls
    processor_id: django_settings
    priority: 85
    description: "Django URL configuration"
    path_pattern: "**/urls.py"

  # Node.js configuration
  - id: package_json
    processor_id: package_json
    priority: 100
    description: "Node.js package.json files"
    name_pattern: "^package\\.json$"

  # Maven POM files
  - id: maven_pom
    processor_id: maven_pom
    priority: 100
    description: "Maven POM files"
    name_pattern: "^pom\\.xml$"

  # Special naming conventions
  - id: test_files
    processor_id: java_test
    priority: 70
    description: "Java test files"
    name_pattern: ".*Test\\.java$"

  - id: generated_files
    processor_id: java_generated
    priority: 60
    description: "Generated Java files"
    directory_contains: "/target/generated-sources/"

  # Framework-specific patterns
  - id: react_components
    processor_id: react_processor
    priority: 75
    description: "React component files"
    path_pattern: "**/components/**/*.{jsx,tsx}"

  - id: vue_components
    processor_id: vue_processor
    priority: 75
    description: "Vue component files"
    path_pattern: "**/*.vue"

  # Config file processors
  - id: yaml_config
    processor_id: yaml_config
    priority: 80
    description: "YAML configuration files"
    path_pattern: "**/{config,conf}/**/*.{yml,yaml}"

  - id: json_config
    processor_id: json_config
    priority: 80
    description: "JSON configuration files"
    path_pattern: "**/{config,conf}/**/*.json"
```

### Advanced Routing Examples

#### Example 1: Complex Path Matching

```yaml
# Match files in specific directories with specific patterns
routing_rules:
  - id: microservice_config
    processor_id: spring_microservice
    priority: 95
    description: "Microservice configuration in services directory"
    custom_matcher: |
      def matcher(file_path):
          # Match: /services/user-service/src/main/resources/application.yml
          parts = file_path.parts
          return (
              "services" in parts and
              "src/main/resources" in str(file_path) and
              file_path.name.startswith("application")
          )
```

#### Example 2: Content-Based Routing

```yaml
routing_rules:
  - id: spring_boot_app
    processor_id: spring_boot
    priority: 95
    description: "Spring Boot main application classes"
    content_pattern: "@SpringBootApplication"

  - id: junit5_tests
    processor_id: junit5_processor
    priority: 85
    description: "JUnit 5 test classes"
    content_pattern: "@Test.*org\\.junit\\.jupiter"
```

### Base Processor Interface

```python
class BaseProcessor(ABC):
    """Base class for all processors"""

    language: str
    processor_type: str

    @abstractmethod
    def process_file(
        self,
        file_path: Path,
        ast: tuple[Node, str] | None
    ) -> ProcessingResult:
        """
        Process file and extract definitions/relationships

        Parameters:
        - file_path: Path to file being processed
        - ast: Parsed AST (if applicable), None for non-code files

        Returns:
        - ProcessingResult with extracted nodes and relationships
        """
        pass

    def supports_file(self, file_path: Path) -> bool:
        """Check if this processor can handle the file"""
        return True

    def get_metadata(self) -> dict:
        """Get processor metadata"""
        return {
            "language": self.language,
            "type": self.processor_type,
            "version": "1.0",
        }

@dataclass
class ProcessingResult:
    """Result from processing a file"""

    nodes: list[dict]  # Extracted nodes (functions, classes, etc.)
    relationships: list[dict] = field(default_factory=list)  # CALLS, IMPORTS, etc.
    metadata: dict = field(default_factory=dict)  # Additional metadata
    errors: list[str] = field(default_factory=list)  # Processing errors
    warnings: list[str] = field(default_factory=list)  # Processing warnings
```

### Language Configuration (Enhanced)

```python
@dataclass
class LanguageConfig:
    """Enhanced configuration for each supported language"""

    name: str
    file_extensions: list[str]

    # AST node types for definitions
    function_node_types: list[str]
    class_node_types: list[str]
    method_node_types: list[str]

    # AST node types for calls
    call_expression_types: list[str]
    method_invocation_types: list[str]

    # Import/module system
    import_statement_types: list[str]
    module_declaration_types: list[str]

    # Type system
    supports_generics: bool
    supports_type_annotations: bool

    # Special features
    has_static_methods: bool
    has_async_await: bool
    has_operator_overloading: bool
    has_method_references: bool

    # NEW: Processor configuration
    default_processor_class: type[BaseProcessor]
    specialized_processors: dict[str, type[BaseProcessor]] = field(default_factory=dict)

# Language configurations
LANGUAGE_CONFIGS = {
    "java": LanguageConfig(
        name="java",
        file_extensions=[".java"],
        function_node_types=["method_declaration"],
        class_node_types=["class_declaration", "interface_declaration"],
        call_expression_types=["method_invocation"],
        import_statement_types=["import_declaration"],
        supports_generics=True,
        has_static_methods=True,
        has_method_references=True,
        default_processor_class=JavaProcessor,
        specialized_processors={
            "spring": SpringConfigProcessor,
            "spring_boot": SpringBootProcessor,
            "test": JunitProcessor,
        },
    ),

    "python": LanguageConfig(
        name="python",
        file_extensions=[".py"],
        function_node_types=["function_definition"],
        class_node_types=["class_definition"],
        call_expression_types=["call"],
        import_statement_types=["import_statement", "import_from_statement"],
        supports_type_annotations=True,
        has_operator_overloading=True,
        default_processor_class=PythonProcessor,
        specialized_processors={
            "django": DjangoSettingsProcessor,
            "flask": FlaskProcessor,
            "pytest": PytestProcessor,
        },
    ),

    "javascript": LanguageConfig(
        name="javascript",
        file_extensions=[".js", ".jsx"],
        function_node_types=["function_declaration", "arrow_function"],
        class_node_types=["class_declaration"],
        call_expression_types=["call_expression"],
        import_statement_types=["import_statement"],
        supports_type_annotations=False,
        has_async_await=True,
        default_processor_class=JavaScriptProcessor,
        specialized_processors={
            "react": ReactProcessor,
            "vue": VueProcessor,
            "express": ExpressProcessor,
        },
    ),

    # ... more languages
}
```

### Dynamic Processor Plugin System

The system supports dynamic loading of user-defined processors at runtime without recompiling the application. This enables users to configure custom processors via web UI for special file types, frameworks, or project-specific patterns.

#### Architecture Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                    Plugin Discovery                             │
│  - File system scanning (.py files in plugins/)                 │
│  - Remote loading (Git, PyPI, URL)                              │
│  - Config-based processors (YAML/JSON)                          │
└────────────────────────┬────────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────────┐
│                   Plugin Validation                             │
│  - Syntax checking (ast.parse)                                  │
│  - Security scanning (AST analysis for dangerous operations)    │
│  - Interface validation (BaseProcessor inheritance)             │
│  - Dependency checking (required imports available)             │
└────────────────────────┬────────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────────┐
│                  Sandboxed Loading                              │
│  - RestrictedPython execution context                           │
│  - Limited builtins (no file/network/exec)                      │
│  - Import whitelist (tree_sitter, pathlib, re only)             │
│  - Memory/CPU limits via resource module                        │
└────────────────────────┬────────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────────┐
│              Plugin Registration                                │
│  - Add to ProcessorRegistry                                     │
│  - Create routing rules                                         │
│  - Hot-reload support (no restart required)                     │
└─────────────────────────────────────────────────────────────────┘
```

#### Strategy 1: Python Script Plugins

Users upload `.py` files implementing `BaseProcessor`. The system loads them dynamically using `importlib`.

**User-provided plugin example** (`custom_spring_processor.py`):

```python
from codebase_rag.parsers import BaseProcessor, ProcessingResult
from pathlib import Path
from tree_sitter import Node

class CustomSpringProcessor(BaseProcessor):
    """Custom processor for Spring Boot microservices"""

    language = "java"
    processor_type = "custom_spring_microservice"

    def process_file(self, file_path: Path, ast: tuple[Node, str] | None) -> ProcessingResult:
        if ast is None:
            return ProcessingResult(nodes=[], errors=["No AST provided"])

        root_node, source_code = ast
        nodes = []
        relationships = []

        # Extract @RestController classes
        rest_controllers = self._extract_rest_controllers(root_node, source_code)
        nodes.extend(rest_controllers)

        # Extract @RequestMapping endpoints
        endpoints = self._extract_endpoints(root_node, source_code)
        nodes.extend(endpoints)

        # Extract Feign client calls
        feign_calls = self._extract_feign_clients(root_node, source_code)
        relationships.extend(feign_calls)

        return ProcessingResult(
            nodes=nodes,
            relationships=relationships,
            metadata={
                "framework": "spring_boot",
                "service_type": "microservice",
                "rest_controllers": len(rest_controllers),
                "endpoints": len(endpoints)
            }
        )

    def _extract_rest_controllers(self, root: Node, source: str) -> list[dict]:
        """Extract classes annotated with @RestController"""
        controllers = []

        query = """
        (class_declaration
          (modifiers
            (marker_annotation
              name: (identifier) @annotation (#eq? @annotation "RestController")))
          name: (identifier) @class_name) @class
        """

        # Tree-sitter query execution
        captures = self._run_query(root, query, source)

        for capture in captures:
            controllers.append({
                "type": "RestController",
                "name": capture["class_name"],
                "qualified_name": self._get_qualified_name(capture["class"]),
                "source_range": capture["class"].start_point,
            })

        return controllers

    def _extract_endpoints(self, root: Node, source: str) -> list[dict]:
        """Extract @RequestMapping, @GetMapping, etc."""
        # Implementation details...
        pass

    def _extract_feign_clients(self, root: Node, source: str) -> list[dict]:
        """Extract Feign client method calls"""
        # Implementation details...
        pass
```

**Dynamic loader implementation**:

```python
import importlib.util
import inspect
import sys
from pathlib import Path
from typing import Type

class PluginLoader:
    """Dynamically load processor plugins at runtime"""

    def __init__(self, plugin_dir: Path = Path("plugins")):
        self.plugin_dir = plugin_dir
        self.loaded_plugins: dict[str, Type[BaseProcessor]] = {}
        self.validator = PluginValidator()

    def load_plugin(self, plugin_path: Path) -> Type[BaseProcessor] | None:
        """
        Load a single plugin from file

        Returns:
            Processor class if successful, None if validation fails
        """
        # Validate first
        validation_result = self.validator.validate(plugin_path)
        if not validation_result.is_valid:
            logger.error(f"Plugin validation failed: {validation_result.errors}")
            return None

        try:
            # Create module spec
            module_name = f"user_plugin_{plugin_path.stem}_{hash(plugin_path)}"
            spec = importlib.util.spec_from_file_location(module_name, plugin_path)

            if spec is None or spec.loader is None:
                logger.error(f"Failed to create module spec for {plugin_path}")
                return None

            # Load module
            module = importlib.util.module_from_spec(spec)
            sys.modules[module_name] = module
            spec.loader.exec_module(module)

            # Find BaseProcessor subclass
            processor_class = None
            for name, obj in inspect.getmembers(module, inspect.isclass):
                if issubclass(obj, BaseProcessor) and obj is not BaseProcessor:
                    processor_class = obj
                    break

            if processor_class is None:
                logger.error(f"No BaseProcessor subclass found in {plugin_path}")
                return None

            # Store loaded plugin
            self.loaded_plugins[processor_class.processor_type] = processor_class
            logger.info(f"Loaded plugin: {processor_class.processor_type} from {plugin_path}")

            return processor_class

        except Exception as e:
            logger.error(f"Failed to load plugin {plugin_path}: {e}")
            return None

    def discover_plugins(self) -> list[Type[BaseProcessor]]:
        """Scan plugin directory and load all valid plugins"""
        if not self.plugin_dir.exists():
            self.plugin_dir.mkdir(parents=True, exist_ok=True)
            return []

        loaded = []
        for plugin_file in self.plugin_dir.glob("*.py"):
            if plugin_file.name.startswith("_"):
                continue  # Skip private files

            processor_class = self.load_plugin(plugin_file)
            if processor_class:
                loaded.append(processor_class)

        return loaded

    def reload_plugin(self, processor_type: str) -> bool:
        """Hot-reload a plugin without restarting the application"""
        if processor_type not in self.loaded_plugins:
            return False

        # Find original file
        plugin_file = self.plugin_dir / f"{processor_type}.py"
        if not plugin_file.exists():
            return False

        # Unload old module
        old_class = self.loaded_plugins[processor_type]
        old_module_name = old_class.__module__
        if old_module_name in sys.modules:
            del sys.modules[old_module_name]

        # Reload
        new_class = self.load_plugin(plugin_file)
        return new_class is not None
```

**Plugin validation**:

```python
import ast
from dataclasses import dataclass

@dataclass
class ValidationResult:
    is_valid: bool
    errors: list[str]
    warnings: list[str]

class PluginValidator:
    """Validate plugin code before loading"""

    DANGEROUS_MODULES = {
        "os", "subprocess", "sys", "importlib",
        "socket", "urllib", "requests", "http",
        "__import__", "eval", "exec", "compile"
    }

    ALLOWED_IMPORTS = {
        "tree_sitter", "pathlib", "re", "typing",
        "dataclasses", "collections", "itertools",
        "codebase_rag.parsers"  # Allow importing BaseProcessor
    }

    def validate(self, plugin_path: Path) -> ValidationResult:
        """
        Validate plugin security and correctness

        Checks:
        1. Valid Python syntax
        2. No dangerous imports
        3. Implements BaseProcessor interface
        4. No file I/O operations
        5. No network operations
        """
        errors = []
        warnings = []

        try:
            source_code = plugin_path.read_text(encoding="utf-8")
        except Exception as e:
            return ValidationResult(False, [f"Failed to read file: {e}"], [])

        # Check 1: Parse syntax
        try:
            tree = ast.parse(source_code)
        except SyntaxError as e:
            return ValidationResult(False, [f"Syntax error: {e}"], [])

        # Check 2: Analyze AST for dangerous operations
        visitor = SecurityVisitor()
        visitor.visit(tree)

        if visitor.dangerous_imports:
            errors.append(f"Dangerous imports detected: {visitor.dangerous_imports}")

        if visitor.dangerous_calls:
            errors.append(f"Dangerous function calls: {visitor.dangerous_calls}")

        # Check 3: Verify BaseProcessor implementation
        has_processor = False
        for node in ast.walk(tree):
            if isinstance(node, ast.ClassDef):
                # Check if it inherits from BaseProcessor
                for base in node.bases:
                    if isinstance(base, ast.Name) and base.id == "BaseProcessor":
                        has_processor = True

                        # Verify required methods
                        method_names = {m.name for m in node.body if isinstance(m, ast.FunctionDef)}
                        if "process_file" not in method_names:
                            errors.append(f"Class {node.name} missing required method: process_file")

        if not has_processor:
            errors.append("No class inheriting from BaseProcessor found")

        # Warnings for best practices
        if visitor.has_print:
            warnings.append("Plugin uses print() - consider using logger instead")

        return ValidationResult(
            is_valid=len(errors) == 0,
            errors=errors,
            warnings=warnings
        )

class SecurityVisitor(ast.NodeVisitor):
    """AST visitor to detect dangerous operations"""

    def __init__(self):
        self.dangerous_imports = []
        self.dangerous_calls = []
        self.has_print = False

    def visit_Import(self, node):
        for alias in node.names:
            if alias.name in PluginValidator.DANGEROUS_MODULES:
                self.dangerous_imports.append(alias.name)

    def visit_ImportFrom(self, node):
        if node.module and node.module in PluginValidator.DANGEROUS_MODULES:
            self.dangerous_imports.append(node.module)

    def visit_Call(self, node):
        # Check for dangerous built-in calls
        if isinstance(node.func, ast.Name):
            if node.func.id in ("eval", "exec", "compile", "__import__"):
                self.dangerous_calls.append(node.func.id)
            elif node.func.id == "print":
                self.has_print = True

        # Check for file operations
        if isinstance(node.func, ast.Attribute):
            if node.func.attr in ("open", "read", "write", "unlink", "rmdir"):
                self.dangerous_calls.append(f"file.{node.func.attr}")

        self.generic_visit(node)
```

#### Strategy 2: Config-Based Processors

For non-programmers, declarative YAML processors without writing Python code.

**Configuration example** (`processors/custom_config.yaml`):

```yaml
processor:
  id: angular_component_processor
  name: "Angular Component Processor"
  language: typescript
  description: "Extract Angular components and their dependencies"

  # File matching
  file_patterns:
    - "**/*.component.ts"

  # Node extraction rules
  extraction_rules:
    - type: Component
      query: |
        (class_declaration
          (decorator
            (call_expression
              function: (identifier) @decorator (#eq? @decorator "Component")))
          name: (identifier) @name) @class
      extract:
        name: "@name.text"
        qualified_name: "concat(@file.module, '.', @name.text)"
        decorator_args: "@decorator.arguments"

    - type: Injectable
      query: |
        (class_declaration
          (decorator
            (call_expression
              function: (identifier) @decorator (#eq? @decorator "Injectable")))
          name: (identifier) @name) @class
      extract:
        name: "@name.text"
        type: "service"

    - type: Input
      query: |
        (decorator
          (call_expression
            function: (identifier) @decorator (#eq? @decorator "Input")))
      parent: property_declaration
      extract:
        property_name: "parent.name"
        input_alias: "@decorator.arguments[0]"

  # Relationship extraction
  relationship_rules:
    - type: DEPENDS_ON
      from: Component
      to: Injectable
      query: |
        (class_declaration
          (decorator (call_expression function: (identifier) @comp (#eq? @comp "Component")))
          body: (class_body
            (method_definition
              name: (property_identifier) @method (#eq? @method "constructor")
              parameters: (formal_parameters
                (required_parameter
                  type: (type_annotation (type_identifier) @dep_type))))))
      extract:
        from_name: "current_component.name"
        to_name: "@dep_type.text"
        relationship_type: "constructor_injection"
```

**Config-based processor implementation**:

```python
from typing import Any
import yaml

class ConfigBasedProcessor(BaseProcessor):
    """Execute processors defined via YAML configuration"""

    def __init__(self, config_path: Path):
        self.config = self._load_config(config_path)
        self.language = self.config["processor"]["language"]
        self.processor_type = self.config["processor"]["id"]

        # Compile tree-sitter queries
        self.extraction_queries = self._compile_queries(
            self.config["extraction_rules"]
        )
        self.relationship_queries = self._compile_queries(
            self.config.get("relationship_rules", [])
        )

    def _load_config(self, path: Path) -> dict:
        with open(path) as f:
            return yaml.safe_load(f)

    def process_file(self, file_path: Path, ast: tuple[Node, str] | None) -> ProcessingResult:
        if ast is None:
            return ProcessingResult(nodes=[])

        root_node, source_code = ast
        nodes = []
        relationships = []

        # Execute extraction queries
        for rule in self.extraction_queries:
            matches = self._execute_query(rule, root_node, source_code)
            for match in matches:
                node_data = self._extract_fields(match, rule["extract"])
                node_data["type"] = rule["type"]
                nodes.append(node_data)

        # Execute relationship queries
        for rule in self.relationship_queries:
            matches = self._execute_query(rule, root_node, source_code)
            for match in matches:
                rel_data = self._extract_fields(match, rule["extract"])
                rel_data["type"] = rule["type"]
                relationships.append(rel_data)

        return ProcessingResult(nodes=nodes, relationships=relationships)

    def _execute_query(self, rule: dict, root: Node, source: str) -> list[dict]:
        """Execute tree-sitter query and return captures"""
        # Implementation using tree-sitter query API
        pass

    def _extract_fields(self, match: dict, field_specs: dict) -> dict:
        """
        Extract fields from match using field specifications

        Supports:
        - @capture.text - Extract text from capture
        - @capture.start_point - Get position
        - concat(...) - String concatenation
        - @file.module - File-level metadata
        """
        result = {}
        for field_name, spec in field_specs.items():
            result[field_name] = self._evaluate_expression(spec, match)
        return result
```

#### Strategy 3: Remote Processor Loading

Load processors from external sources (Git, PyPI, URLs) for sharing and distribution.

```python
import hashlib
import requests
from git import Repo

class RemoteProcessorLoader:
    """Load processors from remote sources"""

    def __init__(self, cache_dir: Path = Path(".processor_cache")):
        self.cache_dir = cache_dir
        self.cache_dir.mkdir(exist_ok=True)

    def load_from_git(
        self,
        repo_url: str,
        processor_path: str,
        branch: str = "main",
        expected_hash: str | None = None
    ) -> Type[BaseProcessor] | None:
        """
        Load processor from Git repository

        Example:
            loader.load_from_git(
                "https://github.com/org/processors.git",
                "processors/spring_cloud.py",
                branch="main",
                expected_hash="sha256:abc123..."
            )
        """
        # Clone/pull repo
        repo_dir = self.cache_dir / hashlib.md5(repo_url.encode()).hexdigest()

        if repo_dir.exists():
            repo = Repo(repo_dir)
            repo.remotes.origin.pull()
        else:
            repo = Repo.clone_from(repo_url, repo_dir, branch=branch)

        # Load processor file
        processor_file = repo_dir / processor_path

        if not processor_file.exists():
            logger.error(f"Processor file not found: {processor_path}")
            return None

        # Verify checksum if provided
        if expected_hash:
            if not self._verify_checksum(processor_file, expected_hash):
                logger.error("Checksum verification failed")
                return None

        # Load using PluginLoader
        loader = PluginLoader()
        return loader.load_plugin(processor_file)

    def load_from_pypi(self, package_name: str, processor_class: str) -> Type[BaseProcessor] | None:
        """
        Load processor from PyPI package

        Example:
            loader.load_from_pypi(
                "graphcode-processors-spring",
                "SpringCloudProcessor"
            )
        """
        try:
            # Install package if not present
            subprocess.run(
                ["pip", "install", package_name],
                check=True,
                capture_output=True
            )

            # Import processor class
            module = importlib.import_module(package_name)
            processor_class_obj = getattr(module, processor_class)

            if not issubclass(processor_class_obj, BaseProcessor):
                logger.error(f"{processor_class} is not a BaseProcessor")
                return None

            return processor_class_obj

        except Exception as e:
            logger.error(f"Failed to load from PyPI: {e}")
            return None

    def load_from_url(
        self,
        url: str,
        expected_hash: str
    ) -> Type[BaseProcessor] | None:
        """
        Load processor from direct URL

        Example:
            loader.load_from_url(
                "https://example.com/processors/custom.py",
                "sha256:abc123..."
            )
        """
        # Download file
        response = requests.get(url)
        response.raise_for_status()

        # Save to cache
        filename = hashlib.md5(url.encode()).hexdigest() + ".py"
        cached_file = self.cache_dir / filename
        cached_file.write_bytes(response.content)

        # Verify checksum
        if not self._verify_checksum(cached_file, expected_hash):
            cached_file.unlink()
            logger.error("Checksum verification failed")
            return None

        # Load
        loader = PluginLoader()
        return loader.load_plugin(cached_file)

    def _verify_checksum(self, file_path: Path, expected: str) -> bool:
        """Verify file checksum (format: 'sha256:hexdigest')"""
        algo, expected_digest = expected.split(":", 1)

        hasher = hashlib.new(algo)
        hasher.update(file_path.read_bytes())
        actual_digest = hasher.hexdigest()

        return actual_digest == expected_digest
```

#### Sandboxed Execution

Use `RestrictedPython` to safely execute user-provided code with restricted capabilities.

```python
from RestrictedPython import compile_restricted, safe_globals
from RestrictedPython.Guards import guarded_iter_unpack_sequence, safer_getattr

class SandboxedPluginLoader(PluginLoader):
    """Load plugins with sandboxed execution context"""

    def __init__(self, plugin_dir: Path = Path("plugins")):
        super().__init__(plugin_dir)
        self.restricted_globals = self._create_restricted_globals()

    def _create_restricted_globals(self) -> dict:
        """Create restricted global namespace for plugin execution"""
        restricted = safe_globals.copy()

        # Add allowed imports
        restricted['__builtins__'] = {
            '__import__': self._restricted_import,
            'str': str,
            'int': int,
            'list': list,
            'dict': dict,
            'tuple': tuple,
            'set': set,
            'len': len,
            'range': range,
            'enumerate': enumerate,
            'zip': zip,
            # No open, exec, eval, compile, __import__
        }

        # Add safe utilities
        restricted['_iter_unpack_sequence_'] = guarded_iter_unpack_sequence
        restricted['_getattr_'] = safer_getattr

        # Add allowed modules
        restricted['Path'] = Path
        restricted['BaseProcessor'] = BaseProcessor
        restricted['ProcessingResult'] = ProcessingResult

        return restricted

    def _restricted_import(self, name, *args, **kwargs):
        """Restricted import allowing only whitelisted modules"""
        if name not in PluginValidator.ALLOWED_IMPORTS:
            raise ImportError(f"Import of '{name}' is not allowed in plugins")
        return __import__(name, *args, **kwargs)

    def load_plugin_sandboxed(self, plugin_path: Path) -> Type[BaseProcessor] | None:
        """Load plugin in sandboxed environment"""
        source_code = plugin_path.read_text()

        # Compile with restrictions
        byte_code = compile_restricted(
            source_code,
            filename=str(plugin_path),
            mode='exec'
        )

        if byte_code.errors:
            logger.error(f"Compilation errors: {byte_code.errors}")
            return None

        # Execute in restricted namespace
        exec(byte_code.code, self.restricted_globals)

        # Find processor class
        for name, obj in self.restricted_globals.items():
            if inspect.isclass(obj) and issubclass(obj, BaseProcessor) and obj is not BaseProcessor:
                return obj

        return None
```

#### Web UI Integration

FastAPI endpoints for managing processors via web interface.

```python
from fastapi import FastAPI, UploadFile, File, HTTPException
from pydantic import BaseModel

app = FastAPI()
plugin_loader = PluginLoader()
processor_registry = ProcessorRegistry()

class ProcessorInfo(BaseModel):
    processor_type: str
    language: str
    description: str
    source: str  # "local", "git", "pypi", "url"
    version: str

@app.post("/api/processors/upload")
async def upload_processor(file: UploadFile = File(...)):
    """Upload custom processor file"""
    # Save uploaded file
    plugin_path = Path("plugins") / file.filename

    with open(plugin_path, "wb") as f:
        content = await file.read()
        f.write(content)

    # Load plugin
    processor_class = plugin_loader.load_plugin(plugin_path)

    if processor_class is None:
        plugin_path.unlink()  # Remove invalid file
        raise HTTPException(status_code=400, detail="Invalid processor file")

    # Register
    processor_registry.register(processor_class)

    return {
        "success": True,
        "processor_type": processor_class.processor_type,
        "message": f"Processor '{processor_class.processor_type}' loaded successfully"
    }

@app.post("/api/processors/install-remote")
async def install_remote_processor(
    source_type: str,
    url: str,
    processor_path: str | None = None,
    expected_hash: str | None = None
):
    """Install processor from remote source"""
    loader = RemoteProcessorLoader()

    if source_type == "git":
        processor_class = loader.load_from_git(url, processor_path, expected_hash=expected_hash)
    elif source_type == "pypi":
        processor_class = loader.load_from_pypi(url, processor_path)
    elif source_type == "url":
        processor_class = loader.load_from_url(url, expected_hash)
    else:
        raise HTTPException(status_code=400, detail="Invalid source type")

    if processor_class is None:
        raise HTTPException(status_code=400, detail="Failed to load processor")

    processor_registry.register(processor_class)

    return {
        "success": True,
        "processor_type": processor_class.processor_type
    }

@app.get("/api/processors")
async def list_processors():
    """List all loaded processors"""
    processors = []

    for proc_type, proc_class in plugin_loader.loaded_plugins.items():
        processors.append({
            "processor_type": proc_type,
            "language": proc_class.language,
            "metadata": proc_class().get_metadata()
        })

    return {"processors": processors}

@app.delete("/api/processors/{processor_type}")
async def delete_processor(processor_type: str):
    """Unload and delete processor"""
    if processor_type not in plugin_loader.loaded_plugins:
        raise HTTPException(status_code=404, detail="Processor not found")

    # Unregister
    processor_registry.unregister(processor_type)

    # Remove from loaded plugins
    del plugin_loader.loaded_plugins[processor_type]

    # Delete file
    plugin_file = Path("plugins") / f"{processor_type}.py"
    if plugin_file.exists():
        plugin_file.unlink()

    return {"success": True, "message": f"Processor '{processor_type}' deleted"}

@app.post("/api/processors/{processor_type}/reload")
async def reload_processor(processor_type: str):
    """Hot-reload processor without restarting application"""
    success = plugin_loader.reload_plugin(processor_type)

    if not success:
        raise HTTPException(status_code=400, detail="Reload failed")

    return {
        "success": True,
        "message": f"Processor '{processor_type}' reloaded successfully"
    }

@app.post("/api/processors/config-based")
async def create_config_processor(file: UploadFile = File(...)):
    """Create processor from YAML configuration"""
    config_path = Path("processors") / file.filename

    with open(config_path, "wb") as f:
        content = await file.read()
        f.write(content)

    # Create config-based processor
    try:
        processor = ConfigBasedProcessor(config_path)
        processor_registry.register_instance(processor)

        return {
            "success": True,
            "processor_type": processor.processor_type
        }
    except Exception as e:
        config_path.unlink()
        raise HTTPException(status_code=400, detail=str(e))
```

#### Plugin Development Workflow

**Step 1: User creates processor locally**

```bash
# User writes processor
nano my_custom_processor.py

# Test processor
python test_processor.py --processor my_custom_processor.py --test-file sample.java
```

**Step 2: Upload via Web UI**

```javascript
// Frontend code
async function uploadProcessor(file) {
  const formData = new FormData();
  formData.append('file', file);

  const response = await fetch('/api/processors/upload', {
    method: 'POST',
    body: formData
  });

  const result = await response.json();
  console.log(`Processor loaded: ${result.processor_type}`);
}
```

**Step 3: Configure routing rules**

```javascript
// Add routing rule via API
async function addRoutingRule(processorType, pattern) {
  await fetch('/api/routing-rules', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      processor_id: processorType,
      priority: 80,
      path_pattern: pattern,
      description: `Custom rule for ${processorType}`
    })
  });
}

// Example: Route Spring Boot test files to custom processor
addRoutingRule('custom_spring_test', '**/*ApplicationTests.java');
```

**Step 4: Apply and test**

```javascript
// Trigger re-indexing with new processor
async function reindexWithProcessor(repoPath, processorType) {
  await fetch('/api/index/reindex', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      repo_path: repoPath,
      processors: [processorType]
    })
  });
}
```

**Step 5: Share processor (optional)**

```bash
# Package processor for sharing
python -m processor_packager \
  --input my_custom_processor.py \
  --output my_custom_processor.tar.gz \
  --metadata metadata.json

# Upload to processor marketplace
curl -X POST https://marketplace.graphcode.io/processors \
  -F "file=@my_custom_processor.tar.gz" \
  -F "metadata=@metadata.json"
```

---

## 💾 CACHING ARCHITECTURE

### Multi-Level Caching

```
┌─────────────────────────────────────────────────────────────┐
│                     L1: AST Cache                           │
│  - Parsed Tree-sitter nodes                                │
│  - LRU eviction with intelligent size estimation            │
│  - Max: 500MB (configurable)                               │
│  - TTL: File modification time based                       │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│                L2: Type Information Cache                   │
│  - Variable types per function/method                      │
│  - Field types per class                                   │
│  - Max: 200MB                                              │
│  - Invalidate on AST cache miss                            │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│              L3: Resolution Results Cache                   │
│  - Resolved call relationships                             │
│  - Max: 100MB                                              │
│  - Invalidate on type cache miss                           │
└─────────────────────────────────────────────────────────────┘
```

### Cache Coordination

```python
class MultiLevelCacheManager:
    """Coordinated multi-level caching with dependency tracking"""

    def __init__(
        self,
        ast_cache_mb: int = 500,
        type_cache_mb: int = 200,
        resolution_cache_mb: int = 100
    ):
        self.ast_cache = IntelligentASTCache(ast_cache_mb)
        self.type_cache = TypeInformationCache(type_cache_mb)
        self.resolution_cache = ResolutionResultsCache(resolution_cache_mb)

        # Cache dependency tracking
        self.cache_dependencies = CacheDependencyGraph()

    def invalidate_file(self, file_path: Path):
        """
        Cascading invalidation when file changes

        Invalidation flow:
        1. Invalidate AST for changed file
        2. Find all files that import the changed file
        3. Invalidate type info for dependent files
        4. Invalidate resolution results for dependent files
        """

        # L1: Invalidate AST
        self.ast_cache.invalidate(file_path)

        # L2: Invalidate dependent type info
        dependent_modules = self.cache_dependencies.get_dependents(file_path)
        for module in dependent_modules:
            self.type_cache.invalidate(module)

        # L3: Invalidate dependent resolutions
        for module in dependent_modules:
            self.resolution_cache.invalidate(module)

        logger.info(
            f"Invalidated caches for {file_path} "
            f"and {len(dependent_modules)} dependents"
        )
```

---

## 🛡️ ERROR HANDLING & RECOVERY

### Error Classification

```python
class ErrorClassifier:
    """Classify and prioritize errors"""

    @dataclass
    class ErrorSeverity:
        level: str  # "info", "warning", "error", "critical"
        recoverable: bool
        should_continue: bool

    def classify_parse_error(self, error_ratio: float) -> ErrorSeverity:
        """Classify parse errors by ratio"""

        if error_ratio < 0.05:
            return ErrorSeverity(
                level="info",
                recoverable=True,
                should_continue=True
            )
        elif error_ratio < 0.20:
            return ErrorSeverity(
                level="warning",
                recoverable=True,
                should_continue=True
            )
        else:
            return ErrorSeverity(
                level="error",
                recoverable=False,
                should_continue=False
            )

    def classify_resolution_failure(
        self,
        call_info: CallInfo,
        resolution_attempts: list[str]
    ) -> ErrorSeverity:
        """Classify resolution failures"""

        # If all phases attempted
        if len(resolution_attempts) >= 3:
            return ErrorSeverity(
                level="warning",
                recoverable=False,
                should_continue=True  # Continue with other calls
            )

        # If import-based failed but others not attempted
        return ErrorSeverity(
            level="info",
            recoverable=True,
            should_continue=True
        )
```

### Recovery Strategies

```python
class RecoveryStrategies:
    """Error recovery strategies"""

    def recover_from_parse_error(
        self,
        file_path: Path,
        parse_result: ParseResult
    ) -> PartialResult:
        """
        Recover from parse errors using valid subtrees

        Strategy:
        1. Extract valid subtrees from error nodes
        2. Process valid subtrees independently
        3. Mark results as partial with confidence penalty
        """

        if not parse_result.recoverable_nodes:
            return PartialResult(success=False)

        partial_definitions = []

        for valid_node in parse_result.recoverable_nodes:
            # Process each valid subtree
            definitions = self.definition_processor.process_subtree(
                valid_node,
                file_path
            )
            partial_definitions.extend(definitions)

        # Apply confidence penalty
        confidence_penalty = parse_result.confidence
        for definition in partial_definitions:
            definition.confidence *= confidence_penalty

        return PartialResult(
            success=True,
            definitions=partial_definitions,
            is_partial=True,
            confidence=confidence_penalty
        )

    def recover_from_encoding_error(
        self,
        file_path: Path,
        original_error: UnicodeDecodeError
    ) -> RecoveryResult:
        """
        Recover from encoding errors

        Strategy:
        1. Try alternative encodings
        2. Use replacement characters if necessary
        3. Mark as low-confidence parse
        """

        encoding_handler = SafeEncodingHandler()

        byte_content = file_path.read_bytes()
        text, detected_encoding, confidence = encoding_handler.safe_decode(
            byte_content
        )

        if confidence < 0.5:
            logger.warning(
                f"Low confidence encoding detection for {file_path}: "
                f"{detected_encoding} ({confidence:.1%})"
            )

        return RecoveryResult(
            success=True,
            content=text,
            encoding=detected_encoding,
            confidence=confidence
        )
```

---

## 🦀 RUST IMPLEMENTATION SPECIFICS

### Error Handling & Recovery (Rust Implementation)

See [ERROR_HANDLING_SPEC.md](ERROR_HANDLING_SPEC.md) for complete error type hierarchy.

#### Error Types Summary

The Rust implementation uses a hierarchical error type system with `thiserror` for rich error context:

```rust
#[derive(Debug, thiserror::Error)]
pub enum CodeAnalysisError {
    #[error("Parser error: {0}")]
    Parser(#[from] ParserError),

    #[error("Indexing error: {0}")]
    Indexing(#[from] IndexingError),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("Internal error: {0}")]
    Internal(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ParserError {
    #[error("IO error reading file {path}: {source}")]
    Io { path: PathBuf, #[source] source: std::io::Error },

    #[error("Parse failed for {file}: {reason}")]
    ParseFailed {
        file: PathBuf,
        reason: String,
        line: Option<usize>,
        column: Option<usize>,
    },

    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),

    #[error("Encoding error in {file}: {reason}")]
    EncodingError {
        file: PathBuf,
        reason: String,
        detected_encoding: Option<String>,
    },
}
```

#### Recovery Strategies

**1. Partial Parse Recovery**: Extract valid subtrees when parsing fails

```rust
pub enum ParseResult {
    Success(Tree),
    Partial {
        tree: Tree,
        valid_nodes: Vec<Node<'static>>,
        errors: Vec<ParseError>,
    },
    Failed(ParserError),
}

pub fn parse_with_recovery(&self, path: &Path) -> ParseResult {
    match self.parse_file(path) {
        Ok(tree) if !tree.root_node().has_error() => {
            ParseResult::Success(tree)
        }
        Ok(tree) => {
            let valid_nodes = self.extract_valid_subtrees(&tree.root_node());
            let errors = self.extract_parse_errors(&tree.root_node());
            ParseResult::Partial { tree, valid_nodes, errors }
        }
        Err(e) => ParseResult::Failed(e),
    }
}
```

**2. Type Inference Fallback**: Use heuristics when exact inference fails

```rust
pub struct TypeInferenceResult {
    pub inferred_type: String,
    pub confidence: f32,  // 0.0 to 1.0
    pub method: InferenceMethod,
}

pub enum InferenceMethod {
    Exact,           // From type annotation
    FlowAnalysis,    // From data flow analysis
    Heuristic,       // From naming conventions
    Unknown,         // No information available
}
```

**3. Best-Effort Call Resolution**: Skip unresolved calls but log warnings

```rust
pub fn resolve_calls_in_function(
    &self,
    function_node: &Node,
    caller_qn: &str,
) -> Vec<CallRelationship> {
    let mut relationships = Vec::new();

    for call in self.find_call_expressions(function_node) {
        match self.resolve_call(&call, caller_qn) {
            Ok(rel) => relationships.push(rel),
            Err(e) => {
                log::warn!("Failed to resolve call in {}: {}", caller_qn, e);
                // Create partial relationship with marker
                relationships.push(CallRelationship {
                    caller: caller_qn.to_string(),
                    callee: format!("UNRESOLVED:{}", self.get_call_text(&call)),
                    call_type: CallType::Unresolved,
                    confidence: 0.0,
                });
            }
        }
    }

    relationships
}
```

### Async/Sync Integration

See [ASYNC_SYNC_INTEGRATION.md](ASYNC_SYNC_INTEGRATION.md) for detailed patterns.

#### Problem Statement

The Rust backend uses Actix-web (async Tokio runtime), but Tree-sitter parsing is synchronous and CPU-intensive. We use `tokio::task::spawn_blocking` to integrate sync parsing without blocking the async runtime.

#### Key Pattern: spawn_blocking for CPU-Intensive Work

```rust
use tokio::task;
use std::sync::Arc;

pub struct AsyncParser {
    parser_pool: Arc<ParserPool>,
}

impl AsyncParser {
    pub async fn parse_file(&self, path: PathBuf) -> Result<Tree, ParserError> {
        // 1. Read file asynchronously (I/O-bound)
        let source = tokio::fs::read(&path).await
            .map_err(|e| ParserError::Io { path: path.clone(), source: e })?;

        // 2. Detect language (fast, stays in async context)
        let language = self.detect_language(&path)?;

        // 3. Clone Arc for move into blocking task
        let parser_pool = Arc::clone(&self.parser_pool);

        // 4. Run sync parsing in dedicated thread pool
        task::spawn_blocking(move || {
            let mut parser = parser_pool.get_parser(&language)?;
            parser.parse(&source, None)
                .ok_or_else(|| ParserError::ParseFailed {
                    file: path,
                    reason: "Parser returned None".into(),
                    line: None,
                    column: None,
                })
        })
        .await  // Wait for blocking task
        .map_err(|e| ParserError::Internal(format!("Task panicked: {}", e)))?
    }
}
```

#### Parallel File Processing

```rust
use futures_util::stream::{self, StreamExt};

pub async fn parse_files_parallel(
    &self,
    files: Vec<PathBuf>,
) -> Vec<Result<Tree, ParserError>> {
    stream::iter(files)
        .map(|file| self.parse_file(file))
        .buffer_unordered(num_cpus::get())  // Concurrent limit
        .collect()
        .await
}
```

#### When to Use What

| Operation | Pattern | Reason |
|-----------|---------|--------|
| File I/O | `tokio::fs` | Async I/O efficient |
| Tree-sitter parse | `spawn_blocking` | CPU-bound, 10-100ms |
| AST traversal | `spawn_blocking` if >10ms | CPU-bound |
| Type inference | `spawn_blocking` | CPU-intensive |
| Database query (sqlx) | `async` | I/O-bound, has async driver |
| FalkorDB ingestion | `spawn_blocking` | Batch serialization is CPU-bound |

#### Thread Pool Configuration

```rust
// In main.rs
tokio::runtime::Builder::new_multi_thread()
    .worker_threads(num_cpus::get())         // Async workers
    .max_blocking_threads(num_cpus::get() * 2)  // Blocking pool
    .build()
    .unwrap()
```

### AST Caching Architecture

See [AST_CACHE_DESIGN.md](AST_CACHE_DESIGN.md) for complete design.

#### LRU Cache with DashMap

The AST cache stores parsed trees to avoid redundant parsing during multi-pass processing:

```rust
use dashmap::DashMap;
use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub struct LruAstCache {
    /// Main cache storage (thread-safe concurrent hash map)
    cache: Arc<DashMap<PathBuf, CacheEntry>>,

    /// Access time tracking for LRU eviction
    access_times: Arc<Mutex<BTreeMap<i64, PathBuf>>>,

    /// Current memory usage (atomic for thread-safe updates)
    current_memory: Arc<AtomicUsize>,

    /// Configuration
    config: CacheConfig,
}

#[derive(Clone)]
pub struct CacheEntry {
    pub tree: Tree,
    pub language: String,
    pub file_path: PathBuf,
    pub file_mtime: i64,
    pub cached_at: i64,
    pub estimated_size: usize,
    pub node_count: usize,
    pub access_count: AtomicUsize,
    pub last_access: AtomicI64,
}
```

#### Memory Estimation

Accurate memory tracking is critical for proper cache management:

```rust
fn estimate_tree_size(&self, node_count: usize, source_size: usize) -> usize {
    // Components:
    // 1. Node structs: ~250 bytes per node (conservative)
    // 2. Source text: stored once in Tree
    // 3. String interning overhead: ~20% of node memory
    // 4. Tree metadata: ~1KB fixed cost

    let node_memory = node_count * 250;
    let source_memory = source_size;
    let interning_overhead = (node_memory as f64 * 0.2) as usize;
    let tree_overhead = 1024;

    node_memory + source_memory + interning_overhead + tree_overhead
}
```

#### Staleness Detection

```rust
pub fn get(&self, path: &Path) -> Option<CacheEntry> {
    let entry = self.cache.get(path)?;

    // Check if file modified since caching
    if self.is_stale(&entry) {
        drop(entry);
        self.invalidate(path);
        return None;
    }

    // Update access tracking
    let now = chrono::Utc::now().timestamp();
    entry.access_count.fetch_add(1, Ordering::Relaxed);
    entry.last_access.store(now, Ordering::Relaxed);

    Some(entry.clone())
}

fn is_stale(&self, entry: &CacheEntry) -> bool {
    let current_mtime = std::fs::metadata(&entry.file_path)
        .and_then(|m| m.modified())
        .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64)
        .unwrap_or(0);

    current_mtime != entry.file_mtime
}
```

#### Performance Characteristics

| Operation | Time Complexity | Notes |
|-----------|----------------|-------|
| `get()` | O(1) average | DashMap lookup + atomic updates |
| `put()` | O(1) average | DashMap insert + BTreeMap O(log n) |
| `evict_lru_batch()` | O(k log n) | k = batch size, n = entries |
| `is_stale()` | O(1) | File metadata check |

**Expected Performance**:
- Cache hit: <1μs
- Cache miss: 10-100ms (parse file)
- Hit rate: >80% during multi-pass processing

---

## 📊 DATA STRUCTURES

### Core Data Types

```python
@dataclass
class FunctionInfo:
    """Complete function/method metadata"""

    qualified_name: str
    entity_type: str  # "Function", "Method", "Constructor"
    file_path: Path
    start_line: int
    end_line: int

    # Signature
    parameters: list[Parameter]
    return_type: str | None
    generic_params: list[str]

    # Modifiers
    modifiers: set[str]  # static, async, private, abstract, etc.
    decorators: list[str]

    # Context
    parent_class: str | None
    module: str

    # Metadata
    docstring: str | None
    complexity: int
    lines_of_code: int
    confidence: float = 1.0

@dataclass
class Parameter:
    name: str
    type: str | None
    default_value: str | None
    is_varargs: bool
    is_keyword_only: bool = False

@dataclass
class TypeInfo:
    """Complete type information"""

    qualified_name: str
    simple_name: str
    confidence: float

    # Generic/template info
    generic_params: list[str] = field(default_factory=list)
    is_generic: bool = False

    # Context
    is_async: bool = False
    is_nullable: bool = False

    # Source
    inferred_from: str = "unknown"
    source_location: tuple[int, int] | None = None

@dataclass
class ResolutionResult:
    """Complete resolution result with metadata"""

    callee_qn: str
    callee_type: str
    confidence: float
    method: str

    # Additional info
    func_info: FunctionInfo
    type_info: TypeInfo | None = None

    # Alternatives
    alternatives: list[str] = field(default_factory=list)

    # Metadata
    resolution_time_ms: float = 0.0
    cache_hit: bool = False

@dataclass
class CallInfo:
    """Extracted call information"""

    name: str  # Simple function name
    qualified_parts: list[str]  # Parts if qualified (Class.method)

    # Object info (for method calls)
    object_name: str | None = None
    object_type: str | None = None

    # Method info
    method_name: str | None = None
    class_name: str | None = None

    # Call type flags
    is_simple_call: bool = False
    is_qualified_call: bool = False
    is_static_call: bool = False
    is_chained_call: bool = False

    # Arguments
    argument_count: int = 0
    argument_types: list[str] = field(default_factory=list)

    # Source location
    line: int = 0
    column: int = 0

@dataclass
class CallerContext:
    """Context information for call resolution"""

    module_qualified_name: str
    language: str
    file_path: Path
    local_var_types: dict[str, TypeInfo]
    class_context: str | None = None
    function_context: str | None = None
```

---

## ⚙️ CONFIGURATION SCHEMA

```yaml
# static_analysis_config.yaml

parsing:
  # File size limits
  max_file_size_mb: 10
  warn_file_size_mb: 5

  # Timeout
  parse_timeout_ms: 5000

  # Encodings to try (in order)
  encodings:
    - utf-8
    - utf-8-sig
    - latin-1
    - cp1252
    - iso-8859-1

  # Error tolerance
  error_tolerance:
    minor_threshold: 0.05    # <5% errors
    moderate_threshold: 0.20  # 5-20% errors
    # >20% errors = severe (reject)

caching:
  ast_cache:
    max_memory_mb: 500
    eviction_policy: lru  # lru, lfu, ttl
    ttl_seconds: 3600

  type_cache:
    max_memory_mb: 200
    eviction_policy: lru

  resolution_cache:
    max_memory_mb: 100
    eviction_policy: lru

resolution:
  # Minimum confidence threshold
  min_confidence: 0.5

  # Resolution phases
  phases:
    import_based:
      enabled: true
      priority: 1

    type_inference:
      enabled: true
      priority: 2

    heuristic:
      enabled: true
      priority: 3

  # Pattern support
  patterns:
    method_references: true
    generic_tracking: true
    callback_tracking: true
    magic_methods: true
    async_tracking: true
    operator_overloading: true

performance:
  # Parallel processing
  parallel_parsing: true
  max_workers: auto  # cpu_count() or specific number

  # Batch sizes
  batch_size: 1000

  # Performance budgets (for monitoring)
  budgets:
    parse_time_avg_ms: 100
    parse_time_max_ms: 2000
    resolution_time_avg_ms: 1
    memory_budget_mb: 1000

monitoring:
  # Metrics collection
  metrics_enabled: true

  # Logging
  log_level: INFO  # DEBUG, INFO, WARNING, ERROR
  log_resolution_failures: true
  log_ambiguous_resolutions: true

  # Alerts
  alerts:
    parse_failure_rate: 0.10      # Alert if >10% files fail
    resolution_failure_rate: 0.15  # Alert if >15% calls fail
    memory_usage: 0.90             # Alert at 90% memory budget

languages:
  # Enable/disable specific languages
  enabled:
    - java
    - javascript
    - typescript
    - python
    - cpp
    - go
    - rust

  # Language-specific settings
  java:
    track_generics: true
    track_annotations: true

  python:
    track_magic_methods: true
    track_decorators: true

  javascript:
    track_async: true
    track_promises: true
```

---

## 📈 METRICS & OBSERVABILITY

### Analysis Metrics

```python
@dataclass
class AnalysisMetrics:
    """Comprehensive analysis metrics"""

    # Parsing
    total_files: int = 0
    files_parsed: int = 0
    files_failed: int = 0

    @property
    def parse_success_rate(self) -> float:
        return self.files_parsed / self.total_files if self.total_files > 0 else 0

    avg_parse_time_ms: float = 0
    p95_parse_time_ms: float = 0
    max_parse_time_ms: float = 0

    # Definitions
    total_functions: int = 0
    total_classes: int = 0
    total_methods: int = 0

    # Relationships
    total_calls: int = 0
    calls_resolved: int = 0
    calls_unresolved: int = 0

    @property
    def resolution_success_rate(self) -> float:
        return self.calls_resolved / self.total_calls if self.total_calls > 0 else 0

    # Resolution breakdown
    resolved_by_import: int = 0
    resolved_by_type_inference: int = 0
    resolved_by_heuristic: int = 0

    avg_confidence: float = 0

    # Cache performance
    ast_cache_hit_rate: float = 0
    type_cache_hit_rate: float = 0
    resolution_cache_hit_rate: float = 0

    # Memory
    current_memory_mb: float = 0
    peak_memory_mb: float = 0

    # Timing
    total_analysis_time_seconds: float = 0

    @property
    def throughput_files_per_second(self) -> float:
        return self.total_files / self.total_analysis_time_seconds if self.total_analysis_time_seconds > 0 else 0

    @property
    def throughput_calls_per_second(self) -> float:
        return self.total_calls / self.total_analysis_time_seconds if self.total_analysis_time_seconds > 0 else 0

def generate_report(metrics: AnalysisMetrics) -> str:
    """Generate human-readable analysis report"""

    return f"""
╔═══════���══════════════════════════════════════════════════════╗
║              Static Analysis Report                         ║
╚══════════════════════════════════════════════════════════════╝

Parsing:
  Files processed: {metrics.total_files:,}
  Success rate: {metrics.parse_success_rate:.1%}
  Avg time: {metrics.avg_parse_time_ms:.1f}ms
  P95 time: {metrics.p95_parse_time_ms:.1f}ms

Definitions:
  Functions: {metrics.total_functions:,}
  Classes: {metrics.total_classes:,}
  Methods: {metrics.total_methods:,}

Call Resolution:
  Total calls: {metrics.total_calls:,}
  Resolved: {metrics.calls_resolved:,} ({metrics.resolution_success_rate:.1%})
  Avg confidence: {metrics.avg_confidence:.2f}

  Resolution methods:
    Import-based: {metrics.resolved_by_import:,} ({metrics.resolved_by_import/metrics.calls_resolved:.1%})
    Type inference: {metrics.resolved_by_type_inference:,} ({metrics.resolved_by_type_inference/metrics.calls_resolved:.1%})
    Heuristic: {metrics.resolved_by_heuristic:,} ({metrics.resolved_by_heuristic/metrics.calls_resolved:.1%})

Performance:
  Cache hit rates:
    AST: {metrics.ast_cache_hit_rate:.1%}
    Type: {metrics.type_cache_hit_rate:.1%}
    Resolution: {metrics.resolution_cache_hit_rate:.1%}

  Memory:
    Current: {metrics.current_memory_mb:.1f}MB
    Peak: {metrics.peak_memory_mb:.1f}MB

  Throughput:
    Files: {metrics.throughput_files_per_second:.1f}/sec
    Calls: {metrics.throughput_calls_per_second:.1f}/sec

  Total time: {metrics.total_analysis_time_seconds:.1f}s
"""
```

---

## 🎓 CONCLUSION

This specification defines a comprehensive static analysis solution that prioritizes **correctness and completeness** over performance.

### Key Design Principles

1. **Correctness First**: Never generate false information
2. **Comprehensive Coverage**: Support diverse patterns and edge cases
3. **Transparent Confidence**: Report confidence scores for all resolutions
4. **Graceful Degradation**: Error recovery instead of crashes
5. **Observable System**: Complete metrics and monitoring

### Target Success Criteria

- ✅ Parse success rate ≥ 95%
- ✅ Call resolution accuracy ≥ 90%
- ✅ Type inference accuracy ≥ 85%
- ✅ False positive rate ≤ 5%
- ✅ Pattern coverage ≥ 90%

### Architectural Highlights

- **Three-pass processing** for accurate cross-file resolution
- **Multi-phase call resolution** with confidence scoring
- **Generic type tracking** through code flow
- **Special pattern support** for modern language features
- **Multi-level caching** with intelligent eviction
- **Comprehensive error handling** with recovery strategies

### Extensibility

The system is designed for easy extension:
- Add new languages via LanguageConfig
- Add resolution strategies via pluggable phases
- Add special pattern handlers
- Customize confidence thresholds
- Integrate external type systems

---

**Document Version**: 1.0
**Last Updated**: 2025-12-02
**Authors**: Synthesized from AST_ISSUES_ANALYSIS, EDGE_PROCESSING_ANALYSIS, SPECIAL_METHOD_CALLS_ANALYSIS
**Status**: Complete Technical Specification
