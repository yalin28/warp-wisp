use settings::macros::define_settings_group;
use settings::{RespectUserSyncSetting, Setting as _, SupportedPlatforms, SyncToCloud};

define_settings_group!(TuiVimSettings, settings: [
    vim_mode: VimModeEnabled {
        type: bool,
        default: false,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        surface: settings::SettingSurfaces::TUI,
        private: false,
        toml_path: "text_editing.vim_mode_enabled",
        description: "Whether Vim keybindings are enabled.",
    },
]);

impl TuiVimSettings {
    pub fn vim_mode_enabled(&self) -> bool {
        *self.vim_mode.value()
    }
}
