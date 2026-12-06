# 首批 PR 整合与鼠标失焦修复（2026-12-06）

本轮先完成用户要求的鼠标保持与失焦释放，再依据 182 个开放 PR 的评估快照，将 12 个较小、可独立验证的 PR 功能移植进 zlarp 当前工作区。前轮已完成的 9 个输入运行时 PR 和 #740 文档适配见[输入整合记录](input-integration-2026-12-06.md)。本轮不是将社区分支整体覆盖到本地，也没有执行远端合并或推送。

## 优先修复：鼠标越界、失焦后持续输入

此前锁定只在捕获切换时设置，窗口移动、调整大小、DPI 变化或其他组件释放裁剪后，没有持续维护边界。释放路径还依赖捕获标志，已处于 released 状态时可能跳过清理；窗口外的 button-up 没有送回游戏，就会留下鼠标扳机状态。输入轮询也缺少独立的前台窗口检查，待消费短按和物理手柄输入仍可能保留。

本轮修改：

- 在窗口线程维护客户端区域裁剪，捕获期间每 50ms 刷新，并在窗口位置、大小、DPI 和鼠标位置消息到来时刷新。设置裁剪与定时器成功后才标记捕获，Raw Input 注册失败允许重试。
- 失焦、取消模式、最小化与销毁优先处理，不再被地图分支提前返回。释放无论捕获标志如何，都清空鼠标按钮、相对运动、滚轮队列和视角滤波。
- 系统菜单和拖动调整窗口时临时释放；结束后仅在游戏仍处于前台、键鼠启用且设置关闭时恢复。Alt+Tab 后保持释放，回到游戏内点击重新捕获。
- 输入轮询独立检查实际前台窗口，在后台输出中立的键盘／手柄状态、清除短按缓存，并保持已连接设备身份。窗口线程延迟处理失焦消息时也能释放游戏输入。
- 仅由当前输入窗口处理捕获生命周期；后台辅助窗口消息不能替换窗口归属或释放游戏捕获。原窗口释放后，新的前台顶层窗口才可接管，并重新注册 Raw Input。
- 三个回归覆盖“已释放状态仍有未读鼠标输入”“后台轮询清除按键、摇杆、扳机及短按”和“辅助窗口不能接管或释放捕获”。鼠标清理回归修复前失败，修复后通过。

代码位于 `crates/larp-hle/src/modules/gameinput/mouse.rs` 与 `gameinput.rs`。没有在自动测试中移动用户桌面鼠标、强制切换窗口或启动真实游戏。

## 本轮采纳的 12 项

以下是功能级移植。完整来源 SHA 另见本文末尾；GitHub API 本轮受未认证请求限流影响，采用已保存的评估快照和 PR diff，未声称重新验证当前远端 head。

- [#739](https://github.com/gamingwithhomie/larp/pull/739)：增加 Windows Release 构建与工作区测试的 GitHub Actions，并补上 diagnostics 配置检查。工作流文件已落地；尚未在远端触发。
- [#741](https://github.com/gamingwithhomie/larp/pull/741)：解析 `settings.ini` 时处理 UTF-8 BOM，避免首行配置失效；保留现有本地配置机制。
- [#747](https://github.com/gamingwithhomie/larp/pull/747)：帧统计没有有效时间戳时返回 `S_FALSE`，不伪造统计结果，保留调用者缓冲区。
- [#701](https://github.com/gamingwithhomie/larp/pull/701)：统一 D3D12 调试环境开关的空白处理与 `0/off/false` 语义，避免 `LARP_D3D12_DEBUG=0` 意外启用调试层；管线创建使用一致的 GBV 状态。
- [#429](https://github.com/gamingwithhomie/larp/pull/429)：执行游戏时，在菜单查询 NVIDIA 驱动和可能加载代理 DLL 之前应用 `LARP_HOST_NAME`。
- [#575](https://github.com/gamingwithhomie/larp/pull/575)：恢复追加 quad 管线键时补齐行分隔，防止中断留下的末行与新记录粘连。
- [#687](https://github.com/gamingwithhomie/larp/pull/687)：同进程内同一缓存路径的并发 miss 合并转换，不同键仍可并行，失败可重试；写入失败清理临时文件。不会据此声称跨进程合并。
- [#631](https://github.com/gamingwithhomie/larp/pull/631)：流式内存预算拒绝首次输出 INFO，后续按 60 秒窗口聚合限频，避免逐次刷屏。
- [#695](https://github.com/gamingwithhomie/larp/pull/695)：NVIDIA 配置各写入阶段返回 `-137` 时都给出管理员运行提示，保留调用名与状态码；新增提示接入九语言。
- [#548](https://github.com/gamingwithhomie/larp/pull/548)：日志打包遮盖常见 Windows／Wine／Proton 用户目录组件，处理大小写、混合分隔符、转义路径和 Unicode；打包结果提示接入九语言。README 与排错文档明确文件名及其他个人信息仍需人工检查。
- [#686](https://github.com/gamingwithhomie/larp/pull/686)：`LARP_UPSCALER_SCALE` 接受画质名称及有效数值。将上游通过修改进程环境变量测试的方式改为纯解析测试，避免并行测试互相影响。
- [#586](https://github.com/gamingwithhomie/larp/pull/586)：同时查找发行目录、普通 Cargo 布局和显式 `--target` 布局中的替换着色器目录，解决 `target/release/larp.exe` 自动发现遗漏一级父目录的问题。

大型输入 PR 及混合性能改造的暂缓结论仍以输入记录和原评估为准。#664 的 A/B 与缓存清理工具需要进一步审查其文件操作边界，本轮没有纳入。未审计或暂缓的 PR 不计入上述已采纳数量。

## 多语言适配

九种语言目录当前各 511 条，键集合、非空文本及编号占位符已校验。修正 16 条输入提示在其他语言中的英语占位内容，新增 NVIDIA 写入错误和 ZIP 打包提示 6 条，并实际接入命令输出。德、西、法、波、巴葡、土、简中、繁中和英语均覆盖本轮消息。

配置键、环境变量名、API 名和诊断日志保持原格式；没有声明全部 CLI 帮助及所有历史错误消息已翻译。目录校验不等同母语审校，长句实际排版也仍需游戏内检查。详见[翻译维护说明](translations.md)。

## 验证记录

日志保存在工作区父目录 `merge-wave-2026-12-06/`：

- `workspace-tests.log`：`cargo test --workspace --lib --bins --locked`，11 个套件，285 通过、16 忽略、0 失败；其中 HLE 108 通过、5 忽略。最终重跑已包含本轮全部 12 个 PR、鼠标修复与辅助窗口归属保护。
- `shader-path-test.log`：追加 #586 时单独运行其路径回归，1 通过、0 失败；该测试也已纳入最终工作区重跑，不重复计数。
- `check-default.log` 与 `check-diagnostics.log`：工作区全部目标、默认和 diagnostics 两种配置检查均通过，包含 #586。
- 上述开发配置检查和测试均使用 `--config profile.dev.debug=0 --config profile.dev.incremental=false`，只改变本机验证资源占用；未把 doctest、忽略项或真实游戏执行算作通过。
- `locale-validation.log`：九语言各 511 条的目录一致性校验通过。
- `git diff --check` 通过；换行符转换提示不影响退出码。

`cargo build --release -p larp --locked` 通过（`build-release.log`）。Release 的 `--version`、`--help`、`run --help`、`--lang zh-CN config` 及对空目录执行 `translate` 均以 0 退出；后者在移除 `LARP_SHADER_REPLACE` 后运行，实际验证普通 Cargo 布局自动发现着色器。日志打包在隔离目录中逐一验证九语言输出，并检查 ZIP CRC、配置保留与常见用户目录遮盖（`smoke-release.log`）。测试没有改写实际游戏配置或驱动配置。

Release 产物：`target/release/larp.exe`，SHA-256：`284a0f2637ced99c79c18c92fc448eefd6fe33334605e7145f6b7876b3ba9bca`。已有工作区的未读字段／未使用函数警告及 MSVC 链接器输出提示未阻断构建。验证针对包含其他进行中改动的当前工作区，不表示无关改动已经单独验收。

## 实机验收

需要游戏窗口及实际输入设备完成：

1. 鼠标捕获后连续移动到所有屏幕边缘，普通窗口与 Alt+Enter 无边框切换后均保持边界；多显示器、不同 DPI、移动／调整窗口后重试。
2. 按住 W、S、鼠标左右键或手柄扳机时 Alt+Tab／最小化，确认游戏输入释放；释放按键后返回并点击捕获，不能重放旧动作。
3. F10、地图和系统菜单可以正常释放鼠标，关闭后按原流程恢复；窗口关闭后桌面光标可正常移动。
4. 回归 W/S 驾驶、轮盘滚动、飞机和船只的前轮输入行为，以及 USB／蓝牙手柄震动退出清理。
5. 九种语言下检查驾驶／按键说明和新错误提示的实际显示。NVIDIA 写入权限分支目前只验证错误格式，未为了测试更改驱动配置。

## 来源与回退

本轮开始前的 `baseline.diff`、`baseline-status.txt`、相关文件副本及每个应用 PR 的完整来源记录均保存在 `merge-wave-2026-12-06/`。当前仓库已有大量未提交修改，按文件与本轮备份比较回退，不应整体 reset。


采用的评估快照提交：

- [#739](https://github.com/gamingwithhomie/larp/pull/739)：`a0dd604ed88de8fb035579d1da351073490ef089`。
- [#741](https://github.com/gamingwithhomie/larp/pull/741)：`42858680ac7fbbfe3d4ed1edf837db4042fb9184`。
- [#747](https://github.com/gamingwithhomie/larp/pull/747)：`255ddcc0330e7dda1628e192f9b282f9f09f5ea1`。
- [#701](https://github.com/gamingwithhomie/larp/pull/701)：`412860e0f48ee12fc6c396178426d7b383c2ccd4`。
- [#429](https://github.com/gamingwithhomie/larp/pull/429)：`a535612d2768cd372b53aa1632bb2c2139324136`。
- [#575](https://github.com/gamingwithhomie/larp/pull/575)：`b6510c59fb71c955ef3bcbef5b6cdee27876bb81`。
- [#687](https://github.com/gamingwithhomie/larp/pull/687)：`7c9f37d9bfbc12d8679091de9a36a72f37adacde`。
- [#631](https://github.com/gamingwithhomie/larp/pull/631)：`619119e50d310c5966aeef12f13256070fcb6b3c`。
- [#695](https://github.com/gamingwithhomie/larp/pull/695)：`b47c23f3cb6f6fad58cfd10b898d6d529696403f`。
- [#548](https://github.com/gamingwithhomie/larp/pull/548)：`29f2d31054c69655c748f915702ce97142c0ded7`。
- [#686](https://github.com/gamingwithhomie/larp/pull/686)：`d9c26839251749fd6da3e5c51d0cf1a5adca1bfb`。
- [#586](https://github.com/gamingwithhomie/larp/pull/586)：`f48ed69859417364705309d3c65daece6f36eddd`。

本轮文件差异另存为 `merge-wave-2026-12-06/this-wave.diff`，是相对逐文件备份的审阅辅助文件；包含原有改动的完整当前差异另存 `end-workspace.diff`。原始完整评估位于父目录 `pr-evaluation-2026-12-06/评估报告.md`，本轮未改写冻结快照。
