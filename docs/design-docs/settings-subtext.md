---
kind: analysis
date: 2026-11-30
status: finding
---

# Settings 与 Projects 的副文案从哪来

记录当前界面为什么在标题下继续画出第二行说明。本文只核对规则和调用链，不改渲染、文案或 AGENTS.md。

## 规则原文在哪，AGENTS.md 里有没有

**AGENTS.md 没有这条限制。** UI 一节只要求先读 [DESIGN.md](../../DESIGN.md)，再按 [组件库](../../packages/pero-design/README.md) 复用组件。全文没有 subtext、subtitle、caption、副文案、说明文字。

DESIGN.md「设计原则」写的是删重复，并允许标题后再放辅助信息：

> 删除没有信息或操作价值的重复标题、说明和容器；必要的标签、分组与导航线索保持可见。

> 文案使用具体、简洁的词，先显示对象标题，再放辅助信息。

`packages/pero-design/README.md` 的组件表：

- `ListRow / list_row`：「标题在前，辅助文字可换行。」
- `SidebarRow / sidebar_row` 不放「说明段落」。这只约束侧栏行。
- `ReaderFrame / reader_frame` 不放「第二套标题或装饰性摘要」。
- `LibraryHeader`：「副标题只有提供时才出现。」

会丢掉第二行的唯一实现说明在 `crates/pero-theme/src/design.rs` 的 `setting_help`：

> Help under a control. JetBrains inline help: do not repeat the setting name.

```417:423:crates/pero-theme/src/design.rs
/// Help under a control. JetBrains inline help: do not repeat the setting name.
fn setting_help(label: &str, text: Option<SharedString>) -> Option<SharedString> {
    text.filter(|text| {
        let text = text.as_ref().trim();
        !text.is_empty() && text != label.trim()
    })
}
```

`docs/fitness/`、`docs/adr/`、`DESIGN-REVIEW.md` 里没有「禁止副文案」的条文。`docs/fitness/appearance.md` 记录的是字体、密度和 About 弹窗，不禁止行下说明。

## 渲染链：谁决定画第二行

调用方传入一段非空、且和标题不完全相同的字符串，组件就画。槽位本身不占空行。

1. `crates/pero-ui/src/settings_controls.rs` 的 `setting_row`：`description` 非空就变成 `caption`，交给 `settings_row`。
2. `settings_row`、`settings_check`、`settings_field`、`settings_status` 都先过 `setting_help`。留下来的文字交给 `setting_caption`：caption 字号、`text_muted`、可换行，画在标题下面。`settings_status` 的值画在同一行的行尾。
3. `settings_message(..., SettingMessage::Help)` 不经过 `setting_help`。传入的段落直接画出来。
4. `list_row`、`library_header`、`empty_state`、`sidebar_menu_button` 的 caption / subtitle 是 `Option`。`None` 或空字符串不画第二行。`settings_row` 用 `.children(caption.map(...))`，没有 caption 时不留出第二行高度。
5. Projects 的小节标题大多不走这些函数：semibold 标题下面再放一个 `text_muted` 的 `div`。

## Settings 的例子

| 位置 | 第一行 | 第二行 |
| --- | --- | --- |
| `SettingsPanel::font_settings`（`settings_view.rs`） | `settings.interface_font` / `chat_font` / `code_font` | `settings.interface_font_hint` 等。英文 “Navigation, menus and input controls.”，中文「导航、菜单与输入控件。」 |
| `mcp_import_form` | `mcp.import` | `mcp.import_hint`，经 `settings_field` |
| `mcp_policy_editor` | `mcp.policy.default` | `mcp.policy.help`，经 `settings_message(Help)`，不经过 `setting_help` |
| 同上 | `mcp.policy.tools` | `mcp.policy.tools_hint` |
| `mcp_editor` | （字段下方） | `mcp.no_secrets`，`SettingMessage::Help` |
| `harness_settings` | （字段下方） | `harness.source_settings` 或 `harness.source_env` |
| `remote_connection_view` | 账户名 | caption 为 `"{url} · {role}"` |
| 同上，编辑令牌 | `connector.token` | `connector.token_help` |
| `settings_computer.rs` 应用列表 | 应用名 | `settings_check` 的 comment 是 `application_id` |
| `local_execution_setup_view` | 工作区名称等字段 | `worker.local.workspace_hint`、`worker.local.enable_hint`，页面自己用 caption 字号画出 |

已经收进 `settings_help` 弹窗、行下不再常驻的句子：`agents.description`、`engram.hint` 与 `engram.*_hint`、`computer.hint`、`shortcuts.hint`、`browser_use.setup_hint`、`connector.description`、`harness.new_sessions`。弹窗正文仍是同一类说明。

外观、语言、快捷键命令行多数把 description 传成 `""` 或 `None`，这些行没有第二行。字体三行是反例：hint 和标题不同，`setting_help` 会保留。

## Projects 的例子

`ProjectTab` 只有标签，没有副标题。第二行在页内小节和列表行。

| 位置 | 第一行 | 第二行 |
| --- | --- | --- |
| `project_view.rs` `project_settings` | `project.binding` | `project.binding_hint` |
| `project_execution` | `project.workspace` | 路径，或 `project.no_workspace`；再一段 `project.environment_limit` |
| `project_sources` | `owner/repo` | caption 字号的 `roadmap_path`；无仓库时标题下是 `project.no_sources` |
| `research_projects.rs` `project_overview` | `research.goal` | 目标正文；没有目标时是 caption 色的 `research.goal_empty`。未保存的研究项目则在标题下画工作区路径 |
| `research_resources` | `research.linked` | 空列表时 `research.links_empty` |
| `pero-chat-ui` `ChatPanel::chat_view` | 项目首屏 composer | 其下 caption 行 `project.agent.composer_hint` |
| `remote_view/workers.rs` `list_row` | Worker / Agent / server 名 | `Some(summary)`：状态、`project/workspace`、工具数量 |

## 文案键的形态

`resources/locales/en.json` 与 `resources/locales/zh-CN.json` 各 1584 条。以后缀计：`hint` 44、`help` 7、`description` 10、`subtitle` 1。其中设置、连接、MCP、记忆、Computer、项目、研究、Worker 相关的有 27 条，键名是 `*.hint`、`*.help`、`*.description`，没有统一的 `settings.*.description`。

另外一批整句没有这些后缀，调用处仍把它们画成标题下的第二行：`project.no_workspace`、`project.environment_limit`、`project.no_sources`、`mcp.no_secrets`、`harness.source_settings`、`harness.source_env`。

`worker.local.first_hint` 只存在于两份 locale，当前 Rust 没有引用。

## 为什么代码仍然一直出副文案

现有文字规则只去掉和控件名相同的说明，并写明标题后面可以放辅助信息。按 DESIGN.md 和组件库写页面，第二行是被允许的。`setting_help` 的注释也只说 “do not repeat the setting name”，实现与这句话一致。

调用处和 locale 按「名称 + 另一句」准备。渲染器画出传入的那一句。字体 hint、导入说明、令牌说明、绑定说明都和标题不同，过滤留不住。`settings_message(Help)` 和项目页手写的 muted `div` 连相等检查都没有。

共享行组件不预留空的 caption 槽。看见第二行，是因为调用方传了内容。Projects 的小节标题不走 `setting_help`，设置页那条「不要重复控件名」盖不住它们。

## 若要真正消掉

规则需要写进 AGENTS.md 的 UI 节，并在 DESIGN.md「内容与层级」和 `packages/pero-design/README.md` 的 `list_row`、settings 行写同一句。建议原文：

> 设置行、项目小节标题和列表行只显示名称，名称旁可以放行尾的值、状态或动作。不要在标题下再放 caption、comment、hint、description 或说明段落。操作条件放进已有的 About 或确认弹窗，或直接体现在控件的取值上。空状态单独成块，不挂在标题下面。路径、URL、绑定 ID 若仍需可见，放在行尾值，不放在标题下。

只改文档，已经画出的第二行还在。要让界面停掉，改绘制点：

- `setting_help` 今天会保留和标题不同的文案。让它一律返回 `None`，只能盖住 `settings_row`、`settings_check`、`settings_field`，以及 `settings_status` 里和标题相同的行尾值。
- `settings_message(SettingMessage::Help)` 要单独停用，或不再把说明传进去。否则 MCP 策略说明、`mcp.no_secrets`、Harness 来源说明仍在。
- 调用点仍在把 locale 字符串送进来：`settings_view.rs` 的 `font_settings`，`settings_mcp.rs`，`settings_harness.rs`，`remote_connection.rs`，`settings_computer.rs`，`local_execution.rs` 的 `local_execution_setup_view`。
- 项目页不经过 `setting_help`：`project_view.rs` 的 `project_settings`、`project_execution`、`project_sources`；`research_projects.rs` 的 `project_overview`、`research_resources`；`crates/pero-chat-ui/src/chat.rs` 的项目 composer；`remote_view/workers.rs` 的 `list_row` caption。
- 先改调用，再删没有引用的 locale 键。只删键时，`t("…hint")` 仍会把键名或缺失标记画出来。
