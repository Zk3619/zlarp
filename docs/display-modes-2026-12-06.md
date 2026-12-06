# 窗口、无边框与独占全屏（2026-12-06）

## 使用方式

- **F10 → 显示**中选择“窗口 / 无边框全屏 / 独占全屏”，即时应用，并保存启动选项。九种语言均补充了独占模式和说明。
- **Alt+Enter**在窗口与上次选择的全屏类型之间切换；首次默认无边框。快捷键不改写保存的启动选项。
- `LARP_DISPLAY_MODE=windowed|borderless|exclusive`可指定启动模式，`fullscreen`是`exclusive`的别名。显式环境变量优先于保存的菜单选项。
- 独占请求失败时尝试回退无边框，并记录 DXGI 原因。保存的独占启动偏好仍保留，下一次启动可以重试。当前菜单显示保存的选择，实际 DXGI 状态以日志中的 `display mode: applied` 的 `exclusive` 字段为准。
- `LARP_DISPLAY_REFRESH`尚未实现，本次纠正原文档中的错误说明。刷新率使用 Windows 桌面设置；本次不增加显示分辨率或刷新率切换。

## 实现与性能边界

此前 `fullscreen`、`exclusive`和`borderless`都只移除窗口边框。本次独占模式调用真实的 `IDXGISwapChain::SetFullscreenState`，并通过 `GetFullscreenState`核实结果。无边框继续使用现有 flip-discard 交换链。

窗口线程保存、恢复原始窗口位置和边框，只向渲染线程发布请求；渲染线程在帧边界进行 DXGI 状态切换。切换前等待已有呈现和帧生成工作结束，暂时清理 FG 状态，再调整交换链缓冲区。切换失败时尝试退出独占并重建无边框缓冲区；失败后不在每一帧重复申请独占。

焦点变化、最小化、显示器变化和 DXGI 模式变化状态会请求一次状态核对。独占失焦后释放显示器，重新聚焦后再申请独占。请求带版本，旧切换结果和失败回退不会覆盖更新的用户选择。现有鼠标隐藏、限位和失焦输入清理继续由窗口消息处理。

稳定运行时每帧增加一次请求版本读取，呈现标志增加一次独占状态读取；没有新增 GPU 绘制通道、逐帧显示器查询、GPU 等待或资源重建。独占模式禁止 `DXGI_PRESENT_ALLOW_TEARING`，此规则也用于原生 FG 的呈现线程；交换链创建时的 tearing 能力标志保持不变。渲染/输出尺寸、升频和 FG 配置保持原有选择。

这些约束避免了实现主动增加渲染负担，但不等于已经证明所有驱动下 FPS 完全相同。切换模式本身需要同步，可能短暂停顿。独占呈现、VRR、HDR、系统全屏优化和 FG 插件可能影响实际帧时间；无边框 flip model 本身也可能达到独占模式的性能。

## 自动验证

- `cargo test -p larp-gpu --release display_mode::tests -- --test-threads=1`：9 项通过，覆盖模式解析、切换前同步顺序、驱动实际状态、焦点恢复、系统自动退出、失败回退、Alt+Enter 类型记忆和请求竞争。
- 九份语言 JSON 可解析，完整消息键集合与英文一致，三个显示模式相关文案均非空。
- `cargo test -p larp-hle --release --lib`：126 项通过，5 项按原配置忽略；包括鼠标隐藏、焦点与输入回归、菜单文案检查。
- 逐一对照改动前的语言文件：每种语言仅修改无边框名称、增加独占名称和更新显示模式说明，保留此前其他翻译改动。
- `cargo build -p larp --release`：成功；产物 `target/release/larp.exe`（16,436,736 字节）。构建保留已有 `mfg_loaded` 未使用警告及链接器创建导入库提示。
- `git diff --check`针对本次涉及的已有文件通过；Git 提示三个文件未来可能按仓库配置转换为 CRLF，没有空白错误。

## 游戏内验收待办

未操作正在运行的游戏，未通过模拟单元测试声称完成真实 DXGI 或性能验收。替换构建应在退出游戏后进行。

- 固定场景、分辨率、画质和 FG 设置，比较窗口、无边框、独占三种模式的 FPS、帧时间和 1% low；各模式预热后取样。
- 用 DXGI 日志确认独占真实进入；循环切换模式、Alt+Enter、Alt+Tab、最小化与恢复，检查黑屏、窗口位置恢复和焦点抢占。
- 开关 FG、HDR 与 VRR 分别验证；在不支持独占的驱动/远程桌面环境确认回退，不应逐帧重复请求。
- 多显示器、混合 DPI 下验证窗口移动、显示器断开、地图开关、鼠标隐藏与限位；失焦后不得保留油门、刹车或鼠标按键输入。

## 依据

- [Microsoft：SetFullscreenState](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-setfullscreenstate)：独占失败情况、系统自动退出，以及 flip-model 切换后的 ResizeBuffers 要求。
- [Microsoft：DXGI_PRESENT](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/dxgi-present)：独占全屏不能使用 ALLOW_TEARING 呈现标志。
- [Microsoft：flip model 性能](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/for-best-performance--use-dxgi-flip-model)：无边框 flip model 的 Independent Flip 性能与切换优势。
- [NVIDIA Streamline：DLSS Frame Generation](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_G.md)：模式/资源调整时的同步及 FG 生命周期要求。
