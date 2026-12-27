use std::sync::atomic::{AtomicU8, Ordering};

/// Languages supported by the Warp user interface.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[serde(rename_all = "snake_case")]
#[schemars(rename_all = "snake_case")]
#[repr(u8)]
pub enum AppLanguage {
    #[default]
    SimplifiedChinese,
    English,
}

impl AppLanguage {
    pub const fn all() -> [Self; 2] {
        [Self::SimplifiedChinese, Self::English]
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::SimplifiedChinese => "简体中文",
            Self::English => "English",
        }
    }
}

static CURRENT_LANGUAGE: AtomicU8 = AtomicU8::new(AppLanguage::SimplifiedChinese as u8);

/// Returns the language currently used by user-facing Warp UI text.
pub fn current_language() -> AppLanguage {
    match CURRENT_LANGUAGE.load(Ordering::Relaxed) {
        value if value == AppLanguage::SimplifiedChinese as u8 => AppLanguage::SimplifiedChinese,
        value if value == AppLanguage::English as u8 => AppLanguage::English,
        _ => AppLanguage::SimplifiedChinese,
    }
}

/// Updates the language used by user-facing Warp UI text.
pub fn set_language(language: AppLanguage) {
    CURRENT_LANGUAGE.store(language as u8, Ordering::Relaxed);
}

/// Translates a static English UI string, falling back to the original string.
///
/// The fallback is intentional: terminal output, user content, model names, paths, commands,
/// and newer strings that have not been translated must remain unchanged.
pub fn text_owned(text: &str) -> String {
    if current_language() == AppLanguage::English {
        return text.to_owned();
    }

    chinese_text(text).unwrap_or(text).to_owned()
}

pub fn toggle_message(message: &str, shortcut: Option<String>) -> String {
    let message = text_owned(message);
    let Some(shortcut) = shortcut else {
        return message;
    };
    match current_language() {
        AppLanguage::SimplifiedChinese => format!("{message}按 {shortcut} 撤销。"),
        AppLanguage::English => format!("{message} Press {shortcut} to undo."),
    }
}

pub fn file_search_summary(matches: usize, files: usize) -> String {
    match current_language() {
        AppLanguage::SimplifiedChinese => format!("{files} 个文件中有 {matches} 处匹配"),
        AppLanguage::English => {
            let result = if matches == 1 { "result" } else { "results" };
            let file = if files == 1 { "file" } else { "files" };
            format!("{matches} {result} in {files} {file}")
        }
    }
}

pub fn tab_count(count: usize) -> String {
    match current_language() {
        AppLanguage::SimplifiedChinese => format!("{count} 个标签页"),
        AppLanguage::English if count == 1 => "1 tab".to_owned(),
        AppLanguage::English => format!("{count} tabs"),
    }
}

pub fn selected_item(name: &str) -> String {
    match current_language() {
        AppLanguage::SimplifiedChinese => format!("已选择“{name}”。"),
        AppLanguage::English => format!("Selected {name}."),
    }
}

pub fn launch_config_description(shortcut: &str) -> String {
    match current_language() {
        AppLanguage::SimplifiedChinese if shortcut.is_empty() => {
            "将当前窗口、标签页和窗格的布局保存到文件，方便以后重新打开。".to_owned()
        }
        AppLanguage::SimplifiedChinese => {
            format!("将当前窗口、标签页和窗格的布局保存到文件，以后可按 {shortcut} 重新打开。")
        }
        AppLanguage::English => {
            let description = "This will save your current configuration of windows, tabs \
                and panes to a file so you can easily open it again";
            if shortcut.is_empty() {
                format!("{description}.")
            } else {
                format!("{description} with {shortcut}.")
            }
        }
    }
}

pub fn find_result_announcement(index: usize, count: usize) -> String {
    match current_language() {
        AppLanguage::SimplifiedChinese => format!("第 {index} 项，共 {count} 项。"),
        AppLanguage::English => format!("Result {index} of {count}."),
    }
}

pub fn history_age(elapsed: chrono::Duration) -> String {
    if current_language() == AppLanguage::English {
        return crate::util::time_format::human_readable_approx_duration(elapsed, false);
    }

    let minutes = elapsed.num_minutes();
    match minutes {
        ..=0 => "刚刚".to_owned(),
        1..60 => format!("{minutes} 分钟前"),
        60..1440 => format!("{} 小时前", elapsed.num_hours()),
        1440..10080 => format!("{} 天前", elapsed.num_days()),
        _ => match elapsed.num_days() {
            7..31 => format!("{} 周前", elapsed.num_weeks()),
            31..365 => format!("{} 个月前", elapsed.num_days() / 30),
            _ => format!("{} 年前", elapsed.num_days() / 365),
        },
    }
}

pub fn search_loading(filter: &str) -> String {
    match current_language() {
        AppLanguage::SimplifiedChinese if filter == "history" => "正在加载历史记录".to_owned(),
        AppLanguage::SimplifiedChinese => "正在加载搜索建议".to_owned(),
        AppLanguage::English => format!("Loading {filter} suggestions"),
    }
}

pub(crate) fn chinese_text(text: &str) -> Option<&'static str> {
    Some(match text {
        // Native application menus and common actions.
        "Local database unavailable" => "本地数据库不可用",
        "Database writes are disabled for this session. Quit Warp and check disk space and permissions before retrying." => {
            "本次运行已暂停数据库写入。请退出 Warp，检查磁盘空间和文件权限后重试。"
        }
        "Continue" => "继续",
        "New Window" => "新建窗口",
        "Preferences" => "偏好设置",
        "Privacy Policy..." => "隐私政策…",
        "Debug" => "调试",
        "Set Warp Lite as Default Terminal" => "将 Warp Lite 设为默认终端",
        "Set Warp as Default Terminal" => "将 Warp 设为默认终端",
        "Hide Warp Lite" => "隐藏 Warp Lite",
        "Hide Warp" => "隐藏 Warp",
        "Hide Others" => "隐藏其他应用",
        "Show All" => "显示全部",
        "Quit Warp Lite" => "退出 Warp Lite",
        "Quit Warp" => "退出 Warp",
        "Minimize" => "最小化",
        "Zoom" => "缩放",
        "ToggleFullScreen" => "切换全屏",
        "Bring All to Front" => "将全部窗口置于前台",
        "Warp" => "Warp",
        "File" => "文件",
        "Open Recent" => "打开最近项目",
        "Edit" => "编辑",
        "Use Warp's Prompt" => "使用 Warp 提示符",
        "Copy on Select within the Terminal" => "在终端中选中即复制",
        "Synchronize Inputs" => "同步输入",
        "Toggle Mouse Reporting" => "切换鼠标报告",
        "Toggle Scroll Reporting" => "切换滚动报告",
        "Toggle Focus Reporting" => "切换焦点报告",
        "Compact Mode" => "紧凑模式",
        "View" => "视图",
        "Tab" | "tab" => "标签页",
        "AI" => "AI",
        "Blocks" => "块",
        "Drive" => "Drive",
        "Window" => "窗口",
        "Manually Toggle Network Status" => "手动切换网络状态",
        "Create anonymous user" => "创建匿名用户",
        "Send Feedback..." => "发送反馈…",
        "Help" => "帮助",
        "Warp Documentation..." => "Warp 文档…",
        "GitHub Issues..." => "GitHub Issues…",
        "Save New..." => "另存为…",
        "New Terminal Tab" => "新建终端标签页",
        "Reopen closed session" | "Reopen Closed Session" => "重新打开已关闭的会话",
        "Launch Configurations" => "启动配置",
        "Save Current Configuration" => "保存当前配置",
        "Save Configuration" => "保存配置",
        "Open YAML File" => "打开 YAML 文件",
        "Link to Documentation" => "查看文档",
        "Failed to save. A launch configuration with the same name already exists." => {
            "保存失败，已存在同名启动配置。"
        }
        "An issue was encountered while saving." => "保存时出错。",
        "Press enter to use this launch configuration." => "按回车键使用此启动配置。",
        "Enable Shell Debug Mode (-x) for New Sessions" => "为新会话启用 Shell 调试模式 (-x)",
        "Disable Shell Debug Mode (-x) for New Sessions" => "为新会话停用 Shell 调试模式 (-x)",
        "Enable In-band Generators for New Sessions" => "为新会话启用带内生成器",
        "Disable in-band generators for new sessions" => "为新会话停用带内生成器",
        "Enable PTY Recording Mode (warp.pty.recording)" => {
            "启用 PTY 录制模式 (warp.pty.recording)"
        }
        "Disable PTY Recording Mode (warp.pty.recording)" => {
            "停用 PTY 录制模式 (warp.pty.recording)"
        }
        "Show Initialization Block" => "显示初始化块",
        "Hide Initialization Block" => "隐藏初始化块",
        "Show In-band Command Blocks" => "显示带内命令块",
        "Hide In-band Command Blocks" => "隐藏带内命令块",
        "Show Warpified SSH Blocks" => "显示 Warp 化 SSH 块",
        "Hide Warpified SSH Blocks" => "隐藏 Warp 化 SSH 块",
        "Export Default Settings as CSV to home dir" => "将默认设置导出为 CSV 到主目录",

        // Settings navigation and categories.
        "About" => "关于",
        "About Warp Lite" => "关于 Warp Lite",
        "Development build" => "开发版",
        "Unable to open settings file" => "无法打开设置文件",
        "Appearance" => "外观",
        "Style & layout" => "外观与布局",
        "Terminal features" => "终端功能",
        "About & privacy" => "关于和隐私",
        "Features" => "功能",
        "Keyboard shortcuts" => "键盘快捷键",
        "Privacy" => "隐私",
        "Local command history" => "本地命令历史",
        "History search includes commands stored on this device and in your shell history. Hiding secrets in terminal output does not erase existing history." => {
            "历史搜索包含本机和 Shell 保存的命令。遮盖终端输出中的敏感信息不会删除已有历史记录。"
        }
        "Detect sensitive information in terminal blocks. Add regular expressions to match your own patterns." => {
            "检测命令块中的敏感信息。你可以添加正则表达式，自定义匹配规则。"
        }
        "Secret redaction" => "遮盖敏感信息",
        "Secret visual redaction mode" => "敏感信息显示方式",
        "Custom secret redaction" => "自定义遮盖规则",
        "Add regex" => "添加正则表达式",
        "Notify when a command needs your attention to continue" => {
            "命令需要你操作才能继续时通知你"
        }
        "Shared blocks" => "共享块",
        "Scripting" => "脚本",
        "Warp Drive" => "Warp Drive",
        "Warp Agent" => "Warp Agent",
        "Profiles" => "配置文件",
        "Third party CLI agents" => "第三方 CLI Agent",
        "Code" => "代码",
        "Warpify" => "Warpify",
        "Language" => "语言",
        "Themes" => "主题",
        "Icon" => "图标",
        "Tools panel" => "工具面板",
        "Open directory" | "Open Directory" => "打开目录",
        "Hide directory" => "收起目录",
        "Hide global search" => "收起全局搜索",
        "Switch to a terminal tab to open the directory" => "切换到终端标签页后可打开目录",
        "Directory sidebar" => "目录侧栏",
        "Keep the directory sidebar consistent across tabs" => "所有标签页共用目录侧栏的显示状态",
        "Show the file tree in the directory sidebar." => "在目录侧栏中显示文件树。",
        "Show global search in the directory sidebar." => "在目录侧栏中显示全局搜索。",
        "Open configuration file" => "打开配置文件",
        "Tabs panel" => "标签栏",
        "Project explorer unavailable" => "项目资源管理器暂不可用",
        "The Project Explorer requires access to your local workspace, which isn’t supported in remote sessions." => {
            "项目资源管理器需要访问本地工作区，远程会话暂不支持。"
        }
        "The Project Explorer requires access to your local workspace. Open a new session or navigate to an active session to view." => {
            "请新建或切换到本地终端会话，再打开项目资源管理器。"
        }
        "Search directories..." => "搜索目录…",
        "Search branches..." => "搜索分支…",
        "Search environments..." => "搜索环境…",
        ".. (Parent Directory)" => "..（上级目录）",
        "Change working directory" => "切换工作目录",
        "Change git branch" => "切换 Git 分支",
        "View pull request" => "查看拉取请求",
        "View changes" => "查看更改",
        "Requires a local session" => "需要本地会话",
        "Requires the GitHub CLI" => "需要 GitHub CLI",
        "Input" => "输入",
        "Panes" => "窗格",
        "Text" => "文本",
        "Cursor" => "光标",
        "Tabs" => "标签页",
        "Full-screen Apps" => "全屏应用",
        "Search" => "搜索",
        "Search Settings" => "搜索设置",
        "Reset to default" => "重置为默认值",
        "This setting is not synced to your other devices" => "此设置不会同步到其他设备",
        "Choose the language used by Warp Lite's interface." => "选择 Warp Lite 的界面语言。",
        "Choose the language used by Warp's interface." => "选择 Warp 界面使用的语言。",

        "Customize your app icon" => "自定义应用图标",
        "Changing the app icon requires the app to be bundled." => "请在打包后的应用中更改图标。",
        "Show Warp in Dock" => "在程序坞中显示 Warp",
        "Show Warp Lite in Dock" => "在程序坞中显示 Warp Lite",
        "You may need to restart Warp for MacOS to apply the preferred icon style." => {
            "可能需要重新启动应用，macOS 才能显示所选图标。"
        }
        "Click to learn more in docs" => "查看文档",
        "Main Screen" => "主显示器",
        "Custom..." => "自定义…",
        "Bold" => "粗体",
        "None" => "无",
        "Original" => "原版",
        "Classic 1" => "经典 1",
        "Classic 2" => "经典 2",
        "Classic 3" => "经典 3",
        "Aurora" => "极光",
        "Comets" => "彗星",
        "Glass Sky" => "琉璃天空",
        "Glitch" => "故障",
        "Cow" => "奶牛",
        "Glow" => "柔光",
        "Holographic" => "全息",
        "Mono" => "单色",
        "Neon" => "霓虹",
        "Starburst" => "星芒",
        "Sticker" => "贴纸",
        "Open links in desktop app" => "用桌面应用打开链接",
        "Automatically open links in desktop app whenever possible." => {
            "有对应的桌面应用时，自动用它打开链接。"
        }
        "Accept Prompt Suggestion" => "接受提示词建议",
        "Create or Edit Link" => "创建或编辑链接",
        "Home" => "移到行首",
        "End" => "移到行尾",
        "Cursor at Buffer End" => "将光标移到文本末尾",
        "Cursor at Buffer Start" => "将光标移到文本开头",
        "Cut All Left" => "剪切光标左侧的全部文本",
        "De-Select Shell Commands" => "取消选择 Shell 命令",
        "Edit Code Diff" => "编辑代码差异",
        "Edit Requested Command" => "编辑请求的命令",
        "Find in Code Editor" => "在代码编辑器中查找",
        "Find in Notebook" => "在笔记本中查找",
        "Focus Next Match" => "聚焦下一处匹配",
        "Focus Previous Match" => "聚焦上一处匹配",
        "Go to Line" => "跳转到行",
        "Manage profiles" => "管理配置文件",
        "Move to End of Paragraph" => "移到段尾",
        "Move to Line End" => "移到行尾",
        "Move to Line Start" => "移到行首",
        "Move to Start of Paragraph" => "移到段首",
        "Open Settings: Features" => "打开设置：功能",
        "Redo" => "重做",
        "Reset Zoom" => "重置缩放",
        "Run Selected Commands" => "运行所选命令",
        "Sample Process" => "对进程采样",
        "Save Workflow" => "保存工作流",
        "Scroll Down Half a Page (Vim)" => "向下滚动半页（Vim）",
        "Scroll Up Half a Page (Vim)" => "向上滚动半页（Vim）",
        "Select Next Command" => "选择下一条命令",
        "Select Previous Command" => "选择上一条命令",
        "Select Shell Command at Cursor" => "选择光标处的 Shell 命令",
        "Select to End of Paragraph" => "选择到段尾",
        "Select to Start of Paragraph" => "选择到段首",
        "Switch Focus to Left Panel" => "将焦点移到左侧面板",
        "Switch Focus to Right Panel" => "将焦点移到右侧面板",
        "Take Control of Running Command" => "接管运行中的命令",
        "Toggle Case-Sensitive Search" => "切换区分大小写",
        "Toggle Comment" => "切换注释",
        "Toggle Fullscreen" => "切换全屏",
        "Toggle Inline Code Styling" => "切换行内代码样式",
        "Toggle Regular Expression Search" => "切换正则表达式搜索",
        "Toggle Strikethrough Styling" => "切换删除线",
        "Toggle Underline Styling" => "切换下划线",
        "Undo" => "撤销",
        "Warpify Subshell" => "为子 Shell 启用终端集成",
        "[a11y] Set Concise Accessibility Announcements" => "使用简短的辅助功能播报",
        "[a11y] Set Verbose Accessibility Announcements" => "使用详细的辅助功能播报",
        "Start Input at the Top" => "从顶部开始输入",
        "Pin Input to the Top" => "将输入框固定在顶部",
        "Pin Input to the Bottom" => "将输入框固定在底部",
        "Toggle Input Mode (Warp/Classic)" => "切换输入模式（Warp／经典）",
        "Always show tab bar" => "始终显示标签栏",
        "Hide tab bar if fullscreen" => "全屏时隐藏标签栏",
        "Only show tab bar on hover" => "悬停时显示标签栏",
        "Zen mode" => "专注模式",
        "Configure Global Hotkey" => "配置全局快捷键",
        "Shell (PS1)" => "Shell 提示符（PS1）",
        "Transparency is not supported with your graphics drivers." => {
            "当前显卡驱动不支持透明窗口。"
        }
        "The selected graphics settings may not support rendering transparent windows." => {
            "当前图形设置可能不支持透明窗口。"
        }
        "The selected hardware may not support rendering transparent windows." => {
            "当前硬件可能不支持透明窗口。"
        }

        // Common settings controls and appearance labels.
        "Create custom theme" => "创建自定义主题",
        "Theme" => "主题",
        "Font size" => "字体大小",
        "Font family" => "字体",
        "Font weight" => "字体粗细",
        "Line height" => "行高",
        "Opacity" => "不透明度",
        "Blur" => "模糊",
        "Input mode" => "输入模式",
        "Input type" => "输入类型",
        "App icon" => "应用图标",
        "Cursor type" => "光标类型",
        "Bar" => "竖线",
        "Block" => "方块",
        "Underline" => "下划线",
        "Show the tab bar" => "显示标签栏",
        "Always" => "始终",
        "When windowed" => "窗口模式时",
        "Only on hover" => "仅悬停时",
        "Show jump to bottom button" => "显示跳转到底部按钮",
        "Show block dividers" => "显示块分隔线",
        "Dim inactive panes" => "调暗非活动窗格",
        "Focus follows mouse" => "焦点跟随鼠标",
        "Compact mode" => "紧凑模式",
        "Tab indicators" => "标签页指示器",
        "Close button position" => "关闭按钮位置",
        "Vertical tabs" => "垂直标签页",
        "Tab bar position: left sidebar" => "标签栏位置：左侧边栏",
        "Use vertical tab layout" => "使用垂直标签栏布局",
        "Preserve active tab color" => "保留活动标签页颜色",
        "Terminal font" => "终端字体",
        "Notebook font size" => "笔记本字体大小",
        "Ligatures" => "连字",
        "Blinking cursor" => "闪烁光标",
        "Alt screen padding" => "备用屏幕边距",
        "Reset zoom level" => "重置缩放级别",
        "Zoom level" => "缩放级别",
        "Light" => "浅色",
        "Dark" => "深色",
        "Current theme" => "当前主题",
        "Sync with OS" => "与操作系统同步",
        "Automatically switch between light and dark themes when your system does." => {
            "根据系统设置自动切换浅色和深色主题。"
        }
        "Create your own custom theme" => "创建自定义主题",
        "Match terminal" => "与终端一致",
        "View all available system fonts" => "查看所有可用系统字体",
        "Font size (px)" => "字体大小（像素）",
        "Cursor type is disabled in Vim mode" => "Vim 模式下无法设置光标类型",
        "Directory tab colors" => "目录标签页颜色",
        "Add directory color" => "添加目录配色",
        "+ Add directory…" => "+ 添加目录…",
        "Red" => "红色",
        "Green" => "绿色",
        "Yellow" => "黄色",
        "Blue" => "蓝色",
        "Magenta" => "品红色",
        "Cyan" => "青色",
        "Automatically color tabs based on the directory or repo you're working in." => {
            "根据当前目录或仓库自动设置标签页颜色。"
        }
        "Uniform padding (px)" => "统一边距（像素）",
        "Window Opacity:" => "窗口不透明度：",
        "Window Blur Radius:" => "窗口模糊半径：",
        "Show the project explorer / file tree tab in the tools panel." => {
            "在工具面板中显示项目资源管理器／文件树标签页。"
        }
        "Show the agent conversation history tab in the tools panel." => {
            "在工具面板中显示 Agent 会话历史标签页。"
        }
        "Show the global file search tab in the tools panel." => {
            "在工具面板中显示全局文件搜索标签页。"
        }
        "Show the Warp Drive tab in the tools panel." => "在工具面板中显示 Warp Drive 标签页。",
        "When using the vertical tab layout, hide the search bar in the title bar. Search stays available via the command palette and keyboard shortcuts." => {
            "使用垂直标签页布局时，隐藏标题栏中的搜索栏。你仍可通过命令面板和键盘快捷键进行搜索。"
        }
        "Show the latest user prompt instead of the generated conversation title for Oz and third-party agent sessions in vertical tabs." => {
            "在垂直标签页中，为 Oz 和第三方 Agent 会话显示最近的用户提示词，而不是生成的会话标题。"
        }
        "Default (no color)" => "默认（无颜色）",

        "General" => "常规",
        "Session" => "会话",
        "Keys" => "按键",
        "Text Editing" => "文本编辑",
        "Terminal Input" => "终端输入",
        "Terminal" => "终端",
        "Notifications" => "通知",
        "System" => "系统",
        "Open settings file" | "Open Settings File" => "打开设置文件",
        "No settings match your search." => "没有匹配的设置",
        "You may want to try using different keywords or checking for any possible typos." => {
            "请检查拼写或换个关键词试试。"
        }
        "Restore windows, tabs, and panes on startup" => "启动时恢复窗口、标签页和窗格",
        "Show sticky command header" => "滚动时固定命令标题",
        "Show tooltip on click on links" => "点击链接时显示提示",
        "Show warning before quitting/logging out" => "退出或注销前显示警告",
        "Start Warp Lite at login (requires macOS 13+)" => {
            "登录时启动 Warp Lite（需要 macOS 13 或更高版本）"
        }
        "Start Warp at login (requires macOS 13+)" => "登录时启动 Warp（需要 macOS 13 或更高版本）",
        "Start Warp Lite at login" => "登录时启动 Warp Lite",
        "Start Warp at login" => "登录时启动 Warp",
        "Quit when all windows are closed" => "关闭所有窗口后退出",
        "Allowed Values: 1-20" => "允许范围为 1–20",
        "Lines scrolled by mouse wheel interval" => "鼠标滚轮每格滚动行数",
        "Supports floating point values between 1 and 20." => "支持 1 到 20 之间的小数。",
        "Warp Lite is the default terminal" => "Warp Lite 已设为默认终端",
        "Warp is the default terminal" => "Warp 已设为默认终端",
        "Make Warp Lite the default terminal" => "将 Warp Lite 设为默认终端",
        "Make Warp the default terminal" => "将 Warp 设为默认终端",
        "Maximum rows in a block" => "每个命令块的最大行数",
        "Receive desktop notifications from Warp Lite" => "接收 Warp Lite 的桌面通知",
        "Receive desktop notifications from Warp" => "接收 Warp 的桌面通知",
        "Play notification sounds" => "播放通知声音",
        "Default shell for new sessions" => "新会话的默认 Shell",
        "Working directory for new sessions" => "新会话的工作目录",
        "Global hotkey:" => "全局快捷键",
        "Autocomplete quotes, parentheses, and brackets" => "自动补全引号和括号",
        "Error underlining for commands" => "为命令错误添加下划线",
        "Syntax highlighting for commands" => "命令语法高亮",
        "Open completions menu as you type" => "输入时显示补全菜单",
        "Suggest corrected commands" => "建议修正命令",
        "Expand aliases as you type" => "输入时展开别名",
        "Middle-click to paste" => "单击鼠标中键粘贴",
        "Right-click:" => "右键操作",
        "Shift+right-click to open the context menu." => "按住 Shift 并单击右键打开菜单。",
        "Edit code and commands with Vim keybindings" => "使用 Vim 快捷键编辑代码和命令",
        "Set unnamed register as system clipboard" => "将无名寄存器设为系统剪贴板",
        "Show Vim status bar" => "显示 Vim 状态栏",
        "Preserve input focus on block selection" => "选中命令块时保持输入焦点",
        "Show autosuggestion keybinding hint" => "显示自动建议快捷键提示",
        "Show autosuggestion ignore button" => "显示忽略自动建议按钮",
        "Completions open as you type." => "输入时自动打开补全菜单。",
        "Opening the completion menu is unbound." => "尚未设置打开补全菜单的快捷键。",
        "→ accepts autosuggestions." => "按 → 接受自动建议。",
        "Accept Autosuggestion" => "接受自动建议",
        "Open Completions Menu" => "打开补全菜单",
        "Tab key behavior" => "Tab 键操作",
        "Ctrl+Tab behavior:" => "Ctrl+Tab 操作",
        "Enable Mouse Reporting" => "启用鼠标事件报告",
        "Enable Scroll Reporting" => "启用滚动事件报告",
        "Enable Focus Reporting" => "启用焦点事件报告",
        "Use Audible Bell" => "启用响铃",
        "Characters considered part of a word" => "视为单词一部分的字符",
        "Double-click smart selection" => "双击智能选择",
        "Copy on select" => "选中即复制",
        "Clipboard access (OSC 52)" => "剪贴板访问权限（OSC 52）",
        "Controls whether programs running in the terminal can read or write your system clipboard." => {
            "控制终端中的程序能否读写系统剪贴板。"
        }
        "New tab placement" => "新标签页位置",
        "Prefer rendering new windows with integrated GPU (low power)" => {
            "优先使用集成显卡渲染新窗口（低功耗）"
        }
        "Changes will apply to new windows." => "更改对新窗口生效。",
        "Asynchronous find" => "异步查找",
        "Use an improved implementation of find to keep the UI responsive while searching for matches on large outputs." => {
            "在大量输出中查找时保持界面流畅。"
        }
        "Open new windows with custom size" => "使用自定义大小打开新窗口",
        "Columns" => "列数",
        "Rows" => "行数",
        "Tools panel visibility is consistent across tabs" => "所有标签页共用工具面板的显示状态",
        "Project explorer" => "项目资源管理器",
        "Global search" => "全局搜索",
        "Input position" => "输入框位置",
        "Show Jump to Bottom of Block button" => "显示跳转到命令块底部的按钮",
        "Use thin strokes" => "使用细笔画",
        "Enforce minimum contrast" => "保证最低对比度",
        "Show ligatures in terminal" => "在终端中显示连字",
        "Ligatures may reduce performance" => "连字可能影响性能",
        "Tab close button position" => "标签页关闭按钮位置",
        "Show tab indicators" => "显示标签页指示器",
        "Preserve active tab color for new tabs" => "新标签页沿用当前标签页颜色",
        "Show vertical tabs panel in restored windows" => "恢复窗口时展开竖排标签栏",
        "When enabled, reopening or restoring a window opens the vertical tabs panel even if it was closed when the window was last saved." => {
            "即使上次保存窗口时收起了竖排标签栏，恢复窗口时也会展开。"
        }
        "Hide search bar in vertical tab layout" => "使用竖排标签时隐藏搜索栏",
        "Header toolbar layout" => "顶部工具栏布局",
        "Use custom padding in alt-screen" => "自定义全屏应用边距",
        "Adjusts the default zoom level across all windows" => "调整所有窗口的默认缩放级别",
        "Configure keyboard shortcuts" => "配置快捷键",
        "Command" => "命令",
        "Choose how secrets are visually presented in the block list while keeping them searchable. This setting only affects what you see in the block list." => {
            "选择敏感信息在命令块中的显示方式。此设置仅影响显示，仍可搜索原文。"
        }
        "Search tabs..." => "搜索标签页…",
        "New session" => "新会话",
        "No tabs open" => "没有打开的标签页",
        "No tabs match your search." => "没有匹配的标签页",
        "New Group" => "新建分组",
        "Untitled tab" => "未命名标签页",
        "View options" => "视图选项",
        "Tab configs" => "标签页配置",
        "View as" => "显示方式",
        "Tab item" => "标签页内容",
        "Focused session" => "当前会话",
        "Summary" => "摘要",
        "Density" => "密度",
        "Pane title as" => "窗格标题",
        "Command / Conversation" => "命令或会话",
        "Working Directory" | "Working directory" => "工作目录",
        "Branch" => "分支",
        "Additional metadata" => "附加信息",
        "Show" => "显示",
        "Show details on hover" => "悬停时显示详情",
        "Diff stats" => "变更统计",
        "PR link" => "PR 链接",
        "Yes, close" => "确认关闭",
        "Yes, quit" => "确认退出",
        "Don't Save" => "不保存",
        "Show running processes" => "查看运行中的进程",
        "Close pane?" => "关闭窗格？",
        "Close tab?" => "关闭标签页？",
        "Close tabs?" => "关闭这些标签页？",
        "Close window?" => "关闭窗口？",
        "Quit Warp?" => "退出 Warp？",
        "Save changes?" => "保存更改？",
        "A command in this session is still running." => "此会话中仍有命令在运行。",
        "Notify when long-running commands finish" => "长时间运行的命令完成时通知",
        "Minimum duration (seconds)" => "最短运行时间（秒）",
        "When a command takes longer than" => "命令运行超过",
        "seconds to complete" => "秒时通知",
        "Click to set global hotkey" => "点击设置全局快捷键",
        "Autohides on loss of keyboard focus" => "失去键盘焦点时自动隐藏",
        "Window position" => "窗口位置",
        "Display" => "显示器",
        "Width %" => "宽度 %",
        "Height %" => "高度 %",
        "Enable dim inactive panes" => "启用非活动窗格调暗",
        "Disable dim inactive panes" => "关闭非活动窗格调暗",
        "Enable focus follows mouse" => "启用焦点跟随鼠标",
        "Disable focus follows mouse" => "关闭焦点跟随鼠标",
        "Enable block dividers" => "显示命令块分隔线",
        "Disable block dividers" => "隐藏命令块分隔线",
        "Enable vertical tab layout" => "启用竖排标签页",
        "Disable vertical tab layout" => "关闭竖排标签页",
        "Enable completions while typing" => "启用输入时补全",
        "Disable completions while typing" => "关闭输入时补全",

        "New Tab" => "新建标签页",
        "New tab" => "新建标签页",
        "New window" => "新建窗口",
        "Split pane" => "分屏",
        "Rename pane" => "重命名窗格",
        "Reset pane name" => "重置窗格名称",
        "Rename active pane" => "重命名当前窗格",
        "Reset active pane name" => "重置当前窗格名称",
        "Untitled pane" => "未命名窗格",
        "Move to group" => "移至分组",
        "Rename tab" => "重命名标签页",
        "Reset tab name" => "重置标签页名称",
        "Copy tab title" => "复制标签页标题",
        "Copy pane title" => "复制窗格标题",
        "Copy branch" => "复制分支名",
        "Copy pull request link" => "复制拉取请求链接",
        "Move Tab Down" => "向下移动标签页",
        "Move Tab Up" => "向上移动标签页",
        "Move Tab Left" => "向左移动标签页",
        "Move Tab Right" => "向右移动标签页",
        "Close tab" => "关闭标签页",
        "Close Tabs Below" => "关闭下方标签页",
        "Close Tabs to the Right" => "关闭右侧标签页",
        "Close tabs above" => "关闭上方标签页",
        "Close tabs below" => "关闭下方标签页",
        "Close tabs to the left" => "关闭左侧标签页",
        "New tab group" => "新建标签页分组",
        "Pin group" => "固定分组",
        "Unpin group" => "取消固定分组",
        "Move group up" => "上移分组",
        "Move group down" => "下移分组",
        "Move group left" => "左移分组",
        "Move group right" => "右移分组",
        "New group with tab" => "将标签页移至新分组",
        "Remove from group" => "移出分组",
        "Close all tabs in group" => "关闭组内所有标签页",
        "Pin tab" => "固定标签页",
        "Unpin tab" => "取消固定标签页",
        "New tab config" => "新建标签页配置",
        "New worktree config" => "新建工作树配置",
        "Search repos" => "搜索仓库",
        " + Add new repo" => " + 添加仓库",
        "+ Add new repo..." => "+ 添加仓库…",
        "Local Docker Sandbox" => "本地 Docker 沙箱",
        "Make default" => "设为默认",
        "Edit config" => "编辑配置",
        "Open Tab" => "打开标签页",
        "This tab config will be permanently deleted. This action cannot be undone." => {
            "此标签页配置将被永久删除，且无法恢复。"
        }
        "New worktree" => "新建工作树",
        "Select repository" => "选择仓库",
        "Select branch" => "选择分支",
        "Fetching branches…" => "正在获取分支…",
        "Autogenerate worktree branch name" | "Auto-generate worktree branch name" => {
            "自动生成工作树分支名"
        }
        "Worktree branch name" => "工作树分支名",
        "Name can only contain letters, numbers, hyphens, and underscores" => {
            "分支名只能包含英文字母、数字、连字符和下划线"
        }
        "Create your first tab config" => "创建第一个标签页配置",
        "Session type" => "会话类型",
        "Select directory" => "选择目录",
        "Select a git repository to enable worktree support" => "选择 Git 仓库后即可使用工作树",
        "Automatically create a worktree when opening a new tab" => "新建标签页时自动创建工作树",
        "You must select that you want to automatically create a worktree in order to select this" => {
            "请先启用自动创建工作树"
        }
        "Get Warping" => "开始使用",
        "Save as new config" => "保存为新配置",
        "Close panel" => "关闭面板",
        "Open link" => "打开链接",
        "Clear Blocks" => "清空命令块",
        "Copy right prompt" => "复制右侧提示符",
        "Edit prompt" | "Edit Prompt" => "编辑提示符",
        "Warp terminal prompt" => "Warp 终端提示符",
        "Shell prompt (PS1)" => "Shell 提示符（PS1）",
        "Same line prompt" => "提示符与命令同一行",
        "Separator" => "分隔符",
        "Restore default" => "恢复默认设置",
        "Save changes" => "保存更改",
        "User" => "用户",
        "Host" => "主机",
        "Python Virtualenv" => "Python 虚拟环境",
        "Conda Environment" => "Conda 环境",
        "Node.js Version" => "Node.js 版本",
        "Date" => "日期",
        "Time (12-hour format)" => "时间（12 小时制）",
        "Time (24-hour format)" => "时间（24 小时制）",
        "Git Branch" => "Git 分支",
        "Git Branch Status" => "Git 分支状态",
        "Git Diff Stats" => "Git 变更统计",
        "Kubernetes Context" => "Kubernetes 上下文",
        "Svn Branch" => "SVN 分支",
        "Svn Uncommitted File Count" => "SVN 未提交文件数",
        "Remote Login" => "远程登录",
        "subshell" => "子 Shell",
        "Re-arrange toolbar items" => "调整工具栏布局",
        "Left Option key is Meta" => "将左 Option 键用作 Meta 键",
        "Right Option key is Meta" => "将右 Option 键用作 Meta 键",
        "Left Alt key is Meta" => "将左 Alt 键用作 Meta 键",
        "Right Alt key is Meta" => "将右 Alt 键用作 Meta 键",
        "Enable reopening of closed sessions" => "允许重新打开已关闭的会话",
        "Grace period (seconds)" => "保留时间（秒）",
        "Home directory" => "主目录",
        "Previous session's directory" => "上次会话的目录",
        "Custom directory" => "自定义目录",
        "Advanced" => "高级",
        "Executable path" => "可执行文件路径",
        "Directory path" => "目录路径",
        "Custom" => "自定义",
        "Deny" => "拒绝",
        "Write only" => "仅写入",
        "Read and write" => "读取和写入",
        "Open the context menu" => "打开右键菜单",
        "Paste from the clipboard" => "从剪贴板粘贴",
        "Open completions menu" => "打开补全菜单",
        "Accept autosuggestion" => "接受自动建议",
        "User defined" => "自定义",
        "Activate previous/next tab" => "切换到上一个或下一个标签页",
        "Cycle most recent session" => "按最近使用顺序切换会话",
        "Cycle most recent tab" => "按最近使用顺序切换标签页",
        "Disabled" => "已禁用",
        "Dedicated hotkey window" => "专用快捷键窗口",
        "Show/hide all windows" => "显示或隐藏所有窗口",
        "After all tabs" => "所有标签页之后",
        "After current tab" => "当前标签页之后",
        "Pin to top" => "固定在顶部",
        "Pin to bottom" => "固定在底部",
        "Pin to left" => "固定在左侧",
        "Pin to right" => "固定在右侧",
        "Active Screen" => "当前屏幕",
        "Pin to the bottom (Warp mode)" => "固定在底部（Warp 模式）",
        "Pin to the top (Reverse mode)" => "固定在顶部（反向模式）",
        "Start at the top (Classic mode)" => "从顶部开始（经典模式）",
        "Never" => "从不",
        "On low-DPI displays" => "在低 DPI 显示器上",
        "On high-DPI displays" => "在高 DPI 显示器上",
        "Only for named colors" => "仅限命名颜色",
        "Left" => "左侧",
        "Right" => "右侧",
        "Normal" => "常规",
        "Regex pattern" => "正则表达式",
        "Invalid regex" => "正则表达式无效",
        "Name (optional)" => "名称（可选）",
        "Add regex pattern" => "添加正则表达式",
        "Recommended" => "推荐规则",
        "Add all" => "全部添加",
        "Asterisks" => "星号",
        "Strikethrough" => "删除线",
        "Always show secrets" => "始终显示敏感信息",
        "Use regex to define additional secrets or data you'd like to redact. This will take effect when the next command runs. You can use the inline (?i) flag as a prefix to your regex to make it case-insensitive." => {
            "用正则表达式指定要遮盖的内容，从下一条命令起生效。在表达式前加上 (?i) 可忽略大小写。"
        }
        "e.g. \"Google API Key\"" => "例如“Google API 密钥”",

        "Requires the GitHub CLI to be installed and authenticated" => "需安装 GitHub CLI 并登录",
        "Some features may be unavailable offline" => "离线时部分功能可能不可用",
        "Open tab configs menu" | "Open Tab Configs Menu" => "打开标签页配置菜单",
        "Reset font size to default" | "Reset Font Size to Default" => "恢复默认字号",
        "Reset zoom level to default" | "Reset Zoom Level to Default" => "恢复默认缩放级别",
        "Toggle sticky command header" | "Toggle Sticky Command Header" => "切换固定命令标题",
        "Open keybindings editor" | "Open Keybindings Editor" => "打开快捷键编辑器",
        "Rename the current pane" | "Rename the Current Pane" => "重命名当前窗格",
        "Rename the current tab" | "Rename the Current Tab" => "重命名当前标签页",

        // Common dialog and command-palette labels.
        "Cancel" => "取消",
        "Open" => "打开",
        "Remove" => "删除",
        "Save" => "保存",
        "Done" => "完成",
        "Close" => "关闭",
        "Delete" => "删除",
        "Update" => "更新",
        "Create" => "创建",
        "Add" => "添加",
        "Rename" => "重命名",
        "Copy" => "复制",
        "Paste" => "粘贴",
        "Cut" => "剪切",
        "Select all" | "Select All" => "全选",
        "Search by name or keys" => "按名称或按键搜索",
        "Search by name or by keys (ex. \"cmd d\")" => "按名称或按键搜索（例如“cmd d”）",
        "Keybinding" => "键绑定",
        "Change keybinding" => "更改键绑定",
        "Open file" => "打开文件",
        "New file" => "新建文件",
        "Open in external editor" => "用外部编辑器打开",
        "Open in new tab" => "在新标签页中打开",
        "Open in new pane" => "在新窗格中打开",
        "cd to directory" => "切换到此目录",
        "Reveal in Finder" => "在访达中显示",
        "Reveal in Explorer" => "在资源管理器中显示",
        "Reveal in file manager" => "在文件管理器中显示",
        "Insert relative path" => "插入相对路径",
        "Copy relative path" => "复制相对路径",
        "Open repository" | "Open Repository" => "打开仓库",
        "Open in Warp" => "在 Warp 中打开",
        "Open in editor" => "在编辑器中打开",
        "Copy link" => "复制链接",
        "Copy path" => "复制路径",
        "Copy URL" => "复制 URL",
        "Learn more" => "了解更多",
        "Get started" => "开始使用",
        "Finish" => "完成",
        "Dismiss" => "忽略",
        "Reset" => "重置",
        "Settings" => "设置",
        "Documentation" => "文档",
        "Feedback" => "反馈",
        "What's new" => "最新动态",
        "View Warp logs" | "View Warp Logs" => "查看 Warp 日志",
        "Switch team" => "切换团队",
        "Upgrade" => "升级",
        "Close other tabs" | "Close Other Tabs" => "关闭其他标签页",
        "Ungroup tabs" => "取消标签页分组",
        "New tab in group" => "在组中创建新标签页",
        "Copy output" => "复制输出",
        "Copy filtered output" => "复制筛选后的输出",
        "Copy prompt" => "复制提示符",
        "Copy working directory" => "复制工作目录",
        "Copy git branch" | "Copy Git Branch" => "复制 Git 分支",
        "Split pane right" | "Split Pane Right" => "向右分屏",
        "Split pane left" | "Split Pane Left" => "向左分屏",
        "Split pane down" | "Split Pane Down" => "向下分屏",
        "Split pane up" | "Split Pane Up" => "向上分屏",
        "Maximize pane" => "放大窗格",
        "Restore pane" => "还原窗格",
        "Close pane" => "关闭窗格",
        "Command search" => "命令搜索",
        "AI command search" => "AI 命令搜索",
        "More actions..." => "更多操作…",
        "Bookmark block" => "为命令块添加书签",
        "Remove bookmark" => "移除书签",
        "Jump to the bottom of this block" => "跳到命令块底部",
        "Lock scrolling at bottom of block" => "跟随最新输出滚动",
        "Save as workflow" | "Save as Workflow" => "保存为工作流",
        "Blocks containing secrets cannot be saved." => "无法保存含有敏感信息的命令块。",
        "Toggle block filter" => "切换块筛选",
        "Toggle bookmark" => "切换书签",
        "Insert into input" => "插入到输入框",
        "Show in Warp Drive" => "在 Warp Drive 中显示",
        "Copy as Markdown" => "复制为 Markdown",
        "Save as markdown file" => "保存为 Markdown 文件",
        "Attach to active session" => "附加到当前会话",
        "Copy plan ID" => "复制计划 ID",
        "No conversations yet" => "暂无会话",
        "No results found" => "未找到结果",
        "No matches found." => "未找到匹配项",
        "Current" => "当前会话",
        "Press enter to launch this session." => "按回车键启动此会话。",
        "Press enter to navigate to this session." => "按回车键切换到此会话。",
        "Press Enter to navigate to this directory" => "按回车键切换到此目录",
        "Press Enter to open this file" => "按回车键打开此文件",
        "Install nvm" => "安装 nvm",
        "Install nvm to enable version switching" => "安装 nvm 以切换版本",
        "This menu helps you switch between Node.js versions — but it requires nvm to be installed." => {
            "安装 nvm 后，即可在这里切换 Node.js 版本。"
        }
        "No node versions installed" => "尚未安装 Node.js",
        "Try installing versions with nvm" => "可通过 nvm 安装所需版本",
        "Installed" => "已安装",
        "Running..." => "正在运行…",
        "Completed over 1 hour ago" => "已完成超过 1 小时",
        "No timestamp found" => "无时间记录",
        "Empty Session" => "空会话",
        "No results found." => "未找到结果。",
        "All" => "全部",
        "Last 24 hours" => "过去 24 小时",
        "Past 3 days" => "过去 3 天",
        "Last week" => "过去一周",
        "Pull Request" => "拉取请求",
        "GitHub Pull Request" => "GitHub 拉取请求",
        "Plan" => "计划",
        "Screenshot" => "截图",

        "Open folder" => "打开文件夹",
        "Show in Finder" => "在访达中显示",
        "Show containing folder" => "显示所在文件夹",
        "Click" => "单击",
        "Reveal secret" => "显示敏感信息",
        "Hide secret" => "隐藏敏感信息",
        "Copy secret" => "复制敏感信息",
        "You enabled mouse reporting." => "已启用鼠标事件报告。",
        "You disabled mouse reporting." => "已关闭鼠标事件报告。",
        "You enabled synchronized inputs in this tab." => "已在当前标签页的所有窗格中同步输入。",
        "You disabled synchronized inputs in this tab." => "已停止在当前标签页同步输入。",
        "You enabled synchronized inputs in all tabs." => "已在所有标签页的所有窗格中同步输入。",
        "You disabled synchronized inputs in all tabs." => "已停止在所有标签页同步输入。",
        "Disabled all synchronized inputs." => "已停止所有窗格的同步输入。",
        "Stop Synchronizing Any Panes" => "停止所有窗格的同步输入",
        "Toggle Synchronizing All Panes in Current Tab" => "切换当前标签页所有窗格的同步输入",
        "Toggle Synchronizing All Panes in All Tabs" => "切换所有标签页所有窗格的同步输入",
        "Close Current Session" => "关闭当前会话",
        "Switch panes left" | "Switch Panes Left" => "切换到左侧窗格",
        "Switch panes right" | "Switch Panes Right" => "切换到右侧窗格",
        "Switch panes up" | "Switch Panes Up" => "切换到上方窗格",
        "Switch panes down" | "Switch Panes Down" => "切换到下方窗格",
        "Resize pane > Move divider left" | "Resize Pane > Move Divider Left" => {
            "调整窗格大小 > 向左移动分隔线"
        }
        "Resize pane > Move divider right" | "Resize Pane > Move Divider Right" => {
            "调整窗格大小 > 向右移动分隔线"
        }
        "Resize pane > Move divider up" | "Resize Pane > Move Divider Up" => {
            "调整窗格大小 > 向上移动分隔线"
        }
        "Resize pane > Move divider down" | "Resize Pane > Move Divider Down" => {
            "调整窗格大小 > 向下移动分隔线"
        }
        "Toggle Maximize Active Pane" => "放大或还原当前窗格",
        "Activate previous pane" | "Activate Previous Pane" => "切换到上一个窗格",
        "Activate next pane" | "Activate Next Pane" => "切换到下一个窗格",
        "Activate previous tab" | "Activate Previous Tab" => "切换到上一个标签页",
        "Activate next tab" | "Activate Next Tab" => "切换到下一个标签页",
        "Switch to 1st tab" | "Switch to 1st Tab" => "切换到第 1 个标签页",
        "Switch to 2nd tab" | "Switch to 2nd Tab" => "切换到第 2 个标签页",
        "Switch to 3rd tab" | "Switch to 3rd Tab" => "切换到第 3 个标签页",
        "Switch to 4th tab" | "Switch to 4th Tab" => "切换到第 4 个标签页",
        "Switch to 5th tab" | "Switch to 5th Tab" => "切换到第 5 个标签页",
        "Switch to 6th tab" | "Switch to 6th Tab" => "切换到第 6 个标签页",
        "Switch to 7th tab" | "Switch to 7th Tab" => "切换到第 7 个标签页",
        "Switch to 8th tab" | "Switch to 8th Tab" => "切换到第 8 个标签页",
        "Switch to last tab" | "Switch to Last Tab" => "切换到最后一个标签页",
        "Cycle current tab color" | "Cycle Current Tab Color" => "切换当前标签页颜色",
        "Create new tab group" | "Create New Tab Group" => "新建标签页分组",
        "Create group from tabs" => "将所选标签页编为一组",
        "Create tab group from active or selected tab(s)"
        | "Create Tab Group From Active or Selected Tab(s)" => "用当前或选中的标签页创建分组",
        "Remove active or selected tab(s) from group"
        | "Remove Active or Selected Tab(s) From Group" => "将当前或选中的标签页移出分组",
        "Pin current tab" | "Pin Current Tab" => "固定当前标签页",
        "Unpin current tab" | "Unpin Current Tab" => "取消固定当前标签页",
        "Pin current tab group" | "Pin Current Tab Group" => "固定当前标签页分组",
        "Unpin current tab group" | "Unpin Current Tab Group" => "取消固定当前标签页分组",
        "Increase zoom level" | "Increase Zoom Level" => "放大界面",
        "Decrease zoom level" | "Decrease Zoom Level" => "缩小界面",
        "Increase font size" | "Increase Font Size" => "增大字号",
        "Decrease font size" | "Decrease Font Size" => "减小字号",
        "Open theme picker" | "Open Theme Picker" => "打开主题选择器",
        "Alternate terminal paste" => "使用备用方式粘贴到终端",
        "Cancel active process" | "Cancel Active Process" => "中断当前进程",
        "Copy text or cancel active process" => "复制文本或中断当前进程",
        "Focus terminal input" | "Focus Terminal Input" => "聚焦终端输入框",
        "Reinput selected commands" | "Reinput Selected Commands" => "重新输入所选命令",
        "Reinput selected commands as root" | "Reinput Selected Commands as Root" => {
            "以 root 身份重新输入所选命令"
        }
        "Select the closest bookmark up" | "Select the Closest Bookmark Up" => "选中上一个书签",
        "Select the closest bookmark down" | "Select the Closest Bookmark Down" => "选中下一个书签",
        "Open block context menu" | "Open Block Context Menu" => "打开命令块右键菜单",
        "Move cursor one word to the left within an executing command"
        | "Move Cursor One Word to the Left Within an Executing Command" => {
            "执行命令时将光标左移一个单词"
        }
        "Move cursor one word to the right within an executing command"
        | "Move Cursor One Word to the Right Within an Executing Command" => {
            "执行命令时将光标右移一个单词"
        }
        "Move cursor home within an executing command"
        | "Move Cursor Home Within an Executing Command" => "执行命令时将光标移至行首",
        "Move cursor end within an executing command"
        | "Move Cursor End Within an Executing Command" => "执行命令时将光标移至行尾",
        "Delete word left within an executing command"
        | "Delete Word Left Within an Executing Command" => "执行命令时删除左侧单词",
        "Delete to line start within an executing command"
        | "Delete to Line Start Within an Executing Command" => "执行命令时删除到行首",
        "Delete to line end within an executing command"
        | "Delete to Line End Within an Executing Command" => "执行命令时删除到行尾",
        "Backward tabulation within an executing command"
        | "Backward Tabulation Within an Executing Command" => "执行命令时反向制表",
        "Select previous block" | "Select Previous Block" => "选中上一个命令块",
        "Select next block" | "Select Next Block" => "选中下一个命令块",
        "Bookmark selected block" | "Bookmark Selected Block" => "为所选命令块添加书签",
        "Find within selected block" | "Find Within Selected Block" => "在所选命令块中查找",
        "Copy command and output" | "Copy Command and Output" => "复制命令和输出",
        "Copy command output" | "Copy Command Output" => "复制命令输出",
        "Copy commands" => "复制多条命令",
        "Find within block" => "在命令块中查找",
        "Find within blocks" => "在所选命令块中查找",
        "Scroll to top of block" => "滚动到命令块顶部",
        "Scroll to bottom of block" => "滚动到命令块底部",
        "Scroll to top of blocks" => "滚动到所选命令块顶部",
        "Scroll to bottom of blocks" => "滚动到所选命令块底部",
        "Copy command" | "Copy Command" => "复制命令",
        "Scroll terminal output up one line" | "Scroll Terminal Output Up One Line" => {
            "向上滚动一行终端输出"
        }
        "Scroll terminal output down one line" | "Scroll Terminal Output Down One Line" => {
            "向下滚动一行终端输出"
        }
        "Scroll terminal output up one page" | "Scroll Terminal Output Up One Page" => {
            "向上滚动一页终端输出"
        }
        "Scroll terminal output down one page" | "Scroll Terminal Output Down One Page" => {
            "向下滚动一页终端输出"
        }
        "Scroll to top of selected block" | "Scroll to Top of Selected Block" => {
            "滚动到所选命令块顶部"
        }
        "Scroll to bottom of selected block" | "Scroll to Bottom of Selected Block" => {
            "滚动到所选命令块底部"
        }
        "Select all blocks" | "Select All Blocks" => "选中所有命令块",
        "Expand selected blocks above" | "Expand Selected Blocks Above" => "向上扩展命令块选区",
        "Expand selected blocks below" | "Expand Selected Blocks Below" => "向下扩展命令块选区",
        "Insert Command Correction" => "插入修正后的命令",
        "Toggle block filter on selected or last block"
        | "Toggle Block Filter on Selected or Last Block" => "切换所选或最后一个命令块的输出筛选",
        "Toggle Sticky Command Header in Active Pane" => "切换当前窗格的命令标题吸顶显示",
        "Toggle PTY Recording for Session" => "切换当前会话的 PTY 录制",
        "Clear screen" | "Clear Screen" => "清屏",
        "History Search" => "搜索历史记录",
        "(Experimental) Toggle classic completions mode" => "切换经典补全模式（实验性）",
        "Select one word to the left" | "Select One Word to the Left" => "向左选择一个单词",
        "Select one word to the right" | "Select One Word to the Right" => "向右选择一个单词",
        "Select one character to the left" | "Select One Character to the Left" => {
            "向左选择一个字符"
        }
        "Select one character to the right" | "Select One Character to the Right" => {
            "向右选择一个字符"
        }
        "Select to start of line" | "Select to Start of Line" => "选择到行首",
        "Copy and clear selected lines" | "Copy and Clear Selected Lines" => "复制并清除选中行",
        "Add selection for next occurrence" | "Add Selection for Next Occurrence" => {
            "加选下一个匹配项"
        }
        "Select To Line End" => "选择到行尾",
        "Select To Line Start" => "选择到行首",
        "Move to start of line" | "Move to Start of Line" => "移至行首",
        "Move cursor to the bottom" | "Move Cursor to the Bottom" => "将光标移至底部",
        "Move cursor to the top" | "Move Cursor to the Top" => "将光标移至顶部",
        "Select and move to the top" | "Select and Move to the Top" => "选择到顶部",
        "Select and move to the bottom" | "Select and Move to the Bottom" => "选择到底部",
        "Move forward one word" => "向前移动一个单词",
        "Move backward one word" => "向后移动一个单词",
        "Move to the start of the paragraph" | "Move to the Start of the Paragraph" => "移至段首",
        "Move to the end of the paragraph" | "Move to the End of the Paragraph" => "移至段尾",
        "Move to the start of the buffer" | "Move to the Start of the Buffer" => "移至输入开头",
        "Move to the end of the buffer" | "Move to the End of the Buffer" => "移至输入末尾",
        "Remove the previous character" | "Remove the Previous Character" => "删除前一个字符",
        "Cut word left" | "Cut Word Left" => "剪切左侧单词",
        "Cut word right" | "Cut Word Right" => "剪切右侧单词",
        "Clear selected lines" | "Clear Selected Lines" => "清除选中行",
        "Cut all right" | "Cut All Right" => "剪切右侧全部内容",
        "Delete all right" | "Delete All Right" => "删除右侧全部内容",
        "Delete all left" | "Delete All Left" => "删除左侧全部内容",
        "Insert newline" | "Insert Newline" => "插入换行符",
        "Fold selected ranges" | "Fold Selected Ranges" => "折叠选中区域",
        "Insert last word of previous command" | "Insert Last Word of Previous Command" => {
            "插入上一条命令的最后一个单词"
        }
        "Move Backward One Word" => "向后移动一个单词",
        "Move Forward One Word" => "向前移动一个单词",
        "Move Backward One Subword" => "向后移动一个子词",
        "Move Forward One Subword" => "向前移动一个子词",
        "Select one subword to the left" | "Select One Subword to the Left" => "向左选择一个子词",
        "Select one subword to the right" | "Select One Subword to the Right" => "向右选择一个子词",
        "Inspect Command" => "检查命令",
        "Clear command editor" | "Clear Command Editor" => "清空命令输入框",
        "Add cursor above" | "Add Cursor Above" => "在上方添加光标",
        "Add cursor below" | "Add Cursor Below" => "在下方添加光标",
        "Insert non-expanding space" | "Insert Non-Expanding Space" => "插入不触发展开的空格",
        "Exit Vim insert mode" | "Exit Vim Insert Mode" => "退出 Vim 插入模式",

        // Command palette and keybinding descriptions.
        "New File" => "新建文件",
        "Switch to next tab" | "Switch to Next Tab" => "切换到下一个标签页",
        "Switch to previous tab" | "Switch to Previous Tab" => "切换到上一个标签页",
        "Create New Window" => "新建窗口",
        "Zoom In" => "放大",
        "Zoom Out" => "缩小",
        "Create new tab" | "Create New Tab" => "新建标签页",
        "Create a new team notebook" => "新建团队笔记本",
        "Create a new personal notebook" => "新建个人笔记本",
        "Create a new team workflow" => "新建团队工作流",
        "Create a new personal workflow" => "新建个人工作流",
        "Create a new team folder" => "新建团队文件夹",
        "Create a new personal folder" => "新建个人文件夹",
        "Open Left Panel" => "打开左侧面板",
        "Toggle code review" => "切换代码审查",
        "Toggle Code Review" => "切换代码审查",
        "Toggle vertical tabs panel" => "切换垂直标签页面板",
        "Toggle Vertical Tabs Panel" => "切换垂直标签页面板",
        "Left Panel: Project explorer" | "Left Panel: Project Explorer" => {
            "左侧面板：项目资源管理器"
        }
        "Left Panel: Agent conversations" => "左侧面板：Agent 会话",
        "Left Panel: Global search" | "Left Panel: Global Search" => "左侧面板：全局搜索",
        "Toggle hidden files in Project Explorer" | "Toggle Hidden Files in Project Explorer" => {
            "切换项目资源管理器中的隐藏文件"
        }
        "Left Panel: Warp Drive" => "左侧面板：Warp Drive",
        "Toggle project explorer" | "Toggle Project Explorer" => "切换项目资源管理器",
        "Project Explorer" => "项目资源管理器",
        "Open global search" | "Open Global Search" => "打开全局搜索",
        "Global Search" => "全局搜索",
        "Toggle Warp Drive" => "切换 Warp Drive",
        "Toggle Agent conversation list view" => "切换 Agent 会话列表",
        "Agent conversation list view" => "Agent 会话列表",
        "Close focused panel" | "Close Focused Panel" => "关闭当前面板",
        "Toggle command palette" | "Toggle Command Palette" => "切换命令面板",
        "Command Palette" => "命令面板",
        "Move tab left" => "向左移动标签页",
        "Move tab right" => "向右移动标签页",
        "Close Window" => "关闭窗口",
        "Close tabs to the right" => "关闭右侧标签页",
        "Toggle navigation palette" | "Toggle Navigation Palette" => "切换导航面板",
        "Navigation Palette" => "导航面板",
        "Create new team environment variables" => "新建团队环境变量",
        "Create new personal environment variables" => "新建个人环境变量",
        "Create a new personal prompt" => "新建个人提示词",
        "Create a new team prompt" => "新建团队提示词",
        "Copy current path" | "Copy Current Path" => "复制当前路径",
        "Open MCP Servers" => "打开 MCP 服务器",
        "Open Settings" => "打开设置",
        "Appearance..." => "外观…",
        "View Shared Blocks..." => "查看共享块…",
        "Configure Keyboard Shortcuts..." => "配置键盘快捷键…",
        "About Warp" => "关于 Warp",
        "Open Settings: Appearance" => "打开设置：外观",
        "Open Settings: Keyboard Shortcuts" => "打开设置：键盘快捷键",
        "Open Settings: About" => "打开设置：关于",
        "Open Settings: Privacy" => "打开设置：隐私",
        "Send feedback (opens external link)" => "发送反馈（打开外部链接）",
        "View user docs (opens external link)" => "查看用户文档（打开外部链接）",
        "View privacy policy (opens external link)"
        | "View Privacy Policy (Opens External Link)" => "查看隐私政策（打开外部链接）",
        "Invite People..." => "邀请他人…",
        "Close the current tab" | "Close the Current Tab" => "关闭当前标签页",
        "Turn notifications on" | "Turn Notifications On" => "开启通知",
        "Turn notifications off" | "Turn Notifications Off" => "关闭通知",
        "Launch configuration palette" | "Launch Configuration Palette" => "启动配置面板",
        "Toggle Files Palette" => "切换文件面板",
        "Save new launch configuration" | "Save New Launch Configuration" => "保存新的启动配置",
        "Search Warp Drive" => "搜索 Warp Drive",
        "Toggle Warp AI" => "切换 Warp AI",
        "Write current codebase index snapshot" => "写入当前代码库索引快照",
        "Initiate project for warp" => "为 Warp 初始化项目",
        "Add current folder as project" => "将当前文件夹添加为项目",
        "Selected block" => "选中块",
        "Move cursor up" | "Move Cursor Up" => "向上移动光标",
        "Move cursor down" | "Move Cursor Down" => "向下移动光标",
        "Move cursor left" | "Move Cursor Left" => "向左移动光标",
        "Move cursor right" | "Move Cursor Right" => "向右移动光标",
        "Move to beginning of line" => "移动到行首",
        "Move to end of line" | "Move to End of Line" => "移动到行尾",
        "Select up" | "Select Up" => "向上选择",
        "Select down" | "Select Down" => "向下选择",
        "Select left" => "向左选择",
        "Select right" => "向右选择",
        "Select line up" => "向上选择一行",
        "Select line down" => "向下选择一行",
        "Select to beginning of line" => "选择到行首",
        "Select to end of line" | "Select to End of Line" => "选择到行尾",
        "Move word left" => "向左移动一个单词",
        "Move word right" => "向右移动一个单词",
        "Select word left" => "向左选择一个单词",
        "Select word right" => "向右选择一个单词",
        "Delete word left" | "Delete Word Left" => "删除左侧单词",
        "Delete word right" | "Delete Word Right" => "删除右侧单词",
        "Delete to beginning of line" => "删除到行首",
        "Delete to end of line" => "删除到行尾",
        "Move to beginning of buffer" => "移动到文本开头",
        "Move to end of buffer" => "移动到文本末尾",
        "Select to beginning of buffer" => "选择到文本开头",
        "Select to end of buffer" => "选择到文本末尾",
        "Backspace" => "退格",
        "Enter" => "回车",
        "Indent" => "增加缩进",
        "Unindent" => "减少缩进",
        "Fold" => "折叠",
        "Unfold" => "展开",
        "Open command palette" => "打开命令面板",
        "Another command also uses this shortcut" => "其他命令也在使用此快捷键",
        "This shortcut conflicts with other keybinds" => "此快捷键与其他键绑定冲突",
        "Add your own custom keybindings to existing actions below." => {
            "在下方为已有操作添加自定义键绑定。"
        }
        "Press new keyboard shortcut" => "按下新的键盘快捷键",
        "Use" => "使用",
        "to reference these keybindings in a side pane at anytime." => {
            "可随时在侧边面板中查看这些键绑定。"
        }
        "Default" => "默认",
        "Clear" => "清除",

        // Search filters and search-surface copy.
        "Find" => "查找",
        "Find in Terminal" => "在终端中查找",
        "Find the next occurrence of your search query"
        | "Find the Next Occurrence of Your Search Query" => "查找下一个匹配项",
        "Find the previous occurrence of your search query"
        | "Find the Previous Occurrence of Your Search Query" => "查找上一个匹配项",
        "Find in selected block" => "仅在选中的命令块中查找",
        "Filter block output" => "筛选命令块输出",
        "Invert filter" => "反向筛选",
        "Clear filter" => "清除筛选",
        "Show context lines around matches" => "显示匹配行的上下文",
        "Type searched phrase." => "输入要查找的内容。",
        "Press escape to quit" => "按 Esc 退出",
        "Press escape to quit, use enter and shift-enter to navigate between matches"
        | "Use enter and shift-enter to navigate between matches. Escape to quit." => {
            "按 Enter 查找下一项，Shift+Enter 查找上一项，Esc 退出。"
        }
        "Regex toggle" | "Toggle Regex" => "使用正则表达式",
        "Case sensitive search" | "Toggle Case Sensitivity" => "区分大小写",
        "Scanning..." => "正在查找…",
        "Searching…" => "正在搜索…",
        "Loading..." => "正在加载…",
        "No results" | "No results." => "未找到结果",
        "Ignore this suggestion" => "忽略此建议",
        "No suggestions" => "暂无建议",
        "Suggestion:" => "建议",
        "Selected:" => "已选择",
        "Closed suggestions." => "已关闭建议菜单。",
        "Command suggestions." => "命令建议。",
        "Navigate with tab and shift-tab, and confirm with enter. Execute selected command \
            with command + enter. Esc leaves the suggestions menu." => {
            "按 Tab 或 Shift+Tab 切换建议，Enter 确认，Command+Enter 执行选中的命令，Esc 关闭菜单。"
        }
        "Run the following command to generate variants:" => "运行以下命令生成候选项",
        "Run command" => "运行命令",
        "Command pending..." => "正在等待命令结果…",
        "Command failed" => "命令执行失败",
        "Command returned no results" => "命令没有返回结果",
        "Search in files" => "在文件中搜索",
        "Search in files across your current directories." => "搜索当前目录下的文件内容。",
        "No results found. Review your gitignore files." => {
            "未找到结果。请检查 .gitignore 中的排除规则。"
        }
        "The result set only contains a subset of all matches. Be more specific in your search to narrow down results." => {
            "仅显示部分匹配项。请缩小搜索范围。"
        }
        "Global search unavailable" => "全局搜索不可用",
        "Global search requires access to your local workspace. Open a new session or navigate to an active session to view." => {
            "全局搜索需要访问本地工作区。请新建会话或切换到已有会话。"
        }
        "Global search isn't available for this remote session." => "此远程会话不支持全局搜索。",
        "Connecting to remote session" => "正在连接远程会话",
        "Global search will be available once the connection is ready." => {
            "连接成功后即可使用全局搜索。"
        }
        "Global search doesn't currently work in Git Bash or WSL." => {
            "Git Bash 和 WSL 暂不支持全局搜索。"
        }
        "Search for a command" => "搜索命令",
        "Search your history, workflows, and more" => "搜索历史记录、工作流等内容",
        "Show History" => "显示历史记录",
        "Result executed" => "已执行所选命令",
        "Press Cmd-Up to navigate to the command's output." => "按 ⌘↑ 跳到命令输出。",
        "Result accepted." => "已填入所选命令。",
        "You can edit the command here before pressing Enter to execute it." => {
            "可以先编辑命令，再按回车键执行。"
        }
        "Use Up and Down to browse history, Enter to insert the selected command, and Escape to close." => {
            "按上下方向键浏览历史记录，按回车键填入所选命令，按 Esc 关闭。"
        }
        "Search history" => "搜索历史记录",
        "History item:" => "历史命令",
        "Selected" => "已选择",
        "Error finding results" => "搜索失败",
        "Search workflows" => "搜索工作流",
        "Search prompts" => "搜索提示词",
        "Search notebooks" => "搜索笔记本",
        "Search plans" => "搜索计划",
        "e.g. replace string in file" => "例如：替换文件中的字符串",
        "Search actions" => "搜索操作",
        "Search sessions" => "搜索会话",
        "Running" => "运行中",
        "Completed" => "已完成",
        "Exit code" => "退出码",
        "Search tabs" => "搜索标签页",
        "Search conversations" => "搜索会话",
        "Search launch configurations" => "搜索启动配置",
        "Search objects in drive" => "搜索 Drive 中的对象",
        "Search environment variables" => "搜索环境变量",
        "Search prompt history" => "搜索提示词历史",
        "Search files" => "搜索文件",
        "Search commands" => "搜索命令",
        "Search blocks" => "搜索块",
        "Search code symbols" => "搜索代码符号",
        "Search AI rules" => "搜索 AI 规则",
        "Search code repos" => "搜索代码仓库",
        "Search diff sets" => "搜索差异集",
        "Search static slash commands" => "搜索静态斜杠命令",
        "Search skills" => "搜索技能",
        "Search base models" => "搜索基础模型",
        "Search full terminal use models" => "搜索完整终端使用模型",
        "Search conversations in current directory" => "搜索当前目录中的会话",
        "history" => "历史记录",
        "workflows" | "Workflows" => "工作流",
        "prompts" => "提示词",
        "notebooks" => "笔记本",
        "plans" => "计划",
        "actions" => "操作",
        "sessions" => "会话",
        "tabs" => "标签页",
        "conversations" => "会话",
        "launch configurations" => "启动配置",
        "environment variables" => "环境变量",
        "prompt history" => "提示词历史",
        "files" => "文件",
        "commands" => "命令",
        "blocks" => "块",
        "code" => "代码",
        "rules" => "规则",
        "code repos" => "代码仓库",
        "diff sets" => "差异集",
        "slash commands" => "斜杠命令",
        "skills" => "技能",
        "base models" => "基础模型",
        "full terminal use models" => "完整终端使用模型",
        "current directory conversations" => "当前目录中的会话",
        "Command Search" => "命令搜索",
        "I'm looking for..." => "我想查找……",
        "Example queries" => "示例查询",
        _ => return None,
    })
}

#[cfg(test)]
#[path = "localization_tests.rs"]
mod tests;
