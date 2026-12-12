---
kind: analysis
status: partially_implemented
date: 2026-12-12
---

# Pero 指向提问 · 从桌面选区到会话

**选区沿用 Appshot 的用户手势通道。** 在 macOS Native 里，用户按快捷键，指向日历里的「Launch review」，看见选框和来源，在日程旁输入「和上周相比改了什么？」。直到用户发送，选区只属于本机浮窗。发送时，现有 ChatPanel 将本次快照交给原会话。若还需要上周的记录，Agent 仍须通过已有工具和授权取得，单个选区本身无法回答历史变化。

下方「当前实现」记录落地结果。其余章节保留原设计评审，基于 Grok Bot 1.11.1 本地包和 Pero 工作区 a26ea5a31 加当时未提交的 Computer Use 改动。原设计中的新类型、操作名、阶段和指标均为提案。先把可核实的参照实现、现有代码、拟议变更分开。

## 当前实现 · 2026-12-12

[本机 Grok Bot 1.11.1 的选取接口、16 项工具及差距](computer-use-grok-api.md)

macOS Native 从 **Composer → + → 选取屏幕内容**、外部应用的 **⌃⇧⌘8** 或菜单栏的取景框进入。点击元素或拖框，在旁边输入问题，回车或点蓝色箭头提交。浮窗中的 + 只把选区和问题附到草稿。按 Esc 退出。⌃⇧⌘7 保留整窗附加。

### 当前运行架构

```mermaid
flowchart TB
  A["⌃⇧⌘8 · Composer + · 菜单栏"] --> B["PeroPickPanel × 每块屏幕"]
  B -->|"指针位置 · inspect_pick"| C["NativeConnectors → DesktopComputer → ComputerClient"]
  C --> D["ComputerRuntime · 私有手势"]
  D --> E["Desktop · 窗口层级与 AX 命中"]
  E -->|"PickHit · 只有几何"| B
  B -->|"点击或拖框 · capture_pick"| C
  F["菜单栏冻结窗口 · ⌃⇧⌘7 整窗"] -->|"appshot"| C
  D -->|"确认前后复核窗口"| G["AxScan · 安全输入检查"]
  G -->|"允许采集的区域"| H["ScreenCaptureKit"]
  H --> I["FrozenWindow → ScreenPick · 局部 PNG 和文字"]
  I --> J["ScreenPicker · 输入或本机听写"]
  J -->|"＋ 附加 · ↑ 或回车发送"| K["ChatPanel → ACP"]
  K -->|"会话回复"| J
  L["Agent · Computer Use"] --> M["ComputerSessions · 授权与会话"]
  M -->|"screenshot / observe"| G
  H -->|"annotated = true"| N["按同一次观察的 AX ID 绘制编号"]
  M -->|"act"| O["动作校验与回执"]
```

[AppKit 面板](../../crates/pero-ui/src/pick_overlay.m) 覆盖每块屏幕，拦截选取点击。[悬停循环](../../crates/pero-ui/src/native_live_pick.rs) 只保留一个在途请求。鼠标移走就丢弃过期回复。静止时两次请求间隔至少 33 ms，便于跟踪滚动。滚轮事件只转交给命中窗口的进程。没有为悬停请求图像或读取整窗内容。

[Helper](../../agent/use/computer/crates/computer-macos/src/desktop.rs) 取指针下面首个普通窗口，在对应 PID 内命中 AX 元素。[Runtime](../../agent/use/computer/crates/computer-runtime/src/runtime.rs) 在采集前后重验位置、窗口 ID、PID 和元素边界。安全输入、无法检查的窗口或选区移动会终止采集。点击后冻结，保留原图分辨率受 1280 × 800 模型画布限制。菜单栏也可以直接冻结前台窗口再选取。

### 当前类图

```mermaid
classDiagram
direction TB
ComputerHotKeys --> Gesture
PeroPickTray --> Gesture
ChatPanel ..> Gesture : PickScreen
Gesture --> Panels
Panels *-- PeroPickPanel
Panels ..> NativeConnectors : inspect_pick
NativeConnectors ..> PickHit
Selection *-- PickHit
Selection ..> NativeConnectors : capture_pick
NativeConnectors ..> ComputerAppshotResponse
ComputerAppshotResponse *-- PickSurface
PickSurface *-- PickRegion
FrozenWindow ..> ComputerAppshotResponse : decode
FrozenWindow *-- ScreenSelection
ScreenSelection *-- Rect
FrozenWindow ..> ScreenPick : crop
ScreenPicker *-- ScreenSelection
ScreenPicker *-- "0..*" ScreenPick : pinned
ScreenPicker *-- "0..1" Dictation
ScreenPicker ..> ChatPanel : compose_in_thread / submit_prompt
class ScreenSelection {
  candidate()
  ruled_cell()
  select()
  content()
}
class ScreenPick {
  label
  body
  png
  preview
  append()
}
class ScreenPicker {
  render()
  commit()
  reveal()
  toggle_dictation()
}
```

- **跨窗口多选**。在实时选取阶段用 Shift 点击或拖框，等待顶部出现数量，再去其他窗口普通点击完成。每次追加立即冻结，[ScreenPick](../../crates/pero-ui/src/native_screen_picker/pick.rs) 只保留选区文字、PNG 与预览。输入窗能移除已追加项目。最后一帧也支持 Shift 点选和撤选。选区只附加完整落在边界内的字段。
- **输入和回答**。[ScreenPicker](../../crates/pero-ui/src/native_screen_picker.rs) 在窗口显示后聚焦，输入法未确认的组合文字不会提交。点麦克风请求系统权限，使用 [本机听写](../../crates/pero-ui/src/quick_dictation.m)，不支持离线识别时提示改用键盘。先检查转写结果，再决定是否发送。浮窗读取同一会话的回复，也可以打开原会话。
- **权限**。两条私有请求只允许 Desktop 使用。上下文不会创建 Agent 目标、写入权限或输入锚点。Agent 后续操作仍经过 ComputerSessions、应用授权和回执。编号截图是另一条独立的观察路径。

### macOS 权限与拖拽

从菜单栏取景框或「设置 → 电脑操作」打开「电脑操作权限」。在目标权限旁点「打开系统设置」，将浮窗中的 **Pero Computer Use.app** 拖入系统列表。在 macOS 中确认、按提示重新打开应用，再点「刷新」。如果当前系统列表不接收拖放，用「在 Finder 中显示助手」定位同一份应用，再从系统列表的 + 选择它。

```mermaid
flowchart TD
  M["菜单栏或设置"] --> P["ComputerPermissions · 置顶浮窗"]
  R["用户点选或 Appshot 被拒绝"] --> C{"permission_required 且 Helper 报告缺权限？"}
  C -->|是| P
  C -->|否| N["保留原错误 · 不弹出授权窗"]
  P --> A["辅助功能 · Privacy_Accessibility"]
  P --> S["屏幕录制 · Privacy_ScreenCapture"]
  P --> F["拖动卡片 · 一个目录文件 URL"]
  A --> U["用户在系统设置中确认"]
  S --> U
  F --> U
  U --> G["刷新 · ComputerControl::Get"]
  G --> H["Helper 预检 → ComputerUseState → 状态徽标"]
```

打包版拖出与 Pero.app 同目录的独立 Helper，开发版本指向本次构建的 Helper。预检徽标只反映 Helper 报告的状态，能否实际读取窗口仍由 macOS 在读取时决定。授权窗不写系统权限，不切换 Computer Use 开关，不新增 Agent 的应用授权，也不会自动重试截屏。

### 验证记录

[原生验收](../../tests/e2e/native-appshot.mjs) 需要 macOS、已启用辅助功能和录屏的 Helper、Native 编译选项 native-probe，以及本机 Host 和 Connectors 构建产物。设置 PERO_NATIVE_PICK_PROBE 并运行 node tests/e2e/native-appshot.mjs。可通过 PERO_NATIVE_APPSHOT_APP 指定签名的测试应用包。

| 模式或场景 | 检查内容 |
|---|---|
| live | 两个真实 AppKit 测试应用。Shift 追加 Second，另一个窗口确认 Increment。NSTextInputClient 将 wen 组字为“问”，回车发送。ACP 只收到一次提问和两张局部图片，两个原按钮计数均为 0。 |
| composer、attach、cancel | 经过冻结路径分别检查 Composer 菜单、附到原草稿及退出不发送。 |
| full | 已含 16 个引用的草稿拒绝新选区。原内容和附件保留，浮窗保留选区并显示错误，不提交。 |
| arrow、send | GPUI 输入，点击箭头或回车。检查图文范围、回复与原草稿。 |
| [窗口命中与安全](../../tests/e2e/computer-appshot.mjs) | 两个窗口、后台目标、位置变化、敏感输入框。只允许同一目标在前后检查一致时返回图像。 |
| Notes | 605 行表格，屏幕外节点批量检查。逐个检查角色和子级，省略不可见项的动作与正文。普通和编号截图均已返回。 |
| Reminders | AXUnknown 表头的子项读取失败时，仅允许确认左侧滚动区与分栏关系后排除整个左栏。编码 JPEG 前裁掉左侧像素，移除对应控件，标记 truncated。其他无法确认的分支仍拦截。 |

验收使用本地测试 Agent。实体键盘、系统输入法候选面板、真实语音、线上模型和正式发布包仍需单独验收。源码分析和自动化输入都不能证明这些条件。下文的第 1 至第 8 节为原始对照和设计推演，具体落地以本节为准。

**模型端 annotation 验收**。运行 `PERO_COMPUTER_NATIVE=1 node tests/e2e/computer-annotation.mjs`。使用真实 macOS Helper、自有 AppKit 窗口和本地 MCP。无图与有图观察均核对首段标注、AX 元素编号与 snapshot_id。有图模式还核对 screenshot_id，从标注解析 Increment 的编号并用相同快照执行 press，验证测试应用计数由 0 变为 1。测试显式授权仅限测试应用。

**可视编号截图**。macOS 支持 `screenshot` 的顶层 `annotated: true` 或 `observe` 的 `options.annotated: true`。两种方式都返回与截图匹配的完整投影树，默认关闭。Helper 在 OCR 取得原始像素之后，将窗口坐标按内容矩形映射到截图画布，给可见元素绘制边框和编号，输出 JPEG。数字沿用控件 ID，密集小字、布局容器和没有空位的标签可以跳过。操作时使用同一观察的 ID 和元素 ID。Appshot 选区仍使用无标记原图。原生 MCP 回归会解码普通图与标注图，比较按钮区域的蓝色像素，再验证按编号操作的实际效果。

本机 Calendar 月视图实测返回 176 个 AX 元素和 42 个日期格。该次观察中 12 月 12 日为 119，月视图切换按钮为 173。编号随应用和快照而变，测试不硬编码日历编号。

## 1 · Grok 实际把职责放在哪里

下图按本机 app.asar 的调用重建。矩形里的名称是职责或可检索的符号，虚线表示从调用处推断的协作。压缩后的 JS 无法还原原始源码类名。

```mermaid
flowchart TB
  subgraph Render["Electron Renderer"]
    Q["Spotlight Quick Chat<br/>输入与已选项"]
    V["Element Pick Overlay<br/>选框、标签、光标"]
  end
  subgraph Main["Electron Main"]
    P["Spotlight<br/>窗口定位与焦点"]
    E["Element Pick<br/>悬停、点选、框选、多选"]
    I["inspector<br/>point / area / parts"]
    C["captureService<br/>窗口或区域像素、触感"]
    B["局部像素分析<br/>矩形边界与位移"]
  end
  N["CUGrokBotService<br/>macOS 原生检查"]
  Q -->|pickFromScreen| P
  P -->|start| E
  E <-->|preload RPC| V
  E --> I
  I -->|inspect RPC| N
  E --> C
  E --> B
  C -.->|采样| B
  E -->|onPick| P
  P -->|element-picked| Q
```

**可复查的本机证据**。根目录为 `/Applications/Grok Bot.app/Contents`，下面的 dist 路径均在 `Resources/app.asar` 内。

| 位置与检索词 | 能确认的行为 |
|---|---|
| `dist/electron-main/main-app.cjs`，`spotlight-element-pick-cursor`、`inspect` | 光标轮询基准 33 ms，位置未变时有 250 / 1,000 ms 的复查分支。悬停用 detail=false，点击用 true。33 ms 不代表每次都读 AX，也不能当成实测延迟。 |
| 同文件，`KAt`、`Obt`、`Cbt`，以及 `Helpers/Grok Bot Computer Use.app/Contents/MacOS/CUGrokBotService` 的字符串 | 两端均有 `inspect/element-at-point`、`inspect/element-in-area`、`inspect/raise-window`。主进程把自有进程和排除的应用传给检查端。结果分应用、窗口、可选元素。区域查询还可返回子区域。 |
| 同文件，`isRuledBox`、`captureSurface`、`captureRect`、`isPixelRect` | 无可用标签、值、链接且目标足够大时，会采样局部像素，寻找更小的有边界矩形。显式拖框和点选是两条路径。存在纵向像素匹配和重新定位逻辑。 |
| 同文件，`levelsFromSpotlight`、`placementAtPoint`、`performAlignmentHaptic` | macOS 的 scene 在输入窗下方接收指针，cursor 在其上方且不截获指针。选中后按工作区向上或向下放置输入框，可触发触觉反馈。另有 frozen 分支。 |
| `dist/electron-preload/preload-spotlight-element-pick-overlay.cjs`、`dist/renderer/assets/spotlight-element-pick-overlay-BNw2_oB_.js`、`chunk-spotlight-app-DVq-oMKU.js`、`index.eager-platform-CL6xatcQ.js` | 渲染端有悬停、按压、框选、挂起、取消选择和 `element-picked` 事件。主进程上报 pickId、pick、replaces，能首次选取、替换、追加和移除。 |

**关键分工**。Grok 在选中时构造 `pick = { context, screenshot }`。展示标签只取简短来源，完整上下文可包含应用名、窗口标题、网页标题和 URL、控件角色、标签、值、链接、文本、局部树、选中文本和图标。截图可能缺失。标签、选框几何和发送内容有不同生命周期。

**证据边界**。已看到原生检查 RPC 和主进程独立的采图调用点。不能把所有像素处理都归给 Helper，也不能据此确认 Helper 内部具体 AX 算法、截图里那一格走哪条路径、服务端最终收到哪些字段或实际帧率。未启动 Grok 实测。

## 2 · Pero 已有一条更接近的路径

[ADR 0016](../adr/0016-computer-use-contract.md) 已把模型请求与桌面私有操作分开。Native 的 `⌃⇧⌘7` 走 Appshot，取前台外部窗口，附图和可读的 AX 文本到普通会话草稿。保留这个快捷键的原意。新入口先从命令面板提供，再注册单独的可配置快捷键。保留 `⌘⇧Esc` 紧急停止。

```mermaid
flowchart TB
  subgraph UI["Pero Native · Rust / GPUI"]
    H["ComputerHotKeys"] --> W["Workbench"]
    W --> N["NativeConnectors"]
    W -->|附到草稿| A["ChatPanel"]
  end
  J["Connectors · Node<br/>native.mjs → DesktopComputer → ComputerClient"]
  S["Computer Use Helper · Rust<br/>ShellOperation → ComputerRuntime → macOS Desktop"]
  N <-->|私有请求| J
  J <-->|NDJSON| S
```

| 现有入口 | 已有行为 | 对本设计的限制 |
|---|---|---|
| [ComputerHotKeys 与 attach](../../crates/pero-ui/src/native_computer_hotkey.rs#L91) | 记录前台 PID 和候选会话，后台请求后回主窗口追加草稿 | 当前会激活主窗。浮窗模式应在原地完成，不能直接调用整个 attach。 |
| [ComputerPreview](../../crates/pero-ui/src/native_computer_preview.rs#L239) | 已有透明 GPUI PopUp、显示器选择与 AppKit 窗口句柄 | 预览读取的是已授权会话的运行中目标。只借窗口技术，保持预览生命周期独立。 |
| [NativeConnectors](../../crates/pero-ui/src/native_connectors.rs#L144) → [native.mjs](../../packages/connectors/src/native.mjs#L194) → [DesktopComputer](../../clients/electron/src/main/computer.ts#L267) | Native 也复用 Electron Main 的 TS 实现。request 同步等待，必须在后台调用 | 不能在 GPUI 鼠标回调里阻塞等待。 |
| [ComputerClient](../../clients/electron/src/main/computer-client.ts#L36) → [stdio](../../agent/use/computer/crates/computer-runtime/src/stdio.rs#L23) | 每个 client 串行调用自己的常驻进程。Appshot 使用桌面 client，预览使用会话 client | 不要把每个鼠标事件排入队列。已分派请求的 abort 会停掉该 client。 |
| [ComputerRuntime::appshot](../../agent/use/computer/crates/computer-runtime/src/runtime.rs#L149) | 查焦点窗口、全窗观察、复核身份、合并最多 6,000 字符的整窗文本 | 不适合悬停。用户选中一个日程时也不能附上当天全部日程。 |
| [into_contexts](../../crates/pero-contracts/src/computer_runtime.rs#L108) → [compose_in_thread](../../crates/pero-chat-ui/src/panel.rs#L305) | 关联同一来源的图片和 Selection 文本，追加到指定草稿 | 插入草稿不等于发送。显式发送走另一入口。 |

[历史 Appshot 验收](../issues/2026-11-23-keynote-computer-use.md#appshot) 记录过物理快捷键和授权签名包，ACP fixture 收到零次 prompt。该记录只覆盖当时的整窗附加。仓库内的 [Spotlight](../../crates/pero-ui/src/spotlight.rs) 是工作台内搜索，[ChatDock](../../crates/pero-ui/src/chat_dock.rs) 是共享会话的布局。跨应用透明窗口应由 Native 持有。

## 3 · 拟议类图一：选取与会话

图中 `new` 为拟新增类型，`existing` 为复用类型。复用类型上标出的选取方法是拟新增行为。Rust 的 struct、enum 和 GPUI Entity 用类图表达。实心菱形表示对象所有权，虚线表示调用或观察。

```mermaid
classDiagram
direction TB
class Workbench {
  <<existing>>
  +begin_screen_pick()
}
class ScreenPicker {
  <<new>>
  +dispatch(event)
  +apply(effect)
  +close()
}
class ScreenSelection {
  <<new>>
  phase
  destination
  hovered
  +reduce(event) Effects
}
class ScreenPick {
  <<new>>
  id
  scope
  label
  text
  image
  +into_contexts(images)
}
class PickOverlay {
  <<new>>
  +pointer_moved(point)
  +dragged(rect)
  +render()
}
class QuickAsk {
  <<new>>
  +attach()
  +send()
  +render_reply()
}
class ChatPanel {
  <<existing>>
  +compose_in_thread()
  +submit_prompt()
}
class NativeConnectors {
  <<existing>>
  +request()
}
class ContextReference {
  <<existing>>
  source
  kind
  content
}
Workbench "1" *-- "0..1" ScreenPicker : active
Workbench --> ChatPanel : shared
ScreenPicker *-- ScreenSelection
ScreenPicker "1" *-- "1..*" PickOverlay : per display
ScreenPicker "1" *-- "0..1" QuickAsk
ScreenPicker ..> NativeConnectors : background
ScreenPicker ..> ChatPanel : commit
ScreenSelection "1" *-- "0..*" ScreenPick : ordered
QuickAsk ..> ChatPanel : read thread
ScreenPick ..> ContextReference : project
```

- **ScreenPicker** 为 GPUI 主线程上的唯一协调者，持有窗口句柄、在途任务和纯状态。Workbench 用现有 ChatPanel，浮窗只回传意图。窗口销毁时释放其任务、选区和光标状态。
- **ScreenSelection** 接受事件并返回下一状态与效果。拥有候选、已选项顺序、增删替换、目的会话和当前阶段。它不读时钟、系统 API 或网络。ID、时间、窗口测量由外部传入。
- **PickOverlay** 每块参与的屏幕一个。只呈现选框、来源标签与拖框，不持有图片副本。**QuickAsk** 只有一个，保留临时输入以及输入法组合状态，展示目标会话、已选项和可移除的预览。回答读取原会话的消息与状态。
- **ScreenPick** 只在确认后产生，是可预览、可删除的不可变内容。框的显示位置单独存放，后续滚动只影响位置。传给模型的是发送时明确保留的内容。

## 4 · 拟议类图二：检查、裁剪和协议

```mermaid
classDiagram
direction TB
class DesktopComputer {
  <<existing>>
  +inspect_pick()
  +capture_pick()
}
class ComputerClient {
  <<existing>>
  +inspect_pick()
  +capture_pick()
}
class ShellOperation {
  <<existing>>
  InspectPick
  CapturePick
}
class ComputerRuntime {
  <<existing>>
  +inspect_pick()
  +capture_pick()
}
class DesktopDriver {
  <<trait>>
  +inspect_pick()
  +capture_pick()
}
class Desktop {
  <<macOS>>
  +inspect_pick()
  +capture_pick()
}
class PickCandidate {
  <<new>>
  candidate_id
  scope
  bounds
  app_name
}
class PickGeometry {
  <<new>>
  +clip_to_window()
  +to_image_rect()
}
class ScreenPick {
  <<new>>
  id
  text
  image
}
DesktopComputer *-- ComputerClient : desktop client
ComputerClient ..> ShellOperation : worker request
ShellOperation ..> ComputerRuntime : stdio dispatch
ComputerRuntime --> DesktopDriver : port
DesktopDriver <|.. Desktop
Desktop ..> PickGeometry
ComputerRuntime ..> PickCandidate : inspect
ComputerRuntime ..> ScreenPick : capture
```

**沿用一个协议入口。** 在 [computer-runtime.tsp](../../protocol/computer-runtime.tsp#L35) 的 ComputerWorkerOperation 和 ComputerWorkerValue 增加两个私有分支，Rust 的 ShellOperation、Value 与之对齐。保持 ComputerRequest、ComputerResponse、ComputerAction、MCP 和 REPL 对模型的可见面不变。ComputerClient.request 当前只排除两个私有返回种类，需把新种类一起排除。使用 `npm run gen:contracts` 重新生成类型与 Schema。

| 私有操作 | 请求 | 返回 | 约束 |
|---|---|---|---|
| `inspect_pick` | `point` 或 `area`，全局逻辑坐标 | `candidate` 或 `none`，前者含临时 ID、应用名、范围类别和矩形 | 只看几何与必要身份，悬停不读文本值、不做 OCR、不返回图片。 |
| `capture_pick` | `candidate_id` | `screen_pick`，包含新 ID、范围类别、来源标签、可选文本和局部图 | 只确认最后一个有效候选，过期返回 target_unavailable。既无图又无内容不算选中。 |

Worker 用当前桌面实例内的一个候选槽保存窗口身份、命中位置和矩形。新检查替换旧候选，确认消费该槽。UI 只拿不透明 ID。点下时锁定本次坐标，若正在检查别的位置，等待它结束并对最终点重查，不能拿已经失效的 hover ID。所见目标改变则重新高亮，等待用户再次确认。取消时丢弃 UI 会话，槽内无图文，下次检查覆盖。无需维护另一份可执行目标表。

三个 ID 各有用途。连接层 request id 关联一次往返，candidate id 只用于确认几何，pick id 对应一份冻结内容。三者都不能传给 act。桌面 client 的合成 thread 只标识私有调用，真正的会话 ID 留在 UI 和 Host。

## 5 · 一次点选怎样走到 Agent

```mermaid
sequenceDiagram
    actor U as 用户
    participant P as ScreenPicker
    participant H as Desktop Host
    participant D as Helper
    participant Q as QuickAsk
    participant C as ChatPanel
    participant A as Host / ACP
    U->>P: 开始选取
    P->>C: 读取普通会话 ID 与工作区
    P->>P: 打开透明选取层，记住原焦点
    loop 移动时仅保留最新位置
      P->>H: inspect_pick(point)
      H->>D: 私有 Worker 请求
      D-->>P: 经原链路返回候选和矩形
      P->>P: 只绘制当前候选
    end
    U->>P: 点击或拖框松手
    P->>H: capture_pick(id)
    H->>D: 确认原窗口与区域
    alt 目标变化或不允许采集
      D-->>P: 失败原因
      P-->>U: 保留先前选项，提示重选
    else 成功
      D-->>P: 经原链路返回冻结图文
      P->>Q: 显示来源，在选区旁聚焦输入
      alt 仅附到草稿
        U->>Q: 加入会话
        Q->>P: Attach
        P->>C: compose_in_thread
      else 原地发送
        U->>Q: 提问并发送
        Q->>P: Send
        P->>C: 校验原目的地，提交本次图文
        C->>A: 通过原会话排队或直接提交
        A-->>C: 会话状态、增量回答或审批
        C-->>Q: 观察绑定会话
      end
    end
```

### 目的地和提交语义

1. **启动**。从 Appshot 提取可复用的普通会话判定。排除 App scope、Project Agent、brief 和已关闭会话。绑定工作区与 thread ID，浮窗显示目的地。没有合适目标时显示「新普通会话」，只在用户提交时调用 [Workbench::new_chat](../../crates/pero-ui/src/app.rs#L543) 取得普通草稿。不要为了 hover 创建 ACP 会话。
2. **附到草稿**。调用 `compose_in_thread`，保留原文字和附件，回到工作台编辑。未发送，不应产生 prompt。若无有效目的地、已换工作区或原会话被替换，保留本次内容，让用户明确选择新目标。
3. **原地发送**。目标仍是同一活动普通会话时，通过 [ChatPanel::submit_prompt](../../crates/pero-chat-ui/src/chat.rs#L380) 提交浮窗自己的文字和引用，保留工作台未发送草稿。不要先插入再调用 send_chat，后者会读取并清空主编辑器。会话忙或不可提交时保留浮窗，允许改为附到草稿。工作区或线程改变时停止自动发送。
4. **首轮与失败**。submit_prompt 返回 true 只代表接受或排队。新会话等 [session_ready](../../crates/pero-chat-ui/src/chat_events.rs#L311) 确认图片能力。现有逻辑会在不支持时恢复排队草稿，浮窗应提示「已移回会话草稿」并允许打开该会话，避免两份可同时重发的草稿。已知仅支持文本时先展示实际要发送的文字，纯图片不能静默丢弃。
5. **回答与审批**。浮窗只观察绑定 Conversation 的本轮消息，复用现有渲染和停止动作。审批、工具详情、长回答可打开原会话。关闭显示层不等于停止已发送的任务。首个版本允许先在工作台看回答，必须标明与 Grok 原地体验的差距。

### 选区怎样成为上下文

以日历块为例，假设辅助功能只提供标题和时间。一个选项对应一到两个 [ContextReference](../../crates/pero-contracts/src/context.rs#L91)。先放来源明确的文本，再放图片，两者共享 source。图片没有可用 AX 内容时，可用来源标题标识图片，但不能把标题当作成功提取的正文。

| 字段 | 例值 |
|---|---|
| source | `screen-pick:p7` |
| 文本 ID / kind | `screen-pick:p7:text` / Selection |
| label | Calendar · Launch review |
| 正文 | Launch review，11:00–12:00，仅在源控件确实提供时附上 |
| 图片 ID / kind | `screen-pick:p7:image` / Image，选区裁剪后的 JPEG 或 PNG |

[ACP prompt_blocks](../../crates/pero-runtime/src/acp/prompt.rs#L114) 将用户选中的文本标为数据，将图片单独转为 Image block。多个选区按选取顺序逐组输出，删除一项同时删除其图文。现有 validate_all 约束为最多 16 条引用、文本合计 128,000 字节、图片编码数据长度合计 14,000,000。复用原验证，不再独立定义多选最大项数。只在明确提交时把本次快照交给已有会话与历史机制。悬停记录、原生句柄、全窗图与整棵树不进入会话。

## 6 · 交互状态与窗口

```mermaid
stateDiagram-v2
    [*] --> Active: 唤起
    state Active {
        [*] --> Picking
        Picking --> Dragging: 拖动
        Dragging --> Picking: 取消拖框
        Picking --> Capturing: 点选
        Dragging --> Capturing: 松手
        Capturing --> Picking: 重选
        Capturing --> Editing: 加入快照
        Editing --> Picking: 追加或替换
        Picking --> Editing: 取消追加
        Editing --> Waiting: 接受发送
        Waiting --> Reading: 本轮响应
        Reading --> Editing: 追问
    }
    Active --> [*]: 取消、附到草稿或收起
```

退出 Active 即回到空闲态，取消后忽略迟到结果。状态机只管理选取与浮窗展示。Waiting、Reading 取决于已有会话事件，不复制 Agent 的运行状态。进入追问时默认不重发已经发送的快照。编辑中追加选区会保留临时问题和已选项，取消追加返回 Editing，第一次选取取消才回 Idle。输入法正在组字时 Enter 和 Esc 先交给输入法。

| 窗口 | 拾取中 | 输入与阅读中 |
|---|---|---|
| PickOverlay | 覆盖目标显示器，拦截选择手势，不把点击转发给原应用。标出候选框，来源标签优先放上方 | 高亮层不拦截桌面。目标移动后无法证明位置时隐藏选框，保留已选缩略图。 |
| QuickAsk | 位于高亮层之上，指针进入时暂停拾取 | 允许键盘焦点，使用 GPUI 原生输入。选框下方空间不足就上翻，横向限制在显示器可用工作区。 |
| 光标 | 首版用系统光标和选框。需要自绘时将独立光标层放在最上层并忽略鼠标 | 恢复标准光标，窗口关闭、取消和显示器变化均释放。 |

[ComputerPreview 的 NSWindow 配置](../../crates/pero-ui/src/native_computer_preview.rs#L581) 能复用句柄获取和浮窗样式。它只证明普通浮窗存在。跨 Space、全屏应用、中文输入法、无焦点接收鼠标、Esc 路由需实机验证。首个技术验证应先解决 **Overlay 抢到自己** 的问题。

**命中策略**。已有 [ax_element_at_point](../../agent/use/computer/crates/computer-macos/src/window_input.rs#L347) 是系统级命中，用于检查前台点击归属。置顶透明层可能成为最上面的窗口。先按桌面窗口前后次序排除 Pero 自身的窗口，确定指针下可见应用，再用目标应用的 AX 根做点命中，核对所属窗口。若只返回 Overlay，单纯丢弃结果仍得不到底下的元素。避免为每帧命中反复隐藏和显示 Overlay。把跨 AppKit、Electron 和自绘视图的命中成功率列为第一项实测。

## 7 · 图像、几何和隐私

### 先获取候选，再冻结选区

- **快速路径**。检查指针下的可见窗口和元素边界，返回最小可解释的候选。移动时只保留一个检查请求和最新坐标。GPUI 在后台执行阻塞的 request，主线程绘制最后一个仍适用的结果。没有新位置时无需持续发请求。优先实测，不将 Grok 的 33 ms 常量当作 Pero 的服务保证。
- **确认路径**。在 macOS 驱动内复用 [AxScan 与 capture_block](../../agent/use/computer/crates/computer-macos/src/observation.rs#L439)。将现有整窗扫描和截图输出分开，扫描决定是否允许截图，内容只投影到确认区域。现有 root 子树观察不能证明整窗安全。安全字段、扫描不完整、权限不足按现有拒绝原因处理，不能转走全屏截图。取图前后确认窗口身份和边界仍匹配，变化时重选。裁剪框只取完整落入区域且属于所选对象的字段，手动框选遇到跨界文本节点时舍弃其整段值，必要时改用裁剪图 OCR。
- **选区层级**。命中语义完整的控件就选控件。若只有大容器或窗口，先明确显示范围，可拖框缩小。仅用户明确选择窗口时才用整窗内容。拖框只选单个可见窗口内的矩形；跨窗、被遮挡或不确定归属时提示重框。跨应用比较用多选组合两个独立快照。
- **像素增强**。后续在通过同一采集检查后，针对停留的大容器读取受限采样，寻找穿过指针附近的水平与垂直边线，验证边界连续性与包含关系。给出吸附候选供人确认。遇到无边框表、合并单元格和模糊背景继续允许手动框选。若需 OCR，只对最终裁剪图调用 [recognize_text](../../agent/use/computer/crates/computer-macos/src/capture.rs#L125)，标明识别来源。不要据此假定得到单元格地址或日历事件 ID。

### 坐标算例

使用带符号的桌面逻辑点，以主显示器左上为原点，向右、向下为正。GPUI 的局部坐标在窗口边界转换一次。AppKit 若提供左下原点的矩形，用主屏顶边减去矩形最大 Y。副屏可能位于主屏左方或上方，不能对全局坐标截零。

现有 [capture.m](../../agent/use/computer/crates/computer-macos/capture.m#L131) 用独立窗口过滤器取图，工作区版本再把图放到 1280 × 800 的模型画布。**在原始 CGImage 上裁剪，完成后再缩放编码**。沿用原来 Agent 的画布和输入映射，仅扩展采图输出分支。选取工具使用窗口实际内容矩形 W 和实际图像像素尺寸 I，禁止把模型画布当桌面坐标。

```text
R = intersect(selection, W)
sx = I.width / W.width                 sy = I.height / W.height
left  = floor((R.left  - W.left) * sx)  top    = floor((R.top    - W.top) * sy)
right = ceil ((R.right - W.left) * sx)  bottom = ceil ((R.bottom - W.top) * sy)
```

限制在图像边界内，右下为开区间。举例，副屏窗口 W = (−1200, 100, 1000, 700)，实际采图 I = 1500 × 1050，用户框 R = (−1100, 180, 240, 80)。得到左上 (150, 120)、右下 (510, 240)，裁剪图为 360 × 120。不能假定 Retina 一律乘二。内容边界无法对齐时停止并提示重选。

### 权限分工

| 行为 | 归属与结果 |
|---|---|
| 用户唤起或取消 | Native 持有一次手势。取消释放本次内容，既不建立模型会话授权，也不调用全局 Stop。 |
| 检查、取图 | 沿用 Helper 的系统权限和安全内容规则。缺少权限显示具体原因与可执行恢复入口。禁止用 Agent 的 observe 作为失败回退。 |
| 对话提交 | 用户预览并确认实际图文和目标会话。默认排除整个网页地址、同窗其他选中文本和无关节点。 |
| 后续点击、输入或读取最新状态 | 重新进入现有 ComputerSessions、应用授权、目标观察和动作回执流程。pick id 不可升级成 snapshot id。 |
| 紧急停止 | 保留原有 ComputerControl::Stop，另外收起本地选取层。普通 Esc 只取消当前交互。 |

## 8 · 代码落点和实施顺序

这些是拟议的增量，每个概念只放一处。Native 先验证完整体验。Electron 可沿用同一个 TypeSpec 和 DesktopComputer，后续实现自己的窗口与输入事件接入。Windows、Linux 先从已有 DesktopDriver 返回 unsupported，分别验收 UI Automation、AT-SPI 与不同显示协议的能力后再声明支持。浏览器 DOM、云端 Linux 桌面、移动设备有各自的坐标和权限，本机选到它们的显示窗口只会得到画面。

| 代码归属 | 改动与职责 |
|---|---|
| `crates/pero-contracts/src/computer_runtime/screen_pick.rs`（新增） | 定义 PickCandidate、ScreenPick 和有边界的逻辑坐标类型。ScreenPick::into_contexts 与 Appshot 共享图文引用构造规则，保留不同 source。 |
| `agent/use/computer/crates/computer-core/src/pick_geometry.rs`（新增） | PickGeometry 只做逻辑点、窗口裁剪和图像像素之间的纯函数转换。 |
| `computer-runtime/src/{stdio,driver,runtime}.rs` | ShellOperation 分派、现有 DesktopDriver 扩展、ComputerRuntime 保存单一候选并协调确认。若实现较长，按选取概念放到 runtime 子模块。 |
| `computer-macos/src/pick.rs`（新增）、`observation.rs`、`capture.rs`、`capture.m` | 应用内命中、整窗采集条件、选区文本投影与原图裁剪。保持已有 Agent 截图、OCR 与输入坐标语义。 |
| `clients/electron/src/main/{computer,computer-client}.ts`、`packages/connectors/src/native.mjs` | 只给桌面私有入口接线。补充新操作的错误返回，避免当前 native.mjs 对未知操作只回通用 MCP_OPERATION_FAILED。 |
| `crates/pero-ui/src/screen_selection.rs`（新增） | ScreenSelection 与事件、效果的唯一状态转移。值类型不依赖 GPUI 和平台 API。 |
| `crates/pero-ui/src/native_screen_picker.rs` 及 `native_screen_picker/{overlay,quick_ask}.rs`（新增） | ScreenPicker 执行效果。PickOverlay 负责框与指针，QuickAsk 负责输入、回答与切回工作台。由 native.rs 和 native_computer_hotkey.rs 装配。 |
| `crates/pero-chat-ui/src/{panel,chat,chat_events}.rs` | 复用原草稿、提交和失败恢复逻辑。需要时只增加绑定目标的提交入口，共用现有验证和 submit_prompt_to。无需新建 Agent 客户端。 |

### 里程碑与验收

| 阶段 | 可以演示什么 | 通过条件 |
|---|---|---|
| P0 窗口实验 | 在自有 AppKit 日历样例上唤起透明层，指向、点击、Esc | 不选到自身、不触发原应用点击、不抢输入焦点。切换左右副屏，显示的框与命中对象一致。失败先处理窗口或命中路径。 |
| P1 一次选取 | 点一个事件，预览局部图文，附到旧草稿 | 截图像素和 AX 文本都不含相邻日程。原草稿保留，ACP 收到零次 prompt。拒绝与取消不产生引用。 |
| P2 原地问答 | 在选区旁输入中文、发送、流式查看回答、打开原会话 | 同一 thread，恰好一次 prompt。已有草稿未发送。换会话、首轮不支持图像、忙碌、拒绝或中断均有可见结果。 |
| P3 选取体验 | 手动框选、多选、替换、撤选、来源图标、位置避让、选中触感 | 两个应用的选择分别成组。撤掉一项不残留文字或图片；选中后原内容变化不改快照。 |
| P4 自绘内容 | 有边线表格吸附、局部 OCR、滚动后重新定位、可选自绘光标 | 明确比较边界误差和错误吸附。匹配失败隐藏旧框，允许手动框选。继续保持图文范围与权限约束。 |

**首轮验证方法**。核心用表驱动用例覆盖负坐标、不同缩放、空交集、选区替换、迟到结果、取消追加、目的地改变。协议用 `npm run test:computer:contracts` 和 `node tests/e2e/computer-transport.mjs` 验证私有请求不进入模型请求。对照 [native-appshot.mjs](../../tests/e2e/native-appshot.mjs) 用临时数据目录和可辨识的相邻文字、颜色块做端到端证据。分别记录模拟事件、签名 Helper 真机取图、实体按键、ACP fixture 和真实模型结果。

**体验指标只作实测目标**。首轮记录热启动后指针移到高亮、点击到可输入、点击到图文就绪三段 p50/p95，分开冷启动和不同应用。建议先争取前两段 p95 分别不超过 100 ms 和 200 ms。可在确认后先显示输入框和采集进度，图文未就绪前禁止把不完整内容发送。统计命中错误、丢弃过时结果和越界像素，不能用平均响应时间代替正确性。

**建议评审先看 P0 和 P1。** 如果能在不激活 Pero 主窗口的情况下，准确选中一个日程，而且最终只附上这一格，后续就主要是复用既有会话能力和打磨交互。若窗口层先天挡住目标，先纠正 AppKit 命中与窗口层级，再投入复杂的像素算法。
