---
kind: analysis
date: 2026-11-30
status: note
---

# AffectUI Clean：Settings 与 Projects 可借用的视觉节奏

这篇放在 `docs/design-docs/`，和 [快捷键对照](keyboard-shortcuts.md)、[会话工作区文件树](conversation-workspace-file-tree.md) 一样，是给后续界面改动用的分析，不另开 issue。

测量日 2026-11-30。风格选择器停在 Clean、浅色。数字来自公开页面上已渲染预览的 computed style 和设计系统页上写出的 token。预览会自己播放，同一组件前后两帧的「当前步骤」会变；下面记的是角色和尺寸，不是某一帧的动画进度。

## 目的

给以后改 Settings 和 Projects 留一份样式记录。以后的改版只把这里的结构映射到 Discovery Spectrum 已有 token。色板继续用 [DESIGN.md](../../DESIGN.md) 的海军蓝与光谱青。站点强调色 `#1d93d2`、组件里的信息蓝、Pro 粉都不进入 Pero。

## 许可边界

Agent 组件标了 Pro。组件注册表 JSON（形如 `/r/*-clean.json`，例如审批门的 `approval-gates-clean.json`）会返回 HTTP 401。这次没有请求这些地址，没有点 Copy、Get Pro，也没有把安装动作走成源码下载。

公开按钮注册表 `button-clean.json` 在更早一次检查里返回 HTTP 200。它是公开文件。这次没有重新下载，也没有把文件或大段组件源码放进仓库。

记录的是预览里能算出来的字号、圆角、间距、发丝边和状态色角色。页面上的组件 class 只当作下次复测的定位名。样式表和标记没有抄进本文。

## Clean 全局 token

站点壳和组件语义是两层。

站点壳写在 `:root`。本轮在设计系统页又读了一次，和上一轮一致。正文 13px，字体 Inter, ui-sans-serif, system-ui, -apple-system, sans-serif。`--accent` 仍是 `#1d93d2`。

| token | 浅色 Clean |
| --- | --- |
| `--bg` | `#f5f5f5` |
| `--card` | `#fff` |
| `--panel` | `#fcfcfc` |
| `--preview` | `#fafafa` |
| `--text` | `#0a0a0a` |
| `--text-muted` | `#737373` |
| `--text-subtle` | `#0006` |
| `--border` | `#e5e5e5` |
| `--border-soft` | `#0a0a0a1a` |
| `--card-stroke` | `#0a0a0a0e` |
| `--panel-stroke` | `#ececec` |
| `--primary` / `--primary-fg` | `#171717` / `#fff` |
| `--accent` / `--accent-soft` | `#1d93d2` / `#1d93d21a` |
| `--hover-bg` / `--muted-bg` | `#0000000d` / `#0000000a` |
| `--radius-card` / `--radius-panel` / `--radius-preview` / `--radius-pill` | 14px / 18px / 10px / 999px |
| `--duration` / `--ease-out` | `.18s` / `cubic-bezier(.22, 1, .36, 1)` |
| `--shadow-card` | `0 1px 1.5px #0000000a, inset 0 -1px 0 #0000000f` |
| `--panel-shadow` | `0 1px 0 #0000000a, 0 2px 1px -1px #0000000d` |
| `--shadow-pop` | `0 4px 42px #0000000f, 0 2px 6px #0000000d, 0 0 0 1px #0000000f` |
| `--lift-shadow` | `0 4px 12px -6px #00000017` |

同一套变量里还有 Pro 营销色：`--pro-from #dd0674`、`--pro-to #5e3ee0`、`--pro-bg #fdf2f8`。这三色留在营销层。

侧栏（上一轮，本轮未重测）：底 `#f5f5f5`。当前项 `rgba(0,0,0,0.05)`，圆角 8px，padding 约 `5.25px 14px 5.25px 31.5px`，13px / 400。

组件语义 token 在 [Colors](https://www.affectui.com/design-system/colors) 页公开列出，前缀 `--aui-`。组件预览用的是这一层，主按钮填色是近黑，站点蓝只做强调和进行中。

| 角色 | 公开值 | Pero 对应 |
| --- | --- | --- |
| 正文 ink | `rgba(0,0,0,0.88)` | `text #172536` |
| 次级 muted | `rgba(0,0,0,0.45)` | `text-muted #4A5C6E` |
| 占位 | `rgba(0,0,0,0.3)` | `disabled-text #596B7D` |
| 表面 / 弱表面 | `#ffffff` / `rgba(0,0,0,0.03)` | `surface #FFFFFF` / `surface-muted #EEF3F8` |
| 边 / 强边 | `rgba(0,0,0,0.08)` / `rgba(0,0,0,0.13)` | 见下文发丝边；现有 `border #C5D3E0` 更实 |
| 主按钮 / 其上的字 | `rgba(0,0,0,0.88)` / `#ffffff` | 保持 `action #007F86` / `on-action #FFFFFF` |
| 焦点 | `rgba(0,96,226,0.7)` | 保持 `focus #007F86` |
| 危险 / 危险底 | `#c4320a` / `rgba(240,68,56,0.1)` | `error #B54445` / `error-bg #FDEEEF` |
| 警告 / 警告底 | `#b25e00` / `rgba(242,138,46,0.12)` | `warning #8A5D17` / `warning-bg #FFF5DF` |
| 成功 / 成功底 | `#1e8a4f` / `rgba(95,200,138,0.14)` | `success #35704B` / `success-bg #EBF5EF` |
| 信息 / 信息底 | `#0070d6` / `rgba(1,144,254,0.1)` | `info #3C65A0` / `info-bg #EEF3FC` |

调色板页另有蓝 `#0190fe`、绿 `#5fc88a`、琥珀 `#e8b000`、橙 `#f28a2e`、红 `#f04438`、粉 `#ee3e9e`、紫 `#a651f0`、teal `#13b3a0`、青 `#14b3f0`。图表若以后需要彩色点，走 DESIGN.md 已有的 `chart-1`…`chart-6`。粉和紫不进品牌色。

[Typography](https://www.affectui.com/design-system/typography) 只登记两枚字体：正文 Inter（样本上是 Inter, InterVariable），等宽 `ui-monospace, "SF Mono", Menlo, Consolas, monospace`。没有独立的字号阶梯页。页面标题实测 24px / 600，字距 -0.5px，行高 32px。组件里的字号见下一节。

[Radius](https://www.affectui.com/design-system/radius)：`--aui-radius-sm` 5px，`--aui-radius` 7px，`--aui-radius-lg` 10px。预览里还出现 4、6、8、12、14。5/7/10 是命名阶梯；更大的圆角用在整张卡上。

[Shadows](https://www.affectui.com/design-system/shadows)：

| 名称 | 值 |
| --- | --- |
| `--aui-shadow-card` | `0 0 0 0.5px rgba(0,0,0,0.06), 0 1px 1px -1px rgba(0,0,0,0.1), 0 1px 2px rgba(0,0,0,0.05)` |
| `--aui-shadow-popover` | `0 0 0 0.5px rgba(0,0,0,0.08), 0 8px 24px -6px rgba(0,0,0,0.14), 0 2px 6px -2px rgba(0,0,0,0.06)` |

肉眼先看到的是 0.5px 发丝环。后面两层只把白卡片从 `#f5f5f5` 底上托起来。

[Spacing](https://www.affectui.com/design-system/spacing) 写明 2px 网格。常用间隙 4、6、8；行和字段内边距 12；卡片和面板内边距 16；页或对话框的节距 24。5 和 7 只用于差 1px 会露馅的边缘。控件三档高度：小 24、默认 28、大 32。触控时控件至少 32–40px，字 16px。

[Motion](https://www.affectui.com/design-system/motion)：缓动与站点 `--ease-out` 相同，`cubic-bezier(0.22, 1, 0.36, 1)`。弹出用 `cubic-bezier(0.34, 1.56, 0.64, 1)`。时长：悬停 120ms，淡入 160ms，菜单 220ms，卡片移位 320ms，整列进入 420ms。站点 `--duration` 0.18s 落在 160 和 220 之间。

图标、焦点专页、层级专页这次没打开。焦点色用的是 Colors 页上的 `--aui-focus`。

## 已看过的 Approval Gates 与 Agent Inbox

上一轮测量，本轮没有重开这两页。

Approval Gates（`ui-gatec` / `ag-demo`）：

- 摘要卡圆角 12，白底。阴影是 `rgba(0,0,0,0.06)` 的 0.5px 环加很小的偏移。标题 “Approvals” 13/500 `#000`。任务名 13/400，45% 黑。
- 胶囊 “Waiting on you”：字 `#b25e00`，底 `rgba(255,156,0,0.16)`，11.5px / 500，圆角 5px，padding `0 7px`，高 20，间隙 5，带一颗脉冲点。
- 统计：标签 10px / 500、大写、字距 0.5px、45% 黑；数值 13/500、`rgba(0,0,0,0.88)`。条的 padding `9px 10px 9px 12px`。
- 决策卡圆角 14，padding `14px 16px`，间隙 10。阴影含 `0 10px 28px -12px rgba(0,0,0,0.16)` 和 0.5px 环。动作标题 15/500。原因 12.5/400、约 61% 黑。人物行 12/400、45% 黑。“Blocking” 用同一琥珀胶囊。
- Diff 槽：底 `rgba(0,0,0,0.024)`，圆角 8，内描 0.5px 环，字 11.5px。删除行 `rgb(196,50,10)` 配约 7% 红底；新增行 `rgb(20,92,53)` 配约 8% 绿底。
- 已决定行：高 32，圆角 9，白底，同一发丝阴影。行首 padding `0 9px`，间隙 8。节标签 10/500、大写、字距 0.5px。

Agent Inbox（`ui-aic`）：

- 标题 14/500 `#1c1c1f`。面包屑 `#8e8e96`，斜线 `#b4b4bb`。
- Board / List 分段：轨道底 `#f4f4f5`，圆角 10，padding 3。选中白底，圆角 7，12.5px / 500，高 26，padding `0 10px`。
- 泳道底 `#f4f4f5`，圆角 14，padding 4。泳道名 11/500 `#8e8e96` 大写。计数胶囊约 11/500，圆角 6，淡紫洗。
- 卡片白底，圆角 10，1px `#e9e9ec`，主体 padding `12px 14px 12px 12px`。标题 14/500 `#1c1c1f`。描述 13/400 `#55555c`。状态词 12.5px；失败图标 `#f04438`。元信息 12px `#8e8e96`。

## 这几页反复出现的结构

下面八个组件加上 Tree、Decision Card，卡片配方是同一套。各页只补它自己的行、泳道或状态。

发丝卡片。白底，阴影等于 `--aui-shadow-card`。圆角按尺度变：树节点 8，计划卡和分类账面板 10，工作台卡和队列壳 12，回顾外壳和决策卡 14。监控卡是变体：圆角 14，环是 1px `#efeeee`，再加很轻的下落阴影，发丝环更淡。

眉题。10px / 500，大写，字距 0.5px，颜色 45% 黑。队列的列头和 “QUEUE DEPTH” 是这一档。回顾的泳道名是 11.5px / 500、45% 黑，句子大小写。计划卡顶部的 “Plan · 5 steps” 是 12px / 400、45% 黑。三档都比正文轻，都坐在卡片外面或卡片顶上，不进按钮。

状态胶囊，四档角色：

| 角色 | 字 | 底 | 出现位置 |
| --- | --- | --- | --- |
| 等待人 | `#b25e00` | `rgba(255,156,0,0.16)` | Decision Card “Needs you”，11px / 500，圆角 5，高 18，padding `0 6px`。与审批门琥珀胶囊同一配方 |
| 进行中 | `rgba(0,109,203,0.95)` 或 `#0070d6` | `rgba(0,143,245,0.098)` 或 `rgba(0,96,226,0.08)` | 树节点、队列 Live、监控 “Needs you / Running”、工作台 “Working”。圆角 4–6，11–12px / 500 |
| 完成 | `#1e8a4f` 或 `rgba(0,125,46,0.88)` | `rgba(95,200,138,0.1)` 或 `rgba(0,164,51,0.098)` | 回顾 “Done”、树 “Done”、监控 “Finished” |
| 失败 | `rgba(215,36,0,0.855)` | `rgba(245,43,0,0.094)` | 树 “Failed”、队列 FAILED 数字。Colors 页的危险字是 `#c4320a`，调色板红是 `#f04438` |

泳道时间线里的 “Idle” 和 “Needs you” 胶囊是同一只中性芯片：11px / 500，字 `rgba(0,0,0,0.61)`，底 `rgba(0,0,0,0.06)`，圆角 4，高 17。状态色画在时间块上，不画在芯片上。进行中的块是信息蓝洗，左侧 2px 内条 `rgba(0,96,226,0.5)`；空闲块是 `rgba(0,0,0,0.05)`。

浅井。说明、命令、文件步骤放在 `rgba(0,0,0,0.03)` 或 `#f4f4f5` 上，圆角 8，常带 0.5px 内环。工具名芯片更小：11px / 400，底 `rgba(0,0,0,0.043)`，圆角 5，高 16，padding `0 5px`。

行。紧凑列表行高 26–32，圆角 6–9。分类账因为一行里有前后值，行高 56。正文 13，元信息 12 或 11，时间常用 27% 黑。

字号在组件里实际是：栏目标题 13/500 纯黑；卡片标题 15/500 或问题 14/500；名称 13/500、`rgba(0,0,0,0.88)`；说明 12/400，45% 或 61% 黑；胶囊 11–11.5/500。组件根上的继承色经常是 `rgba(0,0,0,0.61)`，介于 muted 和 ink 之间。

## 新分析的组件

### 设计系统页

[Design system](https://www.affectui.com/design-system) 是 token 目录，不是组件。浅色 / 深色是页面上的两个 radio。子页 Colors、Typography、Radius、Shadows、Spacing、Motion 的值已写在上面。token 行本身是一张白卡片：圆角 12，发丝环加 `0 1px 2px rgba(0,0,0,0.03)`，行高 56，交替行 `#f9f9f9`，行圆角 9。节标题 13/500 `#737373`。这张目录卡和 Settings 的 `settings_rows` 是同一类东西：一组相关行，一条外轮廓。

### Agent Plan

`ui-plc`。跑之前给人看的步骤列表：改名、排序、删除、看计时。[https://www.affectui.com/components/agent-plan](https://www.affectui.com/components/agent-plan)

对应 Projects 任务展开后的步骤，也就是 `crates/pero-ui/src/local_roadmap.rs` 里选中一条之后的详情。现在详情标题用 `TYPE_HEADING`（18，semibold），下面是正文和 12px 说明，没有步骤行。

这页多出来的尺寸：卡圆角 10，宽约 440。头 padding `16px 16px 10px`，标题 15/500 纯黑、行高 24。步骤高 54，圆角 6，padding `8px 10px`，列间隙 10。序号圆 20。名称 13/500 ink，说明 12/400、45% 黑。竖轨宽 1px，`rgba(0,0,0,0.08)`。底栏高 48，上边 0.5px `rgba(0,0,0,0.06)`。“Running · 4 of 5” 13/400、45% 黑，图标用焦点蓝。添加行高 32，圆角 6，padding `6px 10px`。

### Agent Workbench

`ui-awbc`。一个人、一个代理、它拿到的文件、它用过的工具，各自一张卡，软连接。[https://www.affectui.com/components/agent-workbench](https://www.affectui.com/components/agent-workbench)

对应项目概览里「这次工作碰到了什么」。`research_projects.rs` 的 `project_overview` 现在是目标（`TYPE_BODY` 14、semibold）加说明，没有这种分卡。

卡圆角 12，padding 大约 `12px 14px`。人名 13/500 纯黑。请求泡泡底 `rgba(0,0,0,0.03)`，圆角 `4px 10px 10px`，内环 0.5px `rgba(0,0,0,0.08)`，字 `rgba(0,0,0,0.88)`。文件行高 28，文件名 13/400 ink，大小 12/400、45% 黑。“Used” 11px / 500，圆角 5，高 18，成功绿字配成功浅底。头像 26 的圆，白底，0.5px 环。

### Agent Lanes

`ui-alc`。每个代理一条横向时间轨，任务块长到 “now”，批准画在块上。[https://www.affectui.com/components/agent-lanes](https://www.affectui.com/components/agent-lanes)

这是时间线，和 Inbox / Recap 的竖向看板泳道不同。Settings 用不上。Projects 只有在要同时看多个代理的一段时间时才用得上；当前任务列表没有这个域。

外壳圆角 10。栏高约 51，padding `14px 16px`，标题 “Agents” 13/500。时间窗芯片 “Last 30m” 12/500，底 `rgba(0,0,0,0.06)`，圆角 6，padding `2px 8px`。每个代理行高 50，左列宽约 176，padding `0 12px 0 16px`。名字 13/500 ink，模型名 12/400、45% 黑。头像 25，圆角 6，字 10/500，字距 0.3px。任务块高 29，圆角 6，padding `0 8px`，标签 12/500。身份芯片保持中性；颜色只加在正在走的块上。

### Agent Monitor

`ui-agmc`。一张卡上看当前步骤、时钟、花费，以及需要确认时的命令原文。[https://www.affectui.com/components/agent-monitor](https://www.affectui.com/components/agent-monitor)

对应单条任务的状态卡，比 Plan 更短，比路线图详情更密。

卡宽约 340，圆角 14，padding `14px 14px 10px`，间隙 10。名称 13/500 纯黑，角色 11/400、45% 黑，花费 11/400、45% 黑。状态胶囊 11/500，圆角 4，高 18，padding `0 6px`，点 6px。命令井 `#f4f4f5`，圆角 8，高 36。已完成步骤高 26，圆角 7，padding `0 8px`，标签 12/400、61% 黑，耗时 12/400、27% 黑。进度条分段高 6，圆角 3，完成段用成功浅底。安静按钮 “Log” 12/500、45% 黑，圆角 7，高 26，padding `0 8px`。采样时见过 “Finished” 和 “Needs you / Running” 两帧，胶囊颜色按上面的表。

### Agent Queue

`ui-agqc`。排队、工人槽、Done / Failed 计数，加上一张深度图。[https://www.affectui.com/components/agent-queue](https://www.affectui.com/components/agent-queue)

对应 Projects 任务若要分成等待、进行、完成。深度图留给以后的监控，不进 Settings。

壳圆角 12，白底，发丝阴影。头 padding `12px 12px 12px 16px`，标题 13/500，队列名 13/400、45% 黑。Live 胶囊 12/500，信息蓝字，底 `rgba(0,143,245,0.098)`，圆角 5，高 20，padding `0 7px`，脉冲点 6px。Pause 和人数步进器是白底发丝按钮：13/500，圆角 6，高 28。统计数 15/500 ink，分母 13/500、45% 黑。列头是标准眉题。槽和井：底 `rgba(0,0,0,0.02)`，圆角 6–8，内环 0.5px `rgba(0,0,0,0.06)`。作业行高 28，圆角 6，白底发丝阴影，名称 12/400 ink。Done 计数 20/500 纯黑；Failed 计数用失败红。列头字仍是 45% 黑，颜色放在数字和图标上。

### Agent Ledger

`ui-ldgc`。代理改过的每一条，带 Undo；悬停才揭示依赖。这次只量了静止行。[https://www.affectui.com/components/agent-ledger](https://www.affectui.com/components/agent-ledger)

对应变更或交付记录。Settings 的一行通常是标签加控件；这里一行要放下「动作、对象、旧值、新值、时间和系统」。

标题条在卡片外：高 20，“Ledger” 13/500，代理名 13/400、45% 黑，摘要 12/400、45% 黑，间隙 14。面板圆角 10，padding 4。行高 56，圆角 7，padding `9px 12px 9px 10px`，列间隙 12。图标 28，圆角 7。动作 13/500 ink，对象 13/400、61% 黑。旧值 12/400、45% 黑，箭头 27% 黑，新值 12/400、61% 黑。Undo 12/500 ink，圆角 6，高 24，padding `0 7px`，间隙 5。

### Agent Recap

`ui-rcp`。离开期间的汇总：一条小图，然后 Needs you / Failed / Done 三列，动作在卡片上。[https://www.affectui.com/components/agent-recap](https://www.affectui.com/components/agent-recap)

泳道配方和 Agent Inbox 相同，这里不另写一遍卡片。对应 Projects 概览上的「要处理 / 失败 / 完成」。三列的存在以域状态为准；没有这三态就不要做出三列。

外壳圆角 14，padding `16px 16px 12px`。标题 15/500 纯黑。副题 “Since 6:40 PM” 12/400、45% 黑。时长胶囊 11.5px / 500，底 `rgba(0,0,0,0.05)`，圆角 5，高 18。泳道 `#f4f4f5`，圆角 14，padding 4。泳道头 11.5px / 500、45% 黑，高 32。计数胶囊三列同一个淡紫洗 `rgba(166,81,240,0.06)`，圆角 6，高 18；紫来自调色板 `#a651f0`，Pero 用 `info-bg` 或 `accent-soft`。内卡圆角 10，padding `9px 10px 9px 9px`，标题 13/500 ink，说明 12/400、45% 黑，时间 11/400、27% 黑。Review 是幽灵按钮，12/500、45% 黑；Approve / Merge / Retry 是白底 12/500 ink，圆角 6，高 24。Done 胶囊是成功档，11.5px / 500，圆角 5，高 20。

### Agent Tree

`ui-agtc`。编排者和子代理的树，每张卡上有状态、花费和时间，分支可以折成一行。[https://www.affectui.com/components/agent-tree](https://www.affectui.com/components/agent-tree)

对应多代理的层级。会话文件树仍应是行，不必改成卡片树。节点是小卡：圆角 8，padding `10px 10px 8px`，发丝阴影。子层 `padding-left: 32px`。连接线采样到 `rgb(131,199,254)`。名字 13/500 纯黑，模型 11/400、45% 黑，任务 12/400、61% 黑。花费 11/500 ink，时间 11/400、45% 黑。状态胶囊 11/500，圆角 4，高 18：Running 信息蓝，Done 成功绿，Failed 失败红。顶栏 “1 failed” 是同一失败色的胶囊，12/500，圆角 5。“4 running” 只是 12/400 的信息蓝字，没有底。

### Decision Card

`ui-dcc`。代理把问题放在一张卡里：编号选项、推荐标记、自己的一句话。[https://www.affectui.com/components/decision-card](https://www.affectui.com/components/decision-card)

和 Approval Gates 的决策卡是同一张抬升卡，阴影实测 `0 0 0 0.5px rgba(0,0,0,0.07)` 加 `0 10px 28px -12px rgba(0,0,0,0.16)`。圆角 14，内边距 6，外面再留 8。Settings 的普通行用不上这层抬升。Projects 里需要人当场选一项时才用。

“Needs you” 是审批门那只琥珀胶囊，11/500，圆角 5，高 18，padding `0 6px`。任务名 12/400、45% 黑。Later 12/500、61% 黑，圆角 6，高 24。问题 14/500 ink。选项行高 44，圆角 8，padding `4px 8px 4px 6px`。序号格 22，12/500、45% 黑，底 `rgba(0,0,0,0.05)`，圆角 6。选项名 13/500 ink，摘要 12/400、45% 黑。Recommended 是中性芯片，11/500、45% 黑，底 `rgba(0,0,0,0.05)`，圆角 5，高 18。发送钮是 19px 的圆，底 `rgba(0,0,0,0.88)`。

页面简介写了 Approve / Decline。这次量到的帧是编号选项，帧里没有这两只按钮，所以没有它们的尺寸。

Agent Handoff 没有打开。分类账已经覆盖「一行变更加一个行内动作」，移交卡大概率重复这套行。

## 和 Pero 现状的差距

色板对照见上表。结构差距如下。token 名在 `crates/pero-theme/src/design_tokens.rs`，设置组件在 `crates/pero-theme/src/design.rs`。

发丝边对实边。AffectUI 列表和卡片靠 0.5px、约 6% 黑的环。`list_surface` 和 `settings_rows` 用 `border_1()` 加 `palette.border`，浅色是 DESIGN.md 的 `#C5D3E0`，1px，偏蓝灰，在 `#F7F9FC` 上比发丝环显眼。`settings_group` 的注释写明分组不画卡片、不画线，页面底就是表面。

眉题。AffectUI 用 10px / 500、大写、字距 0.5px、45% 黑。`settings_group` 的组标题用 `TYPE_LABEL`（12）、`WEIGHT_LIST_TITLE`（medium）、`text_muted`，左 padding `SPACE_16`，上 padding `SPACE_8`，句子大小写，没有字距。项目详情里的 “acceptance” 也是 `TYPE_CAPTION`（12）加 `text_muted`。

胶囊。AffectUI 状态胶囊圆角 4–5，11–12px / 500，字和浅底成对。Pero 有 `RADIUS_BADGE` 4，也有成对的 `warning` / `warning-bg`、`success` / `success-bg`、`error` / `error-bg`、`info` / `info-bg`。缺的是把这四对用成 11px 胶囊的共同写法，以及进行中走 `info` 而不是 `action`。

分段控件。Inbox 的 Board / List 是 `#f4f4f5` 轨道、圆角 10、padding 3，选中白底圆角 7、高 26。`project_view.rs` 的 `project_view_tabs` 是 ghost 小按钮，`rounded_none`，选中时 `border_b_2` 用 `action`，标签条本身 `border_b` 0.5 用 `border`。本地 / 云端任务位置在 `local_roadmap.rs` 里也是 ghost 按钮加菜单，不是轨道。

泳道。Recap 和 Inbox 的列是 `#f4f4f5`、圆角 14、padding 4。`local_roadmap.rs` 的任务列表是 `px(12)` 的滚动列，空状态用 `text_muted`。选中后的详情标题是 `TYPE_HEADING` 18 semibold。没有泳道，也没有 10px 眉题。

行高。AffectUI 默认控件 28，大控件 32，作业行 28，分类账行 56，监控步骤 26。Pero `ROW_NAV` 是 32，和它的大档对齐。`settings_row` 在 `min_h(ROW_NAV)` 之外还有 `py(SPACE_8)`，视觉上比 32 更高。间距阶梯是 `SPACE_4/8/12/16/20/24`。AffectUI 常用 6 和 10，16 之后直接到 24，没有 20。

圆角。`RADIUS_PANEL` 12 已经接近它们的卡片 10–12。`RADIUS_SELECTION` 8 接近树节点。`RADIUS_BUTTON` 6 接近行和文字按钮。`RADIUS_BADGE` 4 比它们的胶囊 5 略方。没有单独的 10。`RADIUS_PANEL` 12 用在设置目录上是合适的；不要把面板改成站点壳的 18。

主操作色。AffectUI 组件的主按钮是近黑 `rgba(0,0,0,0.88)`，蓝只表示进行中和焦点。Pero 的主操作是 `action #007F86`。按钮继续填光谱青。

## 建议的落地顺序

这次只记建议，不改 Rust，也不改 token。

先做 Projects 的任务列表和概览，再做 Settings 分组。任务列表是人每天读状态的地方；设置分组已经有「标题在上、行在一张轮廓里」的结构，改动应该更小。

1. Projects 任务列表和概览。文件：`crates/pero-ui/src/local_roadmap.rs`、`crates/pero-ui/src/research_projects.rs`。先加眉题和状态胶囊，列表外轮廓从 `#C5D3E0` 实边收到发丝环。步骤行若要做，用 Plan 的 13/500 名称加 12/400 说明，行高可以先守住 `ROW_NAV` 32，不必先压到 26。概览上只有真的存在「要处理 / 失败 / 完成」时才加 Recap 那种泳道，轨道色用 `surface-muted`，圆角用 `RADIUS_PANEL`。
2. 项目标签。文件：`crates/pero-ui/src/project_view.rs` 的 `project_view_tabs`。轨道用 `surface-muted`，选中块用 `surface`，字用 `text`。这步放在列表眉题之后，因为标签换结构会碰到整条项目导航。
3. Settings 分组。文件：`design.rs` 的 `settings_group`、`settings_rows`、`list_surface`。组标题改成眉题的字号和字距。目录继续是一条外轮廓，分组继续不包卡片，页面底继续是 canvas。边从 `border` 换成发丝角色。行高先保持 `ROW_NAV`。

颜色继续用 Discovery Spectrum。建议动的 token，都映射到现有色，不新增品牌 hex：

| 想改的角色 | 建议 | 先不要做的 |
| --- | --- | --- |
| 列表和设置目录的边 | 新增一个发丝角色，浅色用 ink 约 8% 的透明度，深色用比 `dark.border #34485D` 更轻的一档。`border #C5D3E0` 留给输入框和需要看清的分隔 | 把 `#e5e5e5` 或 `#262628` 写进品牌色 |
| 眉题 | 新字号 10 或 11，字重 medium，字距约 0.5px。组标题从 `TYPE_LABEL` 12 挪过去 | 把 `TYPE_BODY` 14 全局改成 13 |
| 圆角 | `RADIUS_PANEL` 12 留给目录。任务内卡需要 10 时再加一个卡片圆角。胶囊先复用 `RADIUS_KBD` 5，或把 `RADIUS_BADGE` 从 4 调到 5 | 引入 14 和 18，除非真的做决策卡那种抬升层 |
| 状态底 | 等待人 → `warning` / `warning-bg`；完成 → `success` / `success-bg`；失败 → `error` / `error-bg`；进行中 → `info` / `info-bg` | 抄 `#b25e00`、`#1e8a4f`、`#0070d6`、`#1d93d2` |
| 计数和图表点 | 计数底用 `info-bg` 或 `accent-soft #E7F3F5`。图点用 `chart-*` | 抄淡紫洗 `rgba(166,81,240,0.06)` 和 Pro 粉 |
| 间距 | 图标到标签若差 2px，再考虑 6。现有 4/8/12/16/24 够第一轮 | 为了对齐 AffectUI 删掉 `SPACE_20` |
| 阴影 | GPUI 这边现有写法是 `border_1`。第一轮用发丝边代替多层阴影。抬升阴影只在决策卡那种浮层上考虑 | 把 `--shadow-pop` 或 `--lift-shadow` 抄进普通列表 |

主按钮、焦点环、链接保持 `action` / `focus` / `link` 的光谱青。近黑主按钮是 AffectUI 的品牌选择，不是这轮要借的结构。

## 暗色，只记了一处差值

设计系统页和组件页都有一键 Light / Dark。点了 Dark 之后只看了站点变量和 Agent Workbench 一张卡，然后切回浅色。切回后 `:root` 的 `--bg` 恢复为 `#f5f5f5`，`color-scheme` 为 light。

暗色站点变量：`--bg #0c0c0d`，`--text #ededed`，`--text-muted #8f8f8f`，`--card #19191b`，`--border #262628`，`--panel #121213`，`--preview #1f1f21`，`--primary #ededed`，`--primary-fg #121213`。`--accent` 仍是 `#1d93d2`。工作台卡片 computed 底 `rgb(28,28,30)`，人名 `#fff`，消息字约 90% 白，消息底约 4% 白，环变成 0.5px `rgba(255,255,255,0.08)` 再加一层较深的下落。

Pero 暗色已经在 DESIGN.md：`bg #0B1420`，`surface #121F2E`，`text #EAF1F8`，`text-muted #ACBBCB`，`border #34485D`。暗色同样只借发丝和字号，表面继续用这套深空蓝，不用 `#0c0c0d`。

## 未验证

- 暗色只抽了站点壳和 Workbench 一张卡。Plan、Lanes、Monitor、Queue、Ledger、Recap、Tree、Decision Card 没有在暗色下重测。
- Approval Gates 和 Agent Inbox 沿用上一轮数字，本轮没有重开。
- 设计系统的 Iconography、Focus、Layers 没打开。
- Agent Handoff 没打开。
- Decision Card 简介里的 Approve / Decline 没有出现在量到的那一帧。
- 预览在自己播放。Plan、Monitor、Workbench、Queue 的「当前步骤」会变，状态色按角色记，不按某一秒的句子记。
- 没有在运行中的 Pero 里并排对照。Native 和 Electron 都没有打开。
- 没有请求 Pro 注册表，也没有把公开的 `button-clean.json` 放进仓库。
