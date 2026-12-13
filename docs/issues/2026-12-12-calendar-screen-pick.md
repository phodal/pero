---
kind: verification_report
status: resolved
date: 2026-12-12
---

# Calendar 月视图的选区扫描

macOS 日历的部分 AXButton 和 AXGroup 声明了 AXSubrole，读取时却返回 -25200。原先整个窗口因此被判为扫描不完整，无法选取日期。

AxScan 对上述两个角色的这一错误继续扫描子树。输入框读取失败仍阻止采集，安全输入框仍按敏感内容处理。角色回归表与原生 Appshot 测试通过。

实际 Calendar 月视图识别到 42 个日期格，原生浮窗选中一个 161 × 108 的日期格，未提交消息。没有验证真实事件详情或历史查询。
