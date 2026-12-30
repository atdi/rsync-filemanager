use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::sftp::client::SftpClient;
use crate::sftp::types::FileEntry;

/// High-level SFTP operations built on top of the raw client.
pub struct SftpOperations {
    pub client: SftpClient,
}

impl SftpOperations {
    pub fn new(client: SftpClient) -> Self {
        Self { client }
    }

    /// List directory contents with full metadata.
    pub async fn list_directory(&self, path: &str) -> Result<Vec<FileEntry>> {
        self.client.list_dir(path).await
    }

    /// Create a new directory on the remote storage.
    /// Succeeds silently if the directory already exists (like `mkdir -p`).
    pub async fn create_folder(&self, parent_path: &str, folder_name: &str) -> Result<()> {
        let full_path = Self::join_path(parent_path, folder_name);
        self.client.create_dir_all(&full_path).await
    }

    /// Upload a local file to a remote directory.
    pub async fn upload(
        &self,
        local_path: &Path,
        remote_dir: &str,
        progress_callback: Option<Box<dyn Fn(u64, u64) + Send>>,
    ) -> Result<String> {
        let file_name = local_path
            .file_name()
            .and_then(|n| n.to_str())
            .context("Invalid local file name")?;

        let remote_path = Self::join_path(remote_dir, file_name);

        self.client
            .upload_file(local_path, &remote_path, progress_callback)
            .await?;

        Ok(remote_path)
    }

    /// Recursively upload a local folder with all subfolders and files.
    /// Returns the remote path of the uploaded folder.
    pub async fn upload_folder(
        &self,
        local_dir: &Path,
        remote_dir: &str,
        progress_callback: Option<Arc<dyn Fn(u64, u64) + Send + Sync>>,
    ) -> Result<String> {
        let folder_name = local_dir
            .file_name()
            .and_then(|n| n.to_str())
            .context("Invalid local folder name")?;

        let remote_folder = Self::join_path(remote_dir, folder_name);

        // Collect all files with their relative paths and compute total size
        let mut files: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut total_size: u64 = 0;
        Self::collect_files(local_dir, local_dir, &mut files, &mut total_size)?;

        if files.is_empty() {
            // Just create the empty folder on remote (succeeds if it already exists)
            self.client.create_dir_all(&remote_folder).await?;
            return Ok(remote_folder);
        }

        // Create the root remote folder (succeeds silently if it already exists)
        self.client.create_dir_all(&remote_folder).await?;

        let mut uploaded_bytes: u64 = 0;

        for (local_path, relative_path) in &files {
            let remote_path =
                Self::join_path(&remote_folder, &relative_path.to_string_lossy());

            // Ensure parent directories exist on remote (like mkdir -p)
            if let Some(parent) = Path::new(&remote_path).parent() {
                self.client
                    .create_dir_all(&parent.to_string_lossy())
                    .await?;
            }

            let file_size = std::fs::metadata(local_path)
                .map(|m| m.len())
                .unwrap_or(0);

            // Wrap the progress callback to report cumulative progress
            let file_progress: Option<Box<dyn Fn(u64, u64) + Send>> =
                progress_callback.as_ref().map(|cb| {
                    let cb = Arc::clone(cb);
                    let offset = uploaded_bytes;
                    let total = total_size;
                    Box::new(move |current: u64, _file_total: u64| {
                        cb(offset + current, total);
                    }) as Box<dyn Fn(u64, u64) + Send>
                });

            self.client
                .upload_file(local_path, &remote_path, file_progress)
                .await?;

            uploaded_bytes += file_size;

            // Report completion of this file
            if let Some(ref cb) = progress_callback {
                cb(uploaded_bytes, total_size);
            }
        }

        Ok(remote_folder)
    }

    /// Recursively collect all files under a directory.
    /// Returns (absolute_path, relative_path) pairs.
    fn collect_files(
        root: &Path,
        current: &Path,
        files: &mut Vec<(PathBuf, PathBuf)>,
        total_size: &mut u64,
    ) -> Result<()> {
        let entries = std::fs::read_dir(current)
            .with_context(|| format!("Failed to read directory: {:?}", current))?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let metadata = entry.metadata()?;

            if metadata.is_dir() {
                Self::collect_files(root, &path, files, total_size)?;
            } else if metadata.is_file() {
                let relative = path
                    .strip_prefix(root)
                    .context("Failed to compute relative path")?
                    .to_path_buf();
                *total_size += metadata.len();
                files.push((path, relative));
            }
        }

        Ok(())
    }

    /// Download a remote file to a local directory.
    pub async fn download(
        &self,
        remote_path: &str,
        local_dir: &Path,
        progress_callback: Option<Box<dyn Fn(u64, u64) + Send>>,
    ) -> Result<PathBuf> {
        let file_name = Path::new(remote_path)
            .file_name()
            .and_then(|n| n.to_str())
            .context("Invalid remote file name")?;

        let local_path = local_dir.join(file_name);

        self.client
            .download_file(remote_path, &local_path, progress_callback)
            .await?;

        Ok(local_path)
    }

    /// Navigate to parent directory. Returns DEFAULT_REMOTE_PATH when at root.
    pub fn parent_path(current: &str) -> String {
        let root = crate::config::DEFAULT_REMOTE_PATH;
        if current == root || current == "/" {
            return root.to_string();
        }
        let path = Path::new(current);
        match path.parent() {
            Some(p) => {
                let s = p.to_string_lossy().to_string();
                if s.is_empty() || s == "/" {
                    root.to_string()
                } else {
                    s
                }
            }
            None => root.to_string(),
        }
    }

    /// Join a base path with a child name.
    pub fn join_path(base: &str, child: &str) -> String {
        if base == "/" {
            format!("/{}", child)
        } else if base.ends_with('/') {
            format!("{}{}", base, child)
        } else {
            format!("{}/{}", base, child)
        }
    }
}
