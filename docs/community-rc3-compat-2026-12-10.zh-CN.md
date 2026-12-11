# rc.3 累计功能组兼容整合记录（2026-12-10）

本轮完成上轮清单中其余功能组的源码适配和差异复核，直接编辑唯一权威仓库 `E:\Sources\gta6\larp\zlarp`。社区比较基线固定为 `larpcity/larp` 的 `e142346ef83965c3fccb651859a118b2a3f15e08`（v1.3.1-rc.3），本地 HEAD 为 `79fab8a2a1dcc4b6c5f23c86b1912810c7ee8a1e`。本轮没有重新 fetch、创建工作树、提交或推送。下述功能位于未提交工作树，不能以 HEAD 或社区版本号声称已发布。

本报告区分新增实现、已有覆盖及明确保留的本地策略；单元测试不替代真实游戏、GPU 或外部 DLL 验收。PR 在社区的合并状态也不等同于 zlarp 的功能覆盖。

## 1. 推荐设置：新增完整复核与保存链

新增 `crates/larp-gpu/src/hwinfo.rs`、`crates/larp-hle/src/settings/recommend.rs`、`apps/larp/src/recommend.rs`。接入命令行 `recommend [exe] [--apply]`、首次安装启动询问、经典/新版 F10 菜单的独立复核面板。面板逐行列出当前值、建议值、理由和固定来源，支持滚动、Apply/Cancel，以及首次询问的 Not now/Never ask。默认不应用。

硬件分类吸收社区 RTX/RDNA/Arc、显存分档及显示器规则，按本地 settings/menu 键生成建议。未知/不支持硬件不会因此被授予能力，显式关闭的补帧不因建议被打开。规则是社区报告的启发式起点，没有本机帧率收益承诺。使用方式见 [推荐设置](recommended-settings.md)。

保存适配本地事务模型：

- `settings.ini` 与 `menu_style.ini` 使用独立的 `.zlarp-settings-recommend` 日志；设置导入仍使用 `.zlarp-settings-import`。两种事务相互拒绝交叠，避免覆盖共同暂存文件。
- Apply 重新读取文件并逐键比较预览值/基线，跳过外部编辑、环境固定项、启动参数固定项及性能预设备份拥有的键，保留未知键和注释。
- 不清除 `performance_backup_upscaler_mode`、`performance_backup_texture_detail`，不把其他外部编辑发布到运行时。仅成功提交的建议项更新 wanted/queued 状态；启动选项按原有重启语义处理。
- 严格解码 UTF-8/UTF-16，无法解码时拒绝覆盖；双文件失败回滚，下次加载恢复。失败保留复核内容，允许重试。

验证时修复两处问题：预览原先使用 `title`/`default (...)` 等显示文本，导致默认项与磁盘配置比较不一致；应用后原先可能把无关外部编辑也作为运行时变更。现在使用稳定配置值比较，并限制运行时发布集合。HLE 回归覆盖确认/取消、逐键冲突、备份保留、非法编码、事务失败和仅发布接受项。

## 2. 外部 FG / OptiScaler：新增发现、加载和状态链

新增 `apps/larp/src/fgtools.rs`，接入 `mods.rs` 的加载规划、日志与本地 F10 状态。解析有界 PE 版本资源的产品/原文件身份，并读取 `OptiScaler.ini` 的启用状态、输入/输出、补帧倍率及 preset。覆盖 bin/mfg 和父目录 mfg 等位置；不能仅凭代理 DLL 文件名判定已安装工具。

明确选择的本地后端、显式关闭和缺少运行库优先。只有身份与配置明确支持的工具才进入自动规划；未安装、禁用、配置不明或缺 DLL 不自动开启。保留本地 MFG 的架构、RTX 40 选择及 NGX/Streamline 能力限制，记录重复补帧等冲突提示。多语言状态通过 `status.opti.*` 的稳定键和参数进入菜单，不直接塞入固定英文文案。

FG 探测模块独立测试 13 项通过；该测试使用与实际接口相同的 Arch/MissingFile 数据定义，仅验证真实 fgtools 模块的解析及规划，不表示实际第三方 DLL 加载或帧生成成功。

## 3. HDR：在本地 HDR 输出链上补齐设置

沿用本地 Darner HDR10 输出、DXGI 显示器查询和 NR bridge，不建立第二套输出链。`crates/larp-gpu/src/hdr.rs` 接收设置请求，`larp-game/settings` 与 HLE 解析/应用/菜单接入三项：

- `hdr`：默认关闭，启动生效，对应 `LARP_HDR`。
- `hdr_paper_white`：默认 150 nits，80–500 nits，即时生效，对应 `LARP_HDR_PAPER_WHITE`。
- `hdr_peak_nits`：默认使用显示器报告，200–10000 nits，启动生效，对应 `LARP_HDR_MAX_NITS`。

支持有限浮点值，NaN/Inf 拒绝，范围外有限亮度钳制；环境固定项保持优先。三项标签、描述、时效和菜单值接入 11 种语言。GPU 的 HDR 单元测试和 HLE 的自定义亮度往返/非有限值/时效回归已通过。Windows HDR、HDR 显示器、亮暗转换和实际色彩尚未验收。

## 4. session watch 与共享堆驻留

新增 `crates/larp-gpu/src/sessionwatch.rs`，接入主机每秒采样点，记录稳定游戏窗口的分钟摘要、持续 GPU 等待塌陷和恢复。包含启动稳定期、世界绘制门槛、有限样本队列及重复告警抑制。`LARP_SESSION_WATCH=0|off|false|no` 可关闭，默认开启。它只诊断，不回收资源，也不替换原帧率面板的 RAM working set / process commit / system commit。

驻留链复核为已有覆盖：`cardmem::share_pool` 在未显式设置 `LARP_ALIAS_SHARE` 时按首次预算低于 10 GiB 判断共享；`residency::alias_pool` 与堆创建设置相连，受默认开启的 `LARP_RESIDENCY_PRIORITY`、`LARP_RESIDENCY_ALIAS_POOL` 控制，API 不支持时降级。此前清单的 `LARP_ALIAS_RESIDENCY` 名称错误，已更正文档。保留本地生命周期、池化和显存守护，不把优先级当作增加显存或保证性能。长时运行、峰值和复用仍待实机。

## 5. 输入：在集中路由内补齐上下文路径

在 `crates/larp-hle/src/modules/gameinput/mouse.rs` 保留本地统一绑定与输入合成；不整文件覆盖为社区路由。

- 车辆物品轮的“下一面板”使用实际 cover 配置键；Tab/Q 默认和重绑定键都走同一条判定。驾驶/船/自行车中的打开、松键、恢复车辆映射及菜单隔离有回归覆盖。
- Classic 的 crouch/Ctrl 在非 gameplay camera 的驾驶上下文恢复 B 动作，接入本地版本门控的 camera 检测；不在正常驾驶错误触发。自定义 crouch、释放和菜单隔离有回归覆盖。
- 移动键上的鼠标按钮默认动作抑制、同义键解析和重复清理沿用本地已有实现，保留控制器与键鼠的集中合成链。

本轮两项上下文回归与已有 HLE 输入测试通过。真实 gameplay/cutscene 切换、物品轮交互、菜单、控制器/键鼠共存及设备拔插仍需实机验收，不能由纯键状态测试推导全部通过。

## 6. shader / build / heap / DirectStorage：逐接口复核

对社区源码与本地实现复核，以下结构不是仍待整文件移植的缺口：

- `Free` 空闲类型及资源释放已有本地实现；保持本地 GPU 引用、fence 和 extracted queue 生命周期。
- shader site planner 拆分和 GFX10 特征分桶已有对应实现；保留本地优化与 `LARP_HOST_FLOAT` 的 shader cache / pipeline manifest 身份。
- DXC 路径解析已有 PATH/PATHEXT、相对路径与错误处理测试；构建继续采用本地单池、大源优先调度和多个 heap 变体，不恢复较早的社区串行策略。
- pipeline manifest 与 heap 选择已覆盖相应接口，不用社区文件覆盖本地 Wine 栈、Condvar 工人计数或缓存身份。
- DirectStorage 保留本地 overlapped 归档读取，社区每 worker 同步 `seek_read` 不移植到该句柄；store 的普通文件路径独立。四档优先级、打开失败排空、退出时放下 compiling shader 已有实现。

GPU 库 689 项通过、42 项忽略；shader 库 139 项通过、5 项忽略；DXC 路径模块独立测试 8 项通过。它们覆盖源码回归，不表示设备压力、Wine 或真实游戏性能验证。

## 7. 日志、构建身份、启动与发布

`build.rs`、`dxc_path.rs`、`ziplogs.rs` 和崩溃路径按社区内容单独复核。日志已有构建/系统/显卡信息及故障指令；zip-logs 收集 `.log`、`.txt`、BUILD.txt、管线旁注，保留本地 play.err、路径隐私、编码处理、ZIP 大小检查和 create_new 避免覆盖已有归档。真实 ziplogs 模块独立运行 26 项测试全部通过，使用实际 larp-core/anyhow 依赖。

在 `apps/larp`、`larp-gpu`、`larp-shader`、`larp-pipeline` 相关范围搜索没有 `source_path` 残留。此结论限于该范围，不代表所有仓库或第三方依赖。

发布流程明确保留本地 PowerShell 启动/打包，不接 Radicle mirror 和社区另一套 release bat。这是策略取舍，不是遗漏功能；并行启动/打包与训练器改动不纳入本轮改写或交付声明。

## 8. 翻译、天气与画面接线

`recommend.*`、`setting.hdr*`、`status.opti.*` 共 51 个消息键已逐语言校验；11 个 JSON 目录各 3162 键，键集合一致、无空值、编号占位符匹配。计数为本轮检查时点，后续并行翻译可能增加。保留本地已有译文，不用社区整份目录覆盖；菜单实屏及母语语境尚未验收。

天气和先前 FOV/screenfx 接线保持，见 [天气取舍](weather-integration-2026-12-10.zh-CN.md)。本地唯一挂钩、任务保护、DayPattern/overtime/日期修复、训练器手动天气优先均保留；吸收社区组预检、hold 到期、季节有界重试和读回确认。本地默认开启与社区默认关闭的差别明确保留。四种 FOV、vignette、film grain、lens flares 不因本轮 HDR 接线被重新宣称完成实机验收。

## 验证记录与阻塞

已执行的验证：

- 实际 GPU 库：689 通过、42 忽略；实际 game 库：91 通过；实际 shader 库：139 通过、5 忽略。
- 隔离训练器后的实际 HLE 库测试：436 通过、9 忽略、0 失败，包含推荐、事务、HDR、输入和已有回归。
- DXC 路径模块独立测试：8 通过；事务模块独立测试：9 通过；FG 探测模块独立测试：13 通过；ziplogs 模块及实际依赖独立测试：26 通过。独立测试与库测试有重叠，不叠加为覆盖总量。
- `cargo check -p larp --tests` 在仅对训练器使用命令级临时替身时通过。替身的 start 明确报错、没有运行真实游戏，不能作为发布构建。
- 应用实际源码测试：185 通过、1 忽略、0 失败。为避开并行 `crates/translations` 的工作区成员发现问题，使用 target 内的独立验证 manifest，依赖指向实际本地源码；仅训练器继续使用上述替身。该结果验证应用测试，不表示正常工作区或真实训练器构建已通过。
- 11 语言键集合及上述 51 个功能键的占位符校验通过；定向差异空白检查通过。

完整应用检查最初被训练器正在重写的接口和未完成匹配阻塞（9 个编译错误）。用户明确要求保留该并行工作，故没有修改训练器以消除这些错误。临时替身只放在忽略的 target 目录，通过命令级 `--config target/compat-trainer-override.toml` 使用，未修改真实 trainer、Cargo 配置或发布依赖。

应用完整测试随后遇到 E 盘空间不足，已在核实实际 target 后执行 `cargo clean --target-dir E:/Sources/gta6/larp/zlarp/target`，清除 6.6 GiB 构建产物；没有换盘、改 CARGO_TARGET_DIR 或清理源码。重建使用命令级 `profile.dev.debug=0`、`profile.dev.incremental=false` 减小同目录产物，HLE 测试通过。再次尝试应用测试时，工作区并行新增的 `crates/translations` 尚无 Cargo.toml，被 `crates/*` 成员模式拾取而阻塞；没有删除或改写该目录。随后以 target 内独立验证 manifest 编译实际应用源码和依赖，隔离训练器，完成上述 185 项应用测试。验证日志为 `target/compat-isolated-app-tests.log`、`target/compat-isolated-hle-tests.log`；临时验证 manifest、替身和日志均保留在忽略的 target 内，没有进入源码依赖配置。

因此，本轮列出的源码缺口已接线或明确取舍，但**完整真实依赖的应用构建/测试仍未通过验收**。后续应在并行工作收敛后跑正常应用检查，并用游戏验证推荐面板、外部 FG、HDR、输入切换、天气存档/跨章节及长时驻留；不得将这些开放运行验收重新包装成源码未处理，也不得反向称已全部运行验证。
