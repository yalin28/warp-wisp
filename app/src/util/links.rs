pub const PRIVACY_POLICY_URL: &str = "https://www.warp.dev/privacy";

pub fn github_issues_url() -> &'static str {
    if crate::warp_wisp::is_active() {
        "https://github.com/yalin28/warp-wisp/issues"
    } else {
        "https://github.com/warpdotdev/Warp/issues"
    }
}

pub fn new_issue_url() -> String {
    format!("{}/new/choose", github_issues_url())
}

pub fn shell_help_url() -> &'static str {
    if crate::warp_wisp::is_active() {
        "https://github.com/yalin28/warp-wisp/blob/dev/README.md#反馈与排障"
    } else {
        "https://docs.warp.dev/support-and-community/troubleshooting-and-support/known-issues"
    }
}

pub fn shell_debug_url() -> String {
    if crate::warp_wisp::is_active() {
        shell_help_url().into()
    } else {
        format!("{}#debugging", shell_help_url())
    }
}
