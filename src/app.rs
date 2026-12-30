use iced::widget::container;
use iced::{Element, Length, Subscription, Task};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};

use crate::config::{AppSettings, ConnectionSettings};
use crate::sftp::types::FileEntry;
use crate::sftp::worker::{spawn_worker, SftpEvent, SftpHandle};
use crate::ui::message::Message;
use crate::ui::views::{browser, connection, settings};

/// Current view state of the application.
#[derive(Debug, Clone, PartialEq)]
pub enum AppView {
    Connection,
    Browser,
    Settings,
}

/// Transfer state for tracking upload/download progress.
#[derive(Debug, Clone)]
pub struct TransferState {
    pub current: u64,
    pub total: u64,
    #[allow(dead_code)]
    pub is_upload: bool,
}

/// Main application state.
pub struct RsyncFileManager {
    view: AppView,
    settings: AppSettings,

    // SFTP worker handle and event channel
    sftp_handle: SftpHandle,
    event_rx: Arc<Mutex<mpsc::UnboundedReceiver<SftpEvent>>>,

    // Connection form state
    host_input: String,
    port_input: String,
    username_input: String,
    password_input: String,
    use_key_auth: bool,
    key_path_input: String,

    // Connection state
    connected: bool,
    connecting: bool,
    connection_error: Option<String>,

    // Browser state
    current_path: String,
    entries: Vec<FileEntry>,
    selected_index: Option<usize>,
    loading: bool,
    browser_error: Option<String>,

    // Transfer state
    transferring: bool,
    transfer_state: Option<TransferState>,
    status_message: Option<String>,

    // Create folder dialog
    show_create_folder: bool,
    new_folder_name: String,

    // Settings view state
    download_dir_input: String,
    settings_saved: bool,
}

impl RsyncFileManager {
    pub fn new() -> (Self, Task<Message>) {
        let settings = AppSettings::load().unwrap_or_default();
        let (sftp_handle, event_rx, _worker_task) = spawn_worker();

        let app = Self {
            view: AppView::Connection,
            host_input: settings.connection.host.clone(),
            port_input: settings.connection.port.to_string(),
            username_input: settings.connection.username.clone(),
            password_input: settings.connection.password.clone(),
            use_key_auth: settings.connection.use_key_auth,
            key_path_input: settings
                .connection
                .key_path
                .clone()
                .unwrap_or_default(),
            download_dir_input: settings.download_dir.to_string_lossy().to_string(),
            settings,
            sftp_handle,
            event_rx: Arc::new(Mutex::new(event_rx)),
            connected: false,
            connecting: false,
            connection_error: None,
            current_path: crate::config::DEFAULT_REMOTE_PATH.to_string(),
            entries: Vec::new(),
            selected_index: None,
            loading: false,
            browser_error: None,
            transferring: false,
            transfer_state: None,
            status_message: None,
            show_create_folder: false,
            new_folder_name: String::new(),
            settings_saved: false,
        };

        (app, Task::none())
    }

    pub fn title(&self) -> String {
        match self.view {
            AppView::Connection => "Hetzner Storage Box - Connect".to_string(),
            AppView::Browser => format!("Hetzner Storage Box - {}", self.current_path),
            AppView::Settings => "Hetzner Storage Box - Settings".to_string(),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // === Connection form input ===
            Message::HostChanged(v) => {
                self.host_input = v;
                Task::none()
            }
            Message::PortChanged(v) => {
                self.port_input = v;
                Task::none()
            }
            Message::UsernameChanged(v) => {
                self.username_input = v;
                Task::none()
            }
            Message::PasswordChanged(v) => {
                self.password_input = v;
                Task::none()
            }
            Message::UseKeyAuthToggled(v) => {
                self.use_key_auth = v;
                Task::none()
            }
            Message::KeyPathChanged(v) => {
                self.key_path_input = v;
                Task::none()
            }
            Message::BrowseKeyPath => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Select Private Key")
                        .pick_file()
                        .await
                        .map(|h| h.path().to_path_buf())
                },
                Message::KeyPathSelected,
            ),
            Message::KeyPathSelected(path) => {
                if let Some(p) = path {
                    self.key_path_input = p.to_string_lossy().to_string();
                }
                Task::none()
            }

            // === Connection ===
            Message::Connect => {
                let port = self.port_input.parse::<u16>().unwrap_or(22);
                let host = self.host_input.clone();
                let username = self.username_input.clone();
                let password = self.password_input.clone();
                let use_key = self.use_key_auth;
                let key_path = if self.key_path_input.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(&self.key_path_input))
                };

                self.connecting = true;
                self.connection_error = None;

                self.settings.connection = ConnectionSettings {
                    host: host.clone(),
                    port,
                    username: username.clone(),
                    password: password.clone(),
                    use_key_auth: use_key,
                    key_path: key_path
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string()),
                };
                let _ = self.settings.save();

                self.sftp_handle
                    .connect(host, port, username, password, use_key, key_path);
                Task::none()
            }

            Message::ConnectionEstablished(result) => {
                self.connecting = false;
                match result {
                    Ok(()) => {
                        self.connected = true;
                        self.view = AppView::Browser;
                        self.connection_error = None;
                        self.sftp_handle.list_dir(self.current_path.clone());
                        self.loading = true;
                    }
                    Err(e) => {
                        self.connected = false;
                        self.connection_error = Some(e);
                    }
                }
                Task::none()
            }

            Message::Disconnect => {
                self.sftp_handle.disconnect();
                self.connected = false;
                self.view = AppView::Connection;
                self.entries.clear();
                self.selected_index = None;
                Task::none()
            }

            Message::ConnectionClosed => {
                self.connected = false;
                self.view = AppView::Connection;
                self.connection_error = Some("Connection closed".to_string());
                Task::none()
            }

            // === Navigation ===
            Message::NavigateTo(path) => {
                self.current_path = path;
                self.selected_index = None;
                self.settings.last_remote_path = self.current_path.clone();
                let _ = self.settings.save();
                self.sftp_handle.list_dir(self.current_path.clone());
                self.loading = true;
                Task::none()
            }

            Message::NavigateUp => {
                let parent = crate::sftp::operations::SftpOperations::parent_path(
                    &self.current_path,
                );
                Task::done(Message::NavigateTo(parent))
            }

            Message::RefreshListing => {
                if self.connected {
                    self.sftp_handle.list_dir(self.current_path.clone());
                    self.loading = true;
                    self.browser_error = None;
                }
                Task::none()
            }

            Message::DirectoryListed(result) => {
                self.loading = false;
                match result {
                    Ok(entries) => {
                        self.entries = entries;
                        self.selected_index = None;
                        self.browser_error = None;
                    }
                    Err(e) => {
                        self.browser_error = Some(e);
                    }
                }
                Task::none()
            }

            // === File selection ===
            Message::SelectEntry(index) => {
                if self.selected_index == Some(index) {
                    if let Some(entry) = self.entries.get(index) {
                        if entry.is_dir() {
                            let new_path =
                                crate::sftp::operations::SftpOperations::join_path(
                                    &self.current_path,
                                    &entry.name,
                                );
                            return Task::done(Message::NavigateTo(new_path));
                        }
                    }
                    self.selected_index = None;
                } else {
                    self.selected_index = Some(index);
                }
                Task::none()
            }

            // === Upload ===
            Message::UploadRequested => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Select File to Upload")
                        .pick_file()
                        .await
                        .map(|h| h.path().to_path_buf())
                },
                Message::UploadPathSelected,
            ),

            Message::UploadPathSelected(path) => {
                if let Some(p) = path {
                    self.transferring = true;
                    self.status_message = Some(format!(
                        "Uploading {}...",
                        p.file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default()
                    ));
                    self.sftp_handle.upload(p, self.current_path.clone());
                }
                Task::none()
            }

            Message::UploadFolderRequested => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Select Folder to Upload")
                        .pick_folder()
                        .await
                        .map(|h| h.path().to_path_buf())
                },
                Message::UploadFolderPathSelected,
            ),

            Message::UploadFolderPathSelected(path) => {
                if let Some(p) = path {
                    self.transferring = true;
                    self.status_message = Some(format!(
                        "Uploading folder {}...",
                        p.file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default()
                    ));
                    self.sftp_handle
                        .upload_folder(p, self.current_path.clone());
                }
                Task::none()
            }

            Message::UploadProgress(current, total) => {
                self.transfer_state = Some(TransferState {
                    current,
                    total,
                    is_upload: true,
                });
                Task::none()
            }

            Message::UploadCompleted(result) => {
                self.transferring = false;
                self.transfer_state = None;
                match result {
                    Ok(path) => {
                        self.status_message = Some(format!("Uploaded: {}", path));
                        Task::done(Message::RefreshListing)
                    }
                    Err(e) => {
                        self.browser_error = Some(e);
                        Task::none()
                    }
                }
            }

            // === Download ===
            Message::DownloadRequested(_index) => {
                if let Some(idx) = self.selected_index {
                    if let Some(entry) = self.entries.get(idx) {
                        if entry.is_file() {
                            self.transferring = true;
                            self.status_message =
                                Some(format!("Downloading {}...", entry.name));
                            let remote_path = entry.path.to_string_lossy().to_string();
                            self.sftp_handle
                                .download(remote_path, self.settings.download_dir.clone());
                        }
                    }
                }
                Task::none()
            }

            Message::DownloadProgress(_index, current, total) => {
                self.transfer_state = Some(TransferState {
                    current,
                    total,
                    is_upload: false,
                });
                Task::none()
            }

            Message::DownloadCompleted(_index, result) => {
                self.transferring = false;
                self.transfer_state = None;
                match result {
                    Ok(path) => {
                        self.status_message =
                            Some(format!("Downloaded to: {}", path.display()));
                    }
                    Err(e) => {
                        self.browser_error = Some(e);
                    }
                }
                Task::none()
            }

            // === Create folder ===
            Message::CreateFolderRequested => {
                self.show_create_folder = true;
                self.new_folder_name.clear();
                Task::none()
            }

            Message::FolderNameChanged(v) => {
                self.new_folder_name = v;
                Task::none()
            }

            Message::CreateFolderConfirmed => {
                let name = self.new_folder_name.trim().to_string();
                if name.is_empty() {
                    return Task::none();
                }
                self.show_create_folder = false;
                self.status_message = Some(format!("Creating folder: {}", name));
                let full_path = crate::sftp::operations::SftpOperations::join_path(
                    &self.current_path,
                    &name,
                );
                self.sftp_handle.create_dir(full_path);
                Task::none()
            }

            Message::CreateFolderCompleted(result) => match result {
                Ok(()) => {
                    self.status_message = Some("Folder created".to_string());
                    Task::done(Message::RefreshListing)
                }
                Err(e) => {
                    self.browser_error = Some(e);
                    Task::none()
                }
            },

            Message::CancelCreateFolder => {
                self.show_create_folder = false;
                self.new_folder_name.clear();
                Task::none()
            }

            // === Settings ===
            Message::ToggleSettings => {
                self.view = match self.view {
                    AppView::Settings => {
                        if self.connected {
                            AppView::Browser
                        } else {
                            AppView::Connection
                        }
                    }
                    _ => {
                        self.download_dir_input =
                            self.settings.download_dir.to_string_lossy().to_string();
                        self.settings_saved = false;
                        AppView::Settings
                    }
                };
                Task::none()
            }

            Message::DownloadDirChanged(v) => {
                self.download_dir_input = v;
                Task::none()
            }

            Message::BrowseDownloadDir => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Select Download Directory")
                        .pick_folder()
                        .await
                        .map(|h| h.path().to_path_buf())
                },
                Message::DownloadDirSelected,
            ),

            Message::DownloadDirSelected(path) => {
                if let Some(p) = path {
                    self.download_dir_input = p.to_string_lossy().to_string();
                }
                Task::none()
            }

            Message::SaveSettings => {
                self.settings.download_dir = PathBuf::from(&self.download_dir_input);
                let settings = self.settings.clone();
                Task::perform(
                    async move { settings.save().map_err(|e| e.to_string()) },
                    Message::SettingsSaved,
                )
            }

            Message::SettingsSaved(result) => {
                match result {
                    Ok(()) => {
                        self.settings_saved = true;
                    }
                    Err(e) => {
                        self.browser_error = Some(e);
                    }
                }
                Task::none()
            }

            // === UI state ===
            Message::ClearStatus => {
                self.browser_error = None;
                self.status_message = None;
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let content = match self.view {
            AppView::Connection => {
                let is_valid = !self.host_input.is_empty()
                    && !self.username_input.is_empty()
                    && if self.use_key_auth {
                        !self.key_path_input.is_empty()
                    } else {
                        !self.password_input.is_empty()
                    };
                connection::connection_view(
                    &self.host_input,
                    &self.port_input,
                    &self.username_input,
                    &self.password_input,
                    self.use_key_auth,
                    &self.key_path_input,
                    self.connecting,
                    self.connection_error.as_deref(),
                    is_valid,
                )
            }
            AppView::Browser => browser::browser_view(
                &self.current_path,
                &self.entries,
                self.selected_index,
                self.loading,
                self.browser_error.as_deref(),
                self.transferring,
                self.transfer_state
                    .as_ref()
                    .map(|t| (t.current, t.total)),
                self.status_message.as_deref(),
                self.show_create_folder,
                &self.new_folder_name,
            ),
            AppView::Settings => settings::settings_view(
                &self.settings,
                &self.download_dir_input,
                self.settings_saved,
            ),
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Subscription that streams SFTP worker events as UI messages.
    pub fn subscription(&self) -> Subscription<Message> {
        /// Wrapper to make the event receiver hashable for `Subscription::run_with`.
        struct SftpEventRx(Arc<Mutex<mpsc::UnboundedReceiver<SftpEvent>>>);

        impl std::hash::Hash for SftpEventRx {
            fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                Arc::as_ptr(&self.0).hash(state);
            }
        }

        let data = SftpEventRx(Arc::clone(&self.event_rx));

        Subscription::run_with(data, |data| {
            let event_rx = Arc::clone(&data.0);
            futures_util::stream::unfold(event_rx, |event_rx| async move {
                let event = {
                    let mut rx = event_rx.lock().await;
                    rx.recv().await
                };
                match event {
                    Some(e) => Some((map_sftp_event(e), event_rx)),
                    None => None,
                }
            })
        })
    }

    pub fn theme(&self) -> iced::Theme {
        iced::Theme::Dark
    }
}

/// Map SFTP worker events to UI messages.
pub fn map_sftp_event(event: SftpEvent) -> Message {
    match event {
        SftpEvent::Connected => Message::ConnectionEstablished(Ok(())),
        SftpEvent::ConnectionFailed(e) => Message::ConnectionEstablished(Err(e)),
        SftpEvent::Disconnected => Message::ConnectionClosed,
        SftpEvent::DirectoryListed(result) => Message::DirectoryListed(result),
        SftpEvent::DirCreated(result) => Message::CreateFolderCompleted(result),
        SftpEvent::UploadProgress(current, total) => {
            Message::UploadProgress(current, total)
        }
        SftpEvent::UploadCompleted(result) => Message::UploadCompleted(result),
        SftpEvent::DownloadProgress(current, total) => {
            Message::DownloadProgress(0, current, total)
        }
        SftpEvent::DownloadCompleted(result) => Message::DownloadCompleted(0, result),
    }
}
