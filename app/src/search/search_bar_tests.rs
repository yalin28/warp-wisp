use super::*;
use crate::search::command_palette::mixer::CommandPaletteItemAction;
use crate::search::command_palette::separator_search_item::SeparatorSearchItem;

fn rows(count: usize) -> SearchResults<CommandPaletteItemAction> {
    let item: QueryResult<_> = SeparatorSearchItem::new("History".into()).into();
    SearchResults::new(vec![item; count], |index, result| {
        QueryResultRenderer::new(result, index.to_string(), |_, _, _| {}, Default::default())
    })
}

#[test]
fn measuring_and_scrolling_only_initialize_requested_rows() {
    let results = rows(50_000);
    assert_eq!(results.renderers_in(0..1).count(), 1);
    assert_eq!(results.renderers_in(49_990..50_000).count(), 10);
    let last = results.renderer(49_999).unwrap();
    assert_eq!(last.position_id, "49999");
    assert!(std::ptr::eq(last, results.renderer(49_999).unwrap()));
    assert_eq!(
        results
            .renderers
            .iter()
            .filter(|slot| slot.get().is_some())
            .count(),
        11
    );
}

#[test]
fn stale_ranges_and_selection_are_safe_after_results_shrink() {
    assert_eq!(rows(0).renderers_in(0..1).count(), 0);
    let results = rows(2);
    assert_eq!(results.renderers_in(1..12).count(), 1);
    assert!(results.renderer(2).is_none());
}
