use std::path::PathBuf;

use crate::sftp::types::FileEntry;

/// Messages exchanged within the iced application.
#[derive(Debug, Clone)]
pub enum Message {
    // === Connection ===
    Connect,
    Disconnect,
    ConnectionEstablished(Result<(), String>),
    ConnectionClosed,

    // === Form input (connection settings) ===
    HostChanged(String),
    PortChanged(String),
    UsernameChanged(String),
    PasswordChanged(String),
    UseKeyAuthToggled(bool),
    KeyPathChanged(String),
    BrowseKeyPath,
    KeyPathSelected(Option<PathBuf>),

    // === Navigation ===
    NavigateTo(String),
    NavigateUp,
    RefreshListing,
    DirectoryListed(Result<Vec<FileEntry>, String>),

    // === File operations ===
    UploadRequested,
    UploadPathSelected(Option<PathBuf>),
    UploadFolderRequested,
    UploadFolderPathSelected(Option<PathBuf>),
    UploadProgress(u64, u64),
    UploadCompleted(Result<String, String>),

    DownloadRequested(usize),
    DownloadProgress(usize, u64, u64),
    DownloadCompleted(usize, Result<PathBuf, String>),

    CreateFolderRequested,
    FolderNameChanged(String),
    CreateFolderConfirmed,
    CreateFolderCompleted(Result<(), String>),
    CancelCreateFolder,

    // === Settings ===
    ToggleSettings,
    DownloadDirChanged(String),
    BrowseDownloadDir,
    DownloadDirSelected(Option<PathBuf>),
    SaveSettings,
    SettingsSaved(Result<(), String>),

    // === UI state ===
    SelectEntry(usize),
    ClearStatus,
}
