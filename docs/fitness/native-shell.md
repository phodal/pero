# Native Shell Research Workspace

2026-12-02 的后续验收覆盖真实求解、浏览器退出与另一项目成员读取同一 Run 的原件。[PyBaMM 跨浏览器交接](native-shell-pybamm-handoff.md)。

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

## 紧凑工作台样式

- 2026-12-01，从 `86ae5b09` 加工作树中的 NSH 界面改动构建 Web 包。用 390 px 浏览器和独立的本地样例接口，查看浅色 Papers、明暗项目概览、列表行状态以及完成和运行中详情。确认两个项目可切换，Run 菜单能打开任务输入和事件，部分发布的 JSON 产物可打开并返回原 Run，从该 Run 返回概览。在宽窗确认保留项目侧栏和 Paper 入口。
- 在 iPhone 17、iOS 27 模拟器上启动安装包，观察本地 Papers 的大标题和空库入口。随后用 NSH iOS 开发宿主及同一份界面在浅色和深色各跑一轮，输入样例连接信息，从 Overview 打开 Run，查看部分发布提示，打开 JSON 产物并返回原 Run 和 Overview。截图检查了 UIKit 标签栏选中态、分组列表和详情层级。模拟器使用本地样例接口，真机与生产账号待复验。
- 更新任务优先的 Overview 后，在同一 iPhone 模拟器复拍明暗界面。置顶的运行中任务打开同一 Run 并显示最近活动。已结束的任务从近期列表打开，确认 Run details 可读、部分发布信息与文件预览可用，并可返回原处。仅返回终态任务时，概览无置顶入口，近期结果仍可打开。用 UIKit 菜单切到另一个项目，再从 Project apps 打开 Paper Agent。
- `nsh check clients/native-shell -- --allowImportingTsExtensions` 和现有 AppHost、Viewer 的 23 项测试通过。安装包使用 NSH 预构建 runner。

### #255 手机时间线与 SVG 稿

- 在 iPhone 17、iOS 27 模拟器的 NSH 开发宿主使用本地样例连接，在深色和浅色下分别从概览打开运行中任务、查看最近活动、返回，再打开成功任务。成功状态、部分发布提示以及缺失的 `reference.csv` 可同时读到。打开 `results.json` 后可读到样例正文，也可检查来源摘要。关闭文件回到原 Run，再返回原项目。通过原生菜单切换到空项目并进入 Paper Agent。
- 在应用内浏览器检查 390 px 深色和 320 px 浅色。深色下从运行时间线打开已结束任务，依次核对发布提示、JSON 正文、Run 摘要和返回位置，然后通过项目应用菜单打开 Paper Agent。320 px 浅色使用只有终态任务的样例，实际看过长标题换行、缺失文件提示和标签栏。这两项使用同源本地样例接口。
- 项目概览和 Run 详情的[设计稿](../design-docs/mobile-research-workspace.md)均为独立 SVG。正式 Web 包与 iOS 模拟器包包含矢量天文台及七枚共享 SVG 图标。`nsh check clients/native-shell` 和 AppHost、Viewer 的 23 项测试通过。
- 单独安装采用 NSH 预编译 UIKit runner 的模拟器包后，通过系统控件输入回环地址与样例令牌，从概览进入 Run 并打开 JSON。首次实拍发现文件正文被 WebView 以桌面宽度缩小；共享预览文档声明设备宽度后，重打包并在同一 iPhone、同一文件上确认正文以正常字号显示。Scientific Viewer 的类型检查和 37 项测试通过。此次未覆盖真机、生产账号或发行签名。

### 2026-12-02 书库、时间线和文件行

在 iOS 27 的 iPhone 17 模拟器使用本地样例接口，浅色与深色分别从项目概览打开运行中任务、返回，再打开已完成任务。文件区显示 1 available · 1 missing，打开 results.json 后关闭文件可返回原 Run 和概览。只有终态任务时，在辅助大字号下从失败行打开详情并返回。切到第二个项目 Climate Models，从系统菜单进入 Local papers，再点 Return to workspace，回到 Climate Models。11 英寸 iPad Pro 模拟器上检查了近期任务、Apps 和空目录收起后的概览。交互来自 NSH 开发宿主，另构建了模拟器发行 runner 并在 iPhone 模拟器安装启动。未覆盖真机与生产账号。

## Run 草稿恢复

[设备草稿与派发回执恢复](mobile-run-draft-recovery.md)记录真实浏览器、Go 控制面和 PostgreSQL 的验收路径。

## 回归命令

- 先运行 `node clients/native-shell/prepare.mjs` 准备阅读器和 SVG 图标，再执行 `nsh check clients/native-shell` 与 `nsh package clients/native-shell --target web`。
- `nsh package clients/native-shell --target ios-simulator`，随后在 iPad 模拟器安装、启动。
- PostgreSQL HTTP 集成测试使用 `go -C server test -race -count=1 ./internal/httpapi -run 'TestProtocolReadyCorpus|TestProductionServerKeepsAPaperAndARunReceipt|TestBrowserDispatchesRemoteResearch|TestRunDesktopHandoffAndEvidenceStayWithOriginalRun'`。
- `node --test clients/web/protocol-harness/dispatch.test.mjs clients/web/protocol-harness/session-soft-fail.test.mjs scripts/ci/protocol-ready.test.mjs packages/app-sdk/test/capability-client.test.mjs`，18 项通过。

[工作台运行步骤](../../clients/native-shell/README.md) · [架构决策](../adr/0048-native-shell-research-workspace.md)

## 共享项目 PDF 导入与重开

2026-12-02，390 × 844 Chrome，NSH 0.7.2 Web 包，生产 Go 控制面和独立 PostgreSQL。使用含中文和空格的项目名「量子 Lab d22f0d10」。两个不同的项目 client 使用各自独立的浏览器会话。

1. 第一位研究者从 Paper → Add PDF to project 选取一页的 quadrature-observations.pdf。选择前没有文件请求。随后服务端登记 handle（201）、接收原始字节（202）、返回 Paper 修订（200）。
2. Paper owner 返回 `rev_037fcdec16c597739b0611a707bdfd8d`。修订 SHA-256 `27518aa6f0702f1eb227af18d4a52734503bf4360a80df67c1c138c5454abb85` 与磁盘原文相同。阅读器重新向 owner 取回原文，PDF.js 渲染第一页与文字「Quadrature observations」。
3. 关闭第一个浏览器会话。第二位研究者在 Open by revision 输入同一 ID 和摘要，读取与渲染成功。第三个仅获准访问其他项目的 client 对同一个引用收到 403。

此项覆盖浏览器文件选择、传输与复核。iPad Safari 真机选取文件和原生系统选择器需要单独验收。

## 手机项目审批提醒

在 NSH 0.7.2 的 390 × 844 Chromium Web 包与真实 Go/PostgreSQL 上，已配对机器的所有者从 Overview 看到 Needs approval。同项目的另一位研究者打开同一个项目时，此栏为空。在浏览器测试配置中授予系统通知权限后，使用者仍需通过工作台的 Approval notifications 显式启用提醒。浏览器创建的通知仅包含「Worker approval requested」和「Open Pero to review the command.」。调用该通知的点击回调打开原 Run，选择 Deny 后 Worker 端读取到同一个请求的 denied 状态。这里的请求由验收 Worker 客户端提交，通知点击通过自动化触发。该记录覆盖前台检查与点击路由；另行验收系统通知中心、应用退出后的远程推送。

## 项目论文检索与离线阅读

2026-12-02，两位项目成员分别使用 390 px Chrome。第一位选择并导入 PDF 后，第二位在 Papers 中按不区分大小写的文件名检索并打开原文。无匹配词返回空列表，项目外身份请求同一目录返回 403。早期导入记录保留原 Paper ID 和 SHA-256，缺少文件名时用原 ID 显示。

在同一浏览器配置中，两位使用相同显示名的成员先后登录，只有保存者能看到下载项。保存者重新登录、断开网络后，PDF.js 仍能显示页面文字和画布。重新联网后将该测试账号移出项目，再打开下载项收到 403，设备目录清除了该项目的副本。下载操作和在线检查使用相同的项目权限与固定修订。冷启动需要重新登录。

Android 15 / API 35 模拟器使用系统安装的 Chrome 124，在 412 CSS px 宽窗口打开 `battery-handoff`。第二位成员从 Paper Agent 的批注返回 Chen 等人论文第 2/23 页，画布高亮与 owner 保存的矩形一致。随后在 Source details 保存该修订，切断浏览器网络，重新打开 23 页原文并从第 1 页翻至第 2 页。原文 SHA-256 为 `4e6f5271cc7e43bfc027133741358e08d0ef177bd7543a4c8b3127c80100bb9f`。[批注及账号隔离](shared-paper-highlights.md)

同一 Android Chrome 打开研究 Run `run_4b4b18c2e6bb03f86b2cc5baabb10e54` 的 `result.jsonl`，在 SVG 中触选末点并读取 600 s、3.4669651266763566 V。表格的 61 组数值和原件一致，曲线所在文档宽 412 CSS px，无横向溢出。[原件与图表验收](native-shell-scientific-curves.md)

[从 Chen2020 论文、iPad 派发和手机曲线到 Notebook Finding 的同一条运行](native-shell-chen-handoff.md)。

## 移动工作台语言

2026-12-02，iPhone 17 模拟器在中文语言偏好下，通过本机测试服务从论文库进入共享工作区，打开运行中的任务并返回，再打开已成功任务的文件预览并返回概览。状态、文件计数、按钮及辅助功能标签使用中文，项目名、任务名和文件名保留原值。法语偏好下同一路径使用英文。iPad Pro 11 英寸模拟器在中文偏好下从论文库进入宽屏项目概览。

独立 Chromium 阅读器以相同的中文目录生成文档，验证了两页 PDF 的翻页与页码、批注控件，以及放电曲线的空状态、有效数据计数和键盘选择末点。此项覆盖嵌入文档，不涵盖真机 WebView 或旁白朗读。
