use anyhow::{anyhow, Context, Result};
use russh::client::Handler;
use russh::keys::key;
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::sftp::types::{FileEntry, FileType};

/// SSH client handler that accepts all host keys.
/// In production, you should verify against known hosts.
struct HetznerClientHandler;

#[async_trait::async_trait]
impl Handler for HetznerClientHandler {
    type Error = anyhow::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &key::PublicKey,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

/// SFTP client for Hetzner Storage Box.
/// Manages the SSH connection and SFTP session lifecycle.
pub struct SftpClient {
    session: russh::client::Handle<HetznerClientHandler>,
    sftp: SftpSession,
}

impl SftpClient {
    /// Connect to a Hetzner Storage Box via SSH/SFTP using password auth.
    pub async fn connect(
        host: &str,
        port: u16,
        username: &str,
        password: &str,
    ) -> Result<Self> {
        let config = Arc::new(russh::client::Config::default());
        let handler = HetznerClientHandler;

        let mut session = russh::client::connect(config, (host, port), handler)
            .await
            .context("Failed to establish SSH connection")?;

        let authenticated = session
            .authenticate_password(username, password)
            .await
            .context("Authentication request failed")?;

        if !authenticated {
            return Err(anyhow!("Authentication failed: invalid credentials"));
        }

        let channel = session
            .channel_open_session()
            .await
            .context("Failed to open session channel")?;

        channel
            .request_subsystem(true, "sftp")
            .await
            .context("Failed to request SFTP subsystem")?;

        let sftp = SftpSession::new(channel.into_stream())
            .await
            .context("Failed to initialize SFTP session")?;

        Ok(Self { session, sftp })
    }

    /// Connect using a private key file for authentication.
    pub async fn connect_with_key(
        host: &str,
        port: u16,
        username: &str,
        key_path: &std::path::Path,
        passphrase: Option<&str>,
    ) -> Result<Self> {
        let config = Arc::new(russh::client::Config::default());

        let key_data = std::fs::read_to_string(key_path)
            .with_context(|| format!("Failed to read key file: {:?}", key_path))?;

        let key = russh::keys::decode_secret_key(&key_data, passphrase)
            .context("Failed to decode private key")?;

        let handler = HetznerClientHandler;
        let mut session = russh::client::connect(config, (host, port), handler)
            .await
            .context("Failed to establish SSH connection")?;

        let authenticated = session
            .authenticate_publickey(username, Arc::new(key))
            .await
            .context("Public key authentication failed")?;

        if !authenticated {
            return Err(anyhow!("Authentication failed: key rejected"));
        }

        let channel = session
            .channel_open_session()
            .await
            .context("Failed to open session channel")?;

        channel
            .request_subsystem(true, "sftp")
            .await
            .context("Failed to request SFTP subsystem")?;

        let sftp = SftpSession::new(channel.into_stream())
            .await
            .context("Failed to initialize SFTP session")?;

        Ok(Self { session, sftp })
    }

    /// List entries in a remote directory.
    pub async fn list_dir(&self, path: &str) -> Result<Vec<FileEntry>> {
        let read_dir = self
            .sftp
            .read_dir(path)
            .await
            .with_context(|| format!("Failed to read directory: {}", path))?;

        let mut entries = Vec::new();

        for entry in read_dir {
            let file_name = entry.file_name();
            let metadata = entry.metadata();
            let file_type = metadata.file_type();

            let entry_type = if file_type.is_dir() {
                FileType::Directory
            } else if file_type.is_file() {
                FileType::File
            } else if file_type.is_symlink() {
                FileType::Symlink
            } else {
                FileType::Unknown
            };

            let full_path = if path == "/" {
                format!("/{}", file_name)
            } else if path.ends_with('/') {
                format!("{}{}", path, file_name)
            } else {
                format!("{}/{}", path, file_name)
            };

            let modified = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64);

            entries.push(FileEntry {
                name: file_name,
                path: std::path::PathBuf::from(full_path),
                file_type: entry_type,
                size: metadata.size.unwrap_or(0),
                modified,
                permissions: metadata.permissions,
            });
        }

        entries.sort_by(|a, b| match (&a.file_type, &b.file_type) {
            (FileType::Directory, FileType::Directory) => a.name.cmp(&b.name),
            (FileType::Directory, _) => std::cmp::Ordering::Less,
            (_, FileType::Directory) => std::cmp::Ordering::Greater,
            _ => a.name.cmp(&b.name),
        });

        Ok(entries)
    }

    /// Create a directory and all missing parent directories, like `mkdir -p`.
    /// Succeeds silently if the directory already exists.
    pub async fn create_dir_all(&self, path: &str) -> Result<()> {
        // If the directory already exists, we're done
        if let Ok(metadata) = self.sftp.metadata(path).await {
            if metadata.is_dir() {
                return Ok(());
            }
            // A file exists at this path — that's an error
            return Err(anyhow!("A file already exists at path: {}", path));
        }

        // Recursively ensure parent exists first
        if let Some(parent) = std::path::Path::new(path).parent() {
            let parent_str = parent.to_string_lossy();
            if !parent_str.is_empty() && parent_str != path && parent_str != "/" {
                Box::pin(self.create_dir_all(&parent_str)).await?;
            }
        }

        // Now create the directory; ignore "already exists" errors (race condition)
        match self.sftp.create_dir(path).await {
            Ok(()) => Ok(()),
            Err(e) => {
                // Check if it exists now (might have been created concurrently)
                if let Ok(metadata) = self.sftp.metadata(path).await {
                    if metadata.is_dir() {
                        return Ok(());
                    }
                }
                Err(e).with_context(|| format!("Failed to create directory: {}", path))
            }
        }
    }

    /// Upload a local file to the remote storage.
    pub async fn upload_file(
        &self,
        local_path: &std::path::Path,
        remote_path: &str,
        progress_callback: Option<Box<dyn Fn(u64, u64) + Send>>,
    ) -> Result<()> {
        let mut local_file = tokio::fs::File::open(local_path)
            .await
            .with_context(|| format!("Failed to open local file: {:?}", local_path))?;

        let total_size = local_file.metadata().await.map(|m| m.len()).unwrap_or(0);

        let mut remote_file = self
            .sftp
            .open_with_flags(
                remote_path,
                OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
            )
            .await
            .with_context(|| {
                format!("Failed to open remote file for writing: {}", remote_path)
            })?;

        let mut buffer = vec![0u8; 65536];
        let mut uploaded: u64 = 0;

        loop {
            let n = local_file
                .read(&mut buffer)
                .await
                .context("Failed to read from local file")?;

            if n == 0 {
                break;
            }

            remote_file
                .write_all(&buffer[..n])
                .await
                .context("Failed to write to remote file")?;

            uploaded += n as u64;

            if let Some(ref cb) = progress_callback {
                cb(uploaded, total_size);
            }
        }

        remote_file
            .flush()
            .await
            .context("Failed to flush remote file")?;
        remote_file
            .shutdown()
            .await
            .context("Failed to close remote file")?;

        Ok(())
    }

    /// Download a remote file to a local path.
    pub async fn download_file(
        &self,
        remote_path: &str,
        local_path: &std::path::Path,
        progress_callback: Option<Box<dyn Fn(u64, u64) + Send>>,
    ) -> Result<()> {
        let mut remote_file = self
            .sftp
            .open(remote_path)
            .await
            .with_context(|| format!("Failed to open remote file: {}", remote_path))?;

        let total_size = self
            .sftp
            .metadata(remote_path)
            .await
            .ok()
            .and_then(|m| m.size)
            .unwrap_or(0);

        if let Some(parent) = local_path.parent() {
            tokio::fs::create_dir_all(parent).await.with_context(|| {
                format!("Failed to create local directory: {:?}", parent)
            })?;
        }

        let mut local_file = tokio::fs::File::create(local_path)
            .await
            .with_context(|| format!("Failed to create local file: {:?}", local_path))?;

        let mut buffer = vec![0u8; 65536];
        let mut downloaded: u64 = 0;

        loop {
            let n = remote_file
                .read(&mut buffer)
                .await
                .context("Failed to read from remote file")?;

            if n == 0 {
                break;
            }

            local_file
                .write_all(&buffer[..n])
                .await
                .context("Failed to write to local file")?;

            downloaded += n as u64;

            if let Some(ref cb) = progress_callback {
                cb(downloaded, total_size);
            }
        }

        local_file
            .flush()
            .await
            .context("Failed to flush local file")?;

        Ok(())
    }

    /// Disconnect from the server.
    pub async fn disconnect(self) -> Result<()> {
        self.session
            .disconnect(russh::Disconnect::ByApplication, "", "")
            .await
            .context("Failed to disconnect")
    }
}
