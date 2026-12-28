use serde::{Deserialize, Serialize};
use settings::Setting as _;
use warpui::{AppContext, SingletonEntity};

use crate::ui_components::icons::Icon;
use crate::workspace::tab_settings::TabSettings;

/// A configurable item in the header toolbar.
///
/// Each variant represents a panel toggle button that can be placed on either
/// the left or right side of the toolbar. The side determines which side of the
/// main content area the panel opens on.
#[derive(
    Clone,
    Debug,
    Eq,
    PartialEq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(rename_all = "snake_case")]
pub enum HeaderToolbarItemKind {
    ToolsPanel,
    CodeReview,
}

impl HeaderToolbarItemKind {
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::ToolsPanel => "Tools Panel",
            Self::CodeReview => "Code Review",
        }
    }

    pub fn icon(&self) -> Icon {
        match self {
            Self::ToolsPanel => Icon::Tool2,
            Self::CodeReview => Icon::Diff,
        }
    }

    /// Whether this item is supported on the current platform/configuration
    /// (feature flags, compile-time features, AI enabled, auth state).
    /// Does not check user show/hide preferences — use `is_available` for that.
    pub fn is_supported(&self) -> bool {
        match self {
            Self::ToolsPanel => true,
            Self::CodeReview => cfg!(feature = "local_fs") && !crate::warp_wisp::is_active(),
        }
    }

    /// Whether this item should be shown in the toolbar.
    /// Checks both `is_supported` and user show/hide preferences.
    pub fn is_available(&self, app: &AppContext) -> bool {
        if !self.is_supported() {
            return false;
        }
        match self {
            Self::CodeReview => *TabSettings::as_ref(app).show_code_review_button.value(),
            Self::ToolsPanel => true,
        }
    }

    pub fn default_left() -> Vec<Self> {
        vec![Self::ToolsPanel]
    }

    pub fn default_right() -> Vec<Self> {
        vec![Self::CodeReview]
    }

    /// All toolbar item variants (availability filtering is done at the call site).
    pub fn all_items() -> Vec<Self> {
        vec![Self::ToolsPanel, Self::CodeReview]
    }
}
