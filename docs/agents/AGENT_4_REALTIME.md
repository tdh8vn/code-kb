# 🤖 AGENT 4: Real-time Updates

## 📋 Overview

**Agent Name**: Real-time Update Agent  
**Tasks**: P2-020 → P2-022 (3 tasks)  
**Priority**: 🟡 HIGH  
**Estimated Time**: 2 days  
**Depends On**: Agent 1-3 (All previous agents)

---

## 🎯 Mission

Implement real-time code update detection and incremental graph updates. When files change, the system should efficiently update only affected parts of the graph without full re-indexing.

---

## 📁 Files to Create/Modify

### New Files
```
backend/src/indexing/realtime/
├── mod.rs                        # Module exports
├── file_watcher.rs               # File system watcher
├── affected_scope_analyzer.rs    # Scope impact analysis
├── incremental_updater.rs        # Incremental graph updates
├── change_detector.rs            # Change detection logic
└── update_queue.rs               # Update queue management
```

### Modify Files
```
backend/Cargo.toml                # Add notify, debounce dependencies
backend/src/indexing/mod.rs       # Export realtime module
```

---

## 📚 Reference Documents

### Primary Specifications
1. **[STATIC_ANALYSIS_SPECIFICATION.md](../specifications/STATIC_ANALYSIS_SPECIFICATION.md)**
   - Section: "Incremental Updates" - Update strategy
   - Section: "Real-time Processing" - Change detection

2. **[AST_CACHE_DESIGN.md](../specifications/AST_CACHE_DESIGN.md)**
   - Section: "Cache Invalidation" - How to invalidate on change

3. **[EDGE_PROCESSING_ANALYSIS.md](../specifications/EDGE_PROCESSING_ANALYSIS.md)**
   - CALLS edge update patterns
   - Edge deletion and recreation

### Python Reference Implementation
```
refer_python_source/
├── realtime_updater.py           # File watcher (CRITICAL)
└── codebase_rag/
    └── graph_updater.py          # Incremental updates
```

---

## 📝 Task Details

### P2-020: AffectedScopeAnalyzer

**Description**: Analyze which parts of the graph are affected by a file change

**Design**:
```rust
use std::collections::HashSet;
use std::path::PathBuf;

pub struct AffectedScopeAnalyzer {
    /// Function registry for dependency lookup
    registry: Arc<FunctionRegistryTrie>,
    
    /// Graph client for relationship queries
    graph_client: Arc<FalkorDBClient>,
}

#[derive(Debug, Clone)]
pub struct AffectedScope {
    /// Definitions that were directly modified
    pub modified_definitions: HashSet<String>,
    
    /// Definitions that call modified definitions
    pub affected_callers: HashSet<String>,
    
    /// Definitions that are called by modified definitions
    pub affected_callees: HashSet<String>,
    
    /// Files that need re-processing
    pub affected_files: HashSet<PathBuf>,
    
    /// Classes with affected inheritance
    pub affected_classes: HashSet<String>,
}

impl AffectedScopeAnalyzer {
    /// Analyze impact of file change
    pub async fn analyze_change(
        &self,
        file_path: &Path,
        change_type: ChangeType,
        old_result: Option<&ProcessingResult>,
        new_result: &ProcessingResult,
    ) -> Result<AffectedScope, AnalysisError> {
        let mut scope = AffectedScope::default();
        
        match change_type {
            ChangeType::Created => {
                // New file - all definitions are new
                for def in &new_result.definitions {
                    scope.modified_definitions.insert(def.qualified_name.clone());
                }
            }
            ChangeType::Modified => {
                // Compare old and new to find changes
                if let Some(old) = old_result {
                    self.diff_definitions(old, new_result, &mut scope);
                }
            }
            ChangeType::Deleted => {
                // All definitions in old result are removed
                if let Some(old) = old_result {
                    for def in &old.definitions {
                        scope.modified_definitions.insert(def.qualified_name.clone());
                    }
                }
            }
        }
        
        // Find affected callers
        for def_name in &scope.modified_definitions {
            let callers = self.find_callers(def_name).await?;
            scope.affected_callers.extend(callers);
        }
        
        // Find affected callees (their CALLS edges need update)
        for def_name in &scope.modified_definitions {
            let callees = self.find_callees(def_name).await?;
            scope.affected_callees.extend(callees);
        }
        
        Ok(scope)
    }
    
    /// Diff two processing results to find changed definitions
    fn diff_definitions(
        &self,
        old: &ProcessingResult,
        new: &ProcessingResult,
        scope: &mut AffectedScope,
    ) {
        let old_map: HashMap<_, _> = old.definitions.iter()
            .map(|d| (&d.qualified_name, d))
            .collect();
        let new_map: HashMap<_, _> = new.definitions.iter()
            .map(|d| (&d.qualified_name, d))
            .collect();
        
        // Find added definitions
        for (name, _) in &new_map {
            if !old_map.contains_key(name) {
                scope.modified_definitions.insert((*name).clone());
            }
        }
        
        // Find removed definitions
        for (name, _) in &old_map {
            if !new_map.contains_key(name) {
                scope.modified_definitions.insert((*name).clone());
            }
        }
        
        // Find modified definitions (signature changed)
        for (name, new_def) in &new_map {
            if let Some(old_def) = old_map.get(name) {
                if self.definition_changed(old_def, new_def) {
                    scope.modified_definitions.insert((*name).clone());
                }
            }
        }
    }
    
    /// Check if a definition's signature changed
    fn definition_changed(&self, old: &Definition, new: &Definition) -> bool {
        old.parameters != new.parameters
            || old.return_type != new.return_type
            || old.visibility != new.visibility
    }
    
    /// Find all callers of a function
    async fn find_callers(&self, qualified_name: &str) -> Result<Vec<String>, AnalysisError> {
        let query = r#"
            MATCH (caller)-[:CALLS]->(callee {qualified_name: $qn})
            RETURN caller.qualified_name as qn
        "#;
        self.graph_client.query(query, hashmap!{"qn" => qualified_name}).await
    }
    
    /// Find all callees of a function
    async fn find_callees(&self, qualified_name: &str) -> Result<Vec<String>, AnalysisError>;
}
```

**Acceptance Criteria**:
- [ ] Detect added, removed, modified definitions
- [ ] Find transitive callers (depth configurable)
- [ ] Handle class hierarchy changes
- [ ] Performance: <100ms for typical change

---

### P2-021: CALLS Edge Incremental Update

**Description**: Update CALLS edges efficiently without full graph rebuild

**Design**:
```rust
pub struct IncrementalUpdater {
    graph_client: Arc<FalkorDBClient>,
    registry: Arc<FunctionRegistryTrie>,
    analyzer: Arc<AffectedScopeAnalyzer>,
}

impl IncrementalUpdater {
    /// Update graph based on affected scope
    pub async fn apply_update(
        &self,
        scope: &AffectedScope,
        new_result: &ProcessingResult,
    ) -> Result<UpdateStats, UpdateError> {
        let mut stats = UpdateStats::default();
        
        // Step 1: Delete old CALLS edges from modified definitions
        for def_name in &scope.modified_definitions {
            let deleted = self.delete_outgoing_calls(def_name).await?;
            stats.edges_deleted += deleted;
        }
        
        // Step 2: Delete CALLS edges TO removed definitions
        for def_name in &scope.modified_definitions {
            if !self.definition_exists(def_name, new_result) {
                let deleted = self.delete_incoming_calls(def_name).await?;
                stats.edges_deleted += deleted;
            }
        }
        
        // Step 3: Delete nodes for removed definitions
        for def_name in &scope.modified_definitions {
            if !self.definition_exists(def_name, new_result) {
                self.delete_node(def_name).await?;
                stats.nodes_deleted += 1;
            }
        }
        
        // Step 4: Create/update nodes for new/modified definitions
        for def in &new_result.definitions {
            if scope.modified_definitions.contains(&def.qualified_name) {
                self.upsert_definition_node(def).await?;
                stats.nodes_upserted += 1;
            }
        }
        
        // Step 5: Create new CALLS edges
        for call in &new_result.calls {
            if scope.modified_definitions.contains(&call.caller) {
                self.create_calls_edge(call).await?;
                stats.edges_created += 1;
            }
        }
        
        Ok(stats)
    }
    
    /// Delete all outgoing CALLS edges from a function
    async fn delete_outgoing_calls(&self, qualified_name: &str) -> Result<usize, UpdateError> {
        let query = r#"
            MATCH (caller {qualified_name: $qn})-[r:CALLS]->()
            DELETE r
            RETURN count(r) as deleted
        "#;
        self.graph_client.query(query, hashmap!{"qn" => qualified_name}).await
    }
    
    /// Delete all incoming CALLS edges to a function
    async fn delete_incoming_calls(&self, qualified_name: &str) -> Result<usize, UpdateError> {
        let query = r#"
            MATCH ()-[r:CALLS]->(callee {qualified_name: $qn})
            DELETE r
            RETURN count(r) as deleted
        "#;
        self.graph_client.query(query, hashmap!{"qn" => qualified_name}).await
    }
    
    /// Check if definition exists in new result
    fn definition_exists(&self, name: &str, result: &ProcessingResult) -> bool {
        result.definitions.iter().any(|d| d.qualified_name == name)
    }
}

#[derive(Debug, Default)]
pub struct UpdateStats {
    pub nodes_upserted: usize,
    pub nodes_deleted: usize,
    pub edges_created: usize,
    pub edges_deleted: usize,
    pub duration_ms: u64,
}
```

**Edge Update Strategy**:
1. **Delete-Recreate**: For modified definitions, delete all outgoing CALLS and recreate
2. **Preserve Unaffected**: Don't touch edges from unmodified definitions
3. **Cascade Delete**: When definition removed, remove all edges to/from it

**Acceptance Criteria**:
- [ ] Correct CALLS edge update
- [ ] No orphaned edges
- [ ] Atomic updates (transaction)
- [ ] Update stats reporting

---

### P2-022: File Watcher Integration

**Description**: Watch file system for changes and trigger updates

**Reference**: `refer_python_source/realtime_updater.py`

**Design**:
```rust
use notify::{Watcher, RecursiveMode, Event, EventKind};
use tokio::sync::mpsc;

pub struct FileWatcher {
    /// Project root path
    root: PathBuf,
    
    /// File extensions to watch
    extensions: HashSet<String>,
    
    /// Debounce duration
    debounce_ms: u64,
    
    /// Update processor
    updater: Arc<IncrementalUpdater>,
    
    /// AST cache for old results
    cache: Arc<ASTCache>,
    
    /// Parallel parser for re-parsing
    parser: Arc<ParallelParser>,
}

#[derive(Debug, Clone)]
pub enum ChangeType {
    Created,
    Modified,
    Deleted,
    Renamed { from: PathBuf, to: PathBuf },
}

#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: PathBuf,
    pub change_type: ChangeType,
    pub timestamp: std::time::Instant,
}

impl FileWatcher {
    /// Start watching a directory
    pub async fn start(&self) -> Result<(), WatchError> {
        let (tx, mut rx) = mpsc::channel::<FileChange>(1000);
        
        // Setup notify watcher
        let tx_clone = tx.clone();
        let root = self.root.clone();
        let extensions = self.extensions.clone();
        
        std::thread::spawn(move || {
            let mut watcher = notify::recommended_watcher(move |res: Result<Event, _>| {
                if let Ok(event) = res {
                    Self::handle_notify_event(event, &root, &extensions, &tx_clone);
                }
            }).expect("Failed to create watcher");
            
            watcher.watch(&root, RecursiveMode::Recursive)
                .expect("Failed to watch directory");
            
            // Keep thread alive
            loop {
                std::thread::park();
            }
        });
        
        // Process changes with debouncing
        let debouncer = Debouncer::new(self.debounce_ms);
        
        while let Some(change) = rx.recv().await {
            if let Some(debounced) = debouncer.process(change) {
                self.process_change(debounced).await?;
            }
        }
        
        Ok(())
    }
    
    /// Handle a notify event
    fn handle_notify_event(
        event: Event,
        root: &Path,
        extensions: &HashSet<String>,
        tx: &mpsc::Sender<FileChange>,
    ) {
        for path in event.paths {
            // Check extension
            if let Some(ext) = path.extension() {
                if !extensions.contains(ext.to_string_lossy().as_ref()) {
                    continue;
                }
            } else {
                continue;
            }
            
            let change_type = match event.kind {
                EventKind::Create(_) => ChangeType::Created,
                EventKind::Modify(_) => ChangeType::Modified,
                EventKind::Remove(_) => ChangeType::Deleted,
                _ => continue,
            };
            
            let _ = tx.blocking_send(FileChange {
                path,
                change_type,
                timestamp: std::time::Instant::now(),
            });
        }
    }
    
    /// Process a file change
    async fn process_change(&self, change: FileChange) -> Result<(), WatchError> {
        tracing::info!("Processing change: {:?}", change);
        
        // Get old result from cache (before change)
        let old_result = self.cache.get(&change.path);
        
        // Parse new file content
        let new_result = match &change.change_type {
            ChangeType::Deleted => None,
            _ => Some(self.parser.parse_single_file(&change.path).await?),
        };
        
        // Analyze affected scope
        let scope = self.updater.analyzer.analyze_change(
            &change.path,
            change.change_type.clone(),
            old_result.as_ref(),
            new_result.as_ref().unwrap_or(&ProcessingResult::default()),
        ).await?;
        
        // Apply incremental update
        if let Some(new) = &new_result {
            let stats = self.updater.apply_update(&scope, new).await?;
            tracing::info!("Update applied: {:?}", stats);
        }
        
        // Invalidate cache
        self.cache.invalidate(&change.path);
        
        // Cache new result
        if let Some(new) = new_result {
            self.cache.insert(change.path, new);
        }
        
        Ok(())
    }
}

/// Debouncer for file changes
struct Debouncer {
    debounce_ms: u64,
    pending: parking_lot::Mutex<HashMap<PathBuf, FileChange>>,
}

impl Debouncer {
    /// Process a change, returning debounced change if ready
    fn process(&self, change: FileChange) -> Option<FileChange> {
        let mut pending = self.pending.lock();
        
        if let Some(existing) = pending.get(&change.path) {
            // Check if debounce period passed
            if existing.timestamp.elapsed().as_millis() as u64 >= self.debounce_ms {
                return pending.remove(&change.path);
            } else {
                // Update timestamp
                pending.insert(change.path.clone(), change);
                return None;
            }
        }
        
        pending.insert(change.path.clone(), change);
        None
    }
}
```

**Watch Configuration**:
```rust
pub struct WatchConfig {
    /// File extensions to watch
    pub extensions: Vec<String>,
    
    /// Directories to ignore
    pub ignore_dirs: Vec<String>,
    
    /// Debounce duration in milliseconds
    pub debounce_ms: u64,
    
    /// Maximum pending changes
    pub max_queue_size: usize,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            extensions: vec![
                "py", "js", "ts", "jsx", "tsx",
                "java", "cpp", "c", "h", "hpp",
                "go", "rs",
            ].into_iter().map(String::from).collect(),
            ignore_dirs: vec![
                "node_modules", "__pycache__", ".git",
                "target", "build", "dist", ".venv",
            ].into_iter().map(String::from).collect(),
            debounce_ms: 500,
            max_queue_size: 10000,
        }
    }
}
```

**Acceptance Criteria**:
- [ ] Watch directory recursively
- [ ] Filter by file extension
- [ ] Debounce rapid changes
- [ ] Handle rename events
- [ ] Ignore configured directories
- [ ] Graceful shutdown

---

## ✅ Definition of Done

1. **All 3 tasks completed** with passing tests
2. **Unit tests** for each component
3. **Integration test**: Real-time updates during edit
4. **Performance**: <500ms update latency
5. **Reliability**: No missed changes
6. **Documentation**: Usage guide

---

## 🧪 Test Files Location

```
backend/tests/
├── unit/
│   └── realtime/
│       ├── affected_scope_test.rs
│       ├── incremental_updater_test.rs
│       └── file_watcher_test.rs
└── integration/
    └── realtime_update_test.rs
```

---

## 🚀 Getting Started

```bash
# 1. Read the Python reference
cat refer_python_source/realtime_updater.py

# 2. Review edge processing analysis
cat docs/specifications/EDGE_PROCESSING_ANALYSIS.md

# 3. Create realtime module
mkdir -p backend/src/indexing/realtime

# 4. Add dependencies to Cargo.toml
# notify = "6.0"
# parking_lot = "0.12"

# 5. Start with P2-020 (Analyzer), then P2-021 (Updater)
# Finally P2-022 (Watcher)
```

---

## 📞 Dependencies

### From Previous Agents
Required components:
- **Agent 1**: Parser instances for re-parsing
- **Agent 2**: ProcessorFactory for processing changed files
- **Agent 3**: 
  - `FunctionRegistryTrie` for lookup
  - `ASTCache` for old results
  - `GraphIngestor` for updates
  - `QueryService` for finding callers/callees

### Integration Points
```rust
// In main.rs or service setup
let file_watcher = FileWatcher::new(
    project_root,
    WatchConfig::default(),
    updater.clone(),
    cache.clone(),
    parser.clone(),
);

// Start watching in background
tokio::spawn(async move {
    if let Err(e) = file_watcher.start().await {
        tracing::error!("File watcher error: {}", e);
    }
});
```

---

## ⚠️ Special Considerations

### Race Conditions
- Multiple rapid changes to same file
- Solution: Debouncing + per-file lock

### Large Refactors
- Renaming class affects many files
- Solution: Batch updates, progress reporting

### Crash Recovery
- Watcher crashes mid-update
- Solution: Transaction-like updates, rollback capability

### Memory Pressure
- Many pending changes
- Solution: Queue limit, backpressure
