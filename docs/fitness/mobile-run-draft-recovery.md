# 移动工作台的 Run 草稿恢复

[#255](https://github.com/phodal/pero/issues/255) M4 的新建 Run 草稿切片。功能提交为 `10d10ee5`。

## 用户路径

在已连接项目的 Runs 中选择 New run。机器、工作区、Agent、标题、提示和验收条件随编辑保存在本设备。重新连接同一服务并通过同一 client 身份打开该项目后，可以通过 Resume draft 继续。机器列表重新从控制面读取；已停用的机器需要重新选择。项目或身份不匹配时看不到该草稿。丢失连接后，可以在已打开的表单中继续编辑。关闭客户端后，重新认证才能恢复共享项目。

点击 Dispatch run 后，工作台先保存请求正文及其 request ID，再发送请求。未收到有效回执时，Check dispatch 展示冻结的字段，用户选择 Retry dispatch 后才重发。收到回执后打开原 Run，移除设备记录。Forget local request 可以清除本地恢复信息。Run 的取消仍由原有取消操作处理。

## 真实浏览器和控制面

在 macOS 本机运行生产 Go 控制面、独立 PostgreSQL 与 NSH Web 包，通过 390 × 844 CSS 像素的持久 Chromium profile 操作真实工作台。为两个同显示名、不同 `/me.id` 的项目客户端授权两个测试项目，按真实 API 登记 Worker。测试了关闭整个浏览器进程、复用原 profile、显式重新认证。客户端 ID 由服务端分配。NSH 存储 key 使用服务 origin、client ID 和 project。值仅包含六个表单字段和可为空的请求 ID。浏览器实际落盘的 key/value 中均未出现两个 client token 和 operator token。

先编辑草稿并退出，重开后分别核对另一身份、另一项目的空草稿及原项目的字段。然后让反向代理把 Go 控制面已成功提交的首份回执替换为 HTTP 502，关闭浏览器，停用原 Worker，重开后查验 Check dispatch。恢复期间未观察到自动派发。

用户点击 Retry dispatch 后，两份原始 POST 正文的 SHA-256 均为 `71b3d5625a2d5adda2b3ff9c1e1e25c91b6975f24a260f2041967a61b9bd3d02`。生产 API 返回相同的 Task `task_5d77e455c24dcbea27f50f521329ded4`、Run `run_168688c341aa71186a7c1576f37c04af` 和 generation 1，请求 ID 为 `d7158469-dccd-45f8-b352-a7958ebfd82c`。项目的服务端任务计数只增加一项。已恢复的旧回执可在 Worker 停用后查询，执行与新派发仍由 Go 控制面的授权和既有收据规则决定。

## iPhone UIKit 模拟器

从同一提交打包 UIKit 版本，在 iPhone 17 模拟器实际终止并重启 App，重新连接旧身份，通过 View all runs 重开。标题、提示、验收条件、工作区、Agent 和原机器完整恢复。首次派发在控制面提交后由代理返回 502。再次终止并启动、重新认证并进入 Check dispatch，未产生自动重试。停用原 Worker 后，点击 Retry dispatch 取回原 Run `run_165dc199c00eef47c5937b117188e4d7` 与 Task `task_47fe0aadf46026c673dee4d6ccb79e49`。两次请求原始字节的 SHA-256 都是 `bcf240b42fc1e9cd2e46be97c0d5849e845ca3a0a26d78c6295eb4373d373d8b`，同名任务只有一项。下次启动恢复为 New run 入口。跨身份隔离在 Web 单独验证。两端均未注入系统拒写。

## 复验

从仓库根目录准备 [工作台](../../clients/native-shell/README.md)，运行：

```sh
nsh check clients/native-shell
node --test clients/native-shell/app-host.test.ts clients/native-shell/run-draft.test.ts clients/native-shell/viewer.test.ts
nsh package clients/native-shell --target web -o ./target/run-draft-web
```

按[控制面测试部署](protocol-ready.md)建立临时数据库、HTTPS 或回环服务地址以及已登记机器。按上述用户路径使用同一浏览器 profile 和两个获准项目。回执测试的代理应在上游 `POST /api/client/v1/projects/{project}/runs/dispatch` 成功后只替换首次响应，保留请求和上游回执供比对。测试结束后从 Runs 打开已确认任务。用相同凭据请求任务列表，核对任务/Run 身份和计数。

NSH v0.7.2 的 Web 存储使用带 App 前缀的 localStorage，iOS 宿主使用 App 数据目录中的 FileStorage。该记录覆盖草稿和派发回执；物理设备断电、清除网站数据后的恢复、科研计算、设备间同步和离线 Notebook 修订另行验收。
