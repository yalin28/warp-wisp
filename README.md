<div align="center">
  <img src="app/channels/oss/icon/WarpWisp.png" width="128" height="128" alt="WarpWisp 应用图标">
  <h1>WarpWisp</h1>
  <p>为 Apple Silicon Mac 打造的轻量终端。无需登录，打开就是本地 Shell。</p>
  <p>
    <a href="#下载与安装"><strong>下载与安装</strong></a> ·
    <a href="#迁移旧数据">迁移旧数据</a> ·
    <a href="#反馈与排障">反馈与排障</a>
  </p>
</div>

WarpWisp 是 [Warp](https://github.com/warpdotdev/warp) 的非官方精简版。它去掉了内置 AI、Warp Drive 和团队协作功能。你仍然可以照常使用 SSH、Git、Codex 和 Claude Code。

- **命令块**　每条命令和输出单独成块，方便筛选和复制。输入时可自动补全，也能搜索历史命令。
- **工作区**　用标签页和分屏同时处理多个项目，重启后可恢复上次的布局。
- **界面**　支持简体中文和英文，固定使用浅色主题，可自定义字体、提示符和快捷键。
- **隐私**　历史、设置和会话保存在本机。WarpWisp 不上传遥测数据或崩溃报告，你运行的命令仍可联网。

## 下载与安装

安装包在 [GitHub Releases](https://github.com/yalin28/warp-wisp/releases) 发布，需手动更新。如果还没有可下载的版本，可按[开发指南](docs/warp-wisp/development.md)从源码构建。

1. 下载同一版本的 `WarpWisp-<版本>-macos-arm64.dmg` 和 `SHA256SUMS.txt`，放到同一目录。
2. 在该目录运行 `shasum -a 256 -c SHA256SUMS.txt`，确认结果为 `OK`。
3. 打开 DMG，把 WarpWisp 拖到「应用程序」。如需保留 Warp Lite 或 WarpOss 的历史和设置，请在首次打开前[迁移旧数据](#迁移旧数据)。

安装包使用临时签名，未经 Apple 公证。若 macOS 阻止打开，请先确认下载来源并参阅 [Apple 的安全说明](https://support.apple.com/zh-cn/102445)。

### 迁移旧数据

请在**首次打开 WarpWisp 前**退出 Warp Lite 或 WarpOss。从发布页下载同版本的 **Source code (zip)** 并解压，在解压后的目录运行以下命令。

```bash
./script/macos/import_warp_wisp_data
```

脚本优先复制 Warp Lite 的历史、配置和偏好设置，找不到其数据库时再尝试 WarpOss。原数据会保留，`.mcp.json` 不会导入。若 WarpWisp 已有数据库或配置目录，脚本会停止，不会覆盖现有数据。

## 反馈与排障

如果 Shell 启动慢或意外退出，请在系统终端运行 `echo "$SHELL"`，检查对应的启动文件。使用 zsh 时，可以运行 `zsh -f`，对比跳过用户启动文件后的表现。

[提交问题](https://github.com/yalin28/warp-wisp/issues/new/choose)时请附上 WarpWisp 版本、macOS 版本、Shell 和复现步骤。请勿上传完整日志或含令牌、私人路径的截图。安全漏洞请[私密报告](https://github.com/yalin28/warp-wisp/security/advisories/new)。

---

WarpWisp 由 [yalin28](https://github.com/yalin28) 独立维护，与 Warp 官方无隶属关系。客户端采用 [AGPL-3.0-only](LICENSE-AGPL)，WarpUI 采用 [MIT](LICENSE-MIT)。详见[分支与商标声明](FORK_NOTICE.md)。
