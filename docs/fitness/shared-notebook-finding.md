# 从移动工作台保存带来源的 Finding

[#255](https://github.com/phodal/pero/issues/255) M2、M4。平台部署者为项目指定已有的 Notebook 条目，研究者从 Run 已发布的文件打开 Source details → Add Finding。保存前可查看目标标题、修订号和最新 Finding。Notebook 的 Python owner 在一个 SQLite 修订内加入来源块、Finding 及两个块的关系。部署说明见[服务端手册](../../server/README.md)。

## 手机浏览器验收

2026-12-02，NSH v0.7.2 的 Web 安装产物，390 × 844 Chrome，生产 Go 服务、独立 PostgreSQL 和带 token 的真实 Python Notebook 服务。数据库从此前执行的 PyBaMM c20-t308 研究上下文恢复。项目 battery-handoff 绑定 Notebook 条目 `4d91cf7fb18f4bbd8a84e54f9504c6c7`。

1. 在 Runs 打开 `run_4b4b18c2e6bb03f86b2cc5baabb10e54`，预览 `pybamm-result/files/result.jsonl`，进入 Add Finding。浏览器断开网络后填写论断和限制，再结束整个 Chrome 进程。检查设备存储，草稿含两段文字，项目凭据和 App token 均未落入其中。
2. 以另一名有权访问同一项目的成员重新登录，从 Project apps → Notebook 进入，看到空草稿。结束进程，再以原身份登录，同时恢复原论断、限制和来源。
3. 通过 Notebook 的编辑 API 写入相同条目的独立修订。移动端尝试保存时，owner 拒绝旧修订，保留所填文字。选择 Use revision 2 后方可再次提交。
4. 代理在 owner 提交成功后将首次成功回执替换为 HTTP 502。结束进程并重新登录。恢复页面显示未确认状态。手动选择 Retry saved request 后才发出请求。两次请求正文逐字节一致，回执完全相同。
5. 从 Python owner 重新读取修订 3，发现一条新增 Finding，块 ID 为 `finding-8fbdf9e6f068114e605812d9357b15c6`，其中 evidenceIds 指向 `evidence-abe8c7f251521ee057832cffa7461b8b`。来源固定在原 Run 的第 1 代文件，共 3933 字节，SHA-256 为 `b2e2b34021327681da9dec7f40b1bcc3cc33564b185685cb17e9d5c1de8740b7`。再次重启可见最新论断，并可开始下一条草稿。
6. 第二名项目成员可以读回最新论断。持有其他项目凭据的参与者提交原请求得到 403。修改文件 SHA、预期条目或已完成请求中的论断均得到 409，Notebook 修订维持为 3。

## iPad 安装包验收

同日以相同 Go 原点和 Notebook 条目，在 iPad Pro 11 英寸（M5）iOS 27.0 模拟器安装 NSH UIKit 包，使用另一名获准成员的凭据。依次从最近 Run 打开原件、展开 Reader actions → Source details → Add Finding，在两个原生输入框填写论断和限制，然后点击 Save Finding。

Python owner 读回修订 4，新增块 `finding-f1b04eebb8aaa8f305398179b26eb263` 和 `evidence-f3059cc0cf0ca022e15c1991456c278d` 相互关联，文件引用与手机浏览器观察一致。终止 App 进程、重启并重新认证，项目的 Notebook 入口可见修订 4 和最新论断。随后从原件另起一条草稿、填写并再次终止进程，从项目 Notebook 恢复了文字和来源。显式确认 Discard 后草稿消失，owner 保持修订 4。

模拟器安装包采用 NSH 预编译 UIKit runner，未在物理设备测试。离线编辑和回执丢失在 Chrome 实测。整个科研流程从原始论文导入到新计算的验收另行记录。

## 复验

为具备已发布文件的项目配置现有 Notebook owner 与固定条目，以两个有权限的成员和一个其他项目成员重复上述流程。独立编辑可通过 Notebook 编辑器或其 POST /api/entries/{id} 写入同一个条目。回执丢失测试需保留上游已成功的响应供比对。最后从 Notebook 重新读取条目文档，检查 Finding 的 evidenceIds、原始来源 URL、文件摘要和修订号。
