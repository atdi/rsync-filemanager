use iced::widget::{button, container, row, text, Column};
use iced::{Element, Length};

use crate::sftp::types::{FileEntry, FileType};
use crate::ui::message::Message;
use crate::ui::styles;
use crate::utils::format::{format_size, format_timestamp};

/// Render a single file/directory row.
pub fn file_row<'a>(entry: &'a FileEntry, selected: bool) -> Element<'a, Message> {
    let icon = match entry.file_type {
        FileType::Directory => "\u{1F4C1}",
        FileType::File => "\u{1F4C4}",
        FileType::Symlink => "\u{1F517}",
        FileType::Unknown => "\u{2753}",
    };

    let name_text = text(&entry.name).size(14).width(Length::FillPortion(3));

    let size_text = text(if entry.is_dir() {
        "--".to_string()
    } else {
        format_size(entry.size)
    })
    .size(13)
    .width(Length::FillPortion(1));

    let modified_text = text(format_timestamp(entry.modified))
        .size(13)
        .width(Length::FillPortion(2));

    let row_content = row![
        text(icon).size(16).width(Length::Fixed(30.0)),
        name_text,
        size_text,
        modified_text,
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    let style_fn = if selected {
        styles::file_row_selected_style
    } else {
        styles::file_row_style
    };

    container(row_content)
        .width(Length::Fill)
        .padding([8, 12])
        .style(style_fn)
        .into()
}

/// Render the file list header.
pub fn file_list_header<'a>() -> Element<'a, Message> {
    let header = row![
        text("").width(Length::Fixed(30.0)),
        text("Name").size(12).width(Length::FillPortion(3)),
        text("Size").size(12).width(Length::FillPortion(1)),
        text("Modified").size(12).width(Length::FillPortion(2)),
    ]
    .spacing(8)
    .padding([4, 12]);

    container(header)
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(iced::Color::from_rgba(0.12, 0.12, 0.14, 1.0).into()),
            ..Default::default()
        })
        .into()
}

/// Render the full file list.
pub fn file_list<'a>(
    entries: &'a [FileEntry],
    selected_index: Option<usize>,
) -> Element<'a, Message> {
    let mut column = Column::new().spacing(2).padding([0, 8]);

    for (index, entry) in entries.iter().enumerate() {
        let is_selected = selected_index == Some(index);
        let row_el = file_row(entry, is_selected);

        let clickable = button(row_el)
            .on_press(Message::SelectEntry(index))
            .padding(0)
            .style(|_theme, _status| button::Style {
                background: None,
                text_color: iced::Color::WHITE,
                border: iced::Border {
                    radius: 4.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });

        column = column.push(clickable);
    }

    if entries.is_empty() {
        column = column.push(
            container(text("This folder is empty").size(14))
                .padding(32)
                .width(Length::Fill)
                .center_x(Length::Fill),
        );
    }

    iced::widget::scrollable(column)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
