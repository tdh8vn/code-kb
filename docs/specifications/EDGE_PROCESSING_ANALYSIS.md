# Phân tích chi tiết xử lý Edges (Relationships) trong AST - Đặc biệt là CALLS

## 🎯 TÓM TẮT EXECUTIVE

**Câu hỏi chính**: Function A trong File A gọi Function B trong File B. File A được xử lý trước. Có tìm được Function B không?

**Câu trả lời**: **CÓ** - Nhờ kiến trúc **3-pass processing**:
1. ✅ **Pass 1**: Thu thập tất cả structure (folders, packages)
2. ✅ **Pass 2**: Parse TẤT CẢ files, cache AST, thu thập TẤT CẢ function definitions vào `function_registry`
3. ✅ **Pass 3**: Xử lý CALLS relationships - lúc này TẤT CẢ functions đã có trong registry

---

## 🏗️ KIẾN TRÚC 3-PASS PROCESSING

### Workflow tổng quan

```python
# codebase_rag/graph_updater.py:322-349

def run(self):
    # Pass 1: Identify structure
    logger.info("--- Pass 1: Identifying Packages and Folders ---")
    self.factory.structure_processor.identify_structure()

    # Pass 2: Parse ALL files, cache AST, collect definitions
    logger.info("--- Pass 2: Processing Files, Caching ASTs, and Collecting Definitions ---")
    self._process_files()  # ← Tạo function_registry với TẤT CẢ functions

    logger.info(f"--- Found {len(self.function_registry)} functions/methods in codebase ---")

    # Pass 3: Process CALLS using cached ASTs
    logger.info("--- Pass 3: Processing Function Calls from AST Cache ---")
    self._process_function_calls()  # ← Bây giờ mới tạo CALLS relationships

    # Flush to database
    self.ingestor.flush_all()
```

### Chi tiết Pass 2: Collecting ALL definitions

```python
# graph_updater.py:392-429

def _process_files(self):
    for filepath in self.repo_path.rglob("*"):
        if filepath.is_file() and not should_skip_path(filepath):
            lang_config = get_language_config(filepath.suffix)
            if lang_config and lang_config.name in self.parsers:
                # Parse file and cache AST
                result = self.factory.definition_processor.process_file(
                    filepath, lang_config.name, self.queries, structural_elements
                )

                if result:
                    root_node, language = result
                    # Cache AST for later use in Pass 3
                    self.ast_cache[filepath] = (root_node, language)
                    # ← Trong process_file, tất cả functions được add vào function_registry
```

**Điểm quan trọng**:
- Trong `process_file()`, các methods như `_ingest_all_functions()` và `_ingest_classes_and_methods()` đều **populate function_registry**
- AST được cache để tái sử dụng trong Pass 3

### Chi tiết Pass 3: Creating CALLS relationships

```python
# graph_updater.py:436-443

def _process_function_calls(self):
    """Third pass: Process function calls using the cached ASTs."""
    ast_cache_items = list(self.ast_cache.items())
    for file_path, (root_node, language) in ast_cache_items:
        # Bây giờ function_registry đã có TẤT CẢ functions từ TẤT CẢ files
        self.factory.call_processor.process_calls_in_file(
            file_path, root_node, language, self.queries
        )
```

---

## 🔍 CƠ CHẾ RESOLUTION: TÌM FUNCTION CROSS-FILE NHƯ THẾ NÀO?

### 1. Function Registry - Central Lookup Table

**Cấu trúc**: `FunctionRegistryTrie` (Trie data structure)

```python
# graph_updater.py:19-181

class FunctionRegistryTrie:
    """Trie data structure optimized for function qualified name lookups."""

    def __init__(self):
        self.root: dict[str, Any] = {}
        self._entries: dict[str, str] = {}  # qualified_name -> type

    def insert(self, qualified_name: str, func_type: str):
        """Insert a function into the trie."""
        self._entries[qualified_name] = func_type
        # Also build trie structure for prefix search

    # Example entries:
    # "myproject.src.auth.login" -> "Function"
    # "myproject.src.models.User" -> "Class"
    # "myproject.src.models.User.save" -> "Method"
```

**Ví dụ cụ thể**:

```
File A: src/controller.py
  Function: process_user()  → Registry: "myproject.src.controller.process_user"

File B: src/services/user_service.py
  Function: validate_user() → Registry: "myproject.src.services.user_service.validate_user"

Pass 2 kết thúc → function_registry có CẢ HAI functions
Pass 3 bắt đầu → File A gọi validate_user() → Tìm thấy ngay trong registry!
```

### 2. Import Mapping - Accurate Resolution

**Cấu trúc**: `import_mapping: dict[str, dict[str, str]]`

```python
# import_processor.py:154

self.import_mapping: dict[str, dict[str, str]] = {}

# Example structure:
# {
#     "myproject.src.controller": {
#         "validate_user": "myproject.src.services.user_service.validate_user",
#         "User": "myproject.src.models.User",
#         "defaultdict": "collections.defaultdict"
#     }
# }
```

**Ví dụ cụ thể**:

```python
# File A: src/controller.py
from services.user_service import validate_user
from models import User

def process_user():
    validate_user()  # ← Call này sẽ được resolve thế nào?
```

**Resolution flow**:

```python
# call_processor.py:529-540

def _resolve_function_call(self, call_name: str, module_qn: str, ...):
    # Phase 1: Check import mapping for 100% accurate resolution
    if module_qn in self.import_processor.import_mapping:
        import_map = self.import_processor.import_mapping[module_qn]

        # 1a.1. Direct import resolution
        if call_name in import_map:  # "validate_user" in import_map?
            imported_qn = import_map[call_name]  # → "myproject.src.services.user_service.validate_user"
            if imported_qn in self.function_registry:  # Check registry
                logger.debug(f"Direct import resolved: {call_name} -> {imported_qn}")
                return self.function_registry[imported_qn], imported_qn
```

### 3. Resolution Strategy - Multi-Phase Approach

**Phase 1: Import-based (Chính xác 100%)**

```python
# call_processor.py:529-774

Phase 1: Check import mapping
├─ 1a.1: Direct import resolution
│         "validate_user" → import_map["validate_user"] → qualified name
│
├─ 1a.2: Qualified calls (Class.method, self.attr.method, Class::method, object:method)
│         Xử lý với separators: '.', '::', ':'
│         Sử dụng type inference + import mapping
│
└─ 1b: Wildcard imports
         "from module import *" → Tìm trong wildcard imports
```

**Ví dụ Qualified Calls**:

```python
# File A calls: UserService.validate()

# Phase 1a.2 resolution:
class_name = "UserService"
method_name = "validate"

if class_name in import_map:  # UserService imported?
    class_qn = import_map[class_name]  # → "myproject.src.services.user_service.UserService"
    method_qn = f"{class_qn}.{method_name}"  # → "myproject...UserService.validate"
    if method_qn in self.function_registry:
        return method_qn  # Found!
```

**Phase 2: Heuristic-based (Fallback khi không có import)**

```python
# call_processor.py:775-809

Phase 2: Heuristic-based resolution (less accurate but effective)
├─ 2a: Same-module resolution
│       Tìm trong cùng module: module_qn + "." + call_name
│
└─ 2b: Trie-based fallback
        Dùng function_registry.find_ending_with(function_name)
        Sort by import distance
        Return best candidate
```

**Ví dụ Heuristic Resolution**:

```python
# File A: myproject.src.controller
# Calls: validate_user() (không import, nhưng cùng package)

# Phase 2a: Same-module
same_module_qn = f"{module_qn}.{call_name}"
# → "myproject.src.controller.validate_user"
if same_module_qn in function_registry:
    return same_module_qn  # Found in same module!

# Phase 2b: Trie-based fallback
possible_matches = function_registry.find_ending_with("validate_user")
# Returns: ["myproject.src.services.user_service.validate_user",
#           "myproject.tests.test_validate_user", ...]

# Sort by import distance and return closest match
```

### 4. Type Inference - For Instance Method Calls

**Sử dụng TypeInferenceEngine**:

```python
# call_processor.py:558-594

# Example: user.save() where user = User()

if local_var_types and object_name in local_var_types:
    var_type = local_var_types[object_name]  # "User"

    # Resolve var_type to full qualified name
    if var_type in import_map:
        class_qn = import_map[var_type]  # → "myproject.src.models.User"

    method_qn = f"{class_qn}.{method_name}"  # → "myproject.src.models.User.save"
    if method_qn in self.function_registry:
        return method_qn  # Found!
```

**TypeInferenceEngine** được implement riêng cho từng ngôn ngữ:
- `js_type_inference.py`: JavaScript/TypeScript
- `java_type_inference.py`: Java with generics support
- `lua_type_inference.py`: Lua tables
- `type_inference.py`: Base engine

---

## 🔄 XỬ LÝ EDGE CASES

### Case 1: Circular Dependencies

```python
# File A imports File B
# File B imports File A

# ✅ ĐƯỢC XỬ LÝ ĐÚNG vì:
# - Pass 2: Parse CẢ HAI files, collect tất cả definitions
# - Pass 3: Resolve calls dựa trên registry đã đầy đủ
# - Không có deadlock vì không resolve trong parsing phase
```

### Case 2: Forward References

```python
# File A:
def caller():
    callee()  # ← Gọi function định nghĩa sau

def callee():
    pass

# ✅ ĐƯỢC XỬ LÝ ĐÚNG vì:
# - Pass 2: Parse toàn bộ file, collect CẢ HAI functions vào registry
# - Pass 3: Khi resolve caller(), callee() đã có trong registry
```

### Case 3: Dynamic Imports (Runtime imports)

```python
# JavaScript:
const moduleName = './user_service';
const UserService = require(moduleName);  // Dynamic

# ⚠️ KHÔNG THỂ RESOLVE chính xác
# - Import processor chỉ handle static imports
# - Fallback vào heuristic-based resolution (Phase 2b)
```

### Case 4: Wildcard Imports

```python
# Python:
from services.user_service import *

# File calls: validate_user()

# ✅ ĐƯỢC XỬ LÝ qua Phase 1b:
if local_name.startswith("*"):
    wildcard_qn = f"{imported_qn}.{call_name}"
    # → "myproject.src.services.user_service.validate_user"
    if wildcard_qn in function_registry:
        return wildcard_qn
```

### Case 5: Method Inheritance

```python
# File A: models/base.py
class BaseModel:
    def save(self):
        pass

# File B: models/user.py
from .base import BaseModel

class User(BaseModel):
    pass  # Inherits save()

# File C: controller.py
from models.user import User

user = User()
user.save()  # ← Gọi inherited method

# ✅ ĐƯỢC XỬ LÝ qua _resolve_inherited_method():
inherited_method = self._resolve_inherited_method(class_qn, method_name)
# Traverse class_inheritance dict để tìm method trong parent classes
```

---

## 📊 SEARCH STRATEGY SUMMARY

### Tìm kiếm theo gì?

**Qualified Name (QN)** - Luôn luôn!

Cấu trúc QN:
```
<project_name>.<module_path>.<class_name?>.<function_name>

Examples:
- myproject.src.auth.login                     (module-level function)
- myproject.src.models.User                    (class)
- myproject.src.models.User.save               (method)
- myproject.src.controllers.UserController.index  (method)
```

### Các lookup mechanisms:

1. **Direct registry lookup**: `qn in function_registry`
2. **Trie prefix search**: `function_registry.find_with_prefix(prefix)`
3. **Trie suffix search**: `function_registry.find_ending_with(suffix)`
4. **Import mapping**: `import_map[local_name]` → qualified name

### Có sử dụng import/using/package không?

**CÓ - Rất nhiều!**

```python
# Priority order:
1. ✅ Import mapping (HIGHEST priority)
   - Chính xác 100%
   - Handles: import, from...import, require, use, #include, etc.

2. ✅ Same-module resolution
   - Functions trong cùng module/file

3. ✅ Wildcard imports
   - from module import *

4. ✅ Type inference
   - Infer class type from variable assignments
   - Use class type to find methods

5. ⚠️ Heuristic fallback (LOWEST priority)
   - Tìm function name match anywhere in codebase
   - Sort by "import distance"
   - Least accurate, chỉ dùng khi không có import info
```

---

## 🐛 VẤN ĐỀ PHÁT HIỆN

### Issue 1: Không xử lý file parsing failures trong Pass 2

**Vấn đề**:
```python
# graph_updater.py:409-417

result = self.factory.definition_processor.process_file(...)
if result:
    root_node, language = result
    self.ast_cache[filepath] = (root_node, language)
    # ← Nếu process_file fails, file bị skip HOÀN TOÀN
```

**Hậu quả**:
- File có syntax errors → không parse được
- Functions trong file đó → KHÔNG có trong function_registry
- Calls đến những functions này → KHÔNG resolve được
- **Silent failure** - không có warning rõ ràng

**Giải pháp đề xuất**:
```python
result = self.factory.definition_processor.process_file(...)
if result:
    root_node, language = result
    self.ast_cache[filepath] = (root_node, language)
else:
    # Log clearly which files failed
    logger.warning(f"❌ Failed to process {filepath} - functions in this file will not be resolvable")
    # Optional: Track failed files for reporting
    self.failed_files.append(filepath)
```

### Issue 2: Import resolution có thể fail silently

**Vấn đề**:
```python
# import_processor.py:218-255

def parse_imports(self, root_node, module_qn, language, queries):
    try:
        # Parse imports
        ...
    except Exception as e:
        # ← Không có exception handler!
        # Parse import failures sẽ crash toàn bộ process
```

**Hậu quả**:
- Import có format lạ → crash parser
- Module không có imports trong import_mapping
- Calls phải dùng heuristic fallback (kém chính xác)

**Giải pháp**:
```python
def parse_imports(self, root_node, module_qn, language, queries):
    try:
        # Parse imports
        ...
    except Exception as e:
        logger.error(f"Failed to parse imports in {module_qn}: {e}")
        # Ensure module has empty import map instead of missing key
        self.import_mapping[module_qn] = {}
```

### Issue 3: Trie-based fallback có thể return wrong function

**Vấn đề**:
```python
# call_processor.py:792-806

possible_matches = self.function_registry.find_ending_with(search_name)
if possible_matches:
    possible_matches.sort(key=lambda qn: self._calculate_import_distance(qn, module_qn))
    best_candidate_qn = possible_matches[0]
    return best_candidate_qn  # ← Có thể SAI nếu có nhiều functions cùng tên
```

**Ví dụ problematic**:
```python
# Codebase có:
# - myproject.src.services.user_service.validate()
# - myproject.src.services.admin_service.validate()
# - myproject.tests.helpers.validate()

# File gọi: validate()
# Không có import → Fallback vào Trie
# possible_matches = [3 functions trên]
# Sort by distance → có thể chọn SAI function!
```

**Tỉ lệ lỗi**: Thấp trong practice, vì:
1. Import mapping handle phần lớn cases
2. Same-module resolution handle local calls
3. Trie fallback chỉ là last resort

**Cải thiện**:
```python
# Add confidence score
if possible_matches:
    # Sort by multiple factors
    def score_candidate(qn):
        distance = self._calculate_import_distance(qn, module_qn)
        same_package = qn.split('.')[:-1] == module_qn.split('.')[:-1]
        return (0 if same_package else 1, distance)  # Prefer same package

    possible_matches.sort(key=score_candidate)
    best_candidate = possible_matches[0]

    # Warn if ambiguous
    if len(possible_matches) > 1:
        logger.warning(
            f"Ambiguous call resolution for '{call_name}': "
            f"found {len(possible_matches)} candidates, using {best_candidate}"
        )
```

### Issue 4: Realtime updater vẫn có "island problem"

**Đã được fix một phần**:
```python
# realtime_updater.py:76-77

# Recalculate ALL CALLS relationships
self.updater.ingestor.execute_write("MATCH ()-[r:CALLS]->() DELETE r")
self.updater._process_function_calls()
```

**Nhưng còn vấn đề**:
- Delete ALL calls → Re-process ALL files
- Không efficient cho single file change
- Có thể miss updates nếu:
  - File A calls Function B
  - File B updated, Function B renamed
  - Realtime updater updates File B
  - **NHƯNG** File A vẫn còn old call đến old function name!

**Giải pháp đúng đắn hơn**:
```python
# Chỉ delete CALLS relationships related to changed file
delete_query = """
    MATCH (caller)-[r:CALLS]->(callee)
    WHERE id(caller) IN $affected_node_ids
       OR id(callee) IN $affected_node_ids
    DELETE r
"""

# Then re-process calls for:
# 1. The changed file (caller side)
# 2. Files that imported from changed file (callee side)
```

---

## 📈 PERFORMANCE CONSIDERATIONS

### Function Registry Lookup Complexity

```python
# Trie structure:
# - Insert: O(k) where k = number of parts in qualified name
# - Lookup: O(k)
# - Find ending with: O(n) where n = total entries (linear scan)
# - Find with prefix: O(k + m) where m = matches under prefix
```

**Bottleneck**: `find_ending_with()` là linear scan

```python
def find_ending_with(self, suffix: str) -> list[str]:
    return [qn for qn in self._entries.keys() if qn.endswith(f".{suffix}")]
    # ← O(n) scan through ALL qualified names!
```

**Impact**:
- Large codebases (10K+ functions) → slow heuristic fallback
- But OK vì heuristic chỉ dùng khi import mapping fails

**Optimization**:
```python
class FunctionRegistryTrie:
    def __init__(self):
        self.root = {}
        self._entries = {}
        # Add reverse index for suffix lookup
        self._suffix_index: dict[str, set[str]] = defaultdict(set)

    def insert(self, qualified_name: str, func_type: str):
        self._entries[qualified_name] = func_type
        # Build suffix index
        parts = qualified_name.split('.')
        for i in range(len(parts)):
            suffix = '.'.join(parts[i:])
            self._suffix_index[suffix].add(qualified_name)

    def find_ending_with(self, suffix: str) -> list[str]:
        # O(1) lookup instead of O(n) scan
        return list(self._suffix_index.get(suffix, set()))
```

---

## ✅ KẾT LUẬN

### Câu trả lời cho các câu hỏi ban đầu:

**1. Function A (File A) gọi Function B (File B), File A processed trước - Có tìm được B không?**
- ✅ **CÓ** - Nhờ 3-pass architecture
- Pass 2 thu thập TẤT CẢ definitions trước
- Pass 3 mới resolve CALLS

**2. Source tìm kiếm theo rule gì?**
- ✅ **Theo Qualified Name** (QN)
- Format: `project.module.path.Class?.function`
- Stored in `FunctionRegistryTrie`

**3. Tìm kiếm theo tên hay qualified name ghép từ nhiều phần?**
- ✅ **Theo Qualified Name đầy đủ**
- Import mapping: local_name → qualified_name
- Registry lookup: qualified_name → function info

**4. Có dựa vào import/using/package không?**
- ✅ **CÓ - Rất nhiều và rất quan trọng!**
- Phase 1 resolution: 100% dựa vào import mapping
- Phase 2 fallback: Heuristic khi không có import
- Type inference: Dựa vào imports để resolve class types

### Điểm mạnh của hệ thống:

1. ✅ **3-pass architecture** tách biệt definition collection và call resolution
2. ✅ **Import-based resolution** chính xác cao
3. ✅ **Type inference** cho instance method calls
4. ✅ **Inheritance support** qua class_inheritance tracking
5. ✅ **Multi-language support** với language-specific resolvers

### Điểm yếu cần cải thiện:

1. ⚠️ **Silent failures** khi parse errors
2. ⚠️ **Heuristic fallback** có thể chọn sai function
3. ⚠️ **Realtime updater** không efficient (delete all + reprocess all)
4. ⚠️ **No confidence scores** cho ambiguous resolutions
5. ⚠️ **Linear scan** trong suffix lookup (có thể optimize)

### Khuyến nghị:

**Critical**:
1. Add clear logging cho parse failures
2. Warn on ambiguous call resolutions
3. Optimize realtime updater (incremental updates)

**Important**:
4. Add suffix index cho faster lookups
5. Track and report resolution confidence scores
6. Better error recovery trong import parsing

**Nice to have**:
7. Resolution accuracy metrics
8. Visualization của call graph
9. Interactive resolution conflict resolver

---

**Tác giả**: Claude Code Analysis
**Ngày**: 2025-12-02
**Version**: 1.0
