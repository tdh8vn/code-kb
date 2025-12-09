//! Storage Service (P3-005, P3-006, P3-007, P3-008)
//!
//! This module provides file storage management for project source code.
//!
//! # Features
//!
//! - Create/delete project storage directories
//! - Save uploaded files
//! - Extract ZIP and tar.gz archives
//! - Clone Git repositories
//! - List files in project storage
//! - Get file counts and statistics
//!
//! # Storage Layout
//!
//! ```text
//! {STORAGE_PATH}/
//! └── {project_id}/
//!     ├── source/           # Extracted source files
//!     │   ├── src/
//!     │   ├── tests/
//!     │   └── ...
//!     └── uploads/          # Original uploaded archives
//!         └── source.zip
//! ```
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::services::StorageService;
//!
//! let service = StorageService::new("/var/graphcode/storage", 1024 * 1024 * 1024);
//!
//! // Create project storage
//! service.create_project_storage("project-123")?;
//!
//! // Save uploaded file
//! let upload_result = service.save_upload("project-123", file_data, "source.zip").await?;
//!
//! // Extract archive
//! let extract_result = service.extract_archive("project-123", "source.zip")?;
//! ```

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use git2::{FetchOptions, RemoteCallbacks, Cred, CredentialType};
use walkdir::WalkDir;
use zip::ZipArchive;
use flate2::read::GzDecoder;
use tar::Archive as TarArchive;
use serde::Serialize;

use crate::error::AppError;

/// Allowed archive extensions
const ALLOWED_EXTENSIONS: &[&str] = &["zip", "tar.gz", "tgz"];

/// Maximum number of files to extract (prevent zip bombs)
const MAX_FILES_LIMIT: usize = 100_000;

/// Maximum extraction ratio (uncompressed/compressed) for security
const MAX_EXTRACTION_RATIO: f64 = 100.0;

/// Storage service for managing project files.
#[derive(Clone)]
pub struct StorageService {
    /// Base storage path
    base_path: PathBuf,
    /// Maximum upload size in bytes
    max_upload_size: usize,
}

/// Result of a file upload operation.
#[derive(Debug, Clone, Serialize)]
pub struct UploadResult {
    /// Upload ID (UUID)
    pub upload_id: String,
    /// Original filename
    pub filename: String,
    /// File size in bytes
    pub size_bytes: u64,
    /// Path where file was saved
    pub saved_path: String,
}

/// Result of an archive extraction operation.
#[derive(Debug, Clone, Serialize)]
pub struct ExtractResult {
    /// Total number of files extracted
    pub files_count: usize,
    /// Total size of extracted files in bytes
    pub total_size_bytes: u64,
    /// Size in MB
    pub total_size_mb: f64,
    /// Files by extension
    pub files_by_extension: HashMap<String, usize>,
    /// Path to extracted files
    pub source_path: String,
}

/// Project storage statistics.
#[derive(Debug, Clone, Serialize)]
pub struct StorageStats {
    /// Total number of files
    pub files_count: usize,
    /// Total size in bytes
    pub total_size_bytes: u64,
    /// Size in MB
    pub total_size_mb: f64,
    /// Files by extension
    pub files_by_extension: HashMap<String, usize>,
}

/// Result of a git clone operation.
#[derive(Debug, Clone, Serialize)]
pub struct CloneResult {
    /// Repository URL that was cloned
    pub repo_url: String,
    /// Branch that was checked out
    pub branch: String,
    /// Commit hash (short)
    pub commit_hash: String,
    /// Total number of files
    pub files_count: usize,
    /// Total size of files in bytes
    pub total_size_bytes: u64,
    /// Size in MB
    pub total_size_mb: f64,
    /// Files by extension
    pub files_by_extension: HashMap<String, usize>,
    /// Path to cloned files
    pub source_path: String,
}

/// Options for git clone operation.
#[derive(Debug, Clone, Default)]
pub struct CloneOptions {
    /// Branch to checkout (default: default branch)
    pub branch: Option<String>,
    /// Depth for shallow clone (default: full clone)
    pub depth: Option<u32>,
    /// Username for authentication
    pub username: Option<String>,
    /// Password or token for authentication
    pub password: Option<String>,
}

impl StorageService {
    /// Create a new StorageService.
    ///
    /// # Arguments
    ///
    /// * `base_path` - Base storage directory path
    /// * `max_upload_size` - Maximum upload size in bytes
    pub fn new(base_path: impl Into<PathBuf>, max_upload_size: usize) -> Self {
        Self {
            base_path: base_path.into(),
            max_upload_size,
        }
    }

    /// Get the base storage path.
    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    /// Get the project storage path.
    pub fn project_path(&self, project_id: &str) -> PathBuf {
        self.base_path.join(project_id)
    }

    /// Get the source directory path for a project.
    pub fn source_path(&self, project_id: &str) -> PathBuf {
        self.project_path(project_id).join("source")
    }

    /// Get the uploads directory path for a project.
    pub fn uploads_path(&self, project_id: &str) -> PathBuf {
        self.project_path(project_id).join("uploads")
    }

    /// Create storage directories for a project.
    pub fn create_project_storage(&self, project_id: &str) -> Result<(), AppError> {
        let project_path = self.project_path(project_id);
        let source_path = self.source_path(project_id);
        let uploads_path = self.uploads_path(project_id);

        // Create directories
        fs::create_dir_all(&source_path).map_err(|e| {
            AppError::FileError(format!("Failed to create source directory: {}", e))
        })?;

        fs::create_dir_all(&uploads_path).map_err(|e| {
            AppError::FileError(format!("Failed to create uploads directory: {}", e))
        })?;

        log::info!(
            "Created storage directories for project {} at {:?}",
            project_id,
            project_path
        );

        Ok(())
    }

    /// Delete storage for a project.
    pub fn delete_project_storage(&self, project_id: &str) -> Result<(), AppError> {
        let project_path = self.project_path(project_id);

        if project_path.exists() {
            fs::remove_dir_all(&project_path).map_err(|e| {
                AppError::FileError(format!("Failed to delete project storage: {}", e))
            })?;

            log::info!("Deleted storage for project {}", project_id);
        }

        Ok(())
    }

    /// Save an uploaded file.
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `data` - File data bytes
    /// * `filename` - Original filename
    ///
    /// # Returns
    ///
    /// Upload result with file info.
    pub async fn save_upload(
        &self,
        project_id: &str,
        data: Vec<u8>,
        filename: &str,
    ) -> Result<UploadResult, AppError> {
        // Validate file size
        if data.len() > self.max_upload_size {
            return Err(AppError::UploadError(format!(
                "File size {} exceeds maximum allowed size {}",
                data.len(),
                self.max_upload_size
            )));
        }

        // Validate filename
        let filename = sanitize_filename(filename)?;
        validate_archive_extension(&filename)?;

        // Ensure directories exist
        self.create_project_storage(project_id)?;

        // Generate upload ID and save path
        let upload_id = uuid::Uuid::new_v4().to_string();
        let save_path = self.uploads_path(project_id).join(&filename);

        // Write file
        let mut file = File::create(&save_path).map_err(|e| {
            AppError::FileError(format!("Failed to create file: {}", e))
        })?;

        file.write_all(&data).map_err(|e| {
            AppError::FileError(format!("Failed to write file: {}", e))
        })?;

        let size_bytes = data.len() as u64;

        log::info!(
            "Saved upload {} ({} bytes) for project {}",
            filename,
            size_bytes,
            project_id
        );

        Ok(UploadResult {
            upload_id,
            filename,
            size_bytes,
            saved_path: save_path.to_string_lossy().to_string(),
        })
    }

    /// Extract an archive to the source directory.
    ///
    /// Supports ZIP and tar.gz formats.
    pub fn extract_archive(
        &self,
        project_id: &str,
        filename: &str,
    ) -> Result<ExtractResult, AppError> {
        let archive_path = self.uploads_path(project_id).join(filename);
        let source_path = self.source_path(project_id);

        // Clear existing source directory
        if source_path.exists() {
            fs::remove_dir_all(&source_path).map_err(|e| {
                AppError::FileError(format!("Failed to clear source directory: {}", e))
            })?;
        }
        fs::create_dir_all(&source_path).map_err(|e| {
            AppError::FileError(format!("Failed to create source directory: {}", e))
        })?;

        // Determine archive type and extract
        let filename_lower = filename.to_lowercase();
        if filename_lower.ends_with(".zip") {
            self.extract_zip(&archive_path, &source_path)
        } else if filename_lower.ends_with(".tar.gz") || filename_lower.ends_with(".tgz") {
            self.extract_tar_gz(&archive_path, &source_path)
        } else {
            Err(AppError::UploadError(format!(
                "Unsupported archive format: {}",
                filename
            )))
        }
    }

    /// Extract a ZIP archive.
    fn extract_zip(&self, archive_path: &Path, dest_path: &Path) -> Result<ExtractResult, AppError> {
        let file = File::open(archive_path).map_err(|e| {
            AppError::FileError(format!("Failed to open archive: {}", e))
        })?;

        let compressed_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mut archive = ZipArchive::new(file).map_err(|e| {
            AppError::UploadError(format!("Invalid ZIP archive: {}", e))
        })?;

        let file_count = archive.len();
        if file_count > MAX_FILES_LIMIT {
            return Err(AppError::UploadError(format!(
                "Archive contains too many files ({} > {})",
                file_count, MAX_FILES_LIMIT
            )));
        }

        let mut total_size: u64 = 0;
        let mut files_by_extension: HashMap<String, usize> = HashMap::new();
        let mut extracted_count = 0;

        for i in 0..file_count {
            let mut zip_file = archive.by_index(i).map_err(|e| {
                AppError::UploadError(format!("Failed to read archive entry: {}", e))
            })?;

            // Get sanitized path
            let file_path = match zip_file.enclosed_name() {
                Some(p) => p.to_owned(),
                None => continue, // Skip invalid paths
            };

            let dest_file_path = dest_path.join(&file_path);

            // Create parent directories
            if let Some(parent) = dest_file_path.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    AppError::FileError(format!("Failed to create directory: {}", e))
                })?;
            }

            if zip_file.is_dir() {
                fs::create_dir_all(&dest_file_path).ok();
            } else {
                // Check extraction ratio for security
                let uncompressed_size = zip_file.size();
                total_size += uncompressed_size;

                if compressed_size > 0 {
                    let ratio = total_size as f64 / compressed_size as f64;
                    if ratio > MAX_EXTRACTION_RATIO {
                        return Err(AppError::UploadError(
                            "Archive appears to be a zip bomb (excessive compression ratio)".to_string()
                        ));
                    }
                }

                // Extract file
                let mut outfile = File::create(&dest_file_path).map_err(|e| {
                    AppError::FileError(format!("Failed to create file: {}", e))
                })?;

                std::io::copy(&mut zip_file, &mut outfile).map_err(|e| {
                    AppError::FileError(format!("Failed to extract file: {}", e))
                })?;

                extracted_count += 1;

                // Track extension
                if let Some(ext) = file_path.extension() {
                    let ext_str = ext.to_string_lossy().to_lowercase();
                    *files_by_extension.entry(ext_str).or_insert(0) += 1;
                }
            }
        }

        log::info!(
            "Extracted {} files ({} MB) from ZIP archive",
            extracted_count,
            total_size as f64 / 1_048_576.0
        );

        Ok(ExtractResult {
            files_count: extracted_count,
            total_size_bytes: total_size,
            total_size_mb: total_size as f64 / 1_048_576.0,
            files_by_extension,
            source_path: dest_path.to_string_lossy().to_string(),
        })
    }

    /// Extract a tar.gz archive.
    fn extract_tar_gz(&self, archive_path: &Path, dest_path: &Path) -> Result<ExtractResult, AppError> {
        let file = File::open(archive_path).map_err(|e| {
            AppError::FileError(format!("Failed to open archive: {}", e))
        })?;

        let compressed_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        let gz = GzDecoder::new(file);
        let mut archive = TarArchive::new(gz);

        let mut total_size: u64 = 0;
        let mut files_by_extension: HashMap<String, usize> = HashMap::new();
        let mut extracted_count = 0;

        for entry in archive.entries().map_err(|e| {
            AppError::UploadError(format!("Failed to read archive: {}", e))
        })? {
            let mut entry = entry.map_err(|e| {
                AppError::UploadError(format!("Failed to read archive entry: {}", e))
            })?;

            // Security check: skip entries with absolute paths or ..
            let path = entry.path().map_err(|e| {
                AppError::UploadError(format!("Invalid path in archive: {}", e))
            })?.to_path_buf();  // Clone to avoid borrow conflict

            if path.is_absolute() || path.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
                continue;
            }

            let dest_file_path = dest_path.join(&path);

            // Check file count limit
            extracted_count += 1;
            if extracted_count > MAX_FILES_LIMIT {
                return Err(AppError::UploadError(format!(
                    "Archive contains too many files (> {})",
                    MAX_FILES_LIMIT
                )));
            }

            // Check extraction ratio
            let entry_size = entry.header().size().unwrap_or(0);
            total_size += entry_size;

            if compressed_size > 0 {
                let ratio = total_size as f64 / compressed_size as f64;
                if ratio > MAX_EXTRACTION_RATIO {
                    return Err(AppError::UploadError(
                        "Archive appears to be a tar bomb (excessive compression ratio)".to_string()
                    ));
                }
            }

            // Extract
            entry.unpack(&dest_file_path).map_err(|e| {
                AppError::FileError(format!("Failed to extract: {}", e))
            })?;

            // Track extension for files
            if dest_file_path.is_file() {
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_string_lossy().to_lowercase();
                    *files_by_extension.entry(ext_str).or_insert(0) += 1;
                }
            }
        }

        log::info!(
            "Extracted {} files ({} MB) from tar.gz archive",
            extracted_count,
            total_size as f64 / 1_048_576.0
        );

        Ok(ExtractResult {
            files_count: extracted_count,
            total_size_bytes: total_size,
            total_size_mb: total_size as f64 / 1_048_576.0,
            files_by_extension,
            source_path: dest_path.to_string_lossy().to_string(),
        })
    }

    /// Get storage statistics for a project.
    pub fn get_storage_stats(&self, project_id: &str) -> Result<StorageStats, AppError> {
        let source_path = self.source_path(project_id);

        if !source_path.exists() {
            return Ok(StorageStats {
                files_count: 0,
                total_size_bytes: 0,
                total_size_mb: 0.0,
                files_by_extension: HashMap::new(),
            });
        }

        let mut files_count = 0;
        let mut total_size: u64 = 0;
        let mut files_by_extension: HashMap<String, usize> = HashMap::new();

        for entry in WalkDir::new(&source_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            files_count += 1;

            if let Ok(metadata) = entry.metadata() {
                total_size += metadata.len();
            }

            if let Some(ext) = entry.path().extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                *files_by_extension.entry(ext_str).or_insert(0) += 1;
            }
        }

        Ok(StorageStats {
            files_count,
            total_size_bytes: total_size,
            total_size_mb: total_size as f64 / 1_048_576.0,
            files_by_extension,
        })
    }

    /// List files in project source directory.
    pub fn list_source_files(&self, project_id: &str) -> Result<Vec<String>, AppError> {
        let source_path = self.source_path(project_id);

        if !source_path.exists() {
            return Ok(Vec::new());
        }

        let files: Vec<String> = WalkDir::new(&source_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter_map(|e| {
                e.path()
                    .strip_prefix(&source_path)
                    .ok()
                    .map(|p| p.to_string_lossy().to_string())
            })
            .collect();

        Ok(files)
    }

    /// Check if project has source files.
    pub fn has_source_files(&self, project_id: &str) -> bool {
        let source_path = self.source_path(project_id);
        source_path.exists() && source_path.read_dir().map(|mut d| d.next().is_some()).unwrap_or(false)
    }

    /// Read a source file's content (P9-026)
    ///
    /// # Arguments
    /// * `project_id` - Project ID
    /// * `file_path` - Relative path within source directory
    ///
    /// # Returns
    /// File content as string
    pub fn read_source_file(&self, project_id: &str, file_path: &str) -> Result<String, AppError> {
        let source_path = self.source_path(project_id);
        let full_path = source_path.join(file_path);

        // Security check: ensure path is within source directory
        let canonical = full_path.canonicalize().map_err(|e| {
            AppError::FileError(format!("Failed to resolve file path {}: {}", file_path, e))
        })?;

        let source_canonical = source_path.canonicalize().map_err(|e| {
            AppError::FileError(format!("Failed to resolve source path: {}", e))
        })?;

        if !canonical.starts_with(&source_canonical) {
            return Err(AppError::FileError(format!(
                "File path {} is outside project source directory",
                file_path
            )));
        }

        std::fs::read_to_string(&canonical).map_err(|e| {
            AppError::FileError(format!("Failed to read file {}: {}", file_path, e))
        })
    }

    // =========================================================================
    // Git Clone Operations (P3-007)
    // =========================================================================

    /// Clone a git repository into project storage.
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `repo_url` - Git repository URL (https or git protocol)
    /// * `options` - Clone options (branch, depth, auth)
    ///
    /// # Returns
    ///
    /// CloneResult with repository info and file statistics.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let result = service.clone_repository(
    ///     "project-123",
    ///     "https://github.com/user/repo.git",
    ///     CloneOptions::default(),
    /// )?;
    /// ```
    pub fn clone_repository(
        &self,
        project_id: &str,
        repo_url: &str,
        options: CloneOptions,
    ) -> Result<CloneResult, AppError> {
        // Validate URL
        validate_git_url(repo_url)?;

        // Create project storage
        self.create_project_storage(project_id)?;

        let source_path = self.source_path(project_id);

        // Remove existing source files if any
        if source_path.exists() {
            fs::remove_dir_all(&source_path).map_err(|e| {
                AppError::FileError(format!("Failed to clear source directory: {}", e))
            })?;
            fs::create_dir_all(&source_path).map_err(|e| {
                AppError::FileError(format!("Failed to recreate source directory: {}", e))
            })?;
        }

        log::info!("Cloning repository {} to {:?}", repo_url, source_path);

        // Setup callbacks for authentication
        let mut callbacks = RemoteCallbacks::new();

        // Handle authentication if credentials provided
        if let (Some(ref username), Some(ref password)) = (&options.username, &options.password) {
            let username = username.clone();
            let password = password.clone();
            callbacks.credentials(move |_url, _username_from_url, allowed_types| {
                if allowed_types.contains(CredentialType::USER_PASS_PLAINTEXT) {
                    Cred::userpass_plaintext(&username, &password)
                } else {
                    Err(git2::Error::from_str("Unsupported credential type"))
                }
            });
        }

        // Setup fetch options
        let mut fetch_options = FetchOptions::new();
        fetch_options.remote_callbacks(callbacks);

        // Setup builder with options
        let mut builder = git2::build::RepoBuilder::new();
        builder.fetch_options(fetch_options);

        // Set branch if specified
        if let Some(ref branch) = options.branch {
            builder.branch(branch);
        }

        // Clone the repository
        let repo = builder.clone(repo_url, &source_path).map_err(|e| {
            AppError::UploadError(format!("Failed to clone repository: {}", e))
        })?;

        // Get repository info
        let head = repo.head().map_err(|e| {
            AppError::UploadError(format!("Failed to get HEAD: {}", e))
        })?;

        let branch_name = head
            .shorthand()
            .unwrap_or("HEAD")
            .to_string();

        let commit = head.peel_to_commit().map_err(|e| {
            AppError::UploadError(format!("Failed to get commit: {}", e))
        })?;

        let commit_hash = commit.id().to_string()[..8].to_string();

        // Calculate file statistics (excluding .git directory)
        let stats = self.calculate_directory_stats(&source_path)?;

        log::info!(
            "Cloned {} files ({} MB) from {} @ {}",
            stats.files_count,
            stats.total_size_mb,
            repo_url,
            commit_hash
        );

        Ok(CloneResult {
            repo_url: repo_url.to_string(),
            branch: branch_name,
            commit_hash,
            files_count: stats.files_count,
            total_size_bytes: stats.total_size_bytes,
            total_size_mb: stats.total_size_mb,
            files_by_extension: stats.files_by_extension,
            source_path: source_path.to_string_lossy().to_string(),
        })
    }

    /// Calculate directory statistics (excluding .git directory).
    fn calculate_directory_stats(&self, path: &Path) -> Result<StorageStats, AppError> {
        let mut files_count = 0;
        let mut total_size_bytes = 0u64;
        let mut files_by_extension: HashMap<String, usize> = HashMap::new();

        for entry in WalkDir::new(path)
            .into_iter()
            .filter_entry(|e| {
                // Skip .git directory
                !e.file_name().to_str().map(|s| s == ".git").unwrap_or(false)
            })
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                files_count += 1;
                if let Ok(metadata) = entry.metadata() {
                    total_size_bytes += metadata.len();
                }

                // Track extension
                if let Some(ext) = entry.path().extension() {
                    let ext_str = ext.to_string_lossy().to_lowercase();
                    *files_by_extension.entry(ext_str).or_insert(0) += 1;
                }
            }
        }

        Ok(StorageStats {
            files_count,
            total_size_bytes,
            total_size_mb: total_size_bytes as f64 / 1_048_576.0,
            files_by_extension,
        })
    }
}

/// Sanitize filename to prevent path traversal attacks.
fn sanitize_filename(filename: &str) -> Result<String, AppError> {
    // Get just the filename, not the path
    let name = Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| AppError::UploadError("Invalid filename".to_string()))?;

    // Check for empty or suspicious names
    if name.is_empty() || name.starts_with('.') || name.contains("..") {
        return Err(AppError::UploadError("Invalid filename".to_string()));
    }

    Ok(name.to_string())
}

/// Validate that the file has an allowed archive extension.
fn validate_archive_extension(filename: &str) -> Result<(), AppError> {
    let filename_lower = filename.to_lowercase();

    let valid = ALLOWED_EXTENSIONS.iter().any(|ext| {
        filename_lower.ends_with(&format!(".{}", ext))
    });

    if !valid {
        return Err(AppError::UploadError(format!(
            "Invalid file type. Allowed types: {}",
            ALLOWED_EXTENSIONS.join(", ")
        )));
    }

    Ok(())
}

/// Validate git repository URL.
fn validate_git_url(url: &str) -> Result<(), AppError> {
    // Allow https:// and git:// protocols
    if url.starts_with("https://") || url.starts_with("git://") || url.starts_with("git@") {
        // Basic validation - should have host and path
        if url.len() > 15 && (url.contains("github.com") || url.contains("gitlab.com") || url.contains("bitbucket.org") || url.contains('/')) {
            return Ok(());
        }
    }

    // Also allow ssh-style URLs: git@host:user/repo.git
    if url.starts_with("git@") && url.contains(':') && url.contains('/') {
        return Ok(());
    }

    Err(AppError::UploadError(
        "Invalid git URL. Use https://, git://, or git@host:user/repo.git format".to_string()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::io::Write;

    #[test]
    fn test_sanitize_filename_valid() {
        assert_eq!(sanitize_filename("source.zip").unwrap(), "source.zip");
        assert_eq!(sanitize_filename("my-project.tar.gz").unwrap(), "my-project.tar.gz");
    }

    #[test]
    fn test_sanitize_filename_with_path() {
        // Should extract just the filename
        assert_eq!(sanitize_filename("/path/to/source.zip").unwrap(), "source.zip");
        assert_eq!(sanitize_filename("folder/source.zip").unwrap(), "source.zip");
    }

    #[test]
    fn test_sanitize_filename_invalid() {
        assert!(sanitize_filename("..").is_err());
        assert!(sanitize_filename(".hidden").is_err());
        assert!(sanitize_filename("").is_err());
    }

    #[test]
    fn test_validate_archive_extension() {
        assert!(validate_archive_extension("source.zip").is_ok());
        assert!(validate_archive_extension("source.tar.gz").is_ok());
        assert!(validate_archive_extension("source.tgz").is_ok());
        assert!(validate_archive_extension("source.exe").is_err());
        assert!(validate_archive_extension("source.txt").is_err());
    }

    #[test]
    fn test_create_project_storage() {
        let temp = tempdir().unwrap();
        let service = StorageService::new(temp.path(), 1024 * 1024);

        service.create_project_storage("test-project").unwrap();

        assert!(service.source_path("test-project").exists());
        assert!(service.uploads_path("test-project").exists());
    }

    #[test]
    fn test_delete_project_storage() {
        let temp = tempdir().unwrap();
        let service = StorageService::new(temp.path(), 1024 * 1024);

        service.create_project_storage("test-project").unwrap();
        assert!(service.project_path("test-project").exists());

        service.delete_project_storage("test-project").unwrap();
        assert!(!service.project_path("test-project").exists());
    }

    #[test]
    fn test_storage_stats_empty() {
        let temp = tempdir().unwrap();
        let service = StorageService::new(temp.path(), 1024 * 1024);

        let stats = service.get_storage_stats("nonexistent").unwrap();
        assert_eq!(stats.files_count, 0);
        assert_eq!(stats.total_size_bytes, 0);
    }

    #[test]
    fn test_storage_stats_with_files() {
        let temp = tempdir().unwrap();
        let service = StorageService::new(temp.path(), 1024 * 1024);

        service.create_project_storage("test-project").unwrap();

        // Create some test files
        let source_path = service.source_path("test-project");
        let file1 = source_path.join("test.rs");
        let file2 = source_path.join("test.py");

        fs::write(&file1, "fn main() {}").unwrap();
        fs::write(&file2, "print('hello')").unwrap();

        let stats = service.get_storage_stats("test-project").unwrap();
        assert_eq!(stats.files_count, 2);
        assert!(stats.total_size_bytes > 0);
        assert_eq!(stats.files_by_extension.get("rs"), Some(&1));
        assert_eq!(stats.files_by_extension.get("py"), Some(&1));
    }

    #[test]
    fn test_list_source_files() {
        let temp = tempdir().unwrap();
        let service = StorageService::new(temp.path(), 1024 * 1024);

        service.create_project_storage("test-project").unwrap();

        let source_path = service.source_path("test-project");
        fs::create_dir_all(source_path.join("src")).unwrap();
        fs::write(source_path.join("main.rs"), "fn main() {}").unwrap();
        fs::write(source_path.join("src/lib.rs"), "// lib").unwrap();

        let files = service.list_source_files("test-project").unwrap();
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn test_has_source_files() {
        let temp = tempdir().unwrap();
        let service = StorageService::new(temp.path(), 1024 * 1024);

        assert!(!service.has_source_files("nonexistent"));

        service.create_project_storage("test-project").unwrap();
        assert!(!service.has_source_files("test-project")); // Empty

        let source_path = service.source_path("test-project");
        fs::write(source_path.join("test.txt"), "hello").unwrap();
        assert!(service.has_source_files("test-project"));
    }

    // =========================================================================
    // Git Clone Tests (P3-007)
    // =========================================================================

    #[test]
    fn test_validate_git_url_https() {
        assert!(validate_git_url("https://github.com/user/repo.git").is_ok());
        assert!(validate_git_url("https://gitlab.com/user/repo.git").is_ok());
        assert!(validate_git_url("https://bitbucket.org/user/repo.git").is_ok());
        assert!(validate_git_url("https://example.com/user/repo.git").is_ok());
    }

    #[test]
    fn test_validate_git_url_git_protocol() {
        assert!(validate_git_url("git://github.com/user/repo.git").is_ok());
    }

    #[test]
    fn test_validate_git_url_ssh() {
        assert!(validate_git_url("git@github.com:user/repo.git").is_ok());
        assert!(validate_git_url("git@gitlab.com:group/repo.git").is_ok());
    }

    #[test]
    fn test_validate_git_url_invalid() {
        assert!(validate_git_url("http://github.com/user/repo.git").is_err()); // HTTP not allowed
        assert!(validate_git_url("ftp://github.com/user/repo.git").is_err());
        assert!(validate_git_url("not-a-url").is_err());
        assert!(validate_git_url("").is_err());
    }

    #[test]
    fn test_clone_options_default() {
        let options = CloneOptions::default();
        assert!(options.branch.is_none());
        assert!(options.depth.is_none());
        assert!(options.username.is_none());
        assert!(options.password.is_none());
    }

    #[test]
    fn test_clone_options_with_branch() {
        let options = CloneOptions {
            branch: Some("develop".to_string()),
            ..Default::default()
        };
        assert_eq!(options.branch, Some("develop".to_string()));
    }

    #[test]
    fn test_clone_result_struct() {
        let result = CloneResult {
            repo_url: "https://github.com/user/repo.git".to_string(),
            branch: "main".to_string(),
            commit_hash: "abc12345".to_string(),
            files_count: 100,
            total_size_bytes: 1_000_000,
            total_size_mb: 0.95,
            files_by_extension: HashMap::new(),
            source_path: "/storage/project/source".to_string(),
        };

        assert_eq!(result.repo_url, "https://github.com/user/repo.git");
        assert_eq!(result.branch, "main");
        assert_eq!(result.commit_hash, "abc12345");
        assert_eq!(result.files_count, 100);
    }

    #[test]
    fn test_calculate_directory_stats() {
        let temp = tempdir().unwrap();
        let service = StorageService::new(temp.path(), 1024 * 1024);

        // Create some test files
        let dir = temp.path().join("test_dir");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("file1.rs"), "fn main() {}").unwrap();
        fs::write(dir.join("file2.rs"), "// comment").unwrap();
        fs::write(dir.join("file3.py"), "print('hello')").unwrap();

        // Create a .git directory that should be excluded
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/config"), "[core]").unwrap();

        let stats = service.calculate_directory_stats(&dir).unwrap();

        assert_eq!(stats.files_count, 3); // .git files excluded
        assert_eq!(stats.files_by_extension.get("rs"), Some(&2));
        assert_eq!(stats.files_by_extension.get("py"), Some(&1));
    }
}
