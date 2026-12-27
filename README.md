<div align="center">
  <img src="app/channels/oss/icon/WarpWisp.png" width="128" height="128" alt="WarpWisp 应用图标">
  <h1>WarpWisp</h1>
  <p>为 Apple Silicon Mac 打造的轻量终端。无需登录，打开就是本地 Shell。</p>
  <p>
    <a href="#下载与安装"><strong>下载与安装</strong></a> ·
    <a href="#功能亮点">功能亮点</a> ·
    <a href="#为什么选择-warpwisp">为什么选择 WarpWisp</a> ·
    <a href="#反馈与排障">反馈与排障</a>
  </p>
</div>

WarpWisp 是 [Warp](https://github.com/warpdotdev/warp) 的非官方精简版，保留了命令块、多行编辑和本地补全。本地构建的 `WarpWisp.app` 约 **50 MiB**。

你可以在一个窗格里查看 Git 改动，在另一个窗格里运行项目、跟踪日志。SSH、Codex 和 Claude Code 等命令行工具也能照常使用。

## 功能亮点

- **命令块与历史**　每条命令和对应的输出单独成块，方便筛选和复制。搜到历史命令后，可以先改参数再运行。
- **多行编辑**　点击命令中的任意位置移动光标，支持跨行选取、粘贴、撤销和重做。拼音输入时，按回车确认组词不会执行命令。
- **本地补全**　支持补全 Git 分支和含中文、空格的路径。给 `git checkout` 设置别名 `gco` 后，用 `gco` 也能补全分支名。
- **标签页与分屏**　标签页可横排、竖排或跨窗口拖动。窗格可单独最大化。切换标签会保留窗格焦点和命令草稿，重启后可恢复布局。
- **项目文件树**　在侧栏浏览目录、搜索文件内容，用外部编辑器打开文件，或把相对路径直接插入命令。
- **界面与快捷键**　支持简体中文和英文，固定使用浅色主题。设置和命令面板都支持中文搜索，字体、提示符和快捷键均可自定义。
- **敏感信息遮盖**　可在命令块中隐藏敏感信息，用正则表达式自定义匹配规则。遮盖只影响显示，不会删除已有的历史记录。

## 为什么选择 WarpWisp

| 使用场景 | [分叉时的 Warp](https://github.com/warpdotdev/warp/commit/a45efa093ef2bfcb42717b1d29f2966651a68545) | WarpWisp |
| --- | --- | --- |
| 账户与数据 | 提供账户、团队空间和 Warp Drive | 无需登录，历史、设置和会话只保存在本机 |
| AI 与协作 | 内置 AI Agent、云端任务和会话共享 | 移除内置 AI 和团队协作，可运行自行安装的 AI 命令行工具 |
| SSH | 提供 SSH 包装脚本和远端扩展 | 直接使用原有的 `ssh` 命令，不注入包装脚本，也不在远端安装扩展 |
| 后台活动 | 包含遥测、崩溃上报和自动更新 | 不上传遥测数据或崩溃报告，版本由你手动更新 |

你在 Shell 中运行的命令和第三方工具仍可联网。

## 下载与安装

安装包在 [GitHub Releases](https://github.com/yalin28/warp-wisp/releases) 发布。你也可以按[开发指南](docs/warp-wisp/development.md)从源码构建。

1. 下载同一版本的 `WarpWisp-<版本>-macos-arm64.dmg` 和 `SHA256SUMS.txt`，放到同一目录。
2. 在该目录运行 `shasum -a 256 -c SHA256SUMS.txt`，确认结果为 `OK`。
3. 打开 DMG，把 WarpWisp 拖到「应用程序」。

安装包使用临时签名，未经 Apple 公证。若 macOS 阻止打开，请先确认下载来源并参阅 [Apple 的安全说明](https://support.apple.com/zh-cn/102445)。

## 反馈与排障

如果 Shell 启动慢或意外退出，请在系统终端运行 `echo "$SHELL"`，检查对应的启动文件。使用 zsh 时，可以运行 `zsh -f`，对比跳过用户启动文件后的表现。

[提交问题](https://github.com/yalin28/warp-wisp/issues/new/choose)时请附上 WarpWisp 版本、macOS 版本、Shell 和复现步骤。请勿上传完整日志或含令牌、私人路径的截图。安全漏洞请[私密报告](https://github.com/yalin28/warp-wisp/security/advisories/new)。

## 开源许可与声明

WarpWisp 由 [yalin28](https://github.com/yalin28) 独立维护，与 Warp 官方无隶属关系。客户端采用 [AGPL-3.0-only](LICENSE-AGPL)，WarpUI 采用 [MIT](LICENSE-MIT)。详见[分支与商标声明](FORK_NOTICE.md)。
