<p align="center">
  <img src="docs/assets/openpero-mark.svg" width="72" alt="Pero 标志">
</p>

<h1 align="center">Pero</h1>

<p align="center">
  <b>读论文、运行科研应用，复核结果背后的证据。</b>
</p>

<p align="center">
  <a href="#方法论">方法论</a> ·
  <a href="#paper从阅读到证据">Paper</a> ·
  <a href="#科研-app">科研 App</a> ·
  <a href="#工作台能力">工作台能力</a> ·
  <a href="#一个科研实例">科研实例</a> ·
  <a href="#开始体验">开始体验</a> ·
  <a href="DEVELOPMENT.md">开发指南</a> ·
  <a href="ROADMAP.md">路线图</a> ·
  <a href="README.md">English</a>
</p>

Pero 把论文原文、科研 App 和 Agent 对话放进同一个桌面工作台。从一篇 PDF 开始：阅读、提问，再沿着回答中的引用回查原文。把证据留在研究项目里，在自己掌控的机器上运行固定的计算，再从另一台设备打开同一份结果。

[在 B 站观看 Pero 介绍](https://www.bilibili.com/video/BV13ZyQzhEiN/)，了解科研工作台和以插件化 App 为核心的 Agent 架构。

## 方法论

- **保留原始证据。** 保存论文，报告引用回到实际读过的原文片段；之前的回答不能替代来源证据。
- **先明确方法，再计算。** 固定输入、方法与比较规则，再独立复核。下方 [Fisher 案例](#一个科研实例)把这一做法用于一个已发表数值。
- **沿着记录继续研究。** 保留发现与未解决的问题，由研究者主动追问。

![目标科研工作流：问题、任务、执行、复核与项目记忆](docs/assets/openpero-overview.zh-CN.svg)

*目标流程示意：跨人员共享项目记忆和完整科研闭环仍在规划中。*

## Paper：从阅读到证据

想跟着操作，可先看后面的[开始体验](#开始体验)。

*以下是简化示意图，不是产品截图。步骤使用当前源码中的控件名，示意图早于当前导航。*

### 1. 导入

打开**论文 / Papers**。若有提示，点击**准备环境 / Prepare environment**，等待**环境已就绪**；首次可能下载 uv、CPython 3.12 和 PDF 依赖。选择**添加论文 → PDF → 导入 PDF**，或拖入一篇公开、可选取文字的 PDF。扫描页不会自动变成可检索文本。离线准备见 [Python 环境设置](DEVELOPMENT.md#python-environments-and-advanced-overrides)。

![入库：从文库添加论文并导入 PDF](docs/assets/openpero-paper-research-01-add.zh-CN.svg)

### 2. 阅读

阅读保存的原文，选中文字后点击**高亮**保存标注。导入、阅读和高亮均不需要模型账户或 API Key。

![阅读：使用论文阅读器查看原始 PDF](docs/assets/openpero-paper-research-02-read.zh-CN.svg)

### 3. 提问

点击**询问 AI / Ask AI**，或选中文字后点击**讨论选段 / Discuss selection**，带着论文上下文打开对话，不会自动发送。先配置 Agent：内置 Agent 在**设置 → 内置 Agent**中填写 API 服务和 Key，外部 Agent 使用各自的登录方式。PDF 全文研究需要 HTTP MCP 支持，见 [Agent 配置](clients/electron/README.md#agents-and-conversations)。

发送一个具体问题，例如：**“这篇论文的方法有哪些证据支持？有哪些限制需要核对？请引用原文片段。”**

![提问：将选段带入共享对话并发送问题](docs/assets/openpero-paper-research-03-ask.zh-CN.svg)

### 4. 回查

报告保存后，收起对话，点击阅读器的时钟图标（**研究记录**），打开已保存的报告。点击引用回到原文；若**引用证据**列出多个匹配位置，请选择相关位置。点击**从此处追问 / Continue from here**可准备追问，再由你发送。

![回查：打开保存的报告，通过引用核对原文](docs/assets/openpero-paper-research-04-review.zh-CN.svg)

### 5. 把证据留在项目中

在 **Projects** 创建本地研究项目。在 Paper 将已保存的报告导出为 JSON。在 **Notebook** 插入 **Evidence** 块，导入报告并选定一条引文。添加 **Finding**，勾选支持它的证据并保存修订。在项目的**资料**里点击**添加资料**，选择 Notebook，**关联**该修订。从项目重开，即可查看保存的 Finding 并回到原始证据。

**资料 → 本体**把项目中的概念和关系保存为带类型的断言。每条断言指向固定版本 PDF 某一页上的原文引句，并由你标明这段引句是否支持它。

详见 [Paper 使用与边界](apps/paper-agent/README.md#pdf-reading) · [已有 Paper 流程记录](docs/fitness/paper-harness-journey.md) · [项目与本体验证记录](docs/fitness/research-projects.md)。

## 科研 App

工作台内置 [`products/pero.json`](products/pero.json) 列出的 App。每个 App 管理自己的领域数据和方法，从**应用**进入。App 可用不代表其中的科学方法已通过验收。

| 领域 | App | 用途 |
| --- | --- | --- |
| 阅读与记录 | [Paper Agent](apps/paper-agent/README.md) | 阅读并标注 PDF，带引用提问，保存报告，重新分析一个已发表数值。 |
| | [Notebook](apps/notebook/README.md) | 编辑带版本的研究记录：文本、支持公式和 `.xlsx` 导入导出的表格、Evidence 与 Finding，并从已保存的修订生成 PDF。 |
| | [Research Ontology](docs/fitness/research-projects.md#project-ontology-2026-12-03) | 查看项目的概念、关系及其原文引证。 |
| 数据与文件 | [Data](apps/data/README.md) | 无需模型即可检查数据集版本并绘图，可用 [6 条合成记录](docs/examples/first-dataset.json)体验。 |
| | [Scientific Viewer](apps/scientific-viewer/README.md) | 预览科学文件，在与 Agent 共享的 Python/R 会话或独立 Python 内核中运行 notebook。 |
| 计算 | [Compute](apps/compute/README.md) | 连接 SSH 工作站和 Slurm 站点，批准一次固定的远程计算，并收回原始执行证据。 |
| | [HPC Benchmarks](apps/hpc/README.md) | 运行固定的数值基准，并独立复核保存的证据。 |
| 实验 | [Control Lab](apps/control-lab/README.md) | 用 python-control 和 ngspice 设计控制器与有源滤波器，再按冻结的策略重新评估。 |
| | [Lab](apps/lab/README.md) | 规划、预演并独立评估一个纯仿真的混色实验。 |
| | [LCMS2Yield](apps/lcms2yield/README.md) | 比对固定版本的 LCMS2Yield 产率表，并重跑校正因子权重。 |
| | [Virtual Cell](apps/virtual-cell/README.md) | 探索 PBMC3k 参考图谱、扰动和演示用反应模拟。 |
| 工作台 | [Insights](apps/insights) | 查看本地会话记录和项目简报。 |
| | [Connectors](apps/connectors/README.md) | 配置 MCP 服务器、凭据和对话可用的工具。 |
| | [Automations](apps/automations/README.md) | 用模板定时启动本地运行，并查看历史。 |
| | [Environments](apps/environments/README.md) | 查看为 Paper、Control Lab 和 LCMS2Yield 配置的科学软件。 |

想开发自己的 App，见 [App 清单与 SDK](apps/README.md)。

## 工作台能力

- **Agent。** 使用内置 Pero Agent，或 Codex、Claude 等外部 ACP Agent。对话流式输出，会请求审批，可以取消，重启后可以重新打开。[Agent 配置](clients/electron/README.md#agents-and-conversations)
- **项目。** 本地项目保存研究目标、可选的目录，并关联论文、实验、固定版本的数据集、Notebook 修订和从 Chrome 保存的网页摘录。项目 Agent 可以把任务委派到隔离的工作区。[验证记录](docs/fitness/research-projects.md)
- **浏览器与桌面。** Browser Use 读取并操作你为当前对话授权的标签页和站点，可用于 Electron 工作台、macOS Native 浏览器或已配对的 Chrome。Computer Use 操作已授权的 macOS 窗口；Linux X11 和 Windows 的验证范围较窄。[Browser Use](docs/fitness/browser-use.md) · [Computer Use](docs/fitness/computer-use.md)
- **代码与工具。** 对话可以运行 JavaScript REPL（Electron）或沙箱中的 Python REPL（macOS Native），并使用内置终端。在**自定义 → Skills**安装固定版本的 Skill。MCP App 在 Electron 的对话中渲染。[Skills](apps/skills/README.md) · [MCP Apps](docs/fitness/mcp-apps.md)
- **共享任务。** 项目从 GitHub Issue 或 Roadmap 文件获取任务。登录后认领一个公开任务：Pero 克隆仓库，在任务分支上运行 Agent，给你看 diff，再发布草稿 PR（Electron）。在自己的机器上登记的 Worker 执行派发给它的任务。[远程任务](clients/electron/README.md#remote-tasks) · [Linux Worker](deployment/worker/README.md)
- **共享计算。** 共享项目中的 Campaign 把计算、独立复核和人工审批串起来。有界的自适应 Campaign 根据复核过的结果选择下一个实验；新授权的数据集版本可以在 Worker 上启动一次固定的分析。[Compute 验证记录](docs/fitness/compute-249.md)
- **研究工作台。** 从 Web、macOS 或平板打开共享项目的论文、高亮、Notebook Finding 和 Worker Run，离线阅读已下载的 PDF，在手机上审批 Run。移动端的记录目前来自模拟器。[验证记录](docs/fitness/native-shell.md)

## 一个科研实例

[Fisher（1936）案例](docs/fitness/paper-fisher-reproduction.md)使用 Table I 中核对过的 100 条测量值，复算 **Table III 的一个数值**：物种内离差平方和 **19.1434 cm²**。流程固定输入和比较规则，用独立进程复核算术，再导出证据 ZIP。解压后运行 `python -I -S verify.py`，仅用 Python 标准库检查，无需模型或网络。

这是预先选定案例的单项重分析，不是通用论文复现；整篇论文仍为 `NOT_ASSESSED`（未评估）。整个流程已在真实的 macOS Electron 工作台中跑通，下载的 ZIP 也在全新目录中重新检查过；Native 与公开安装包的验收另行记录。[第二个案例](docs/fitness/paper-numeric-corpus.md#figure-10-digitization-recheck--2026-11-24)复核扫描版 NACA TN-2825 一张图上的一个读数：数字化结果一致，论文的实验结论仍为 `INCONCLUSIVE`（无法判定）。详见[固定案例说明](apps/paper-agent/skills/paper-reproduction/references/reproduction-protocol.md#fixed-real-source-reanalysis-fisher-table-iii)。

## 开始体验

> [!NOTE]
> **开发预览。** 能力说明对应当前源码，可能比最新安装包更新。下载包的能力和验收范围以对应版本的发布说明和[安装验证记录](docs/fitness/release-products.md)为准。

### 下载开发版

打开[最新公开发布页](https://github.com/phodal/pero/releases/latest)，按发布说明选择对应的文件。下表使用 v0.1.3 的文件名。

| 产品 | 平台 | 文件 |
| --- | --- | --- |
| Pero，原生工作台 | macOS Apple Silicon | `Pero-macos-arm64.dmg` |
| Pero，Electron 工作台 | Windows x64 | `Pero-windows-x64.zip` |
| Pero，Electron 工作台 | Linux x64 | `Pero-linux-x64.tar.gz` |
| Pero Electron，可选工作台 | macOS Apple Silicon | `Pero-Electron-macos-arm64.dmg` |
| Pero Worker，用于已登记的执行机器 | Linux x64 | `Pero-Worker-linux-x64.tar.gz` |

下载页附有构建信息和 SHA256SUMS。macOS 包采用 ad-hoc 签名，尚未公证。Windows 与 Linux 包未签名。Electron 与 Native 使用独立配置。

- **macOS Native：** 把 **Pero** 和 **Pero Computer Use** 一起拷入“应用程序”。使用 Computer Use 前，在系统设置中为该辅助程序授予“辅助功能”和“屏幕录制”权限。
- **Agent：** 安装包不含 Codex、Claude 等编码 CLI。请自行安装并登录，或配置内置 Agent。
- **Native 上的 Paper：** 已记录的 Paper → Notebook → Project 检查使用的是一台已有 Python 环境的 Mac。如果 Paper 在全新配置下无法准备环境，请改用 Electron DMG。详见 [Native 首次启动问题记录](DEVELOPMENT.md#native-fresh-profile-limitation)。

### 从源码运行

完成[开发环境配置](DEVELOPMENT.md#desktop-from-source)，包括指定版本的 GPUI Kit，再在仓库根目录运行：

```sh
npm run dev         # 打开 Electron 工作台
npm run dev:paper   # 在独立开发配置中打开 Paper
npm run dev:native  # 打开原生 GPUI 预览
```

`npm run dev:apps` 在独立开发配置中打开 Virtual Cell。v0.1.3 不含独立 Virtual Cell 安装包。

## 当前状态

带引用报告的论文阅读、内置 App、研究项目、Browser Use、macOS Computer Use、带 Worker 的共享任务和有界的 Compute Campaign 均已实现，并有运行记录。这些记录大多是本地运行：回环服务、ad-hoc 签名的安装包、模拟器或脚本化 Agent。每份记录都写明了自己覆盖的范围。

尚未完成：研究工作台在实体手机和平板上的验收，Compute 的 CUDA 硬件和实验室运营的集群，Developer ID 签名与公证，以及自动研究的真实模型与独立人工质量验收。App 与 Task/Run 的通用接线、项目记忆和团队同步仍在规划中。[质量门禁](docs/fitness/README.md)与[路线图](ROADMAP.md)区分实现和验收。

## 数据、权限与费用

- **数据：** App 在执行机器保存领域数据；远程模型、文献服务、MCP 连接器和共享任务服务可能收到所选提示词、来源内容或任务数据。本地阅读和 App 无需登录；共享任务会连接 Task Center，默认地址为 `https://app.openpero.com`。
- **信任：** App 后端与本地插件是受信任代码，不是通用进程沙箱。处理敏感资料前，请检查工具与会话权限策略。
- **浏览器与桌面控制：** Agent 只能操作为其对话授权的标签页、站点和窗口。授权前，请先确认页面或窗口会暴露哪些内容。
- **费用：** 模型订阅/API 调用和远程算力由服务商计费。未报告用量不等于零费用，研究调用次数和时长限制不是账单上限。环境准备后，本地阅读无需模型调用，本地 App 计算无需控制面服务。
- **证据：** 引用只能定位来源，运行成功或数值一致不代表科学结论成立。结论和未解决的证据缺口仍需自行复核。

## 方向与架构

[路线图](ROADMAP.md)提出从复核已发表结果、比较实验，走向跨人员和环境的持续研究。这些是目标工作流，不代表已完成端到端科研闭环。

![科研路线建议：复核已发表结果，比较实验，再跨人员与环境持续研究](docs/assets/openpero-research-roadmap.zh-CN.svg)

App 管理领域方法与数据，Host 管理本机进程、凭据和 Agent 会话，可选的 Go 控制面协调共享任务与 Worker。下图实线框表示已有基础，虚线框和连线表示规划能力或待接通的关系。

![科研 App、Agent 能力与交付方式](docs/assets/openpero-building-blocks.zh-CN.svg)

![Pero 架构：客户端、协调、Host 执行、环境与交付](docs/assets/openpero-architecture.zh-CN.svg)

[架构文档](docs/ARCHITECTURE.md) · [决策记录](docs/adr/README.md) · [开发指南](DEVELOPMENT.md)

## 参与贡献

带来一个科研问题、有来源的小型公开数据集、App 或独立结果复核。较大改动请先开 [Issue](https://github.com/phodal/pero/issues)，对齐范围与检查方式。详见[贡献指南](CONTRIBUTING.md)，欢迎加入[社区](https://github.com/openpero/community)。

[![License: MITNC-1.1](https://img.shields.io/badge/License-MITNC--1.1-red.svg)](LICENSE)

**许可：** [`MITNC-1.1`](LICENSE)（Source-Available，不是 OSI Open Source）。第三方组件保留各自许可证。

<p align="center">
  <a href="https://github.com/openpero/community">
    <img src="https://raw.githubusercontent.com/openpero/community/main/assets/wechat-group.jpg" width="240" alt="微信群：Pero - 瞎摸 AI4S">
  </a>
</p>
