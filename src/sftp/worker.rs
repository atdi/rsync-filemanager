use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::sftp::client::SftpClient;
use crate::sftp::operations::SftpOperations;
use crate::sftp::types::FileEntry;

/// Commands sent from the UI to the SFTP worker.
#[derive(Debug)]
pub enum SftpCommand {
    Connect {
        host: String,
        port: u16,
        username: String,
        password: String,
        use_key: bool,
        key_path: Option<PathBuf>,
    },
    Disconnect,
    ListDir {
        path: String,
    },
    CreateDir {
        path: String,
    },
    Upload {
        local_path: PathBuf,
        remote_dir: String,
    },
    UploadFolder {
        local_dir: PathBuf,
        remote_dir: String,
    },
    Download {
        remote_path: String,
        local_dir: PathBuf,
    },
}

/// Events sent from the SFTP worker back to the UI.
#[derive(Debug, Clone)]
pub enum SftpEvent {
    Connected,
    ConnectionFailed(String),
    Disconnected,
    DirectoryListed(Result<Vec<FileEntry>, String>),
    DirCreated(Result<(), String>),
    UploadProgress(u64, u64),
    UploadCompleted(Result<String, String>),
    DownloadProgress(u64, u64),
    DownloadCompleted(Result<PathBuf, String>),
}

/// The SFTP worker actor. Runs in a dedicated tokio task and owns the SFTP client.
pub struct SftpWorker {
    command_rx: mpsc::UnboundedReceiver<SftpCommand>,
    event_tx: mpsc::UnboundedSender<SftpEvent>,
    ops: Option<SftpOperations>,
}

impl SftpWorker {
    pub fn new(
        command_rx: mpsc::UnboundedReceiver<SftpCommand>,
        event_tx: mpsc::UnboundedSender<SftpEvent>,
    ) -> Self {
        Self {
            command_rx,
            event_tx,
            ops: None,
        }
    }

    /// Run the worker loop. This should be spawned as a tokio task.
    pub async fn run(mut self) {
        while let Some(cmd) = self.command_rx.recv().await {
            match cmd {
                SftpCommand::Connect {
                    host,
                    port,
                    username,
                    password,
                    use_key,
                    key_path,
                } => {
                    let result = if use_key {
                        match key_path {
                            Some(kp) => {
                                SftpClient::connect_with_key(&host, port, &username, &kp, None)
                                    .await
                            }
                            None => Err(anyhow::anyhow!("No key path provided")),
                        }
                    } else {
                        SftpClient::connect(&host, port, &username, &password).await
                    };

                    match result {
                        Ok(client) => {
                            self.ops = Some(SftpOperations::new(client));
                            let _ = self.event_tx.send(SftpEvent::Connected);
                        }
                        Err(e) => {
                            let _ = self
                                .event_tx
                                .send(SftpEvent::ConnectionFailed(e.to_string()));
                        }
                    }
                }

                SftpCommand::Disconnect => {
                    if let Some(ops) = self.ops.take() {
                        let _ = ops.client.disconnect().await;
                    }
                    let _ = self.event_tx.send(SftpEvent::Disconnected);
                }

                SftpCommand::ListDir { path } => {
                    if let Some(ref ops) = self.ops {
                        let result =
                            ops.list_directory(&path).await.map_err(|e| e.to_string());
                        let _ = self.event_tx.send(SftpEvent::DirectoryListed(result));
                    }
                }

                SftpCommand::CreateDir { path } => {
                    if let Some(ref ops) = self.ops {
                        // Extract parent and folder name from the full path
                        let p = std::path::Path::new(&path);
                        let parent = p
                            .parent()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_else(|| {
                                crate::config::DEFAULT_REMOTE_PATH.to_string()
                            });
                        let name = p
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let result = ops
                            .create_folder(&parent, &name)
                            .await
                            .map_err(|e| e.to_string());
                        let _ = self.event_tx.send(SftpEvent::DirCreated(result));
                    }
                }

                SftpCommand::Upload {
                    local_path,
                    remote_dir,
                } => {
                    if let Some(ref ops) = self.ops {
                        let event_tx = self.event_tx.clone();
                        let progress_cb = Box::new(move |current: u64, total: u64| {
                            let _ = event_tx.send(SftpEvent::UploadProgress(current, total));
                        });

                        let result = ops
                            .upload(&local_path, &remote_dir, Some(progress_cb))
                            .await
                            .map_err(|e| e.to_string());

                        let _ = self.event_tx.send(SftpEvent::UploadCompleted(result));
                    }
                }

                SftpCommand::UploadFolder {
                    local_dir,
                    remote_dir,
                } => {
                    if let Some(ref ops) = self.ops {
                        let event_tx = self.event_tx.clone();
                        let progress_cb: Arc<dyn Fn(u64, u64) + Send + Sync> =
                            Arc::new(move |current: u64, total: u64| {
                                let _ =
                                    event_tx.send(SftpEvent::UploadProgress(current, total));
                            });

                        let result = ops
                            .upload_folder(&local_dir, &remote_dir, Some(progress_cb))
                            .await
                            .map_err(|e| e.to_string());

                        let _ = self.event_tx.send(SftpEvent::UploadCompleted(result));
                    }
                }

                SftpCommand::Download {
                    remote_path,
                    local_dir,
                } => {
                    if let Some(ref ops) = self.ops {
                        let event_tx = self.event_tx.clone();
                        let progress_cb = Box::new(move |current: u64, total: u64| {
                            let _ =
                                event_tx.send(SftpEvent::DownloadProgress(current, total));
                        });

                        let result = ops
                            .download(&remote_path, &local_dir, Some(progress_cb))
                            .await
                            .map_err(|e| e.to_string());

                        let _ = self.event_tx.send(SftpEvent::DownloadCompleted(result));
                    }
                }
            }
        }
    }
}

/// Handle to send commands to the SFTP worker.
#[derive(Clone)]
pub struct SftpHandle {
    command_tx: mpsc::UnboundedSender<SftpCommand>,
}

impl SftpHandle {
    pub fn new(command_tx: mpsc::UnboundedSender<SftpCommand>) -> Self {
        Self { command_tx }
    }

    pub fn connect(
        &self,
        host: String,
        port: u16,
        username: String,
        password: String,
        use_key: bool,
        key_path: Option<PathBuf>,
    ) {
        let _ = self.command_tx.send(SftpCommand::Connect {
            host,
            port,
            username,
            password,
            use_key,
            key_path,
        });
    }

    pub fn disconnect(&self) {
        let _ = self.command_tx.send(SftpCommand::Disconnect);
    }

    pub fn list_dir(&self, path: String) {
        let _ = self.command_tx.send(SftpCommand::ListDir { path });
    }

    pub fn create_dir(&self, path: String) {
        let _ = self.command_tx.send(SftpCommand::CreateDir { path });
    }

    pub fn upload(&self, local_path: PathBuf, remote_dir: String) {
        let _ = self.command_tx.send(SftpCommand::Upload {
            local_path,
            remote_dir,
        });
    }

    pub fn upload_folder(&self, local_dir: PathBuf, remote_dir: String) {
        let _ = self.command_tx.send(SftpCommand::UploadFolder {
            local_dir,
            remote_dir,
        });
    }

    pub fn download(&self, remote_path: String, local_dir: PathBuf) {
        let _ = self.command_tx.send(SftpCommand::Download {
            remote_path,
            local_dir,
        });
    }
}

/// Create the worker and return (handle, event_receiver, worker_task).
pub fn spawn_worker() -> (
    SftpHandle,
    mpsc::UnboundedReceiver<SftpEvent>,
    tokio::task::JoinHandle<()>,
) {
    let (command_tx, command_rx) = mpsc::unbounded_channel();
    let (event_tx, event_rx) = mpsc::unbounded_channel();

    let worker = SftpWorker::new(command_rx, event_tx);
    let handle = SftpHandle::new(command_tx);

    let task = tokio::spawn(worker.run());

    (handle, event_rx, task)
}
