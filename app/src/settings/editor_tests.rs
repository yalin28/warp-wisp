use warpui::{App, SingletonEntity};

use super::*;
use crate::test_util::settings::initialize_settings_for_tests;

#[test]
fn cursor_colors_require_six_hex_digits() {
    assert_eq!(
        parse_cursor_color("#aB12FF"),
        Some(ColorU::new(171, 18, 255, 255))
    );
    for invalid in [
        "",
        "#f00",
        "123456",
        "1234567",
        "#12345g",
        "#+12345",
        "#12你好",
        "#ffffff00",
    ] {
        assert_eq!(parse_cursor_color(invalid), None, "{invalid}");
    }
}

#[test]
fn cursor_uses_theme_and_automatic_thickness_for_invalid_or_reset_values() {
    App::test((), |mut app| async move {
        initialize_settings_for_tests(&mut app);
        app.update(|ctx| {
            AppEditorSettings::handle(ctx).update(ctx, |settings, ctx| {
                for value in [None, Some(0), Some(1), Some(4), Some(5), None] {
                    settings.cursor_thickness.set_value(value, ctx).unwrap();
                    assert_eq!(
                        settings.terminal_cursor_thickness(),
                        value.filter(|n| (1..=4).contains(n))
                    );
                }
                for color in [Some("#ffffff"), Some("invalid"), None] {
                    settings
                        .cursor_color
                        .set_value(color.map(String::from), ctx)
                        .unwrap();
                    assert_eq!(
                        settings.terminal_cursor_color().is_some(),
                        color == Some("#ffffff")
                    );
                }
            });
        });
    });
}
