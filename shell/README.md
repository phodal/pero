# Pero Research Workspace

Native Shell 工作台支持离线导入和阅读本地 PDF。连接已有 Go 控制面后，可以打开获准项目、Paper 的固定 PDF 修订，以及 Worker Run 和它发布的产物。参见 [#255](https://github.com/phodal/pero/issues/255) 和 [架构决策](../docs/adr/0048-native-shell-research-workspace.md)。

## 开发

安装 [Native Shell v0.7.2](https://github.com/longbridge/nsh/releases/tag/v0.7.2)，再从仓库根目录运行：

```sh
npm ci
npm ci --prefix apps/scientific-viewer
node shell/prepare.mjs
nsh check shell
nsh run shell --target macos
```

`prepare.mjs` 使用 Scientific Viewer 的 PDF.js 和 SVG 数值图表生成隔离阅读器，并将共享 SVG 图标写入 NSH 的本地资源目录。更新阅读器、图表或图标后，重新运行此命令。GPUI 开发宿主使用 `nsh run shell --target gpui`。iPad 模拟器使用 `nsh run shell --target ios --device <UDID>`，或通过 `nsh package shell --target ios-simulator -o <output>` 构建可安装的模拟器 App。

## 在 Pero Desktop 中打开

在启用 `native-shell` 的 macOS 版 Pero 打开「论文」，从论文库顶部的「…」菜单选择「打开研究工作台」。正式打包运行
`npm run package:macos-native`，生成 `target/native-package/Pero-macos-arm64.dmg`。
该入口固定 Native Shell v0.7.2、校验下载并将工作台编译进桌面二进制。
从 DMG 将 Pero 和 Pero Computer Use 一起复制到 Applications。公开分发需要单独完成 Developer ID 签名和公证。
在准备好 [Pero Native 开发依赖](../desktop/README.md) 后，运行：

```sh
node shell/prepare.mjs
nsh build shell --release -o shell/.nsh/out
node scripts/cargo.mjs +nightly-2026-10-28 build --locked -p pero-ui --features native-shell --bin pero-native
target/debug/pero-native
```

可选的 `native-shell` Cargo feature 将 JS 源码和声明的 capabilities 编译进桌面程序。
`AppView` 在当前窗口运行该工作台。关闭后回到原来的桌面会话。再次打开时可直接访问本地 Papers，进入共享工作区时重新连接。

## iPhone、iPad 与 App Store

iPhone 和紧凑的 iPad 窗口通过顶部项目菜单切换项目，通过底部系统标签栏切换
Overview、Paper 和 Runs。宽 iPad 窗口在侧栏提供这两组导航。Overview 列出
Paper Agent、Scientific Viewer 和 Notebook，以及该项目的 Web sources、Campaigns、
Deliveries、Contributions 和 GitHub 仓库状态。Paper 或 Viewer 产物打开后正文占用
阅读区，翻页控件在底部；宽窗与打开表单或 Run 详情并排。Paper ID、Run ID 和
SHA-256 可从「Source details」或「Run details」查看。PDF 的可访问文本取决于
原文件是否带文字。

用与 `nsh.json` 中 Bundle ID 匹配的 App Store 发行描述文件构建：

```sh
node shell/prepare.mjs
mkdir -p target/ios
rsvg-convert --width 1024 --height 1024 --output target/ios/Pero.png resources/app-icon.svg
nsh package shell --target ios --icon target/ios/Pero.png \
  --sign "$PERO_IOS_DISTRIBUTION_IDENTITY" --profile "$PERO_IOS_APP_STORE_PROFILE" \
  -o target/ios
```

省略 `--sign` 和 `--profile` 可生成供检查的未签名设备包。提审前：

- 以 Apple 当期要求核对包内可执行文件的 SDK（`xcrun vtool -show-build`）和
  `PrivacyInfo.xcprivacy`。用签名包实测 iPhone、iPad，并在 App Store Connect 验证 IPA。
- 在 App Store Connect 填写公开的隐私政策 URL、支持 URL、隐私披露、年龄分级和出口合规。
  [隐私政策](../docs/privacy/research-workspace.md) 的应用内链接使用默认分支，发布该页面后
  验证未登录也能打开。隐私披露应涵盖实际服务部署及其数据留存。
- 在 App Review Notes 提供可用的 HTTPS 服务地址、受限测试令牌、Paper ID 和修订
  SHA-256，并安排测试项目、可执行的示例 Run 和可读产物。审核全程保持服务和测试令牌可用。

参见 [Apple 审核指南](https://developer.apple.com/app-store/review/guidelines/) 和
[Apple 提交要求](https://developer.apple.com/news/upcoming-requirements/)。

## 本地 Papers

打开工作台直接进入本地书库。点「Import PDF」，在系统文件选择器选择不超过
32 MiB 的 PDF。iPhone 和 iPad 可以选「我的 iPhone／iPad」或 Files 提供的
iCloud Drive 等位置。云端文件需要先下载。导入后，工作台保留本地副本，
可以退出后离线重开。来源详情中可以查看原文 SHA-256。

## 共享工作区

1. 点「Shared workspace」。在已经运行的 Pero 控制面上准备一个获准访问共享项目的 client token，并为提交执行登记项目 Worker。输入服务 origin 和该令牌，选择共享项目。桌面开发可用 `http://127.0.0.1:<port>`，设备连接使用设备信任的 HTTPS。
2. 在手机的 Overview 打开右上角「…」可以选择项目应用；宽屏的 Apps 列出相同入口。点 Paper Agent 打开 Paper；点 Scientific Viewer 打开 Runs 中已发布产物；Notebook 行尾是 Desktop，详情说明控制面没有修订 HTTP。
3. Overview 接着列出该项目 GET 得到的 Web sources、Campaigns、Coding deliveries、Contributions，以及 `github/status` 里属于该项目的仓库。行上是名称；ID、SHA-256 和证据正文在详情。Campaign 路由未注册时列表为空。不提供 Web source 保存、Campaign 写入、Delivery PUT 证据或 Contribution claim/PR。
4. 在共享项目进入 Paper，点 Add PDF to project，从文件选择器选取一份 PDF。工作台把所选文件加入当前项目，并打开 Paper owner 返回的固定修订。Source details 显示 Paper ID 和 SHA-256。另一位有项目权限的研究者可以点 Open by revision，输入这两项，打开同一原文。宽窗保留操作栏与正文分栏。离线 Papers 的导入仍保存在本机。
5. 在 Overview 或 Runs 中点已有任务打开详情，或点 New run 选 Worker 新建一条任务并派发。列表含尚无 Run 的任务；行上是名称，状态在行尾。已有任务用 Dispatch this task：先 claim，再 `POST /tasks/{id}/dispatch`。详情里 Cancel run 是 `POST /tasks/{id}/cancel`（回执为 Run），Release claim 是 `POST /tasks/{id}/release`（回执为 Task）；动作在 More 菜单或行尾，失败可见。有 Run 时详情显示提示、验收条件、workspace、agent、状态、observe outcome（含 gap）、事件快照和协议 Artifact 产物；清单缺失项会标明。Task ID、Run ID 与 SHA-256 在 Run details。产物文件行只显示名称。Scientific Viewer 能在设备上预览的格式（PDF、表格、文本、代码、Markdown、JSON、HTML 沙箱、图片、只读 `.ipynb`）在 NSH WebView 打开；Mol*、RDKit、网格和序列标 Desktop。窄窗产物占阅读区，宽窗与详情并排。
6. 若派发回执丢失，在同一草稿上重试会沿用请求 ID。已有任务的派发键是 `Idempotency-Key`；新建走 `runs/dispatch` 的 requestId。Cancel 与 release 同样带上该键。若已经关闭连接或应用，先从项目重开已有任务核对提交结果。

在 Overview 的 Needs approval 点一条 Run 可以审阅已配对 Worker 的实际命令、工作目录和沙箱。Allow once 与 Deny 只对当前请求生效。连接中断时可用 Check decision 读取回执。开启项目菜单中的 Approval notifications 后，工作台在前台检查当前项目的待办。通知正文仅提示有待审命令；点通知会打开对应 Run。

## 发布 Web 构建

```sh
node shell/prepare.mjs
nsh package shell --target web -o <output>
```

将生成目录与 Go 控制面的 `/api/client/v1/*` 路由挂在同一 HTTPS origin。预览需要 WebAssembly 和 NSH 使用的沙箱 iframe。若入口统一设置 CSP，允许 NSH 的 WebAssembly 和阅读器自身脚本。Go 控制面当前使用同源 API，无需为独立站点开放 CORS。

例如在已有 HTTPS 反向代理中，使用以下 Caddy 路由。将 `root` 指向生成的站点目录。

```caddyfile
handle /api/client/v1/* {
    reverse_proxy 127.0.0.1:8787
}
handle {
    root * "/path/to/Pero Research Workspace"
    file_server
}
```

运行证据见 [Native Shell 验证记录](../docs/fitness/native-shell.md)。
