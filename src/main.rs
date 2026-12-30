mod app;
mod config;
mod sftp;
mod ui;
mod utils;

use app::RsyncFileManager;

fn main() -> iced::Result {
    env_logger::init();

    iced::application(RsyncFileManager::new, RsyncFileManager::update, RsyncFileManager::view)
        .subscription(RsyncFileManager::subscription)
        .theme(RsyncFileManager::theme)
        .title(RsyncFileManager::title)
        .window_size((1024, 768))
        .run()
}
