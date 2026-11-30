// SPDX-License-Identifier: AGPL-3.0-or-later

//! System notifications (SPECIFICATION.md F31): a drive dropped out, or a
//! new problem appeared (a slow link, a network link, a drive's health, a
//! driver), while Plugged's window isn't the one in front. On by default;
//! Settings turns them off. Windows shows a toast under Plugged's app ID
//! (registered by the installer's Start menu shortcut); macOS and Linux use
//! the system's notifications.

/// Show one notification. Failures (no notification service, toasts turned
/// off for Plugged) are ignored: the issue is in the window either way.
pub fn show(title: &str, body: &str) {
    #[cfg(windows)]
    {
        let _ = toast(title, body);
    }
    #[cfg(not(windows))]
    {
        let _ = notify_rust::Notification::new()
            .appname("Plugged")
            .summary(title)
            .body(body)
            .show();
    }
}

#[cfg(windows)]
fn toast(title: &str, body: &str) -> windows::core::Result<()> {
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
    use windows::core::HSTRING;
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let xml = XmlDocument::new()?;
    xml.LoadXml(&HSTRING::from(format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        esc(title),
        esc(body)
    )))?;
    let toast = ToastNotification::CreateToastNotification(&xml)?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(crate::APP_ID))?.Show(&toast)
}

#[cfg(test)]
mod tests {
    /// Shows one real notification: `cargo test -p plugged notify -- --ignored`.
    #[test]
    #[ignore = "shows a notification"]
    fn shows_one() {
        #[cfg(windows)]
        assert!(
            super::toast(
                "Plugged test notification",
                "If you can read this, notifications work."
            )
            .is_ok()
        );
        #[cfg(not(windows))]
        super::show(
            "Plugged test notification",
            "If you can read this, notifications work.",
        );
    }
}
