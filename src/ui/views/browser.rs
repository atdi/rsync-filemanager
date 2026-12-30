use iced::widget::{button, column, container, row, text, text_input, Space};
use iced::{Element, Length};

use crate::sftp::types::FileEntry;
use crate::ui::components::{file_list, toolbar};
use crate::ui::message::Message;
use crate::ui::styles;

/// Render the main file browser view.
pub fn browser_view<'a>(
    current_path: &'a str,
    entries: &'a [FileEntry],
    selected_index: Option<usize>,
    loading: bool,
    error: Option<&'a str>,
    transferring: bool,
    transfer_progress: Option<(u64, u64)>,
    status_message: Option<&'a str>,
    show_create_folder: bool,
    new_folder_name: &'a str,
) -> Element<'a, Message> {
    let selected_entry = selected_index.and_then(|i| entries.get(i));
    let selected_is_dir = selected_entry.map(|e| e.is_dir()).unwrap_or(false);
    let has_selection = selected_entry.is_some();

    let toolbar_el =
        toolbar::toolbar(current_path, true, has_selection, selected_is_dir, transferring);

    // Create folder dialog
    let create_folder_dialog: Element<'a, Message> = if show_create_folder {
        container(
            column![
                text("Create New Folder").size(18),
                Space::new().height(Length::Fixed(12.0)),
                text_input("Folder name", new_folder_name)
                    .on_input(Message::FolderNameChanged)
                    .on_submit(Message::CreateFolderConfirmed)
                    .padding(8),
                Space::new().height(Length::Fixed(12.0)),
                row![
                    button("Cancel").on_press(Message::CancelCreateFolder),
                    Space::new().width(Length::Fill),
                    button("Create").on_press_maybe(if new_folder_name.trim().is_empty() {
                        None
                    } else {
                        Some(Message::CreateFolderConfirmed)
                    }),
                ]
                .spacing(8),
            ]
            .spacing(4)
            .padding(24)
            .max_width(400),
        )
        .style(|_theme| container::Style {
            background: Some(iced::Color::from_rgba(0.18, 0.18, 0.22, 1.0).into()),
            border: iced::Border {
                width: 1.0,
                radius: 8.0.into(),
                color: iced::Color::from_rgba(0.35, 0.35, 0.40, 1.0),
            },
            ..Default::default()
        })
        .padding(16)
        .into()
    } else {
        Space::new().height(Length::Shrink).into()
    };

    // File list area
    let file_list_area: Element<'a, Message> = if loading {
        container(text("Loading...").size(16))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    } else {
        column![
            file_list::file_list_header(),
            file_list::file_list(entries, selected_index),
        ]
        .spacing(0)
        .into()
    };

    // Error banner
    let error_banner: Element<'a, Message> = match error {
        Some(e) => container(
            row![
                text(e).color(iced::Color::from_rgba(1.0, 0.3, 0.3, 1.0)),
                Space::new().width(Length::Fill),
                button("Dismiss").on_press(Message::ClearStatus),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        )
        .padding([8, 16])
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(iced::Color::from_rgba(0.4, 0.1, 0.1, 0.5).into()),
            ..Default::default()
        })
        .into(),
        None => Space::new().height(Length::Shrink).into(),
    };

    // Status bar
    let status_text = if let Some((current, total)) = transfer_progress {
        let pct = if total > 0 {
            (current as f64 / total as f64 * 100.0) as u32
        } else {
            0
        };
        format!(
            "Transferring: {}/{} ({}%)",
            crate::utils::format::format_size(current),
            crate::utils::format::format_size(total),
            pct
        )
    } else if let Some(msg) = status_message {
        msg.to_string()
    } else {
        format!("{} items", entries.len())
    };

    let status_bar = container(
        row![
            text(status_text).size(12),
            Space::new().width(Length::Fill),
            text(if transferring { "Busy" } else { "Ready" })
                .size(12)
                .color(if transferring {
                    iced::Color::from_rgba(0.3, 0.6, 1.0, 1.0)
                } else {
                    iced::Color::from_rgba(0.3, 0.8, 0.3, 1.0)
                }),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .padding([4, 16]),
    )
    .width(Length::Fill)
    .style(styles::status_bar_style);

    let main_content = column![
        toolbar_el,
        error_banner,
        create_folder_dialog,
        file_list_area,
        status_bar,
    ]
    .spacing(0);

    container(main_content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
