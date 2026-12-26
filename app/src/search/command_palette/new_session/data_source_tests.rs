use super::match_description;

#[test]
fn shell_search_highlights_the_displayed_characters() {
    let result = match_description("zsh", "向右分屏：Zsh", "Split Pane Right: Zsh").unwrap();
    assert_eq!(result.matched_indices, [5, 6, 7]);
}

#[test]
fn english_action_search_does_not_highlight_unrelated_chinese_characters() {
    let result = match_description("split pane", "向右分屏：Zsh", "Split Pane Right: Zsh").unwrap();
    assert!(result.matched_indices.is_empty());
}
