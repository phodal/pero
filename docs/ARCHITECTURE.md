# Pero Architecture

Pero 面向研究者、Agent 与计算环境，围绕 Project 组织上下文、任务、执行记录与结果复核。目录一节记录当前仓库布局。后文的服务拓扑是建设方向，不代表图中每个模块已经实现。

当前首版接线以 [ADR 0001](adr/0001-electron-gpui-bootstrap.md) 和
[ADR 0002](adr/0002-remote-task-dispatch.md) 为准：`server/` 是 Go 控制面，
`crates/pero-runtime` 持有 Rust ACP 接入，`crates/pero-worker` 是独立远程执行入口，
`protocol/` 保存版本化契约。较早的顶层 `cloud/`、`daemon/` 草图没有建成，见目录一节；不要据此再并行实现一套执行器。

本地 App 机制以 [ADR 0007](adr/0007-local-app-platform.md) 为准：Rust Host
管理安装、启停与 Python 后端，GPUI 管理导航和面板区域，Web 层承载独立来源的
HTML iframe。`apps/virtual-cell` 是首个接入实例，`apps/paper-agent` 提供 Python
论文快照、引用校验和报告工作流。`packages/app-sdk` 提供主题、语言、活动状态、
本 App 后端接口，以及声明 `agent` 权限后的有界 Host 会话接入。会话和审批仍由
Host 管理；Paper 的领域读取与研究台账经声明路由接入 Agent。
Task/Run 与远程 App 部署尚未与此机制连接。

[ADR 0036](adr/0036-mcp-apps-host-runtime.md) 将标准 MCP Apps 渲染与生命周期提取到
`packages/mcp-apps`。Host 继续拥有 MCP 连接、资源绑定和授权，首个业务消费者是
读取已保存修订的 Notebook Inspector。工具结果可在会话内呈现并展开到工作台内容区，
两种布局沿用同一个视图和会话绑定。重启后恢复只读结果和来源，Notebook 版本链接
可打开已保存的修订。Run/Artifact 关联仍待实现。

App 安装和执行仅依赖 Pero 自身的 App SDK、Host 与声明式后端协议；
不需要外部 Point SDK checkout、兼容运行包或 Project 二进制。

[ADR 0032](adr/0032-ai4s-notebook-block-editor.md) 定义 AI4S Notebook 的编辑与表格边界：
继续用 Tiptap / ProseMirror 做块编辑，ExcelJS 与现有公式引擎服务内嵌表和
XLSX，Univer 作为大表与高级函数的首选候选；科研块由 Notebook 保存证据身份与
修订，专业编辑与计算留在对应 App。验收见 [Notebook 验证](fitness/notebook.md)。

[ADR 0027](adr/0027-app-agent-plugins.md) 增加独立的 App Agent Plugin 声明、
本地插件依赖与会话装配。App 声明领域指引、现有写入工具白名单和连接内调用预算；
独立插件包提供 Skills 与 MCP。Rust Host 安装缺失的本地依赖、保留用户停用选择，
并为 App 会话冻结指引与 MCP 配置。共享 App Use 适配器执行工具准入，ACP 继续
拥有会话与 MCP 生命周期；不引入 Point runtime 或通用模块插件加载器。

Skills 市场复用这些执行边界：内置 Skills App 读取固定来源目录，Rust Host
保存当前 profile 的安装版本与后续普通会话选择，Go 插件获取/检查生成单技能视图。
新普通 Pero 会话冻结所选插件目录并记录版本；App 会话继续由原有声明装配。
聊天“技能”来源直接读取当前 profile 的已安装快照，允许用户在未打开全局装配开关时
显式选择；解析校验固定内容并沿原 ContextReference 发送，不复制全局目录或自动启用。
取消和关闭由获取进程的 owner 处理，更新不改写已有会话。当前适配静态 skill，
保留其固定仓库内可定位的 Markdown 引用资源；目录记录不代表科研或宿主认证。范围与实际证据见
[Skills 市场验证](fitness/skills-marketplace.md)，需求由 [#156](https://github.com/phodal/pero/issues/156) 跟踪。

[ADR 0025](adr/0025-connectors-app.md) 将 Connectors 管理界面作为 Workbench App
接入。App 声明 `connectors` 权限，Rust Host 校验其启用状态；Electron Main
和 Native 壳装配同一个管理器、系统凭据与便携 MCP 驱动。Native 经私有 stdio
适配共享管理器，凭据保存在系统存储。Agent 通过 Host 创建的 ACP 会话
访问冻结的连接和工具白名单，不能通过 MCP 修改配置、凭据或权限。端点绑定真实
会话身份，配置变化令旧快照失效，关闭会话回收连接；既有 per-Agent MCP 设置
继续保留为直接 ACP 授权。当前开发验收与账号、平台及安装包缺口见
[Connectors 验证](fitness/connectors.md)。

## 跨设备研究工作台

[ADR 0048](adr/0048-native-shell-research-workspace.md) 定义 [#255](https://github.com/phodal/pero/issues/255) 的 Native Shell-first 路线。
`shell/` 以同一套 NSH TSX 装配共享 Project、Paper 和 Runs，Paper 原文通过隔离的 PDF.js 阅读器展示。
App SDK 复用 scoped Client API，Go 控制面继续拥有项目授权、任务和 Run，Paper owner 保留修订身份，Worker 执行与发布回执。
项目可将 Paper 批注和 Notebook 条目分别绑定到对应 App。控制面校验项目权限、原文或 Run 产物身份，App 持久化科学对象及修订。下载的 PDF 和未提交的草稿位于设备的账号与项目范围内。移动端和 Desktop 可以按同一 Run、generation、文件摘要交接 Evidence。[Native Shell 验证](fitness/native-shell.md) · [Notebook 修订](fitness/shared-notebook-finding.md)。

## 本地研究项目

[ADR 0028](adr/0028-local-research-projects.md) 定义本地 `ResearchProject`：独立身份、
研究目标、可选目录与 App 对象引用由 Host 的运行时设置持久化。工作台默认打开
概览，汇总显式关联的 Paper 论文/研究记录和 Control Lab、Lab 实验；读取现有
App 后端的公共摘要，再通过 App location 打开原记录。项目只保存对象与观察版本
的引用，不复制科学数据，不建立第二套实验、验证或执行状态。目录在保存前沿用
Host 的规范化回执；共享任务和远程 Worker 继续走已有控制面链路。已实现范围与
运行证据见 [研究项目验证](fitness/research-projects.md)。

## 可组合应用与产品

[ADR 0026](adr/0026-hpc-benchmark-library.md) 定义 HPC 基准库与 Compute 的分工：
App 保存版本化方法、固定输入、独立检查和比较证据，ReFrame 执行已选择的基准。
Compute/Host 继续拥有机器、授权和通用执行生命周期。首版使用本地 CPU 参考方法；
Slurm、多 MPI ranks 与 OpenFOAM 的真实站点验收单独记录，不能由本地参考结果代替。

产品装配以 [ADR 0008](adr/0008-product-distributions.md) 为准，区分三个概念：

- **App** 拥有领域界面、数据与可选后端，由 `app.json` 声明。相同 App 可在工作台内运行，也可成为独立产品的入口。
- **Product** 拥有交付身份、版本、所选 App、壳、入口和运行时策略，由 `packages/product` 的不可变类型统一校验；产品定义位于 `products/`。
- **Distribution** 是为具体平台与架构组装的产物，不增加运行时服务或任务状态机。

当前两种装配路径：

```text
领域 App + App SDK + Rust Host
  ├─ workbench：Electron + GPUI/Wasm 导航 + 共享 ChatPanel → Pero 工作台
  └─ app：Electron App 壳 + 领域面板 + 可选 chat-only Wasm + 所选运行时 → 独立产品
```

两条路径复用 `DesktopApps` 代理与 Host 的 App 生命周期实现。独立产品使用自己的 Host 进程、配置和领域数据目录；这不表示多个产品已连接到一个共享 Host 服务。App iframe 不持有 Electron preload 或后端凭据。控制面按共享任务需求接入，独立 App 的本地计算无需 Go 服务或 PostgreSQL。

### 共享 GPUI App Chat

[ADR 0012](adr/0012-shared-gpui-app-chat.md) 定义两条共享实现的装配路径：
`crates/pero-chat-ui` 拥有 Composer、消息流、折叠和已报告用量的展示；工作台的
`pero-ui` 与独立入口 `pero-chat-web` 依赖它。共享 Rust crate 不等于共享 Wasm
实例：工作台在原有 GPUI 应用内复用同一个 `Entity<ChatPanel>`，独立产品则把
chat-only Wasm 放在 `pero://chat/chat.html` iframe 中，不加载完整工作台导航。

工作台的项目、任务和 App 可展开同一个右侧聊天栏；会话、项目、任务和 App
以稳定身份进入内容标签，关闭标签只收起视图。聊天栏宽度与开闭状态通过 Host
保存，窄窗切换为聊天视图并保留领域 App iframe。布局与标签语义见
[ADR 0013](adr/0013-workspace-content-tabs.md)，本轮验收见
[Workspace 验证记录](fitness/workspace.md)。
`AppChatScope { app, panel }` 将会话与来源面板关联，切换时保留各范围最近会话和
草稿。scope 不授予工具、文件或跨 App 权限。独立产品继续使用自己的 Host 和
数据目录，不与另一个产品或工作台共享运行中的 GPUI Entity。

[ADR 0021](adr/0021-floating-app-chat.md) 补充浮动与 App 内嵌呈现：工作台
单面板 App 可以切换浮窗，独立产品可以展开浮窗；App SDK 的
`AppConversation` 可声明一个区域，由受管父壳绑定当前 App scope 并放置已有
聊天。嵌入不授予额外权限，独立产品仍使用自己的 chat-only iframe。实际开发
Desktop 测试与剩余边界见 [验证记录](fitness/floating-app-chat.md)。

App SDK 的 `useAppChat().open()` 和 `compose(text)` 只打开聊天或填入草稿，
由宿主确认消息来自受管 App iframe；它们不自动发送。用户在共享 Composer
中提交后，命令仍经已有 Host 的 ACP、授权、工作区租约与取消路径执行。消息、
模型配置、权限请求及会话历史不由领域 App 后端另建实现。

`Product.chat` 默认 `false`；显式启用时，产品构建包含 chat-only Web/Wasm 产物
和 Agent adapters。`products/virtual-cell-chat` 是使用系统 Python 的开发装配示例，
原 Virtual Cell 产品继续使用其已有运行时策略。两者包体、Agent 准备条件、目标
平台和安装包验收分别记录，见 [App Chat 验证记录](fitness/app-chat.md)。
用量只展示 provider 实际报告的数据，缺失值不估算成真实消耗；产品装配与本地
源码检查不代表 Electron、签名包或真实 Agent 已通过验收。

### Agent App Use

[ADR 0014](adr/0014-app-use.md) 补齐 Agent → App 方向：Rust Host 通过 ACP
`session/new` 提供本机 MCP `app_use`，Desktop 绑定实际会话、面板实例、动作与授权，
父壳通过受管跨来源 iframe 桥接 App SDK 的语义状态和操作。Workbench 与独立
Product 共用此实现。普通会话可发现已挂载 App；App 会话限定对应面板。语义状态
可读保留的隐藏面板，操作与截图要求面板可见、活动且未被覆盖。

审批遵循 Agent 会话策略：自动模式直接执行，Agent 明确询问时使用 Chat 审批卡片；
Desktop 不再追加人工确认。只读会话授权可在 App 状态条撤销。语义操作、
有限 DOM 操作、面板截图、等待、计划和独立验证均有实际链路。执行成功不等于
验证通过，截图也不自动成为结论。Composer 支持冻结对象引用、截图与区域标注；
会话文件只通过绑定 App/任务的临时输入引用传入。`app_describe/app_write` 使用
安装包声明的数据路由，写入沿用同一 Agent 审批策略；后端继续拥有领域校验。
Host 内置 `/app-use` 工作流，完整回执保存会话、任务、实例、裁剪、时间与图片哈希。
具体证据和剩余平台边界见
[App Use 验证](fitness/app-use.md)。

Electron Browser Use 通过同一个经过认证的 MCP 连接提供 `browser_use`。工作台为
选中会话逐个授权可见的 HTTP(S) 标签实例和站点来源。`WebPages` 拥有浏览器实例和
历史，同一 URL 的独立标签按实例恢复。隔离世界提供受限观察、语义定位、表单状态和同源 iframe 操作。
定位与条件等待返回绑定当前文档的观察引用。Desktop 在获准的 Chromium 标签派发
可信单击、双击、悬停、键盘和滚轮事件，并保存本地观察、区域截图和操作回执。网页打开的新标签
按独立实例授权。上传使用当前会话已有的冻结文件引用。下载支持同源链接和网页产生的 Chromium
下载事件，包含 Blob 文件，并由既有 Host Artifact 链路冻结文件及返回版本回执。
macOS Pero Native 通过同一个会话 MCP 提供 `browser_use`，授权入口在 Web 标签工具栏。
Workbench 持有 WKWebView、标签授权和可见性，连接器复用页面语义、文件引用和本地回执，
可信输入由工作台发送到自己的网页视图。Native 支持同源标签创建、授权标签切换与关闭，
历史遍历、滚轮、视口截图、同源链接下载，以及 `click` 后网页触发的新标签回执。
Electron 也支持下载按钮触发的原生下载事件。
外部 Chrome 通过 Pero MV3 扩展和 Workbench 的回环 Relay 接入同一个 `browser_use`。
Workbench 下发一次性配对码，绑定当前选中会话与 Chrome 配置。配对后可列出普通网页标签，
站点获准后才可读取和操作页面，调试器在首次获准的页面操作时挂载。页面操作绑定活动标签和当前文档，
沿用 Agent 回合准入和回执。
Chrome 与 Workbench 都可断开连接并释放调试器。
开发者诊断通过同一标签授权链路，另需开启工作台模式并批准当次采集。Electron 的内嵌
Chromium 和两个工作台配对的 Chrome 都通过隔离世界调用浏览器 WebMCP API。每次调用
需审批，工具 ID 绑定发现时的文档和注册。
移植范围及验收见 [Browser Use 验证](fitness/browser-use.md)。

普通 Workbench 会话还可以用 REPL 编排这些工具。Electron Main 装配
`javascript_repl`，在 QuickJS worker 中运行移植自 Qwen Code 的跨单元绑定语义。
macOS Native 连接器装配 `python_repl`，在系统沙箱中运行 CPython。发布包携带固定版本，
开发构建调用 Xcode 或 Command Line Tools 的 Apple Python。两个入口
使用同一 MCP 会话，脚本通过 `cua.browser` 和 `cua.computer` 逐步调用现有 Host
工具。Agent 会话策略审批 REPL 调用，Host 在每个动作检查会话、标签或目标授权，
并保存原有回执。重置、取消或关闭会话时销毁解释器。
开发命令和功能验收见 [Pero REPL 开发技能](../skills/pero-cua-repl/SKILL.md)。

Paper App 的提问、选区与比较通过 SDK 冻结引用进入共享 Chat 草稿，用户提交后在
同一 Host Agent 会话内调用声明的研究准备、`research-step`、续研与报告保存路由，
逐步读取冻结 PDF、检索、回读已观察片段、保存发现与缺口并提交报告。
Paper 只展示持久研究记录、报告、引用与矩阵，不再拥有第二个 Composer 或会话轮询。
Python `ResearchStudy` 保存领域台账，执行、取消和授权仍由 Host 拥有；
它不增加研究调度器。Host 创建的 App 绑定会话可在后台访问本 App 的声明
数据路由，UI 操作与截图继续受选中会话和可见性约束。范围及验证分别见
[研究设计](design-docs/paper-research-agent.md) 与
[研究验收](fitness/paper-research-agent.md)。

系统桌面操作的值契约由 [ADR 0016](adr/0016-computer-use-contract.md) 定义：
`protocol/computer-use.tsp` 生成观察与动作 Schema/TypeScript，`pero-contracts`
持有 Rust 类型和纯函数操作准入。契约绑定运行实例、目标、观察和截图坐标，
执行回执区分已执行、拒绝和结果未知。Electron Desktop 通过既有 MCP 和
选中会话权限接入独立原生进程。`use/computer/` 的共享执行核心维护观察和回执，
按 Cua 的平台分派方式接入 macOS、Windows、Linux X11 驱动；
macOS/Windows 从固定 Point 源码构建，Linux 使用 X11/XTest。
Host 保存设置开关，Desktop 保存输入回执与截图证据，停止时确认进程退出。
macOS AppKit 与 Linux X11 窗口已有实际输入效果验证，Windows 已通过交叉编译；
真实 Agent、安装包与平台剩余边界分别记录在 [验证记录](fitness/computer-use.md)。

### 从产品装配到领域组合

可借鉴 Point 的[可组合交付](https://github.com/phodal/point/blob/main/docs/adr/0153-composable-delivery-and-harness-over-harness.md)原则：组合单元围绕领域目标，方法和结果契约保持稳定，执行实现可以替换。PBC 在此描述封装领域功能的设计方向，不新增一个同名运行时或注册中心。

| 范围 | 当前状态 | 后续接线 |
| --- | --- | --- |
| App 界面与领域计算 | Virtual Cell 的本地界面与 Python 后端已接入 | 按具体领域需求扩展方法 |
| 产品交付 | 工作台与独立 App 壳；Virtual Cell macOS arm64 开发包已有验证记录 | 更新、迁移与其他平台打包需分别实现和验证 |
| Agent 协作 | 共享 GPUI ChatPanel、Host ACP 会话、取消与审批；Paper 通过 App 工具保存研究与精确证据 | 其他领域工具与结构化上下文需分别接线和验收 |
| 方法、任务与验收组合 | Paper 有本地研究台账；App 尚未接入 Task/Run 或控制面产物登记 | 明确输入、输出、方法版本与验证规则，再接已有执行与复核边界 |

领域包可逐步组合界面、方法、上下文、工具和验证规则；当前 `app.json` 与 Product 配置只承载已实现的范围。Product 负责选择交付内容，Host 负责本机进程、凭据和执行，控制面负责共享任务及协调。独立产品继续调用这些所有者，领域 App 不另建通用调度、审批或任务状态机。

当前构建与验收范围见 [Product 验证记录](fitness/products.md)。产品装配通过不代表科学方法或研究结论已获接受。

## 目录结构

下面是仓库里已提交的源码目录。不含本地构建产物（`node_modules/`、`target/`、`bazel-*`、`test-results/`）。

```text
pero/
├── ROADMAP.md
├── .github/                 # Actions 工作流
├── apps/                    # 本地 Web 面板与可选 Python 后端
│   ├── automations/
│   ├── compute/
│   ├── connectors/          # Connectors 管理界面
│   ├── control-lab/
│   ├── data/
│   ├── environments/        # 软件观察与本地准备界面
│   ├── hpc/
│   ├── insights/
│   ├── lab/
│   ├── lcms2yield/
│   ├── notebook/
│   ├── paper-agent/
│   ├── scientific-viewer/
│   ├── skills/
│   └── virtual-cell/
├── crates/
│   ├── pero-chat-ui/        # 共享 GPUI 会话组件
│   ├── pero-chat-web/       # 独立 chat Wasm 入口；Host 仍拥有 ACP 会话
│   ├── pero-content-worker/ # 浏览器 Worker 中的内容分析入口
│   ├── pero-contracts/      # 协议与 Host 的 Rust 类型
│   ├── pero-host/           # stdio JSONL Host
│   ├── pero-reader-web/     # 不带 Host 的 GPUI 阅读器 Wasm
│   ├── pero-runtime/        # ACP 会话、App 目录、科学环境模型
│   ├── pero-theme/          # 共享外观定义
│   ├── pero-ui/             # GPUI Wasm 工作台
│   ├── pero-worker/         # 独立远程执行入口
│   └── session-analysis/    # 单份会话记录的纯 fold，不是 harness
├── deployment/              # 任务中心与 agent sandbox 的部署说明
├── desktop/                 # Electron 壳
├── docs/
│   ├── adr/
│   ├── assets/
│   ├── design/
│   ├── design-docs/
│   ├── en/                  # 生成的英文原型
│   ├── examples/
│   ├── exec-plans/
│   ├── fitness/
│   ├── index.html           # 生成的中文原型
│   ├── issues/
│   └── research/            # 产品、交互与技术调研
├── environments/            # Linux Desktop 镜像与启动脚本
├── experiments/             # 试验记录，不是产品运行时
├── harness/
│   ├── examples/
│   ├── go/                  # 独立 Go module：Agent loop 与 ACP stdio
│   └── tools/
├── locales/                 # 工作台文案
├── packages/
│   ├── agent-runtime/
│   ├── app-infra/
│   ├── app-sdk/             # Web App SDK 与共享控件
│   ├── connectors/          # 连接器领域与管理组合
│   ├── content-source/
│   ├── icons/
│   ├── mcp-apps/            # MCP Apps 渲染与生命周期
│   ├── molecule-viewer/
│   ├── notebook/            # 版本化 Notebook 块与表格计算
│   ├── paper-reader/
│   ├── pero-design/         # 组件契约与目录
│   ├── product/             # 不可变 Product 模型与校验
│   ├── scientific-runtime/
│   └── source-extraction/
├── pages/                   # 交互原型源码
├── patches/                 # GPUI 依赖补丁
├── products/                # 工作台与独立产品交付配置
├── protocol/                # TypeSpec 契约
├── resources/               # 应用图标与标志
├── scripts/                 # 仓库工具链
├── server/                  # Go 控制面（module github.com/phodal/pero/server）
├── shell/                   # 跨设备研究工作台
├── skills/                  # Pero Agent 技能
├── spec/                    # 设计 token 与组件契约（design.tsp）
├── tests/                   # 契约、构建与桌面验收
├── use/
│   ├── computer/            # Computer Use 原生可执行文件
│   └── connectors/          # 独立 Rust MCP worker
└── web/                     # Wasm 加载与共享静态资源
```

`apps/connectors` 呈现 Workbench 管理界面，`packages/connectors` 持有连接器领域以及 connect、probe、OAuth 转移，`use/connectors/worker` 作为独立 Rust MCP worker 持有协议连接与子进程生命周期，Electron 保管加密凭据，Rust Host 准入 `/host/connectors`，这些都是实际工作（[ADR 0025](adr/0025-connectors-app.md)）。

顶层 `environments/linux-desktop` 提供桌面镜像与启动脚本。`apps/environments` 是软件观察和本地准备界面并把探测交给 Rust Host，`server/internal/environments` 负责 Kubernetes 资源的绑定、供给与释放且不授予 Agent 执行，`harness/go/environmentservice` 监督显式拉起并活过单次 Agent 进程的服务进程组，科学环境的匹配与 Use 转移在 `crates/pero-runtime/src/environments`，使用记录在 `crates/pero-runtime/src/environment_use_store`（[ADR 0029](adr/0029-ai4s-environments.md)）。

`harness/go` 是独立于 `server` 的 Go module（`github.com/phodal/pero/harness/go`，`go.mod` 声明 Go 1.25.0，`server` 声明 Go 1.24，仓库没有 `go.work`），提供 Agent loop 和 `cmd/pero-agent-acp` 的 ACP stdio 入口，模块内部把 `github.com/phodal/pero/harness/go/runtime` 别名为 `point`，这个名字是遗留，不是另一个 module。

早期草图里的 `contracts/`、`cloud/`、`daemon/`、`delivery/` 没有建成，不要创建这些目录，对应职责今天在 `server/`、`crates/pero-host`、`harness/go` 和 `use/`。

## 语言与技术栈

| 语言 / 技术 | Pero 中的职责 |
| --- | --- |
| **Go** | Cloud 协调服务、Agent Harness、执行机器 daemon；管理任务、Session、授权、租约、取消与恢复 |
| **Python** | AI4S 科学计算、数据处理、模型与科研方法适配，以及需要独立环境的 App 后端 |
| **JavaScript / TypeScript** | Desktop 主进程与预加载桥接、Web 工作台、App 界面和 SDK |
| **HTML / CSS / JavaScript** | 当前可运行的交互原型与中英文静态页面（`pages/` 与 `docs/`），尚未接入真实协调服务 |
| **Swift / Rust（按需）** | 系统权限、设备控制、原生服务及特定渲染或计算能力；按具体能力选择，不作为首期前提 |
| **Kotlin Multiplatform（后续评估）** | 有跨端需求时提供基于同一协议的客户端；不作为首期前提 |

语言按职责选择。先固定协议和权威边界，再接入具体实现。

### Go for Cloud and Harness

Go 承担长期运行的协调与执行管理，Cloud 和执行机器分开部署：

- **Cloud**：Project、成员权限、共享上下文、任务依赖、分派、执行状态、产物登记与复核决定。
- **Harness**：Agent loop、Session、工具注册、模型调用，以及 ACP / MCP 等执行和工具协议适配。
- **Daemon**：部署在个人电脑、实验室服务器或云端执行机器上，管理获准工作区、执行进程、心跳、取消与恢复，并返回事件和产物引用。

Cloud 与 Host 分工：协调服务拥有团队与 Project 权限，执行端拥有本机文件、工具、凭据与进程。界面和科研应用复用这些边界，不另建一套审批、任务状态或重试系统。Cloud 能记录离线 Worker 的状态，但不能因此使用它的本机工具。

Pero 的 `harness/go` 提供基于 DeepSeek Agent 提取的 Agent loop 与 ACP stdio 入口。Desktop 将编译后的 `pero-agent-acp` 注册为首次使用的默认 Agent，通过已有 Rust Host 的会话、审批和取消链路接入；用户保存的 Agent 选择优先。配置与启动说明见 [Desktop](../desktop/README.md)。

### Python for AI4S and Apps

Python 用于科研方法和领域计算，保持科学依赖与平台控制面分离：

- 通用计算参考 NumPy、pandas、SciPy、Matplotlib；按科研任务选择 RDKit、PyBaMM、pymatgen、Scanpy 等领域依赖。
- 每个方法声明输入、参数、数据与方法版本、环境要求、输出和检查规则；依赖通过 `pyproject.toml` 和锁定环境管理，不把全部科研依赖装进 Desktop。
- App 可以提供 Python 后端，由执行端启动并经授权代理访问；计算也可以交给获准的远程 Worker，具体适配需单独实现。
- Python 返回结构化结果、产物引用和执行记录；任务权限、租约与接受决定仍由 Go 控制面及执行权威管理。

Python 后端由 Host 监督，并按领域声明工作流依赖；数据分析可以放在独立环境中。接入某个方法不代表已接入相应模型或完成科学验证。具体科研后端以可检查的 Python 实现为准。

### JavaScript / TypeScript for Desktop and Web

**Electron + Node.js + Chromium** 组合：主进程装配窗口、浏览器与本机服务，预加载桥接提供有界接口。Agent 和科研计算运行在 Go / Python 进程或获准 Worker 中，由执行端统一管理。

当前工作台采用 GPUI Wasm；App 界面采用独立 HTML / JavaScript / TypeScript，可使用 React。App SDK 提供主题、国际化和本 App 的后端接口，Web 面板不共享工作台的 Electron 桥接对象。Desktop 通过已有 Rust Host 提供本机执行入口。

当前 Pero 原型采用原生 HTML / CSS / JavaScript，通过 `pages/scripts/build.mjs` 生成中英文页面。数值示例和导出在浏览器执行；GitHub、协作者、Agent 与远程执行仍为模拟，页面状态不等同于持久 Project 数据。

Swift / Rust 只在确有原生能力需求时引入。列入按需语言不代表 Pero 已支持这些能力或完成多平台交付。

## 跨进程协议与数据

- 以版本化契约描述 Task、执行尝试、产物、验证和接受决定；Cloud、Harness、Python App 与界面共享协议，不共享内部状态实现。
- 当前界面通过 HTTP API 与轮询读取协调服务，Worker 主动连接并携带执行租约；可续接 SSE 与统一 Host 接入仍待实现。ACP 用于 Agent 后端接入，MCP 工具接入仍在规划中；两者均不替代协调服务与执行端之间的授权协议。
- PostgreSQL 已保存 Task、Run、Worker 与来源记录；完整 Project journal、知识同步和用于提交包、日志与报告的对象存储仍在规划中。
- 输入、方法、环境和产物绑定具体版本。运行成功、独立验证与研究结果接受分别记录；重要外部写入按权限执行，效果未知时先对账，避免直接重放。

## Daemon、环境与首版服务拓扑

首版按 **Cloud 协调 → Host 执行 → 环境绑定 → 产物验证与复核** 组合。Go 服务负责共享执行协调，daemon 部署在执行机器上。下图为目标接线，虚线标记后续扩展。Temporal 可选择启用单轮编排及带独立验证和人审的 PyBaMM 双轮流程。

```mermaid
flowchart TB
    UI["Web / Desktop 工作台"]
    GH["GitHub：任务入口与协作状态"]

    subgraph Cloud["Cloud：Go 控制面"]
        API["API / 鉴权 / GitHub 适配器"]
        PR["Project / Task / Run 协调"]
        REVIEW["产物登记 / Verification / Decision"]
        DB[("协调数据：PostgreSQL")]
        API --> PR
        PR --> DB
        REVIEW --> DB
    end

    subgraph Campaign["共享研究流程（ADR 0037）"]
        TEMPORAL["Temporal Service：流程历史 / 计时 / 重放"]
        ORCHESTRATOR["Go 编排进程：ResearchCampaign Workflow / Activity"]
        TEMPORAL <-->|"Workflow / Activity 任务"| ORCHESTRATOR
    end

    subgraph Host["执行机器：本机 / 实验室 / 云端"]
        ENTRY["Host 入口：daemon 配置与准入"]
        MANAGED["受管执行：会话 / 事件 / 取消 / 恢复"]
        BACKEND["执行后端：Go Harness / ACP / Codex"]
        ENV["environments：Template / Instance / Use / 快照"]
        OWNER["实际 Owner：资源观察 / 授权 / 释放"]
        RESOURCE["工作区 / Python 环境 / 容器或设备"]
        VERIFY["独立验证适配器：delivery / 科研检查"]
        LOCAL[("本机执行日志与续接记录")]

        ENTRY --> MANAGED
        MANAGED --> BACKEND
        MANAGED --> LOCAL
        ENTRY -->|"冻结资源绑定与本次 Use"| ENV
        ENV --> OWNER
        OWNER --> RESOURCE
        OWNER -->|"获准执行目标"| MANAGED
        REVIEW -->|"固定候选与验证规则"| VERIFY
        VERIFY -->|"单独申请验证 Use"| ENV
    end

    ART[("产物存储：候选 / 数据引用 / 日志 / 报告")]
    POOL["后续：Host Pool 策略"]

    UI <-->|"HTTP / SSE"| API
    GH <-->|"获准的事件与状态同步"| API
    API -->|"共享项目：启动 / 观察 / 取消"| TEMPORAL
    API -->|"认证审批 Update"| TEMPORAL
    ORCHESTRATOR -->|"项目授权：幂等提交 / 精确 Run 观察和取消"| API
    ORCHESTRATOR -->|"独立验证和审批回执"| API
    PR <-->|"认证执行通道：请求 / 事件 / 原 ID 对账"| ENTRY
    BACKEND -->|"产物与执行回执"| ART
    ART -->|"精确候选引用"| VERIFY
    VERIFY -->|"验证回执与环境快照引用"| REVIEW
    REVIEW -->|"显式授权的发布请求"| API
    PR -.-> POOL
    POOL -.-> ENTRY
```

[ADR 0037](adr/0037-temporal-research-campaigns.md) 为共享 Project 引入 Temporal，
由一个有限的 Campaign 串联计算、独立验证、人审和下一轮。Temporal 保存流程推进状态，
Go 控制面记录冻结计划、审批、精确 Run 与证据引用。启动和审批通过 Pero 鉴权。
计算继续由现有 Rust Worker、Host 和获准环境执行。本地 Project 和 Automation
沿 [ADR 0028](adr/0028-local-research-projects.md) 与 [ADR 0024](adr/0024-event-driven-automation.md)
运行。普通 Campaign 支持一次冻结轮次，按顺序运行最多八个试验，并在结果未知时等待原
Run 对账。PyBaMM 双轮流程用独立 checker 验证两次原 Run 的结果，第一轮证据通过后等待
项目成员审批，落库后推进第二轮。首个用例和验收任务见
[Compute Epic #249](https://github.com/phodal/pero/issues/249)。

### 状态与权限归属

| 模块 | 拥有的状态和职责 | 接线约束 |
| --- | --- | --- |
| **Cloud 协调** | Project 权限、Task、冻结输入、Run、目标 Host 绑定、产物登记与接受决定 | 只分派获准任务；节点在线和容量报告不等于执行授权 |
| **Temporal 研究流程** | Campaign 步骤、等待及冻结的试验预算 | Activity 经 Go 控制面操作原 Run，执行不确定时保留原身份并等待对账 |
| **Host / daemon** | 本机配置、允许的工作区、凭据引用、执行准入与进程装配 | daemon 是 Host 的常驻部署入口；本机控制令牌不能直接用作远程团队授权 |
| **受管执行** | 会话身份、消息、事件、续接记录、并发、取消和恢复 | 复用一个执行状态所有者；后续消息保持原工作区与后端绑定 |
| **environments** | Template、Instance、Binding、Use、不可变快照与生命周期协调 | 调用实际 Resource / Use Owner；不调度 Agent，也不决定任务是否接受 |
| **实际 Owner** | 资源实际身份、就绪观察、操作授权、租约、释放与清理回执 | 工作区、容器、浏览器等按能力接入；配置声明不能替代实际授权和观察 |
| **验证与复核** | 独立检查候选，登记 Verification，再由 Project 策略或研究者作 Decision | 受信验证规则与候选分离；Agent 自述、程序退出成功均不等于研究结果被接受 |

Cloud 的 Run 保存协调状态及执行绑定，Host 的 managed 保存会话执行记录，通过引用和事件关联。environments 只保存环境使用状态。避免在每一层再建一份队列、任务状态机或自动重试循环。

### 环境不是一台 daemon

同一台 daemon 可以承载多个获准工作区；同一次 Run 也可能需要工作区、Python 计算环境、数据库和浏览器等多个资源。用环境对象表达这些组合：

- **Template** 固定版本化定义、资源槽位、recipe 摘要和所需使用角色；recipe 是准备意图，不是可执行授权。
- **Instance / Binding** 关联实际资源、Owner、运行时身份与当前观察；目录路径、镜像标签或 Pod 名称不足以证明资源仍是同一个。
- **Use** 将本次 Run / Session 与资源快照、获准操作及 Owner 租约关联。执行与验证分别申请 Use，可使用不同资源与权限。
- **释放与回收** 分开：结束本次 Use 不等于销毁共享资源；确认执行停止、Use 释放并满足保留策略后，才由实际 Owner 清理其拥有的资源。未知效果按原操作 ID 对账。

工作区准备由 Host 的 Owner 适配器负责，再把批准后的路径交给受管执行。首版可从显式声明的 shared checkout 开始，每个工作区同时只允许一个写入回合，并保留已有修改。isolated worktree、容器或 VM 按任务需要再接入；worktree 本身不提供进程、网络或文件访问隔离。

Python 方法环境按 recipe 和依赖版本准备，科学数据按获准引用绑定。环境 Ready、方法运行成功、独立验证通过和研究结论接受分别记录，不默认把实验室数据上传到 Cloud。

[ADR 0029](adr/0029-ai4s-environments.md) 定义 AI4S 环境领域模型：可复用软件
Profile 与实际资源分开，Template/Requirements 声明条件，Binding/Snapshot 保存实际
观察，Use 关联已有科学 attempt 或受管验证。同一研究可引用多个 Use；App 服务、
Agent 与科学计算环境分别绑定。环境不拥有科学参数、预算、工作流调度或接受决定。
P1 已实现纯模型、匹配与软件元数据观察，live Use、独立计算解释器和远程接线尚待实现。
[P1 验证](fitness/ai4s-environments.md)、[设计与接口](design-docs/ai4s-environments.md)、
[Control Lab / PC-Gym 源码映射](design-docs/ai4s-environments-scenarios.md) 和
[分阶段计划](exec-plans/2026-11-02-ai4s-environments.md) 区分当前事实与后续验收。

## 执行不变量

这些规则约束所有实现，不随里程碑变化。实现和验证它们的任务写在 [ROADMAP](../ROADMAP.md)。

- **客户端不内嵌 Agent 运行时。** 模型凭据、工具、审批和持久历史留在 Host。多个桌面壳共用同一个 Host 权威。
- **授权在 Host 与协调服务的调用边界执行。** 动态求解保持在既定的数据范围、写入目标、预算和审批之内。一次 Run 的执行身份归 Host。
- **一次 Run 内可以重新规划；跨 Run 的改动走版本化 Intervention。** 修改下次使用的 Playbook、策略、Skill 或 Harness，从下一次 Run 起生效。
- **断线恢复不重放副作用。** 不确定的外部效果用原 request ID 对账；计算可以重试，外部副作用不重试。
- **重建和重新执行分开。** 重建已记录的过程用于审计和恢复；用相同输入重新执行用于评测，评测不触发外部副作用。
- **契约版本不一致时拒绝待处理复制**，并要求升级。
- **替代环境要单独获准。** 兼容性以 Playbook 声明的环境需求为准；环境不满足时停止，不降级执行。
- **未接通的能力报告不可用。** Host 按当前系统逐项报告；凭据在接通系统存储之前只放在内存。
- **默认关闭对外入口。** 非 loopback 的 web 入口默认关闭；锁屏时生产路径失败关闭。
