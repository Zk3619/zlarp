# 历史缺口兼容整合完成记录（2026-12-07）

唯一权威仓库为 `E:/Sources/gta6/larp/zlarp`。本次以本地 `ce2f5a922099b197b486d3a4395a6733c575d6ea` 为提交基线，复核社区固定来源 `56e8ad001364c9a73f36d90db61b56c558f78ed6` 中此前未完成的部分。沿用既有全量比较和 PR API 固定快照，不将本次实现说成重新查询 GitHub，也不宣称与整个 PR 分支逐行等价。

## #1563 设置导入导出

两种 F10 菜单均增加 **Import settings / Export settings**。经典菜单在画面页末尾，新菜单沿用该选项所在画面分组。导出在实际 options.ini 旁新建 `zlarp-settings-<时间戳>.ini`；导入打开原生 Windows 文件选择器，取消不保存，结果显示于菜单提示。原有设置菜单和控制器布局保留。

- 本地格式标记 `layout=zlarp-semantic-v1`，导出正式语义动作与最多两个有效键，避免用原生 A/B/X/Y 位置代替跳跃、奔跑等行为。社区 version=1 且没有 layout 标记的文件使用独立社区映射；Profile 先展开成固定键位，再转换为本地 custom。不能等价表达的社区独立动作跳过并计数，未知版本/布局、重复键和超大文件拒绝。
- 逐键比较打开对话框前的基线与当前磁盘值。外部修改、旧别名、控制布局或 Profile 的变化会阻止相关动作覆盖；环境固定项跳过。接受的键写入当前文件，保留注释、未知键和其他外部编辑。保存成功后才发布运行时状态；外部删除的控制项也重新采用默认值，不能留下旧内存值。
- 不导入/导出机器路径、设备身份、显存预算、图形预设及 `performance_backup_*`。预设备份拥有的 upscaler/texture 项也不导入，避免绕过本地预设恢复事务。已有备份状态不被便携文件接管。
- options、菜单和 controls 三文件通过 `.zlarp-settings-import` 日志保存前后镜像，逐个核对并替换；失败回滚，启动时恢复中断事务。原先不存在的文件回滚时删除。若发现事务之外的外部内容，保留日志并拒绝盲目覆盖，提示冲突；解决冲突后可重新启动恢复。不要手工删除尚有冲突的日志。

这是可恢复的多文件事务，不是操作系统提供的三文件同时可见原子写，也没有跨进程内容 CAS 或断电持久性证明。文件选择器已编译/链接，真实游戏内对话框和任意外部编辑器竞态仍需人工验收。

## #1458 飞行、解谜及较早输入缺口

在本地集中路由上增加功能，没有换成社区另一套输入循环。车辆/飞机仍使用本地完整通道目录，前端优先、乘客/脚本座位规则、F5 临时切换和 keyboard_driving 开关保留。

- **PC action profile** 为 local / modern / classic / custom；与 `controller_layout` 的原生 Default / Classic / Left-handed 完全独立。local/modern 沿用本地默认动作；classic 提供社区风格的飞机数字键、P/M 等显式配置；custom 固化当前动作。切换预设只迁移仍等于旧预设默认值的动作，保留用户定制覆盖。重置仍使用本地目录默认值。
- 增加可重绑 `walk`、`left_stick_drag`、`right_stick_drag`。local 默认均未绑定；classic 显式使用 G、Mouse4、Mouse5。飞机支持 NumAdd / NumSubtract / NumMultiply / NumDivide / NumDecimal 等数字键名称。按住拖拽键时鼠标位移累计为摇杆位置，释放归零，适合飞行或双摇杆解谜；拖拽所用按键从普通动作中预留，避免同时打开装备栏或触发掩体。
- 配置变更、座位变化、释放、前端/地图/轮盘、暂停捕获、重绑和真实手柄占优时清理拖拽状态；不以旧拖拽释放值覆盖真实手柄输入。保留本地直接鼠标和旧 Alt 右摇杆模式。
- **ADS sensitivity multiplier** 在徒步/乘客且实际 aim 通道按住时作用于直接鼠标；前端和驾驶不采用 ADS 倍率。支持左手布局。**Walking speed scale** 只在徒步/乘客的 walk 键按住时缩放移动，菜单导航不缩放。默认倍率均不改变原有操作。
- 提示继续从当前场景的有效绑定读取，预留拖拽键不会显示为普通动作键。现有受识别 icon movie 的键鼠/手柄动态切换保留；未识别/动画资源没有因此获得完整动态键帽支持，不能宣称所有提示动画已覆盖。

两种菜单可设置 Profile、ADS 和 walk 倍率并重绑三项动作。连续拖拽范围通过 `stick_drag_range` 配置。后续多语言修复已将 PC Profile、ADS/慢走倍率的名称与逐项说明、预设选项、导入导出入口/结果/文件校验提示和原生文件选择器接入现有语言目录。walk 与左右摇杆拖拽的标签/说明补齐全部 9 种语言；经典菜单与新面板共用这些译文。配置键、预设存储值、便携格式及备份保护规则保持原样，底层系统错误保留诊断详情。完整参数见 [controls 示例](controls.example.ini)、[操作指南](controls-and-input.md) 和 [原生通道清单](native-controller-controls.zh-CN.md)。

## #1576 stamped-prefix 与回收锁

基线已包含本地 stamped-prefix 游标实现，不能误记为本轮新引入。此次补齐 enqueue + prefix 提取的单次队列锁，保留 idle 原子快速路径、extracted batch、原有 fence / hold-before-push 顺序和 FRAMES=3。

仅在锁内标记/提取满足条件的前缀，锁外再执行 descriptor/texture 释放回调及宿主返还；回调允许再次进入队列和提交。正常回收仍需 stamp 非零且满足完成 fence/帧窗口，未提交项不能混入正常前缀。保留原 LIMIT=65536 的紧急早退策略，不把该历史上限路径说成严格 fence 安全回收。

回归包含旧完整扫描与游标算法 100000 步比较、零 stamp、不就绪尾部、积压及释放回调重入。diagnostics 路径单独编译测试。自动测试证明所覆盖的队列不变量；没有运行真实 GPU 长时/并发提交压力，也未证明性能提升。

## 社区说明的本地适用范围

- PowerShell 在可执行文件所在目录使用 `.\larp.exe nv-profile`；检查子命令请先运行 `.\larp.exe nv-profile --help`。不能依赖 PowerShell 默认搜索当前目录。
- 灰色空闲画面按 Start 的建议仅用于初次编译已经完成且进入相应等待状态；仍在编译、失焦或报错应先看日志，不能一概按 Start。
- device hung 重点核对 GPU 执行、着色器/同步、超频及驱动；device removed 同时核对设备移除/重置原因和驱动日志，两者不能只凭统一“崩溃”标签推断同一根因。
- NVIDIA 阴影和 Wine sparse 选项保留为对应设备/运行环境下的可选排障，不作为全用户默认开关或已验证修复承诺。

## 独立提交与验证

只提取本任务相对开始工作树的增量，再应用到上述已提交基线。普通源码导出 `../compat-completion-2026-12-07/validation-source/` 用于独立验证，不是 Git worktree 或第二权威仓库。启动/打包、帧率、实时分辨率、GPU 诊断等并行文件保留在原库，不纳入此次提交；重叠设置和 locale 文件只提交本任务增量。

验证源码候选树为 `e4530e78c36487106bb850e43e19361ce1a7d5e9`（最终提交仅再更新评估文档）。工作区 lib/bin 测试 **681 通过、0 失败、28 ignored**；GPU diagnostics 测试 **250 通过、0 失败、14 ignored**。全工作区 all-targets + diagnostics 检查和 `larp` release 构建均通过，原有 dead-code 与链接器提示仍存在。日志保存在上述验证导出目录的 `validation-final-tests.log`、`validation-gpu-diagnostics.log`、`validation-final-check.log`、`validation-release.log`。所有 Cargo 命令使用已核实的 `F:/zlarp-historical-compat-target`；构建脚本的 shader-replace 产物仍位于临时导出自身 target 下，没有迁移到 C 盘。实际游戏、USB/蓝牙控制器共存、失焦/任务切换、飞机/解谜任务与 GPU 验证层压力仍需实机验收，ignored 测试不计通过。

## 多语言跟进（2026-12-07）

在 `46a2e86` 基线上补齐 41 个文本键的 9 语言内容，只提取本轮增量；保留并行翻译及启动/打包、帧率、实时分辨率和 GPU 改动。隔离验证源码树为 `91e620fa17645910e296c30f8b711768fe4da111`，位于 `../localization-followup-2026-12-07/validation-source/`，仅为普通源码导出。`cargo check -p larp-hle --all-targets` 通过；`cargo test -p larp-core -p larp-hle --lib` 为 **225 passed / 6 ignored / 0 failed**，包含语言目录完整性、占位符、菜单翻译、输入释放及设置分享/事务测试。额外核对 41 个文本键的 9 语言非空内容、占位符和 JSON 重复键，确认其余翻译值未改变。沿用 `F:/zlarp-historical-compat-target`；未运行真实游戏内多语言布局或文件选择器验收。
