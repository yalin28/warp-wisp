use super::{
    AppLanguage, current_language, file_search_summary, find_result_announcement, history_age,
    launch_config_description, search_loading, set_language, text_owned, toggle_message,
};

#[test]
fn default_language_is_simplified_chinese() {
    assert_eq!(AppLanguage::default(), AppLanguage::SimplifiedChinese);
}

#[test]
fn language_names_are_stable() {
    assert_eq!(AppLanguage::SimplifiedChinese.display_name(), "简体中文");
    assert_eq!(AppLanguage::English.display_name(), "English");
}

#[test]
fn chinese_text_has_an_english_fallback() {
    assert_eq!(
        text_owned("untranslated test text"),
        "untranslated test text"
    );
}

#[test]
fn language_switch_round_trips() {
    let original_language = current_language();

    set_language(AppLanguage::SimplifiedChinese);
    let labels = [
        ("Settings", "设置"),
        ("Style & layout", "外观与布局"),
        ("Terminal features", "终端功能"),
        ("About & privacy", "关于和隐私"),
        ("About Warp Lite", "关于 Warp Lite"),
        ("Split Pane Right", "向右分屏"),
        ("Open Settings File", "打开设置文件"),
        ("Bold", "粗体"),
        ("Add directory color", "添加目录配色"),
        ("+ Add directory…", "+ 添加目录…"),
        ("Default (no color)", "默认（无颜色）"),
        ("Magenta", "品红色"),
        ("Bar", "竖线"),
        ("Block", "方块"),
        ("Underline", "下划线"),
        ("No matches found.", "未找到匹配项"),
        ("New worktree config", "新建工作树配置"),
        ("Search repos", "搜索仓库"),
        (" + Add new repo", " + 添加仓库"),
        ("+ Add new repo...", "+ 添加仓库…"),
        ("Select repository", "选择仓库"),
        ("Select branch", "选择分支"),
        ("Fetching branches…", "正在获取分支…"),
        ("Autogenerate worktree branch name", "自动生成工作树分支名"),
        ("Make default", "设为默认"),
        ("Edit config", "编辑配置"),
        ("Open Tab", "打开标签页"),
        ("Pin group", "固定分组"),
        ("Open Directory", "打开目录"),
        ("Home", "移到行首"),
        ("End", "移到行尾"),
        ("~/repos/Red", "~/repos/Red"),
        ("Main Screen", "主显示器"),
        ("Rename active pane", "重命名当前窗格"),
        ("Move to group", "移至分组"),
        ("Find within blocks", "在所选命令块中查找"),
        ("Scroll to bottom of blocks", "滚动到所选命令块底部"),
        ("Result accepted.", "已填入所选命令。"),
        ("echo 'Move to group'", "echo 'Move to group'"),
        (
            "Resize pane > Move divider right",
            "调整窗格大小 > 向右移动分隔线",
        ),
        ("Switch panes down", "切换到下方窗格"),
        (
            "Insert last word of previous command",
            "插入上一条命令的最后一个单词",
        ),
        ("Open folder", "打开文件夹"),
        ("Copy command and output", "复制命令和输出"),
        ("Show in Finder", "在访达中显示"),
        (
            "https://example.com/Open%20folder",
            "https://example.com/Open%20folder",
        ),
        ("Open in external editor", "用外部编辑器打开"),
        ("Insert relative path", "插入相对路径"),
        ("Copy relative path", "复制相对路径"),
        ("Copy path", "复制路径"),
        ("cd to directory", "切换到此目录"),
        ("Edit prompt", "编辑提示符"),
        ("Same line prompt", "提示符与命令同一行"),
        ("Git Branch", "Git 分支"),
        ("GitHub Pull Request", "GitHub 拉取请求"),
        ("Search directories...", "搜索目录…"),
        (".. (Parent Directory)", "..（上级目录）"),
        ("Search branches...", "搜索分支…"),
        ("Change working directory", "切换工作目录"),
        ("No results found", "未找到结果"),
        ("Find in Terminal", "在终端中查找"),
        ("Toggle Regex", "使用正则表达式"),
        ("Case sensitive search", "区分大小写"),
        ("Filter block output", "筛选命令块输出"),
        ("More actions...", "更多操作…"),
        ("Bookmark block", "为命令块添加书签"),
        ("Remove bookmark", "移除书签"),
        ("Jump to the bottom of this block", "跳到命令块底部"),
        ("Lock scrolling at bottom of block", "跟随最新输出滚动"),
        ("Search in files", "在文件中搜索"),
        ("Ignore this suggestion", "忽略此建议"),
        ("No suggestions", "暂无建议"),
        ("History item:", "历史命令"),
        ("Selected", "已选择"),
        ("Error finding results", "搜索失败"),
        ("Command returned no results", "命令没有返回结果"),
        ("Loading...", "正在加载…"),
        ("No results", "未找到结果"),
        ("cat 中文/README.md", "cat 中文/README.md"),
    ];
    let chinese = labels.map(|(label, _)| text_owned(label));
    let message = "You enabled synchronized inputs in this tab.";
    let chinese_toggle = toggle_message(message, Some("⌘I".into()));
    let chinese_without_key = toggle_message(message, None);
    let chinese_summary = file_search_summary(3, 2);
    let chinese_layout = launch_config_description("⌘L");
    let chinese_tabs = super::tab_count(3);
    let selected = super::selected_item("Red");
    let chinese_announcement = find_result_announcement(1, 3);
    let ages = [0, 1, 90, 2880].map(chrono::Duration::minutes);
    let chinese_ages = ages.map(history_age);
    let chinese_loading = search_loading("history");

    set_language(AppLanguage::English);
    let english = labels.map(|(label, _)| text_owned(label));
    let english_toggle = toggle_message(message, Some("⌘I".into()));
    let single = file_search_summary(1, 1);
    let english_layout = launch_config_description("");
    let english_tabs = [1, 3].map(super::tab_count);
    let multiple = file_search_summary(3, 2);
    let english_announcement = find_result_announcement(1, 3);
    let english_ages = ages.map(history_age);
    let english_loading = search_loading("history");

    set_language(original_language);

    assert_eq!(chinese, labels.map(|(_, translation)| translation));
    assert_eq!(english, labels.map(|(label, _)| label));
    assert_eq!(chinese_without_key, "已在当前标签页的所有窗格中同步输入。");
    assert_eq!(
        chinese_toggle,
        "已在当前标签页的所有窗格中同步输入。按 ⌘I 撤销。"
    );
    assert_eq!(
        english_toggle,
        "You enabled synchronized inputs in this tab. Press ⌘I to undo."
    );
    assert_eq!(chinese_ages, ["刚刚", "1 分钟前", "1 小时前", "2 天前"]);
    assert_eq!(
        english_ages,
        ["just now", "1 min ago", "1 hour ago", "2 days ago"]
    );
    assert_eq!(chinese_loading, "正在加载历史记录");
    assert_eq!(english_loading, "Loading history suggestions");
    assert_eq!(chinese_summary, "2 个文件中有 3 处匹配");
    assert_eq!(
        chinese_layout,
        "将当前窗口、标签页和窗格的布局保存到文件，以后可按 ⌘L 重新打开。"
    );
    assert!(english_layout.ends_with("open it again."));
    assert_eq!(chinese_tabs, "3 个标签页");
    assert_eq!(english_tabs, ["1 tab", "3 tabs"]);
    assert_eq!(selected, "已选择“Red”。");
    assert_eq!(chinese_announcement, "第 1 项，共 3 项。");
    assert_eq!(single, "1 result in 1 file");
    assert_eq!(multiple, "3 results in 2 files");
    assert_eq!(english_announcement, "Result 1 of 3.");
}
