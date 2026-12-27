# Warp Lite

Warp Lite 是基于 [Warp](https://github.com/warpdotdev/warp) 的非官方个人版本，主要在 Apple Silicon Mac 上使用。启动后直接进入本地 Shell，无需登录。保留命令块、历史搜索、补全、标签页、分屏和会话恢复，也可以在终端里照常运行 SSH、Git、Codex 等命令行工具。

## 与官方仓库的差异

| 场景 | 官方 Warp 分叉基线 | Warp Lite |
| --- | --- | --- |
| 启动与数据 | 包含账户、首次使用引导、团队和 Warp Drive | 跳过登录与引导，历史、设置和会话保存在本机。可从 WarpOss 复制旧数据 |
| AI 与协作 | 提供内置 Agent、代码索引、共享会话与云端任务 | 移除相关入口，Lite 构建排除托管 AI、远端索引和共享会话传输。外部命令行工具仍由用户自行运行 |
| 后台活动 | 包含遥测、崩溃上报、自动更新和 SSH 扩展 | 只保留本地日志，手动更新，不注入 SSH 包装脚本。用户命令仍可联网 |
| 界面与操作 | 提供多主题和完整的功能设置 | 固定浅色，支持简体中文和英文。标签显示目录名，用堆叠图标提示分屏。右键菜单显示已绑定的快捷键，顶栏可直接打开命令面板和设置 |

### 精简了多少

源码和依赖以[官方分叉点 `a45efa093`](https://github.com/warpdotdev/warp/commit/a45efa093ef2bfcb42717b1d29f2966651a68545) 和 [Lite 提交 `1a31e5ea8`](https://github.com/yalin28/warp/commit/1a31e5ea870edd03eadcbab55055332de637b725) 为对照。应用体积取自两次 Lite 构建记录。

- **Rust 源码**净减少 **286,404 行**。按 `git diff --shortstat a45efa093 1a31e5ea8 -- '*.rs'` 统计，删除 309,570 行，新增 23,166 行，含测试、注释和空行。仓库里仍有兼容旧数据和其他构建目标的共享代码。
- **GUI 构建依赖**从 **962 个减至 709 个**，减少 253 个（26.3%）。在同一台 Apple Silicon Mac 上，官方使用默认特性加 `gui`，Lite 使用 `--no-default-features --features gui,warp_lite`。用 `cargo tree -p warp --edges normal,build` 按包名和版本去重，包含根包。Lite 的打包配置也是 709 个。
- **macOS 应用体积**从早期 Lite 的 **299.40 MiB 降至 53.06 MiB**，减少 246.34 MiB（82.3%）。对照的是本机 arm64 自签名构建 `20261223.144922` 和 `20261226.171204`，按 `.app` 内普通文件字节数求和。没有同口径的官方安装包数据。

包体、启动耗时、内存和联网检查的原始记录见 [Warp Lite 开发与验收](WARP_LITE_PLAN.md)。

## 本机使用

- macOS 应用名是 Warp Lite，标识是 `dev.warp.WarpLite`，链接协议是 `warplite://`。数据库在 `~/Library/Application Support/dev.warp.WarpLite`，配置在 `~/.warp-lite`，日志是 `~/Library/Logs/warp-lite.log`。
- 内部仍使用 `Channel::Oss` 和程序名 `warp-oss`，便于继续合并上游。图标沿用 OSS 图标。
- 设置分为「外观与布局」「终端功能」「键盘快捷键」「关于和隐私」。Lite 固定使用浅色主题，保留终端字体、配色标签、分屏、提示符和 Shell（PS1）设置。旧主题偏好保留在原处。
- 正式包供本机自签名安装，默认安装位置为 `/Applications/Warp Lite.app`。单独打包和隔离测试均不替换已安装的应用。自用阶段不上传、不公证、不公开发布。
- 目前只验证了 macOS 版。Linux 和 Windows 的打包脚本仍使用 WarpOss，TUI 打包仍引用已删除的 `voice_input`。

## TODO

- [ ] 对照 ChatGPT 桌面端，改善设置页触控板慢滚的跟手性、快速滑动的流畅度和边界回弹的一致性。见[复测步骤与验收标准](WARP_LITE_PLAN.md#设置页触控板滚动)。
- [ ] 补测整机睡眠唤醒、断网重连和长时间空闲后的后台请求。
- [ ] 继续清理已确认不再使用的共享依赖和资源，保留旧数据库的读取与迁移能力。
- [ ] 固定上游同步周期，同步后复测启动、终端、标签页、分屏、会话恢复和中文界面。

## 分支关系

```text
官方仓库
upstream/master
        │ fetch
        ▼
个人 fork 的同步基线
origin/master
        │
        │ 本地 master 跟踪此分支
        ▼
本地同步基线
master
        │
        │ 作为个人版本的开发基线
        ▼
本地个人主线
personal/main
        │
        ├── codex/feat/...
        ├── codex/fix/...
        ├── codex/refactor/...
        └── codex/style/...
```

### 分支含义

| 分支 | 用途 | 规则 |
| --- | --- | --- |
| `upstream/master` | 官方 Warp 仓库的远端跟踪分支 | 只用于获取上游更新，不直接提交 |
| `origin/master` | 个人 fork 中的上游同步基线 | 尽量保持与 `upstream/master` 一致 |
| `master` | 本地同步基线，目前跟踪 `origin/master` | 不放个人功能修改 |
| `personal/main` | 个人版本的长期主线 | 集成已验证的个人修改 |
| `codex/*` | 单个功能、修复或重构的短期分支 | 从 `personal/main` 创建，完成后合并回主线 |

Warp Lite 的修改通过 `codex/*` 分支开发和验证，完成后合并回 `personal/main`。

### 同步上游

先更新官方代码，再更新个人 fork 的同步基线：

```bash
git fetch upstream

git switch master
git merge --ff-only upstream/master
git push origin master
```

然后将上游变化合并到个人版本：

```bash
git switch personal/main
git merge master
```

如果 `master` 与 `upstream/master` 已经产生分叉，不要强行覆盖历史；先检查差异，再单独处理冲突。

### 开始一次功能修改

```bash
git switch personal/main
git pull
git switch -c codex/feat/short-description
```

功能完成后，先运行针对性验证，再合并回 `personal/main`。不要直接在 `master` 上开发个人功能，也不要把多个无关修改混成一个提交。

## 开发与验证

初始化环境：

```bash
./script/bootstrap
```

运行应用：

```bash
./script/run
```

没有 `warp-channel-config` 时，这个脚本会构建 `warp-oss`，并启用 `gui,warp_lite`。单独编译 Lite 使用：

```bash
cargo build -p warp --bin warp-oss --no-default-features --features gui,warp_lite
```

从旧 WarpOss 迁到 Warp Lite 时，先退出旧应用，再在首次打开 Warp Lite 前运行：

```bash
./script/macos/import_warposs_data
```

脚本只复制数据库、配置和系统偏好，旧数据留在原处。回退时直接打开旧的 WarpOss。

常用验证：

```bash
./script/format
cargo check -p warpui
./script/presubmit
```

### 在 Apple Silicon Mac 上安装或更新

保存会话并退出 Warp Lite，在系统终端或其他终端中从仓库根目录运行

```bash
./script/macos/install_warp_lite
```

脚本构建并校验本机自签名版本，在同一磁盘暂存并逐文件比对，然后替换 `/Applications/Warp Lite.app`。签名复查或系统注册失败时回退。安装成功后清理本次构建的应用副本和临时注册，不生成 DMG，不改动数据库或偏好。应用运行时会停止安装。

Warp Lite 的 macOS 自用版按本机日期使用 `YY.MMDD.R`。当天首次发布为 `26.1226.1`，再次发布为 `26.1226.2`，次日从 `26.1227.1` 开始。以成功安装的应用为准，单独构建仅预览下一版，重复安装同一份包或安装失败都不占用新序号。首次安装、从旧格式升级或卸载后重新构建从 1 开始。内部构建号仍是独立的 UTC 时间戳。

只构建应用供隔离测试时运行

```bash
./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign --app-only
```

需要同时生成 DMG 时去掉 `--app-only`

```bash
./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign
```

macOS Lite 正式包使用独立的 `release-lite` 配置，保留终端解析、编辑和界面绘制的速度优化。应用和可选的 DMG 仍输出到 `target/release-lto/bundle/osx/`。调试符号留在 Cargo 构建目录。

打包后可在临时目录验证签名、安装回退和十标签恢复。启动测试会等所有 Zsh 都能输入，首次启动单独记录，汇总值仅包含后续重启。

```bash
app="target/release-lto/bundle/osx/Warp Lite.app"
./script/macos/test_warp_lite_bundle "$app"
./script/macos/test_warp_lite_install "$app"
./script/macos/test_warp_lite_startup "$app" --tabs 10 --runs 4 --seconds 4 --background-seconds 8
```

如果本机的 `sccache` 无法启动，可以临时使用：

```bash
RUSTC_WRAPPER= cargo check -p warpui
```

## 修改原则

- 先建立可验证的小改动，再逐步扩大范围。
- 删除功能前先隐藏入口，再停止初始化和网络行为，最后删除实现。
- 每个提交只解决一个明确问题。
- 代码、UI、配置、后台服务和命令面板需要一起检查，避免留下残余入口。
- 任何涉及跨平台、用户数据、认证、网络或发布的改动，都必须先记录影响范围。
- 不提交个人账号信息、访问令牌、证书、私钥、构建产物和本地缓存。

建议的提交格式：

```text
type(scope): 简体中文简短摘要
```

例如：

```text
feat(i18n): 添加设置页简体中文资源
fix(minimal): 停止启动时初始化 Drive 服务
style(settings): 调整设置页侧栏间距
```

## 许可证、版权与品牌

README 原有的官方产品介绍、营销链接和贡献流程已移除，但许可证和版权声明不能因此删除。

- 仓库的大部分代码使用 GNU AGPL v3，完整文本见 [`LICENSE-AGPL`](LICENSE-AGPL)。
- `warpui` 和 `warpui_core` 使用 MIT，完整文本见 [`LICENSE-MIT`](LICENSE-MIT)。
- 第三方依赖的许可证文件分散在各自目录中，发布或打包时必须继续保留并按要求归属。
- 不要删除或改写源文件中已有的版权、许可证、无担保和修改说明；个人修改应在适当位置标注修改内容和日期。
- 对外分发修改后的版本前，应提供相应源代码和完整许可证材料，并单独确认 AGPL、第三方依赖和商标要求。
- 本项目当前不表示获得 Warp 名称、图标或其他品牌资产的授权。正式发布前应使用独立名称和品牌，并自行确认商标边界。

官方许可证文本：[GNU AGPL v3](https://www.gnu.org/licenses/agpl-3.0.en.html) · [MIT License](https://opensource.org/license/mit)

本节是项目维护说明，不构成法律意见。

## 上游项目

- 源项目：[warpdotdev/warp](https://github.com/warpdotdev/warp)
- 个人 fork：[yalin28/warp](https://github.com/yalin28/warp)
- 工程说明：[`AGENTS.md`](AGENTS.md)
- 安全问题：[`SECURITY.md`](SECURITY.md)
