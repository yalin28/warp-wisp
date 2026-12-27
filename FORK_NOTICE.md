# WarpWisp 分支与商标声明

[WarpWisp](https://github.com/yalin28/warp-wisp) 由 yalin28 独立维护，基于
[Warp 开源客户端](https://github.com/warpdotdev/warp/commit/a45efa093ef2bfcb42717b1d29f2966651a68545)
修改。Denver Technologies, Inc.（Warp）未参与本分支的维护、发布或支持，也未赞助或背书本项目。

Warp 名称与标志的相关权利归 Denver Technologies, Inc. 所有。WarpWisp 保留 Warp 一词以说明衍生关系。
本项目不主张对上游品牌享有权利，也不授予使用上游商标或标志的许可。
其他商标归各自权利人所有。有关本分支的反馈或品牌问题，请联系
[WarpWisp 维护者](https://github.com/yalin28/warp-wisp/issues)。
安全漏洞请通过 [WarpWisp 私密报告渠道](https://github.com/yalin28/warp-wisp/security/advisories/new) 提交。

## 修改与源码

截至 2026-12-28，主要修改包括本地启动和存储、精简云服务与 AI 功能、简体中文界面、
独立应用标识、WarpWisp 应用图标、上游修复移植和 macOS 发布检查。已移除 Dock 图标切换插件和内嵌的上游品牌图形，
并从 Roboto 和 Roboto Flex 字体中移除私用区 U+E500 的标志字形。
具体改动和日期见 [提交记录](https://github.com/yalin28/warp-wisp/commits/dev/)。

每个公开安装包对应的源码、依赖版本和构建脚本可从
[同版 GitHub Release](https://github.com/yalin28/warp-wisp/releases) 免费获取。
应用包内的 `Contents/Resources/THIRD_PARTY_LICENSES.txt` 列出了构建所用的提交及外部依赖源码地址。

## 许可与版权

- 客户端和大部分库沿用 [AGPL-3.0-only](LICENSE-AGPL)。允许在遵守许可条款的前提下使用、修改和再分发。
- `warpui` 和 `warpui_core` 沿用 [MIT](LICENSE-MIT)，保留 Denver Technologies, Inc. 的版权和许可声明。
- 第三方依赖和资源各自的许可、版权和修改声明随安装包提供。以上两份许可原文和本声明均位于 `Contents/Resources/`。
- 本软件按原样提供，在适用法律允许的范围内不提供担保。再分发时请保留适用的版权、许可和修改声明，并按许可要求提供对应源码。

## Trademark notice

WarpWisp is an independently maintained, unofficial fork of the Warp client.
It is not affiliated with, sponsored by, endorsed by or supported by Denver Technologies, Inc.
Warp and the Warp logo are trademarks of Denver Technologies, Inc.
No rights to those marks are granted by this project.
