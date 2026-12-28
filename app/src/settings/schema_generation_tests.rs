use std::collections::HashSet;

use serde_json::json;
use settings::SettingsMode;
use settings::schema::SettingSchemaEntry;
use warp_core::features::FeatureFlag;

use super::{
    setting_surface_names, settings_schema_json, strip_empty_enum_entries, strip_numeric_metadata,
};

#[test]
fn strips_numeric_metadata_recursively() {
    let mut schema = json!({
        "type": "object",
        "properties": {
            "count": {
                "type": "integer",
                "minimum": 0,
                "maximum": 255,
                "format": "uint8"
            }
        }
    });

    strip_numeric_metadata(&mut schema);

    assert_eq!(
        schema,
        json!({
            "type": "object",
            "properties": {
                "count": {
                    "type": "integer"
                }
            }
        })
    );
}

#[test]
fn strips_empty_enum_entries() {
    let mut schema = json!({
        "oneOf": [
            {
                "enum": [],
                "type": "string"
            },
            {
                "const": "kept"
            }
        ]
    });

    strip_empty_enum_entries(&mut schema);

    assert_eq!(
        schema,
        json!({
            "oneOf": [
                {
                    "const": "kept"
                }
            ]
        })
    );
}

#[test]
fn generates_a_settings_schema() {
    let schema = settings_schema_json(|_| false).unwrap();
    let schema: serde_json::Value = serde_json::from_str(&schema).unwrap();

    assert_eq!(schema["title"], "Warp Settings");
    assert_eq!(schema["type"], "object");
    assert!(schema["properties"].is_object());
}

#[test]
fn wisp_schema_only_advertises_local_controls() {
    let schema = settings_schema_json(|flag| flag == FeatureFlag::WarpWisp).unwrap();
    let wisp: serde_json::Value = serde_json::from_str(&schema).unwrap();
    assert_eq!(wisp["title"], "WarpWisp Settings");
    #[cfg(target_os = "macos")]
    {
        let icon = &wisp["properties"]["appearance"]["properties"]["icon"]["properties"];
        assert_eq!(icon["show_dock_icon"]["default"], true);
        assert!(icon.get("app_icon").is_none());
    }
    let full = settings_schema_json(|flag| flag != FeatureFlag::WarpWisp).unwrap();
    let full: serde_json::Value = serde_json::from_str(&full).unwrap();
    for pointer in [
        "/properties/account",
        "/properties/appearance/properties/themes",
        "/properties/experimental/properties/async_find_enabled",
        "/properties/terminal/properties/input/properties/classic_completions_mode",
        #[cfg(target_os = "macos")]
        "/properties/system/properties/linux_selection_clipboard",
        #[cfg(target_os = "macos")]
        "/properties/system/properties/preferred_graphics_backend",
        "/properties/appearance/properties/tabs/properties/header_toolbar_chip_selection",
        "/properties/code/properties/editor/properties/show_code_review_button",
        "/properties/code/properties/editor/properties/show_code_review_diff_stats",
        "/properties/agents",
        "/properties/cloud_platform",
        "/properties/warp_drive",
        "/properties/warpify/properties/ssh",
        "/properties/privacy/properties/telemetry_enabled",
        "/properties/general/properties/autoupdate_enabled",
        "/properties/general/properties/user_native_preference",
        "/properties/terminal/properties/input/properties/show_hint_text",
        "/properties/notifications/properties/preferences/default/is_agent_task_completed_enabled",
        "/$defs/NotificationsSettings/properties/is_agent_task_completed_enabled",
        "/$defs/AgentToolbarChipSelection",
    ] {
        assert!(full.pointer(pointer).is_some(), "{pointer}");
        assert!(wisp.pointer(pointer).is_none(), "{pointer}");
    }
    for pointer in [
        "/properties/appearance/properties/cursor/properties/color",
        "/properties/appearance/properties/cursor/properties/thickness",
        "/properties/general/properties/language",
        "/properties/appearance/properties/tabs/properties/show_indicators_button",
        "/properties/terminal/properties/input/properties/autosuggestions",
        "/properties/code/properties/editor/properties/open_file_editor",
        "/properties/privacy/properties/secret_redaction",
    ] {
        assert_eq!(
            wisp.pointer(pointer).unwrap(),
            full.pointer(pointer).unwrap()
        );
    }
    let choices = &wisp["$defs"]["EditorChoice"]["oneOf"][0]["enum"];
    assert_eq!(choices, &json!(["system_default", "env_editor"]));
}

#[test]
fn surface_annotation_matches_setting_schema_entry_metadata() {
    for entry in inventory::iter::<SettingSchemaEntry> {
        let surfaces = (entry.surfaces_fn)();
        let annotation = setting_surface_names(surfaces);
        let annotation_names: HashSet<&str> = annotation
            .iter()
            .filter_map(|value| value.as_str())
            .collect();

        assert_eq!(
            annotation_names.contains("gui"),
            surfaces.includes(SettingsMode::Gui),
            "GUI surface mismatch for {}",
            entry.storage_key
        );
        assert_eq!(
            annotation_names.contains("tui"),
            surfaces.includes(SettingsMode::Tui),
            "TUI surface mismatch for {}",
            entry.storage_key
        );
        assert_eq!(
            annotation_names.len(),
            usize::from(surfaces.includes(SettingsMode::Gui))
                + usize::from(surfaces.includes(SettingsMode::Tui)),
            "unexpected surface annotation for {}",
            entry.storage_key
        );
    }
}

#[test]
fn retired_controls_are_absent_from_desktop_settings() {
    let json = settings_schema_json(|flag| flag == FeatureFlag::WarpWisp).unwrap();
    let schema: serde_json::Value = serde_json::from_str(&json).unwrap();
    for key in [
        "appearance.panes.focus_pane_on_hover",
        "appearance.panes.should_dim_inactive_panes",
        "appearance.tabs.preserve_active_tab_color",
        "appearance.tabs.tab_close_button_position",
        "appearance.text.ligature_rendering_enabled",
        "appearance.vertical_tabs",
        "appearance.window.override_blur",
        "appearance.window.override_opacity",
        "appearance.window.zoom_level",
        "general.preserve_input_focus_on_block_selection",
        "terminal.focus_reporting_enabled",
        "terminal.input.alias_expansion_enabled",
        "terminal.input.autosuggestions.show_ignore_button",
        "terminal.input.middle_click_paste_enabled",
        "terminal.mouse_reporting_enabled",
        "terminal.scroll_reporting_enabled",
        "text_editing.vim_mode_enabled",
        "text_editing.vim_status_bar",
        "text_editing.vim_unnamed_system_clipboard",
    ] {
        let path = format!("/properties/{}", key.replace('.', "/properties/"));
        assert!(schema.pointer(&path).is_none(), "{key}");
    }
}
