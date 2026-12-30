use iced::widget::{button, checkbox, column, container, row, text, text_input, Space};
use iced::{Element, Length};

use crate::ui::message::Message;

/// Render the connection form view.
/// Takes individual field references to avoid lifetime issues.
pub fn connection_view<'a>(
    host: &'a str,
    port: &'a str,
    username: &'a str,
    password: &'a str,
    use_key_auth: bool,
    key_path: &'a str,
    connecting: bool,
    error: Option<&'a str>,
    is_valid: bool,
) -> Element<'a, Message> {
    let title = text("Connect to Hetzner Storage Box").size(24);

    let host_input = column![
        text("Host").size(14),
        text_input("e.g., u12345.your-storagebox.de", host)
            .on_input(Message::HostChanged)
            .padding(8),
    ]
    .spacing(4);

    let port_input = column![
        text("Port").size(14),
        text_input("22", port)
            .on_input(Message::PortChanged)
            .padding(8),
    ]
    .spacing(4);

    let username_input = column![
        text("Username").size(14),
        text_input("e.g., u12345", username)
            .on_input(Message::UsernameChanged)
            .padding(8),
    ]
    .spacing(4);

    let auth_method = checkbox(use_key_auth)
        .label("Use private key authentication")
        .on_toggle(Message::UseKeyAuthToggled);

    let auth_fields: Element<'a, Message> = if use_key_auth {
        column![
            text("Private Key Path").size(14),
            row![
                text_input("Path to private key", key_path)
                    .on_input(Message::KeyPathChanged)
                    .padding(8),
                button("Browse").on_press(Message::BrowseKeyPath),
            ]
            .spacing(8),
        ]
        .spacing(4)
        .into()
    } else {
        column![
            text("Password").size(14),
            text_input("Storage box password", password)
                .on_input(Message::PasswordChanged)
                .secure(true)
                .padding(8),
        ]
        .spacing(4)
        .into()
    };

    let error_display: Element<'a, Message> = match error {
        Some(e) => container(text(e).size(14).color(iced::Color::from_rgba(1.0, 0.3, 0.3, 1.0)))
            .padding(8)
            .into(),
        None => Space::new().height(Length::Shrink).into(),
    };

    let connect_button = button(
        text(if connecting { "Connecting..." } else { "Connect" }).size(16),
    )
    .on_press_maybe(if connecting || !is_valid {
        None
    } else {
        Some(Message::Connect)
    })
    .padding([12, 32]);

    let form = column![
        title,
        Space::new().height(Length::Fixed(24.0)),
        row![
            host_input,
            Space::new().width(Length::Fixed(16.0)),
            port_input
        ]
        .spacing(8),
        Space::new().height(Length::Fixed(16.0)),
        username_input,
        Space::new().height(Length::Fixed(16.0)),
        auth_method,
        Space::new().height(Length::Fixed(8.0)),
        auth_fields,
        Space::new().height(Length::Fixed(16.0)),
        error_display,
        Space::new().height(Length::Fixed(8.0)),
        row![Space::new().width(Length::Fill), connect_button],
    ]
    .spacing(4)
    .padding(32)
    .max_width(500);

    container(form)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
