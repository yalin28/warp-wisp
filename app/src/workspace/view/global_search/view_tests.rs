use warpui::App;
use warpui::platform::WindowStyle;

use super::{GlobalSearchEvent, GlobalSearchView};
use crate::test_util::terminal::initialize_app_for_terminal_view;

#[test]
fn editing_query_clears_matches_and_ignores_late_errors() {
    App::test((), |mut app| async move {
        initialize_app_for_terminal_view(&mut app);
        let (_, search) = app.add_window(WindowStyle::NotStealFocus, GlobalSearchView::new);

        search.update(&mut app, |view, ctx| {
            view.last_searched_pattern = Some("old".into());
            view.current_search_id = Some(7);
            view.is_search_in_progress = true;
            view.total_match_count = 3;
            view.query_editor.update(ctx, |editor, ctx| {
                editor.system_reset_buffer_text("新查询", ctx);
            });
        });
        search.update(&mut app, |view, ctx| {
            assert_eq!(view.total_match_count, 0);
            assert!(!view.is_search_in_progress);
            assert!(view.last_searched_pattern.is_none());
            view.handle_find_model_event(
                &GlobalSearchEvent::Failed {
                    search_id: 7,
                    error: "old error".into(),
                },
                ctx,
            );
            assert!(view.last_error.is_none());
        });
    });
}
