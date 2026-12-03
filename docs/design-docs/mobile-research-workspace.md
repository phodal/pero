# 移动端研究工作台

本文约束 iPhone 与 iPad 如何沿着 Native Shell 长出研究表面。当前产品仍是 [`clients/native-shell/`](../../clients/native-shell/README.md) 的工作台：离线 Papers、共享项目、Paper 的固定修订、Worker Run。后续表面继续用这一套 NSH 装配，调用既有的 Paper、Notebook、Scientific Viewer、控制面和 Worker。本文不替代 [ADR 0048](../adr/0048-native-shell-research-workspace.md)。

手机负责发现、阅读、决策、审批和轻量查看。iPad 负责分栏工作台、批注、Notebook 交互和领域可视化。Host 与 Worker 负责执行。下面把这组分工收成可检查的规则，并标出 Pero 已经有的部分，以及明确留在本规范第一版之外的部分。

对照日期 2026-11-30。只读了已有浅克隆，未安装、未编译，也未把那些仓库补成完整历史。许可证和未读范围写在文末。

## 五类表面

五类表面各有一个所有者。壳层决定在哪种宽度上呈现，不另建第二套项目、论文、笔记本、视图或会话。

| 表面 | 所有者 | iPhone | iPad | Desktop | 本规范第一版 |
| --- | --- | --- | --- | --- | --- |
| 发现 | 本地副本在应用数据目录；共享项目和 Paper 修订归控制面与 Paper owner | 书库、导入、进入共享项目 | 同一书库；宽窗可与对象并排 | 论文库的「…」打开同一工作台 | 已有本地书库和项目入口。订阅、趋势、评分、收件箱不进入 |
| 阅读 | Paper 修订。阅读器只接收校验后的 PDF 字节。批注将来记在 Paper 上 | 单列正文，返回进入时的列表 | 打开表单与正文并排 | 同一 PDF.js。Paper App 的 Ask 与研究布局仍由 Paper App 拥有 | 已有翻页和来源详情。批注、Finding 不进入 |
| 决策与审批 | Run 回执归控制面。工具审批归既有 ACP 会话。手机只提交一次决定 | 选择已登记 Worker、查看 Run；将来在这里处理待审批 | 同一条 Run 可与列表并排 | 完整会话留在 Desktop。执行留在 Worker | 已有派发、回执归并、状态和产物。扫码、钥匙串、流式对话、工具审批不进入 |
| Notebook | [Notebook App](../adr/0032-ai4s-notebook-block-editor.md)。执行归领域 App 与 Worker，见 [ADR 0033](../adr/0033-notebook-interop-and-computation.md) | Overview 行尾 Desktop | 同一说明 | Notebook App | 控制面没有修订 HTTP。设备上不启动内核 |
| 领域可视化 | [Scientific Viewer](../../apps/scientific-viewer/README.md)。手机上的轻量查看只呈现已发布且核对过摘要的产物 | Viewer `inspect` 允许的前端预览 | 宽窗与 Run 详情并排 | Scientific Viewer | 已有 PDF.js、表格/文本/HTML 沙箱、图片和只读 `.ipynb`。已发布的 [PyBaMM 原始结果](../fitness/native-shell-scientific-curves.md) 支持带单位的 SVG 放电曲线、逐点读数和原值表。Mol*、RDKit、网格、序列和 Jupyter 内核不进入 |

Desktop 上现有的 GPUI 工作台和 Electron 继续承担本地工作台与 ACP 会话。移动表面关闭后回到原来的会话，不把桌面会话搬进手机。

宽度规则跟表面绑定，不跟设备营销名绑定。iPhone、紧凑 iPad 和小于 760 px 的 Web 工作台使用顶部项目菜单和底部标签，详情有明确的返回入口。iOS 使用系统菜单和标签栏，Web 菜单使用工作台的弹层。宽 iPad 用侧栏同时放项目和 Overview、Paper、Runs。旋转或分屏只改变这一种呈现。Paper 与 Run 留在当前项目里；换项目时回到该项目的 Overview，上一项目的正文和 Run 不留在屏上。

紧凑 iOS 和宽度小于 600 px 的手机 Web 使用同一份设计。项目名是切换入口，近期任务沿一条纵线排列。运行中的任务排在首位，用较大的标题和圆环突出。每条任务都用行尾箭头表示可打开，整行可点，可访问名称包含任务标题与状态。只有排队或取消中的任务时，按其实际状态展示。项目应用在右上角的菜单内，非空目录与读取失败的目录仍可从概览访问。iOS 支持下拉刷新。

Run 详情保留与概览相同的状态标记。执行结果位于标题上方，产物完整性紧邻文件。已提交的清单明确列出缺失文件时，在文件组上方显示可用与缺失数量。可打开的文件带有箭头，缺失文件在行尾标记 Missing。成功 Run 的摘要、输入、事件和标识符可在 Run details 中查看。关闭文件返回原 Run，返回任务列表时保持进入路径。矢量天文台位于底部，详情页降低其对比度。可编辑原稿见[项目概览](mobile-research/overview.svg)和 [Run 详情](mobile-research/run.svg)。

[DESIGN.md](../../DESIGN.md) 的短原则在这些表面上照用。列表行和设置行只显示名称，值、状态或动作放在行尾。路径、Paper ID、Run ID 和 SHA-256 放在来源详情或 Run 详情，不写在标题下面。空状态单独成块。有哪些数据、请求正在做什么、Run 或验证的结果是什么，分三处表达。请求成功不代表科学结论成立。切换页面保留当前阅读位置和未提交的 Run 草稿；关闭阅读只关闭这篇正文。

## 导航

iPhone 与 iPad 共用一条路由。宽屏把列表放在对象旁边，窄屏把对象推到返回栈上。只依赖分栏在窄屏自动收起是不够的：收起后的详情列没有返回栈，系统的边缘返回也就没有着落。mimi-remote 的 `UnifiedWorkbenchShell` 因此让宽屏用侧栏、窄屏用真正的 push。Pero 的紧凑标签和宽侧栏已经按这个方向分开；Paper 打开后正文占阅读区，标签栏让出，返回回到进入阅读之前的列表。

Zotero 的 `MainViewController` 是 `UISplitViewController`。紧凑宽度下文集选择关闭，因为当时只看得到一列，点文集就要打开条目列表。常规宽度下同一文集保持选中，已经在详情栈深处时只弹回条目列表，不重建详情。换项目在 Pero 里对应「回到 Overview」，而不是在手机上再做一列永久侧栏。

Heeler 的 `ConsoleSplitPresentation` 用场景尺寸决定列：常规宽度且横屏时两列都在，常规宽度的竖屏默认只显示详情，侧栏最大宽度是固定上限，窗口变大不会因此重置使用者已经选过的显隐。RayMol 的 `ContentView` 只在常规宽度的横屏把检查器做成侧栏；竖屏和任何紧凑宽度改成底部面板，让三维视口保持最大。这些都是同一条规则的不同对象：并排留给确实有富余宽度的 iPad，手机保持一条主任务。

ccpocket 是 Flutter，不是 SwiftUI。`workspace_shell_screen.dart` 以 `multiPaneBreakpoint` 区分单栏和多栏，机器列表、会话和工具窗格是同一工作台的宽度变化。Pero 不移植这套窗格，只保留「断点改变呈现、不改变路由」。

Gist、Papercut、arxiv-digest 没有 `NavigationSplitView`。Gist 的 `GistNavigationRouter` 给首页、资料库、探索各留一条 `NavigationPath`，从别处打开条目时切到资料库并重置该栈。Papercut 的 `FeedView` 在 Latest、Trending、Saved、Topics 之间切换，并按标签记住滚动位置。arxiv-digest 的 iOS `RootView` 是 Papers、Score、Config、Settings 四个标签。pubminder 的 iPad 常规宽度是同一批卡片的两列网格，不是主从工作台。发现可以是一条feed，但它不是 Pero 的项目工作台，也不能在手机上变成第二套导航。

## 资料

Zotero 的 `LibraryIdentifier` 区分个人库和群组库，`Collection` 只是库内分组。条目、附件和 `ItemTypes.annotation` 都在这个库里同步。批注类型是 `AnnotationType`（note、highlight、image、ink、underline、text），位置随条目写回，而不是只留在 PDF 控件里。Pero 的共享项目已经由控制面按 client 授权，本地书库是设备上的 PDF 副本，身份是 SHA-256。共享 Paper 的身份仍是 Paper owner 的修订。发现列表使用这两套现有身份。

Gist 的 `Project` 与 `ResearchItem` 是多对多，条目还可以是文章、竞赛、语音和灵感。`CaptureInboxItem` 是待导入的原始捕获，`Annotation` 挂在条目上。仓库没有 `LICENSE` 文件，README 徽章不能当作许可。可以参考的只有分组方式：项目是条目的分组，收件箱在导入完成之前不是 Paper。Pero 不在手机上再建一套 SwiftData 项目库。

Papercut 的 `Paper.id` 是 arXiv id，标签页上的摘要和收藏是 feed 状态。arxiv-digest 把一天的摘要里的 `Paper`（含 rank、score、summary）和 `POST /score` 返回的 `ScoredPaper` 分成两个类型，避免用一堆可选字段凑成一种论文。不在摘要里出现，用 `absenceReason` 说明，不表示书库里没有这篇论文。pubminder 的 `Article.id` 优先用 DOI，否则用链接；`isAISummary` 把生成摘要和原文摘要摘录分开。标题、DOI 和链接来自 feed。这些标识符和分数都不是 Pero 的修订。feed 卡片以后若能导入，导入结果仍是现有 Paper 回执；收藏、评分和 AI 摘要不写成修订，也不写成科学结论。

pubminder 的许可证是 PolyForm Noncommercial 1.0.0，只作交互参考。

## 阅读

打开本地论文或共享修订后，正文占阅读区，翻页在底部。本地条目显示文件名，共享修订显示 Paper ID；SHA-256 在「Source details」。非 PDF、摘要不符或阅读器加载失败时，留在打开处并说明失败，不换掉另一篇已经打开的正文。

Zotero 的 PDF 场景直接 `import PSPDFKit` 与 `PSPDFKitUI`。批注画在商业阅读器上，持久身份仍是库里的 annotation 条目。Pero 的阅读器继续使用随 App 构建的 PDF.js，只接收校验后的字节。商业 PDF SDK 不引入。批注进入移动表面时，记在 Paper 的修订旁，并与这篇修订的摘要一起保存；PDF 组件不私自保存一套无法随修订核对的批注。批注不在本规范第一版。

Paper App 里「先阅读、研究是旁边的对话」仍然由 Paper App 拥有。shell 的阅读区不另做一条 Ask，也不在手机上把研究对话铺在 PDF 上面。

## 发现

本地书库是默认入口。系统选择器交来的 PDF 在应用数据目录留副本，上限 32 MiB，以 SHA-256 标识。退出后可以离线重开。列表只显示标题。共享工作区入口固定在书库底部。已连接时显示「Return to workspace」，返回本次会话离开时的项目。

主动发现留在第一版之外。Papercut 的趋势和主题、arxiv-digest 的按日评分、pubminder 的学科摘要、Gist 的收件箱，都是各自的 feed 或捕获队列。它们适合「先看到候选，再决定是否留下」。Pero 的下一步若做发现，候选在成为 Paper 之前只是候选；留下时走现有导入，得到 Paper ID 和修订摘要。在那之前，工作台不出现 Latest、Trending、Score 或收件箱。

共享 Paper 目录是 ADR 0048 已经标出的后续工作。目录出现时，行上是论文名称，Paper ID 与 SHA-256 仍在来源详情；点名称打开的是该修订，摘要不符则拒绝。目录出现之前，手填 `paperId` 和 64 位 SHA-256 仍是共享修订的入口。手填不是第二种身份。

## 计算

Carnets 在 `AppDelegate.startNotebookServer` 里用 `ios_system` 拉起本机进程，命令是 `jupyter-notebook --notebook-dir /`。应用在后台或服务器已在运行时不再启动。`ViewController` 用页面加载本地 Jupyter，并用脚本调用 `Jupyter.notebook` 完成运行单元格、保存和中断。这是把完整笔记本服务器放进 App。

Notebook 的编辑权在 Notebook App，执行权在领域 App 与 Worker。ADR 0033 写明不把另一套 Notebook 栈或默认的 JupyterLab 装成产品。iPad 上的 Notebook 交互，是打开已经保存的修订，并让既有内核执行；shell 不 fork 笔记本服务器，也不把 `.ipynb` 当成证据正文。手机不提供单元格编辑。Notebook 不在本规范第一版。

Run 的派发已经是计算表面的手机形态，而且执行不在手机上。使用者选择该项目已启用的 Worker，填写任务名、研究提示、验收条件和 Worker 上的 workspace、agent。提交带上请求 ID。回执丢失时，同一草稿重试沿用这个 ID，控制面归并到原来的 Task 与 Run。连接或应用已经关掉之后，先从项目重开那条 Run，核对提交结果，再决定要不要另起一条。Worker 领取并执行；手机刷新状态、产物清单和 SHA-256。

## 可视化

领域可视化的数据属于 Scientific Viewer 已经接受的文件和修订。移动壳层只决定视口和检查器谁占主区域。

Molecules 的 `MoleculeDocument` 在进入 `MetalView` 之前把 PDB、SDF、XYZ 解析成 `MolecularStructure`。`MoleculeDisplayView` 在水平和垂直尺寸都是 regular 时用弹出层看元数据，更小的尺寸则推进独立详情，避免窄视口被一层详情盖住。文档写入直接 `fatalError`，这个查看器是只读的。

BioViewer 的 `Protein` 保存原子、残基、链和键。`ProteinMetalView` 负责绘制。`ProteinView` 里，紧凑宽度的检查器默认关闭并用模态呈现，常规宽度沿用侧栏显隐。选中原子叠在视口上，不写回成另一个结构对象。BioViewer 是 GPL-3.0，这里只记模式。

RayMol 的 `PyMOLEngine` 持有 PyMOL 会话，SwiftUI 观察它。播放进度放在单独的 `PlaybackState`，避免每秒多次的帧更新重绘检查器。侧栏与底部面板的分工见上文。仓库是 PyMOL 的开源分叉，根目录 `LICENSE` 是 Schrodinger 的 Open-Source PyMOL 许可，并带商标限制。不引入 PyMOL 核心、着色器、内嵌 CPython 或设备上的结构预测。

因此：手机的轻量查看复用 Scientific Viewer 的 `inspect` 与前端沙箱，不把 Viewer 重写成一套 NSH 控件。已发布产物在字节数和 SHA-256 与清单一致之后，PDF、表格、文本、代码、Markdown、JSON、HTML 沙箱、图片和只读 `.ipynb` 单元格在 NSH WebView 打开；不一致则拒绝，并留下产物列表。结构（Mol*）、分子（RDKit Python）、网格和 GenBank 序列仍由 Scientific Viewer 在 Desktop 上呈现。不启动 Jupyter 内核。iPad 宽窗把产物与 Run 详情并排；窄窗产物占阅读区。

## 远程 Agent 审批

审批是对一条已经存在的会话请求做一次决定。决定发回该会话的所有者，由 Host 上的会话继续，Worker 执行。手机不运行工具，也不保存一套自己的「始终允许」。

mimi-remote 的 `ConnectionProfile` 把三件事分开：客户端档案 `id`、agentd 返回的 `installationID`、可变的 `endpoint`。显示名不参与身份。`decideApproval` 要求会话仍在运行、当前客户端可以控制它、套接字就绪，且这个 approval id 没有未完成的决定；然后送出决定并等待。另一台客户端正在控制该会话时，这台手机拒绝代为审批。套接字没发出去则清除等待状态并说明失败，不显示成已批准。`RootWorkbenchPresentation` 在进入工作台之后，即使忘掉当前电脑，也留在原有标签里，避免从设备页被弹出整个 Tab。这些是 GPL-3.0 代码，只记模式。

Heeler 的 `SSHPairingConnector` 是一次性配对：先核对 Host Key，再做登记，然后用设备密钥重连。配对不是会话。设置里的 About 只链到 Host 拥有的配对说明。`ConsoleView` 把 agents、terminals 和 hosts 分成标签，会话留在某台 Host 上。Apache-2.0 允许将来在明确边界内重用代码；本规范不采用这套 SSH 登记。Pero 已有的是项目 client 授权和已登记 Worker。

ccpocket 的 `ApprovalBar` 只呈现。`ChatSessionCubit.approve` 标记该 `toolUseId` 已答复，再经 bridge 发送 `ClientMessage.approve`、`approve_always` 或 `reject`，并带上 `sessionId`。`Machine` 用自己的 id，连接目标是 host 与 port。始终允许是发给那台机器上的 bridge 的消息，不是手机本地的授权存储。Flutter 客户端不进入 SwiftUI 壳层。

所以第一版的「决策」到此为止：在已连接项目里选一台已启用的 Worker，提交一次 Run，观察同一条回执。工具审批、扫码配对、钥匙串和流式对话仍是 [ROADMAP.md](../../ROADMAP.md) 里未完成的「Web 与移动端」和「iOS 凭据存储」。令牌只留在内存里，连接成功后清空输入；断开或视图关闭时释放连接。不把未完成的路线图项写成已经接上。

审批真的进入手机时，一次点击对应一个现有 approval id。等待发出期间再次点击不发送第二次。失败保持未决定，并保留原来的请求。另一客户端持有控制权时，这台设备不能代批。记住规则若存在，也写在会话所有者一侧，不写进壳层的本地开关。

## 2026-12-02 的移动工作台

| 在设备上做的事 | 可复核的行为 |
| --- | --- |
| 找论文和重读 | 按项目文件名搜索，打开固定修订。选订下载的成员可在登录会话中断网翻页。已有项目副本和本地书库各有入口。[共享与离线阅读](../fitness/native-shell.md) |
| 批注和记录假设 | 在授予权限的原文页上选取文字并写备注。另一位获准成员从批注返回同一修订、同一页的矩形高亮。[Paper 验收](../fitness/shared-paper-highlights.md) |
| 和 Worker 对话或审批 | Agent 页发起对话和续写同一会话。项目 Activity 可打开配对 Worker 的命令审批，查看命令和沙箱后允许一次或拒绝。[会话回执](../fitness/conversation-verification.md) · [Worker 审批](../fitness/go-acp-worker-verification.md) |
| 复核计算结果并写 Finding | 通过 Run 打开 Worker 发布的原件，检查电压曲线和逐点数值。来源详情可在绑定 Notebook 中保存 Evidence 与 Finding，出现冲突时保留草稿。[图表](../fitness/native-shell-scientific-curves.md) · [Notebook 修订](../fitness/shared-notebook-finding.md) |

## 2026-11-30 的首版实现基线

现在可以观察到的行为：

- 打开工作台进入本地 Papers。导入不超过 32 MiB、以 `%PDF-` 开头的文件后，应用数据目录保留副本。退出再开，同一标题仍在，可离线阅读。来源详情给出 SHA-256。阅读器是 Scientific Viewer 锁定的 PDF.js，由 NSH WebView 托管，不是另一套 Paper App。
- 「Shared workspace」收取 HTTPS origin 和项目 client token。回环地址允许 HTTP。令牌在连接成功后从输入框清除，不写入磁盘。
- Overview 的 Apps 包含 Paper Agent、Scientific Viewer 和标为 Desktop 的 Notebook。手机从右上角「…」进入项目应用。点 Paper Agent 进入 Paper，点 Scientific Viewer 进入 Runs，点 Notebook 打开详情说明。
- Overview 在 Apps 之下列出该项目的 Web sources、Campaigns、Coding deliveries、Contributions，以及已配置时的 GitHub 仓库。行上是名称；Capture ID、Campaign ID、Delivery ID、SHA-256 和证据正文在详情。Campaign 未注册时列表为空。Delivery 证据只读 GET；PUT 写入不提供。Contribution 的 claim/PR 和 Campaign review 仍在 Desktop。
- 共享 Paper 要手填 Paper ID 和 64 位修订 SHA-256。打开走 App SDK `readPaperResource`（Paper Agent 资源身份）和同一 PDF.js。阅读器核对原文，非 PDF 打不开。控制面没有项目 Paper 目录 API，因此列表入口尚未出现。宽窗把打开表单和正文并排；窄窗正文占阅读区。
- Overview 与 Runs 列出该项目任务，含尚无 Run 的条目。手机概览在轨道旁显示任务状态和名称，Runs 列表将状态放在行尾。打开已有任务后，详情给出提示、验收条件、workspace 与 agent；有 Run 时还有状态、摘要、App SDK `observeRun` 的 outcome（含 gap）、事件快照和产物。Task ID、Run ID、generation、Worker ID 与 SHA-256 在 Run details。
- Runs 列出该项目已启用的 Worker。New run 走 `POST .../runs/dispatch` 新建。已有任务走 Desktop 同一条 `POST /tasks/{id}/claim` 再 `POST /tasks/{id}/dispatch`（`Idempotency-Key` 为请求 ID）。Cancel run 走 `POST /tasks/{id}/cancel`，回执是协议 Run；Release claim 走 `POST /tasks/{id}/release`，回执是协议 Task。失败显示控制面错误；成功刷新同一条 Task/Run。派发成功后可从 Overview 或 Runs 重开。回执丢失时，同一草稿重试沿用请求 ID。
- 产物是协议 `Artifact` 投影（`GET .../runs/{id}/artifacts`），按清单核对字节数和 SHA-256，并标出清单缺失项。文件行只显示名称。能否打开由 Scientific Viewer 的 `inspect` 决定：PDF、表格、文本、代码、Markdown、JSON、HTML 沙箱、图片、只读 `.ipynb` 单元格（无内核）在 NSH WebView 打开，使用 Viewer 的 PDF.js 与 `htmlPreviewDocument` CSP。结构（Mol*）、分子（RDKit Python）、网格、GenBank 序列和 opaque 行尾标 Desktop。窄窗产物占阅读区；宽窗与 Run 详情并排。项目外身份不能读产物。
- iPhone 与紧凑 iPad 用项目菜单和 Overview、Paper、Runs 标签。宽 iPad 用侧栏。Desktop 从论文库「…」打开内嵌工作台，关闭后回到原会话，再次进入共享区要重新连接。

领域 App 在 Native Shell 上的边界：完整 `pero-app://` 面板、Python backend、Host ACP、`/host/sdk` 仍归 Electron/GPUI `NativeApps`。NSH 没有 Host catalog，也不启动 Jupyter。Notebook App 的修订在 Host SQLite，控制面没有 `app-resources/notebook`，因此不手造目录。其它 Host App（Control Lab、Virtual Cell、Data、Compute、HPC、Lab、LCMS2Yield、Environments、Insights、Automations、Connectors、Skills）同样需要本机 Host，移动端打不开面板。

已选文件通过当前项目的 device transfer 进入 Paper owner，阅读器从 owner 重读该修订。已有 Paper 可从 Open by revision 输入身份和摘要。界面见 [Paper SVG](mobile-research/paper.svg)。控制面尚无项目 Paper 目录。`web-sources` 的 POST 保存、Campaign 的 POST start/cancel/review、`coding-deliveries` 的 POST/PUT 与证据 PUT、Contribution 的 claim/release/PR，以及 Worker 登记和 trial-submissions PUT，仍归 Desktop 或 Host。GitHub 只读 `GET .../github/status`；`POST /api/v1/github/sync` 是 operator 路由。

本规范第一版要求这些行为保持，并守住下面的空位：没有信息流，没有批注工具，没有工具审批条，没有笔记本单元格，没有分子或序列视口。共享目录、批注、Notebook、领域视口和远程审批各自仍由上面的所有者接入；接入时不新写一个 SwiftUI 客户端，也不在手机上执行。

真机、发行签名和 App Store 提审仍以 [Native Shell 验证](../fitness/native-shell.md) 为准。模拟器上的导航和离线书库不能代替钥匙串或扫码。

## 2026-11-30 的首版验收

每条都是可以观察的行为。

- **发现。** 冷启动进入 Papers。导入一份合规 PDF 后完全退出再打开，列表里是该标题，离线能打开同一副本，来源详情中的 SHA-256 与导入时一致。本地列表里不出现共享项目。界面上没有 Latest、Trending、Score 或收件箱。
- **阅读。** 从本地条目打开后正文占满阅读区，翻页在底部，返回后书库仍在。手填的共享修订在摘要一致时打开同一篇；摘要错误或媒体类型不是 PDF 时停留在打开表单并说明失败，不替换另一篇已打开的正文。没有高亮或笔记写入。宽 iPad 上打开表单与正文并排。
- **Apps。** 从宽屏 Overview 的 Apps 或手机概览的右上角菜单能进入 Paper Agent、Scientific Viewer、Notebook。Paper 修订来自 Paper Agent 资源读取。已发布产物按 Scientific Viewer `inspect` 打开或标 Desktop。Notebook 行打开后说明没有 HTTP 修订。界面上没有 `pero-app://` 面板、没有 Jupyter 内核、没有 Mol* 或 RDKit。
- **只读目录。** 已连接项目的 Overview 能打开 Web source、Campaign、Coding delivery 和 Contribution 的名称行，详情里是 ID 与摘要。Delivery 证据 GET 可读；界面上没有保存 source、启动 Campaign、写入 Delivery 或提交 PR。GitHub 行来自 `GET /api/client/v1/github/status`，不发起 OAuth。
- **决策与审批。** 在已连接项目中选择一台已启用 Worker 并提交。回执丢失后，同一草稿重试得到同一个 Task 与 Run。断开后输入框里没有令牌，重新打开共享区需要再次连接。界面上不能接受或拒绝一次 Agent 工具调用。
- **Notebook。** 宽 iPad 在侧栏切换 Overview、Paper、Runs；窄窗用底部标签。换项目后屏幕是新项目的 Overview。没有单元格，也没有本机笔记本进程。
- **领域可视化。** 打开一条已完成 Run 的 Viewer 可预览产物时，内容与清单摘要一致才进入 NSH WebView。摘要不符时列表仍在，并说明内容与已发布摘要不符。Mol*、RDKit、网格和序列行尾为 Desktop。没有结构视口、序列图、分子检查器或 Jupyter 内核。

## 许可证与对照范围

本次未安装、未编译任何对照应用，未把浅克隆改成完整历史。GPL、AGPL、PolyForm Noncommercial、无许可证，以及 Zotero 的商业 PDF SDK、RayMol 所携带的 PyMOL 许可，只提供交互和边界，不进入 Pero 代码。

| 仓库 | HEAD | 仓库中的许可证 | 本次核对的位置 |
| --- | --- | --- | --- |
| zotero-ios | `8310736` | `COPYING` 为 AGPL-3.0。PDF 阅读场景引用 PSPDFKit。商标另有保留 | `Zotero/Scenes/Main/Views/MainViewController.swift`，`Models/LibraryIdentifier.swift`，`Models/Collection.swift`，`Models/AnnotationType.swift`，`Models/ItemTypes.swift`，`Scenes/Detail/PDF/Views/PDFReaderViewController.swift` |
| Carnets | `dd8681f` | 根目录 `LICENSE` 为 BSD-3-Clause。内嵌 CPython 与 Jupyter 的传递许可证本次未清点 | `Carnets/AppDelegate.swift` 的 `startNotebookServer`，`Carnets/ViewController.swift` 里对 Jupyter 页面的加载和 `Jupyter.notebook` 调用。未读 `cpython/` |
| RayMol | `74b7c1e` | 根目录 `LICENSE` 为 Open-Source PyMOL 许可（Schrodinger 版权与商标限制），不是一份单独的 SPDX 标识 | `swiftui/PyMOLViewer/Shared/ContentView.swift` 的尺寸分级，`PyMOLEngine.swift` 作为会话所有者。未读着色器、`layer*` 和预测代码 |
| BioViewer | `0beba44` | `LICENSE.md` 为 GPL-3.0 | `BioViewerFoundation/.../Protein.swift`，`BioViewer/Views/ProteinViews/ProteinView.swift`。未读 Metal 着色器。应用目录内未找到 `TabView` 或 `NavigationSplitView` |
| ccpocket | `8a79dd5` | `LICENSE` 为 MIT。实现是 Dart/Flutter | `apps/mobile/lib/models/machine.dart`，`features/session_list/workspace_shell_screen.dart`，`models/messages.dart` 的 `ClientMessage.approve`，`features/chat_session/state/chat_session_cubit.dart`。未读 Bridge 服务端 |
| mimi-remote | `6520eb7` | 根目录 `LICENSE` 为 GPL-3.0，并有两条针对应用商店分发和 Windows App SDK 的第 7 节额外许可。以该文件为准 | `ios/MimiRemote/Sources/State/ConnectionProfileModels.swift`，`State/SessionStoreTurns.swift` 的 `decideApproval`，`RootView.swift`，`Features/Shell/UnifiedWorkbenchShell.swift`。未读完整套接字协议 |
| GIST-IOS-APP | `ad6c9b3` | 仓库中没有 `LICENSE` 文件。README 徽章写着 MIT，不能当作许可证 | `GistApp/Navigation/GistNavigation.swift`，`GistApp/Models/GistModels.swift`，`GistApp/App/GistAppRootView.swift`。未找到 `NavigationSplitView` |
| Papercut | `91ab732` | `LICENSE` 为 MIT | `Papercut/Features/Feed/FeedView.swift`，`Papercut/Models/Paper.swift`。未找到 `NavigationSplitView` |
| arxiv-digest | `6a43439` | `LICENSE` 为 MIT | `ios/Sources/ArxivDigestApp/Views/RootView.swift`，`ios/Sources/ArxivDigestCore/Models/Paper.swift`，`Models/ScoreResult.swift`。未读 Python 评分服务 |
| pubminder | `95c799b` | `LICENSE` 为 PolyForm Noncommercial 1.0.0 | `PubMinder/fetchData.swift` 的 `Article`，`PubMinder/ContentView.swift`，`PubMinder/SummaryPage.swift` 的常规宽度双列。未读摘要生成请求 |
| Heeler | `d0d5f8a` | `LICENSE` 为 Apache-2.0 | `Sources/Heeler/Pairing/SSHPairingConnector.swift`，`Console/ConsoleSplitPresentation.swift`，`Console/ConsoleView.swift`，`Settings/SettingsView.swift` 里 Host 拥有配对的说明。未读完整 SSH 实现 |
| Molecules | `5049d42` | `License.txt` 为 BSD-3-Clause | `Molecules/FileProcessing/MoleculeDocument.swift`，`FileProcessing/MolecularStructure.swift`，`Interface/MoleculeDisplayView.swift`。未读 Metal 着色器 |

未核实的部分：Carnets 内嵌解释器与 Jupyter 的传递许可证；Zotero `licenses/` 下的逐份第三方声明；RayMol、BioViewer、Molecules 的着色器和 C++ 渲染实现；ccpocket 的 Bridge 服务端与真机分栏手势；mimi-remote 的完整线路协议；arxiv-digest 的评分服务；pubminder 的摘要生成请求；Heeler 的完整配对报文。上述未读文件不作为规范依据。
