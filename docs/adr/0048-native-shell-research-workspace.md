# 0048 Native Shell-first Research Workspace

日期 2026-11-30。面向 [#255](https://github.com/phodal/pero/issues/255) 首个跨设备工作台切片。依赖 [#256](https://github.com/phodal/pero/issues/256) 已合入的 [Paper 资源身份](0041-resource-identity.md) 和 [Research Run 派发](0047-browser-research-dispatch.md)。

## 架构

```mermaid
flowchart LR
  S["Native Shell · Project / Paper / Runs"]
  D["Pero Design Tokens"]
  V["Paper PDF.js · WebView / iframe"]
  SDK["App SDK · capabilities / resources / runs"]
  CP["Go · Project grants / Task / Run"]
  P["Paper owner · immutable revision"]
  W["Worker · execution / receipts / artifacts"]
  D --> S
  S --> SDK
  S -->|"校验后的 PDF 字节"| V
  SDK -->|"Scoped Client API"| CP
  N["Notebook App · Entry / Finding revisions"]
  PA["Paper Agent · PDF anchors / annotations"]
  CP --> N
  CP --> PA
  CP --> P
  CP <-->|"既有执行协议"| W
```

`clients/native-shell/` 使用同一套 NSH TSX 装配 Web、原生 macOS 与 iPadOS，宽窗给项目独立侧栏，窄窗使用横向项目入口。视图使用 NSH 基础输入和按钮，并消费由 `DESIGN.md` 生成的 Pero 明暗色板。现有 Rust/GPUI Desktop 和 Electron 继续承担本地工作台和 ACP 会话。

控制面按 project client 身份授权。Shell 在内存中保留令牌。现有 App SDK 校验 Paper owner、revision、provenance 和内容摘要，派发重复请求由控制面原有回执归并。Paper 阅读器只接收 PDF 字节，脚本随 App 构建，Web iframe 不获取控制面令牌或宿主接口。Remote Run 直接读取原 Task/Run 和 Artifact 投影。小型文本产物以纯文本呈现并比对清单摘要。

## 交付边界

本地书库是默认入口。系统文件选择器交付显式选中的 PDF，Native Shell 在应用数据目录
保留副本，使用 SHA-256 标识和验证原文。它和共享 Paper 使用同一阅读器。共享工作区
按文件名或固定修订打开 Paper，显式选择已登记 Worker 派发 Run。保存的 PDF 缓存按服务端、账号与项目隔离，在已登录会话中可离线打开，恢复联网后校验项目授权。

部署可以为项目绑定 Paper Agent 和一个 Notebook 条目。控制面在授权后将请求交给绑定的 App。Paper Agent 在原 PDF 中解析批注锚点，Notebook App 在一个修订内保存来自确切 Run 原件的 Evidence 和 Finding，修订冲突由用户审阅。App 凭据留在服务端。Worker 的待审批操作绑定当前 Run、租约和配对所有者。[共享批注](../fitness/shared-paper-highlights.md) · [Notebook 交接](../fitness/shared-notebook-finding.md)

首版以 Native Shell v0.7.2 为可复跑基线。Pero 和 NSH `AppView` 共用
`gpui-fast` 0.1.19。原有 Workbench 通过 GPUI Kit 0.11.0 继续使用同一个窗口。
macOS 启用 `native-shell` 的构建从论文库的「…」菜单创建内嵌 `AppView`，使用随二进制编译的源码和 NSH 能力清单。
用户在工作台中输入项目 client token。关闭视图会停止其运行，并释放连接和阅读状态。

[构建入口](../../clients/native-shell/README.md) · [运行证据](../fitness/native-shell.md)
