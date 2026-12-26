use super::matches_session;

#[test]
fn matches_terms_across_program_status_and_directory() {
    let paths = ["中文 项目".to_owned()];
    assert!(matches_session(
        "运行中  vim 中文",
        "Vim",
        "运行中 · zsh",
        &paths
    ));
    assert!(!matches_session(
        "已完成 vim 中文",
        "Vim",
        "运行中 · zsh",
        &paths
    ));
}

#[test]
fn absolute_path_must_match_in_a_single_pane() {
    let paths = ["/tmp/中文 项目".to_owned(), "/tmp/测试".to_owned()];
    assert!(matches_session("/tmp/中文 项目", "zsh", "", &paths));
    assert!(!matches_session("/tmp/中文 测试", "zsh", "", &paths));
}
