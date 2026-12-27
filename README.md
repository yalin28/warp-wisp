# WarpWisp

<img src="app/channels/oss/icon/WarpWisp.png" width="96" align="right" alt="WarpWisp 应用图标">

WarpWisp 是基于 [Warp](https://github.com/warpdotdev/warp) 的非官方个人版本，主要在 Apple Silicon Mac 上使用。启动后直接进入本地 Shell，无需登录。保留命令块、历史搜索、补全、标签页、分屏和会话恢复，也可以在终端里照常运行 SSH、Git、Codex 等命令行工具。

本项目由 yalin28 独立维护，与 Warp 官方无隶属关系，未获其赞助或背书。详见[分支与商标声明](FORK_NOTICE.md)。

## 与官方仓库的差异

| 场景 | 官方 Warp 分叉基线 | WarpWisp |
| --- | --- | --- |
| 启动与数据 | 包含账户、首次使用引导、团队和 Warp Drive | 跳过登录与引导，历史、设置和会话保存在本机。可从旧版复制数据 |
| AI 与协作 | 提供内置 Agent、代码索引、共享会话与云端任务 | 移除相关入口，WarpWisp 构建排除托管 AI、远端索引和共享会话传输。外部命令行工具仍由用户自行运行 |
| 后台活动 | 包含遥测、崩溃上报、自动更新和 SSH 扩展 | 只保留本地日志，手动更新，不注入 SSH 包装脚本。用户命令仍可联网 |
| 界面与操作 | 提供多主题和完整的功能设置 | 固定浅色，支持简体中文和英文。标签显示目录名，用堆叠图标提示分屏。右键菜单显示已绑定的快捷键，顶栏可直接打开命令面板和设置 |

### 精简了多少

源码和依赖以[官方分叉点 `a45efa093`](https://github.com/warpdotdev/warp/commit/a45efa093ef2bfcb42717b1d29f2966651a68545) 和 [更名前的提交 `1a31e5ea8`](https://github.com/yalin28/warp-wisp/commit/1a31e5ea870edd03eadcbab55055332de637b725) 为对照。应用体积取自两次更名前的构建记录。

- **Rust 源码**净减少 **286,404 行**。按 `git diff --shortstat a45efa093 1a31e5ea8 -- '*.rs'` 统计，删除 309,570 行，新增 23,166 行，含测试、注释和空行。仓库里仍有兼容旧数据和其他构建目标的共享代码。
- **GUI 构建依赖**从 **962 个减至 709 个**，减少 253 个（26.3%）。在同一台 Apple Silicon Mac 上，官方使用默认特性加 `gui`，WarpWisp 使用 `--no-default-features --features gui,warp_wisp`。用当时的 `cargo tree -p warp --edges normal,build` 按包名和版本去重，包含根包。WarpWisp 的打包配置也是 709 个。
- **macOS 应用体积**从早期 WarpWisp 的 **299.40 MiB 降至 53.06 MiB**，减少 246.34 MiB（82.3%）。对照的是本机 arm64 自签名构建 `20261223.144922` 和 `20261226.171204`，按 `.app` 内普通文件字节数求和。没有同口径的官方安装包数据。

包体、启动耗时、内存和联网检查的原始记录见 [WarpWisp 开发与验收](WARP_WISP_PLAN.md)。

## 下载与安装

[GitHub Releases](https://github.com/yalin28/warp-wisp/releases) 提供 Apple Silicon 版。首版发布前可按下文[在本机构建](#在-apple-silicon-mac-上安装或更新)。

1. 将同一版本的 `WarpWisp-<版本>-macos-arm64.dmg` 和 `SHA256SUMS.txt` 下载到同一目录，运行 `shasum -a 256 -c SHA256SUMS.txt` 核对文件。
2. 打开 DMG，将 WarpWisp 拖入 Applications。需要保留旧版历史和设置时，请在首次打开前[迁移旧数据](#迁移旧数据)。
3. 安装包使用临时签名，未经 Apple 公证。首次打开可能被拦截，请先确认来源，参阅 [Apple 的安全说明](https://support.apple.com/zh-cn/102445)。应用不自动更新。

### 迁移旧数据

退出旧应用，在首次打开 WarpWisp 前，从本仓库根目录运行

```bash
./script/macos/import_warp_wisp_data
```

脚本优先从 Warp Lite（`dev.warp.WarpLite` 和 `~/.warp-lite`）导入。如果没有该数据库，则尝试 WarpOss。它复制数据库、配置和系统偏好，跳过 `.mcp.json`，保留原数据。已存在 WarpWisp 数据库或配置目录时会停止。若需回退，仍可使用原应用，新旧版本的数据互不同步。

## 本机使用

- macOS 应用名是 WarpWisp，标识是 `io.github.yalin28.WarpWisp`，链接协议是 `warpwisp://`。数据库在 `~/Library/Application Support/io.github.yalin28.WarpWisp`，配置在 `~/.warp-wisp`，日志是 `~/Library/Logs/warp-wisp.log`。
- Rust 包和可执行文件均为 `warp-wisp`，功能开关为 `warp_wisp`。保留上游库名 `warp` 和 `Channel::Oss`。
- Finder 和 Dock 共用应用主图标。可以在「外观与布局」切换是否在程序坞中显示应用，旧版图标样式偏好不再生效。
- 设置分为「外观与布局」「终端功能」「键盘快捷键」「关于和隐私」。WarpWisp 固定使用浅色主题，保留终端字体、配色标签、分屏、提示符和 Shell（PS1）设置。旧主题偏好保留在原处。
- 默认安装位置为 `/Applications/WarpWisp.app`。单独打包和隔离测试不会替换已安装的应用。目前只验证并发布 Apple Silicon 版。

## 反馈与排障

在「帮助」菜单中，选择「GitHub Issues…」查看已知问题，选择「许可与源码…」查看分支声明和源码获取方式。

如果 Shell 启动慢或意外退出，请在系统终端运行 `echo "$SHELL"`，确认所用的 Shell 路径，并检查对应的启动文件是否有报错。例如，使用 zsh 时可以运行 `zsh -f`，对比跳过用户启动文件后的表现。

仍有问题时，请[向 WarpWisp 提交反馈](https://github.com/yalin28/warp-wisp/issues/new/choose)，注明应用版本或提交、macOS 版本、Shell 和复现步骤。请勿上传完整日志或包含令牌、私人路径的截图。安全漏洞请使用[私密报告](https://github.com/yalin28/warp-wisp/security/advisories/new)。

## TODO

- [ ] 对照 ChatGPT 桌面端，改善设置页触控板慢滚的跟手性、快速滑动的流畅度和边界回弹的一致性。见[复测步骤与验收标准](WARP_WISP_PLAN.md#设置页触控板滚动)。
- [ ] 补测整机睡眠唤醒、断网重连和长时间空闲后的后台请求。
- [ ] 继续清理已确认不再使用的共享依赖和资源，保留旧数据库的读取与迁移能力。
- [ ] 固定上游同步周期，同步后复测启动、终端、标签页、分屏、会话恢复和中文界面。

## 开发与发布分支

| 分支 | 用途 |
| --- | --- |
| `dev` | 默认分支，维护和集成日常改动。按需从这里创建 `feat/*`、`fix/*` 或 `style/*` 短期分支。 |
| `release` | 受保护的发布分支，通过本仓库的 `dev → release` 拉取请求发版。禁止直接推送和强推。 |
| `upstream/master` | 官方仓库的远端跟踪分支，只用于获取更新。 |

历史节点保留为 `archive/upstream-base`（官方分叉点）、`archive/prototype`（早期版本）和 `archive/v2`（第二版）三个 Git 标签。

### 同步上游

新克隆只需添加一次官方远端。已有 `upstream` 时跳过第一行。

```bash
git remote add -t master upstream https://github.com/warpdotdev/warp.git
git switch dev
git pull --ff-only origin dev
git fetch --no-tags upstream
git switch -c chore/sync-upstream
git merge upstream/master
```

解决冲突并验证终端启动、补全、标签页和会话恢复后，将同步分支合并回 `dev`。不要将上游分支直接合入 `release`。

### 发布 macOS 版本

1. 在 [WarpWisp macOS Preflight](https://github.com/yalin28/warp-wisp/actions/workflows/warp-wisp-preflight.yml) 选择 `dev` 手动预检，或运行 `gh workflow run warp-wisp-preflight.yml --ref dev`。登录 GitHub 后下载 `WarpWisp-preflight-*` 产物，保留 7 天。预检只有仓库读取权限，不创建标签或 Release。
2. 核对 [dev 与 release 的差异](https://github.com/yalin28/warp-wisp/compare/release...dev)，复核[许可与品牌](#许可证版权与品牌)。创建本仓库的 `dev → release` 非草稿拉取请求时，预检会验证预合并提交。推送新提交后会重新检查。
3. 合并该请求后，[发布工作流](.github/workflows/warp-wisp-release.yml) 才会为合并提交重新构建。预检和发布共用 [macOS 构建步骤](.github/workflows/warp-wisp-build.yml)，校验依赖、许可原文、应用签名、架构、安装与 DMG 内容。推送到 `dev` 或关闭未合并的请求都不会发版。
4. 仅正式发布任务有仓库写权限。它把 DMG、`SHA256SUMS.txt`、`FORK_NOTICE.md` 和 `THIRD_PARTY_LICENSES.txt` 上传到草稿，核对四份附件的远端 SHA-256 后才公开。上传最多尝试三次。若仍失败，在同一次[发布运行](https://github.com/yalin28/warp-wisp/actions/workflows/warp-wisp-release.yml)选择「Re-run failed jobs」，可在产物有效期内续传，跳过已核验的附件。遇到其他运行的草稿、已有标签或摘要不一致时会停止。

默认使用 GitHub 标准 `macos-26` 构建机，编译一次后直接从 arm64 程序导出设置。若因容量不足被取消，选择「Re-run all jobs」可改用标准 `macos-26-intel` 构建机。手动预检也可加 `-f intel_runner=true`。Intel 路径用两台机器并行生成设置文件和交叉编译 arm64 应用，`WarpWisp-settings-*` 仅供打包。两条路径都只分发 arm64 应用。

只有在 `dev` 手动预检成功的任务才写入 Rust 依赖缓存。缓存按构建机和目标架构、Xcode、Rust 工具链及依赖配置区分。后续预检和正式发布可复用依赖，应用始终从目标提交构建。各阶段耗时可在 Actions 运行页查看。

公开版本按上海时区使用 `YY.MMDD.R`，读取当天已有的版本标签后递增序号，例如 `v26.1227.1`。本地安装版单独计数，不占用公开版本号。

## 开发与验证

运行 `./script/bootstrap` 初始化环境。macOS 编译需要 `protoc`，制作 DMG 还需要 `create-dmg`。已初始化的环境可用 `brew install protobuf create-dmg` 补齐工具。

```bash
./script/bootstrap
protoc --version
```

运行应用：

```bash
./script/run
```

没有 `warp-channel-config` 时，这个脚本会构建 `warp-wisp`，并启用 `gui,warp_wisp`。单独编译 WarpWisp 使用：

```bash
cargo build -p warp-wisp --bin warp-wisp --no-default-features --features gui,warp_wisp
```

常用验证：

```bash
./script/format
cargo check -p warpui
./script/presubmit
```

### 在 Apple Silicon Mac 上安装或更新

保存会话并退出 WarpWisp，在系统终端或其他终端中从仓库根目录运行

```bash
./script/macos/install_warp_wisp
```

脚本构建并校验本机自签名版本，在同一磁盘暂存并逐文件比对，然后替换 `/Applications/WarpWisp.app`。签名复查或系统注册失败时回退。安装成功后清理本次构建的应用副本和临时注册，不生成 DMG，不改动数据库或偏好。应用运行时会停止安装。

WarpWisp 的 macOS 自用版按本机日期使用 `YY.MMDD.R`。当天首次发布为 `26.1226.1`，再次发布为 `26.1226.2`，次日从 `26.1227.1` 开始。以成功安装的应用为准，单独构建仅预览下一版，重复安装同一份包或安装失败都不占用新序号。首次安装、从旧格式升级或卸载后重新构建从 1 开始。内部构建号仍是独立的 UTC 时间戳。

只构建应用供隔离测试时运行

```bash
./script/macos/bundle --channel oss --artifact app --arch aarch64 --selfsign --app-only
```

需要同时生成 DMG 时去掉 `--app-only`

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

客户端沿用 [AGPL-3.0-only](LICENSE-AGPL)，`warpui` 和 `warpui_core` 沿用 [MIT](LICENSE-MIT)。再分发时请保留版权、许可、无担保和修改说明，并提供与安装包相符的源码及构建脚本。修改内容、日期和上游来源见[分支与商标声明](FORK_NOTICE.md)。

Warp 名称与标志的相关权利归 Denver Technologies, Inc. 所有。WarpWisp 保留 Warp 一词以说明衍生关系。上游的[开源分支说明](https://github.com/warpdotdev/warp/blob/master/FAQ.md#can-someone-fork-warp)没有授予本项目商标使用权。

### 第三方声明

在 Finder 中右键点击 WarpWisp，选择「显示包内容」，可在 `Contents/Resources` 查看两份主许可、`FORK_NOTICE.md` 和 `THIRD_PARTY_LICENSES.txt`。清单含发布提交、外部运行时依赖的源码地址、原生库和非 Cargo 资源的声明。少数包未随附上游仓库的许可文件，详见[补充声明](app/channels/oss/THIRD_PARTY_NOTICES.txt)。清单中的 Cargo 作者信息来自包元数据，仅用于标注来源。

- Roboto 2.137 的五个字重和样式按字体内的 [Apache-2.0](app/assets/bundled/fonts/roboto/LICENSE-APACHE.txt) 声明分发。Roboto Flex Semibold 采用 [OFL-1.1](app/assets/bundled/fonts/roboto/LICENSE.txt)。六个文件均已移除上游私用区的标志字形。
- `command-corrections` 锁定在 [上游将许可改为 MIT 的提交](https://github.com/warpdotdev/command-corrections/pull/78)。[README](https://github.com/warpdotdev/command-corrections/blob/eae08c8c51d9bc9741fcb17eef2c21f696aebbeb/README.md#license) 和 [许可原文](https://github.com/warpdotdev/command-corrections/blob/eae08c8c51d9bc9741fcb17eef2c21f696aebbeb/LICENSE.md) 一致，[Cargo 元数据](https://github.com/warpdotdev/command-corrections/blob/eae08c8c51d9bc9741fcb17eef2c21f696aebbeb/Cargo.toml) 仍写着 AGPL-3.0-only。打包时核验提交和原文校验和，保留 MIT 全文及两方版权声明。升级时需复核。
- `lzma-sys` 使用 MIT 选项，另附 XZ 的许可说明。构建使用 liblzma，不编译 XZ 的 GPL 工具。`zstd-sys` 使用 MIT 包装层，保留生成绑定、[Zstandard 的 BSD 条款](https://github.com/facebook/zstd/blob/v1.5.7/LICENSE) 和 libdivsufsort 的 MIT 声明。
- [打包脚本](script/macos/warp_wisp_licenses.py) 检查 [许可配置](about.toml) 选出的原文，并收录 [libgit2 的链接例外](https://github.com/libgit2/libgit2/blob/v1.9.2/COPYING)、内置 PCRE、Reachability、`regex-syntax` 和 `bstr` 的 Unicode 数据、`is-terminal` 中的 atty 代码及 `rust-stemmers` 算法声明。更新依赖时如检查失败，应先核对新版本原文，再更新校验值。
- [补充声明](app/channels/oss/THIRD_PARTY_NOTICES.txt) 包含 Zsh 补全代码和 bat 的 Base16 主题来源及 MIT 许可。预检会将随包声明与仓库和锁定依赖中的原文对照。

### 应用图标

WarpWisp 使用独立的应用图标。macOS 直接打包 [WarpWisp.icns](app/channels/oss/icon/WarpWisp.icns)，保留[原图](app/channels/oss/icon/WarpWisp.png)的透明留白、圆角和阴影。Linux 和 Windows 的 PNG、ICO 使用同一设计的[满版原图](app/channels/oss/icon/no-padding/1024x1024.png)。应用不包含 Dock 图标切换插件、备用图标或上游品牌 SVG。

更新两张 1024 × 1024 原图后，在 Mac 上运行 [`./script/macos/generate_warp_wisp_icons`](script/macos/generate_warp_wisp_icons)。脚本使用 `sips`、`iconutil` 和 Image I/O 生成各尺寸图标。打包测试会核对应用声明的图标和包内文件。

## 上游项目

- 源项目：[warpdotdev/warp](https://github.com/warpdotdev/warp)
- 个人 fork：[yalin28/warp-wisp](https://github.com/yalin28/warp-wisp)
- 工程说明：[`AGENTS.md`](AGENTS.md)
- 安全问题：[`SECURITY.md`](SECURITY.md)
