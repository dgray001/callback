use super::record;

#[derive(Debug, uniffi::Enum)]
pub enum AppEvent {
    Started {
        apk_modified_unix_ms: u64,
        android_sdk: u32,
        model: String,
        version_name: String,
    },
    Key {
        code: i32,
    },
    Screen {
        name: String,
        visible: bool,
    },
    Failure {
        screen: String,
        text: String,
    },
    Crash {
        thread: String,
        text: String,
    },
}

#[uniffi::export]
pub fn record_app_event(event: AppEvent) {
    match event {
        AppEvent::Started {
            apk_modified_unix_ms,
            android_sdk,
            model,
            version_name,
        } => record(
            "a",
            &[&apk_modified_unix_ms, &android_sdk, &model, &version_name],
        ),
        AppEvent::Key { code } => record("k", &[&code]),
        AppEvent::Screen { name, visible } => record(if visible { "v" } else { "h" }, &[&name]),
        AppEvent::Failure { screen, text } => record("x", &[&screen, &text]),
        AppEvent::Crash { thread, text } => record("X", &[&thread, &text]),
    }
}
