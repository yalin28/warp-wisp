use serde_json::json;
use settings::schema::SettingSchemaEntry;
use settings::{Setting, SettingSurfaces, SettingsMode};
use warp_terminal::model::secrets::regexes;

use super::{
    CustomSecretRegex, IsCloudConversationStorageEnabled, IsCrashReportingEnabled,
    IsTelemetryEnabled,
};

#[test]
fn only_untouched_secret_rules_are_upgraded() {
    let old_openai = r"\bsk-[a-zA-Z0-9]{48}\b";
    let rules: Vec<CustomSecretRegex> = serde_json::from_value(json!([
        {"name": "OpenAI API Key", "pattern": old_openai},
        {"name": "Anthropic API Key", "pattern": r"\bsk-ant-api\d{0,2}-[a-zA-Z0-9\-]{80,120}\b"},
        {"name": "Generic SK API Key", "pattern": r"\bsk-[a-zA-Z0-9\-]{10,100}\b"},
        {"name": "OpenAI API Key", "pattern": "custom"},
        {"name": "Renamed", "pattern": old_openai},
        {"pattern": old_openai}
    ]))
    .unwrap();
    assert_eq!(
        rules
            .iter()
            .map(|r| r.pattern().as_str())
            .collect::<Vec<_>>(),
        [
            regexes::OPENAI_API_KEY,
            regexes::ANTHROPIC_API_KEY,
            regexes::GENERIC_SK_API_KEY,
            "custom",
            old_openai,
            old_openai,
        ]
    );
    assert_eq!(rules[4].name.as_deref(), Some("Renamed"));
    assert_eq!(rules[5].name, None);
    assert!(
        serde_json::from_value::<Vec<CustomSecretRegex>>(json!([]))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn privacy_settings_apply_to_gui_and_tui() {
    for storage_key in [
        IsTelemetryEnabled::toml_key(),
        IsCrashReportingEnabled::toml_key(),
        IsCloudConversationStorageEnabled::toml_key(),
    ] {
        let entry = inventory::iter::<SettingSchemaEntry>
            .into_iter()
            .find(|entry| entry.storage_key == storage_key)
            .unwrap_or_else(|| panic!("missing schema entry for {storage_key}"));
        let surfaces = (entry.surfaces_fn)();

        assert_eq!(surfaces, SettingSurfaces::ALL, "{storage_key}");
        assert!(surfaces.includes(SettingsMode::Gui), "{storage_key}");
        assert!(surfaces.includes(SettingsMode::Tui), "{storage_key}");
    }
}
