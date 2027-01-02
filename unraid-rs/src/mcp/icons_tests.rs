use std::path::Path;

use super::{ASSETS, TOOL_ICONS, server_icons, tool_icons};

fn tool_names() -> Vec<String> {
    super::super::schemas::ACTIONS
        .iter()
        .map(|action| format!("unraid_{}", action.name))
        .collect()
}

fn assert_file_exists(src: &str) {
    let file = src.strip_prefix(ASSETS).expect("icon in assets");
    let path = format!("{}/../assets{file}", env!("CARGO_MANIFEST_DIR"));
    assert!(Path::new(&path).is_file(), "{path} is missing");
}

#[test]
fn every_tool_has_its_own_icon() {
    let names = tool_names();
    assert!(!names.is_empty());
    let mut without = Vec::new();
    for name in names {
        let icons = tool_icons(&name);
        assert_file_exists(&icons[0].src);
        if !icons[0].src.contains("/icons/") {
            without.push(name);
        }
    }
    assert!(without.is_empty(), "no icon for {without:?}");
}

#[test]
fn every_icon_file_exists() {
    for icon in server_icons() {
        assert_file_exists(&icon.src);
    }
    for (word, _) in TOOL_ICONS {
        assert_file_exists(&tool_icons(word)[0].src);
    }
}
