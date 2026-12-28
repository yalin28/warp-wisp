<div align="center">
  <img src="app/channels/oss/icon/WarpWisp.png" width="128" height="128" alt="WarpWisp 应用图标">
  <h1>WarpWisp</h1>
  <p>适用于 Apple Silicon Mac 的终端模拟器，基于 <a href="https://github.com/warpdotdev/warp">Warp</a> 开源客户端开发。</p>
  <p>
    <a href="#主要功能">主要功能</a> ·
    <a href="#基于-warp-的主要改动">基于 Warp 的主要改动</a> ·
    <a href="#下载与安装">下载与安装</a> ·
    <a href="#反馈与排障">反馈与排障</a> ·
    <a href="#开源许可与声明">开源许可与声明</a>
  </p>
</div>

## 主要功能

- **命令块与历史**　命令及其输出按块显示，支持筛选和复制。可搜索历史命令，修改后重新运行。
- **多行编辑**　支持点击定位光标、跨行选取、粘贴、撤销和重做。拼音输入时，按回车确认选词不会执行命令。
- **本地补全**　可补全 Git 分支名和包含中文或空格的路径。通过别名调用 `git checkout` 时也可补全分支名。
- **标签页与分屏**　可拖动标签页调整顺序或移至其他窗口，窗格可单独最大化。切换标签页时保留焦点和命令草稿，重启后可恢复布局。
- **项目文件树**　可在侧栏浏览目录、搜索文件内容、用外部编辑器打开文件，或将相对路径插入命令。
- **设置与快捷键**　设置和命令面板支持中文搜索。可自定义终端字体、光标颜色、提示符和快捷键，也可调整竖线和下划线光标的粗细。
- **敏感信息遮盖**　可用正则表达式自定义命令块中的遮盖规则。遮盖仅影响显示，不会删除已有的历史记录。

## 基于 Warp 的主要改动

WarpWisp 从 [Warp 的提交 `a45efa09`](https://github.com/warpdotdev/warp/commit/a45efa093ef2bfcb42717b1d29f2966651a68545) 分叉。

- **启动与存储**　移除账户登录和 Warp Drive 同步。启动后直接进入本地 Shell，命令历史、设置和会话只保存在本机。
- **AI 与协作**　移除内置 AI Agent、云端任务、团队空间和会话共享。
- **SSH**　沿用 Shell 中的 `ssh` 命令，不注入包装脚本，也不在远端安装扩展。
- **语言与主题**　新增简体中文界面，保留英文界面。仅提供浅色主题。
- **数据上报与更新**　不上传遥测数据或崩溃报告。应用需手动更新。

Shell 中的命令和第三方工具（如 Codex、Claude Code）仍可联网。

## 下载与安装

1. 从 [GitHub Releases](https://github.com/yalin28/warp-wisp/releases) 下载同一版本的 `WarpWisp-<版本>-macos-arm64.dmg` 和 `SHA256SUMS.txt`，放在同一目录。
2. 在该目录运行 `shasum -a 256 -c SHA256SUMS.txt`，确认结果为 `OK`。
3. 打开 DMG，将 WarpWisp 拖入「应用程序」文件夹。

安装包使用临时签名，未经 Apple 公证。若 macOS 阻止打开应用，请核实下载来源并参阅 [Apple 的安全说明](https://support.apple.com/zh-cn/102445)。

源码构建步骤见[开发指南](docs/warp-wisp/development.md)。

## 反馈与排障

若 Shell 启动缓慢或意外退出，可在 macOS「终端」中运行 `echo "$SHELL"` 查看默认 Shell，再检查对应的启动文件。使用 zsh 时，可运行 `zsh -f` 跳过用户启动文件，观察问题是否复现。

[报告问题](https://github.com/yalin28/warp-wisp/issues/new/choose)时，请按模板填写运行环境、复现步骤、预期结果和实际表现。请勿上传完整日志或含令牌、私人路径的截图。

发现安全漏洞时，请[私密报告](https://github.com/yalin28/warp-wisp/security/advisories/new)。

## 开源许可与声明

WarpWisp 是 Warp 的非官方分支，由 [yalin28](https://github.com/yalin28) 独立维护。客户端采用 [AGPL-3.0-only](LICENSE-AGPL)，WarpUI 采用 [MIT](LICENSE-MIT)。详见[分支与商标声明](FORK_NOTICE.md)。
