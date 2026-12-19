use std::path::{Path, PathBuf};

const ACTION_RULES: &[(&str, &str)] = &[
    ("no_manual_tree_hit_test", concat!("TEXT", "_HEIGHT")),
    ("no_manual_media_hit_test", concat!("BUTTON", "_WIDTH")),
    ("no_manual_media_hit_test", concat!("BUTTON", "_HEIGHT")),
    (
        "no_manual_host_action_hit_test",
        concat!("rect", "_contains"),
    ),
    (
        "no_storybook_action_synthesis",
        concat!("UiAction", "::", "SetValue"),
    ),
    (
        "no_manual_settings_hit_test",
        concat!("SETTINGS", "_FIELD", "_CONTROL", "_X"),
    ),
    (
        "no_manual_settings_hit_test",
        concat!("SETTINGS", "_TOGGLE", "_WIDTH"),
    ),
    (
        "no_manual_settings_hit_test",
        concat!("SETTINGS", "_TEXT", "_ENTRY", "_WIDTH"),
    ),
    ("no_manual_settings_action", concat!("settings", "-field:")),
    (
        "no_manual_settings_action",
        concat!("mode", "_from", "_label"),
    ),
    (
        "no_manual_settings_action",
        concat!("apply", "_interaction", "_field"),
    ),
    (
        "no_manual_accordion_payload_parse",
        concat!("accordion", "_open", "_payload"),
    ),
    ("no_manual_media_hit_rect", concat!("struct ", "HitRect")),
    (
        "no_style_class_action_contract",
        concat!("parse", "_state", "_id"),
    ),
    (
        "no_style_class_action_contract",
        concat!("viewer", ".", "image", "."),
    ),
    (
        "no_style_class_action_contract",
        concat!("viewer", ".", "diagram", "."),
    ),
    (
        "no_style_class_action_contract",
        concat!("viewer", ".", "code", "."),
    ),
    (
        "no_style_class_action_contract",
        concat!("Ui", "MediaControlTarget"),
    ),
    (
        "no_style_class_action_contract",
        concat!("Ui", "MediaControlAction"),
    ),
    (
        "no_style_class_action_contract",
        concat!("media", "_control", "_action"),
    ),
    (
        "no_style_class_action_contract",
        concat!("kdv", "-task", "-state:"),
    ),
    ("no_manual_settings_action", concat!("= ", "!")),
];

pub(super) fn check_sources(root: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let forbidden_native_fullscreen = [
        concat!("toggle", "Full", "Screen"),
        concat!("set", "_native", "_fullscreen"),
        concat!("is", "_native", "_fullscreen"),
        concat!("Storybook", "Native", "Fullscreen", "Host"),
        concat!("diagram", "_native", "_fullscreen", "_state"),
    ];

    let mut actions = Vec::new();
    let mut fullscreen = Vec::new();
    let mut queue = vec![root];
    while let Some(path) = queue.pop() {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                queue.push(entry.path());
            } else {
                scan(
                    &entry.path(),
                    &forbidden_native_fullscreen,
                    &mut actions,
                    &mut fullscreen,
                )?;
            }
        }
    }
    assert!(
        actions.is_empty(),
        "storybook regression gate: forbidden action-contract terms found\n{}",
        actions.join("\n")
    );
    assert!(
        fullscreen.is_empty(),
        "storybook regression gate: Storybook must not perform native fullscreen for diagram overlays\n{}",
        fullscreen.join("\n")
    );
    Ok(())
}

fn scan(
    path: &Path,
    forbidden: &[&str],
    actions: &mut Vec<String>,
    fullscreen: &mut Vec<String>,
) -> std::io::Result<()> {
    if path.extension().is_none_or(|ext| ext != "rs") {
        return Ok(());
    }
    let source = std::fs::read_to_string(path)?;
    for &(rule, needle) in ACTION_RULES {
        if let Some(line) = first_hit(&source, needle) {
            actions.push(format!(
                "{rule}: {}:{line}: contains {needle:?} (first hit at line {line})",
                path.display()
            ));
        }
    }
    for needle in forbidden {
        if let Some(line) = first_hit(&source, needle) {
            fullscreen.push(format!("{}:{line} contains {needle:?}", path.display()));
        }
    }
    Ok(())
}

fn first_hit(source: &str, needle: &str) -> Option<usize> {
    source
        .lines()
        .position(|line| line.contains(needle))
        .map(|index| index + 1)
}
