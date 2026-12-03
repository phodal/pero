# Pero Research Workspace

Native Shell 工作台支持离线导入和阅读本地 PDF。连接已有 Go 控制面后，可以打开获准项目、Paper 的固定 PDF 修订，以及 Worker Run 和它发布的产物。参见 [#255](https://github.com/phodal/pero/issues/255) 和 [架构决策](../../docs/adr/0048-native-shell-research-workspace.md)。

界面跟随系统的语言偏好，支持英文和简体中文，其他语言回退到英文。文案位于 `clients/native-shell/locales/`。项目名称、任务内容、文件名及论文原文按来源显示。

## 开发

安装 [Native Shell v0.7.2](https://github.com/longbridge/nsh/releases/tag/v0.7.2)，再从仓库根目录运行：

```sh
npm ci
npm ci --prefix apps/scientific-viewer
node clients/native-shell/prepare.mjs
nsh check clients/native-shell
nsh run clients/native-shell --target macos
```

`prepare.mjs` 使用 Scientific Viewer 的 PDF.js 和 SVG 数值图表生成隔离阅读器，并将共享 SVG 图标写入 NSH 的本地资源目录。更新阅读器、图表或图标后，重新运行此命令。GPUI 开发宿主使用 `nsh run clients/native-shell --target gpui`。iPad 模拟器使用 `nsh run clients/native-shell --target ios --device <UDID>`，或通过 `nsh package clients/native-shell --target ios-simulator -o <output>` 构建可安装的模拟器 App。

## 在 Pero Desktop 中打开

在启用 `native-shell` 的 macOS 版 Pero 打开「论文」，从论文库顶部的「…」菜单选择「打开研究工作台」。正式打包运行
`npm run package:macos-native`，生成 `target/native-package/Pero-macos-arm64.dmg`。
该入口固定 Native Shell v0.7.2、校验下载并将工作台编译进桌面二进制。
从 DMG 将 Pero 和 Pero Computer Use 一起复制到 Applications。公开分发需要单独完成 Developer ID 签名和公证。
在准备好 [Pero Native 开发依赖](../electron/README.md) 后，运行：

```sh
node clients/native-shell/prepare.mjs
nsh build clients/native-shell --release -o clients/native-shell/.nsh/out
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
node clients/native-shell/prepare.mjs
mkdir -p target/ios
rsvg-convert --width 1024 --height 1024 --output target/ios/Pero.png resources/brand/app-icon.svg
nsh package clients/native-shell --target ios --icon target/ios/Pero.png \
  --sign "$PERO_IOS_DISTRIBUTION_IDENTITY" --profile "$PERO_IOS_APP_STORE_PROFILE" \
  -o target/ios
```

省略 `--sign` 和 `--profile` 可生成供检查的未签名设备包。提审前：

- 以 Apple 当期要求核对包内可执行文件的 SDK（`xcrun vtool -show-build`）和
  `PrivacyInfo.xcprivacy`。用签名包实测 iPhone、iPad，并在 App Store Connect 验证 IPA。
- 在 App Store Connect 填写公开的隐私政策 URL、支持 URL、隐私披露、年龄分级和出口合规。
  [隐私政策](../../docs/privacy/research-workspace.md) 的应用内链接使用默认分支，发布该页面后
  验证未登录也能打开。隐私披露应涵盖实际服务部署及其数据留存。
- 在 App Review Notes 提供可用的 HTTPS 服务地址、受限测试令牌、Paper ID 和修订
  SHA-256，并安排测试项目、可执行的示例 Run 和可读产物。审核全程保持服务和测试令牌可用。

参见 [Apple 审核指南](https://developer.apple.com/app-store/review/guidelines/) 和
[Apple 提交要求](https://developer.apple.com/news/upcoming-requirements/)。

## 原生发行验收清单

2026-12-02 对照 [#255 第 6、7 节](https://github.com/phodal/pero/issues/255)，核对独立模拟器构建及 [NSH 0.7.2（`0c29b5e`）](https://github.com/longbridge/nsh/tree/v0.7.2)。浏览器工作台交付与公开商店发行各自保留验收记录。

| 项目 | 已接入及可复核的证据 | 开放门槛 |
| --- | --- | --- |
| 登录、凭据与设备撤销 | 本次包手工输入项目 client token，连接期间保存在内存，重启需重新连接。桌面已有 GitHub 浏览器登录和一次性 verifier 交换。NSH Rust 提供 iOS 系统认证会话与 Android Custom Tab。TSX 的普通 `Storage` 在原生端写入应用数据文件。 | 手机需完成已注册的回调、PKCE、凭据安全保存及清除，验证丢失设备撤销后的服务端拒绝和其他设备仍可连接。生产验证需部署的身份提供方与允许的回调地址。[NSH 认证会话](https://github.com/longbridge/nsh/blob/v0.7.2/website/docs/rust.md#signing-in-on-the-web) |
| 审批提醒 | 已配对 owner 可启用前台审批提醒，工作台每 15 秒检查当前项目；现有测试触发浏览器本地通知点击回调。 | 后台及冷启动推送需注册可撤销的设备 token、从服务端投递、点击后重新授权并打开原 Run。可选 `nsh-extra/push` 提供 iOS 注册、后台事件与点击；iOS 需支持 push 的 profile。Android 需链接所选推送服务的 SDK 绑定。[提醒记录](../../docs/fitness/native-shell.md#手机项目审批提醒) · [上游 Push](https://github.com/longbridge/nsh/blob/v0.7.2/website/docs/nshm.md#push) |
| 系统分享与深链接 | 固定 Paper 版本、Run generation 可从详情使用系统分享面板发送 `pero-research:` 链接。接收方确认当前服务与项目后联网读取原对象。文件选择器另可从设备导入 PDF。 | 外部 App 分享 PDF 到 Pero 是独立入口。Android 可声明 PDF MIME 类型，iOS 可注册 PDF 文档类型或打包 Share Extension。部署 HTTPS 通用链接需控制域名及对应的 Apple/Android 关联文件。[上游接收文件](https://github.com/longbridge/nsh/blob/v0.7.2/website/modules/nsh-desktop.md#opening-files) · [Apple 关联域名](https://developer.apple.com/documentation/xcode/supporting-associated-domains) · [Android App Links](https://developer.android.com/training/app-links/verify-android-applinks) |
| 真机与性能 | 现有记录分别标明 iPhone/iPad UIKit 模拟器、Android 模拟器 Chrome 及桌面浏览器覆盖。 | 单独在实体 iPad、iPhone、Android 上记录中文输入/软硬键盘、触控选文、安全区/旋转、长 PDF、WebGL/图表、资源回收和锁屏恢复，据实冻结性能预算。[工作台验收](../../docs/fitness/native-shell.md) |
| 上架与审核 | iOS 已检查未签名设备包的 SDK、图标及隐私清单。NSH 可打 Android APK 和 AAB，默认 APK 为调试签名。 | iOS 需匹配应用 ID 的证书、profile、商店记录与可访问的演示项目；Android 需发行渠道、上传密钥、面向商店的签名 AAB、开发者账号和 Console 验证。切到发布配置后复核 APK/AAB/IPA 的实物及审核结果。[Apple 提交](https://developer.apple.com/app-store/submitting/) · [Android 应用签名](https://developer.android.com/studio/publish/app-signing) |
| 商店政策与许可证 | 工作台打包受控的 Reader 与图表入口，WebView 的外部 host 列表为空。NSH 及 PDF.js 的许可为 Apache-2.0，图表内嵌 React/React DOM，图标准备脚本携带原 MIT 声明。 | 按最终产物清点 runner、前端、传递依赖、字体及图标，核对随包许可/NOTICE。审核动态加载、mini apps、后台用途与隐私披露。Apple 对应 2.5.2、2.5.4、4.7；Google Play 对应设备和网络滥用政策。发行时复查当期条款。[Apple 审核指南](https://developer.apple.com/app-store/review/guidelines/) · [Google Play 政策](https://support.google.com/googleplay/android-developer/answer/9888379) · [NSH 许可](https://github.com/longbridge/nsh/blob/v0.7.2/LICENSE-APACHE) · [图标来源](../web/public/icons/LICENSE.txt) |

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
node clients/native-shell/prepare.mjs
nsh package clients/native-shell --target web -o <output>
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

运行证据见 [Native Shell 验证记录](../../docs/fitness/native-shell.md)。
