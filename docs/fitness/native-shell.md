# Native Shell Research Workspace

2026-11-30。Pero 基线 `5331de277`，NSH v0.7.2（`0c29b5e`）。范围是 [#255](https://github.com/phodal/pero/issues/255) 的 Foundation 首版。后端使用生产入口 `server/cmd/server` 和独立 PostgreSQL，通过回环地址访问。

| 运行面 | 实测 |
| --- | --- |
| Web 静态包 / Chromium | 实际同源部署下通过 client token 打开项目，在 1200 px 浅色和 390 px 深色窗口检查导航和状态。窄窗可切换项目。打开原文并翻页，错误 revision 返回 stale。通过现有路由向已登记 Worker 派发。拦截并丢弃首次成功回执后，页面重试沿用请求 ID，返回同一 Task/Run。 |
| Web / 项目隔离 | 另一个获准客户端重开相同 Task/Run 并读取完成摘要。通过另一条 Run 的既有 Desktop 产物链路写入和读取 `actions.json`，按清单校验 SHA-256 后看到文本。项目外身份访问产物被拒绝。 |
| macOS AppKit / NSH GPUI 开发宿主 | 真实原生窗口中完成授权、打开项目和请求指定 Paper 修订。GPUI 窗口已检查登录画面，开发宿主脚本进入 Paper 页面。 |
| macOS Pero Desktop / 内嵌 AppView | 侧栏「研究工作台」在当前窗口打开。手动输入测试凭据，打开同一论文原文和已有 Run，核对 `actions.json` 摘要并显示内容。派发新的 Run、刷新至成功、关闭返回原会话，重新打开显示未连接状态。 |
| iPad Pro 11-inch M5 模拟器 / iOS 27 | 正常构建的模拟器包安装并启动。NSH 使用预编译 UIKit runner。两个临时验收包自动填入相同控制面的测试凭据，分别实际渲染该论文第一页，并从服务端重开浏览器提交的同一 Run。模拟器输入自动化没有完成，凭据和目标由临时启动代码提供。 |
| 物理设备、面向公开分发的签名与公证、生产账号 | 待验收。 |

Paper 使用 [Attention Is All You Need v7](https://arxiv.org/abs/1706.03762v7)。
导入回执的 Paper ID 是 `rev_a45f03b1e776f87f1538134fcb8d1af2`，原文 SHA-256 为
`bdfaa68d8984f0dc02beaca527b76f207d99b666d31d1da728ee0728182df697`。
Chromium 与 UIKit WebView 显示同一修订。浏览器提交和 iPad 重开的 Run ID 为
`run_71d4221d2d81c15bd96b6e0fe5df472d`。测试 Worker 客户端经既有 HTTP 接口领取并完成该 Run。
第二条 Run 的产物验证使用真实存储和授权路由，文件为测试数据。本轮未执行科研计算。

## Desktop 内嵌验收

- GPUI Kit 0.9.0 → 0.11.0，Fast 0.1.13 → 0.1.19，Web GPUI 0.3.11 → 0.3.14。
  `cargo tree -i gpui-fast` 确认 NSH、Kit 和现有 WebView 共用一份 Fast。
  保留原生无障碍回滚和 Web IME 补丁。迁移编辑事件和菜单高度补丁，沿用新版 Kit 的 diff 文件标题定位并保留延迟通知。
- 使用 `native-shell` 构建在 macOS arm64 运行真实 `pero-native` 主窗口和隔离数据目录。
  内嵌 NSH 通过 loopback 连接生产 Go 服务命令和独立 PostgreSQL。
  自 Desktop 派发的 `run_566a70f9a1e6782d401bd798e995a05e` 由本地测试 Worker 经既有 API 领取并完成。
  通过界面的刷新操作看到同一 ID 从 `queued` 变为 `succeeded`。从先前的 Run
  读取并校验实际发布的 `actions.json`。本轮使用模拟 Worker 业务输出。
- 检查了桌面入口、真实首屏 PDF、Run 产物与关闭后回到聊天界面。桌面开发构建使用单独的测试配置，
  未安装完整领域 App 发行资源。
- GPUI Kit、WebView 与 AppView 的单版本解析、Native 构建、工作台/Chat/Reader 的
  `wasm32-unknown-unknown` 检查、Rust 库测试和构建脚本测试通过。

## 安装包与 iOS 验收

- `npm run package:macos-native` 生成 arm64 DMG。挂载磁盘映像，从中复制 Pero
  和 Pero Computer Use 到独立的 Applications 目录，并用 `codesign --verify --deep --strict`
  验证两个本地 ad hoc 签名。手动通过侧栏打开研究工作台，从本地测试控制面打开上述
  PDF 修订，重开 `run_da972a3f04899ce58237d93e946b5224` 并读取校验后的
  `actions.json`。关闭回到会话，重新打开要求连接。
- 同步 `master`（`a48d21e27`）后重打包，DMG SHA-256 为
  `171de3761e006a5c23c6dc3c6ad94558e644c9c9ac22bd4349fc759460902353`。
  干净环境冒烟检查通过，工作台、Host、Harness、Node、CPython 与 14 个内置 App
  可用。重新安装后已验证侧栏入口和连接，PDF 与 Run 的完整点击验证来自合并前功能包。
- iPhone 17 与 iPad Pro 11-inch 模拟器安装并启动原始构建。使用同一测试服务的预填
  验收包查看原文与 Run。检查了紧凑标签栏、iPad 分栏、iPhone 深色和辅助大字，
  并复拍确认修复 PDF 操作被截断。模拟器自动化未走通登录，真机交互仍待验收。
- iOS 未签名设备包包含 Pero 图标、静态 NSH 应用载荷及隐私清单。Mach-O 的 SDK
  字段为 iOS 26.5。仍需发行证书和描述文件、可用的审核项目、公开隐私政策与
  App Store Connect 提审。[安装验收截图](https://github.com/phodal/pero/pull/293)。

## iOS 导航与详情

- iPhone 项目选择与更多使用 UIKit 菜单，项目行只显示名称。宽 iPad 用侧栏切换项目和页面。
  Paper 正文在独立阅读区，翻页在底部。Run 首屏保留任务名、状态、结果和产物。
- iOS 27 上用 Native Shell 原生交互测试覆盖 iPhone 17、11 英寸 iPad Pro。
  打开测试控制面的 PDF 和已有成功 Run，核对 ID、摘要打开详情后可见、关闭后收起，
  并打开 `actions.json`、返回结果列表。iPhone 还切换两个项目并重开工作台菜单。
  测试预填授权，iPhone 的 Paper 测试预选页面与修订，实际点击打开和返回。
- 无预填的模拟器包安装并启动。真机、生产账号和提审仍待验收。
  [前后对比](https://github.com/phodal/pero/pull/293)。

## 本地 Papers

- iPhone 17 与 iPad Pro 11-inch 的无网络验收包使用预填的文件选择结果导入上述
  PDF。两个模拟器的本地副本 SHA-256 与原件相同。安装普通包并重启后，论文仍在
  书库中。另一份无网络验收包从已有本地副本读取并渲染原文。iPad 的共享 Paper、
  Run 与产物预览也通过了原生交互回归。
- macOS arm64 从新版 DMG 安装，两份 App 的 ad hoc 签名均通过严格校验。
  通过侧栏进入内嵌 GPUI 书库，从系统选择器导入真实 PDF。关闭再打开工作台后，
  可从同一条目重开原文。磁盘副本与原件 SHA-256 相同。DMG SHA-256 为
  `da09f2d4d99843fb9bd16fd351ab5f766a6e00532c1ded7793822467018d7a45`。
- iCloud Drive 实际文件提供方和 iOS 真机仍待验收。
  [离线书库与正文截图](https://github.com/phodal/pero/pull/293)。

## 论文库入口

- 在 `cf052628f` 加本次未提交改动的 macOS arm64 `native-shell` 构建中，用独立 Pero
  配置启动真实 GPUI 窗口和 Papers WebView。检查浅色主题的侧栏和论文库截图，使用
  共享 AppBar 与 DropdownMenu 从「…」打开「研究工作台」。检查内嵌本地书库、关闭
  对话框，并确认原 Papers 标签页恢复显示。本轮覆盖入口迁移、打开和返回。

## 回归命令

- `nsh check shell` 与 `nsh package shell --target web`。
- `nsh package shell --target ios-simulator`，随后在 iPad 模拟器安装、启动。
- PostgreSQL HTTP 集成测试使用 `go -C server test -race -count=1 ./internal/httpapi -run 'TestProtocolReadyCorpus|TestProductionServerKeepsAPaperAndARunReceipt|TestBrowserDispatchesRemoteResearch|TestRunDesktopHandoffAndEvidenceStayWithOriginalRun'`。
- `node --test web/protocol-harness/dispatch.test.mjs web/protocol-harness/session-soft-fail.test.mjs scripts/ci/protocol-ready.test.mjs packages/app-sdk/test/capability-client.test.mjs`，18 项通过。

[工作台运行步骤](../../shell/README.md) · [架构决策](../adr/0048-native-shell-research-workspace.md)
