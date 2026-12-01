# 共享项目 Paper 原文批注

2026-12-02。两位获准访问 `battery-handoff` 的项目成员从不同 Chromium 进程重开了同一条高亮和笔记。使用生产 Go 控制面和 PostgreSQL、Paper Agent Python 后端、PDFium 以及 NSH Web 包的 PDF.js 阅读器。首位成员的窗口宽度为 834 px，第二位为 390 px。验收脚本通过浏览器选择原始文件，在页面文本上设置 DOM 选区。此记录覆盖桌面 Chromium 的触屏视口，物理平板及手机须独立验收。

## 复现

1. 在 Paper → Add PDF to project 选择 Chen 等人 2020 年发表的 23 页原文，核对返回的修订与原始文件的 SHA-256。[论文 DOI](https://doi.org/10.1149/1945-7111/ab9050)
2. 翻至第 2 页，在 Highlights 中选中 “The thermodynamic open circuit voltages”，输入笔记 “Compare the full-cell model with the C-rate experiment.” 并按 Save highlight。Paper Agent 读取原文，校验字符区间、页码和文件摘要，生成高亮矩形并保存批注。
3. 关闭第一个浏览器进程。另一位项目成员打开 Paper → Open by revision，输入相同 Paper ID 和修订。在第 1 页通过 Reader actions → Highlights 选择已保存的这条笔记。阅读器跳至第 2 页并在原始 PDF 上标出原段落。
4. 比对两次读取的完整 Paper Agent 批注。ID、来源、笔记和矩形一致。归一化矩形为 `x=0.143771, y=0.271305, width=0.236719, height=0.009191`。同一画布位置的 RGBA 值从 `(255,255,255,255)` 变为 `(251,230,177,255)`。

| 原始记录 | 值 |
| --- | --- |
| 项目 Paper ID | `rev_7088325484f39ee1535f2a0a19c3c0ee` |
| 原始 PDF / 修订 SHA-256 | `4e6f5271cc7e43bfc027133741358e08d0ef177bd7543a4c8b3127c80100bb9f` |
| Paper Agent 文档 ID | `e40901fff8d1c56efd46a59b52c82c0d8a7af69f6652a313f87370dbab950e84` |
| 第 2 页批注 ID | `3d7dd5d6efea14d9b0c84f4734420c4585e09ee6f378707a7bf7cbde19294e7b` |

项目外成员对同一批注入口收到 HTTP 403。项目内成员提供陈旧修订收到 409，提交超出页文字长度的字符区间收到 400。重新启动后端可从原数据目录重开已保存的批注。

## 项目部署

为每个启用共享批注的项目运行一个长期存在的 Paper Agent 后端。启动现有 `apps/paper-agent/backend/server.py` 时，设置 `PERO_APP_DATA` 为该项目的持久目录、`PERO_APP_TOKEN` 为后端凭据、`PERO_PAPER_SHARED_PROJECT` 为固定的项目 ID，并安装 Paper Agent 的 PDFium 依赖。该目录首次绑定后只接受同一项目。后端启动时在标准输出报告实际回环端口。

在 Go 控制面设置 `PERO_SHARED_PAPER_OWNERS` 指向操作方管理的 JSON 文件。将其中的 `origin` 配置为部署的后端地址，`token_file` 指向存放同一后端凭据的绝对路径。示例中的端口应换成实际监听端口。后端重启后若端口有变，更新绑定后重新启动控制面，或使用固定的 HTTPS 内部端点。

```json
{
  "battery-handoff": {
    "origin": "http://127.0.0.1:64044",
    "token_file": "/run/secrets/battery-paper-agent"
  }
}
```

Shell 使用项目 client 的既有授权读取指定修订。Go 在该项目的 Paper Agent 尚无原文时，将已经授权且摘要一致的字节转交其既有 PDF 导入端点。Paper Agent 管理原文锚点与笔记，重新打开同一项目时继续使用同一数据目录。此入口支持原文可选文字和附带的笔记。可导入大小上限为 16 MiB，页数为 1–500 页。扫描页通过原文阅读器查看。
