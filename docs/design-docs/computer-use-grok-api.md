---
kind: analysis
date: 2026-12-12
---

# Grok Bot 1.11.1 与 Pero 的屏幕提问接口

产品验收从外部应用开始。用户移动鼠标确认目标，点击后在目标旁打字，点击箭头或按回车，收到原地回答，也可以打开对应会话。编号截图是另一种能力，供模型把画面里的位置与可操作的控件对应起来。两条路径不能互相代替验收。

## 证据与范围

来自本机安装包的静态分析。版本来自 Info.plist。下面列出文件和 SHA-256，方便区分版本。

- Helpers/Grok Bot Computer Use.app/Contents/MacOS/CUGrokBotService  内嵌的 tools、instructions、refusals。摘要为 `4df400af2c05b7681aee56fbc8e51e584342d46f1f9d73dca5529f1538175b3d`。
- Resources/app.asar 中的 dist/electron-main/main-app.cjs，摘要为 `9a4f100d91fbc5ef6716258e1c6a917cc09f434a4ec2ac488b3391ed7bc5c42d`。下列符号只对应这一构建。另见 [浮窗、光标及采图调用图](computer-use-screen-selection.md)。
- 没有连接 Grok 账号、调用私有服务或运行其操控工具。内嵌清单说明此构建声明的行为，无法确认当前账号实际启用哪些工具、线上请求体、推理过程或实测延迟。

## 1. 用户手动选取

主进程的 KAt 把三个方法包装成四个入口。cy 将输入放到 arguments 中，调用端提取 payload。窗口和元素分别解析。点查询可以在没有具体元素时保留窗口信息。

| 调用 | 输入与结果 | Pero 当前对应位置 |
|---|---|---|
| elementAt → inspect/element-at-point | x、y、detail、blockedPids、blockedBundleIds。Qye 区分 ok、none、blocked、needs_accessibility。 | [ScreenSelection::candidate](../../crates/pero-ui/src/native_screen_picker.rs) 只读取启动时的一帧，按命中范围和像素边界选取。 |
| partsAt → inspect/element-in-area | area 和同样的排除列表，detail=false。t_e 解析 element.parts 矩形序列。 | 本地框选可以收集完整落在框内的标签，没有返回子区列表。 |
| areaAt → inspect/element-in-area | detail=true。e_e 返回可空的目标和 hiddenWindowIds，或权限状态。 | 同一张已通过检查的整窗快照裁剪为 PNG。没有跨窗口遮挡清单。 |
| raiseWindow → inspect/raise-window | pid、windowId。桥接端接受 ok 和 unavailable，后者不能作为提窗成功的证据。 | Composer 隐藏 Pero，等 macOS 恢复先前应用。目标变化时由 Helper 拒绝采集。 |

jAt 读取进程 ID、应用名、bundle ID，以及窗口 ID、范围、标题、页面标题、URL 和选中文本。FJn 读取可选的元素范围、角色及说明、标签、值、链接、文本、带深度的局部树。Jye 要求有限坐标和正宽高。窗口信息比输入条的标签更丰富。Pero 当前裁剪图文的来源是屏幕选取 UUID 和窗口标题，点击并不会授予 Agent 新的应用访问权。

悬停使用轻量查询，点击使用详细查询。33 ms 是轮询基准。检查方法可以取消，调用参数有 2 秒超时、关闭后一次重试和 8 秒预算。不能把这些参数当成帧率或用户实际等待时长。采图、像素边界匹配和位置更新由主进程另行协调。鼠标层不接收点击，交互层接收指针，输入窗单独处理键盘。Pero 将三者放在一个 GPUI 窗口中，标签和输入条需要阻止点击落到下面的选取层。

## 2. Agent 的 16 个工具

以下为 Helper 内嵌清单。表内 Grok 名称统一省略 computer_ 前缀。Pero 的 [ComputerRequest](../../protocol/computer-runtime.tsp) 以 operation 区分请求，输入动作由 act.action.input 表达。

| Grok 方法 | 关键参数及语义 | Pero 对应能力与差异 |
|---|---|---|
| apps | 前台优先，普通 macOS 应用，返回 pid 和 target_id | targets 返回已授权窗口，继续保留授权过滤。 |
| resolve_app | pid、bundle_id、app_path、app_name 四选一，可启动 | open 使用声明的选择器。macOS 以授权 bundle ID 为主。 |
| check_permissions | 被动检查辅助功能和录屏 | status 与 capture_status。权限不足和扫描失败需要不同操作提示。 |
| screenshot | 可选 target，画布 1280 × 800。可重用仍有效的 snapshot_id。 | screenshot 还支持 annotated 和 recognize_text。Grok 该清单没有 annotated 参数，annotations.readOnlyHint 只是工具元数据。 |
| app_state | target、element_id、snapshot_id、child_offset。纯文本树，按同一快照展开、分页。 | observe 配合 want_image=false、root 和 child_offset。还有整窗增量及独立 read_ocr。 |
| click | x、y、button、count 1–3 | act 的元素或坐标锚点。 |
| move | x、y | move 和 hover。 |
| drag | from、to、button | drag。 |
| scroll | x、y、四向 direction、amount 1–20 | scroll，比较时须区分单位。 |
| type | text 至多 4000 字符，可指定元素及快照。无元素时依赖已选择或聚焦的输入框。 | type_text、paste 或语义设值。与用户在浮窗里打字无关。 |
| key | key 至多 100 字符 | press_key。 |
| set_value | target、element_id、snapshot_id、value | set_value。检查可写状态。 |
| app_action | target、element_id、snapshot_id、action | perform_action 使用已声明的语义动作。 |
| wait | ms 为 0–30000，默认 1000，不捕图 | 验收等待可观察的窗口、消息或回执变化。 |
| start_control | 接管显示器前的显式升级 | Pero 的前台授权和停止机制有自己的范围，不能由选区自动启动。 |
| release_control | 结束显示器接管 | stop 结束会话控制并使句柄失效，语义不完全相同。 |

应用目标由 scope=app、pid 和 target_id 标识。图像坐标依赖 coordinate_token，换图、移动或缩放窗口后需要重新确认。语义动作使用 snapshot_id 和元素编号。Grok 的说明允许树未变时继续使用快照。Pero 还维护请求回执和动作后的重新观察约束，不宜只凭画面相似就复用动作。多个写操作提供至多 120 字符的 step 供用户查看。清单要求单机串行操作。

## 3. 错误表达与改进顺序

Grok 的失败结构包含 code、message 和 escalation，后者包含 recommended 和 reason。16 个默认分类如下。

| 建议 | 错误码 |
|---|---|
| retry | capture_failed、invalid_arguments、input_failed、timeout |
| use_different_tool | screenshot_required、unknown_tool、outcome_unknown、session_required |
| ask_user | secure_desktop、input_desktop_unavailable、target_elevated、unsupported_request、sidecar_unavailable、session_busy、permission_required |
| stop | user_aborted |

1. **先让输入可靠**。分别验证点击、输入法组字、回车、箭头、Esc 和打开原会话。检查输入条接收点击、源应用没有动作、草稿保留、ACP 只收到一次请求。保留独立的图片编号测试。
2. **区分扫描不完整和权限不足**。Notes 主窗口在大表格触发数量与时限上限，独立笔记窗口可以采集。提醒事项的 AXUnknown 声明有子项，但 AXChildren 读取失败。为 incomplete_scan 增加原因和建议，先提示单独打开内容。研究分页检查或分批读取，不能仅扫描可见行就宣称全窗安全。
3. **分离实时悬停与确认采集**。前者只返回应用、窗口、控件几何和状态，丢弃过期结果。后者重验窗口身份、位置、权限及敏感输入，采集冻结的局部图文。保留现在的冻结模式作为明确选项。录屏许可缺失时提供可预览的纯文本选取。
4. **在会话和浮窗同时给出恢复操作**。把拒绝原因映射为重新选择、打开设置、查看回执或停止。对 outcome_unknown 优先查询 receipt，不能自动重放写动作。对已取消的提问不能再次提交。
5. **增强来源展示**。保留来源应用、标题和可核对的选区缩略图，允许发送前删除某一项。URL、整棵 AX 树和未选文字不应自动随裁剪图片提交。

## 4. 本地验收范围

- Calendar 月视图实测编号绘制，42 个日期格。Calculator 的普通和编号截图均可用，观察返回 34 个投影节点。Notes 独立窗口返回 29 个投影节点并在 JPEG 中检测到新增蓝色标记。没有写入 Notes 内容。
- Notes 主窗口与 Reminders 的普通和编号截图都返回 incomplete_scan。失败发生在图像标注之前，未返回图片。不能以独立窗口的结果代表整个应用。
- [原生 MCP 回归](../../tests/e2e/computer-annotation.mjs) 对受控窗口解码 JPEG，并按同一快照的元素编号执行操作，实际计数从 0 到 1。真实个人应用的验收不执行这种写操作。
- [选取回归](../../tests/e2e/native-appshot.mjs) 使用本地 ACP 测试进程。模型质量、线上流式响应、多显示器、真实键盘和输入法仍需单独验收。
