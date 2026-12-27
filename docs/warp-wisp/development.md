# WarpWisp 开发指南

[项目首页](../../README.md) · [功能清单](../../M1_FEATURE_INVENTORY.md) · [开发与验收记录](../../WARP_WISP_PLAN.md) · [工程规范](../../AGENTS.md)

以下命令都在仓库根目录运行。首次构建先准备开发环境，之后可以[安装到本机或单独打包](#在-apple-silicon-mac-上安装或更新)。发布前请查看[分支约定](#开发与发布分支)和[发布流程](#发布-macos-版本)。

## 开发与验证

### 准备开发环境

macOS 编译需要 `protoc`，制作 DMG 还需要 `create-dmg`。已初始化的环境可用 `brew install protobuf create-dmg` 补齐工具。

```bash
./script/bootstrap
protoc --version
```

用以下命令运行应用。

```bash
./script/run
```

没有 `warp-channel-config` 时，这个脚本会构建 `warp-wisp`，并启用 `gui,warp_wisp`。如需单独编译 WarpWisp，运行以下命令。

```bash
cargo build -p warp-wisp --bin warp-wisp --no-default-features --features gui,warp_wisp
```

### 常用检查

在仓库根目录运行与 [Rust 质量检查](../../.github/workflows/warp-wisp-quality.yml)相同的命令。首次运行需安装 `cargo-nextest`，CI 使用 `0.9.154`。

```bash
./script/format --check
cargo nextest run --locked --no-fail-fast -p warp_terminal -p warp_completer --lib
cargo clippy --locked -p warp_terminal -p warp_completer --all-targets -- -D warnings
```

推送 Rust 源码、依赖或相关检查配置到 `dev` 时，自动检查格式并运行终端和补全单测。手动运行 Rust 质量检查或提出本仓库的 `dev → release` 非草稿 PR 时，加跑两个核心库的 Clippy。PR 还会在 [macOS 预检](../../.github/workflows/warp-wisp-preflight.yml)中使用正式功能开关检查应用和 Clippy。质量检查本身不会生成安装包，完整预检的触发条件见[发布流程](#发布-macos-版本)。

用 `./script/format` 修复格式，`cargo check -p warpui` 单独检查 UI 库。全仓检查见 `./script/presubmit`。

### 在 Apple Silicon Mac 上安装或更新

保存会话并退出 WarpWisp，在系统终端或其他终端中运行以下命令。

```bash
./script/macos/install_warp_wisp
```

脚本构建并校验本机自签名版本，在同一磁盘暂存并逐文件比对，然后替换 `/Applications/WarpWisp.app`。签名复查或系统注册失败时回退。安装成功后清理本次构建的应用副本和临时注册，不生成 DMG，不改动数据库或偏好。应用运行时会停止安装。

WarpWisp 的 macOS 自用版按本机日期使用 `YY.MMDD.R`。当天首次发布为 `26.1226.1`，再次发布为 `26.1226.2`，次日从 `26.1227.1` 开始。以成功安装的应用为准，单独构建仅预览下一版，重复安装同一份包或安装失败都不占用新序号。首次安装、从旧格式升级或卸载后重新构建从 1 开始。内部构建号仍是独立的 UTC 时间戳。

若只需构建应用供隔离测试，运行以下命令。

```bash
./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign --app-only
```

需要同时生成 DMG 时去掉 `--app-only`。

```bash
./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign
```

macOS WarpWisp 正式包使用独立的 `release-wisp` 配置，保留终端解析、编辑和界面绘制的速度优化。应用和可选的 DMG 仍输出到 `target/release-lto/bundle/osx/`。调试符号留在 Cargo 构建目录。

打包后可在临时目录验证签名、安装回退和十标签恢复。启动测试会等所有 Zsh 都能输入，首次启动单独记录，汇总值仅包含后续重启。

```bash
app="target/release-lto/bundle/osx/WarpWisp.app"
./script/macos/test_warp_wisp_bundle "$app"
./script/macos/test_warp_wisp_install "$app"
./script/macos/test_warp_wisp_startup "$app" --tabs 10 --runs 4 --seconds 4 --background-seconds 8
```

如果本机的 `sccache` 无法启动，可在单次检查中清空 `RUSTC_WRAPPER`。

```bash
RUSTC_WRAPPER= cargo check -p warpui
```

## 应用标识与本地数据

- macOS 应用名是 WarpWisp，标识是 `io.github.yalin28.WarpWisp`，链接协议是 `warpwisp://`。数据库在 `~/Library/Application Support/io.github.yalin28.WarpWisp`，配置在 `~/.warp-wisp`，日志是 `~/Library/Logs/warp-wisp.log`。
- Rust 包和可执行文件均为 `warp-wisp`，功能开关为 `warp_wisp`。保留上游库名 `warp` 和 `Channel::Oss`。
- Finder 和 Dock 共用应用主图标。可以在「外观与布局」切换是否在程序坞中显示应用，旧版图标样式偏好不再生效。
- 设置分为「外观与布局」「终端功能」「键盘快捷键」「关于和隐私」。WarpWisp 固定使用浅色主题，保留终端字体、配色标签、分屏、提示符和 Shell（PS1）设置。旧主题偏好保留在原处。
- 默认安装位置为 `/Applications/WarpWisp.app`。单独打包和隔离测试不会替换已安装的应用。目前只验证并发布 Apple Silicon 版。

## 应用图标

WarpWisp 使用独立的应用图标。macOS 直接打包 [WarpWisp.icns](../../app/channels/oss/icon/WarpWisp.icns)，保留[原图](../../app/channels/oss/icon/WarpWisp.png)的透明留白、圆角和阴影。Linux 和 Windows 的 PNG、ICO 使用同一设计的[满版原图](../../app/channels/oss/icon/no-padding/1024x1024.png)。应用不包含 Dock 图标切换插件、备用图标或上游品牌 SVG。

更新两张 1024 × 1024 原图后，在 Mac 上运行 [`./script/macos/generate_warp_wisp_icons`](../../script/macos/generate_warp_wisp_icons)。脚本使用 `sips`、`iconutil` 和 Image I/O 生成各尺寸图标，也会重写 `WarpWisp.icns`。若设计稿附带成品 ICNS，请在生成后将成品复制到 `app/channels/oss/icon/WarpWisp.icns`。打包测试会核对应用声明的图标和包内文件。

## 开发与发布分支

| 分支 | 用途 |
| --- | --- |
| `dev` | 默认分支，维护和集成日常改动。按需从这里创建 `feat/*`、`fix/*` 或 `style/*` 短期分支。 |
| `release` | 受保护的发布分支，通过本仓库的 `dev → release` 拉取请求发版。禁止直接推送和强推。 |
| `upstream/master` | 官方仓库的远端跟踪分支，只用于获取更新。 |

仓库仅保留一个归档标签 `archive/upstream-base`，用于标记 WarpWisp 与官方 Warp 的分叉点。

### 跟踪上游和移植修复

优先按需移植。每周、每次发版前检查安全公告，每月复查终端和 macOS 相关变更。收到高风险告警时立即评估。详见[上游安全维护流程](upstream.md)。

首次克隆时添加官方远端，已有 `upstream` 时跳过第一行。脚本需要已登录的 GitHub CLI，默认从分叉点开始，也可以传入上次复核的上游提交。

```bash
git remote add -t master upstream https://github.com/warpdotdev/warp.git
./script/review_warp_wisp_upstream
```

如需完整同步，先在 `dev` 上运行 `git merge-tree --write-tree --name-only upstream/master` 预估冲突，再单独开分支处理。不要将上游分支直接合入 `release`。

### 发布 macOS 版本

1. 需要试装或验证打包改动时，在 [WarpWisp macOS Preflight](https://github.com/yalin28/warp-wisp/actions/workflows/warp-wisp-preflight.yml) 选择 `dev` 完整预检，或运行 `gh workflow run warp-wisp-preflight.yml --ref dev -f intel_runner=true`。登录 GitHub 后下载 `WarpWisp-preflight-*` 产物，保留 7 天。预检只有仓库读取权限，不创建标签或 Release。
2. 核对 [dev 与 release 的差异](https://github.com/yalin28/warp-wisp/compare/release...dev)，复核[安全修复](upstream.md)和[许可与品牌](#许可证版权与品牌)。本仓库的 `dev → release` 非草稿拉取请求对预合并提交运行[质量检查](#常用检查)、依赖和许可校验及 arm64 `cargo check`，不打包。推送新提交或将目标分支改为 `release` 会重新检查，仅修改标题或描述不会中断检查。
3. 合并该请求后，[发布工作流](../../.github/workflows/warp-wisp-release.yml) 才会为合并提交重新构建。预检和发布共用 [macOS 构建步骤](../../.github/workflows/warp-wisp-build.yml)，校验依赖、许可原文、应用签名、架构、安装与 DMG 内容。推送到 `dev` 或关闭未合并的请求都不会发版。仅本地发版时，在推送的末次提交和合并提交中写入 `[skip ci]`，并在 PR 标题加上同一标记，明确跳过合并后的自动打包。仍需在本机完成等效检查并核对发布附件。
4. 仅正式发布任务有仓库写权限。它把 DMG、`SHA256SUMS.txt`、`FORK_NOTICE.md` 和 `THIRD_PARTY_LICENSES.txt` 上传到草稿，核对四份附件的远端 SHA-256 后才公开。上传最多尝试三次。若仍失败，在同一次[发布运行](https://github.com/yalin28/warp-wisp/actions/workflows/warp-wisp-release.yml)选择「Re-run failed jobs」，可在产物有效期内续传，跳过已核验的附件。遇到其他运行的草稿、已有标签或摘要不一致时会停止。

完整预检和正式发布默认使用两台标准 `macos-26-intel` 构建机。一台交叉编译 arm64 应用，另一台从同一提交生成设置和依赖许可声明。辅助产物不可用时主机构建所需资源。手动预检可指定 `-f intel_runner=false`，在标准 `macos-26` 上原生编译并导出设置。若构建机无法分配，选择「Re-run all jobs」切换到另一种架构。两条路径都只分发 arm64 应用。

推送到 `dev` 时，只有依赖清单、锁文件、Cargo 配置或 Rust 工具链变化才触发完整预检更新缓存。手动预检也会写入缓存。缓存按构建机和目标架构、Xcode、Rust 工具链及依赖配置区分。PR 和正式发布只读取缓存，应用始终从目标提交构建。可在 Actions 运行摘要查看缓存命中情况，下载 `WarpWisp-timings-*` 查看主程序编译耗时。

公开版本按上海时区使用 `YY.MMDD.R`，读取当天已有的版本标签后递增序号，例如 `v26.1227.1`。本地安装版单独计数，不占用公开版本号。

## 许可证、版权与品牌

客户端沿用 [AGPL-3.0-only](../../LICENSE-AGPL)，`warpui` 和 `warpui_core` 沿用 [MIT](../../LICENSE-MIT)。再分发时请保留版权、许可、无担保和修改说明，并提供与安装包相符的源码及构建脚本。修改内容、日期和上游来源见[分支与商标声明](../../FORK_NOTICE.md)。

Warp 名称与标志的相关权利归 Denver Technologies, Inc. 所有。WarpWisp 保留 Warp 一词以说明衍生关系。上游的[开源分支说明](https://github.com/warpdotdev/warp/blob/master/FAQ.md#can-someone-fork-warp)没有授予本项目商标使用权。

### 第三方声明

在 Finder 中右键点击 WarpWisp，选择「显示包内容」，可在 `Contents/Resources` 查看两份主许可、`FORK_NOTICE.md` 和 `THIRD_PARTY_LICENSES.txt`。清单含发布提交、外部运行时依赖的源码地址、原生库和非 Cargo 资源的声明。少数包未随附上游仓库的许可文件，详见[补充声明](../../app/channels/oss/THIRD_PARTY_NOTICES.txt)。清单中的 Cargo 作者信息来自包元数据，仅用于标注来源。

- Roboto 2.137 的五个字重和样式按字体内的 [Apache-2.0](../../app/assets/bundled/fonts/roboto/LICENSE-APACHE.txt) 声明分发。Roboto Flex Semibold 采用 [OFL-1.1](../../app/assets/bundled/fonts/roboto/LICENSE.txt)。六个文件均已移除上游私用区的标志字形。
- `command-corrections` 锁定在 [上游将许可改为 MIT 的提交](https://github.com/warpdotdev/command-corrections/pull/78)。[README](https://github.com/warpdotdev/command-corrections/blob/eae08c8c51d9bc9741fcb17eef2c21f696aebbeb/README.md#license) 和 [许可原文](https://github.com/warpdotdev/command-corrections/blob/eae08c8c51d9bc9741fcb17eef2c21f696aebbeb/LICENSE.md) 一致，[Cargo 元数据](https://github.com/warpdotdev/command-corrections/blob/eae08c8c51d9bc9741fcb17eef2c21f696aebbeb/Cargo.toml) 仍写着 AGPL-3.0-only。打包时核验提交和原文校验和，保留 MIT 全文及两方版权声明。升级时需复核。
- `lzma-sys` 使用 MIT 选项，另附 XZ 的许可说明。构建使用 liblzma，不编译 XZ 的 GPL 工具。`zstd-sys` 的包装层和生成绑定采用 BSD-3-Clause。另保留旧版解码器的 BSD-2-Clause 声明、[Zstandard 的 BSD 条款](https://github.com/facebook/zstd/blob/v1.5.7/LICENSE) 和 libdivsufsort 的 MIT 声明。
- [打包脚本](../../script/macos/warp_wisp_licenses.py) 检查 [许可配置](../../about.toml) 选出的原文，并收录 [libgit2 的链接例外](https://github.com/libgit2/libgit2/blob/v1.9.2/COPYING)、内置 PCRE、Reachability、`regex-syntax` 和 `bstr` 的 Unicode 数据、`is-terminal` 中的 atty 代码及 `rust-stemmers` 算法声明。更新依赖时如检查失败，应先核对新版本原文，再更新校验值。
- [补充声明](../../app/channels/oss/THIRD_PARTY_NOTICES.txt) 包含 Zsh 补全代码和 bat 的 Base16 主题来源及 MIT 许可。预检会将随包声明与仓库和锁定依赖中的原文对照。

## 修改原则

- 先建立可验证的小改动，再逐步扩大范围。
- 删除功能前先隐藏入口，再停止初始化和网络行为，最后删除实现。
- 每个提交只解决一个明确问题。
- 代码、UI、配置、后台服务和命令面板需要一起检查，避免留下残余入口。
- 任何涉及跨平台、用户数据、认证、网络或发布的改动，都必须先记录影响范围。
- 不提交个人账号信息、访问令牌、证书、私钥、构建产物和本地缓存。

提交摘要使用以下格式。

```text
type(scope): 简体中文简短摘要
```

以下是几个示例。

```text
feat(i18n): 添加设置页简体中文资源
fix(minimal): 停止启动时初始化 Drive 服务
style(settings): 调整设置页侧栏间距
```

## 与官方仓库的差异

| 场景 | 官方 Warp 分叉基线 | WarpWisp |
| --- | --- | --- |
| 启动与数据 | 包含账户、首次使用引导、团队和 Warp Drive | 跳过登录与引导，历史、设置和会话保存在本机 |
| AI 与协作 | 提供内置 Agent、代码索引、共享会话与云端任务 | 移除相关入口，WarpWisp 构建排除托管 AI、远端索引和共享会话传输。外部命令行工具仍由用户自行运行 |
| 后台活动 | 包含遥测、崩溃上报、自动更新和 SSH 扩展 | 只保留本地日志，手动更新，不注入 SSH 包装脚本。用户命令仍可联网 |
| 界面与操作 | 提供多主题和完整的功能设置 | 固定浅色，支持简体中文和英文。标签显示目录名，用堆叠图标提示分屏。右键菜单显示已绑定的快捷键，顶栏可直接打开命令面板和设置 |

### 源码、依赖与包体对比

源码和依赖以[官方分叉点 `a45efa093`](https://github.com/warpdotdev/warp/commit/a45efa093ef2bfcb42717b1d29f2966651a68545) 和 [更名前的提交 `1a31e5ea8`](https://github.com/yalin28/warp-wisp/commit/1a31e5ea870edd03eadcbab55055332de637b725) 为对照。应用体积取自两次更名前的构建记录。

- **Rust 源码**净减少 **286,404 行**。按 `git diff --shortstat a45efa093 1a31e5ea8 -- '*.rs'` 统计，删除 309,570 行，新增 23,166 行，含测试、注释和空行。仓库里仍有兼容旧数据和其他构建目标的共享代码。
- **GUI 构建依赖**从 **962 个减至 709 个**，减少 253 个（26.3%）。在同一台 Apple Silicon Mac 上，官方使用默认特性加 `gui`，WarpWisp 使用 `--no-default-features --features gui,warp_wisp`。用当时的 `cargo tree -p warp --edges normal,build` 按包名和版本去重，包含根包。WarpWisp 的打包配置也是 709 个。
- **macOS 应用体积**从早期 WarpWisp 的 **299.40 MiB 降至 53.06 MiB**，减少 246.34 MiB（82.3%）。对照的是本机 arm64 自签名构建 `20261223.144922` 和 `20261226.171204`，按 `.app` 内普通文件字节数求和。没有同口径的官方安装包数据。

包体、启动耗时、内存和联网检查的原始记录见 [WarpWisp 开发与验收](../../WARP_WISP_PLAN.md)。

## 待办事项

- [ ] 对照 ChatGPT 桌面端，改善设置页触控板慢滚的跟手性、快速滑动的流畅度和边界回弹的一致性。见[复测步骤与验收标准](../../WARP_WISP_PLAN.md#设置页触控板滚动)。
- [ ] 补测整机睡眠唤醒、断网重连和长时间空闲后的后台请求。
- [ ] 继续清理已确认不再使用的共享依赖和资源，保留旧数据库的读取与迁移能力。

## 项目链接

- 上游项目 [warpdotdev/warp](https://github.com/warpdotdev/warp)
- WarpWisp 仓库 [yalin28/warp-wisp](https://github.com/yalin28/warp-wisp)
- 安全问题 [`SECURITY.md`](../../SECURITY.md)
