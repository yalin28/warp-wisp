# 上游安全修复跟踪与移植

维护者从 `dev` 处理修复。只在确认影响范围后移植，保留 WarpWisp 的本地启动、数据兼容和联网限制。未公开的问题按 [SECURITY.md](../../SECURITY.md) 私下处理，避免在公开提交、PR、日志或下表中写入细节。

## 复核周期

| 时间 | 维护者要做的事 |
| --- | --- |
| 收到高风险告警时 | 当天核对已发布版本和待发版本。影响命令执行、敏感数据、安装完整性或用户数据的风险尚未排除时，暂停发布，优先修复并验证。已发布版本受影响时单独发补丁，说明受影响版本和升级方式。 |
| 每周、发版前 | 复查 [Warp 公开公告](https://github.com/warpdotdev/warp/security/advisories)、[本仓库依赖告警](https://github.com/yalin28/warp-wisp/security/dependabot)和下方报告。核对上次暂缓项，记录判断与下一次复查条件。 |
| 每月 | 通读报告中的终端、Shell、补全、编辑、存储、UI 与 macOS 变更，补查没有安全关键词的崩溃、权限和输入处理修复。 |

## 取数与判断

首次配置见[开发指南](development.md#跟踪上游和移植修复)。以下命令从上次复核的上游提交开始。第一次可省略参数，从 `archive/upstream-base` 开始。

```bash
./script/review_warp_wisp_upstream 1ee63fe1878495b0a28875e95e1531d5cbb349a5
```

脚本更新 `upstream/master`，列出全部公开公告及区间内的候选提交，不合并、不创建 PR。公告按更新时间排列，旧公告也可能补充影响范围。关键词和路径只用于初筛。拉取失败、公告查询失败或上游历史不连续时，保留原复核起点。每周看过安全公告后，仍保留月度代码复核的起点。

用与发布构建相同的目标和功能开关复查 Rust 依赖。需要 `cargo-deny`，当前 CI 使用 `0.22.3`。

```bash
features=release_bundle,extern_plist,gui,warp_wisp
cargo deny --locked --manifest-path app/Cargo.toml --no-default-features \
  --features "$features" --target aarch64-apple-darwin --exclude-dev check advisories
cargo tree --locked -p warp-wisp --no-default-features --features "$features" \
  --target aarch64-apple-darwin --edges normal,build
```

逐条核对告警涉及的版本、依赖路径、调用位置和输入来源。用 `cargo tree` 的 `--invert 包名@版本` 追溯引用。区分运行时、构建工具和其他工作区成员。构建工具还要检查其处理的输入。记录未修复项的处置依据，不能仅因编译通过或工作区过大就忽略告警。

## 移植与验收

1. 用 `git show <上游提交>` 核对改动、前置提交和回归用例。在最新 `dev` 上创建修复分支。能独立应用时用 `git cherry-pick -x <上游提交>`，有冲突或夹带云端功能时中止拣选，按本地实现移植最小修复和对应测试。在提交说明里保留上游链接和差异原因。
2. 运行[质量检查](development.md#常用检查)和改动所属模块的回归用例。依赖变化时再运行 `./script/test_warp_wisp_dependencies`、许可检查和受影响依赖的公告复核。涉及存储、Shell 或交互时，用隔离副本复测旧库、启动、输入、分屏和会话恢复。
3. 记录上游提交、受影响版本、决定、验证结果及本地提交或 PR。确认没有待解决的发版风险后，按[发布流程](development.md#发布-macos-版本)发布。发布后复查标签和校验和。出现回归时保留已发布标签和附件，在 `dev` 回退对应改动或修复后发新版本。

## 首版复核记录

2026-12-28 从分叉点 `a45efa093` 复核至 [`1ee63fe18`](https://github.com/warpdotdev/warp/commit/1ee63fe1878495b0a28875e95e1531d5cbb349a5)。下次复核从该提交继续，未决项单独保留。

| 来源 | 处置与复查条件 |
| --- | --- |
| 上游终端、Shell 和 UI 修复 | [`980df641d`](https://github.com/yalin28/warp-wisp/commit/980df641d) 和 [`d68bb52d8`](https://github.com/yalin28/warp-wisp/commit/d68bb52d8) 已移植相关改动和回归用例。 |
| [#17015](https://github.com/warpdotdev/warp/pull/17015)、[#17090](https://github.com/warpdotdev/warp/pull/17090) | 保留 [`52d920d1b`](https://github.com/yalin28/warp-wisp/commit/52d920d1b) 的兼容更新，在 [`bce8f68b6`](https://github.com/yalin28/warp-wisp/commit/bce8f68b6) 将 `serde_json` 锁到上游的 `1.0.157`。未引入服务端、Web 或模型运行时。 |
| Dependabot 首次复核 | 已开启仓库告警。首批 32 条记录含不同清单的重复项。`aws-smithy-json`、`rmcp` 和 `rustls` 不在 arm64 发布依赖树中。`warp_graphql_schema` 的构建脚本直接读取仓库内的 schema，发布流程不运行其 Yarn 工具链。启用这些依赖或重新生成 schema 前复查。打包涉及的 `zip` 见下行。 |
| RustSec 仍报告的依赖 | `git2` 用于发现仓库，`zip` 用于写日志压缩包，`quick-xml` 经 `plist` 读取内置主题，`rkyv` 由 GraphQL 过程宏引入。当前用途与告警中的操作或外部输入条件不同。新增相关调用、处理外部文件或升级依赖时重新核对。 |
| SQLite 和维护状态 | 数据库与 WAL 位于本机应用目录。导入外部数据库、调整存储边界或升级 Diesel 时重评 SQLite 公告。每月跟进 `chrono` 和 `humantime` 的维护状态及替代方案。 |

## 第二版复核记录

2026-12-28 复核时，上游 `master` 仍为 [`1ee63fe18`](https://github.com/warpdotdev/warp/commit/1ee63fe1878495b0a28875e95e1531d5cbb349a5)，公开安全公告和 Dependabot 告警自首版复核后没有更新。`Cargo.lock` 未变。对照 arm64 发布依赖树和本次改动复查 RustSec 报告，未发现新增的受影响调用，沿用上表的处置与复查条件。
