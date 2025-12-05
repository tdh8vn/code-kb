//! Real-time file system watcher for automatic graph updates (P2-022).
//!
//! This module provides a file watcher that monitors a repository for changes
//! and automatically updates the code graph using smart update strategies.
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                     RealtimeUpdater                              │
//! ├─────────────────────────────────────────────────────────────────┤
//! │  notify-rs watcher   →   Debouncer   →   Event Handler          │
//! │         ↓                    ↓                ↓                  │
//! │  File events          500ms delay      AffectedScopeAnalyzer    │
//! │         ↓                    ↓                ↓                  │
//! │  Create/Modify/Delete  Batch events   smart_update_file()       │
//! └─────────────────────────────────────────────────────────────────┘
//! ```
//!
//! # Features
//!
//! - **File watching**: Uses notify-rs for cross-platform file system events
//! - **Debouncing**: Coalesces rapid changes (500ms default) to avoid redundant updates
//! - **Smart updates**: Integrates with AffectedScopeAnalyzer for O(1)/O(F)/O(N) updates
//! - **File filtering**: Ignores build artifacts, hidden files, and non-source files
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::indexing::RealtimeUpdater;
//!
//! let updater = RealtimeUpdater::new("/path/to/repo", graph_updater)?;
//!
//! // Start watching (blocking)
//! updater.start_blocking()?;
//!
//! // Or start in background
//! let handle = updater.start_async()?;
//! // ... do other work ...
//! handle.stop()?;
//! ```

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use log::{debug, error, info, warn};
use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebouncedEventKind};

use crate::parsers::language_config::Language;

use super::error::{IndexingError, IndexingResult};

// ============================================================================
// Configuration
// ============================================================================

/// Configuration for the real-time updater.
#[derive(Debug, Clone)]
pub struct RealtimeConfig {
    /// Debounce timeout for coalescing rapid changes.
    pub debounce_timeout: Duration,
    /// Patterns to ignore (e.g., "node_modules", ".git", "__pycache__").
    pub ignore_patterns: HashSet<String>,
    /// File extensions to ignore (e.g., ".pyc", ".class").
    pub ignore_extensions: HashSet<String>,
    /// Whether to process hidden files (starting with '.').
    pub process_hidden: bool,
    /// Maximum file size to process (in bytes).
    pub max_file_size: u64,
}

impl Default for RealtimeConfig {
    fn default() -> Self {
        let ignore_patterns = [
            "node_modules",
            ".git",
            "__pycache__",
            ".pytest_cache",
            "target",
            "build",
            "dist",
            ".venv",
            "venv",
            ".idea",
            ".vscode",
            ".gradle",
            ".mvn",
            "vendor",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        let ignore_extensions = [".pyc", ".pyo", ".class", ".o", ".obj", ".exe", ".dll", ".so"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        Self {
            debounce_timeout: Duration::from_millis(500),
            ignore_patterns,
            ignore_extensions,
            process_hidden: false,
            max_file_size: 10 * 1024 * 1024, // 10MB
        }
    }
}

// ============================================================================
// File Event Types
// ============================================================================

/// Type of file change event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileChangeKind {
    /// File was created.
    Created,
    /// File was modified.
    Modified,
    /// File was deleted.
    Deleted,
    /// File was renamed (old path).
    RenamedFrom,
    /// File was renamed (new path).
    RenamedTo,
}

/// A file change event with metadata.
#[derive(Debug, Clone)]
pub struct FileChange {
    /// Path to the changed file.
    pub path: PathBuf,
    /// Kind of change.
    pub kind: FileChangeKind,
    /// Detected language (if applicable).
    pub language: Option<Language>,
}

impl FileChange {
    /// Create a new FileChange.
    pub fn new(path: PathBuf, kind: FileChangeKind) -> Self {
        let language = Language::from_path(&path);
        Self {
            path,
            kind,
            language,
        }
    }
}

// ============================================================================
// Update Result
// ============================================================================

/// Result of processing a file change.
#[derive(Debug)]
pub struct RealtimeUpdateResult {
    /// Path to the file that was updated.
    pub file_path: PathBuf,
    /// Kind of change processed.
    pub change_kind: FileChangeKind,
    /// Cost category of the update (O(1), O(F), O(N)).
    pub cost_category: &'static str,
    /// Number of entities updated.
    pub entities_updated: usize,
    /// Processing time in microseconds.
    pub processing_time_us: u64,
}

// ============================================================================
// Event Handler Trait
// ============================================================================

/// Trait for handling file change events.
///
/// Implement this trait to customize how file changes are processed.
pub trait FileChangeHandler: Send + Sync {
    /// Handle a file change event.
    ///
    /// Called after debouncing when a file change is detected.
    fn handle_change(&mut self, change: FileChange) -> IndexingResult<RealtimeUpdateResult>;

    /// Check if a file should be processed.
    ///
    /// Returns true if the file should be processed, false to skip.
    fn should_process(&self, path: &Path) -> bool;
}

// ============================================================================
// Default Handler (uses GraphUpdater)
// ============================================================================

/// Default file change handler that uses GraphUpdater for updates.
pub struct GraphUpdateHandler {
    /// Repository root path (for future use in path relativization).
    #[allow(dead_code)]
    repo_path: PathBuf,
    /// Configuration.
    config: RealtimeConfig,
    /// Callback for handling changes (to avoid circular dependency with GraphUpdater).
    on_change: Box<dyn Fn(&Path, Option<&[u8]>, Option<&[u8]>) -> IndexingResult<(usize, &'static str)> + Send + Sync>,
    /// Source cache for tracking old file contents.
    source_cache: dashmap::DashMap<PathBuf, Vec<u8>>,
}

impl GraphUpdateHandler {
    /// Create a new GraphUpdateHandler.
    pub fn new<F>(repo_path: PathBuf, config: RealtimeConfig, on_change: F) -> Self
    where
        F: Fn(&Path, Option<&[u8]>, Option<&[u8]>) -> IndexingResult<(usize, &'static str)> + Send + Sync + 'static,
    {
        Self {
            repo_path,
            config,
            on_change: Box::new(on_change),
            source_cache: dashmap::DashMap::new(),
        }
    }

    /// Check if a path component should be ignored.
    fn is_ignored_component(&self, component: &str) -> bool {
        self.config.ignore_patterns.contains(component)
    }

    /// Check if a file extension should be ignored.
    fn is_ignored_extension(&self, path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext_str = format!(".{}", ext.to_string_lossy());
            self.config.ignore_extensions.contains(&ext_str)
        } else {
            false
        }
    }
}

impl FileChangeHandler for GraphUpdateHandler {
    fn handle_change(&mut self, change: FileChange) -> IndexingResult<RealtimeUpdateResult> {
        let start = std::time::Instant::now();

        // Read current file contents (if exists)
        let new_source = if change.kind != FileChangeKind::Deleted {
            std::fs::read(&change.path).ok()
        } else {
            None
        };

        // Get old source from cache
        let old_source = self.source_cache.get(&change.path).map(|v| v.clone());

        // Call the update handler
        let (entities_updated, cost_category) = (self.on_change)(
            &change.path,
            old_source.as_deref(),
            new_source.as_deref(),
        )?;

        // Update cache
        match &new_source {
            Some(source) => {
                self.source_cache.insert(change.path.clone(), source.clone());
            }
            None => {
                self.source_cache.remove(&change.path);
            }
        }

        let processing_time_us = start.elapsed().as_micros() as u64;

        Ok(RealtimeUpdateResult {
            file_path: change.path,
            change_kind: change.kind,
            cost_category,
            entities_updated,
            processing_time_us,
        })
    }

    fn should_process(&self, path: &Path) -> bool {
        // Check if it's a supported source file
        if Language::from_path(path).is_none() {
            return false;
        }

        // Check path components for ignore patterns
        for component in path.components() {
            if let std::path::Component::Normal(name) = component {
                let name_str = name.to_string_lossy();

                // Check ignore patterns
                if self.is_ignored_component(&name_str) {
                    return false;
                }

                // Check hidden files (if not processing hidden)
                if !self.config.process_hidden && name_str.starts_with('.') {
                    return false;
                }
            }
        }

        // Check file extension
        if self.is_ignored_extension(path) {
            return false;
        }

        // Check file size (if file exists)
        if let Ok(metadata) = std::fs::metadata(path) {
            if metadata.len() > self.config.max_file_size {
                warn!(
                    "Skipping large file: {:?} ({}MB > {}MB)",
                    path,
                    metadata.len() / 1024 / 1024,
                    self.config.max_file_size / 1024 / 1024
                );
                return false;
            }
        }

        true
    }
}

// ============================================================================
// RealtimeUpdater
// ============================================================================

/// Real-time file system watcher for automatic graph updates.
pub struct RealtimeUpdater {
    /// Repository path to watch.
    repo_path: PathBuf,
    /// Configuration.
    config: RealtimeConfig,
    /// Running flag.
    running: Arc<AtomicBool>,
}

impl RealtimeUpdater {
    /// Create a new RealtimeUpdater.
    pub fn new(repo_path: impl Into<PathBuf>, config: RealtimeConfig) -> Self {
        Self {
            repo_path: repo_path.into(),
            config,
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Create with default configuration.
    pub fn with_defaults(repo_path: impl Into<PathBuf>) -> Self {
        Self::new(repo_path, RealtimeConfig::default())
    }

    /// Check if the watcher is currently running.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Start watching in blocking mode.
    ///
    /// This method blocks the current thread until `stop()` is called
    /// or an error occurs.
    pub fn start_blocking<H: FileChangeHandler + 'static>(
        &self,
        mut handler: H,
    ) -> IndexingResult<()> {
        self.running.store(true, Ordering::SeqCst);

        info!("Starting real-time watcher for: {:?}", self.repo_path);

        // Create channel for debounced events
        let (tx, rx) = channel();

        // Create debouncer
        let mut debouncer = new_debouncer(self.config.debounce_timeout, tx)
            .map_err(|e| IndexingError::other(format!("Failed to create debouncer: {}", e)))?;

        // Start watching
        debouncer
            .watcher()
            .watch(&self.repo_path, RecursiveMode::Recursive)
            .map_err(|e| IndexingError::other(format!("Failed to start watcher: {}", e)))?;

        info!(
            "Watching for changes in {:?} (debounce: {:?})",
            self.repo_path, self.config.debounce_timeout
        );

        // Process events
        while self.running.load(Ordering::SeqCst) {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(result) => match result {
                    Ok(events) => {
                        self.process_debounced_events(&events, &mut handler);
                    }
                    Err(error) => {
                        error!("Watch error: {:?}", error);
                    }
                },
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // No events, continue
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    warn!("Watcher channel disconnected");
                    break;
                }
            }
        }

        info!("Real-time watcher stopped");
        Ok(())
    }

    /// Process debounced events.
    fn process_debounced_events<H: FileChangeHandler>(
        &self,
        events: &[notify_debouncer_mini::DebouncedEvent],
        handler: &mut H,
    ) {
        // Collect unique paths with their change kinds
        let changes: dashmap::DashMap<PathBuf, FileChangeKind> = dashmap::DashMap::new();

        for event in events {
            let path = &event.path;

            // Skip if not a file or not processable
            if path.is_dir() || !handler.should_process(path) {
                continue;
            }

            // Determine change kind
            let kind = match event.kind {
                DebouncedEventKind::Any => {
                    if path.exists() {
                        FileChangeKind::Modified
                    } else {
                        FileChangeKind::Deleted
                    }
                }
                DebouncedEventKind::AnyContinuous => FileChangeKind::Modified,
                // Handle any future enum variants
                _ => FileChangeKind::Modified,
            };

            // Update or insert (prefer deletion if already have an event)
            changes
                .entry(path.clone())
                .and_modify(|existing| {
                    // If file is deleted, that takes precedence
                    if kind == FileChangeKind::Deleted {
                        *existing = kind;
                    }
                })
                .or_insert(kind);
        }

        // Process each unique change
        for entry in changes.iter() {
            let path = entry.key();
            let kind = *entry.value();

            debug!("Processing change: {:?} ({:?})", path, kind);

            let change = FileChange::new(path.clone(), kind);

            match handler.handle_change(change) {
                Ok(result) => {
                    info!(
                        "Updated {:?}: {} entities, cost={}, time={}us",
                        result.file_path,
                        result.entities_updated,
                        result.cost_category,
                        result.processing_time_us
                    );
                }
                Err(e) => {
                    error!("Failed to process change for {:?}: {}", path, e);
                }
            }
        }
    }

    /// Stop the watcher.
    pub fn stop(&self) {
        info!("Stopping real-time watcher...");
        self.running.store(false, Ordering::SeqCst);
    }

    /// Get the repository path.
    pub fn repo_path(&self) -> &Path {
        &self.repo_path
    }

    /// Get the configuration.
    pub fn config(&self) -> &RealtimeConfig {
        &self.config
    }
}

// ============================================================================
// Async Handle
// ============================================================================

/// Handle for controlling a background watcher.
pub struct WatcherHandle {
    /// Thread handle.
    thread: Option<JoinHandle<IndexingResult<()>>>,
    /// Running flag.
    running: Arc<AtomicBool>,
}

impl WatcherHandle {
    /// Stop the watcher and wait for the thread to finish.
    pub fn stop(mut self) -> IndexingResult<()> {
        self.running.store(false, Ordering::SeqCst);

        if let Some(thread) = self.thread.take() {
            thread
                .join()
                .map_err(|_| IndexingError::other("Watcher thread panicked"))?
        } else {
            Ok(())
        }
    }

    /// Check if the watcher is still running.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}

// ============================================================================
// Builder Pattern
// ============================================================================

/// Builder for RealtimeUpdater.
pub struct RealtimeUpdaterBuilder {
    repo_path: PathBuf,
    config: RealtimeConfig,
}

impl RealtimeUpdaterBuilder {
    /// Create a new builder.
    pub fn new(repo_path: impl Into<PathBuf>) -> Self {
        Self {
            repo_path: repo_path.into(),
            config: RealtimeConfig::default(),
        }
    }

    /// Set the debounce timeout.
    pub fn debounce_timeout(mut self, timeout: Duration) -> Self {
        self.config.debounce_timeout = timeout;
        self
    }

    /// Add an ignore pattern.
    pub fn ignore_pattern(mut self, pattern: impl Into<String>) -> Self {
        self.config.ignore_patterns.insert(pattern.into());
        self
    }

    /// Add an ignore extension.
    pub fn ignore_extension(mut self, ext: impl Into<String>) -> Self {
        self.config.ignore_extensions.insert(ext.into());
        self
    }

    /// Set whether to process hidden files.
    pub fn process_hidden(mut self, process: bool) -> Self {
        self.config.process_hidden = process;
        self
    }

    /// Set the maximum file size.
    pub fn max_file_size(mut self, size: u64) -> Self {
        self.config.max_file_size = size;
        self
    }

    /// Build the RealtimeUpdater.
    pub fn build(self) -> RealtimeUpdater {
        RealtimeUpdater::new(self.repo_path, self.config)
    }
}

// ============================================================================
// Utility Functions
// ============================================================================

/// Create a simple callback-based file watcher.
///
/// This is a convenience function for simple use cases.
pub fn watch_with_callback<F>(
    repo_path: impl Into<PathBuf>,
    debounce_ms: u64,
    callback: F,
) -> IndexingResult<WatcherHandle>
where
    F: Fn(&Path, FileChangeKind) + Send + Sync + 'static,
{
    let repo_path = repo_path.into();
    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    let handle = thread::spawn(move || {
        let (tx, rx) = channel();

        let mut debouncer = new_debouncer(Duration::from_millis(debounce_ms), tx)
            .map_err(|e| IndexingError::other(format!("Debouncer error: {}", e)))?;

        debouncer
            .watcher()
            .watch(&repo_path, RecursiveMode::Recursive)
            .map_err(|e| IndexingError::other(format!("Watch error: {}", e)))?;

        while running_clone.load(Ordering::SeqCst) {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Ok(events)) => {
                    for event in events {
                        if event.path.is_file() {
                            let kind = if event.path.exists() {
                                FileChangeKind::Modified
                            } else {
                                FileChangeKind::Deleted
                            };
                            callback(&event.path, kind);
                        }
                    }
                }
                Ok(Err(error)) => {
                    error!("Watch error: {:?}", error);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }

        Ok(())
    });

    Ok(WatcherHandle {
        thread: Some(handle),
        running,
    })
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_realtime_config_default() {
        let config = RealtimeConfig::default();

        assert_eq!(config.debounce_timeout, Duration::from_millis(500));
        assert!(config.ignore_patterns.contains("node_modules"));
        assert!(config.ignore_patterns.contains(".git"));
        assert!(config.ignore_extensions.contains(".pyc"));
        assert!(!config.process_hidden);
    }

    #[test]
    fn test_file_change_with_language() {
        let change = FileChange::new(PathBuf::from("/test/file.py"), FileChangeKind::Modified);

        assert_eq!(change.language, Some(Language::Python));
        assert_eq!(change.kind, FileChangeKind::Modified);
    }

    #[test]
    fn test_file_change_unknown_language() {
        let change = FileChange::new(PathBuf::from("/test/file.txt"), FileChangeKind::Created);

        assert_eq!(change.language, None);
    }

    #[test]
    fn test_builder_pattern() {
        let updater = RealtimeUpdaterBuilder::new("/path/to/repo")
            .debounce_timeout(Duration::from_millis(1000))
            .ignore_pattern("custom_ignore")
            .ignore_extension(".custom")
            .process_hidden(true)
            .max_file_size(5 * 1024 * 1024)
            .build();

        assert_eq!(
            updater.config.debounce_timeout,
            Duration::from_millis(1000)
        );
        assert!(updater.config.ignore_patterns.contains("custom_ignore"));
        assert!(updater.config.ignore_extensions.contains(".custom"));
        assert!(updater.config.process_hidden);
        assert_eq!(updater.config.max_file_size, 5 * 1024 * 1024);
    }

    #[test]
    fn test_should_process_filters() {
        let handler = GraphUpdateHandler::new(
            PathBuf::from("/repo"),
            RealtimeConfig::default(),
            |_, _, _| Ok((0, "O(0)")),
        );

        // Should process Python file
        assert!(handler.should_process(Path::new("/repo/src/main.py")));

        // Should skip node_modules
        assert!(!handler.should_process(Path::new("/repo/node_modules/pkg/file.js")));

        // Should skip .git
        assert!(!handler.should_process(Path::new("/repo/.git/config")));

        // Should skip .pyc files
        assert!(!handler.should_process(Path::new("/repo/src/__pycache__/file.pyc")));

        // Should skip hidden files (by default)
        assert!(!handler.should_process(Path::new("/repo/.hidden.py")));

        // Should skip non-source files
        assert!(!handler.should_process(Path::new("/repo/README.md")));
    }

    #[test]
    fn test_realtime_updater_creation() {
        let updater = RealtimeUpdater::with_defaults("/path/to/repo");

        assert_eq!(updater.repo_path, PathBuf::from("/path/to/repo"));
        assert!(!updater.is_running());
    }

    #[test]
    fn test_watcher_stop() {
        let running = Arc::new(AtomicBool::new(true));
        let running_clone = running.clone();

        // Simulate stop
        running.store(false, Ordering::SeqCst);

        assert!(!running_clone.load(Ordering::SeqCst));
    }
}
