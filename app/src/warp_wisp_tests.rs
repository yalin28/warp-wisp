use warp_core::features::FeatureFlag;
use warp_core::settings::Setting;
use warp_core::telemetry::EnablementState;
use warpui::platform::SystemTheme;
use warpui::rendering::ThinStrokes;
use warpui::{App, SingletonEntity};

use crate::settings::{ThemeSettings, UseThinStrokes, derived_theme_kind, respect_system_theme};
use crate::terminal::ShowBlockDividers;
use crate::test_util::settings::initialize_settings_for_tests;
use crate::themes::default_themes::light_theme;
use crate::themes::theme::{Fill, RespectSystemTheme, ThemeKind};

#[test]
fn block_dividers_default_off_only_in_wisp_and_respect_saved_values() {
    for wisp in [true, false] {
        let _wisp = FeatureFlag::WarpWisp.override_enabled(wisp);
        let default = ShowBlockDividers::new(None);
        assert_eq!(*default.value(), !wisp);
        assert!(!default.is_value_explicitly_set());
        for saved in [true, false] {
            assert_eq!(*ShowBlockDividers::new(Some(saved)).value(), saved);
        }
    }
}

#[test]
fn wisp_uses_thin_strokes_at_both_scales_unless_overridden() {
    let _wisp = FeatureFlag::WarpWisp.override_enabled(true);
    let default = UseThinStrokes::new(None);
    assert!(default.enabled_for_scale_factor(1.));
    assert!(default.enabled_for_scale_factor(2.));

    let saved = UseThinStrokes::new(Some(ThinStrokes::OnHighDpiDisplays));
    assert!(!saved.enabled_for_scale_factor(1.));
    assert!(saved.enabled_for_scale_factor(2.));
}

#[test]
fn wisp_accent_keeps_white_labels_and_preserves_terminal_colors() {
    let standard = {
        let _wisp = FeatureFlag::WarpWisp.override_enabled(false);
        light_theme()
    };
    let _wisp = FeatureFlag::WarpWisp.override_enabled(true);
    let wisp = light_theme();
    assert_ne!(wisp.accent(), standard.accent());
    assert_eq!(wisp.font_color(wisp.accent()), Fill::white());
    assert_eq!(wisp.terminal_colors(), standard.terminal_colors());
}

#[test]
fn wisp_uses_light_without_changing_saved_theme() {
    App::test((), |mut app| async move {
        let _wisp = FeatureFlag::WarpWisp.override_enabled(true);
        initialize_settings_for_tests(&mut app);
        app.update(|ctx| {
            ThemeSettings::handle(ctx).update(ctx, |settings, ctx| {
                settings.theme_kind.set_value(ThemeKind::Dark, ctx).unwrap();
                for follow_system in [false, true] {
                    settings
                        .use_system_theme
                        .set_value(follow_system, ctx)
                        .unwrap();
                    assert_eq!(respect_system_theme(settings), RespectSystemTheme::Off);
                    for system in [SystemTheme::Light, SystemTheme::Dark] {
                        assert_eq!(derived_theme_kind(settings, system), ThemeKind::Light);
                    }
                    assert_eq!(*settings.theme_kind.value(), ThemeKind::Dark);
                    assert_eq!(*settings.use_system_theme.value(), follow_system);
                }
            });
        });
    });
}

#[test]
fn wisp_disables_even_always_enabled_telemetry() {
    for wisp in [true, false] {
        let _wisp = FeatureFlag::WarpWisp.override_enabled(wisp);
        let _debug = FeatureFlag::DebugMode.override_enabled(true);
        assert_eq!(EnablementState::Always.is_enabled(), !wisp);
        assert_eq!(
            EnablementState::Flag(FeatureFlag::DebugMode).is_enabled(),
            !wisp
        );
    }
}
