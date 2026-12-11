# 输入整合与验证记录（2026-12-06）

本轮将社区输入修复选择性移植到 zlarp 当前工作区，优先解决 W/S 驾驶、菜单配置不同步、侧键绑定和轮盘操作。采用 9 个 PR 的运行时代码或独立组件，并落实 #740 的驾驶说明修正；保留现有中文菜单和其他未提交工作。没有对社区 PR 执行远端合并，也没有推送本地仓库。


## 键鼠映射纠正（本次续作）

以下结论替代本文历史记录中“固定经典布局”和“启动时静态键帽”的描述。

- 根据提供的默认／经典／左手步行控制图添加 `controller_layout`，可在 F10 修改，必须与游戏内步行布局一致。默认 LS/A/B、经典 A/X/LS、左手 RS/A/B 分别对应冲刺／跳跃／蹲伏；保留 Shift/Space/Ctrl，不交换用户键位。左手布局同时适配双摇杆、扳机、肩键和鼠标侧键；暂停菜单不交换移动摇杆。
- 禁用键鼠后停止键盘映射。图标保留原生形状，只附加键帽；每次请求读取当前绑定和设备活动，调用返回时恢复原始图标编号，避免缓存污染。菜单确认／返回优先显示 Enter/Backspace。已显示的提示可能需要游戏再次绘制。
- 回归覆盖三种布局、改键与解绑、菜单确认／方向、鼠标侧键、嵌套图标调用恢复和原生形状保留。HLE/game 库测试 201 项通过、6 项忽略；主程序提示选择测试 5 项通过。Release 构建成功。
- 已部署至 `F:/GTA.6.Recomp-InsaneRamZes/larp/bin/larp.exe`，SHA-256：`D21C9BF84DA3107355DE4058E4AB4BDD4C20D5A98AF2A173EDE5F10722CC54C4`。原程序与 `controls.ini` 均使用 `.bak-input-layout-20261206-233229` 后缀备份；配置仅新增 `controller_layout = default`，保留原键位。`--version`、`--help`、`run --help` 均返回 0。测试／构建／冒烟日志保存在父目录 `input-integration-2026-12-06/layout-fix/`。
- 未进行真实游戏运行验证：瞄准时的上下文换弹、非经典布局的各类载具、动画提示以及已缓存界面的刷新时机仍需实机验收。布局选择是明确配置，不宣称自动识别游戏设置。

## W/S 问题与实际修复

原有 `move_up/down = W/S` 默认只输出左摇杆；驾驶油门和刹车需要 RT/LT。键盘驾驶默认关闭，导致设置显示前进／后退的 W/S，但实际上仍由鼠标左右键输出扳机。新式 F10 的部分 Controls 选项还绕过运行时配置，只改文件，进一步造成界面与行为不一致。

- 对已校验的 1.0.2.1，缺失配置时默认开启键盘驾驶。显式 `controls.ini` 优先于环境变量，原有 `keyboard_driving = 0` 仍保留；可从两种 F10 菜单即时开启，无需重启。
- 陆地载具和船只：W 加速，S 刹车／倒车，A/D 转向，Shift/Ctrl 倾斜。陆地 Space 手刹，船只 Space 保留 X；普通驾驶时鼠标左键输出 RB，右键不再强制输出 LB。电影视角保留鼠标 LT/RT 和 Space=X。
- 飞机：Q/E 输出 X/B 偏航；当 Q 占用了原 RB 开火键，Space 作为 RB 开火回退。自定义绑定仍受具体游戏场景解释。
- F5 是临时步行映射，不修改已保存的驾驶偏好；菜单会提示暂停状态。未知游戏版本显示不可用，重启不能获得支持。座位检测仅在哈希前缀 `b99f876b74d4a77f` 的已知版本初始化。
- 设置菜单、灵敏度热键和配置文件使用同一份 LiveStore，保存操作串行化，避免同时改键覆盖旧配置。启动日志记录实际加载路径和请求的驾驶模式。

## 本次采纳的 PR

以下为功能级移植，不代表整包 cherry-pick；不相关变更和冲突测试按当前实现重新处理。完整 SHA 记录于本文末尾。

- [#399](https://github.com/gamingwithhomie/larp/pull/399)：新式 F10 的灵敏度、反转与自动回中设置接入实时配置；地图不再被静止鼠标抢走手柄控制，真实键鼠活动才切换输入源。补充鼠标坐标差的溢出保护。
- [#462](https://github.com/gamingwithhomie/larp/pull/462)：近战作为附加 X 绑定，可与 jump 共存；驾驶时能读取绑定到鼠标侧键的扳机。增加独立近战改键项，避免通过 jump 别名覆盖它。
- [#482](https://github.com/gamingwithhomie/larp/pull/482)：船只保留 Space=X，飞机 Q/E 偏航及 Space 开火回退；区分船只驾驶座与陆地驾驶座。
- [#610](https://github.com/gamingwithhomie/larp/pull/610)：轮盘打开时恢复普通 Shift/Ctrl/Space/Q/E 动作，清除载具倾斜轴。W/S 油门／刹车仍保留。轮盘状态检测依赖成功安装的直接鼠标视角钩子。
- [#592](https://github.com/gamingwithhomie/larp/pull/592)：PlayStation HID 写入失败时不提前缓存“已发送”，后续循环继续重试；优先读取 `LARP_DS_TRIGGER_RUMBLE=wall`，兼容旧 DARNER 变量。未采纳无关依赖删除。
- [#698](https://github.com/gamingwithhomie/larp/pull/698)：`LARP_DS_LIGHTBAR=off` 实际发送黑色灯条报告，包含编码测试。
- [#728](https://github.com/gamingwithhomie/larp/pull/728)：正常退出、当前进程 TerminateProcess、生命周期结束及菜单重启前，尽力停止原生 PlayStation 震动，并给输出线程 20ms 发送机会。仅采纳 HLE 路径，不扩大到无关编译警告清理；强制杀进程不保证完成输出。
- [#748](https://github.com/gamingwithhomie/larp/pull/748)：脚本中后续 press/down/up 取消同键旧定时释放。测试使用显式时间／帧，不依赖 sleep，验证延迟轮询及宿主输入叠加。
- [#776](https://github.com/gamingwithhomie/larp/pull/776)：只采纳滚轮队列：按下 45ms、释放间隔 25ms、最多 8 个待处理刻度，支持小于一格的增量累积、反向清除旧待处理方向，失焦清空队列。额外使用宽整数和有界计算，避免极端滚轮增量溢出或长循环。延迟轮询后从当前时刻开始释放间隔，保证两次动作之间存在释放读取。
- [#740](https://github.com/gamingwithhomie/larp/pull/740)：文档修正已落实，并补充本地默认开启、即时切换、船只和飞机行为。

## 其他输入相关 PR 的结论

从前轮 182 个开放 PR 快照扩展核查以下候选，按功能与当前代码对比；这些结论不表示完成每个大型 PR 的全部模块审计。

- [#746](https://github.com/gamingwithhomie/larp/pull/746)：设置解析一致性由 #399 的统一运行时读取覆盖，不保留第二套 INI 解析器。
- [#467](https://github.com/gamingwithhomie/larp/pull/467)、[#458](https://github.com/gamingwithhomie/larp/pull/458)：已有按钮多键、Focus（默认 CapsLock）支持；示例明确普通按钮支持逗号多键，移动和扳机等单键字段只取首个有效键，避免过度承诺。
- [#499](https://github.com/gamingwithhomie/larp/pull/499)：直接鼠标视角已存在，保留。轮盘识别依赖这一路径的限制写入文档。
- [#508](https://github.com/gamingwithhomie/larp/pull/508)：现有地图已使用通用 HUD 坐标转换；PR 的新增 5120×1440 输出设置属于显示范围，本轮不纳入，也未验证该分辨率。
- [#496](https://github.com/gamingwithhomie/larp/pull/496)：新增 PS5 effect 解码、钩子边界检查、扳机组合与载具 notch，涉及独立模块和真实设备行为；本轮保留现有 adaptive-trigger 实现，仅纳入 #592 的独立重试修复。需要单独的 USB/蓝牙、不同 effect 和游戏版本验证。
- [#495](https://github.com/gamingwithhomie/larp/pull/495)、[#543](https://github.com/gamingwithhomie/larp/pull/543)、[#708](https://github.com/gamingwithhomie/larp/pull/708)、[#731](https://github.com/gamingwithhomie/larp/pull/731)：HD haptics、SDL/native 路径切换、触摸板与大批扳机效果暂缓；灯条 off、报告重试和退出停止震动已通过独立 PR 纳入，不能据此宣称这些大包已完整覆盖。
- [#660](https://github.com/gamingwithhomie/larp/pull/660)：Switch Pro / GameSir 原生驱动暂缓，需要设备识别、槽位和报告格式实测。
- [#526](https://github.com/gamingwithhomie/larp/pull/526)、[#644](https://github.com/gamingwithhomie/larp/pull/644)：包含输入性能优化，但混合内存、音频、加载及 CPU 构建策略。SDL 热插拔枚举降频和震动锁优化尚未采纳，需要衡量热插拔响应、1ms 轮询和锁竞争，不能以大包名义直接合并。
- [#677](https://github.com/gamingwithhomie/larp/pull/677)：Reflex 输入采样是性能观测，不解决按键映射；留在性能验证范围。
- [#684](https://github.com/gamingwithhomie/larp/pull/684)：多功能大包中的脚本时序问题由 #748 独立解决；不引入额外渲染和窗口关闭改动。
- [#682](https://github.com/gamingwithhomie/larp/pull/682)：agent 验证工作流不属于运行时输入修复，本轮不采用。
- [#474](https://github.com/gamingwithhomie/larp/pull/474)：F2 新菜单、F5 重启与现有 F10 菜单／F5 临时映射冲突，保留本地菜单。
- [#364](https://github.com/gamingwithhomie/larp/pull/364)：鼠标向量图标与空格帽渲染不改变实际输入，暂缓 UI 适配。
- [#114](https://github.com/gamingwithhomie/larp/pull/114)：整体替换默认键位会改变既有习惯，暂不覆盖用户配置；后续可作为明确选择的预设。
- [#609](https://github.com/gamingwithhomie/larp/pull/609)：Linux 冷启动与晚连接手柄提示文档，不属于当前 Windows 运行时修复。
- [#598](https://github.com/gamingwithhomie/larp/pull/598)、[#440](https://github.com/gamingwithhomie/larp/pull/440)、[#579](https://github.com/gamingwithhomie/larp/pull/579)：分别以警告清理、性能面板、DLSS 为主，不扩大本轮输入范围。
- #776 剩余的武器识别自动近战、ADS 灵敏度和转向渐变：暂缓，需在持枪／徒手／载具／商店等场景对照验证后决定默认值。

## 验证与实机边界

修复前已用失败回归复现：鼠标侧键扳机无效、melee 被 jump 覆盖、轮盘期间仍输出载具倾斜。修复后这些回归及脚本时序、驾驶偏好解析与重置保存、滚轮按下／释放和极端增量测试通过。

以下检查均成功，日志保存在父目录 `input-integration-2026-12-06/`：

- `cargo check --workspace --all-targets`：通过，日志 `check-default.log`。
- `cargo check --workspace --all-targets --features diagnostics`：通过，日志 `check-diagnostics.log`。
- `cargo test --workspace --lib --bins`：11 个测试套件，266 项通过、16 项忽略、0 项失败，日志 `test-workspace.log`；其中 HLE 为 103 项通过、5 项忽略。
- 上述 check/test 均附加 `--config profile.dev.debug=0 --config profile.dev.incremental=false`，以降低本机验证构建资源占用；未将 doctest 或真实游戏执行算作通过。
- `cargo build --release -p larp`：通过，日志 `build-release.log`。
- Release 的 `--version`、`--help`、`run --help`：退出码均为 0，日志 `smoke-release.log`；版本输出 `larp 0.1.0`。
- `git diff --check`：通过；Git 提示部分文件在下一次检出时会转换换行符。

Release 产物为 `target/release/larp.exe`，本次记录的 SHA-256：`70b47dbd91da94bf705d7e0451431652a1bba340ff7b1bcff98d072a6ad4366e`。测试和构建使用包含其他进行中改动的当前工作区，不能据此认定这些无关改动已经单独验收。已有 `host_name.rs` 未读取字段、`mods.rs` 未使用函数警告；Release 另有 MSVC 链接器输出提示，均未阻断构建。

尚未运行真实游戏或连接手柄，以下必须实机验收，不能用单元测试代替：

1. 旧 `keyboard_driving = 0` 配置下从 F10 开启；确认 W 前进、S 刹车／倒车、A/D 转向，切换座位和步行后没有残留扳机。
2. 陆地 Space 手刹、船只 Space 跳跃／换船提示、飞机 Q/E 偏航、电影视角自动驾驶；F5 切换再恢复。
3. 直接鼠标视角下开关武器／电台轮盘，Shift/Ctrl 操作正常且不影响车身；快速滚动、反向滚动、Alt+Tab 后无残留切换。
4. 地图上使用手柄时静止鼠标不抢控制；真实鼠标移动能接管，再拨动手柄能恢复。
5. DualSense USB/蓝牙灯条关闭、扳机／震动报告重试、退出与菜单重启后的停止效果；SDL、XInput、映射软件并存单独验证。

配置文件写入失败会记录错误；当前进程可已应用 live 值，但下次启动不会保留。按键提示样式在启动时选择，动态改键不承诺游戏内所有提示同步刷新。未知版本、直接视角未安装及硬件输出差异仍有上述限制。

## 来源与可回退记录

运行时 PR 已在本轮重新核对 GitHub 元数据；核对时均仍为 open、未合并。本地采用的基线如下：

- #399：[`39bcb9b3e254a7cf5a72be1fc7881f0e11190081`](https://github.com/gamingwithhomie/larp/commit/39bcb9b3e254a7cf5a72be1fc7881f0e11190081)。
- #462：[`cf0eeda1c7c5d80ff6db6de68406c11d3ebf1652`](https://github.com/gamingwithhomie/larp/commit/cf0eeda1c7c5d80ff6db6de68406c11d3ebf1652)。
- #482：[`c8de7602328ce5a7ae5714ffb5809c458fe43830`](https://github.com/gamingwithhomie/larp/commit/c8de7602328ce5a7ae5714ffb5809c458fe43830)。
- #592：[`d5b7a7077ed50cef96bb3a6e1716c2baf0085e6d`](https://github.com/gamingwithhomie/larp/commit/d5b7a7077ed50cef96bb3a6e1716c2baf0085e6d)。
- #610：[`58f3f5678cbd15542587d07340b0b4c147141bb8`](https://github.com/gamingwithhomie/larp/commit/58f3f5678cbd15542587d07340b0b4c147141bb8)。
- #698：[`9bc44e2aebe7a7af9bc8f38c42ec150668f42264`](https://github.com/gamingwithhomie/larp/commit/9bc44e2aebe7a7af9bc8f38c42ec150668f42264)。
- #728：[`0132b98909202e7f5cf96e118f84b5d9998779d9`](https://github.com/gamingwithhomie/larp/commit/0132b98909202e7f5cf96e118f84b5d9998779d9)。
- #748：[`0de93472dd12f6b6ca2b5dc260c2bfbf64f8585d`](https://github.com/gamingwithhomie/larp/commit/0de93472dd12f6b6ca2b5dc260c2bfbf64f8585d)。
- #776：[`a79a3bd023732900dd4b82150e347ee4908b4fb6`](https://github.com/gamingwithhomie/larp/commit/a79a3bd023732900dd4b82150e347ee4908b4fb6)。
- #740 文档参考：[`e268187c90351360977c4de9d9e6195156233f18`](https://github.com/gamingwithhomie/larp/commit/e268187c90351360977c4de9d9e6195156233f18)（前轮评估快照）。

#776 在初筛后更新到 `5b53c3e2f0e644770ff87f84242d16502ac6202d`；本轮额外获取 `776-latest.diff`，复核其滚轮队列仍为 45ms 按下、25ms 释放间隔、8 个待处理刻度。当前移植保留这些规则，并增加整数溢出及有界计算保护；未声明整合该新版的其余功能。其他 8 个运行时 PR 的 head 与初筛快照一致。

完整候选列表与前轮 182 个 PR 初筛见 `../../pr-evaluation-2026-12-06/评估报告.md`；本报告记录本轮输入实施结果。

工作区父目录 `input-integration-2026-12-06/` 保存本轮前的 `baseline.diff`、`baseline-status.txt` 和相关原文件副本，以及 `source-pins.json`、PR diff 与验证日志。仓库同时存在用户其他未提交修改，回退应针对本轮文件逐项比较，不应整体 reset。前轮全量 PR 评估仍在父目录 `pr-evaluation-2026-12-06/`。

## 后续快照（2026-12-06 19:37 北京时间）

本报告中的 open 状态与源码 pin 是原实施时的记录。最新快照中 #462、#463、#701 已关闭且未在上游合并；已适配的本地修复保留。新增 #883 已适配，鼠标运动清零时也清除 blend latch，避免捕获切换后重用旧视角增量。原有窗口拥有线程的 50ms 捕获维护、失焦/取消时清空输入，以及 W/S 与 F10 即时保存保持有效。#829 的 F10 开关由本地更完整的即时实现覆盖。#792 动态图标、#794 场景输入路由、#840 高级 DualSense 输出及 #776 新增增量仍需独立实机验证，未整体覆盖当前输入。原链接 `pr-upstream-refresh-2026-12-06.md` 未保存在本工作区；后续开放 PR 状态与定向评估见 [2026-12-09 队列](pr-open-queue-2026-12-09.md)（开放 **959**）与 [评估清单](pr-evaluation-2026-12-07.md)。

## 2026-12-07 后续补齐

本报告上文为原实施快照。后续 `ce2f5a9` 基线上已独立实现 ADS 倍率、walk scale、PC profiles、飞机/解谜拖拽、语义设置分享及冲突/恢复事务，见 [缺口完成记录](compatibility-completion-2026-12-07.md)。当前有效绑定驱动受识别图标，未识别动画资源仍未覆盖；#776 的自动近战和其他未实施行为没有由 ADS 补齐而自动算作覆盖。真实手柄/游戏任务验收继续独立记录。
