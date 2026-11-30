# Native Shell Research Workspace

2026-11-30。Pero 基线 `5331de277`，NSH v0.7.2（`0c29b5e`）。范围是 [#255](https://github.com/phodal/pero/issues/255) 的 Foundation 首版。后端使用生产入口 `server/cmd/server` 和独立 PostgreSQL，通过回环地址访问。

| 运行面 | 实测 |
| --- | --- |
| Web 静态包 / Chromium | 实际同源部署下通过 client token 打开项目，在 1200 px 浅色和 390 px 深色窗口检查导航和状态。窄窗可切换项目。打开原文并翻页，错误 revision 返回 stale。通过现有路由向已登记 Worker 派发。拦截并丢弃首次成功回执后，页面重试沿用请求 ID，返回同一 Task/Run。 |
| Web / 项目隔离 | 另一个获准客户端重开相同 Task/Run 并读取完成摘要。通过另一条 Run 的既有 Desktop 产物链路写入和读取 `actions.json`，按清单校验 SHA-256 后看到文本。项目外身份访问产物被拒绝。 |
| macOS AppKit / NSH GPUI 开发宿主 | 真实原生窗口中完成授权、打开项目和请求指定 Paper 修订。GPUI 窗口已检查登录画面，开发宿主脚本进入 Paper 页面。Pero Desktop 内嵌还需对齐 GPUI 依赖。 |
| iPad Pro 11-inch M5 模拟器 / iOS 27 | 正常构建的模拟器包安装并启动。NSH 使用预编译 UIKit runner。两个临时验收包自动填入相同控制面的测试凭据，分别实际渲染该论文第一页，并从服务端重开浏览器提交的同一 Run。模拟器输入自动化没有完成，凭据和目标由临时启动代码提供。 |
| 物理设备、签名安装包、生产账号 | 待验收。 |

Paper 使用 [Attention Is All You Need v7](https://arxiv.org/abs/1706.03762v7)。
导入回执的 Paper ID 是 `rev_a45f03b1e776f87f1538134fcb8d1af2`，原文 SHA-256 为
`bdfaa68d8984f0dc02beaca527b76f207d99b666d31d1da728ee0728182df697`。
Chromium 与 UIKit WebView 显示同一修订。浏览器提交和 iPad 重开的 Run ID 为
`run_71d4221d2d81c15bd96b6e0fe5df472d`。测试 Worker 客户端经既有 HTTP 接口领取并完成该 Run。
第二条 Run 的产物验证使用真实存储和授权路由，文件为测试数据。本轮未执行科研计算。

## 回归命令

- `nsh check shell` 与 `nsh package shell --target web`。
- `nsh package shell --target ios-simulator`，随后在 iPad 模拟器安装、启动。
- PostgreSQL HTTP 集成测试使用 `go -C server test -race -count=1 ./internal/httpapi -run 'TestProtocolReadyCorpus|TestProductionServerKeepsAPaperAndARunReceipt|TestBrowserDispatchesRemoteResearch|TestRunDesktopHandoffAndEvidenceStayWithOriginalRun'`。
- `node --test web/protocol-harness/dispatch.test.mjs web/protocol-harness/session-soft-fail.test.mjs scripts/ci/protocol-ready.test.mjs packages/app-sdk/test/capability-client.test.mjs`，18 项通过。

[工作台运行步骤](../../shell/README.md) · [架构决策](../adr/0048-native-shell-research-workspace.md)
