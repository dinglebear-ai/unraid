//! The pictures apps show for this server and its tools.
//!
//! They are links to the files in `assets/`, so a long tool list stays small.

use rmcp::model::Icon;

const ASSETS: &str = "https://raw.githubusercontent.com/dinglebear-ai/unraid/main/assets";

/// A word in a tool's name, and the picture for it. The first match wins.
const TOOL_ICONS: &[(&str, &str)] = &[
    ("backup", "archive-restore"),
    ("upgrade", "circle-arrow-up"),
    ("security", "shield-alert"),
    ("mover", "truck"),
    ("smart", "stethoscope"),
    ("snapshot", "camera"),
    ("task", "list-todo"),
    ("cleanup", "brush-cleaning"),
    ("script_", "square-terminal"),
    ("onboarding", "rocket"),
    ("overview", "bell"),
    ("archive", "bell"),
    ("notify", "bell"),
    ("parity", "shield-check"),
    ("docker", "container"),
    ("container", "container"),
    ("notification", "bell"),
    ("vm", "monitor"),
    ("ups", "battery-charging"),
    ("plugin", "puzzle"),
    ("rclone", "cloud-upload"),
    ("flash", "usb"),
    ("disk", "hard-drive"),
    ("array", "database"),
    ("share", "folder-open"),
    ("log_file", "scroll-text"),
    ("log", "scroll-text"),
    ("network", "network"),
    ("remote_access", "globe-lock"),
    ("api_key", "key-round"),
    ("permission", "key-round"),
    ("auth_action", "key-round"),
    ("oidc", "log-in"),
    ("sso", "log-in"),
    ("cloud", "cloud"),
    ("connect", "cloud"),
    ("time", "clock"),
    ("theme", "palette"),
    ("display", "palette"),
    ("customization", "palette"),
    ("registration", "badge-check"),
    ("app_search", "store"),
    ("app", "app-window"),
    ("service", "server-cog"),
    ("metrics", "chart-column"),
    ("owner", "user"),
    ("_me", "user"),
    ("boot", "power"),
    ("fresh_install", "power"),
    ("health", "activity"),
    ("online", "activity"),
    ("status", "activity"),
    ("config", "settings"),
    ("settings", "settings"),
    ("vars", "settings"),
    ("info", "info"),
    ("server", "server"),
    ("help", "circle-question-mark"),
    ("host", "server"),
];

/// The server's logo. PNG comes first, because every app has to support it.
pub(super) fn server_icons() -> Vec<Icon> {
    vec![
        Icon::new(format!("{ASSETS}/brand/icon-512.png"))
            .with_mime_type("image/png")
            .with_sizes(vec!["512x512".to_owned()]),
        Icon::new(format!("{ASSETS}/brand/icon.svg"))
            .with_mime_type("image/svg+xml")
            .with_sizes(vec!["any".to_owned()]),
    ]
}

/// The picture of one tool, or the server's logo when no word matches.
pub(super) fn tool_icons(name: &str) -> Vec<Icon> {
    let file = TOOL_ICONS
        .iter()
        .find(|(word, _)| name.contains(word))
        .map_or_else(
            || "brand/icon-64.png".to_owned(),
            |(_, icon)| format!("icons/{icon}.png"),
        );
    vec![
        Icon::new(format!("{ASSETS}/{file}"))
            .with_mime_type("image/png")
            .with_sizes(vec!["64x64".to_owned()]),
    ]
}

#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;
