use iced::widget::container;
use iced::{Border, Color, Theme};

/// Custom container style for the toolbar.
pub fn toolbar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.15, 0.15, 0.18, 1.0).into()),
        border: Border::default(),
        ..Default::default()
    }
}

/// Custom container style for the status bar.
pub fn status_bar_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.10, 0.10, 0.12, 1.0).into()),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: Color::from_rgba(0.25, 0.25, 0.28, 1.0),
        },
        ..Default::default()
    }
}

/// Custom container style for file list rows.
pub fn file_row_style(_theme: &Theme) -> container::Style {
    container::Style {
        border: Border {
            width: 0.0,
            radius: 4.0.into(),
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    }
}

/// Custom container style for selected file list rows.
pub fn file_row_selected_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.20, 0.40, 0.60, 0.4).into()),
        border: Border {
            width: 0.0,
            radius: 4.0.into(),
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    }
}
