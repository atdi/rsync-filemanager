use iced::widget::{button, container, row, text, Space};
use iced::{Element, Length};

use crate::ui::message::Message;
use crate::ui::styles;

/// Render the main toolbar with action buttons.
pub fn toolbar<'a>(
    current_path: &'a str,
    connected: bool,
    has_selection: bool,
    selected_is_dir: bool,
    transferring: bool,
) -> Element<'a, Message> {
    let nav_up = button(text("Up").size(14))
        .on_press_maybe(
            if connected && current_path != crate::config::DEFAULT_REMOTE_PATH {
                Some(Message::NavigateUp)
            } else {
                None
            },
        )
        .padding([6, 12]);

    let refresh = button(text("Refresh").size(14))
        .on_press_maybe(if connected && !transferring {
            Some(Message::RefreshListing)
        } else {
            None
        })
        .padding([6, 12]);

    let new_folder = button(text("+ Folder").size(14))
        .on_press_maybe(if connected && !transferring {
            Some(Message::CreateFolderRequested)
        } else {
            None
        })
        .padding([6, 12]);

    let upload = button(text("Upload").size(14))
        .on_press_maybe(if connected && !transferring {
            Some(Message::UploadRequested)
        } else {
            None
        })
        .padding([6, 12]);

    let upload_folder = button(text("Upload Folder").size(14))
        .on_press_maybe(if connected && !transferring {
            Some(Message::UploadFolderRequested)
        } else {
            None
        })
        .padding([6, 12]);

    let download = button(text("Download").size(14))
        .on_press_maybe(
            if connected && has_selection && !selected_is_dir && !transferring {
                Some(Message::DownloadRequested(0))
            } else {
                None
            },
        )
        .padding([6, 12]);

    let path_text = text(current_path).size(13);

    let disconnect = button(text("Disconnect").size(14))
        .on_press_maybe(if connected { Some(Message::Disconnect) } else { None })
        .padding([6, 12]);

    let settings_btn = button(text("Settings").size(14))
        .on_press(Message::ToggleSettings)
        .padding([6, 12]);

    let left_group = row![nav_up, refresh, new_folder, upload, upload_folder, download]
        .spacing(8)
        .align_y(iced::Alignment::Center);

    let right_group = row![settings_btn, disconnect]
        .spacing(8)
        .align_y(iced::Alignment::Center);

    let content = row![
        left_group,
        Space::new().width(Length::Fixed(16.0)),
        path_text,
        Space::new().width(Length::Fill),
        right_group,
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .padding([8, 16]);

    container(content)
        .width(Length::Fill)
        .style(styles::toolbar_style)
        .into()
}
