---
kind: issue
status: resolved
date: 2026-12-06
github_issue: 328
github_state: closed
github_url: https://github.com/phodal/pero/issues/328
---

# 会话资源列沿用工作台页签的视图身份

会话右侧的 Files、Artifacts、Changes、Terminal、Desktop 是在看一个来源，不是安装的 App。工作台内容页已经有这套身份；资源列又做了一套更弱的。本 issue 只把资源列补到同一套转移上。

## 为什么现在不够

`PaneTabSet`（`crates/pero-contracts/src/pane_tabs.rs`）把一次打开和来源分开：`ViewId` 是视图，`WorkspaceRoute` 是来源，`ReaderState` 是阅读位置。`OpenIntent` 有 `Preview`、`Permanent`、`Background`、`History`。固定页签是列表前缀，预览槽至多一个，关闭非预览槽才留下可重开记录。`take` 不产生关闭历史。恢复一个视图不会执行它的生产者。

资源列没有这些。`PanelTabs` 是 `Vec<ResourcePrimary>`（`crates/pero-chat-ui/src/resource_panel.rs`）。`Files`、`Terminal` 这些值既是种类也是身份，所以每种只能有一个。`ResourceView` 再记当前是哪一种。空列被写成 `ResourcePrimary::Launcher`，关闭最后一个页签会落到它上面。终端注释已经说明坞拥有 shell 和 PTY，列只是选中投影；这个所有权要保持。

已搜索 `docs/issues/` 和 GitHub open issues，没有同一范围的活动记录。已安装 App 继续由 ADR 0007 和 `InstalledApp` 拥有，不进入这套槽。

## 决定

资源列每个会话拥有一份 `ResourceTabSet`。字段与 `PaneTabSet` 对齐：`items`、`active`、`preview`、`pinned_count`、`activation_history`、`closed`。条目是 `ResourceSubject`，不塞进 `WorkspaceItem`，因此不进入工作台历史和分屏树。

来源键：

| Subject | 一个会话里有几个 | 再次打开 |
| --- | --- | --- |
| Files 目录、Artifacts 目录、Terminal、Desktop | 一个 | 激活已有槽 |
| File | 每个规范化路径一个 | 已有则激活；`Preview` 替换上一个预览 |
| Artifact | 每个 id + generation 一个 | 同文件 |
| Changes | 一个 | 改 scope 是原位更新，`ViewId` 不变 |

`OpenIntent` 的结果与 `PaneTabSet::open_inner` 相同。`replaced` 只可能是上一个预览槽，并且不进关闭历史。Agent 只使用 `Preview` 或 `Background`：不能关闭固定槽，不能在 `Background` 时改变当前槽，不能对 Terminal 或 Desktop 发 `Preview`。

Warm 表面不进 TabSet。壳按 `ViewId` 记 Terminal 坞绑定和 Desktop 表面。`open` 不创建进程。该槽第一次成为 active 才 `Attach`；再次激活无效果。`close` 或删除会话才 `Release`。关闭 Terminal 槽只解除列的绑定，坞里的 shell 还在。换会话是改读另一份 TabSet，两边的表面都留着。Attach 失败时槽和阅读状态保留，重试再发一次 Attach。来源消失时槽留着并标为不可用，对账若要去掉它必须是一次 `close`。

空列表画启动器，启动器不是 Subject。从启动器打开一律 `Permanent`。列的显隐留在布局偏好里；收起不关闭槽，也不 Release。`Cmd-W` 沿用 `keyboard_close_target`：当前是固定槽时不关，改选固定前缀后的第一个。

持久化保存这份 TabSet 和 `ReaderState`。同一次进程恢复沿用 `ViewId`。跨进程恢复可以重发 id，因为表面已经没了。回放用 `History` 语义，不在恢复时 Attach。`closed` 上限用现有的 `MAX_NAVIGATION_HISTORY`。

列头标题和工具条来自 active 槽的 Subject。变更过滤和产物导入改的是 scope 或来源选择，不是再开一个槽。已安装 App 的 `columnHeader` 留在主列。窗口开关只负责这一列的显隐。资源列不参加工作台页签的快捷键分发。

## 迁移

先把 `ResourceView` 和 `PanelTabs` 变成 `ResourceTabSet` 的投影：每种旧的 `ResourcePrimary` 对应一个单例槽，当前视图对应 `active`。文件和产物的选择仍留在它们现有的状态里。投影对得上之后再删这两个类型。在那之前不要同时存在“每种一个页签”和“每个文件一个槽”两套打开路径。

## 不做

- 不新增 Viewer 基类，也不把资源列叫 Apps。
- 不把 Terminal 的每个 shell 做成一个槽。
- 不做资源列里的分屏树。
- 不给这些槽声明 `columnHeader`。
- 不在本 issue 里改已安装 App 的生命周期。

## 验收

一张表覆盖资源列自己的转移，工作台页签已有的用例不重写：

- 同一路径的第二次 `Preview` 不增加槽。
- 替换预览不产生关闭历史。
- Changes 的 scope 变化不改变 `ViewId`。
- `Background` 打开文件不改变 active。
- 关闭 Terminal 槽的效果是 Release 绑定，坞里的 shell 还在。
- 删除会话会 Release 这一列的全部 Warm 槽。
- 恢复出来的 Terminal 槽在成为 active 之前没有 Attach。

## 实现与验证

- 会话列由 `ResourceTabSet` 驱动，类型标签只用于渲染。独立 Run Desktop
  面板仍使用自己的页签，不纳入会话持久化或工作台分屏。
- 工作台检查点保存会话内的页签、关闭历史和文件阅读状态。恢复不执行生产者，
  Terminal 的 shell 仍须由终端坞显式创建。Native Desktop 导航时保留按会话和
  ViewId 绑定的表面；删除会话或关闭页签时解除绑定。
- 回归覆盖来源去重、预览替换、Background、固定页签、Changes scope
  和 Host 检查点读回。macOS 独立预览实际验证了打开 Terminal 页签不启动 shell，
  显式创建 shell 1 后关闭资源页签，再从启动器打开仍是 shell 1。
- Mac Studio 上的独立 Electron Chat 与真实 Host 回归：打开本地文件后刷新 Chat
  iframe，资源列不自动打开，不提前读取；重新打开资源列后恢复同一个文件 ViewId
  和源版本。固定文件上选中文字、按 Cmd-W 切走后保留阅读选区，且不产生关闭历史。
- Mac Studio 上的 Native 隐窗试验使用两个真实 WKWebView 和回环 HTTP 夹具，验证
  切会话时隐藏旧视图、切回仍是同一 WebView、收起不释放以及删除只解除目标会话的绑定。
  去掉停放时的显式隐藏，试验会报 `Inactive A is still visible`。
  远程邀请由夹具提供，没有连真实 Worker，不覆盖远程画面流及远端连接保留。

GitHub [#328](https://github.com/phodal/pero/issues/328) closed completed on
2026-12-12. The close comment records #333 and #335, and keeps the same remote
Worker limit. This local tracker now matches that closure.
