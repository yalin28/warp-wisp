//! Integration tests for settings sidebar search.
//!
//! These pin down search filtering of top-level pages and that a matching page
//! still renders its content.

use settings::Setting as _;
use warp::features::FeatureFlag;
use warp::integration_testing::settings::{
    AppLanguage, assert_only_settings_results, assert_settings_nav_page_visible,
    assert_settings_search_focused, assert_settings_section, assert_settings_widget_rendered,
    clear_settings_search, click_settings_nav_page, hover_disabled_directory, open_settings_page,
    set_interface_language, type_settings_search,
};
use warp::integration_testing::terminal::wait_until_bootstrapped_single_pane_for_tab;
use warp::integration_testing::view_getters::{settings_view, workspace_view};
use warp::settings::{AppEditorSettings, CursorDisplayType, FontSettings};
use warp::settings_view::{
    SEARCH_EDITOR_POSITION_ID, SettingsSection, global_hotkey_widget_id, nav_page_position_id,
};
use warpui_core::integration::TestStep;
use warpui_core::{SingletonEntity, async_assert};

use super::{Builder, new_builder};

/// A query that only matches a top-level page hides the other top-level rows
/// and moves the selection onto the surviving page.
pub fn test_settings_search_filters_top_level_pages() -> Builder {
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(open_settings_page(SettingsSection::Appearance))
        .with_step(type_settings_search("keyboard shortcut"))
        .with_step(assert_settings_nav_page_visible(
            SettingsSection::Keybindings,
            true,
        ))
        .with_step(assert_settings_nav_page_visible(
            SettingsSection::About,
            false,
        ))
        .with_step(assert_settings_section(SettingsSection::Keybindings))
}

/// A search that matches a page must still render that page's content, not an
/// empty pane.
pub fn test_settings_search_subpage_still_renders_content() -> Builder {
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(open_settings_page(SettingsSection::Appearance))
        .with_step(assert_settings_widget_rendered(
            global_hotkey_widget_id(),
            false,
        ))
        .with_step(type_settings_search("global hotkey"))
        .with_step(assert_settings_section(SettingsSection::Features))
        .with_step(assert_settings_widget_rendered(
            global_hotkey_widget_id(),
            true,
        ))
}

pub fn test_wisp_settings_search() -> Builder {
    FeatureFlag::WarpWisp.set_enabled(true);
    FeatureFlag::DirectoryTabColors.set_enabled(true);
    FeatureFlag::SettingsFile.set_enabled(true);
    let mut builder = new_builder()
        .with_real_display()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            TestStep::new("Open settings from the title bar")
                .with_click_on_saved_position("workspace:show_settings"),
        )
        .with_step(assert_settings_section(SettingsSection::Appearance))
        .with_step(TestStep::new("Appearance sidebar").with_take_screenshot("appearance.png"))
        .with_step(assert_settings_nav_page_visible(
            SettingsSection::About,
            false,
        ))
        .with_step(
            TestStep::new("Focus search").with_click_on_saved_position(SEARCH_EDITOR_POSITION_ID),
        )
        .with_step(assert_settings_search_focused(true))
        .with_step(TestStep::new("Inspect focus ring").with_take_screenshot("focused.png"))
        .with_step(click_settings_nav_page(SettingsSection::Privacy))
        .with_step(assert_settings_search_focused(false))
        .with_step(
            TestStep::new("Refocus search").with_click_on_saved_position(SEARCH_EDITOR_POSITION_ID),
        )
        .with_step(assert_settings_search_focused(true))
        .with_step(
            TestStep::new("Click the empty settings area")
                .with_click_on_saved_position("settings_pane"),
        )
        .with_step(assert_settings_search_focused(false))
        .with_step(
            TestStep::new("Hover the shortcut row next to the selected privacy row")
                .with_hover_over_saved_position(nav_page_position_id(SettingsSection::Keybindings))
                .with_take_screenshot("privacy.png"),
        )
        .with_step(hover_disabled_directory())
        .with_step(
            TestStep::new("Click the disabled directory button in Settings")
                .with_click_on_saved_position("workspace:toggle_left_panel")
                .add_assertion(|app, window_id| {
                    workspace_view(app, window_id).read(app, |view, ctx| {
                        async_assert!(!view.is_left_panel_open(ctx))
                    })
                }),
        )
        .with_step(TestStep::new("Inspect the settings tab").with_take_screenshot("sidebar.png"))
        .with_step(assert_settings_section(SettingsSection::Privacy))
        .with_step(
            TestStep::new("Open the local settings file from About and privacy")
                .with_click_on_saved_position("open_settings_file")
                .add_named_assertion(
                    "The editor receives the active TOML file",
                    |app, window_id| {
                        let path = warp::settings::user_preferences_toml_file_path();
                        workspace_view(app, window_id).read(app, |view, _| {
                            async_assert!(
                                path.is_file()
                                    && view.last_external_editor_request.as_ref() == Some(&path)
                            )
                        })
                    },
                ),
        );
    for (query, page, count, zh, en) in [
        (
            "竖线",
            SettingsSection::Appearance,
            2,
            "cursor-zh.png",
            "cursor-en.png",
        ),
        (
            "目录配色",
            SettingsSection::Appearance,
            1,
            "directory-color-zh.png",
            "directory-color-en.png",
        ),
        (
            "补全",
            SettingsSection::Features,
            3,
            "completion-zh.png",
            "completion-en.png",
        ),
    ] {
        builder = builder
            .with_step(type_settings_search(query))
            .with_step(assert_only_settings_results(page, count))
            .with_step(TestStep::new(zh).with_take_screenshot(zh))
            .with_step(set_interface_language(AppLanguage::English))
            .with_step(assert_only_settings_results(page, count))
            .with_step(TestStep::new(en).with_take_screenshot(en))
            .with_step(clear_settings_search())
            .with_step(set_interface_language(AppLanguage::SimplifiedChinese));
    }
    for (query, page, count, screenshot) in [
        (
            "光标颜色",
            SettingsSection::Appearance,
            1,
            "cursor-color.png",
        ),
        (
            "cursor thickness",
            SettingsSection::Appearance,
            1,
            "cursor-thickness.png",
        ),
        (
            "completion",
            SettingsSection::Features,
            3,
            "completion-all.png",
        ),
        ("history", SettingsSection::Privacy, 1, "history.png"),
        ("版本", SettingsSection::Privacy, 1, "version.png"),
        ("打开配置文件", SettingsSection::Privacy, 1, "config.png"),
        ("隐私", SettingsSection::Privacy, 2, "local-privacy.png"),
        (
            "secret redaction",
            SettingsSection::Privacy,
            1,
            "secrets.png",
        ),
        (
            "completions menu",
            SettingsSection::Features,
            1,
            "completion.png",
        ),
    ] {
        builder = builder
            .with_step(type_settings_search(query))
            .with_step(assert_settings_section(page))
            .with_step(assert_only_settings_results(page, count))
            .with_step(TestStep::new(screenshot).with_take_screenshot(screenshot))
            .with_step(clear_settings_search());
    }
    builder = builder
        .with_step(type_settings_search("terminal font"))
        .with_step(assert_only_settings_results(SettingsSection::Appearance, 1))
        .with_step(TestStep::new("Terminal font").with_take_screenshot("font.png"))
        .with_step(
            TestStep::new("Focus font size").with_click_on_saved_position("settings_font_size"),
        )
        .with_step(assert_settings_search_focused(false))
        .with_step(TestStep::new("Font size focus ring").with_take_screenshot("font-focused.png"))
        .with_step(
            TestStep::new("Release font size focus")
                .with_click_on_saved_position("settings_pane")
                .add_assertion(|app, window_id| {
                    let settings = settings_view(app, window_id);
                    async_assert!(app.read(|ctx| settings.is_focused(ctx)))
                }),
        )
        .with_step(TestStep::new("Unfocused inputs").with_take_screenshot("font-blurred.png"))
        .with_step(
            TestStep::new("Customize line height").with_action(|app, _, _| {
                FontSettings::handle(app).update(app, |settings, ctx| {
                    settings.line_height_ratio.set_value(1.5, ctx).unwrap();
                });
            }),
        )
        .with_step(
            TestStep::new("Line height reset action").with_take_screenshot("font-custom.png"),
        )
        .with_step(clear_settings_search())
        .with_step(
            TestStep::new("Choose a block cursor").with_action(|app, _, _| {
                AppEditorSettings::handle(app).update(app, |settings, ctx| {
                    settings
                        .cursor_display_type
                        .set_value(CursorDisplayType::Block, ctx)
                        .unwrap();
                    settings
                        .cursor_color
                        .set_value(Some("#44aaff".into()), ctx)
                        .unwrap();
                    settings.cursor_thickness.set_value(Some(3), ctx).unwrap();
                });
            }),
        )
        .with_step(type_settings_search("光标"))
        .with_step(assert_only_settings_results(SettingsSection::Appearance, 3))
        .with_step(TestStep::new("Block cursor").with_take_screenshot("cursor-block.png"))
        .with_step(
            TestStep::new("Choose a bar cursor").with_action(|app, _, _| {
                AppEditorSettings::handle(app).update(app, |settings, ctx| {
                    settings
                        .cursor_display_type
                        .set_value(CursorDisplayType::Bar, ctx)
                        .unwrap();
                });
            }),
        )
        .with_step(TestStep::new("Bar cursor").with_take_screenshot("cursor-bar.png"))
        .with_step(assert_only_settings_results(SettingsSection::Appearance, 4))
        .with_step(clear_settings_search());
    for query in [
        "conversation",
        "warp drive",
        "cloud",
        "agent",
        "telemetry",
        "crash reports",
        "upload",
        "vertical tabs",
        "focus follows mouse",
        "调暗非活动窗格",
        "dim inactive panes",
        "窗口不透明度",
        "启用鼠标事件报告",
        "hide title bar search bar",
        "edit toolbar",
    ] {
        builder = builder.with_step(type_settings_search(query));
        if query == "conversation" {
            builder =
                builder.with_step(TestStep::new("No settings").with_take_screenshot("empty.png"));
        }
        for page in [
            SettingsSection::Appearance,
            SettingsSection::Features,
            SettingsSection::Privacy,
            SettingsSection::Keybindings,
            SettingsSection::About,
        ] {
            builder = builder.with_step(assert_settings_nav_page_visible(page, false));
        }
        builder =
            builder
                .with_step(clear_settings_search())
                .with_step(assert_settings_nav_page_visible(
                    SettingsSection::Privacy,
                    true,
                ));
    }
    builder
        .with_step(TestStep::new("Restored").with_take_screenshot("restored.png"))
        .with_step(click_settings_nav_page(SettingsSection::Keybindings))
        .with_step(assert_settings_section(SettingsSection::Keybindings))
        .with_step(TestStep::new("Keyboard shortcuts").with_take_screenshot("shortcuts.png"))
        .with_step(open_settings_page(SettingsSection::About))
        .with_step(assert_settings_section(SettingsSection::Privacy))
        .with_step(TestStep::new("WarpWisp build").with_take_screenshot("about.png"))
}
