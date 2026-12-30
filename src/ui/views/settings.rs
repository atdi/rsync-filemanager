use iced::widget::{button, column, container, row, text, text_input, Space};
use iced::{Element, Length};

use crate::config::AppSettings;
use crate::ui::message::Message;

/// Render the settings view.
pub fn settings_view<'a>(
    settings: &'a AppSettings,
    download_dir_input: &'a str,
    saved: bool,
) -> Element<'a, Message> {
    let title = text("Settings").size(24);

    let download_dir_section = column![
        text("Download Directory").size(16),
        text("Local folder where downloaded files are saved.").size(13),
        Space::new().height(Length::Fixed(8.0)),
        row![
            text_input("Download directory", download_dir_input)
                .on_input(Message::DownloadDirChanged)
                .padding(8),
            button("Browse").on_press(Message::BrowseDownloadDir),
        ]
        .spacing(8),
    ]
    .spacing(4);

    let connection_section = column![
        text("Connection").size(16),
        text("Storage box connection details.").size(13),
        Space::new().height(Length::Fixed(8.0)),
        row![
            text("Host:").size(14).width(Length::Fixed(100.0)),
            text(&settings.connection.host).size(14),
        ],
        row![
            text("Port:").size(14).width(Length::Fixed(100.0)),
            text(settings.connection.port.to_string()).size(14),
        ],
        row![
            text("Username:").size(14).width(Length::Fixed(100.0)),
            text(&settings.connection.username).size(14),
        ],
        row![
            text("Auth:").size(14).width(Length::Fixed(100.0)),
            text(if settings.connection.use_key_auth {
                "Private Key"
            } else {
                "Password"
            })
            .size(14),
        ],
    ]
    .spacing(6);

    let saved_indicator: Element<'a, Message> = if saved {
        text("Settings saved.")
            .size(13)
            .color(iced::Color::from_rgba(0.3, 0.8, 0.3, 1.0))
            .into()
    } else {
        Space::new().height(Length::Shrink).into()
    };

    let save_button = button(text("Save Settings").size(14))
        .on_press(Message::SaveSettings)
        .padding([8, 24]);

    let back_button = button(text("Back to Browser").size(14))
        .on_press(Message::ToggleSettings)
        .padding([8, 24]);

    let content = column![
        title,
        Space::new().height(Length::Fixed(24.0)),
        download_dir_section,
        Space::new().height(Length::Fixed(24.0)),
        connection_section,
        Space::new().height(Length::Fixed(24.0)),
        saved_indicator,
        Space::new().height(Length::Fixed(8.0)),
        row![
            back_button,
            Space::new().width(Length::Fill),
            save_button
        ]
        .spacing(8),
    ]
    .spacing(4)
    .padding(32)
    .max_width(600);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .into()
}
