use warp_terminal::local_tty::shell::DirectShellStarter;

use super::*;
use crate::terminal::shell::ShellType;

#[test]
fn lite_zsh_init_keeps_the_session_id_and_only_optimizes_the_system_shell() {
    let lite = FeatureFlag::WarpLite.override_enabled(true);
    let id = SessionId::from(u64::MAX);
    let script = |path: &str| {
        let starter = DirectShellStarter::new_for_test(ShellType::Zsh, path.into(), vec![]);
        local_init_script(&ShellStarter::Direct(starter), id)
    };
    let optimized = script("/bin/zsh");
    assert!(optimized.starts_with(' '));
    assert!(optimized.contains(&format!("WARP_SESSION_ID={}", id.as_u64())));
    let (_, data) = optimized.split_once(r"\x1b\x50\x24\x64").unwrap();
    let message = hex::decode(data.strip_suffix(r"\x1b\x5c'").unwrap()).unwrap();
    let hook: serde_json::Value = serde_json::from_slice(&message).unwrap();
    assert_eq!(hook["hook"], "InitShell");
    assert_eq!(hook["value"]["shell"], "zsh");
    assert_eq!(hook["value"]["session_id"], id.as_u64());

    let fallback =
        crate::terminal::bootstrap::init_shell_script_for_shell(ShellType::Zsh, &crate::ASSETS, id);
    assert_eq!(script("/custom/zsh"), fallback);
    drop(lite);
    let _full = FeatureFlag::WarpLite.override_enabled(false);
    assert_eq!(script("/bin/zsh"), fallback);
}
